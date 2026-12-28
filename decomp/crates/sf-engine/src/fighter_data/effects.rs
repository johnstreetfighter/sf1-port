//! A fighter's effects as typed data (ADR-0047): what his stream's calls
//! start (a Hadoken, a Tiger Shot, Geki's shurikens and smoke) and what
//! those turn into when they land (the explosion, a spent shuriken). Each
//! is a template, by name, and an animation it runs: frames that each show
//! a tile, move the effect and set its box, calls, and jumps.
//!
//! The effects every fight has whoever fights (the sparks of a hit, the
//! screens' planes and blocks, the ranking's cursor) are the game's, not a
//! fighter's, and are read from the ROM.

use crate::routines::{AnimationRoutine, EffectRoutine, MeetingRoutine};
use sf_video::scene::Sprite;

/// An effect of a fighter's, by what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum EffectName {
    Hadoken,
    TigerShot,
    /// One that makes no sound when it starts.
    SilentEffect,
    Smoke,
    /// Geki's three: the steepest, which comes down near him, the
    /// middle one, and the flattest.
    SteepShuriken,
    MiddleShuriken,
    FlatShuriken,
    /// What a projectile becomes when it lands or meets another.
    Explosion,
    /// What a shuriken becomes when it hits.
    SpentShuriken,
}

/// Where an effect is in a fighter's animations: which, and which entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectPlace {
    pub animation: u16,
    pub entry: u16,
}

/// An effect as it starts: its tile, its first frame's count, steps and
/// box, what it collides with and does then, its sound, and its animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectTemplate {
    pub sprite: Sprite,
    pub frames: u8,
    pub y_step: i8,
    pub x_step: i8,
    pub half_height: u8,
    pub half_width: u8,
    /// What it collides with, a bit each: the target (0x80), its attack
    /// (0x40), another projectile (0x20).
    pub collides: u8,
    /// The sound it starts with, 0 for none.
    pub sound: u8,
    pub animation: EffectPlace,
    /// What it does when it collides with each of the three. Only what it
    /// collides with has one.
    pub on_target: Option<EffectRoutine>,
    pub on_attack: Option<EffectRoutine>,
    pub on_projectile: Option<MeetingRoutine>,
}

/// A frame of an effect's animation: how many frames it stays, the low
/// byte of its attribute, its steps down and across in each, its box, and
/// its tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectFrame {
    pub frames: u8,
    pub attribute: u8,
    pub y_step: i8,
    pub x_step: i8,
    pub half_height: u8,
    pub half_width: u8,
    pub code: u16,
}

impl EffectFrame {
    /// A frame as its 8 bytes have it: its frames, the attribute's low
    /// byte, the steps down and across, the box, the tile.
    pub(crate) fn of_bytes(b: [u8; 8]) -> EffectFrame {
        EffectFrame {
            frames: b[0],
            attribute: b[1],
            y_step: b[2] as i8,
            x_step: b[3] as i8,
            half_height: b[4],
            half_width: b[5],
            code: u16::from_be_bytes([b[6], b[7]]),
        }
    }
}

/// An entry of an effect's animation. A jump goes to a frame; a loop's
/// start and end are calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EffectEntry {
    Frame(EffectFrame),
    Call { routine: AnimationRoutine, parameter: u8 },
    GoTo(EffectPlace),
    End,
}

/// An effect's animation.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub entries: Vec<EffectEntry>,
}

/// Where the fight keeps an effect in its animation: the ROM's address of
/// the entry, for an effect of the ROM's (a fighter the ROM loaded, whose
/// state keeps the original's bytes, or the game's own); or a place in the
/// animations of a fighter given from outside the ROM, by his place in the
/// book's given ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EffectAt {
    Rom(u32),
    Given { given: u8, place: EffectPlace },
}

impl Default for EffectAt {
    fn default() -> Self {
        EffectAt::Rom(0)
    }
}

impl EffectAt {
    /// The entry after this one, which is `size` bytes long in the ROM.
    pub(crate) fn after(self, size: u32) -> EffectAt {
        match self {
            EffectAt::Rom(address) => EffectAt::Rom(address.wrapping_add(size)),
            EffectAt::Given { given, place } => EffectAt::Given {
                given,
                place: EffectPlace { entry: place.entry.wrapping_add(1), ..place },
            },
        }
    }

    /// The address the original's bytes have: a place has none.
    pub(crate) fn address(self) -> u32 {
        match self {
            EffectAt::Rom(address) => address,
            EffectAt::Given { .. } => 0,
        }
    }
}

crate::canonical::canonical_struct!(EffectPlace, "EffectPlace.v1", { animation, entry });
crate::canonical::canonical_enum!(EffectAt, "EffectAt.v1"; Rom(address) => 0, Given { given, place } => 1);

impl EffectName {
    /// The effects of 1987's fighters, at their templates' addresses.
    const OF_1987: [(EffectName, u32); 9] = {
        use crate::fighters::calls::{HADOKEN_EFFECT, SHURIKEN_EFFECTS, SILENT_EFFECT, SMOKE_EFFECT, TIGER_SHOT_EFFECT};
        use crate::hits::projectiles::{EXPLOSION, SPENT_SHURIKEN};
        [
            (EffectName::Hadoken, HADOKEN_EFFECT),
            (EffectName::TigerShot, TIGER_SHOT_EFFECT),
            (EffectName::SilentEffect, SILENT_EFFECT),
            (EffectName::Smoke, SMOKE_EFFECT),
            (EffectName::SteepShuriken, SHURIKEN_EFFECTS[0]),
            (EffectName::MiddleShuriken, SHURIKEN_EFFECTS[1]),
            (EffectName::FlatShuriken, SHURIKEN_EFFECTS[2]),
            (EffectName::Explosion, EXPLOSION),
            (EffectName::SpentShuriken, SPENT_SHURIKEN),
        ]
    };

    /// The effect whose template the 1987 game has at `address`, if it is a
    /// fighter's.
    pub(crate) fn of_address(address: u32) -> Option<EffectName> {
        Self::OF_1987.iter().find(|&&(_, at)| at == address).map(|&(name, _)| name)
    }

    /// Where the 1987 game has its template.
    pub(crate) fn address(self) -> u32 {
        Self::OF_1987.iter().find(|&&(name, _)| name == self).map_or(0, |&(_, at)| at)
    }
}
