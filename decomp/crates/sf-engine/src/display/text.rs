//! The text layer: 32 rows of 64 cells, a word each (a tile and its
//! attribute). The texts are blocks in the ROM: a header (the first cell's
//! place, the rows and columns, an attribute), then the tiles, or'ed with
//! the attribute as they are written.

use crate::fighter::Bus;
use crate::flow::layout::TEXT_LAYER;

const CELLS: u32 = 0x800;
/// A row's length in bytes.
const ROW: u16 = 0x80;
/// The blank cell a text block and its erasing leave.
pub(crate) const BLANK_CELL: u16 = 0x103c;
/// The solid tile the wipes cover the screen with.
pub(super) const COVER: u16 = 0x4a;
/// In a block: a run of blank cells, its length in the next word.
const BLANK_RUN: u16 = 0xffff;
/// The bytes of a block's header.
const HEADER: u32 = 6;

/// Blank the whole layer.
///
/// ROM: maincpu 0x3bd9a..0x3bde6 (pass 2)
pub(crate) fn clear_text_layer(bus: &mut Bus) {
    fill(bus, BLANK_CELL);
}

/// Cover the whole layer, for a round's announcement.
///
/// ROM: maincpu 0x422ba..0x422d0 (pass 2)
pub(crate) fn cover_screen(bus: &mut Bus) {
    fill(bus, COVER);
}

fn fill(bus: &mut Bus, cell: u16) {
    for i in 0..CELLS {
        bus.ww(TEXT_LAYER + 2 * i, cell);
    }
}

/// Write a byte as two hex digits at `cell`.
///
/// ROM: maincpu 0x3c014..0x3c034 (pass 2)
pub(crate) fn write_hex_byte(bus: &mut Bus, cell: u32, value: u8, attribute: u16) {
    bus.ww(cell, attribute | (value >> 4) as u16);
    bus.ww(cell + 2, attribute | (value & 0xf) as u16);
}

/// Write a word as four hex digits at `cell`.
///
/// ROM: maincpu 0x3bffc..0x3c014 (pass 2)
pub(crate) fn write_hex_word(bus: &mut Bus, cell: u32, value: u16, attribute: u16) {
    let [high, low] = value.to_be_bytes();
    write_hex_byte(bus, cell, high, attribute);
    write_hex_byte(bus, cell + 4, low, attribute);
}

/// Write each byte of a word as four hex digits, 0 the first two. Nothing
/// calls it. It takes a long word apart by 8 bits, not 16, and so never
/// shows the upper half, kept deliberately.
///
/// ROM: maincpu 0x3bfe4..0x3bffc (pass 2)
#[cfg_attr(not(feature = "seam"), allow(dead_code))]
pub(crate) fn write_hex_bytes(bus: &mut Bus, cell: u32, value: u16, attribute: u16) {
    let [high, low] = value.to_be_bytes();
    write_hex_word(bus, cell, high as u16, attribute);
    write_hex_word(bus, cell + 8, low as u16, attribute);
}

// ---- text blocks -----------------------------------------------------------------

/// How big a block's letters are: a cell, or 2 x 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Letter {
    Small,
    Big,
}

impl Letter {
    /// From a letter to the next across, and from a row to the next, in
    /// bytes.
    fn steps(self) -> (u16, u16) {
        match self {
            Letter::Small => (2, ROW),
            Letter::Big => (4, 2 * ROW),
        }
    }

    /// Write a letter, or a blank. A big letter's tiles are 0, 1, 0x10 and
    /// 0x11 on from its first.
    fn write(self, bus: &mut Bus, at: u16, letter: Option<u16>) {
        let tiles: &[(u16, u16)] = match self {
            Letter::Small => &[(0, 0)],
            Letter::Big => &[(0, 0), (2, 1), (ROW, 0x10), (ROW + 2, 0x11)],
        };
        for &(cell, tile) in tiles {
            let tile = letter.map_or(BLANK_CELL, |first| first.wrapping_add(tile));
            bus.ww(TEXT_LAYER + at.wrapping_add(cell) as u32, tile);
        }
    }
}

/// Write a text block at once.
///
/// ROM: maincpu 0x3bba0..0x3bc36 (pass 2)
pub(crate) fn text_block(bus: &mut Bus, block: u32) {
    let slept = TextWriter::new(bus, block, 0).run(bus);
    debug_assert!(slept.is_none());
}

/// Write a text block of 2 x 2 letters at once.
pub(crate) fn text_block_2x2(bus: &mut Bus, block: u32) {
    let slept = TextWriter::new(bus, block, 0).run_2x2(bus);
    debug_assert!(slept.is_none());
}

/// Blank a text block's cells.
///
/// ROM: maincpu 0x3bd00..0x3bd3e (pass 2)
pub(crate) fn erase_block(bus: &mut Bus, block: u32) {
    erase(bus, block, Letter::Small);
}

/// Blank the cells of a text block of 2 x 2 letters.
///
/// ROM: maincpu 0x3bd3e..0x3bd96 (pass 2)
pub(crate) fn erase_block_2x2(bus: &mut Bus, block: u32) {
    erase(bus, block, Letter::Big);
}

fn erase(bus: &mut Bus, block: u32, size: Letter) {
    let first = bus.rw(block);
    let (rows, columns) = (bus.rb(block + 2) as u16, bus.rb(block + 3) as u16);
    let (across, down) = size.steps();
    for row in 0..rows {
        for column in 0..columns {
            let at = first.wrapping_add(down * row + across * column);
            size.write(bus, at, None);
        }
    }
}

/// A text block being written, up to its next cell. With a delay it is a
/// typewriter, which sleeps after every letter that is not a blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TextWriter {
    /// The next word of the block, and the cell it goes to.
    pub(crate) from: u32,
    pub(crate) cell: u16,
    pub(crate) row_start: u16,
    /// The rows left, with the current one; a row's columns, and those left
    /// in this one.
    pub(crate) rows: u16,
    pub(crate) columns: u16,
    pub(crate) columns_left: u16,
    pub(crate) attribute: u16,
    /// In a run of blanks, with so many left.
    blanking: bool,
    blanks: u16,
    pub(crate) delay: u8,
    pub(crate) finished: bool,
}

crate::canonical::canonical_struct!(TextWriter, "TextWriter.v1", {
    from, cell, row_start, rows, columns, columns_left, attribute, blanking, blanks, delay, finished,
});

impl TextWriter {
    /// A writer at the start of `block`, with `delay` frames to sleep after
    /// each letter, or none.
    ///
    /// ROM: maincpu 0x3bb98..0x3bba0 (pass 2)
    pub(crate) fn new(bus: &Bus, block: u32, delay: u8) -> Self {
        let columns = bus.rb(block + 3) as u16;
        TextWriter {
            from: block + HEADER,
            cell: bus.rw(block),
            row_start: bus.rw(block),
            rows: bus.rb(block + 2) as u16,
            columns,
            columns_left: columns,
            attribute: bus.rw(block + 4),
            blanking: false,
            blanks: 0,
            delay,
            finished: false,
        }
    }

    /// Write on to the typewriter's next sleep (its frames), or to the
    /// block's end (none), which also clears the typewriter's sound.
    pub(crate) fn run(&mut self, bus: &mut Bus) -> Option<u8> {
        let slept = self.write(bus, Letter::Small);
        if slept.is_none() {
            bus.game.play.text_sound = 0;
        }
        slept
    }

    /// [`TextWriter::run`] for a block of 2 x 2 letters. It makes no sound
    /// and leaves the sound as it is. Nothing in the original types one.
    ///
    /// ROM: maincpu 0x3bc36..0x3bd00 (pass 2)
    pub(crate) fn run_2x2(&mut self, bus: &mut Bus) -> Option<u8> {
        self.write(bus, Letter::Big)
    }

    fn write(&mut self, bus: &mut Bus, size: Letter) -> Option<u8> {
        while !self.finished {
            let letter = self.next_letter(bus);
            size.write(bus, self.cell, letter);
            self.step(size);
            if letter.is_some() && self.delay != 0 {
                let sound = bus.game.play.text_sound;
                if size == Letter::Small && sound != 0 {
                    bus.queue_sound(sound);
                }
                return Some(self.delay);
            }
        }
        None
    }

    /// The next letter of the block, or a blank. A run of blanks goes on
    /// over the row's end.
    fn next_letter(&mut self, bus: &Bus) -> Option<u16> {
        if !self.blanking {
            let letter = self.take(bus);
            if letter != BLANK_RUN {
                return Some(letter | self.attribute);
            }
            self.blanks = self.take(bus);
        }
        self.blanks = self.blanks.wrapping_sub(1);
        self.blanking = self.blanks != 0;
        None
    }

    fn take(&mut self, bus: &Bus) -> u16 {
        let word = bus.rw(self.from);
        self.from += 2;
        word
    }

    fn step(&mut self, size: Letter) {
        let (across, down) = size.steps();
        self.cell = self.cell.wrapping_add(across);
        self.columns_left -= 1;
        if self.columns_left != 0 {
            return;
        }
        self.rows -= 1;
        if self.rows == 0 {
            self.finished = true;
            return;
        }
        self.row_start = self.row_start.wrapping_add(down);
        self.cell = self.row_start;
        self.columns_left = self.columns;
    }
}
