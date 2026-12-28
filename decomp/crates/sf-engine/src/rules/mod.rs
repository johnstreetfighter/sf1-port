//! Our rules: a layer the engine calls at named points, in place of checks
//! inside the 1987 routines (ADR-0042). The layer keeps its own state,
//! saved and hashed with the game's. With no rule on, a point does nothing
//! and the fight is the 1987 fight.
//!
//! The points, each a method here:
//! - a round's fight begins ([`Bus::rules_round_begins`]);
//! - a frame in which a person's fighter cannot act
//!   ([`Bus::rules_cannot_act`]);
//! - each frame in which he can, his first free frame among them, before
//!   his stick and buttons are acted on ([`Bus::rules_can_act`]);
//! - a frame in which he is knocked out ([`Bus::rules_knocked_out`]).
//!
//! A rule is a module here, its state a field of [`RulesState`]. It is
//! switched on by the match's configuration.

mod recovery_buffer;

pub use recovery_buffer::KeptButton;

use crate::config::OptionalFixes;
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;

/// What the rules keep from frame to frame. Each place is for P1, P2 and
/// the CPU's fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RulesState {
    /// The press the recovery input buffer keeps
    /// ([`OptionalFixes::recovery_input_buffer`]).
    pub recovery_buffer: [Option<KeptButton>; 3],
}

crate::canonical::canonical_struct!(RulesState, "RulesState.v1", { recovery_buffer });

impl RulesState {
    /// Forget what belongs to the rules that are off.
    pub(crate) fn drop_unused(&mut self, fixes: &OptionalFixes) {
        if !fixes.recovery_input_buffer {
            self.recovery_buffer = Default::default();
        }
    }
}

impl Bus<'_> {
    /// A round's fight begins, as the original forgets the buttons pressed
    /// before it: a kept press is forgotten too.
    pub(crate) fn rules_round_begins(&mut self) {
        self.forget_kept_buttons();
    }

    /// A frame in which the player's fighter cannot act.
    pub(crate) fn rules_cannot_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        self.keep_button(id, me, held);
    }

    /// A frame in which the player's fighter can act, before his stick and
    /// buttons are: the stick to act on.
    pub(crate) fn rules_can_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> u8 {
        self.take_kept_button(id, me, held)
    }

    /// A frame in which the player's fighter is knocked out.
    pub(crate) fn rules_knocked_out(&mut self, id: PlayerId) {
        self.clear_recovery_buffer(id);
    }
}
