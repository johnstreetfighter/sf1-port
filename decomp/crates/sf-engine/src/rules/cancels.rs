//! Cancels: in the window a cancelable normal opens when it connects, hit or
//! guarded, a special's command cuts the normal short
//! ([`OptionalFixes::cancels`]). The original drops a button pressed in an
//! attack, so nothing starts until the move ends.
//!
//! - **The window opens on contact**, for the frames the fighter's typed
//!   data gives the move at its strength ([`Controls::cancel_window`]),
//!   counted from the frame after. A whiff opens nothing. The window closes
//!   when a move begins or ends, or when the fighter is hit.
//! - **A special's command cancels the normal.** In the window, a button
//!   whose special's command is done at the stick held starts the special at
//!   once, as the same press on a free frame would. Any other button does
//!   nothing: a normal does not chain into a normal. A special pressed in
//!   the few frames before the contact waits in the recovery input buffer
//!   and is taken when the window opens.
//! - Only a person cancels, and only a player's table has the rows: the
//!   CPU's own tables have none.
//!
//! Copied from sf1-port's `crates/sf-engine/src/combo/cancel.rs` and the
//! cancels' gates in its `fighter.rs`.
//!
//! [`OptionalFixes::cancels`]: crate::config::OptionalFixes::cancels
//! [`Controls::cancel_window`]: crate::fighter_data::Controls::cancel_window

use super::recovery_buffer::HELD_ABOVE;
use crate::fighter::Bus;
use crate::fighter_data::{Cancel, MOST_COMMANDS};
use crate::fighters::input::pad;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move};

/// Frames a cancelable normal's window stays open after its contact. 1987
/// has no hitstop, so the window is real time: short enough that a cancel
/// is a reaction to the contact, and long enough for every one of Ryu's
/// and Ken's cancelable normals, which all end within 12 frames of it.
pub(crate) const WINDOW: u8 = 12;

/// The normals a player's table can cancel, by the 1987 handler's moves and
/// the strength levels, light to heavy: the standing light punch (two
/// moves) and light kick, the standing medium punch, the crouching light
/// punches (three, by the stick), the crouching light and medium kick, and
/// the crouching medium punches but not the heavy. Never a heavy, the
/// sweep, the standing medium kick, a jump's attack or a special.
const PLAYER_CANCELS: [(u8, [u8; 3]); 11] = [
    (0x0d, [WINDOW; 3]),
    (0x0e, [WINDOW; 3]),
    (0x0f, [WINDOW; 3]),
    (0x11, [WINDOW; 3]),
    (0x12, [WINDOW; 3]),
    (0x13, [WINDOW; 3]),
    (0x14, [WINDOW; 3]),
    (0x17, [WINDOW; 3]),
    (0x1c, [WINDOW, WINDOW, 0]),
    (0x1d, [WINDOW, WINDOW, 0]),
    (0x1e, [WINDOW, WINDOW, 0]),
];

/// The cancel rows a player's table is loaded with.
pub(crate) fn player_cancels() -> Vec<Cancel> {
    PLAYER_CANCELS.iter().map(|&(mv, windows)| Cancel { mv: Move(mv), windows }).collect()
}

/// Each fighter's cancel window, by his place in the rules' state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CancelWindows {
    /// Frames left of the window, 0 when it is closed.
    pub left: [u8; 3],
    /// The move that opened it: the window is good only while the fighter
    /// is still in it.
    pub opened_by: [Move; 3],
}

crate::canonical::canonical_struct!(CancelWindows, "CancelWindows.v1", { left, opened_by });

/// A press kept in the recovery buffer that fired a special as it was
/// made: the stick and the commands done then, for a cancel to take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecialPress {
    pub held: u8,
    pub commands_done: [bool; MOST_COMMANDS],
}

crate::canonical::canonical_struct!(SpecialPress, "SpecialPress.v1", { held, commands_done });

/// The directions a cancel can be made at: the stick let go, forward or
/// back, or down with either or neither. Not up.
const CANCEL_STICKS: [u8; 6] = [0, pad::RIGHT, pad::LEFT, pad::DOWN, pad::DOWN_RIGHT, pad::DOWN_LEFT];

impl Bus<'_> {
    fn cancel_place(&self, e: FighterSlot) -> usize {
        crate::rules::true_combos::place(&self.game, self.player_of(e))
    }

    /// The fighter's window closes.
    pub(super) fn cancel_closes(&mut self, e: FighterSlot) {
        if self.fixes.cancels {
            let place = self.cancel_place(e);
            self.rules.cancels.left[place] = 0;
        }
    }

    /// The fighter's attack connected, hit or guarded: a normal his data
    /// marks cancelable opens its window. Only a person's does.
    pub(super) fn cancel_opens(&mut self, me: FighterSlot) {
        if !self.fixes.cancels || !self.player_of(me).is_person() {
            return;
        }
        let fighter = self.fighter(me);
        let (mv, level) = (fighter.mv, crate::rules::true_combos::level(fighter.strength));
        let Some(loaded) = self.loaded(me) else { return };
        let window = loaded.data.controls.cancel_window(mv.0, level);
        if window != 0 {
            let place = self.cancel_place(me);
            self.rules.cancels.left[place] = window;
            self.rules.cancels.opened_by[place] = mv;
        }
    }

    /// The player's input, before the check whether his fighter can act:
    /// with the window open, it counts down, and a special's command cancels
    /// the normal. A press this frame decides; with none, a special pressed
    /// before the contact and kept in the recovery buffer is taken. Whether
    /// the normal was cancelled.
    pub(super) fn cancel_taken(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        if !self.fixes.cancels {
            return false;
        }
        let place = self.cancel_place(me);
        let left = self.rules.cancels.left[place];
        if left == 0 {
            return false;
        }
        let fighter = self.fighter(me);
        if !fighter.action.has(Action::BUSY) || fighter.mv != self.rules.cancels.opened_by[place] {
            self.rules.cancels.left[place] = 0;
            return false;
        }
        self.rules.cancels.left[place] = left - 1;
        let pressed = Button::BOTH.into_iter().any(|button| self.picks(id, button));
        let cancelled = if pressed {
            self.cancel_into_special(id, me, other, held)
        } else {
            self.cancel_from_buffer(id, me, other)
        };
        if cancelled {
            self.clear_release_marks(id);
        }
        cancelled
    }

    /// Whether the player's latched strength for `button` picks a move.
    fn picks(&self, id: PlayerId, button: Button) -> bool {
        self.player(id).strength(button) & crate::fighter_data::controls::STRENGTH_BITS > HELD_ABOVE
    }

    /// Cancel into the special a latched button fires at `toward`, if one
    /// does: the other button's strength is dropped, so the handler, acting
    /// on `toward`, can start only that special.
    fn cancel_into_special(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, toward: u8) -> bool {
        if !CANCEL_STICKS.contains(&toward) {
            return false;
        }
        let fires = |button| self.picks(id, button) && self.special_ready_toward(id, me, toward, button);
        let Some(button) = Button::BOTH.into_iter().find(|&b| fires(b)) else {
            return false;
        };
        *self.player_mut(id).strength_mut(button.other()) = 0;
        self.clear_recovery_buffer(id);
        self.act_toward(id, me, other, toward);
        true
    }

    /// No press this frame: a press kept in the recovery buffer that fired
    /// a special as it was made cancels with its strengths, its stick and
    /// the commands done then. If it fires none, the latches, the commands
    /// and the buffer are put back as they were, for the normal's end.
    fn cancel_from_buffer(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot) -> bool {
        let place = self.place_of(id);
        let Some(kept) = self.rules.recovery_buffer[place] else {
            return false;
        };
        let Some(press) = kept.special_press else {
            return false;
        };
        if !self.fixes.recovery_input_buffer || kept.age > self.fixes.recovery_buffer_window {
            return false;
        }
        let latches = Button::BOTH.map(|button| self.player(id).strength(button));
        let done: [bool; MOST_COMMANDS] = std::array::from_fn(|k| self.command_done(id, k));
        for (button, strength) in Button::BOTH.into_iter().zip([kept.punch, kept.kick]) {
            *self.player_mut(id).strength_mut(button) = if strength > HELD_ABOVE { strength } else { 0 };
        }
        self.set_commands_done(id, press.commands_done);
        if self.cancel_into_special(id, me, other, press.held) {
            return true;
        }
        for (button, strength) in Button::BOTH.into_iter().zip(latches) {
            *self.player_mut(id).strength_mut(button) = strength;
        }
        self.set_commands_done(id, done);
        self.rules.recovery_buffer[place] = Some(kept);
        false
    }

    fn set_commands_done(&mut self, id: PlayerId, done: [bool; MOST_COMMANDS]) {
        for (k, done) in done.into_iter().enumerate() {
            self.tracker_mut(id, k).done = done;
        }
    }
}
