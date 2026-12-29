//! Lenient commands ([`OptionalFixes::lenient_command_trackers`]): a
//! command's motion is given its window of frames, not the original's 18;
//! a finished command lasts its grace after its last direction is let go,
//! where the original ends it on that frame; the Shoryuken's motion takes
//! its diagonals; a done special fires from any direction but up; and a
//! crouched command ends at once, where the original waits for the stick
//! to leave down-forward.
//!
//! [`OptionalFixes::lenient_command_trackers`]: crate::config::OptionalFixes::lenient_command_trackers

use crate::fighter::Bus;
use crate::fighter_data::{Command, Fires};
use crate::fighters::commands::{HELD, STICK};
use crate::fighters::input::pad;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;

/// The directions as the commands have them.
mod toward {
    pub(super) const FORWARD: u8 = 2;
    pub(super) const DOWN: u8 = 5;
    pub(super) const DOWN_FORWARD: u8 = 6;
    pub(super) const DOWN_BACK: u8 = 7;
}

impl Bus<'_> {
    /// Whether the button fires a special with the stick held `toward`: with
    /// lenient commands any it has done, with the stick anywhere but up;
    /// otherwise one whose last direction is held.
    pub(super) fn special_ready_toward(&self, id: PlayerId, me: FighterSlot, toward: u8, button: Button) -> bool {
        let [forward, back, down_forward, _] = STICK[usize::from(self.fighter(me).faces_left())];
        self.commands(id).into_iter().any(|(k, command)| {
            let last = match command.fires {
                Fires::Back => back,
                Fires::DownForward => down_forward,
                Fires::Forward => forward,
            };
            command.button == button
                && self.command_done(id, k)
                && if self.fixes.lenient_command_trackers { toward <= pad::DOWN_LEFT } else { toward == last }
        })
    }

    /// The special a button fires from any direction: of two done, the one
    /// let go of last; if neither is, one fired crouched forward (the
    /// Shoryuken) with the stick held down-forward, else one fired walking
    /// forward (the Hadoken).
    pub(super) fn lenient_special(&self, id: PlayerId, me: FighterSlot, button: Button) -> Option<Move> {
        let ages = self.rules.tracker_release_age[self.place_of(id)];
        let [_, _, down_forward, _] = STICK[usize::from(self.fighter(me).faces_left())];
        let first = if self.pad_directions(id) == down_forward { Fires::DownForward } else { Fires::Forward };
        self.commands(id)
            .into_iter()
            .filter(|&(k, c)| c.button == button && self.command_done(id, k))
            .min_by_key(|&(k, c)| (ages[k], c.fires != first))
            .map(|(_, c)| c.special)
    }

    /// Whether `direction` is the command's one for `stage`. The
    /// Shoryuken's motion has more than one for each: down-forward for
    /// forward, down-back for down, and forward for down-forward, unless
    /// that ends a Hadoken's.
    fn makes_leniently(&self, id: PlayerId, command: &Command, stage: u8, direction: u8) -> bool {
        if command.directions != Command::SHORYUKEN_MOTION {
            return direction == command.directions[usize::from(stage)].code();
        }
        match (stage, direction) {
            (0, toward::FORWARD | toward::DOWN_FORWARD) => true,
            (1, toward::DOWN | toward::DOWN_BACK) => true,
            (2, toward::DOWN_FORWARD) => true,
            (2, toward::FORWARD) => (self.commands(id).into_iter())
                .filter(|(_, c)| c.directions == Command::HADOKEN_MOTION)
                .all(|(k, _)| self.tracker(id, k).stage < 2),
            _ => false,
        }
    }

    /// Follow a command for a frame, leniently.
    pub(super) fn track_leniently(&mut self, id: PlayerId, k: usize, command: &Command, direction: u8) {
        let tracker = *self.tracker(id, k);
        let stage = tracker.stage;
        let slot = self.place_of(id);
        let window = self.fixes.command_tracker_window;
        let count = tracker.frames;
        match stage {
            1 | 2 => {
                if self.makes_leniently(id, command, stage, direction) {
                    self.tracker_mut(id, k).stage = stage + 1;
                    if stage + 1 == HELD {
                        self.tracker_mut(id, k).done = true;
                        self.rules.tracker_release_age[slot][k] = 0;
                    }
                }
            }
            HELD if count >= window => {}
            HELD => {
                let age = self.rules.tracker_release_age[slot][k];
                let next = age.saturating_add(1);
                if self.makes_leniently(id, command, HELD - 1, direction) {
                    self.rules.tracker_release_age[slot][k] = 0;
                } else if next > self.fixes.command_release_grace {
                    self.clear_command(id, k);
                    return;
                } else {
                    self.rules.tracker_release_age[slot][k] = next;
                }
            }
            _ => {
                if self.makes_leniently(id, command, 0, direction) {
                    let tracker = self.tracker_mut(id, k);
                    tracker.stage = stage.wrapping_add(1);
                    tracker.frames = 0;
                }
                return;
            }
        }
        if count >= window {
            self.clear_command(id, k);
        } else {
            self.tracker_mut(id, k).frames = count.wrapping_add(1);
        }
    }
}
