//! The real-second timer and draws
//! (`OptionalFixes::real_second_timer_and_draws`): a unit of the round's
//! timer is a second, 60 frames, and a match tied after three rounds goes
//! to a deciding round.

use crate::fighter::Bus;

/// A unit of the timer in frames, less one: a second.
const TIME_STEP_SECONDS: u8 = 59;

impl Bus<'_> {
    /// The frames of a unit of the timer, less one, with the rule.
    pub(super) fn seconds_step(&self) -> Option<u8> {
        self.fixes.real_second_timer_and_draws.then_some(TIME_STEP_SECONDS)
    }

    /// A tied match goes to the last round over again: whether it does.
    pub(super) fn decides_tie(&mut self, last_round: u8) -> bool {
        if !self.fixes.real_second_timer_and_draws {
            return false;
        }
        self.game.play.round = last_round;
        true
    }
}
