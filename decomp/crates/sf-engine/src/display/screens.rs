//! Slot 2's task: the screens between the fights. It polls for an event
//! ([`event`]), shows its screen, and clears the event's bit, which the
//! task that asked waits for. This module has the short ones: the wipes,
//! the round's announcement, the draw, the slow motion and GAME OVER.

use super::text::COVER;
use super::{erase_block, gfx_off, gfx_on, intros, layers, results, text, text_block, TextWriter};
use crate::fighter::Bus;
use crate::flow::layout::{sound, BACKGROUND, BLANK, FOREGROUND, TEXT_LAYER};
use crate::flow::state::{Event, Scene};
use crate::scheduler::speed_sleep_frames;
use crate::tasks::{Io, Yield};

/// Where slot 2 sleeps. The original keeps the place as a return address
/// and registers; [`crate::scheduler::Scheduler::positions`] gives the
/// address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Screen {
    /// Between the events.
    Poll,
    /// A round's result being typed; held, the CPU's win or a player's;
    /// and the last wait after it.
    ResultTyping {
        writer: TextWriter,
        text: u32,
    },
    ResultHeld {
        text: u32,
    },
    ResultTyped {
        text: u32,
    },
    ResultSettle,
    /// The tally: shown, then after a tick of TIME and one of vitality.
    TallyStart,
    TallyTime,
    TallyVitality,
    /// A wipe, with `column` columns done and the next one's top at `cell`;
    /// `announce` for the one that uncovers a new round.
    Wipe {
        column: u16,
        cell: u16,
        tile: u16,
        announce: bool,
    },
    /// The announcement: the screen covered, the text held, and its two
    /// sounds.
    AnnounceCleared,
    AnnounceHeld,
    AnnounceSound {
        last: bool,
    },
    /// The slow motion after a projectile's hit, in two sleeps.
    SlowMotion {
        first: bool,
    },
    /// The match's result: its text, then the card of a player's win (in
    /// two sleeps) or of the CPU's, or the winner's in versus.
    WinText {
        text: u32,
    },
    WinCard {
        held: bool,
    },
    WinCardCpu,
    VersusWinCard {
        shown: bool,
    },
    /// The next opponent: the colours loading and two holds; in versus the
    /// holds come first.
    OpponentIntro {
        stage: u8,
    },
    VersusIntro {
        stage: u8,
    },
    /// The map: shown (`plane` is where its plane's template is named), the
    /// plane flying, and the map without it.
    TravelMapSpawn {
        plane: u32,
    },
    TravelMapLoop,
    TravelMapEnd,
    /// The country (its `entry` in the table): the colours loading, and two
    /// holds.
    CountryIntro {
        entry: u32,
        stage: u8,
    },
    /// The draw's text being typed, and held.
    DrawTyping {
        writer: TextWriter,
    },
    DrawHeld,
    /// GAME OVER: its colours changing, then held.
    GameOverPalette {
        next: u8,
    },
    GameOverHeld,
}

crate::canonical::canonical_enum!(Screen, "Screen.v1";
    Poll => 0,
    ResultTyping { writer, text } => 1,
    ResultHeld { text } => 2,
    ResultSettle => 3,
    Wipe { column, cell, tile, announce } => 4,
    AnnounceCleared => 5,
    AnnounceHeld => 6,
    AnnounceSound { last } => 7,
    SlowMotion { first } => 8,
    ResultTyped { text } => 9,
    TallyStart => 10,
    TallyTime => 11,
    TallyVitality => 12,
    WinText { text } => 13,
    WinCard { held } => 14,
    WinCardCpu => 15,
    VersusWinCard { shown } => 16,
    OpponentIntro { stage } => 17,
    VersusIntro { stage } => 18,
    TravelMapSpawn { plane } => 19,
    TravelMapLoop => 20,
    TravelMapEnd => 21,
    CountryIntro { entry, stage } => 22,
    DrawTyping { writer } => 23,
    DrawHeld => 24,
    GameOverPalette { next } => 25,
    GameOverHeld => 26,
);

/// The events' screens, by number: code addresses, which name the missing
/// ones where a number has none.
const SCREENS: u32 = 0x3f7d8;
const NO_SCREEN: u32 = 4 * 255;
/// The frames between a typewriter's letters.
pub(super) const TYPING_DELAY: u8 = 3;

/// The wipe: columns of cells from the top, from the right edge to the
/// left.
pub(crate) const WIPE_COLUMNS: u16 = 49;
const WIPE_ROWS: u32 = 28;
const WIPE_START: u16 = 0x170;
const ROW: u32 = 0x80;

/// Per round: the announcement's text (a long), and two sounds.
const ANNOUNCEMENTS: u32 = 0x3fc62;
const ANNOUNCEMENT_BYTES: u32 = 8;
const UNCOVERED: u16 = 0x27;
/// Per round, the draw's text.
const DRAW_TEXTS: u32 = 0x3ff18;
/// GAME OVER's colours: 25 steps of one colour, each with the frames to
/// the next.
const GAME_OVER_COLOURS: u32 = 0x3ffb8;
const GAME_OVER_STEPS: u8 = 25;
const GAME_OVER_COLOUR: usize = 0x22;
const GAME_OVER_FG: u16 = 0xc00;

/// Frames the original holds in the code of its sleeps. The engine reads
/// these from there, so that a changed ROM changes them: the scenario
/// tests' negative controls patch them.
pub(super) const COUNTRY_FRAMES: u32 = 0x3b564;
pub(super) const MAP_FRAMES: u32 = 0x3b56c;
const GAME_OVER_FRAMES: u32 = 0x3b574;

/// Where slot 2 sleeps next, and for how long.
pub(super) type Next = (Screen, Yield);

pub(super) fn sleep(frames: u8, next: Screen) -> Next {
    (next, Yield::Sleep(frames))
}

/// Sleep as the fight's loop does.
pub(super) fn pause(bus: &Bus, io: &Io, next: Screen) -> Next {
    sleep(speed_sleep_frames(bus, io.dsw1), next)
}

/// The event is over: back to the poll.
pub(super) fn finish(bus: &mut Bus) -> Next {
    bus.game.play.scene.event = false;
    sleep(1, Screen::Poll)
}

/// Ask for a screen. The original waits here for its end; the caller
/// sleeps and does so.
///
/// ROM: maincpu 0x422d0..0x422ec (pass 2)
pub(crate) fn request_event(bus: &mut Bus, event: Event) {
    bus.game.play.event = event;
    bus.game.play.scene.event = true;
}

/// Slot 2's step: from the place `at` to its next sleep.
pub(crate) fn run(bus: &mut Bus, io: &Io, at: &mut Screen) -> Yield {
    let (next, then) = step(bus, io, *at);
    *at = next;
    then
}

fn step(bus: &mut Bus, io: &Io, at: Screen) -> Next {
    match at {
        Screen::Poll => poll(bus, io),

        Screen::Wipe {
            column,
            cell,
            tile,
            announce,
        } => wipe(bus, column, cell, tile, announce),
        Screen::AnnounceCleared => announce(bus),
        Screen::AnnounceHeld => start_wipe(bus, BLANK, true),
        Screen::AnnounceSound { last: false } => {
            bus.queue_sound(sound::STOP);
            sleep(2, Screen::AnnounceSound { last: true })
        }
        Screen::SlowMotion { first: true } => sleep(30, Screen::SlowMotion { first: false }),
        Screen::SlowMotion { first: false } => end_slow_motion(bus),
        Screen::DrawTyping { writer } => type_draw(bus, writer),
        Screen::GameOverPalette { next } => game_over(bus, next),
        Screen::AnnounceSound { last: true } | Screen::DrawHeld | Screen::GameOverHeld => {
            finish(bus)
        }

        Screen::ResultTyping { writer, text } => results::type_result(bus, writer, text),
        Screen::ResultHeld { text } => {
            erase_block(bus, text);
            sleep(30, Screen::ResultSettle)
        }
        Screen::ResultSettle => finish(bus),
        Screen::ResultTyped { text } => results::start_tally(bus, text),
        Screen::TallyStart | Screen::TallyTime => results::tally_time(bus),
        Screen::TallyVitality => results::tally_vitality(bus),
        Screen::WinText { text } => results::show_card(bus, text),
        Screen::WinCard { held: false } => sleep(30, Screen::WinCard { held: true }),
        Screen::VersusWinCard { shown: false } => results::show_versus_card(bus),
        Screen::WinCard { held: true }
        | Screen::WinCardCpu
        | Screen::VersusWinCard { shown: true } => finish(bus),

        Screen::TravelMapSpawn { plane } => intros::launch_plane(bus, plane),
        Screen::TravelMapLoop => intros::fly_plane(bus),
        Screen::TravelMapEnd => intros::show_country(bus, io),
        Screen::CountryIntro { entry, stage: 0 } => intros::name_country(bus, entry),
        Screen::CountryIntro { entry, stage: 1 } => {
            sleep(30, Screen::CountryIntro { entry, stage: 2 })
        }
        Screen::CountryIntro { entry, .. } => intros::leave_country(bus, entry),
        Screen::OpponentIntro { stage: 0 } => sleep(120, Screen::OpponentIntro { stage: 1 }),
        Screen::OpponentIntro { stage: 1 } => sleep(30, Screen::OpponentIntro { stage: 2 }),
        Screen::VersusIntro { stage: 0 } => sleep(30, Screen::VersusIntro { stage: 1 }),
        Screen::VersusIntro { stage: 1 } => intros::load_versus_stage(bus, io),
        Screen::OpponentIntro { .. } | Screen::VersusIntro { .. } => intros::leave_opponent(bus),
    }
}

/// Start the screen asked for, if one is.
///
/// ROM: maincpu 0x3f7b0..0x3f812 (pass 2)
fn poll(bus: &mut Bus, io: &Io) -> Next {
    if !bus.game.play.scene.event {
        return sleep(1, Screen::Poll);
    }
    match bus.game.play.event {
        Event::Country => intros::travel(bus, io),
        Event::CountryAlone => intros::show_country(bus, io),
        Event::Opponent => intros::show_opponent(bus, io),
        Event::Announce => cover(bus),
        Event::Wipe => start_wipe(bus, COVER, false),
        Event::RoundResult => results::show_result(bus),
        Event::Draw => {
            let text = bus.rl(DRAW_TEXTS + 4 * bus.game.play.round as u32);
            let writer = TextWriter::new(bus, text, TYPING_DELAY);
            type_draw(bus, writer)
        }
        Event::SlowMotion => {
            bus.game.play.event = Event::None;
            bus.game.play.slow_motion = true;
            sleep(60, Screen::SlowMotion { first: true })
        }
        Event::GameOver => game_over(bus, 0),
        Event::MatchResult => results::show_match_result(bus),
        // Never asked for: the original jumps to the word 255 places into
        // its table.
        Event::None => {
            bus.note(bus.rl(SCREENS + NO_SCREEN));
            (Screen::Poll, Yield::Halt)
        }
    }
}

// ---- the wipes and the round's announcement ----------------------------------------

fn start_wipe(bus: &mut Bus, tile: u16, announce: bool) -> Next {
    wipe(bus, 0, WIPE_START, tile, announce)
}

/// The next column of a wipe, every other frame; or its end.
///
/// ROM: maincpu 0x3fbf8..0x3fc62 (pass 2); maincpu 0x3fc8a..0x3fcd4 (pass 2)
fn wipe(bus: &mut Bus, column: u16, cell: u16, tile: u16, announce: bool) -> Next {
    if column < WIPE_COLUMNS {
        for row in 0..WIPE_ROWS {
            bus.ww(TEXT_LAYER + cell as u32 + ROW * row, tile);
        }
        let next = Screen::Wipe {
            column: column + 1,
            cell: cell.wrapping_sub(2),
            tile,
            announce,
        };
        return sleep(2, next);
    }
    if announce {
        gfx_on(bus, BACKGROUND | FOREGROUND);
        bus.queue_sound(UNCOVERED);
        return sleep(2, Screen::AnnounceSound { last: false });
    }
    bus.queue_sound(sound::STOP);
    finish(bus)
}

/// Cover the screen for the announcement, unless the scene is the fight's
/// with nothing but the event in it.
///
/// ROM: maincpu 0x3fba2..0x3fbc2 (pass 2)
fn cover(bus: &mut Bus) -> Next {
    gfx_off(bus, BACKGROUND | FOREGROUND);
    if bus.game.play.scene
        == (Scene {
            event: true,
            ..Scene::FIGHT
        })
    {
        return announce(bus);
    }
    text::cover_screen(bus);
    sleep(6, Screen::AnnounceCleared)
}

/// The round's text, with its sounds.
///
/// ROM: maincpu 0x3fbc2..0x3fbf8 (pass 2)
fn announce(bus: &mut Bus) -> Next {
    let round = ANNOUNCEMENTS + ANNOUNCEMENT_BYTES * bus.game.play.round as u32;
    text_block(bus, bus.rl(round));
    let voice = bus.rw(round + 4);
    if voice != 0 {
        bus.queue_sound(voice);
    }
    bus.queue_sound(bus.rw(round + 6));
    sleep(60, Screen::AnnounceHeld)
}

// ---- the draw, the slow motion, GAME OVER -------------------------------------------

/// The draw's text, typed and held. The wipe of the next round clears it.
///
/// ROM: maincpu 0x3fef2..0x3ff18 (pass 2)
fn type_draw(bus: &mut Bus, mut writer: TextWriter) -> Next {
    match writer.run(bus) {
        Some(frames) => sleep(frames, Screen::DrawTyping { writer }),
        None => sleep(120, Screen::DrawHeld),
    }
}

/// Back to full speed. Another event asked for meanwhile is still to be
/// shown, so its bit stays.
///
/// ROM: maincpu 0x3ff2c..0x3ff5a (pass 2)
fn end_slow_motion(bus: &mut Bus) -> Next {
    bus.game.play.slow_motion = false;
    if bus.game.play.event == Event::None {
        return finish(bus);
    }
    sleep(1, Screen::Poll)
}

/// The next step of GAME OVER's colour; after the last, its picture.
///
/// ROM: maincpu 0x3ff5a..0x3ffb8 (pass 2)
fn game_over(bus: &mut Bus, step: u8) -> Next {
    if step < GAME_OVER_STEPS {
        let entry = GAME_OVER_COLOURS + 4 * step as u32;
        let colour = bus.rw(entry).to_be_bytes();
        bus.palette[GAME_OVER_COLOUR..GAME_OVER_COLOUR + 2].copy_from_slice(&colour);
        let frames = bus.rw(entry + 2) as u8;
        return sleep(frames, Screen::GameOverPalette { next: step + 1 });
    }
    layers::set_fg_scroll(bus, GAME_OVER_FG);
    gfx_on(bus, FOREGROUND);
    bus.queue_sound(sound::GAME_OVER);
    sleep(bus.rw(GAME_OVER_FRAMES) as u8, Screen::GameOverHeld)
}
