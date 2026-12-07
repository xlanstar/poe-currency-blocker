use std::mem;

/// Physical input the guard cares about.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Input {
    ShiftPressed,
    ShiftReleased,
    CtrlPressed,
    CtrlReleased,
    AltPressed,
    AltReleased,
    LeftPressed,
    LeftReleased,
}

/// What to do with an [`Input`].
#[derive(Debug, PartialEq)]
pub(crate) enum Reaction {
    Pass,
    Block,
    /// Block, then verify the item before replaying the click.
    Check,
    /// Pass, the guard is no longer locked.
    Unlock,
    /// Pass a craft without checking; the guard is no longer locked.
    Bypass,
}

/// Click guard state machine, free of OS interaction. Flow: `docs/guard.md`.
#[derive(Debug, Default)]
pub(crate) struct Guard {
    state: State,
    held: HeldModifiers,
    is_left_blocked: bool,
}

#[derive(Debug, Default)]
struct HeldModifiers {
    shift: bool,
    ctrl: bool,
    alt: bool,
}

impl HeldModifiers {
    fn is_bypass(&self) -> bool {
        self.ctrl || self.alt
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum State {
    #[default]
    Idle,
    Checking,
    Locked,
}

impl Guard {
    pub(crate) fn react(&mut self, input: Input) -> Reaction {
        match input {
            Input::ShiftPressed => {
                self.held.shift = true;
                Reaction::Pass
            }
            Input::ShiftReleased => {
                self.held.shift = false;
                if self.state == State::Locked {
                    self.state = State::Idle;
                    Reaction::Unlock
                } else {
                    Reaction::Pass
                }
            }
            Input::CtrlPressed | Input::CtrlReleased => {
                self.held.ctrl = matches!(input, Input::CtrlPressed);
                Reaction::Pass
            }
            Input::AltPressed | Input::AltReleased => {
                self.held.alt = matches!(input, Input::AltPressed);
                Reaction::Pass
            }
            Input::LeftPressed => {
                let reaction = match (self.state, self.held.shift, self.held.is_bypass()) {
                    (_, true, true) => {
                        if self.state == State::Locked {
                            self.state = State::Idle;
                        }
                        Reaction::Bypass
                    }
                    (State::Idle, false, _) => Reaction::Pass,
                    (State::Idle, true, false) => {
                        self.state = State::Checking;
                        Reaction::Check
                    }
                    (State::Checking | State::Locked, _, _) => Reaction::Block,
                };
                self.is_left_blocked = matches!(reaction, Reaction::Block | Reaction::Check);
                reaction
            }
            Input::LeftReleased => {
                if mem::take(&mut self.is_left_blocked) {
                    Reaction::Block
                } else {
                    Reaction::Pass
                }
            }
        }
    }

    pub(crate) fn finish_check(&mut self, is_matched: bool) {
        self.state = if is_matched {
            State::Locked
        } else {
            State::Idle
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shift_click(guard: &mut Guard) -> Reaction {
        guard.react(Input::ShiftPressed);
        guard.react(Input::LeftPressed)
    }

    #[test]
    fn plain_click_is_not_checked() {
        let mut guard = Guard::default();

        assert_eq!(guard.react(Input::LeftPressed), Reaction::Pass);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Pass);
    }

    #[test]
    fn shift_click_is_held_for_check() {
        let mut guard = Guard::default();

        assert_eq!(shift_click(&mut guard), Reaction::Check);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Block);
    }

    #[test]
    fn clicks_are_blocked_while_checking() {
        let mut guard = Guard::default();
        shift_click(&mut guard);
        guard.react(Input::LeftReleased);

        assert_eq!(guard.react(Input::LeftPressed), Reaction::Block);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Block);
    }

    #[test]
    fn unmatched_check_allows_next_craft() {
        let mut guard = Guard::default();
        shift_click(&mut guard);
        guard.finish_check(false);

        assert_eq!(guard.react(Input::LeftPressed), Reaction::Check);
    }

    #[test]
    fn match_blocks_clicks_but_not_shift() {
        let mut guard = Guard::default();
        shift_click(&mut guard);
        guard.finish_check(true);

        assert_eq!(guard.react(Input::ShiftPressed), Reaction::Pass);
        assert_eq!(guard.react(Input::LeftPressed), Reaction::Block);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Block);
    }

    #[test]
    fn releasing_shift_unlocks() {
        let mut guard = Guard::default();
        shift_click(&mut guard);
        guard.finish_check(true);

        assert_eq!(guard.react(Input::ShiftReleased), Reaction::Unlock);
        assert_eq!(guard.react(Input::LeftPressed), Reaction::Pass);
    }

    #[test]
    fn shift_ctrl_click_passes_unchecked() {
        let mut guard = Guard::default();
        guard.react(Input::CtrlPressed);

        assert_eq!(shift_click(&mut guard), Reaction::Bypass);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Pass);
    }

    #[test]
    fn shift_ctrl_click_unlocks() {
        let mut guard = Guard::default();
        shift_click(&mut guard);
        guard.finish_check(true);
        guard.react(Input::CtrlPressed);

        assert_eq!(guard.react(Input::LeftPressed), Reaction::Bypass);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Pass);
        guard.react(Input::CtrlReleased);
        assert_eq!(guard.react(Input::LeftPressed), Reaction::Check);
    }

    #[test]
    fn shift_alt_click_passes_unchecked() {
        let mut guard = Guard::default();
        guard.react(Input::AltPressed);

        assert_eq!(shift_click(&mut guard), Reaction::Bypass);
        assert_eq!(guard.react(Input::LeftReleased), Reaction::Pass);
    }

    #[test]
    fn releasing_one_bypass_key_keeps_the_other() {
        let mut guard = Guard::default();
        guard.react(Input::CtrlPressed);
        guard.react(Input::AltPressed);
        guard.react(Input::CtrlReleased);

        assert_eq!(shift_click(&mut guard), Reaction::Bypass);
    }

    #[test]
    fn releasing_ctrl_restores_check() {
        let mut guard = Guard::default();
        guard.react(Input::CtrlPressed);
        guard.react(Input::CtrlReleased);

        assert_eq!(shift_click(&mut guard), Reaction::Check);
    }

    #[test]
    fn release_of_passed_press_passes() {
        let mut guard = Guard::default();
        guard.react(Input::LeftPressed);
        guard.react(Input::ShiftPressed);

        assert_eq!(guard.react(Input::LeftReleased), Reaction::Pass);
    }
}
