//! The three tests that only draw: a crosshatch, colour bars, and a
//! character in every colour.

use super::{draw_blocks, draw_digit_row, erase_menu, VALUE_COLOUR};
use crate::display::request_palette;
use crate::fighter::Bus;
use crate::flow::layout::TEXT_LAYER;

/// A row of the text layer, in bytes.
const ROW: u32 = 0x80;

const CROSSHATCH: u32 = TEXT_LAYER + 0x110;
const CROSS_ROWS: u32 = 14;
const CROSS_COLUMNS: u32 = 24;
/// A cross's tiles: the upper two, the lower two.
const CROSS: [[u16; 2]; 2] = [[0x1043, 0x1044], [0x1045, 0x1046]];

/// The four bands of both colour tests, four rows each and one apart.
const BANDS: u32 = 4;
const BAND_ROWS: u32 = 4;
const BAND: u32 = 5 * ROW;

const BAR_HEADINGS: u32 = 0x48934;
const BARS: u32 = TEXT_LAYER + 0x4aa;
const BAR_CELLS: u32 = 32;
const FIRST_BAR: u16 = 0x403c;
/// The text's colours, and those of the bars.
const TEXT_COLOURS: u32 = 0x1bc68;
const BAR_COLOURS: u32 = 0x1be68;
const TEXT_PALETTE: u16 = 0x600;

const COLOUR_HEADINGS: u32 = 0x488e8;
const COLOUR_DIGITS: u32 = TEXT_LAYER + 0x420;
const COLOURED: u32 = TEXT_LAYER + 0x520;
const FIRST_CHARACTER: u16 = 0x3c;
const COLOURS: u16 = 16;

const HEADING_COUNT: u32 = 4;
/// A cell's colour is its top four bits.
const COLOUR: u16 = 0x1000;

/// ROM: maincpu 0x487f8..0x48858 (pass 2)
pub(super) fn draw_crosshatch(bus: &mut Bus) {
    for row in 0..CROSS_ROWS {
        for column in 0..CROSS_COLUMNS {
            let cross = CROSSHATCH + 2 * ROW * row + 4 * column;
            for (down, tiles) in (0..).zip(CROSS) {
                for (across, tile) in (0..).zip(tiles) {
                    bus.ww(cross + ROW * down + 2 * across, tile);
                }
            }
        }
    }
}

/// ROM: maincpu 0x488f8..0x48990 (pass 2)
pub(super) fn draw_colour_bars(bus: &mut Bus) {
    erase_menu(bus);
    draw_blocks(bus, BAR_HEADINGS, HEADING_COUNT);
    request_palette(bus, BAR_COLOURS, TEXT_PALETTE);
    for band in 0..BANDS {
        for row in 0..BAND_ROWS {
            let bar = BARS + BAND * band + ROW * row;
            let tile = FIRST_BAR + COLOUR * band as u16 + row as u16;
            for cell in 0..BAR_CELLS {
                bus.ww(bar + 2 * cell, tile);
            }
        }
    }
}

/// Back in the menu, load the text's own colours again if the bars'
/// replaced them.
pub(super) fn restore_colours(bus: &mut Bus) {
    if bus.game.system.palette.source == BAR_COLOURS {
        request_palette(bus, TEXT_COLOURS, TEXT_PALETTE);
    }
}

/// ROM: maincpu 0x48858..0x488e8 (pass 2)
pub(super) fn draw_character_colours(bus: &mut Bus) {
    erase_menu(bus);
    draw_blocks(bus, COLOUR_HEADINGS, HEADING_COUNT);
    draw_digit_row(bus, COLOUR_DIGITS, VALUE_COLOUR);
    for band in 0..BANDS {
        for row in 0..BAND_ROWS {
            for colour in 0..COLOURS {
                let cell = COLOURED + BAND * band + ROW * row + 4 * colour as u32;
                let tile = FIRST_CHARACTER + band as u16 + COLOUR * colour;
                bus.ww(cell, tile);
                bus.ww(cell + 2, tile);
            }
        }
    }
}
