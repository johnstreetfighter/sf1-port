//! The tables the CPU decides by, copied from the ROM before each round.
//! Most are a choice for each roll of a random number.

use super::range::RANGE_COUNT;
use crate::canonical::canonical_struct;
use crate::fighters::values::{Action, Move};
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// The choices of each roll.
pub(super) const ROLLS: usize = 16;

/// Whether to look for another range: this if so.
pub(crate) const CHANGE: u8 = 0x40;
/// Whether to see an attack: this if so.
pub(crate) const READ: u8 = 0x20;

/// The bytes the ROM has for the ranges, the limits, a deed for each roll,
/// and the attacks of a range.
pub(super) const RANGES_SIZE: usize = 2 * RANGE_COUNT;
pub(super) const LIMITS_SIZE: usize = 2 * 3;
pub(super) const DEEDS_SIZE: usize = ROLLS * Deed::SIZE;
pub(super) const ATTACKS_SIZE: usize = 3 * DEEDS_SIZE;

/// A band of distances, both ends in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Band {
    pub(crate) near: u8,
    pub(crate) far: u8,
}

canonical_struct!(Band, "Band.v1", { near, far });

impl Band {
    pub(super) fn contains(self, distance: u16) -> bool {
        (u16::from(self.near)..=u16::from(self.far)).contains(&distance)
    }
}

/// The moves of a free CPU by how far the player is from the far end of the
/// range in use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MovesByDistance {
    pub(crate) close: [Move; ROLLS],
    pub(crate) middle: [Move; ROLLS],
    pub(crate) far: [Move; ROLLS],
}

canonical_struct!(MovesByDistance, "MovesByDistance.v1", { close, middle, far });

/// A move of a CPU that has been hit, and the wait after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MoveWhenHit {
    pub(crate) mv: Move,
    pub(crate) wait: u8,
}

canonical_struct!(MoveWhenHit, "MoveWhenHit.v1", { mv, wait });

/// Something the CPU can do at a move's end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Deed {
    /// The address of the stream to go on with.
    pub(crate) stream: u32,
    pub(crate) action: Action,
    pub(crate) mv: Move,
    /// The sound of a miss; in an answer that is no jump, the wait after it.
    pub(crate) miss_sound_or_wait: u8,
    pub(crate) landing_sound: u8,
}

canonical_struct!(Deed, "Deed.v1", { stream, action, mv, miss_sound_or_wait, landing_sound });

impl Deed {
    /// Its bytes, which begin with the stream.
    pub(super) const SIZE: usize = 8;

    fn from_bytes(bytes: &[u8]) -> Self {
        let &[a, b, c, d, action, mv, miss_sound_or_wait, landing_sound] = bytes else {
            panic!("a deed of {} bytes", bytes.len())
        };
        Deed {
            stream: u32::from_be_bytes([a, b, c, d]),
            action: Action(action),
            mv: Move(mv),
            miss_sound_or_wait,
            landing_sound,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn to_bytes(self) -> [u8; Self::SIZE] {
        let [a, b, c, d] = self.stream.to_be_bytes();
        let Deed {
            action,
            mv,
            miss_sound_or_wait,
            landing_sound,
            ..
        } = self;
        [
            a,
            b,
            c,
            d,
            action.0,
            mv.0,
            miss_sound_or_wait,
            landing_sound,
        ]
    }
}

/// A deed for each roll.
pub(crate) type Deeds = [Deed; ROLLS];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OpponentTables {
    /// Which range to use, a number for each roll; and the ranges.
    pub(crate) range_choices: [u8; ROLLS],
    pub(crate) ranges: [Band; RANGE_COUNT],
    /// How far off the range's far end counts as close to it, and as not
    /// far. The last limit is copied and never read.
    pub(crate) near_limit: u16,
    pub(crate) middle_limit: u16,
    pub(crate) unread_limit: u16,
    pub(crate) moves: MovesByDistance,
    pub(crate) moves_when_hit: [MoveWhenHit; ROLLS],
    /// Whether to look for another range: [`CHANGE`] if so.
    pub(crate) range_changes: [u8; ROLLS],
    /// Whether to see an attack: [`READ`] if so.
    pub(crate) reads: [u8; ROLLS],
    /// The answers to an attack from the air or standing, and to a crouching
    /// one.
    pub(crate) high_answers: Deeds,
    pub(crate) low_answers: Deeds,
    /// The attacks for each range, and in it for the player's three
    /// postures.
    pub(crate) attacks: [[Deeds; 3]; RANGE_COUNT],
}

canonical_struct!(OpponentTables, "OpponentTables.v1", {
    range_choices, ranges, near_limit, middle_limit, unread_limit, moves,
    moves_when_hit, range_changes, reads, high_answers, low_answers, attacks,
});

// Each part from the ROM's bytes for it.

pub(super) fn bands(bytes: &[u8; RANGES_SIZE]) -> [Band; RANGE_COUNT] {
    std::array::from_fn(|k| Band {
        near: bytes[2 * k],
        far: bytes[2 * k + 1],
    })
}

pub(super) fn limits(bytes: &[u8; LIMITS_SIZE]) -> [u16; 3] {
    std::array::from_fn(|k| u16::from_be_bytes([bytes[2 * k], bytes[2 * k + 1]]))
}

pub(super) fn moves(bytes: &[u8; 3 * ROLLS]) -> MovesByDistance {
    let part = |k: usize| std::array::from_fn(|roll| Move(bytes[k * ROLLS + roll]));
    MovesByDistance {
        close: part(0),
        middle: part(1),
        far: part(2),
    }
}

pub(super) fn moves_when_hit(bytes: &[u8; 2 * ROLLS]) -> [MoveWhenHit; ROLLS] {
    std::array::from_fn(|k| MoveWhenHit {
        mv: Move(bytes[2 * k]),
        wait: bytes[2 * k + 1],
    })
}

pub(super) fn deeds(bytes: &[u8; DEEDS_SIZE]) -> Deeds {
    std::array::from_fn(|k| Deed::from_bytes(&bytes[Deed::SIZE * k..][..Deed::SIZE]))
}

/// The attacks of a range, for the player's three postures.
pub(super) fn attacks(bytes: &[u8; ATTACKS_SIZE]) -> [Deeds; 3] {
    let part = |k: usize| bytes[DEEDS_SIZE * k..].first_chunk().expect("a posture's");
    std::array::from_fn(|k| deeds(part(k)))
}

/// Where the original keeps the tables, one after the other.
#[cfg(any(test, feature = "projection"))]
const FIRST: u32 = 0xffc058;
#[cfg(any(test, feature = "projection"))]
const SIZE: usize = ROLLS
    + RANGES_SIZE
    + LIMITS_SIZE
    + 3 * ROLLS
    + 2 * ROLLS
    + 2 * ROLLS
    + 2 * DEEDS_SIZE
    + RANGE_COUNT * ATTACKS_SIZE;

impl OpponentTables {
    /// The tables from their bytes, in the original's order.
    #[cfg(any(test, feature = "projection"))]
    fn from_bytes(bytes: &[u8; SIZE]) -> Self {
        fn take<'a, const N: usize>(rest: &mut &'a [u8]) -> &'a [u8; N] {
            let (first, after) = rest.split_first_chunk().expect("the tables' bytes");
            *rest = after;
            first
        }
        let rest = &mut &bytes[..];
        let range_choices = *take(rest);
        let ranges = bands(take(rest));
        let [near_limit, middle_limit, unread_limit] = limits(take(rest));
        OpponentTables {
            range_choices,
            ranges,
            near_limit,
            middle_limit,
            unread_limit,
            moves: moves(take(rest)),
            moves_when_hit: moves_when_hit(take(rest)),
            range_changes: *take(rest),
            reads: *take(rest),
            high_answers: deeds(take(rest)),
            low_answers: deeds(take(rest)),
            attacks: std::array::from_fn(|_| attacks(take(rest))),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.range_choices.to_vec();
        bytes.extend(self.ranges.iter().flat_map(|r| [r.near, r.far]));
        for limit in [self.near_limit, self.middle_limit, self.unread_limit] {
            bytes.extend(limit.to_be_bytes());
        }
        let MovesByDistance { close, middle, far } = self.moves;
        bytes.extend([close, middle, far].as_flattened().iter().map(|mv| mv.0));
        bytes.extend(self.moves_when_hit.iter().flat_map(|m| [m.mv.0, m.wait]));
        bytes.extend([self.range_changes, self.reads].concat());
        let answers = self.high_answers.iter().chain(&self.low_answers);
        let attacks = self.attacks.as_flattened().as_flattened();
        bytes.extend(answers.chain(attacks).flat_map(|deed| deed.to_bytes()));
        bytes
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        OpponentTables::from_bytes(&image::bytes(work, FIRST))
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        image::set(work, FIRST, &self.to_bytes());
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        (FIRST..FIRST + SIZE as u32).contains(&address)
    }
}

#[cfg(test)]
mod tests {
    use super::{OpponentTables, SIZE};

    #[test]
    fn the_tables_go_back_to_the_bytes_they_came_from() {
        let bytes: [u8; SIZE] = std::array::from_fn(|i| (i * 7 + i / 256) as u8);
        assert_eq!(OpponentTables::from_bytes(&bytes).to_bytes(), bytes);
    }
}
