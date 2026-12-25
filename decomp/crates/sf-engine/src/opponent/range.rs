//! The range the CPU fights at, and what it keeps of its decisions.

use super::state::Band;
use crate::canonical::canonical_struct;
#[cfg(any(test, feature = "projection"))]
use crate::fighter::CPU_STRUCT;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// The ranges a CPU has.
pub(super) const RANGE_COUNT: usize = 3;

/// The range in use: a band of distances. The original has it in the CPU's
/// structure, where a person's has the commands' trackers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RangeRoll {
    pub(crate) band: Band,
    /// Which of the three ranges it is.
    pub(crate) number: u8,
    /// The calls to wait at a move's end.
    pub(crate) wait: u8,
    /// The next decision keeps the range. 0x80 and 0 are all the code
    /// writes (0x40ccc, 0x456fa).
    pub(crate) keep: bool,
}

canonical_struct!(RangeRoll, "RangeRoll.v2", { band, number, wait, keep });

#[cfg(any(test, feature = "projection"))]
const RANGE: u32 = CPU_STRUCT + 0x16;
#[cfg(any(test, feature = "projection"))]
const RANGE_LAST: u32 = RANGE + 3;
#[cfg(any(test, feature = "projection"))]
const KEEP_RANGE: u32 = CPU_STRUCT + 0x1b;
#[cfg(any(test, feature = "projection"))]
const KEEP: u8 = 0x80;

impl RangeRoll {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let [near, far, number, wait] = image::bytes(work, RANGE);
        RangeRoll {
            band: Band { near, far },
            number,
            wait,
            keep: image::byte(work, KEEP_RANGE) == KEEP,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        image::set(
            work,
            RANGE,
            &[self.band.near, self.band.far, self.number, self.wait],
        );
        image::set(work, KEEP_RANGE, &[if self.keep { KEEP } else { 0 }]);
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        matches!(address, RANGE..=RANGE_LAST | KEEP_RANGE)
    }
}
