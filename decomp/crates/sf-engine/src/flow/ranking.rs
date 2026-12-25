//! The ranking: whether a score earns a place, the name entry, and the
//! table's screen, which the attract mode shares.

use crate::fighters::player::PlayerId;
use std::cmp::Ordering;

use super::layout::{
    sound, text, BACKGROUND, BG_PALETTE, BLANK, CURSOR_EFFECT, CURSOR_LOOP, CURSOR_STEPS,
    FG_PALETTE, FOREGROUND, LETTERS, NAME_COLOURS, RANKING_COLOURS, SPRITES, TEXT, TEXT_LAYER,
};
use super::numbers::{clear_score, compare_scores, score};
use super::objects;
use super::state::{NameEntry, RankEntry, Scene, INITIALS_CELL, INITIAL_COUNT, RANKS};
use super::timers::{START_NAME, START_RANKING};
use super::{attract, continuation, match_end, sleep, Flow, Next, RankingReturn};
use crate::display::{
    add_bg_scroll, add_fg_scroll, clear_text_layer, draw_number, gfx_off, gfx_on, request_palette,
    text_block,
};
use crate::fighter::Bus;
use crate::inputs::buttons::reset_latches;
use crate::scheduler::boot::fill_words;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The letters' grid: its first text cell, and 4 bytes from a letter to
/// the next and two rows from a line to the next.
const GRID_CELL: u16 = 0x062e;
const GRID_ROWS: u8 = 3;
const GRID_COLUMNS: u8 = 10;
const GRID_ATTRIBUTE: u16 = 0xa000;
/// From a letter to the next on the screen, either way.
const LETTER_PIXELS: u16 = 16;

/// The initials: the letters' codes for one not entered and for the two
/// commands in the grid.
const UNDERSCORE: u8 = 0x31;
const BACK: u8 = 0x32;
const END: u8 = 0x33;
const INITIAL_ATTRIBUTE: u16 = 0x1000;

/// The name entry's countdown: its text cells.
const SECONDS_CELL: u32 = 0xb44;
const HUNDREDTHS_CELL: u32 = 0xb4a;
const TIME_ATTRIBUTE: u16 = 0x1000;

const NAME_FG: u16 = 0x4080;
const RANKING_BG: u16 = 0x7580;
const RANKING_ATTRIBUTE: u16 = 0x9000;
/// The new entry's own colours: its score's and its initials'.
const NEW_SCORE_ATTRIBUTE: u16 = 0x1000;
const NEW_INITIALS_ATTRIBUTE: u16 = 0xa000;

/// The least strength of a punch that chooses a letter is this and one.
const LIGHTEST: u8 = 2;
/// The bytes of a call in an effect's stream.
const STREAM_CALL: u32 = 6;

/// Look for `player`'s place in the ranking: the name entry if there is
/// one, or `None`, the score cleared. An equal score goes below.
///
/// ROM: maincpu 0x42422..0x42486 (pass 2)
pub(super) fn check(bus: &mut Bus, player: PlayerId, ret: RankingReturn) -> Option<Next> {
    bus.game.ranking.name_entry.input = bus.player(player).stick;
    bus.game.ranking.name_entry.player = Some(player);
    let score = score(bus, player);
    let entries = bus.game.ranking.entries.iter();
    let earned =
        (0..)
            .zip(entries)
            .find_map(|(rank, entry)| match compare_scores(&score, &entry.score) {
                Ordering::Greater => Some(rank),
                Ordering::Equal => Some(rank + 1),
                Ordering::Less => None,
            });
    match earned {
        Some(rank) if usize::from(rank) < RANKS => {
            bus.game.ranking.name_entry.rank = Some(rank);
            Some(open_name_entry(bus, ret))
        }
        _ => {
            clear_score(bus, player);
            None
        }
    }
}

// ---- the name entry ---------------------------------------------------------

/// ROM: maincpu 0x42486..0x42552 (pass 2)
fn open_name_entry(bus: &mut Bus, ret: RankingReturn) -> Next {
    let name = &mut bus.game.ranking.name_entry;
    name.initials = [UNDERSCORE; INITIAL_COUNT];
    name.chosen_cell = GRID_CELL;
    name.entered = Some(0);
    name.row = 0;
    name.column = 0;
    clear_text_layer(bus);
    text_block(bus, text::NAME);
    text_block(bus, text::NAME_TIME);
    for row in 0..GRID_ROWS {
        for column in 0..GRID_COLUMNS {
            let letter = GRID_ATTRIBUTE | letter_at(bus, row, column) as u16;
            bus.ww(TEXT_LAYER + letter_cell(row, column) as u32, letter);
        }
    }
    bus.game.view.fg_scroll = 0;
    add_fg_scroll(bus, NAME_FG);
    request_palette(bus, NAME_COLOURS, FG_PALETTE);
    gfx_off(bus, BACKGROUND);
    gfx_on(bus, SPRITES | FOREGROUND | TEXT);
    objects::clear_all(bus);
    bus.game.timers.starts = START_NAME;
    sleep(1, Flow::NameEntryPalette { ret })
}

/// Put the cursor in. It is an effect: its stream calls [`move_cursor`]
/// and [`choose_letter`], and it ends with the name.
///
/// ROM: maincpu 0x42552..0x42584 (pass 2)
pub(super) fn start_name_entry(bus: &mut Bus, ret: RankingReturn) -> Next {
    bus.spawn_effect_small(CURSOR_EFFECT, None);
    let player = entering(bus);
    bus.player_mut(player).punch = 0;
    reset_latches(bus);
    bus.queue_sound(sound::NAME_ENTRY);
    bus.run_effects();
    sleep(1, Flow::NameEntryLoop { ret })
}

/// ROM: maincpu 0x42584..0x425c4 (pass 2)
pub(super) fn name_entry_frame(bus: &mut Bus, ret: RankingReturn) -> Next {
    let time = bus.game.timers.name;
    for (digits, cell) in [
        (time.seconds, SECONDS_CELL),
        (time.hundredths, HUNDREDTHS_CELL),
    ] {
        draw_number(bus, &digits, TEXT_LAYER + cell, TIME_ATTRIBUTE);
    }
    if time.done || bus.live_effect_count() == 0 {
        return insert(bus, ret);
    }
    bus.run_effects();
    sleep(1, Flow::NameEntryLoop { ret })
}

/// The player who enters a name.
fn entering(bus: &Bus) -> PlayerId {
    let player = bus.game.ranking.name_entry.player;
    player.expect("a player at the name entry")
}

fn letter_at(bus: &Bus, row: u8, column: u8) -> u8 {
    bus.rb(LETTERS + GRID_COLUMNS as u32 * row as u32 + column as u32)
}

fn letter_cell(row: u8, column: u8) -> u16 {
    GRID_CELL + 0x100 * row as u16 + 4 * column as u16
}

/// Step the cursor's row or column by `by` and wrap it at `count`. Returns
/// how far that moves it on the screen: `pixels`, or back to the far edge.
fn step(place: &mut u8, by: u8, count: u8, pixels: u8) -> u16 {
    let last = count - 1;
    let far = LETTER_PIXELS * last as u16;
    let at = place.wrapping_add(by);
    let (at, moved) = if (at as i8) < 0 {
        (last, far)
    } else if at > last {
        (0, far.wrapping_neg())
    } else {
        (at, pixels as i8 as u16)
    };
    *place = at;
    moved
}

/// The cursor's stream calls this: move by the stick, and take a punch of
/// medium strength or more as the choice. Returns where the stream goes on.
///
/// ROM: maincpu 0x427e2..0x42920 (pass 2)
pub(crate) fn move_cursor(bus: &mut Bus, cursor: usize, stream: u32) -> u32 {
    let stick = !bus.input_byte(bus.game.ranking.name_entry.input) & 0x0f;
    if stick != 0 {
        let entry = CURSOR_STEPS + 4 * (stick as u32 - 1);
        let [y, x, rows, columns] = [0, 1, 2, 3].map(|i| bus.rb(entry + i));
        let name = &mut bus.game.ranking.name_entry;
        let down = step(&mut name.row, rows, GRID_ROWS, y);
        let across = step(&mut name.column, columns, GRID_COLUMNS, x);
        bus.effect_mut(cursor).move_by(across, down);
    }
    let player = entering(bus);
    let strength = std::mem::take(&mut bus.player_mut(player).punch);
    if strength <= LIGHTEST {
        return CURSOR_LOOP;
    }
    bus.queue_sound(sound::LETTER);
    let NameEntry { row, column, .. } = bus.game.ranking.name_entry;
    let cell = letter_cell(row, column);
    let at = TEXT_LAYER + cell as u32;
    let tile = bus.rw(at);
    let name = &mut bus.game.ranking.name_entry;
    name.chosen_cell = cell;
    name.chosen_tile = tile;
    bus.ww(at, BLANK);
    stream + STREAM_CALL
}

/// The cursor's stream calls this once the chosen letter has blinked: put
/// it back in the grid and do what it says. Returns where the stream goes
/// on, to its end after END or the third initial.
///
/// ROM: maincpu 0x42920..0x429f2 (pass 2)
pub(crate) fn choose_letter(bus: &mut Bus, stream: u32) -> u32 {
    let name = bus.game.ranking.name_entry;
    bus.ww(TEXT_LAYER + name.chosen_cell as u32, name.chosen_tile);
    let entered = name.entered.unwrap_or(0);
    match letter_at(bus, name.row, name.column) {
        END => stream + STREAM_CALL,
        BACK => {
            if entered != 0 {
                write_initial(bus, entered - 1, UNDERSCORE);
                bus.game.ranking.name_entry.entered = Some(entered - 1);
            }
            CURSOR_LOOP
        }
        letter => {
            write_initial(bus, entered, letter);
            bus.game.ranking.name_entry.entered = Some(entered + 1);
            if usize::from(entered) + 1 == INITIAL_COUNT {
                stream + STREAM_CALL
            } else {
                CURSOR_LOOP
            }
        }
    }
}

fn write_initial(bus: &mut Bus, number: u8, letter: u8) {
    bus.game.ranking.name_entry.initials[usize::from(number)] = letter;
    let cell = INITIALS_CELL + 2 * u16::from(number);
    let tile = INITIAL_ATTRIBUTE | letter as u16;
    bus.ww(TEXT_LAYER + cell as u32, tile);
}

/// Make the entry: the ones below it move down, and the last drops out.
///
/// ROM: maincpu 0x425c4..0x4268c (pass 2)
fn insert(bus: &mut Bus, ret: RankingReturn) -> Next {
    bus.game.effects.clear();
    bus.queue_sound(sound::STOP);
    let player = entering(bus);
    let score = score(bus, player);
    let initials = bus.game.ranking.name_entry.initials;
    let new = earned(bus);
    let entries = &mut bus.game.ranking.entries;
    // The scores and the initials move; the cells they are drawn in stay.
    for rank in (new..RANKS - 1).rev() {
        let RankEntry {
            score, initials, ..
        } = entries[rank];
        entries[rank + 1] = RankEntry {
            score,
            initials,
            ..entries[rank + 1]
        };
    }
    entries[new] = RankEntry {
        new: true,
        score,
        initials,
        ..entries[new]
    };
    clear_score(bus, player);
    gfx_off(bus, FOREGROUND);
    gfx_on(bus, BACKGROUND);
    request_palette(bus, RANKING_COLOURS, BG_PALETTE);
    show(bus, ret)
}

// ---- the table's screen -----------------------------------------------------

/// The place earned with the last name entry.
fn earned(bus: &Bus) -> usize {
    bus.game.ranking.name_entry.rank.unwrap_or(0).into()
}

/// The new entry's place, if there is one.
fn marked(bus: &Bus) -> Option<usize> {
    bus.game.ranking.entries.iter().position(|entry| entry.new)
}

/// The text cells of an entry's score and of its initials.
fn cells(entry: &RankEntry) -> [u32; 2] {
    [entry.score_cell, entry.initials_cell].map(|cell| TEXT_LAYER + cell as u32)
}

fn draw_entry(bus: &mut Bus, rank: usize, score_attribute: u16, initials_attribute: u16) {
    let entry = bus.game.ranking.entries[rank];
    let [score, initials] = cells(&entry);
    draw_number(bus, &entry.score, score, score_attribute);
    draw_number(bus, &entry.initials, initials, initials_attribute);
}

/// Show the table, for `ret`. With an entry just made it blinks.
///
/// ROM: maincpu 0x4268c..0x42736 (pass 2); maincpu 0x42750..0x4275c (pass 2)
pub(super) fn show(bus: &mut Bus, ret: RankingReturn) -> Next {
    bus.game.view.bg_scroll = 0;
    add_bg_scroll(bus, RANKING_BG);
    clear_text_layer(bus);
    text_block(bus, text::RANKING);
    bus.queue_sound(sound::RANKING);
    for rank in 0..RANKS {
        draw_entry(bus, rank, RANKING_ATTRIBUTE, RANKING_ATTRIBUTE);
    }
    bus.game.timers.starts = START_RANKING;
    let next = match marked(bus) {
        Some(_) => Flow::RankingMarked { ret },
        None => Flow::AttractRanking,
    };
    sleep(1, next)
}

/// The attract mode's table, until its time is out.
///
/// ROM: maincpu 0x42736..0x42750 (pass 2)
pub(super) fn wait(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    if !bus.game.timers.ranking.done {
        return sleep(1, Flow::AttractRanking);
    }
    bus.queue_sound(sound::STOP);
    clear_text_layer(bus);
    attract::start_demo(scheduler, bus, io)
}

/// The table with the new entry blinking, until its time is out; then the
/// game goes on where `ret` says.
///
/// ROM: maincpu 0x4275c..0x427e2 (pass 2)
pub(super) fn wait_marked(
    scheduler: &mut Scheduler,
    bus: &mut Bus,
    io: &Io,
    ret: RankingReturn,
) -> Next {
    let new = marked(bus).unwrap_or_else(|| earned(bus));
    if bus.game.timers.ranking.blinks_on() {
        draw_entry(bus, new, NEW_SCORE_ATTRIBUTE, NEW_INITIALS_ATTRIBUTE);
    }
    if bus.game.timers.ranking.blinks_off() {
        // Eight cells more than the score, and one more than the initials
        // have, kept deliberately.
        let [score, initials] = cells(&bus.game.ranking.entries[new]);
        fill_words(bus, score, BLANK, 16);
        fill_words(bus, initials, BLANK, 4);
    }
    if !bus.game.timers.ranking.done {
        return sleep(1, Flow::RankingMarked { ret });
    }
    bus.queue_sound(sound::STOP);
    clear_text_layer(bus);
    if ret != RankingReturn::Attract {
        bus.game.play.scene = Scene::NONE;
        let new = earned(bus);
        bus.game.ranking.entries[new].new = false;
    }
    match ret {
        RankingReturn::Attract => attract::start_demo(scheduler, bus, io),
        RankingReturn::VersusCarry => match_end::carry_on(bus, io),
        RankingReturn::CpuMatchLose => continuation::open(bus),
        RankingReturn::GameOverP1 => continuation::game_over_second(bus),
        RankingReturn::GameOverP2 => continuation::show_game_over(bus),
    }
}
