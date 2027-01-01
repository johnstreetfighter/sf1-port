//! What the balanced roster changes of a fighter, as his own data: his
//! moves as they begin, his frames as they load, the health his attacks
//! take, and the stun of a strike of his. The fight reads it with the fix
//! `balanced_roster` on, and reads none of it with the fix off.
//!
//! The loader gives a fighter his from [`crate::balanced_roster`]'s tables,
//! which name the 1987 frames and damage entries by where the ROM has them:
//! each frame and entry of his that the tables name, by his own place for
//! it. A fighter built for a player's side keeps the changes of his moves'
//! headers, as the translation's bank fighters do, and his frames and
//! entries the tables name where his streams reach the ROM's.

use super::{AttackRoutine, Move, Place, TournamentFighter};
use crate::balanced_roster::{self, Box4};

/// What the balanced roster changes of a fighter.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Balanced {
    /// His moves, as each begins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starts: Vec<MoveStart>,
    /// His frames, as each loads, by its place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<FrameChange>,
    /// The health a hit of his takes, by its damage entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage: Vec<EntryDamage>,
    /// The health a hit of his takes as the CPU's, by his attack's
    /// behaviour.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cpu_hits: Vec<CpuHit>,
    /// A move's second strike, which has its own stun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_strike: Option<SecondStrike>,
}

/// A move as it begins: its first frame's hold, whether it cannot be hit,
/// and its boxes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveStart {
    pub mv: Move,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<u8>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub safe: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner: Option<Box4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outer: Option<Box4>,
}

/// A frame as it loads: its boxes, its body's reach to the front, its
/// hold, the flags it gains, and whether it loses its safety from hits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameChange {
    pub frame: Place,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner: Option<Box4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outer: Option<Box4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Box4>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_front: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub adds_flags: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hittable: bool,
    /// Whether a jump's time in the air, reckoned ahead, takes its hold.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_air: bool,
}

/// The health a hit takes from a damage entry of his, by its index among
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryDamage {
    pub entry: u16,
    pub damage: u8,
}

/// The health an attack of his takes as the CPU's: in the inner box, and
/// in any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuHit {
    pub routine: AttackRoutine,
    pub inner: u8,
    pub outer: u8,
}

/// The second strike of the move `mv`: its frames after `after`, or with
/// none every frame of the move, take their own stun.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecondStrike {
    pub mv: Move,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Place>,
    pub hit: u8,
    pub block: u8,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl Balanced {
    /// Whether it changes nothing.
    pub fn changes_nothing(&self) -> bool {
        *self == Balanced::default()
    }

    /// The fighter's, as the loader reads him: `frames` gives each of his
    /// frames' places and where the ROM has it, `place` his place for an
    /// entry at a ROM address, `entry` his damage entry's index for an
    /// entry at one, and `routines` his attacks' behaviours. `from_rom` is
    /// whether the ROM has his moves' table, as it has the twelve's.
    pub(crate) fn of(
        fighter: TournamentFighter,
        from_rom: bool,
        frames: impl Iterator<Item = (u32, Place)>,
        place: impl Fn(u32) -> Option<Place>,
        entry: impl Fn(u32) -> Option<u16>,
        routines: impl Iterator<Item = AttackRoutine>,
    ) -> Balanced {
        let starts = balanced_roster::move_starts(fighter, from_rom)
            .map(|s| MoveStart { mv: s.mv, hold: s.hold, safe: s.safe, inner: s.inner, outer: s.outer })
            .collect();
        let mut frames: Vec<FrameChange> = frames
            .filter_map(|(address, frame)| {
                let c = balanced_roster::frame_row(address)?;
                Some(FrameChange {
                    frame,
                    inner: c.inner,
                    outer: c.outer,
                    attack: c.attack,
                    body_front: c.body_front,
                    hold: c.hold,
                    adds_flags: c.adds_flags,
                    hittable: c.hittable,
                    in_air: c.in_air,
                })
            })
            .collect();
        frames.sort_by_key(|c| c.frame);
        let damage = balanced_roster::entry_damage()
            .filter_map(|(at, damage)| Some(EntryDamage { entry: entry(at)?, damage }))
            .collect();
        let cpu_hits = routines
            .filter_map(|routine| {
                let (inner, outer) = balanced_roster::cpu_damage(routine)?;
                Some(CpuHit { routine, inner, outer })
            })
            .collect();
        let second_strike = balanced_roster::second_strike(fighter).map(|s| SecondStrike {
            mv: s.mv,
            after: place(s.after),
            hit: s.stun.hit,
            block: s.stun.block,
        });
        Balanced { starts, frames, damage, cpu_hits, second_strike }
    }

    /// The change of his move `mv` as it begins.
    pub(crate) fn start(&self, mv: Move) -> Option<&MoveStart> {
        self.starts.iter().find(|s| s.mv == mv)
    }

    /// The change of his frame at `frame` as it loads.
    pub(crate) fn frame(&self, frame: Place) -> Option<&FrameChange> {
        self.frames.iter().find(|c| c.frame == frame)
    }

    /// The health a hit from his damage entry `entry` takes.
    pub(crate) fn entry_damage(&self, entry: u16) -> Option<u8> {
        self.damage.iter().find(|d| d.entry == entry).map(|d| d.damage)
    }

    /// The health his attack with the behaviour `routine` takes as the
    /// CPU's, in the inner box and in any other.
    pub(crate) fn cpu_hit(&self, routine: AttackRoutine) -> Option<(u8, u8)> {
        self.cpu_hits.iter().find(|h| h.routine == routine).map(|h| (h.inner, h.outer))
    }

    /// His second strike, if the frame at `at` of his move `mv` is one.
    pub(crate) fn second_strike_at(&self, mv: Move, at: Option<Place>) -> Option<&SecondStrike> {
        let s = self.second_strike.as_ref().filter(|s| s.mv == mv)?;
        match (s.after, at) {
            (None, _) => Some(s),
            (Some(after), Some(at)) => (at.stream == after.stream && at.entry > after.entry).then_some(s),
            (Some(_), None) => None,
        }
    }
}
