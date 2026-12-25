//! The character test: 256 characters at a time, of four pages, in any of
//! the 16 colours. The stick turns the pages and the colours.

use super::{draw_blocks, draw_digit_row, erase_menu, p1_stick, stick};
use super::{LABEL_COLOUR, VALUE_COLOUR};
use crate::display::text::write_hex_byte;
use crate::fighter::Bus;
use crate::flow::layout::TEXT_LAYER;
use crate::tasks::Io;

const HEADINGS: u32 = 0x489d0;
const HEADING_COUNT: u32 = 7;
/// Its pages, and the cells of the page and the colour, which the sprite
/// test uses too.
const PAGES: u16 = 4;
pub(super) const COLOURS: u16 = 16;
pub(super) const PAGE_CELL: u32 = TEXT_LAYER + 0x3a2;
pub(super) const COLOUR_CELL: u32 = TEXT_LAYER + 0x3ba;

const COLUMN_DIGITS: u32 = TEXT_LAYER + 0x524;
const ROW_DIGITS: u32 = TEXT_LAYER + 0x61c;
const ROW_DIGIT_COLOUR: u16 = 0x8000;
const TABLE: u32 = TEXT_LAYER + 0x624;
const ROW: u32 = 0x80;
/// A cell's bits: the page and the colour.
const PAGE_BITS: u16 = 0x300;
const COLOUR_BITS: u16 = 0xf000;

/// ROM: maincpu 0x48990..0x48a40 (pass 2)
pub(super) fn open(bus: &mut Bus) {
    erase_menu(bus);
    draw_blocks(bus, HEADINGS, HEADING_COUNT);
    draw_digit_row(bus, COLUMN_DIGITS, LABEL_COLOUR);
    for row in 0..16 {
        let cell = ROW_DIGITS + ROW * row;
        write_hex_byte(bus, cell, 0x10 * row as u8, ROW_DIGIT_COLOUR);
    }
    for (character, cell) in (0..).zip(table()) {
        bus.ww(cell, character);
    }
    let screens = &mut bus.game.service;
    (screens.last_stick, screens.characters, screens.colour) = (0, 0, 0);
}

/// The table's cells, row by row.
fn table() -> impl Iterator<Item = u32> {
    (0..16).flat_map(|row| (0..16).map(move |column| TABLE + ROW * row + 4 * column))
}

/// ROM: maincpu 0x48a40..0x48b08 (pass 2)
pub(super) fn frame(bus: &mut Bus, io: &Io) {
    match new_direction(bus, io) {
        Some(stick::UP) => turn_page(bus, 1),
        Some(stick::DOWN) => turn_page(bus, PAGES - 1),
        Some(stick::RIGHT) => change_colour(bus, 1),
        Some(stick::LEFT) => change_colour(bus, COLOURS - 1),
        _ => {}
    }
}

/// The direction the stick has just been pushed in, if one of the four.
pub(super) fn new_direction(bus: &mut Bus, io: &Io) -> Option<u8> {
    let direction = p1_stick(io);
    if !matches!(
        direction,
        stick::UP | stick::DOWN | stick::LEFT | stick::RIGHT
    ) {
        bus.game.service.last_stick = 0;
        return None;
    }
    let last = std::mem::replace(&mut bus.game.service.last_stick, direction);
    (last != direction).then_some(direction)
}

/// ROM: maincpu 0x48b08..0x48b1c (pass 2)
fn turn_page(bus: &mut Bus, by: u16) {
    let page = bus.game.service.characters.wrapping_add(by) % PAGES;
    bus.game.service.characters = page;
    write_hex_byte(bus, PAGE_CELL, page as u8, VALUE_COLOUR);
    set_bits(bus, PAGE_BITS, page << 8);
}

/// ROM: maincpu 0x48b1c..0x48b2e (pass 2)
fn change_colour(bus: &mut Bus, by: u16) {
    let colour = step_colour(bus, by);
    set_bits(bus, COLOUR_BITS, colour << 12);
}

/// Step the colour shown and draw its number.
pub(super) fn step_colour(bus: &mut Bus, by: u16) -> u16 {
    let colour = bus.game.service.colour.wrapping_add(by) % COLOURS;
    bus.game.service.colour = colour;
    write_hex_byte(bus, COLOUR_CELL, colour as u8, VALUE_COLOUR);
    colour
}

/// ROM: maincpu 0x48b2e..0x48b6a (pass 2)
fn set_bits(bus: &mut Bus, bits: u16, value: u16) {
    for cell in table() {
        bus.ww(cell, bus.rw(cell) & !bits | value);
    }
}
