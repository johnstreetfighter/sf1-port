//! The recovery input buffer: a button pressed while the fighter cannot
//! act, in an attack or while he is hit or held by a guard, is kept for a
//! window of frames and comes out on his first free frame
//! ([`OptionalFixes::recovery_input_buffer`]). The original loses a press
//! made in an attack.
//!
//! [`OptionalFixes::recovery_input_buffer`]: crate::config::OptionalFixes::recovery_input_buffer

use crate::fighter::Bus;
use crate::fighter_data::MOST_COMMANDS;
use crate::fighters::input::pad;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::rules::cancels::SpecialPress;

/// A button is kept with a strength above this, the strength above which
/// it picks a move.
pub(super) const HELD_ABOVE: u8 = 0x10;

/// A player's button pressed while the fighter could not act, kept until it
/// can.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptButton {
    /// The strengths of the punch and the kick, 0 for none.
    pub punch: u8,
    pub kick: u8,
    /// The directions held with it.
    pub held: u8,
    /// The commands done by then, in the order of the player's trackers:
    /// the Tatsumaki's, the Shoryuken's, the Hadoken's.
    pub commands_done: [bool; MOST_COMMANDS],
    /// The frames it has been kept, from 1.
    pub age: u8,
    /// With cancels, the stick and the commands done when it was pressed,
    /// if it fired a special then.
    pub special_press: Option<SpecialPress>,
}

crate::canonical::canonical_struct!(KeptButton, "KeptButton.v3", {
    punch, kick, held, commands_done, age, special_press,
});

impl KeptButton {
    fn strength(&self, button: Button) -> u8 {
        match button {
            Button::Punch => self.punch,
            Button::Kick => self.kick,
        }
    }
}

impl Bus<'_> {
    /// Forget every kept press.
    pub(super) fn forget_kept_buttons(&mut self) {
        self.rules.recovery_buffer = Default::default();
    }

    pub(super) fn clear_recovery_buffer(&mut self, id: PlayerId) {
        self.rules.recovery_buffer[self.place_of(id)] = None;
    }

    /// Which of the player's commands are done.
    fn commands_done(&self, id: PlayerId) -> [bool; MOST_COMMANDS] {
        std::array::from_fn(|k| self.command_done(id, k))
    }

    /// A frame in which the fighter cannot act: keep the button pressed in
    /// it, and count how old a kept one is.
    pub(super) fn keep_button(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        let window = self.fixes.recovery_buffer_window;
        if !self.fixes.recovery_input_buffer || window == 0 {
            self.clear_recovery_buffer(id);
            return;
        }
        if !self.is_in_recovery_or_stun(me) {
            return;
        }
        let kept = self.rules.recovery_buffer[self.place_of(id)].take();
        let kept = kept.and_then(|mut kept| {
            kept.age = kept.age.saturating_add(1);
            if kept.age > window {
                return None;
            }
            for (done, now) in kept.commands_done.iter_mut().zip(self.commands_done(id)) {
                *done |= now;
            }
            let fires = |button| {
                kept.strength(button) > HELD_ABOVE
                    && self.special_ready_toward(id, me, held, button)
            };
            if Button::BOTH.into_iter().any(fires) {
                kept.held = held;
            }
            Some(kept)
        });
        self.rules.recovery_buffer[self.place_of(id)] = kept;
        let [punch, kick] = Button::BOTH.map(|button| self.player(id).strength(button));
        if punch > HELD_ABOVE || kick > HELD_ABOVE {
            let fires = |button, strength| strength > HELD_ABOVE && self.special_ready_toward(id, me, held, button);
            let special_press = (self.fixes.cancels && (fires(Button::Punch, punch) || fires(Button::Kick, kick)))
                .then(|| SpecialPress { held, commands_done: self.commands_done(id) });
            self.rules.recovery_buffer[self.place_of(id)] = Some(KeptButton {
                punch,
                kick,
                held,
                commands_done: self.commands_done(id),
                age: 1,
                special_press,
            });
            self.clear_latches(id);
        }
    }

    /// The first frame in which the fighter can act: give a kept button back
    /// with its commands, unless another is pressed. Returns the stick to
    /// act on: as it is held, or as it was when that fires the special, or
    /// when it is let go or up now.
    pub(super) fn take_kept_button(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> u8 {
        let Some(kept) = self.rules.recovery_buffer[self.place_of(id)].take() else {
            return held;
        };
        let pressed = |button| self.player(id).strength(button) > HELD_ABOVE;
        if !self.fixes.recovery_input_buffer
            || kept.age > self.fixes.recovery_buffer_window
            || Button::BOTH.into_iter().any(pressed)
        {
            return held;
        }
        for button in Button::BOTH {
            if kept.strength(button) > HELD_ABOVE {
                *self.player_mut(id).strength_mut(button) = kept.strength(button);
            }
        }
        for (k, done) in kept.commands_done.into_iter().enumerate() {
            if done {
                self.tracker_mut(id, k).done = true;
            }
        }
        for button in Button::BOTH {
            if kept.strength(button) > HELD_ABOVE {
                for toward in [held, kept.held] {
                    if self.special_ready_toward(id, me, toward, button) {
                        return toward;
                    }
                }
            }
        }
        if (pad::RIGHT..=pad::DOWN_LEFT).contains(&held) {
            held
        } else if kept.held <= pad::DOWN_LEFT {
            kept.held
        } else {
            0
        }
    }
}
