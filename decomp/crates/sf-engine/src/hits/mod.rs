//! The hits: whether a fighter's attack or a projectile
//! touches the other fighter, whether it is guarded, and what it does: the
//! points, the health it takes, the move the fighter hit goes into.
//!
//! What an attack does is in the ROM: a frame that can hit names a hit
//! function, one of 101 near-copies of a few shapes ([`attacks`]), and each
//! has its damage entries ([`damage`]).

mod attacks;
mod boxes;
mod damage;
mod options;
mod projectiles;

use crate::fighter::Bus;

/// The sound of a guarded attack.
const GUARD_SOUND: u16 = 8;

impl Bus<'_> {
    /// The damage entry of a guarded special, whose full hit has the entry
    /// `full`; None if it does nothing. Between two players it is the next
    /// entry; against the CPU `offsets` has how much further on it is, a
    /// byte for each country. The one past the last country is 0xff,
    /// kept deliberately: it is no entry, but no fight is there. So is what
    /// the others make of a guarded special: 8 points in the first two
    /// countries, 4 in the next two, none in Thailand (the fix is
    /// `balanced_roster`).
    fn guarded_entry(&self, offsets: u32, full: u32) -> Option<u32> {
        if self.chips_are_alike() {
            return Some(full + damage::ENTRY_SIZE);
        }
        match self.rb(offsets + self.game.play.stage as u32) {
            0 => None,
            offset => Some(full + offset as u32),
        }
    }
}
