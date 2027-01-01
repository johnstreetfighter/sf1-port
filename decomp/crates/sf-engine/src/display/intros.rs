//! The screens before a fight: the map with the plane, the country, and
//! the next opponent.

use super::layers::{set_bg_scroll, set_fg_scroll};
use super::screens::{finish, pause, sleep, Next, Screen, COUNTRY_FRAMES, MAP_FRAMES};
use super::{
    clear_text_layer, erase_block, gfx_off, gfx_on, request_country_palette, request_palette,
    request_stage_palette, route_table, text_block,
};
use crate::fighter::Bus;
use crate::rom::Rom;
use crate::flow::layout::{
    BACKGROUND, BG_PALETTE, FG_PALETTE, FOREGROUND, ROUTES, STAGES, TEXT, TITLE_BG_COLOURS,
    TITLE_FG_COLOURS,
};
use crate::flow::stage::fight_number;
use crate::flow::state::GameMode;
use crate::tasks::Io;

/// Per route, the plane's templates: a pointer for each flight.
const PLANES: u32 = 0x3f822;
const MAP_FG: u16 = 0x1980;

/// Per route, an entry for each stage's country: the foreground's place,
/// and the country's number.
const COUNTRIES: u32 = 0x3f8fa;
/// By a country's number, its name's text and its voice (a word).
const COUNTRY_TEXTS: u32 = 0x3f97e;
const COUNTRY_VOICES: u32 = 0x3f992;

/// Per route, each opponent's place on the background, for P1 and for P2.
const PLACES_P1: u32 = 0x3fa66;
const PLACES_P2: u32 = 0x3fad6;
const VERSUS_BG: u16 = 0x780;
const NEXT_OPPONENT: u16 = 0x33;

/// The map with the plane on its way, except before the first country.
///
/// ROM: maincpu 0x3f812..0x3f87c (pass 2)
pub(super) fn travel(bus: &mut Bus, io: &Io) -> Next {
    let stage = bus.game.play.stage as u32;
    if stage == 0 {
        return show_country(bus, io);
    }
    let plane = route_table(bus, PLANES) + 4 * (stage - 1);
    gfx_off(bus, BACKGROUND | TEXT);
    gfx_on(bus, FOREGROUND);
    set_fg_scroll(bus, MAP_FG);
    request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
    let frames = bus.rw(MAP_FRAMES) as u8;
    sleep(frames, Screen::TravelMapSpawn { plane })
}

/// The planes, one for each flight to a stage after the first, for every
/// country a game can start in, for the check at load ([`crate::known`]).
pub(crate) fn plane_templates(rom: Rom<'_>) -> Vec<u32> {
    (0..ROUTES)
        .flat_map(|route| {
            let planes = rom.long(PLANES + 4 * route);
            (1..u32::from(STAGES)).map(move |stage| rom.long(planes + 4 * (stage - 1)))
        })
        .collect()
}

pub(super) fn launch_plane(bus: &mut Bus, plane: u32) -> Next {
    bus.spawn_effect_absolute(bus.rl(plane), None);
    bus.run_effects();
    sleep(1, Screen::TravelMapLoop)
}

/// A frame of the plane's flight, until its stream ends.
///
/// ROM: maincpu 0x3f87c..0x3f8a4 (pass 2)
pub(super) fn fly_plane(bus: &mut Bus) -> Next {
    if bus.live_effect_count() == 0 {
        return sleep(60, Screen::TravelMapEnd);
    }
    bus.run_effects();
    sleep(1, Screen::TravelMapLoop)
}

/// The country's picture; none before a stage chosen for a versus game.
///
/// ROM: maincpu 0x3f8e4..0x3f93c (pass 2)
pub(super) fn show_country(bus: &mut Bus, io: &Io) -> Next {
    clear_text_layer(bus);
    if crate::stages::chosen(bus.game).is_some() {
        // The route's country is not the chosen stage's: its screen is
        // skipped, as sf1-port's is (its ADR-0066). The fight's foreground
        // palette, the stage's, is still asked for here, and the screen
        // ends after the frame that loads it, as a round's result does.
        request_country_palette(bus);
        return pause(bus, io, Screen::ResultSettle);
    }
    let entry = route_table(bus, COUNTRIES) + 4 * bus.game.play.stage as u32;
    gfx_off(bus, BACKGROUND);
    gfx_on(bus, FOREGROUND | TEXT);
    set_fg_scroll(bus, bus.rw(entry));
    request_country_palette(bus);
    pause(bus, io, Screen::CountryIntro { entry, stage: 0 })
}

fn country(bus: &Bus, entry: u32) -> u32 {
    bus.rw(entry + 2) as u32
}

/// Its name, written and spoken.
///
/// ROM: maincpu 0x3f93c..0x3f964 (pass 2)
pub(super) fn name_country(bus: &mut Bus, entry: u32) -> Next {
    let country = country(bus, entry);
    bus.queue_sound(bus.rw(COUNTRY_VOICES + 2 * country));
    text_block(bus, bus.rl(COUNTRY_TEXTS + 4 * country));
    let frames = bus.rw(COUNTRY_FRAMES) as u8;
    sleep(frames, Screen::CountryIntro { entry, stage: 1 })
}

/// ROM: maincpu 0x3f964..0x3f97e (pass 2)
pub(super) fn leave_country(bus: &mut Bus, entry: u32) -> Next {
    let country = country(bus, entry);
    erase_block(bus, bus.rl(COUNTRY_TEXTS + 4 * country));
    finish(bus)
}

/// The next opponent's picture on the background, then the stage's
/// colours; in versus the two fighters', and the stage's colours last.
///
/// ROM: maincpu 0x3f9ec..0x3fb34 (pass 2)
pub(super) fn show_opponent(bus: &mut Bus, io: &Io) -> Next {
    let places = match bus.game.play.mode {
        GameMode::P1VsCpu => PLACES_P1,
        GameMode::P2VsCpu => PLACES_P2,
        _ => {
            gfx_off(bus, FOREGROUND | TEXT);
            set_bg_scroll(bus, VERSUS_BG);
            bus.queue_sound(NEXT_OPPONENT);
            request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
            gfx_on(bus, BACKGROUND);
            return sleep(120, Screen::VersusIntro { stage: 0 });
        }
    };
    bus.queue_sound(NEXT_OPPONENT);
    gfx_off(bus, FOREGROUND | TEXT);
    let place = route_table(bus, places) + 2 * fight_number(bus);
    set_bg_scroll(bus, bus.rw(place));
    gfx_on(bus, BACKGROUND);
    request_stage_palette(bus);
    pause(bus, io, Screen::OpponentIntro { stage: 0 })
}

pub(super) fn load_versus_stage(bus: &mut Bus, io: &Io) -> Next {
    request_stage_palette(bus);
    pause(bus, io, Screen::VersusIntro { stage: 2 })
}

/// ROM: maincpu 0x3fb34..0x3fb52 (pass 2)
pub(super) fn leave_opponent(bus: &mut Bus) -> Next {
    gfx_off(bus, BACKGROUND | FOREGROUND);
    gfx_on(bus, TEXT);
    finish(bus)
}
