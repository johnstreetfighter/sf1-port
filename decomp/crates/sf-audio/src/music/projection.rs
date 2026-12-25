//! The RAM projection: the music program's state in the
//! original's layout, for comparison with MAME's RAM dumps. Test code only,
//! behind the `projection` feature.
//!
//! The state is the RAM the program addresses, 0xc000-0xc5cf: the globals
//! from 0xc000, the channels at 0xc100 and their saved copy at 0xc300, and
//! the two effect slots at 0xc500 and 0xc580 with their channel records
//! (the second slot's end at 0xc5d0). The rest of RAM is the stack, which
//! grows down from 0xc800 and is never read again once SP is back there in
//! the idle loop, and bytes the program never addresses. No register
//! carries state from one interrupt to the next in the translation, and the
//! idle loop (0x0009) uses none. Pass 1's differential tests, which give
//! each routine random registers at entry, check that no original routine
//! reads one it has not loaded.

use super::MusicCpu;

/// The end of the state region, as an offset from 0xc000.
pub const STATE_END: usize = (super::STACK_SPACE - super::layout::RAM_START) as usize;

/// The music program's state: RAM 0xc000..0xc000 + [`STATE_END`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    pub ram: Vec<u8>,
}

impl Projection {
    /// The state region of a full RAM image (0xc000-0xc7ff), such as a
    /// reference checkpoint's `ram_*_music.bin`.
    pub fn from_ram(ram: &[u8]) -> Projection {
        assert_eq!(ram.len(), 0x800, "a music RAM image is 2 KiB");
        Projection {
            ram: ram[..STATE_END].to_vec(),
        }
    }

    /// The addresses whose bytes differ, with this and the other value.
    pub fn differences(&self, other: &Projection) -> Vec<(u16, u8, u8)> {
        (0..STATE_END)
            .filter(|&i| self.ram[i] != other.ram[i])
            .map(|i| (0xc000 + i as u16, self.ram[i], other.ram[i]))
            .collect()
    }
}

impl MusicCpu {
    /// The translation's state in the original's layout. The
    /// translation keeps no stack, so everything past the state region
    /// stays as power-on cleared it; that is checked here.
    pub fn project(&self) -> Projection {
        assert!(
            self.ram[STATE_END..].iter().all(|&b| b == 0),
            "the translation wrote RAM outside the state region"
        );
        Projection::from_ram(&self.ram)
    }
}
