//! What stands on the text layer in a fight and after it: names, scores,
//! TIME, the health bars, the round markers and the tally's numbers.

use super::text::BLANK_CELL;
use super::{draw_digits, draw_number, draw_number_blanked};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::flow::layout::{NAME_LETTERS, TEXT_LAYER};
use crate::flow::numbers::score;
use crate::flow::state::Score;

/// The digits and cells of the numbers in fixed places.
const TIME_CELL: u32 = 0xe1c;
const TIME_ATTRIBUTE: u16 = 0x3000;
const CREDIT_COUNT: u32 = 3;
const CREDIT_CELL: u32 = 0xe66;
const CREDIT_ATTRIBUTE: u16 = 0x4000;
const TOP_SCORE_CELL: u32 = 0x1bc;
const SCORE_ATTRIBUTE: u16 = 0x8000;
const NAME_ATTRIBUTE: u16 = 0x4000;

const TALLY_ATTRIBUTE: u16 = 0x9000;
const TALLY_TIME_CELL: u32 = 0x63e;
const TALLY_VITALITY_CELL: u32 = 0x73e;
const TALLY_BONUS_CELL: u32 = 0x846;

/// An empty health bar: its ends, and the cells between them.
const BARS: [u32; 2] = [0x2ba, 0x3ba];
const BAR_CELLS: u32 = 12;
const BAR_LEFT: u16 = 0x1525;
const BAR_EMPTY: u16 = 0x1120;
const BAR_RIGHT: u16 = 0x1125;

/// A won round's marker: 2 x 2 tiles, rows of 0x10.
const MARKER: u16 = 0x1100;

/// A fighter's name, seven letters at `cell`.
///
/// ROM: maincpu 0x3be1e..0x3be42 (pass 2)
pub(crate) fn draw_name(bus: &mut Bus, name: u32, cell: u32) {
    let cell = TEXT_LAYER + cell;
    draw_digits(bus, name, cell, NAME_ATTRIBUTE, NAME_LETTERS);
}

/// ROM: maincpu 0x3be42..0x3be5e (pass 2)
pub(crate) fn draw_top_score(bus: &mut Bus) {
    let top = bus.game.ranking.top_score;
    draw_score(bus, &top, TOP_SCORE_CELL);
}

/// Draw a player's score in its place. The CPU has one too, kept
/// deliberately: the original does not ask whose it is.
///
/// ROM: maincpu 0x3be5e..0x3be8a (pass 2)
pub(crate) fn draw_player_score(bus: &mut Bus, player: PlayerId) {
    let cell = bus.player(player).score_cell as u32;
    draw_score(bus, &score(bus, player), cell);
}

fn draw_score(bus: &mut Bus, score: &Score, cell: u32) {
    draw_number(bus, score, TEXT_LAYER + cell, SCORE_ATTRIBUTE);
}

/// ROM: maincpu 0x3be8a..0x3beb4 (pass 2)
pub(crate) fn draw_credit_digits(bus: &mut Bus) {
    let cell = TEXT_LAYER + CREDIT_CELL;
    // The first of the four digits is not shown.
    let [_, shown @ ..] = bus.game.inputs.credits.digits;
    draw_number_blanked(bus, &shown, cell, CREDIT_ATTRIBUTE);
}

/// ROM: maincpu 0x3bd96..0x3bd9a (pass 2)
pub(crate) fn erase_credit_digits(bus: &mut Bus) {
    for i in 0..CREDIT_COUNT {
        bus.ww(TEXT_LAYER + CREDIT_CELL + 2 * i, BLANK_CELL);
    }
}

/// ROM: maincpu 0x3beb4..0x3bed2 (pass 2)
pub(crate) fn draw_time_digits(bus: &mut Bus) {
    let cell = TEXT_LAYER + TIME_CELL;
    let time = bus.game.timers.time;
    draw_number(bus, &time, cell, TIME_ATTRIBUTE);
}

/// Draw both health bars empty.
///
/// ROM: maincpu 0x3bf22..0x3bf5a (pass 2)
pub(crate) fn health_bars(bus: &mut Bus) {
    for bar in BARS.map(|cell| TEXT_LAYER + cell) {
        bus.ww(bar, BAR_LEFT);
        for i in 1..=BAR_CELLS {
            bus.ww(bar + 2 * i, BAR_EMPTY);
        }
        bus.ww(bar + 2 * (BAR_CELLS + 1), BAR_RIGHT);
    }
}

/// Draw a marker for each round a player has won.
///
/// ROM: maincpu 0x3bed2..0x3bf22 (pass 2)
pub(crate) fn round_markers(bus: &mut Bus, player: PlayerId) {
    if !bus.on_the_hud(player) {
        return;
    }
    let first = bus.player(player).markers;
    for win in 0..bus.player(player).wins as u16 {
        for (cell, tile) in [(0, 0), (2, 1), (0x80, 0x10), (0x82, 0x11)] {
            let at = first.wrapping_add(4 * win + cell);
            bus.ww(TEXT_LAYER + at as u32, MARKER + tile);
        }
    }
}

// ---- the tally ---------------------------------------------------------------------

/// The tally's TIME, still to be counted.
///
/// ROM: maincpu 0x422ec..0x42302 (pass 2)
pub(crate) fn draw_tally_time(bus: &mut Bus) {
    let cell = TEXT_LAYER + TALLY_TIME_CELL;
    let time = bus.game.tally.time;
    draw_number_blanked(bus, &time, cell, TALLY_ATTRIBUTE);
}

/// ROM: maincpu 0x42302..0x42318 (pass 2)
pub(crate) fn draw_tally_vitality(bus: &mut Bus) {
    let cell = TEXT_LAYER + TALLY_VITALITY_CELL;
    // The first of the four digits is not shown.
    let [_, shown @ ..] = bus.game.tally.vitality;
    draw_number_blanked(bus, &shown, cell, TALLY_ATTRIBUTE);
}

/// ROM: maincpu 0x42318..0x42332 (pass 2)
pub(crate) fn draw_tally_bonus(bus: &mut Bus) {
    let cell = TEXT_LAYER + TALLY_BONUS_CELL;
    let bonus = bus.game.tally.bonus;
    draw_number(bus, &bonus, cell, TALLY_ATTRIBUTE);
}
