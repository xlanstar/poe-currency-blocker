use std::thread;
use std::time::{Duration, Instant};

use arboard::Clipboard;

use crate::{Error, simulate};

const COPY_TIMEOUT: Duration = Duration::from_millis(200);
const UPDATE_TIMEOUT: Duration = Duration::from_secs(1);
const RETRY_INTERVAL: Duration = Duration::from_millis(30);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Copies the hovered item's text through the clipboard.
pub(crate) struct ItemReader {
    clipboard: Clipboard,
}

impl ItemReader {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            clipboard: Clipboard::new().map_err(Error::Clipboard)?,
        })
    }

    /// Returns the hovered item text, retrying while it equals `stale`, the text
    /// before a craft the game may not have applied yet.
    ///
    /// The result still equals `stale` if the item did not change in time.
    pub(crate) fn read(&mut self, stale: Option<&str>) -> Result<Option<String>, Error> {
        let deadline = Instant::now() + UPDATE_TIMEOUT;
        loop {
            let text = self.copy()?;
            if stale.is_none() || text.as_deref() != stale || Instant::now() >= deadline {
                return Ok(text);
            }
            thread::sleep(RETRY_INTERVAL);
        }
    }

    fn copy(&mut self) -> Result<Option<String>, Error> {
        self.clipboard.clear().map_err(Error::Clipboard)?;
        simulate::press_copy().map_err(Error::Simulate)?;
        let deadline = Instant::now() + COPY_TIMEOUT;
        loop {
            if let Ok(text) = self.clipboard.get_text()
                && !text.is_empty()
            {
                return Ok(Some(text));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(POLL_INTERVAL);
        }
    }
}
