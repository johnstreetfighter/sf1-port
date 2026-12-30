//! The helpers the input handler and the rules (`crate::rules`) share:
//! forgetting a player's strengths and commands, and whether his fighter
//! is in an attack, hit, or held by a guard.

use crate::fighter_data::MOST_COMMANDS;
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;

impl Bus<'_> {
    pub(crate) fn clear_latches(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            *self.player_mut(id).strength_mut(button) = 0;
        }
        self.rules_strengths_forgotten(id);
    }

    /// End every tracker of the player's: past his fighter's commands too,
    /// so a fighter he changes to finds none done.
    pub(crate) fn clear_commands(&mut self, id: PlayerId) {
        for k in 0..MOST_COMMANDS {
            self.clear_command(id, k);
        }
    }

    /// Whether the fighter is in an attack, hit, or held by what it guarded
    /// from: in a move that is neither a walk, a jump nor a pose.
    pub(crate) fn is_in_recovery_or_stun(&self, me: FighterSlot) -> bool {
        let fighter = self.fighter(me);
        let poses = [Move::ENTER, Move::STANCE, Move::VICTORY];
        let mv = fighter.mv;
        fighter.is_busy() && !(poses.contains(&mv) || mv.is_walk() || mv.is_jump())
    }
}
