//! Our rules: a layer the engine calls at named points, in place of checks
//! inside the 1987 routines (ADR-0042). The layer keeps its own state,
//! saved and hashed with the game's. With no rule on, a point does nothing
//! and the fight is the 1987 fight.
//!
//! The points, each a method here:
//! - a round's fight begins ([`Bus::rules_round_begins`]);
//! - a button's level is read, before the original's latch acts on it
//!   ([`Bus::rules_button_read`]);
//! - a player's strengths are forgotten ([`Bus::rules_strengths_forgotten`]);
//! - a command is tracked for a frame ([`Bus::rules_tracks_command`]), and
//!   a command ends ([`Bus::rules_command_ends`]), one crouched among them
//!   ([`Bus::rules_crouched_command_ends`]);
//! - a person's commands have been followed for the frame
//!   ([`Bus::rules_commands_followed`]);
//! - a frame in which his fighter cannot act ([`Bus::rules_cannot_act`]);
//! - each frame in which he can, his first free frame among them, before
//!   his stick and buttons are acted on ([`Bus::rules_can_act`]);
//! - a button picks his attack: the special a rule fires in its place
//!   ([`Bus::rules_attack_picked`]);
//! - a move begins from his walk ([`Bus::rules_move_from_walk`]);
//! - he has acted on his stick and buttons ([`Bus::rules_has_acted`]);
//! - his frame's input is done ([`Bus::rules_input_done`]);
//! - a frame in which he is knocked out ([`Bus::rules_knocked_out`]).
//!
//! A rule is a module here, its state a field of [`RulesState`]. It is
//! switched on by the match's configuration.

mod button_edges;
mod lenient_commands;
mod recovery_buffer;

pub use recovery_buffer::KeptButton;

use crate::config::OptionalFixes;
use crate::fighter::Bus;
use crate::fighter_data::{Command, MOST_COMMANDS};
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;
use crate::inputs::buttons::{ButtonLatch, LatchStep};

/// What the rules keep from frame to frame. Each place is for P1, P2 and
/// the CPU's fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RulesState {
    /// The press the recovery input buffer keeps
    /// ([`OptionalFixes::recovery_input_buffer`]).
    pub recovery_buffer: [Option<KeptButton>; 3],
    /// Whether the strength pressed, a punch's and a kick's for each, came
    /// from a button's release, kept while attacks on the press are on
    /// ([`OptionalFixes::positive_edge_attacks`]); only specials on the
    /// release mark one ([`OptionalFixes::negative_edge_specials`]).
    pub release_marks: [bool; 6],
    /// The frames since the last direction of a finished command was let
    /// go, in the order of the trackers
    /// ([`OptionalFixes::lenient_command_trackers`]).
    pub tracker_release_age: [[u8; MOST_COMMANDS]; 3],
}

crate::canonical::canonical_struct!(RulesState, "RulesState.v2", {
    recovery_buffer, release_marks, tracker_release_age,
});

impl RulesState {
    /// Forget what belongs to the rules that are off.
    pub(crate) fn drop_unused(&mut self, fixes: &OptionalFixes) {
        let new = Self::default();
        if !fixes.recovery_input_buffer {
            self.recovery_buffer = new.recovery_buffer;
        }
        if !fixes.positive_edge_attacks {
            self.release_marks = new.release_marks;
        }
        if !fixes.lenient_command_trackers {
            self.tracker_release_age = new.tracker_release_age;
        }
    }
}

impl Bus<'_> {
    /// A round's fight begins, as the original forgets the buttons pressed
    /// before it: a kept press is forgotten too.
    pub(crate) fn rules_round_begins(&mut self) {
        self.forget_kept_buttons();
    }

    /// A button's level is read: with attacks on the press, the rule steps
    /// the latch in place of the original.
    pub(crate) fn rules_button_read(&mut self, latch: ButtonLatch, button: u8) -> Option<LatchStep> {
        self.fixes.positive_edge_attacks.then(|| self.step_on_press(latch, button))
    }

    /// A player's strengths are forgotten: so is which a release gave.
    pub(crate) fn rules_strengths_forgotten(&mut self, id: PlayerId) {
        if self.fixes.positive_edge_attacks {
            self.clear_release_marks(id);
        }
    }

    /// A command is tracked for a frame: whether a rule tracked it, in
    /// place of the original.
    pub(crate) fn rules_tracks_command(&mut self, id: PlayerId, k: usize, command: &Command, direction: u8) -> bool {
        if !self.fixes.lenient_command_trackers {
            return false;
        }
        self.track_leniently(id, k, command, direction);
        true
    }

    /// A command ends.
    pub(crate) fn rules_command_ends(&mut self, id: PlayerId, k: usize) {
        if self.fixes.lenient_command_trackers {
            let slot = self.place_of(id);
            self.rules.tracker_release_age[slot][k] = 0;
        }
    }

    /// A crouched command ends: whether a rule ended it, in place of the
    /// original, which keeps its stage.
    pub(crate) fn rules_crouched_command_ends(&mut self, id: PlayerId, k: usize) -> bool {
        if !self.fixes.lenient_command_trackers {
            return false;
        }
        self.clear_command(id, k);
        true
    }

    /// A person's commands have been followed for the frame.
    pub(crate) fn rules_commands_followed(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        self.forget_released_strengths(id, me, held);
    }

    /// A frame in which the player's fighter cannot act.
    pub(crate) fn rules_cannot_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        self.keep_button(id, me, held);
    }

    /// A frame in which the player's fighter can act, before his stick and
    /// buttons are: the stick to act on.
    pub(crate) fn rules_can_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> u8 {
        self.forget_released_strengths(id, me, held);
        self.take_kept_button(id, me, held)
    }

    /// A button picks the player's attack: the special a rule fires in its
    /// place, if any.
    pub(crate) fn rules_attack_picked(&self, id: PlayerId, me: FighterSlot, button: Button) -> Option<Move> {
        self.fixes.lenient_command_trackers.then(|| self.lenient_special(id, me, button)).flatten()
    }

    /// A move begins from the player's walk, which ends his commands fired
    /// walking: with lenient commands, his crouched ones too.
    pub(crate) fn rules_move_from_walk(&mut self, id: PlayerId) {
        if self.fixes.lenient_command_trackers {
            self.clear_firing(id, &[crate::fighter_data::Fires::DownForward]);
        }
    }

    /// The player has acted on his stick and buttons.
    pub(crate) fn rules_has_acted(&mut self, id: PlayerId) {
        if self.fixes.positive_edge_attacks {
            self.clear_release_marks(id);
        }
    }

    /// The player's frame of input is done. The original forgets his
    /// strengths when he is in an attack; with attacks on the press, also
    /// when he is hit or held by a guard.
    pub(crate) fn rules_input_done(&mut self, id: PlayerId, me: FighterSlot) {
        if self.fixes.positive_edge_attacks && self.is_in_recovery_or_stun(me) {
            self.clear_latches(id);
        }
    }

    /// A frame in which the player's fighter is knocked out.
    pub(crate) fn rules_knocked_out(&mut self, id: PlayerId) {
        self.clear_recovery_buffer(id);
    }
}
