//! Walk cancel (`OptionalFixes::interruptible_walk_cycle`): a walk is left
//! at once, on any of its frames, and Ryu's and Ken's walk back begins where
//! he stands.

use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;

impl Bus<'_> {
    /// Ryu's and Ken's walk back starts 16 pixels back, which would take an
    /// attack begun with the stick held back out of range: with the rule,
    /// it starts where he stands. (Retsu's moves only by that step, so the
    /// CPU keeps it.)
    pub(super) fn walk_back_in_place(&mut self, e: FighterSlot, people: bool, mv: Move) {
        if self.fixes.interruptible_walk_cycle && mv == Move::WALK_BACK && people {
            self.fighter_mut(e).cells[0].x = 0;
        }
    }

    /// Whether the fighter, walking, may leave the walk on this frame.
    pub(super) fn cancels_walk(&self, me: FighterSlot) -> bool {
        let walking = self.fighter(me).is_busy() && self.fighter(me).mv.is_walk();
        self.fixes.interruptible_walk_cycle && walking
    }
}
