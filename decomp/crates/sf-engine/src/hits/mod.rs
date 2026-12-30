//! The hits: whether a fighter's attack or a projectile
//! touches the other fighter, whether it is guarded, and what it does: the
//! points, the health it takes, the move the fighter hit goes into.
//!
//! What an attack does is in the ROM: a frame that can hit names a hit
//! function, one of 101 near-copies of a few shapes ([`attacks`]), and each
//! has its damage entries ([`damage`]).

pub(crate) mod attacks;
mod boxes;
mod damage;
mod options;
pub(crate) mod projectiles;

pub(crate) use attacks::reach as attack_reach;
pub(crate) use damage::{FIRST_KNOCK_OUT, 
    read_damage, reaction_numbers, reaction_streams, record, records_of,
    ENTRY_SIZE as DAMAGE_ENTRY_SIZE,
};
pub(crate) use projectiles::{becomes as effect_becomes, reach as effect_reach, EFFECTS_MADE as PROJECTILE_EFFECTS, MEETING_BECOMES};

use crate::fighter::Bus;
use crate::flow::layout::STAGES;
use crate::rom::Rom;

/// Where a hit can take a fight, for the check at load ([`crate::known`]):
/// the effects it can make, the streams it can go on with, the damage
/// entries it can take, and the animations it can start.
#[derive(Default)]
pub(crate) struct HitReach {
    pub(crate) templates: Vec<u32>,
    pub(crate) streams: Vec<u32>,
    pub(crate) entries: Vec<u32>,
    pub(crate) animations: Vec<u32>,
}

/// Every damage entry [`Bus::guarded_entry`] can give for these.
fn guarded_entries(rom: Rom<'_>, offsets: u32, full: u32) -> impl Iterator<Item = u32> + '_ {
    let by_country = (0..u32::from(STAGES))
        .map(move |stage| rom.byte(offsets + stage))
        .filter(|&offset| offset != 0)
        .map(move |offset| full + u32::from(offset));
    std::iter::once(full + damage::ENTRY_SIZE).chain(by_country)
}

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
