//! The registers behind the picture: the two scrolls and the graphics
//! control, each with a copy of what was last written; the palettes, which
//! the vblank loads; and the stage's place on the scroll layers.

use super::{fight_word, route_table};
use crate::fighter::Bus;
use crate::flow::layout::{BG_PALETTE, FG_PALETTE};
use crate::scheduler::state::PaletteRequest;
use crate::scheduler::vblank::SYSTEM_PALETTE_DONE;
use crate::tasks::Io;

/// The graphics control's bits the scheduler and the power-on use: one
/// pulsed by the boot's set-up, one pulsed before each repeat of a palette
/// load (MAME's port ignores both); the flip, the text layer, and all the
/// layers with the sprites.
pub(crate) const GFX_BOOT_PULSE: u8 = 0x01;
pub(crate) const GFX_PALETTE_PULSE: u8 = 0x02;
pub(crate) const GFX_FLIP: u8 = 0x04;
pub(crate) const GFX_TEXT: u8 = 0x08;
pub(crate) const GFX_LAYERS: u8 = 0xe8;

/// The colours of a palette load: 256, a word each.
const PALETTE_BYTES: u32 = 0x200;
/// Per route, the countries' palettes and the stages'.
const COUNTRY_COLOURS: u32 = 0x436e8;
const STAGE_COLOURS: u32 = 0x43778;

/// Per route, the place of each opponent's stage on the foreground layer
/// and on the background: a word each.
pub(crate) const FG_PLACES: u32 = 0x437ee;
const BG_PLACES: u32 = 0x437fe;
/// The camera's place at a round's start, half way along the stage.
const CAMERA_START: u16 = 0xc0;
/// Where the background's drift ends, and its frames before the last of a
/// step.
const DRIFT_END: u16 = 0x200;
const DRIFT_LAST_FRAME: u8 = 4;

// ---- the registers ---------------------------------------------------------------

/// Switch the layers of `mask` on.
///
/// ROM: maincpu 0x3b644..0x3b654 (pass 2)
pub(crate) fn gfx_on(bus: &mut Bus, mask: u8) {
    set_graphics(bus, bus.game.system.graphics | mask);
}

/// Switch the layers of `mask` off.
///
/// ROM: maincpu 0x3b690..0x3b6a2 (pass 2)
pub(crate) fn gfx_off(bus: &mut Bus, mask: u8) {
    set_graphics(bus, bus.game.system.graphics & !mask);
}

pub(crate) fn set_graphics(bus: &mut Bus, control: u8) {
    bus.game.system.graphics = control;
    *bus.gfxctrl = control;
    *bus.flip_screen = control & GFX_FLIP != 0;
}

/// Scroll the foreground on by `by`.
///
/// ROM: maincpu 0x3b674..0x3b682 (pass 2)
pub(crate) fn add_fg_scroll(bus: &mut Bus, by: u16) {
    set_fg_scroll(bus, bus.game.view.fg_scroll.wrapping_add(by));
}

/// Scroll the background on by `by`.
///
/// ROM: maincpu 0x3b682..0x3b690 (pass 2)
pub(crate) fn add_bg_scroll(bus: &mut Bus, by: u16) {
    set_bg_scroll(bus, bus.game.view.bg_scroll.wrapping_add(by));
}

pub(crate) fn set_fg_scroll(bus: &mut Bus, to: u16) {
    bus.game.view.fg_scroll = to;
    *bus.fg_scroll = to;
}

/// Set the foreground's register alone, and not its copy.
pub(crate) fn set_fg_scroll_register(bus: &mut Bus, to: u16) {
    *bus.fg_scroll = to;
}

pub(crate) fn set_bg_scroll(bus: &mut Bus, to: u16) {
    bus.game.view.bg_scroll = to;
    *bus.bg_scroll = to;
}

// ---- the palettes ----------------------------------------------------------------

/// Copy the palette at `colours` to `offset` in the palette RAM. The task
/// that loads one itself then sleeps a frame, and asks [`palette_loaded`].
///
/// ROM: maincpu 0x3b5f8..0x3b602 (pass 2); maincpu 0x3b61c..0x3b634 (pass 2)
pub(crate) fn upload_palette(bus: &mut Bus, colours: u32, offset: u16) {
    for i in 0..PALETTE_BYTES {
        let byte = bus.rb(colours + i);
        // The original writes on past the palette RAM; there is nothing.
        if let Some(to) = bus.palette.get_mut(offset as usize + i as usize) {
            *to = byte;
        }
    }
}

/// Whether the palette load of a frame ago is done. While the system
/// port's bit is low it is not: a control bit goes on for a frame, and then
/// the load is done again ([`load_palette_again`]). MAME's port has nothing
/// on the bit and reads it high.
///
/// ROM: maincpu 0x3b602..0x3b612 (pass 2); maincpu 0x3b634..0x3b644 (pass 2)
pub(crate) fn palette_loaded(bus: &mut Bus, io: &Io) -> bool {
    let done = io.system & SYSTEM_PALETTE_DONE != 0;
    if !done {
        gfx_on(bus, GFX_PALETTE_PULSE);
    }
    done
}

/// The control bit off again, and the palette loaded once more.
///
/// ROM: maincpu 0x3b612..0x3b61c (pass 2)
pub(crate) fn load_palette_again(bus: &mut Bus, colours: u32, offset: u16) {
    gfx_off(bus, GFX_PALETTE_PULSE);
    upload_palette(bus, colours, offset);
}

/// Ask the vblank to load the palette at `colours`.
pub(crate) fn request_palette(bus: &mut Bus, colours: u32, offset: u16) {
    bus.game.system.palette = PaletteRequest {
        pending: true,
        source: colours,
        offset,
    };
}

/// Ask for the country's palette, the foreground's. The original sleeps
/// here as the fight's loop does; the caller sleeps for it.
///
/// ROM: maincpu 0x436b8..0x436e8 (pass 2)
pub(crate) fn request_country_palette(bus: &mut Bus) {
    request_palette(bus, stage_entry(bus, COUNTRY_COLOURS), FG_PALETTE);
}

/// Ask for the stage's palette, the background's. The caller sleeps, as
/// for [`request_country_palette`].
///
/// ROM: maincpu 0x43748..0x43778 (pass 2)
pub(crate) fn request_stage_palette(bus: &mut Bus) {
    request_palette(bus, stage_entry(bus, STAGE_COLOURS), BG_PALETTE);
}

/// The entry of `tables`, a table of longs for each route with one for
/// each country on it (the countries' palettes, the stages'), for the
/// current fight: the chosen stage's country's in the first route's, or
/// the route's own.
fn stage_entry(bus: &Bus, tables: u32) -> u32 {
    match crate::stages::chosen(bus.game) {
        Some(stage) => bus.rl(bus.rl(tables) + 4 * stage.country_index()),
        None => bus.rl(route_table(bus, tables) + 4 * bus.game.play.stage as u32),
    }
}

// ---- the stage behind the fighters -------------------------------------------------

/// Bring the fight's stage onto both scroll layers, the camera in its
/// middle: the opponent's, or the one chosen for a versus game.
///
/// ROM: maincpu 0x437d8..0x4384a (pass 2)
pub(crate) fn stage_reset(bus: &mut Bus) {
    let [fg, bg] = [FG_PLACES, BG_PLACES].map(|tables| fight_word(bus, tables));
    set_fg_scroll(bus, fg.wrapping_add(CAMERA_START));
    bus.game.view.camera = CAMERA_START;
    set_bg_scroll(bus, bg);
    bus.game.view.drift = 0;
}

/// A frame of the background's slow drift: a dot every fifth, and back to
/// its start from the end. Only the count of 4 makes a step, kept
/// deliberately: one past it would go round through 255.
///
/// ROM: maincpu 0x438ea..0x4392c (pass 2)
pub(crate) fn drift_stage(bus: &mut Bus) {
    let frames = bus.game.view.drift_frames;
    if frames != DRIFT_LAST_FRAME {
        bus.game.view.drift_frames = frames.wrapping_add(1);
        return;
    }
    bus.game.view.drift_frames = 0;
    let drift = bus.game.view.drift;
    let by = if drift == DRIFT_END {
        DRIFT_END.wrapping_neg()
    } else {
        1
    };
    bus.game.view.drift = drift.wrapping_add(by);
    add_bg_scroll(bus, by);
}
