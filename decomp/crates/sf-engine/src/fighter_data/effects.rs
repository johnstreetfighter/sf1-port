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

/// An effect of a fighter's, by what it is. A file names it as written
/// here: `Hadoken`, or `Own(0)` for one of his own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    /// One of a fighter's own, which no fighter of 1987 has (ADR-0049),
    /// by its number among his.
    Own(u8),
}

impl EffectName {
    /// The names of the 1987 game's effects, as a file writes them.
    const WRITTEN: [(EffectName, &'static str); 9] = [
        (EffectName::Hadoken, "Hadoken"),
        (EffectName::TigerShot, "TigerShot"),
        (EffectName::SilentEffect, "SilentEffect"),
        (EffectName::Smoke, "Smoke"),
        (EffectName::SteepShuriken, "SteepShuriken"),
        (EffectName::MiddleShuriken, "MiddleShuriken"),
        (EffectName::FlatShuriken, "FlatShuriken"),
        (EffectName::Explosion, "Explosion"),
        (EffectName::SpentShuriken, "SpentShuriken"),
    ];
}

impl std::fmt::Display for EffectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EffectName::Own(number) => write!(f, "Own({number})"),
            name => {
                let written = Self::WRITTEN.iter().find(|(n, _)| n == name).map_or("", |&(_, w)| w);
                f.write_str(written)
            }
        }
    }
}

impl std::str::FromStr for EffectName {
    type Err = String;
    fn from_str(written: &str) -> Result<Self, String> {
        if let Some(number) = written.strip_prefix("Own(").and_then(|rest| rest.strip_suffix(')')) {
            return number.parse().map(EffectName::Own).map_err(|_| format!("no effect is named {written}"));
        }
        Self::WRITTEN.iter().find(|&&(_, w)| w == written).map(|&(name, _)| name).ok_or_else(|| format!("no effect is named {written}"))
    }
}

impl serde::Serialize for EffectName {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for EffectName {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let written = String::deserialize(from)?;
        written.parse().map_err(serde::de::Error::custom)
    }
}

/// What an effect does when it touches its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OnTarget {
    /// What one of the game's routines does.
    Rom(EffectRoutine),
    /// A projectile of the fighter's own (ADR-0049): as the Hadoken's hit,
    /// it becomes `becomes` where it is and lands the damage at `hit`, or
    /// on a guard at `chip`, by their places in his damage. It cuts its
    /// thrower's hold short only with `ends_hold`, and never slows the
    /// fight.
    Lands { hit: u16, chip: u16, becomes: EffectName, ends_hold: bool },
    /// What the routine does, and then, when it has put the target into a
    /// hit's move, its thrower scores the points of the entry at `score`,
    /// a place in his damage.
    Scores { routine: EffectRoutine, score: u16 },
}

/// What an effect does when it touches the target's attack box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OnAttack {
    Rom(EffectRoutine),
    /// As the Hadoken's is put out, but into this, where it is, and its
    /// thrower's hold left alone.
    BreaksUp(EffectName),
}

/// What an effect does when it meets another projectile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OnProjectile {
    Rom(MeetingRoutine),
    /// Both end, as two Hadokens do, this one into this, where it is.
    BreaksUp(EffectName),
}

impl OnTarget {
    /// The game's routine it runs, if it runs one.
    pub(crate) fn routine(self) -> Option<EffectRoutine> {
        match self {
            OnTarget::Rom(routine) | OnTarget::Scores { routine, .. } => Some(routine),
            OnTarget::Lands { .. } => None,
        }
    }
}

impl EffectTemplate {
    /// The effects its own rules make it into (ADR-0049).
    pub(crate) fn becomes(&self) -> impl Iterator<Item = EffectName> {
        let on_target = match self.on_target {
            Some(OnTarget::Lands { becomes, .. }) => Some(becomes),
            _ => None,
        };
        let on_attack = match self.on_attack {
            Some(OnAttack::BreaksUp(becomes)) => Some(becomes),
            _ => None,
        };
        let on_projectile = match self.on_projectile {
            Some(OnProjectile::BreaksUp(becomes)) => Some(becomes),
            _ => None,
        };
        [on_target, on_attack, on_projectile].into_iter().flatten()
    }

    /// The places in its fighter's damage its own rules land or score.
    pub(crate) fn damage_places(&self) -> Vec<u16> {
        match self.on_target {
            Some(OnTarget::Lands { hit, chip, .. }) => vec![hit, chip],
            Some(OnTarget::Scores { score, .. }) => vec![score],
            Some(OnTarget::Rom(_)) | None => Vec::new(),
        }
    }
}

impl OnAttack {
    pub(crate) fn routine(self) -> Option<EffectRoutine> {
        match self {
            OnAttack::Rom(routine) => Some(routine),
            OnAttack::BreaksUp(_) => None,
        }
    }
}

impl OnProjectile {
    pub(crate) fn routine(self) -> Option<MeetingRoutine> {
        match self {
            OnProjectile::Rom(routine) => Some(routine),
            OnProjectile::BreaksUp(_) => None,
        }
    }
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
    pub on_target: Option<OnTarget>,
    pub on_attack: Option<OnAttack>,
    pub on_projectile: Option<OnProjectile>,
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
