//! Simulated input that keeps the keys the user holds (Shift) held,
//! and that the guard's own hook ignores.

#[cfg(not(target_os = "macos"))]
pub(crate) use monio_impl::{click, press_copy};
#[cfg(target_os = "macos")]
pub(crate) use quartz::{click, press_copy};

#[cfg(not(target_os = "macos"))]
mod monio_impl {
    use monio::{Button, Key};

    /// Presses `Ctrl+C`.
    pub(crate) fn press_copy() -> monio::Result<()> {
        monio::key_press(Key::ControlLeft)?;
        let tapped = monio::key_tap(Key::KeyC);
        monio::key_release(Key::ControlLeft)?;
        tapped
    }

    /// Clicks the left button at the cursor.
    pub(crate) fn click() -> monio::Result<()> {
        monio::mouse_press(Button::Left)?;
        monio::mouse_release(Button::Left)
    }
}

/// monio's macOS simulation replaces the held modifiers, so the game would see Shift released.
#[cfg(target_os = "macos")]
mod quartz {
    use std::ops::Deref;

    use objc2_core_graphics::{
        CGEvent, CGEventField, CGEventFlags, CGEventSource, CGEventSourceStateID,
        CGEventTapLocation, CGEventType, CGMouseButton,
    };

    const STATE: CGEventSourceStateID = CGEventSourceStateID::HIDSystemState;
    const COMMAND: u16 = 0x37;
    const C: u16 = 0x08;

    /// Presses `Cmd+C`.
    ///
    /// The game copies only when the `C` event carries exactly `Cmd`, and leaves Shift
    /// crafting once a modifier change drops Shift, so only the `C` events omit held keys.
    pub(crate) fn press_copy() -> monio::Result<()> {
        let source = CGEventSource::new(STATE);
        let source = source.as_deref();
        let held = CGEventSource::flags_state(STATE);
        let command = CGEventFlags::MaskCommand;
        let hid = CGEventTapLocation::HIDEventTap;
        post(hid, modifier_event(source, COMMAND), held | command)?;
        post(hid, CGEvent::new_keyboard_event(source, C, true), command)?;
        post(hid, CGEvent::new_keyboard_event(source, C, false), command)?;
        post(hid, modifier_event(source, COMMAND), held)
    }

    /// Clicks the left button at the cursor.
    pub(crate) fn click() -> monio::Result<()> {
        let source = CGEventSource::new(STATE);
        let source = source.as_deref();
        let held = CGEventSource::flags_state(STATE);
        let location = CGEvent::new(source)
            .map(|cursor| CGEvent::location(Some(&cursor)))
            .ok_or_else(failed)?;
        for event_type in [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp] {
            let event = CGEvent::new_mouse_event(source, event_type, location, CGMouseButton::Left);
            // After the HID tap, so the guard's hook does not see it as a new click.
            post(CGEventTapLocation::SessionEventTap, event, held)?;
        }
        Ok(())
    }

    fn modifier_event(
        source: Option<&CGEventSource>,
        key: u16,
    ) -> Option<impl Deref<Target = CGEvent>> {
        let event = CGEvent::new(source)?;
        CGEvent::set_type(Some(&event), CGEventType::FlagsChanged);
        CGEvent::set_integer_value_field(
            Some(&event),
            CGEventField::KeyboardEventKeycode,
            key.into(),
        );
        Some(event)
    }

    fn post(
        location: CGEventTapLocation,
        event: Option<impl Deref<Target = CGEvent>>,
        flags: CGEventFlags,
    ) -> monio::Result<()> {
        let event = event.ok_or_else(failed)?;
        CGEvent::set_flags(Some(&event), flags);
        CGEvent::post(location, Some(&event));
        Ok(())
    }

    fn failed() -> monio::Error {
        monio::Error::SimulateFailed("failed to create input event".into())
    }
}
