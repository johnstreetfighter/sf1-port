//! The attract mode: the title's pan over its picture, the logo, the
//! ranking, and one round of a demo fight, over and over. Slot 3 draws the
//! copyright and INSERT COIN over all of it ([`super::watch`]).

use super::layout::{
    sound, text, BACKGROUND, BG_PALETTE, FG_PALETTE, FOREGROUND, RANKING_COLOURS, SCREEN_SLOT,
    SPRITES, TEXT, TITLE_BG_COLOURS, TITLE_FG_COLOURS, TITLE_SCROLL, TITLE_SCROLLS, TITLE_TEXTS,
    TITLE_TEXT_COUNT, WATCH_ENTRY, WATCH_SLOT,
};
use super::state::GameMode;
use super::{objects, ranking, select, sleep, Flow, Next, RankingReturn};
use crate::display::{
    add_bg_scroll, add_fg_scroll, clear_text_layer, erase_block, gfx_off, gfx_on, request_palette,
    text_block,
};
use crate::fighter::Bus;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The logo's frames: over the picture, then alone. The second is two
/// sleeps in the original, as a sleep's count is a byte.
const LOGO_FRAMES: u8 = 60;
const LOGO_ALONE: [u8; 2] = [240, 60];
/// The demo's difficulty, before its recorded input.
const DEMO_DIFFICULTY: u32 = 0x3cebe;

/// Start the attract mode, slot 3's half with it.
///
/// ROM: maincpu 0x3ccae..0x3ccc2 (pass 2)
pub(super) fn start(scheduler: &mut Scheduler, bus: &mut Bus) -> Next {
    scheduler.spawn(bus, WATCH_SLOT, WATCH_ENTRY);
    begin(bus)
}

/// The top of the loop: a dark screen and the title's colours.
///
/// ROM: maincpu 0x3ccc2..0x3ccec (pass 2)
pub(super) fn begin(bus: &mut Bus) -> Next {
    gfx_off(bus, SPRITES | FOREGROUND | BACKGROUND | TEXT);
    clear_text_layer(bus);
    request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
    sleep(1, Flow::AttractStart)
}

pub(super) fn show_title(bus: &mut Bus) -> Next {
    request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
    gfx_on(bus, FOREGROUND | BACKGROUND | TEXT);
    scroll_title(bus, 0)
}

/// Pan over the title's picture from position `step` on. Each position is
/// held for its frames; the last has none and goes on to the texts.
///
/// ROM: maincpu 0x3ccec..0x3cd60 (pass 2)
pub(super) fn scroll_title(bus: &mut Bus, step: u16) -> Next {
    for step in step..TITLE_SCROLLS {
        let entry = TITLE_SCROLL + 8 * step as u32;
        let [fg, bg, frames, sound] = [0, 2, 4, 6].map(|field| bus.rw(entry + field));
        bus.game.view.fg_scroll = 0;
        bus.game.view.bg_scroll = 0;
        add_fg_scroll(bus, fg);
        add_bg_scroll(bus, bg);
        if sound != 0 {
            bus.queue_sound(sound);
        }
        if frames != 0 {
            return sleep(frames as u8, Flow::AttractScroll { step });
        }
    }
    show_text(bus, 0)
}

fn show_text(bus: &mut Bus, index: u16) -> Next {
    let entry = TITLE_TEXTS + 8 * index as u32;
    text_block(bus, bus.rl(entry));
    let sound = bus.rw(entry + 6);
    if sound != 0 {
        bus.queue_sound(sound);
    }
    let frames = bus.rw(entry + 4) as u8;
    sleep(frames, Flow::AttractTitleBlock { index })
}

/// Text `index` has been shown: the next one, or the logo after the last.
///
/// ROM: maincpu 0x3cd60..0x3cdc8 (pass 2)
pub(super) fn after_text(bus: &mut Bus, index: u16) -> Next {
    erase_block(bus, bus.rl(TITLE_TEXTS + 8 * index as u32));
    if index + 1 < TITLE_TEXT_COUNT {
        return show_text(bus, index + 1);
    }
    text_block(bus, text::LOGO);
    sleep(LOGO_FRAMES, Flow::AttractLogoHold)
}

pub(super) fn leave_logo(bus: &mut Bus) -> Next {
    gfx_off(bus, FOREGROUND | BACKGROUND);
    let second_sleep = false;
    sleep(LOGO_ALONE[0], Flow::AttractWait300 { second_sleep })
}

pub(super) fn hold_logo() -> Next {
    let second_sleep = true;
    sleep(LOGO_ALONE[1], Flow::AttractWait300 { second_sleep })
}

/// The logo makes way for the ranking.
///
/// ROM: maincpu 0x3ce30..0x3ce54 (pass 2)
pub(super) fn show_ranking(bus: &mut Bus) -> Next {
    erase_block(bus, text::LOGO);
    gfx_on(bus, BACKGROUND);
    request_palette(bus, RANKING_COLOURS, BG_PALETTE);
    ranking::show(bus, RankingReturn::Attract)
}

/// The ranking has been shown: a game against the CPU begins, which the
/// recorded input plays, at a difficulty of its own. It passes over the
/// country select.
///
/// ROM: maincpu 0x3ce54..0x3ce8c (pass 2)
pub(super) fn start_demo(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    gfx_off(bus, BACKGROUND | TEXT);
    bus.game.settings.difficulty_switch = bus.game.settings.difficulty;
    bus.game.play.recorded_at = 0;
    bus.game.settings.difficulty = bus.rb(DEMO_DIFFICULTY);
    let play = &mut bus.game.play;
    play.slow_motion = false;
    play.route = 0;
    play.stage = 0;
    play.fight = 0;
    play.mode = GameMode::P1VsCpu;
    select::open(scheduler, bus, io)
}

/// The demo's round is over, however it ended.
///
/// ROM: maincpu 0x3ce8c..0x3cebc (pass 2)
pub(super) fn end_demo(scheduler: &mut Scheduler, bus: &mut Bus) -> Next {
    bus.queue_sound(sound::STOP);
    bus.game.settings.difficulty = bus.game.settings.difficulty_switch;
    objects::clear_all(bus);
    scheduler.kill(bus, SCREEN_SLOT);
    begin(bus)
}
