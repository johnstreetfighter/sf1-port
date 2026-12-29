//! No fireball slowdown (`OptionalFixes::disable_fireball_slowdown`): the
//! fight slows down after a projectile's hit only when it knocks out.

use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;

impl Bus<'_> {
    /// Whether the fight slows down after the fighter's projectile hits.
    pub(super) fn slows_after_projectile(&self, me: FighterSlot) -> bool {
        let knocked_out = !self.has_health(self.opponent_of(me));
        !self.fixes.disable_fireball_slowdown || knocked_out
    }
}
