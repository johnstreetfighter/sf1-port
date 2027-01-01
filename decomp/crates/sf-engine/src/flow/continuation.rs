//! The continue, and the game over: the one that follows a continue left
//! to run out, and the plain one after a versus match nobody won, the
//! ending, or the last country a continue is allowed in.

use super::layout::{
    sound, text, BACKGROUND, BG_PALETTE, BIG_DIGITS, BLANK, CONTINUE_TIMER_START, FG_PALETTE,
    FOREGROUND, GAME_OVER_EFFECTS, SCREEN_SLOT, SPRITES, TEXT, TEXT_LAYER, TITLE_BG_COLOURS,
    TITLE_FG_COLOURS,
};
use super::state::{Event, GameMode, Scene};
use super::watch::{P1_START, P2_START};
use super::{attract, objects, pause, ranking, sleep, start, Flow, Next, RankingReturn};
use crate::display::{
    add_bg_scroll, add_fg_scroll, clear_text_layer, draw_number, erase_block, gfx_off, gfx_on,
    request_country_palette, request_event, request_palette, text_block,
};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::rom::Rom;
use crate::scheduler::boot::queue_boot_sounds;
use crate::scheduler::state::Mode;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// Text cells of the countdown: its two big digits (2 x 2 tiles) and the
/// hundredths.
const BIG_CELLS: [u32; 2] = [0x738, 0x73c];
const HUNDREDTHS_CELL: u32 = 0x7c4;
/// A row of the text layer, in bytes.
const ROW: u32 = 0x80;
const ATTRIBUTE: u16 = 0x9000;
/// Two blank tiles, and an attribute for two.
const BLANKS: u32 = (BLANK as u32) << 16 | BLANK as u32;
const ATTRIBUTES: u32 = (ATTRIBUTE as u32) << 16 | ATTRIBUTE as u32;

const CONTINUE_FG: u16 = 0x0a80;
const CONTINUE_BG: u16 = 0x0600;
const GAME_OVER_FG: u16 = 0x0c00;
const GAME_OVER_FRAMES: u8 = 240;
/// The game over's effects after the first.
const MORE_EFFECTS: u8 = 9;

/// Offer the continue, if the setting allows one in this country.
///
/// ROM: maincpu 0x3efda..0x3f070 (pass 2)
pub(super) fn open(bus: &mut Bus) -> Next {
    // The comparison is signed, kept deliberately; both are small.
    if bus.game.settings.continues_before as i8 <= bus.game.play.stage as i8 {
        return show_game_over(bus);
    }
    gfx_off(bus, FOREGROUND | BACKGROUND);
    bus.game.play.match_winner = None;
    bus.game.play.round = 0;
    bus.game.play.scene = Scene::CONTINUE;
    clear_text_layer(bus);
    objects::clear_all(bus);
    bus.game.view.fg_scroll = 0;
    bus.game.view.bg_scroll = 0;
    add_fg_scroll(bus, CONTINUE_FG);
    add_bg_scroll(bus, CONTINUE_BG);
    request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
    sleep(1, Flow::ContinuePalette1)
}

pub(super) fn load_background(bus: &mut Bus) -> Next {
    request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
    sleep(1, Flow::ContinuePalette2)
}

pub(super) fn start_countdown(bus: &mut Bus) -> Next {
    gfx_on(bus, FOREGROUND | BACKGROUND);
    bus.game.timers.starts = bus.rb(CONTINUE_TIMER_START);
    bus.queue_sound(sound::CONTINUE);
    sleep(1, Flow::ContinueLoop)
}

/// One pass of the countdown: a credit and the player's own start button
/// take the continue.
///
/// ROM: maincpu 0x3f070..0x3f1bc (pass 2)
pub(super) fn count_down_frame(bus: &mut Bus, io: &Io) -> Next {
    if bus.game.timers.continuation.blinks_on() {
        text_block(bus, text::CONTINUE);
    }
    if bus.game.timers.continuation.blinks_off() {
        erase_block(bus, text::CONTINUE);
    }
    let time = bus.game.timers.continuation;
    for (digit, cell) in time.seconds.into_iter().zip(BIG_CELLS) {
        let digit = BIG_DIGITS + 8 * u32::from(digit);
        let [top, bottom] = [0, 4].map(|row| bus.rl(digit + row) | ATTRIBUTES);
        bus.wl(TEXT_LAYER + cell, top);
        bus.wl(TEXT_LAYER + cell + ROW, bottom);
    }
    let hundredths = TEXT_LAYER + HUNDREDTHS_CELL;
    draw_number(bus, &time.hundredths, hundredths, ATTRIBUTE);

    let button = if bus.game.play.mode == GameMode::P1VsCpu {
        P1_START
    } else {
        P2_START
    };
    if start::credits(bus) != 0 && io.system & button == 0 {
        queue_boot_sounds(bus);
        return sleep(1, Flow::ContinueAccept);
    }
    if bus.game.timers.continuation.done {
        return run_out(bus);
    }
    sleep(1, Flow::ContinueLoop)
}

fn erase_countdown(bus: &mut Bus) {
    let [tens, ones] = BIG_CELLS;
    for cell in [tens, ones, tens + ROW, ones + ROW, HUNDREDTHS_CELL] {
        bus.wl(TEXT_LAYER + cell, BLANKS);
    }
}

/// The continue is taken: the credit, then back to the same opponent.
pub(super) fn accept(bus: &mut Bus, io: &Io) -> Next {
    erase_block(bus, text::CONTINUE);
    erase_countdown(bus);
    bus.game.timers.continuation.clear();
    bus.game.inputs.take_credit();
    request_country_palette(bus);
    pause(bus, io, Flow::ContinueCountryPalette)
}

/// The countdown has run out: an effect after another breaks up the
/// screen, slot 2 fading its colours.
///
/// ROM: maincpu 0x3f1bc..0x3f204 (pass 2)
fn run_out(bus: &mut Bus) -> Next {
    bus.queue_sound(sound::STOP);
    request_event(bus, Event::GameOver);
    show_effect(bus, 0, MORE_EFFECTS)
}

/// The game over's effects, for the check at load ([`crate::known`]).
pub(super) fn game_over_templates(rom: Rom<'_>) -> impl Iterator<Item = u32> + '_ {
    (0..=u16::from(MORE_EFFECTS)).map(move |index| rom.long(game_over_entry(index)))
}

/// The game over's entry for effect `index`.
fn game_over_entry(index: u16) -> u32 {
    GAME_OVER_EFFECTS + 8 * u32::from(index)
}

/// Add effect `index` and run them all; `entries_left` more follow it.
fn show_effect(bus: &mut Bus, index: u16, entries_left: u8) -> Next {
    let entry = game_over_entry(index);
    bus.spawn_effect_absolute(bus.rl(entry), None);
    bus.run_effects();
    let effect_ticks = bus.rw(entry + 4);
    let next = Flow::GameOverCycle {
        index,
        effect_ticks,
        entries_left,
    };
    sleep(1, next)
}

/// A frame of the effects, `effect_ticks` of them to the next one. The
/// eleventh is the last: its count is not read.
///
/// ROM: maincpu 0x3f204..0x3f25a (pass 2)
pub(super) fn run_effects(bus: &mut Bus, index: u16, effect_ticks: u16, entries_left: u8) -> Next {
    let effect_ticks = effect_ticks.wrapping_sub(1);
    if effect_ticks != 0 {
        bus.run_effects();
        let next = Flow::GameOverCycle {
            index,
            effect_ticks,
            entries_left,
        };
        return sleep(1, next);
    }
    let index = index + 1;
    let layers = bus.rw(GAME_OVER_EFFECTS + 8 * index as u32 + 6);
    if layers != 0 {
        gfx_off(bus, layers as u8);
        erase_countdown(bus);
    }
    let entries_left = entries_left.wrapping_sub(1);
    let next = show_effect(bus, index, entries_left);
    if entries_left == 0 {
        return sleep(1, Flow::GameOverDrain);
    }
    next
}

/// Let the effects end, then wait for slot 2.
///
/// ROM: maincpu 0x3f25a..0x3f278 (pass 2)
pub(super) fn drain_effects(bus: &mut Bus) -> Next {
    if bus.live_effect_count() == 0 {
        return sleep(1, Flow::GameOverAwaitEvent);
    }
    bus.run_effects();
    sleep(1, Flow::GameOverDrain)
}

/// The game is over for whoever played: each has a place in the ranking to
/// look for, P1 first. A stage chosen for the game is done with, and so is a
/// mirror: a game begun later has neither (sf1-port's ADR-0066 and ADR-0067).
///
/// ROM: maincpu 0x3f2d0..0x3f2e0 (pass 2)
pub(super) fn game_over(bus: &mut Bus) -> Next {
    bus.game.chosen_stage = None;
    bus.game.mirror = None;
    bus.game.play.scene = Scene::P1_ALONE;
    ranking::check(bus, PlayerId::P1, RankingReturn::GameOverP1)
        .unwrap_or_else(|| game_over_second(bus))
}

/// ROM: maincpu 0x3f2e0..0x3f2f0 (pass 2)
pub(super) fn game_over_second(bus: &mut Bus) -> Next {
    bus.game.play.scene = Scene::P2_ALONE;
    ranking::check(bus, PlayerId::P2, RankingReturn::GameOverP2)
        .unwrap_or_else(|| show_game_over(bus))
}

/// ROM: maincpu 0x3f2f0..0x3f33c (pass 2)
pub(super) fn show_game_over(bus: &mut Bus) -> Next {
    gfx_off(bus, SPRITES | BACKGROUND | TEXT);
    bus.game.view.fg_scroll = 0;
    add_fg_scroll(bus, GAME_OVER_FG);
    request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
    bus.queue_sound(sound::GAME_OVER);
    sleep(1, Flow::GameOverPalette)
}

pub(super) fn hold_game_over(bus: &mut Bus) -> Next {
    gfx_on(bus, FOREGROUND);
    sleep(GAME_OVER_FRAMES, Flow::GameOverHold)
}

/// Forget the game: the start screen if a credit is left, or the attract
/// mode.
///
/// ROM: maincpu 0x3f33c..0x3f388 (pass 2)
pub(super) fn reset(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    bus.game.system.mode = Mode::Attract;
    let play = &mut bus.game.play;
    play.round = 0;
    play.mode = GameMode::NoGame;
    play.scene = Scene::NONE;
    play.match_winner = None;
    play.fight = 0;
    play.stage = 0;
    if start::credits(bus) != 0 {
        return start::open(scheduler, bus, io);
    }
    scheduler.kill(bus, SCREEN_SLOT);
    attract::start(scheduler, bus)
}
