//! The country select: from which country to start, out of two or four by
//! the countries setting. P1's stick and buttons choose, whoever plays;
//! five seconds without a button take the country shown.

use super::layout::{
    sound, text, BACKGROUND, CORNER_COUNTRIES, COUNTRY_MARKERS, FG_PALETTE, FOREGROUND, ROUTE_CODE,
    ROUTE_STORE_BYTES, ROUTE_STORE_POINTER, SCREEN_ENTRY, SCREEN_SLOT, SELECT4_COLOURS,
    SELECT_COLOURS, SPRITES, TEXT,
};
use super::state::Scene;
use super::timers::START_SELECT;
use super::{pause, sleep, Flow, Next};
use crate::display::{
    add_fg_scroll, erase_block, erase_block_2x2, gfx_off, gfx_on, request_palette, text_block,
    text_block_2x2,
};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::inputs::buttons::reset_latches;
use crate::scheduler::state::Mode;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The countries' numbers, as [`super::state::Play`]'s route holds them.
const JAPAN: u8 = 0;
const USA: u8 = 2;

/// The stick's bits, set while held.
const STICK: u8 = 0x0f;
const RIGHT: u8 = 1;
const LEFT: u8 = 2;
const DOWN: u8 = 4;
const UP: u8 = 8;

/// The scroll to each select's picture.
const SCROLL_TWO: u16 = 0x4200;
const SCROLL_FOUR: u16 = 0x4380;

/// ROM: maincpu 0x3e04c..0x3e0e6 (pass 2); maincpu 0x3e1e4..0x3e252 (pass 2)
pub(super) fn open(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    if bus.game.system.mode == Mode::Attract {
        return leave(scheduler, bus, io);
    }
    let four = !bus.game.settings.two_countries;
    text_block(bus, text::SELECT_MAP);
    text_block_2x2(bus, text::SELECT_HEADING);
    let (scroll, colours, next) = if four {
        text_block(bus, bus.rl(COUNTRY_MARKERS));
        (SCROLL_FOUR, SELECT4_COLOURS, Flow::CountrySelect4Arm)
    } else {
        for block in [text::JAPAN, text::USA, text::JAPAN_MARKER] {
            text_block(bus, block);
        }
        (SCROLL_TWO, SELECT_COLOURS, Flow::CountrySelectArm)
    };
    bus.game.view.fg_scroll = 0;
    add_fg_scroll(bus, scroll);
    request_palette(bus, colours, FG_PALETTE);
    gfx_off(bus, SPRITES | BACKGROUND);
    gfx_on(bus, FOREGROUND | TEXT);
    bus.game.play.route = JAPAN;
    bus.queue_sound(sound::SELECT);
    sleep(1, next)
}

/// Start the time, with no button held over from the start screen.
///
/// ROM: maincpu 0x3e0e6..0x3e110 (pass 2); maincpu 0x3e252..0x3e27c (pass 2)
pub(super) fn arm(bus: &mut Bus, next: Flow) -> Next {
    bus.game.play.route = JAPAN;
    bus.game.timers.starts = START_SELECT;
    reset_latches(bus);
    bus.player_mut(PlayerId::P1).clear_strengths();
    bus.game.play.scene = Scene::P1_ALONE;
    sleep(1, next)
}

/// Whether the choice is made: the time is out, or P1 has hit a button.
fn chosen(bus: &Bus) -> bool {
    let p1 = bus.player(PlayerId::P1);
    bus.game.timers.select.done || p1.punch != 0 || p1.kick != 0
}

/// What P1 holds: the stick, and the buttons above it.
fn held(bus: &Bus) -> u8 {
    !bus.input_byte(bus.player(PlayerId::P1).stick)
}

/// One pass of the two-country select. The whole input byte is compared,
/// so a direction counts only alone, kept deliberately.
///
/// ROM: maincpu 0x3e110..0x3e1e4 (pass 2)
pub(super) fn frame_two(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    if chosen(bus) {
        bus.queue_sound(sound::STOP);
        bus.game.play.scene = Scene::NONE;
        // Another heading than the one on the screen, a row lower, so that
        // one's upper half stays, kept deliberately. The country's screen
        // clears it.
        erase_block_2x2(bus, text::SELECT_OLD_HEADING);
        for block in [text::JAPAN, text::USA, text::JAPAN_MARKER, text::USA_MARKER] {
            erase_block(bus, block);
        }
        gfx_off(bus, FOREGROUND | TEXT);
        return leave(scheduler, bus, io);
    }
    let to = match held(bus) {
        LEFT => Some((JAPAN, text::JAPAN_MARKER, text::USA_MARKER)),
        RIGHT => Some((USA, text::USA_MARKER, text::JAPAN_MARKER)),
        _ => None,
    };
    if let Some((country, marker, old)) = to {
        if bus.game.play.route != country {
            bus.game.play.route = country;
            text_block(bus, marker);
            erase_block(bus, old);
        }
    }
    sleep(1, Flow::CountrySelectLoop { first: false })
}

/// One pass of the four-country select, the marker at `column` and `row`
/// of the map's four corners. A diagonal does nothing.
///
/// ROM: maincpu 0x3e27c..0x3e372 (pass 2)
pub(super) fn frame_four(
    scheduler: &mut Scheduler,
    bus: &mut Bus,
    io: &Io,
    mut column: u16,
    mut row: u16,
) -> Next {
    let marker = |bus: &Bus, country: u8| bus.rl(COUNTRY_MARKERS + 4 * country as u32);
    let shown = bus.game.play.route;
    if chosen(bus) {
        bus.queue_sound(sound::STOP);
        bus.game.play.scene = Scene::NONE;
        erase_block(bus, marker(bus, shown));
        erase_block(bus, text::SELECT_MAP);
        erase_block_2x2(bus, text::SELECT_HEADING);
        gfx_off(bus, FOREGROUND | TEXT);
        return leave(scheduler, bus, io);
    }
    let stick = held(bus) & STICK;
    match stick {
        UP => row = 0,
        DOWN => row = 1,
        LEFT => column = 0,
        RIGHT => column = 1,
        _ => {}
    }
    if matches!(stick, UP | DOWN | LEFT | RIGHT) {
        let country = bus.rb(CORNER_COUNTRIES + (2 * row + column) as u32);
        if country != shown {
            bus.game.play.route = country;
            erase_block(bus, marker(bus, shown));
            text_block(bus, marker(bus, country));
        }
    }
    let first = false;
    sleep(1, Flow::CountrySelect4Loop { first, column, row })
}

/// A country taken with no select shown (a direct start, sf1-port's SM3).
/// The select's own countdown and latches are not set going: nothing
/// after it reads them before starting them anew.
pub(super) fn leave_directly(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, route: u8) -> Next {
    bus.game.play.route = route;
    leave(scheduler, bus, io)
}

/// The route's opponents, and slot 2 for the screens between the fights.
/// The original has a run of 15 stores for each route; the pointers are
/// read out of them.
///
/// ROM: maincpu 0x3e372..0x3e59c (pass 2)
fn leave(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    gfx_on(bus, SPRITES);
    let stores = bus.rl(ROUTE_CODE + 4 * bus.game.play.route as u32);
    bus.game.play.opponent_tables = std::array::from_fn(|i| {
        bus.rl(stores + ROUTE_STORE_BYTES * i as u32 + ROUTE_STORE_POINTER)
    });
    scheduler.spawn(bus, SCREEN_SLOT, SCREEN_ENTRY);
    pause(bus, io, Flow::StageStart)
}
