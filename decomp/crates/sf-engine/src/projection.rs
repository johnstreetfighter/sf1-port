//! The RAM projection for the game program (docs/reference/ram-projection.md):
//! the translation's state written back into the original's layout, the work
//! RAM (0xff8000-0xffdfff) and the object RAM (0xffe000-0xffffff), for the
//! comparisons with MAME. Test code only: it is behind the `projection`
//! feature, which only the test tooling turns on.
//!
//! The game program is still in translation shape, so its state is these
//! bytes and the projection copies them. Pass 2 restructures the state;
//! the projection is then where it turns back into this layout, and the
//! comparisons that read it stay as they are.

/// The first address of the work RAM.
pub const WORK: u32 = 0xff_8000;
/// The first address of the object RAM.
pub const OBJECT: u32 = 0xff_e000;
/// The work RAM's length, 0xff8000-0xffdfff.
pub const WORK_LEN: usize = 0x6000;
/// The object RAM's length, 0xffe000-0xffffff.
pub const OBJECT_LEN: usize = 0x2000;

/// The game program's RAM in the original's layout, at the end of a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    /// 0xff8000-0xffdfff, indexed from 0xff8000.
    pub work: Vec<u8>,
    /// 0xffe000-0xffffff, indexed from 0xffe000.
    pub object: Vec<u8>,
}

impl Projection {
    pub(crate) fn new(work: &[u8], object: &[u8]) -> Projection {
        assert_eq!(work.len(), WORK_LEN, "the work RAM");
        assert_eq!(object.len(), OBJECT_LEN, "the object RAM");
        Projection {
            work: work.to_vec(),
            object: object.to_vec(),
        }
    }

    /// The whole 0xff8000-0xffffff image, the range of the reference's
    /// `ram_*_work.bin` dumps and of the captures' `ram_crc`.
    pub fn image(&self) -> Vec<u8> {
        let mut image = self.work.clone();
        image.extend_from_slice(&self.object);
        image
    }

    /// The byte at `addr` (0xff8000-0xffffff).
    pub fn byte(&self, addr: u32) -> u8 {
        match addr {
            WORK..OBJECT => self.work[(addr - WORK) as usize],
            OBJECT..=0xff_ffff => self.object[(addr - OBJECT) as usize],
            _ => panic!("{addr:#08x} is not RAM"),
        }
    }

    /// The big-endian word at `addr`.
    pub fn word(&self, addr: u32) -> u16 {
        u16::from_be_bytes([self.byte(addr), self.byte(addr + 1)])
    }

    /// The big-endian long at `addr`.
    pub fn long(&self, addr: u32) -> u32 {
        (self.word(addr) as u32) << 16 | self.word(addr + 2) as u32
    }
}

/// End of the work-RAM prefix cleared by the reset loop (`0x3b018..0x3b01a`)
/// before frame 0's end (`133,333 1/3` cycles at 8 MHz / 60 Hz): 88 cycles
/// of reset entry + 4,441 completed 30-cycle `clr.l (A0)+; dbra` passes =
/// 133,318 cycles (`0xff8000 + 4,441 * 4 = 0xffc564`). The recordings show
/// it; the engine clears its state at once.
pub const RESET_CLEAR_FRAME0_END: u32 = 0xff8000 + 4_441 * 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_image_is_work_then_object_ram_at_their_addresses() {
        let work: Vec<u8> = (0..WORK_LEN).map(|i| i as u8).collect();
        let object: Vec<u8> = (0..OBJECT_LEN).map(|i| !(i as u8)).collect();
        let p = Projection::new(&work, &object);
        let image = p.image();
        assert_eq!(image.len(), WORK_LEN + OBJECT_LEN);
        assert_eq!(&image[..WORK_LEN], &work[..]);
        assert_eq!(&image[WORK_LEN..], &object[..]);
        assert_eq!(p.byte(0xff_8003), 3);
        assert_eq!(p.byte(0xff_dfff), 0xff);
        assert_eq!(p.byte(0xff_e000), 0xff);
        assert_eq!(p.word(0xff_dffe), 0xfeff);
        assert_eq!(p.long(0xff_e000), 0xfffe_fdfc);
    }

    #[test]
    #[should_panic(expected = "is not RAM")]
    fn an_address_outside_ram_is_refused() {
        Projection::new(&[0; WORK_LEN], &[0; OBJECT_LEN]).byte(0xff_7fff);
    }
}
