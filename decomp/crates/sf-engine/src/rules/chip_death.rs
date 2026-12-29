//! Chip death (`OptionalFixes::chip_death`): with the balanced roster, a
//! guarded special cannot knock out, but with chip death it can, as the
//! original's always can.

use crate::fighter::Bus;
use crate::fighters::player::PlayerId;

impl Bus<'_> {
    /// What a guarded special takes of the player's health.
    pub(super) fn chip(&self, target: PlayerId, quarters: u8) -> u8 {
        let health = self.player(target).health.points();
        if !self.fixes.balanced_roster || self.fixes.chip_death || health == 0 {
            return quarters;
        }
        (health - 1).min(quarters as u16) as u8
    }
}
