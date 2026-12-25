//! The sprite test: 32 sprites at a time, of 64 pages, in any of the 16
//! colours.

use super::characters::{new_direction, step_colour, COLOURS, PAGE_CELL};
use super::{draw_blocks, draw_digit_row, erase_menu, stick, LABEL_COLOUR, VALUE_COLOUR};
use crate::display::gfx_on;
use crate::display::state::Sprite;
use crate::display::text::write_hex_byte;
use crate::fighter::Bus;
use crate::flow::layout::{SPRITES, TEXT_LAYER};
use crate::tasks::Io;

const HEADINGS: u32 = 0x48d88;
const HEADING_COUNT: u32 = 7;
/// The pages of the sprites' codes. A page is turned a row at a time.
const PAGES: u8 = 0x40;
const ROW_CODES: u8 = 0x20;
const LAST_INTO_PAGE: u8 = 0x80;

/// The sprites: 4 rows of 8, 32 dots apart, two codes from one to the next.
pub(super) const FIRST_SPRITE: usize = 2;
pub(super) const SPRITE_COUNT: usize = 32;
const SPRITES_A_ROW: usize = 8;
const FIRST_Y: u16 = 0x60;
const FIRST_X: u16 = 0x80;
const APART: u16 = 0x20;

const COLUMN_DIGITS: u32 = TEXT_LAYER + 0x520;
const ROW_NUMBERS: u32 = TEXT_LAYER + 0x618;
const ROW_NUMBER_COUNT: u32 = 8;

pub(super) fn sprites() -> impl Iterator<Item = usize> {
    FIRST_SPRITE..FIRST_SPRITE + SPRITE_COUNT
}

/// ROM: maincpu 0x48b6a..0x48c1e (pass 2)
pub(super) fn open(bus: &mut Bus) {
    erase_menu(bus);
    draw_blocks(bus, HEADINGS, HEADING_COUNT);
    draw_digit_row(bus, COLUMN_DIGITS, LABEL_COLOUR);
    let screens = &mut bus.game.service;
    (screens.sprites, screens.into_sprites, screens.colour) = (0, 0, 0);
    show_page(bus);
    for (k, sprite) in (0..).zip(sprites()) {
        let (row, column) = (k / SPRITES_A_ROW, k % SPRITES_A_ROW);
        let placed = Sprite {
            attribute: Sprite::LARGE,
            y: FIRST_Y + APART * row as u16,
            x: FIRST_X + APART * column as u16,
            ..bus.game.sprite(sprite)
        };
        *bus.game.sprite_mut(sprite) = placed;
    }
    bus.game.service.last_stick = 0;
    gfx_on(bus, SPRITES);
}

/// ROM: maincpu 0x48c1e..0x48cd2 (pass 2)
pub(super) fn frame(bus: &mut Bus, io: &Io) {
    match new_direction(bus, io) {
        Some(stick::UP) => turn_up(bus),
        Some(stick::DOWN) => turn_down(bus),
        Some(stick::RIGHT) => change_colour(bus, 1),
        Some(stick::LEFT) => change_colour(bus, COLOURS - 1),
        _ => {}
    }
}

/// Five steps go to a page, and the fifth shows what the next page's first
/// does, kept deliberately.
fn turn_up(bus: &mut Bus) {
    let into = bus.game.service.into_sprites.wrapping_add(ROW_CODES);
    bus.game.service.into_sprites = into;
    if into > LAST_INTO_PAGE {
        turn_page(bus, 1, 0);
    }
    show_page(bus);
}

fn turn_down(bus: &mut Bus) {
    let (into, below) = bus.game.service.into_sprites.overflowing_sub(ROW_CODES);
    bus.game.service.into_sprites = into;
    if below {
        turn_page(bus, PAGES - 1, LAST_INTO_PAGE);
    }
    show_page(bus);
}

fn turn_page(bus: &mut Bus, by: u8, into: u8) {
    let page = bus.game.service.sprites.wrapping_add(by) % PAGES;
    let screens = &mut bus.game.service;
    (screens.sprites, screens.into_sprites) = (page, into);
    write_hex_byte(bus, PAGE_CELL, page, VALUE_COLOUR);
}

/// ROM: maincpu 0x48cd2..0x48d20 (pass 2)
fn show_page(bus: &mut Bus) {
    let screens = &bus.game.service;
    let first = u16::from_be_bytes([screens.sprites, screens.into_sprites]);
    draw_row_numbers(bus, first as u8);
    for (k, sprite) in (0..).zip(sprites()) {
        let (row, column) = (k / SPRITES_A_ROW, k % SPRITES_A_ROW);
        let code = u16::from(ROW_CODES) * row as u16 + 2 * column as u16;
        let turned = Sprite {
            code: first.wrapping_add(code),
            ..bus.game.sprite(sprite)
        };
        *bus.game.sprite_mut(sprite) = turned;
    }
}

/// ROM: maincpu 0x48d20..0x48d52 (pass 2)
fn change_colour(bus: &mut Bus, by: u16) {
    let colour = step_colour(bus, by);
    for sprite in sprites() {
        let coloured = Sprite {
            attribute: Sprite::LARGE | colour,
            ..bus.game.sprite(sprite)
        };
        *bus.game.sprite_mut(sprite) = coloured;
    }
}

/// ROM: maincpu 0x48d52..0x48d88 (pass 2)
fn draw_row_numbers(bus: &mut Bus, first: u8) {
    for row in 0..ROW_NUMBER_COUNT {
        let number = first.wrapping_add(0x10 * row as u8);
        write_hex_byte(bus, ROW_NUMBERS + 0x100 * row, number, LABEL_COLOUR);
    }
}
