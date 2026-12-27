//! The program ROM, read as data: move tables, frame records, texts,
//! palettes. A [`Rom`] can only reach the ROM, so an address read through it
//! is never the game's state.

/// 0x000000-0x05ffff. Past its end every byte reads 0xff, as on the board.
#[derive(Clone, Copy, Debug)]
pub struct Rom<'a>(pub &'a [u8]);

impl Rom<'_> {
    pub fn byte(self, address: u32) -> u8 {
        self.0.get(address as usize).copied().unwrap_or(0xff)
    }

    /// The big-endian word at `address`.
    pub fn word(self, address: u32) -> u16 {
        u16::from_be_bytes([self.byte(address), self.byte(address + 1)])
    }

    /// The big-endian long word at `address`.
    pub fn long(self, address: u32) -> u32 {
        u32::from(self.word(address)) << 16 | u32::from(self.word(address + 2))
    }
}

#[cfg(test)]
mod tests {
    use super::Rom;

    #[test]
    fn an_address_past_the_rom_reads_ff_and_never_ram() {
        let rom = Rom(&[1, 2, 3]);
        assert_eq!((rom.byte(2), rom.word(0)), (3, 0x0102));
        assert_eq!(rom.word(2), 0x03ff);
        assert_eq!(rom.byte(0xff_8000), 0xff);
    }
}
