use std::io;

use async_channel::Sender;
use gpui::{
    Anchor, App, Context, Div, ElementId, Entity, Hsla, SharedString, Window, div, prelude::*, svg,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::scroll::ScrollableElement;
use gpui_component::switch::Switch;
use gpui_component::{ActiveTheme, Icon, Sizable, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit_assets::IconName;
use pcb_core::{Error, InvalidPattern, Matcher, Session, Status};

use crate::assets::MARK;
use crate::i18n;
use crate::recent::{Entry, Recent};

const WORDMARK: &str = "Currency Blocker";

pub struct MainView {
    pattern: Entity<InputState>,
    guard: Guard,
    recent: Recent,
    status_tx: Sender<Status>,
}

enum Guard {
    Off,
    StartFailed(StartError),
    On {
        _session: Session,
        last: Option<Status>,
    },
}

enum StartError {
    Pattern(InvalidPattern),
    Session(Error),
}

#[derive(Clone, Copy)]
enum Tone {
    Muted,
    Success,
    Info,
    Warning,
    Danger,
}

impl Tone {
    fn color(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        match self {
            Self::Muted => theme.muted_foreground,
            Self::Success => theme.success,
            Self::Info => theme.info,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        }
    }
}

impl From<&Status> for Tone {
    fn from(status: &Status) -> Self {
        match status {
            Status::Matched => Self::Success,
            Status::Unmatched => Self::Muted,
            Status::Unlocked | Status::Bypassed => Self::Info,
            Status::NoItem | Status::NotUpdated => Self::Warning,
            Status::Failed(_) => Self::Danger,
        }
    }
}

impl MainView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (status_tx, status_rx) = async_channel::unbounded::<Status>();
        cx.spawn(async move |this, cx| {
            while let Ok(status) = status_rx.recv().await {
                let is_open = this.update(cx, |view, cx| {
                    // Drop statuses still in flight from a stopped session.
                    if let Guard::On { last, .. } = &mut view.guard {
                        *last = Some(status);
                        cx.notify();
                    }
                });
                if is_open.is_err() {
                    break;
                }
            }
        })
        .detach();

        let pattern =
            cx.new(|cx| InputState::new(window, cx).placeholder(i18n::text("pattern.placeholder")));
        cx.subscribe(&pattern, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && view.is_on() {
                view.toggle(false, cx);
            }
            // Re-render to highlight the recent pattern matching the input.
            cx.notify();
        })
        .detach();

        Self {
            pattern,
            guard: Guard::Off,
            recent: Recent::load(),
            status_tx,
        }
    }

    fn is_on(&self) -> bool {
        matches!(self.guard, Guard::On { .. })
    }

    fn toggle(&mut self, is_on: bool, cx: &mut Context<Self>) {
        // Stop the running session before starting another one.
        self.guard = Guard::Off;
        if is_on {
            self.guard = self.start(cx).unwrap_or_else(Guard::StartFailed);
        }
        cx.notify();
    }

    fn update_recent(
        &mut self,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut Recent) -> io::Result<()>,
    ) {
        if let Err(err) = update(&mut self.recent) {
            eprintln!("failed to save recent patterns: {err}");
        }
        cx.notify();
    }

    fn set_language(&mut self, locale: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(err) = i18n::set_language(locale) {
            eprintln!("failed to save language: {err}");
        }
        self.pattern.update(cx, |input, cx| {
            input.set_placeholder(i18n::text("pattern.placeholder"), window, cx);
        });
        crate::set_menus(cx);
        cx.refresh_windows();
    }

    fn select(&mut self, pattern: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.pattern
            .update(cx, |input, cx| input.set_value(pattern, window, cx));
        if self.is_on() {
            self.toggle(true, cx);
        }
        cx.notify();
    }

    fn start(&mut self, cx: &mut Context<Self>) -> Result<Guard, StartError> {
        let pattern = self.pattern.read(cx).value();
        let matcher = pattern.parse::<Matcher>().map_err(StartError::Pattern)?;
        let status_tx = self.status_tx.clone();
        let session = Session::start(matcher, move |status| {
            // The receiver lives as long as the app.
            let _ = status_tx.try_send(status);
        })
        .map_err(StartError::Session)?;
        self.update_recent(cx, |recent| recent.push(pattern.trim()));
        Ok(Guard::On {
            _session: session,
            last: None,
        })
    }

    fn render_pattern(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_1p5()
            .child(heading("pattern.title", cx))
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Input::new(&self.pattern)
                            .large()
                            .text_sm()
                            .font_family(cx.theme().mono_font_family.clone()),
                    )
                    .child(
                        Switch::new("guard")
                            .large()
                            .tooltip(i18n::text("pattern.guard"))
                            .checked(self.is_on())
                            .on_click(
                                cx.listener(|view, is_on: &bool, _, cx| view.toggle(*is_on, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(i18n::text("pattern.hint")),
            )
    }

    fn render_recent(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.pattern.read(cx).value();
        let rows: Vec<_> = self
            .recent
            .iter()
            .enumerate()
            .map(|(ix, entry)| {
                Self::render_recent_row(ix, &entry, entry.pattern == current.trim(), cx)
            })
            .collect();
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_1p5()
            .child(heading("recent.title", cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_1()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(cx.theme().border)
                    .overflow_y_scrollbar()
                    .when(self.recent.is_empty(), |list| {
                        list.child(
                            div()
                                .p_2()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(i18n::text("recent.empty")),
                        )
                    })
                    .children(rows),
            )
    }

    fn render_recent_row(
        ix: usize,
        entry: &Entry,
        is_current: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let pattern = SharedString::from(entry.pattern.to_owned());
        let favorite = if entry.is_favorite {
            (IconName::StarOff, i18n::text("recent.unpin"))
        } else {
            (IconName::Star, i18n::text("recent.pin"))
        };
        h_flex()
            .id(("recent", ix))
            .group("recent-row")
            .flex_none()
            .gap_2()
            .pl_3()
            .pr_1()
            .py_0p5()
            .rounded(cx.theme().radius)
            .text_sm()
            .cursor_pointer()
            .border_1()
            .border_color(gpui::transparent_black())
            .hover(|style| style.bg(cx.theme().list_hover))
            .when(is_current, |row| {
                row.bg(cx.theme().list_active)
                    .border_color(cx.theme().list_active_border)
            })
            .on_click(cx.listener({
                let pattern = pattern.clone();
                move |view, _, window, cx| view.select(&pattern, window, cx)
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(cx.theme().mono_font_family.clone())
                    .child(pattern.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .relative()
                    .when(entry.is_favorite, |slot| {
                        slot.child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .group_hover("recent-row", Styled::invisible)
                                .child(
                                    Icon::new(IconName::StarFill)
                                        .small()
                                        .text_color(cx.theme().primary),
                                ),
                        )
                    })
                    .child(row_action(("favorite", ix), favorite, cx, {
                        let pattern = pattern.clone();
                        move |recent| recent.toggle_favorite(&pattern)
                    })),
            )
            .child(row_action(
                ("remove", ix),
                (IconName::Trash, i18n::text("recent.remove")),
                cx,
                move |recent| recent.remove(&pattern),
            ))
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .pl_4()
            .pr_2()
            .py_1()
            .border_t_1()
            .border_color(cx.theme().status_bar_border)
            .bg(cx.theme().status_bar)
            .child(self.render_status(cx))
            .child(Self::render_language(cx))
    }

    fn render_status(&self, cx: &App) -> impl IntoElement {
        let (tone, text): (Tone, SharedString) = match &self.guard {
            Guard::Off => (Tone::Muted, i18n::text("status.off")),
            Guard::StartFailed(StartError::Pattern(err)) => {
                (Tone::Danger, i18n::invalid_pattern(err))
            }
            Guard::StartFailed(StartError::Session(err)) => (Tone::Danger, i18n::error(err)),
            Guard::On { last: None, .. } => (Tone::Muted, i18n::text("status.waiting")),
            Guard::On {
                last: Some(status), ..
            } => (status.into(), i18n::status(status)),
        };
        let color = tone.color(cx);
        h_flex()
            .flex_1()
            .min_w_0()
            .gap_2()
            .text_sm()
            .child(div().flex_none().size_2().rounded_full().bg(color))
            .child(div().truncate().text_color(color).child(text))
    }

    fn render_language(cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        Button::new("language")
            .ghost()
            .xsmall()
            .icon(IconName::Languages)
            .label(i18n::text("language.name"))
            .dropdown_menu_with_anchor(Anchor::BottomRight, move |menu, _, _| {
                i18n::languages().fold(menu, |menu, language| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(language.name)
                            .checked(language.is_current)
                            .on_click(move |_, window, cx| {
                                // Fails only if the window is already closed.
                                let _ = view.update(cx, |view, cx| {
                                    view.set_language(&language.locale, window, cx);
                                });
                            }),
                    )
                })
            })
    }
}

/// A button revealed on row hover that edits the recent list.
fn row_action(
    id: impl Into<ElementId>,
    (icon, tooltip): (impl Into<Icon>, SharedString),
    cx: &mut Context<MainView>,
    update: impl Fn(&mut Recent) -> io::Result<()> + 'static,
) -> Div {
    div()
        .invisible()
        .group_hover("recent-row", Styled::visible)
        .child(
            Button::new(id)
                .ghost()
                .xsmall()
                .icon(icon.into())
                .tooltip(tooltip)
                .on_click(cx.listener(move |view, _, _, cx| {
                    cx.stop_propagation();
                    view.update_recent(cx, &update);
                })),
        )
}

fn heading(key: &str, cx: &App) -> impl IntoElement {
    div()
        .text_xs()
        .font_family(cx.theme().mono_font_family.clone())
        .text_color(cx.theme().muted_foreground)
        .child(i18n::text(key).to_uppercase())
}

fn title_bar(cx: &App) -> impl IntoElement {
    TitleBar::new().child(
        h_flex()
            .gap_2()
            .child(svg().path(MARK).size_4().text_color(cx.theme().primary))
            .child(div().text_sm().font_semibold().child(WORDMARK)),
    )
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(title_bar(cx))
            .child(
                v_flex()
                    .flex_1()
                    .p_4()
                    .gap_4()
                    .child(self.render_pattern(cx))
                    .child(self.render_recent(cx)),
            )
            .child(self.render_footer(cx))
    }
}
