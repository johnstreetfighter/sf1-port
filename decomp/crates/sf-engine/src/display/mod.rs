//! The display: the text layer, the scroll and the palettes, slot 2's
//! screens between the fights, the effects and the camera (subsystem 4 of
//! docs/lift-plan.md).
//!
//! | Module | What it holds |
//! | --- | --- |
//! | [`layers`] | the scroll and graphics registers, the palettes, the stage's place and drift |
//! | [`text`] | text blocks, their typewriter, the whole layer |
//! | [`decimal`] | decimal numbers: their arithmetic, and drawing them |
//! | [`hud`] | the scores, TIME, the health bars and round markers, the tally |
//! | [`screens`] | slot 2's task: a screen for each event it is asked for |
//! | [`intros`], [`results`] | its screens before a fight, and after one |
//! | [`effects`] | the effect objects: sparks, projectiles, the map's plane |
//! | [`camera`] | the camera, which follows the fighters |
//! | [`state`] | the effects' state, and the sprites |

pub(crate) mod camera;
pub(crate) mod decimal;
pub(crate) mod effects;
pub(crate) mod hud;
mod intros;
pub(crate) mod layers;
mod results;
pub(crate) mod screens;
pub(crate) mod state;
pub(crate) mod text;

pub(crate) use decimal::{draw_digits, draw_number, draw_number_blanked};
pub(crate) use layers::{
    add_bg_scroll, add_fg_scroll, gfx_off, gfx_on, request_country_palette, request_palette,
    request_stage_palette,
};
pub(crate) use intros::plane_templates;
pub(crate) use screens::request_event;
pub(crate) use text::{
    clear_text_layer, erase_block, erase_block_2x2, text_block, text_block_2x2, TextWriter,
};

use crate::fighter::Bus;

/// The route's own entry of `tables`, a pointer for each route.
fn route_table(bus: &Bus, tables: u32) -> u32 {
    bus.rl(tables + 4 * bus.game.play.route as u32)
}

/// The word of `tables`, a table of words for each route with one for
/// each fight on it (the stages' places, their tunes), for the current
/// fight: the chosen stage's in the first route's, whose fights are the
/// stages in their order (sf1-port's ADR-0066), or the route's own.
pub(crate) fn fight_word(bus: &Bus, tables: u32) -> u16 {
    match crate::stages::chosen(bus.game) {
        Some(stage) => bus.rw(bus.rl(tables) + 2 * stage.index()),
        None => bus.rw(route_table(bus, tables) + 2 * crate::flow::stage::fight_number(bus)),
    }
}
