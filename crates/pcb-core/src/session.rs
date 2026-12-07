use std::fmt;
use std::panic;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use monio::{Button, Event, EventType, Hook, Key};

use crate::guard::{Guard, Input, Reaction};
use crate::item::ItemReader;
use crate::{Matcher, simulate};

/// Progress reported by a [`Session`].
#[derive(Debug)]
pub enum Status {
    /// The item does not match; the click is replayed.
    Unmatched,
    /// The item matches; the click is dropped and clicks are blocked until Shift is released
    /// or a Shift+Ctrl/Alt click.
    Matched,
    /// Shift was released after a match; clicks are allowed again.
    Unlocked,
    /// A Shift+Ctrl/Alt click passed unchecked; clicks are allowed again.
    Bypassed,
    /// No item text was copied, e.g. the cursor is not over an item; the click is replayed.
    NoItem,
    /// The item has not changed since the previous craft in time; the click is dropped.
    NotUpdated,
    /// A check or the replay failed; the click is not replayed and the guard keeps running.
    Failed(Error),
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unmatched => f.write_str("unmatched, click passed"),
            Self::Matched => f.write_str("matched, clicks blocked until Shift is released"),
            Self::Unlocked => f.write_str("unlocked"),
            Self::Bypassed => f.write_str("bypassed, click passed unchecked"),
            Self::NoItem => f.write_str("no item text copied, click passed"),
            Self::NotUpdated => f.write_str("item not updated yet, click dropped"),
            Self::Failed(err) => write!(f, "{err}, click dropped"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to hook global input: {0}")]
    Hook(monio::Error),
    #[error("failed to simulate input: {0}")]
    Simulate(monio::Error),
    #[error("failed to access clipboard: {0}")]
    Clipboard(arboard::Error),
}

/// A running click guard; stops when dropped. Flow: `docs/guard.md`.
pub struct Session {
    hook: Arc<Hook>,
    thread: Option<JoinHandle<Result<(), Error>>>,
}

impl Session {
    /// Starts guarding Shift-click crafting with `matcher` on a background thread.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Clipboard`] if the clipboard is unavailable, or [`Error::Hook`] if the
    /// global input hook cannot start (e.g. missing macOS Accessibility permission).
    pub fn start(
        matcher: Matcher,
        on_status: impl Fn(Status) + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let hook = Arc::new(Hook::new());
        let (started_tx, started_rx) = mpsc::channel();
        let thread = thread::spawn({
            let hook = Arc::clone(&hook);
            move || run_hook(&hook, matcher, on_status, started_tx)
        });
        let mut session = Self {
            hook,
            thread: Some(thread),
        };
        if started_rx.recv().is_err() {
            // The hook ended before it started, so its result explains why.
            session.wait()?;
        }
        Ok(session)
    }

    /// Blocks until the input hook stops.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Hook`] if the input hook stopped with an error.
    pub fn wait(&mut self) -> Result<(), Error> {
        self.thread.take().map_or(Ok(()), |thread| {
            thread
                .join()
                .unwrap_or_else(|err| panic::resume_unwind(err))
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            // Fails only if the hook already stopped.
            let _ = self.hook.stop();
            let _ = thread.join();
        }
    }
}

fn run_hook(
    hook: &Hook,
    matcher: Matcher,
    on_status: impl Fn(Status) + Send + Sync + 'static,
    started: Sender<()>,
) -> Result<(), Error> {
    let guard = Arc::new(Mutex::new(Guard::default()));
    let on_status = Arc::new(on_status);
    let (job_tx, job_rx) = mpsc::channel();

    let reader = ItemReader::new()?;
    thread::spawn({
        let guard = Arc::clone(&guard);
        let on_status = Arc::clone(&on_status);
        move || check_items(&job_rx, reader, &matcher, &guard, &*on_status)
    });

    hook.grab(move |event: &Event| {
        if event.event_type == EventType::HookEnabled {
            // Only `Session::start` listens, and only for the first signal.
            let _ = started.send(());
        }
        let Some(input) = to_input(event) else {
            return Some(event.clone());
        };
        // The job receiver lives as long as this hook.
        match lock(&guard).react(input) {
            Reaction::Pass => {}
            Reaction::Block => return None,
            Reaction::Check => {
                let _ = job_tx.send(Job::Check);
                return None;
            }
            Reaction::Unlock => on_status(Status::Unlocked),
            Reaction::Bypass => {
                let _ = job_tx.send(Job::Bypassed);
                on_status(Status::Bypassed);
            }
        }
        Some(event.clone())
    })
    .map_err(Error::Hook)
}

#[derive(Debug, PartialEq, Eq)]
enum Job {
    Check,
    /// A craft passed unchecked.
    Bypassed,
}

fn check_items(
    jobs: &Receiver<Job>,
    mut reader: ItemReader,
    matcher: &Matcher,
    guard: &Mutex<Guard>,
    on_status: &dyn Fn(Status),
) {
    let mut copied = None;
    // Item text before the last replayed or bypassed craft, which the game may not have applied yet.
    let mut stale = None;
    for job in jobs {
        if job == Job::Bypassed {
            stale.clone_from(&copied);
            continue;
        }
        let previous = stale.take();
        let verdict = reader.read(previous.as_deref()).map(|text| {
            copied.clone_from(&text);
            judge(text, previous.as_deref(), matcher)
        });
        let status = match verdict {
            Ok(Verdict::Unmatched(text)) => replay_click().map(|()| {
                stale = Some(text);
                Status::Unmatched
            }),
            Ok(Verdict::NoItem) => replay_click().map(|()| Status::NoItem),
            Ok(Verdict::Matched) => Ok(Status::Matched),
            Ok(Verdict::NotUpdated) => Ok(Status::NotUpdated),
            Err(err) => Err(err),
        }
        .unwrap_or_else(Status::Failed);
        lock(guard).finish_check(matches!(status, Status::Matched));
        on_status(status);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Unmatched(String),
    Matched,
    NoItem,
    NotUpdated,
}

fn judge(text: Option<String>, stale: Option<&str>, matcher: &Matcher) -> Verdict {
    match text {
        None => Verdict::NoItem,
        Some(text) if Some(text.as_str()) == stale => Verdict::NotUpdated,
        Some(text) if matcher.is_match(&text) => Verdict::Matched,
        Some(text) => Verdict::Unmatched(text),
    }
}

fn replay_click() -> Result<(), Error> {
    simulate::click().map_err(Error::Simulate)
}

/// Maps physical events to guard input; events injected by this process are ignored.
fn to_input(event: &Event) -> Option<Input> {
    if event.is_from_this_monio_session() {
        return None;
    }
    match event.event_type {
        EventType::KeyPressed | EventType::KeyReleased => {
            let is_pressed = event.event_type == EventType::KeyPressed;
            match (event.keyboard.as_ref()?.key, is_pressed) {
                (Key::ShiftLeft | Key::ShiftRight, true) => Some(Input::ShiftPressed),
                (Key::ShiftLeft | Key::ShiftRight, false) => Some(Input::ShiftReleased),
                (Key::ControlLeft | Key::ControlRight, true) => Some(Input::CtrlPressed),
                (Key::ControlLeft | Key::ControlRight, false) => Some(Input::CtrlReleased),
                (Key::AltLeft | Key::AltRight, true) => Some(Input::AltPressed),
                (Key::AltLeft | Key::AltRight, false) => Some(Input::AltReleased),
                _ => None,
            }
        }
        EventType::MousePressed | EventType::MouseReleased => {
            if event.mouse.as_ref()?.button != Some(Button::Left) {
                return None;
            }
            Some(if event.event_type == EventType::MousePressed {
                Input::LeftPressed
            } else {
                Input::LeftReleased
            })
        }
        _ => None,
    }
}

fn lock(guard: &Mutex<Guard>) -> MutexGuard<'_, Guard> {
    // Guard state stays consistent even if a holder panicked.
    guard.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judge_text(text: Option<&str>, stale: Option<&str>) -> Verdict {
        let matcher = "目標".parse().unwrap();
        judge(text.map(str::to_owned), stale, &matcher)
    }

    #[test]
    fn missing_text_is_no_item() {
        assert_eq!(judge_text(None, Some("舊")), Verdict::NoItem);
    }

    #[test]
    fn text_unchanged_since_last_craft_is_not_updated() {
        assert_eq!(judge_text(Some("舊"), Some("舊")), Verdict::NotUpdated);
    }

    #[test]
    fn changed_text_is_matched_against_pattern() {
        assert_eq!(judge_text(Some("目標"), Some("舊")), Verdict::Matched);
        assert_eq!(
            judge_text(Some("新"), Some("舊")),
            Verdict::Unmatched("新".to_owned())
        );
    }

    #[test]
    fn first_read_has_no_stale_text() {
        assert_eq!(judge_text(Some("目標"), None), Verdict::Matched);
    }
}
