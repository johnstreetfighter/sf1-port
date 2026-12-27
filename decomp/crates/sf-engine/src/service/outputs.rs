//! The output test: each of the board's output bits on for half a second
//! and off for half a second, in turn, over a scene with one sprite.

use super::sprites::{sprites, FIRST_SPRITE};
use super::{draw_blocks, erase_menu};
use crate::display::layers::{set_bg_scroll, set_fg_scroll, set_graphics, GFX_LAYERS};
use crate::display::state::Sprite;
use crate::display::{gfx_off, gfx_on, request_palette};
use crate::fighter::Bus;
use crate::flow::layout::{BG_PALETTE, FG_PALETTE, TEXT_LAYER, TITLE_BG_COLOURS, TITLE_FG_COLOURS};
use crate::inputs::outputs::{aux_control_off, aux_control_on, coin_control_off, coin_control_on};
use crate::rom::Rom;
use crate::routines::{Handler, OutputRoutine};

/// Where the output test sleeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutputStep {
    /// The colours loading: the foreground's, then the background's.
    ForegroundPalette,
    Ready,
    /// All outputs as they were, before one of them; and with it on.
    Off {
        output: u8,
    },
    On {
        output: u8,
    },
}

crate::canonical::canonical_enum!(OutputStep, "OutputStep.v1";
    ForegroundPalette => 0,
    Ready => 1,
    Off { output } => 2,
    On { output } => 3,
);

const HEADINGS: u32 = 0x4917a;
const HEADING_COUNT: u32 = 7;
/// The scene's places on the two layers, and the sprite in it.
const FG_SCENE: u16 = 0x13a0;
const BG_SCENE: u16 = 0x1380;
const SPRITE_CODE: u16 = 0x8c;
const SPRITE_ATTRIBUTE: u16 = 0x402;
const SPRITE_Y: u16 = 0x90;
const SPRITE_X: u16 = 0x108;

/// The outputs in turn, 6 bytes each: the routine that switches it on, and
/// its bit.
const OUTPUTS: u32 = 0x491ee;
const OUTPUT_SIZE: u32 = 6;
pub(crate) const OUTPUT_COUNT: u8 = 25;
const FRAMES: u8 = 30;

/// The two outputs that are not a port's: the sprite's flips, and those of
/// a character of the heading.
const SPRITE_FLIPS: u16 = 0xfb00;
const CHARACTER: u32 = TEXT_LAYER + 0x5c2;
const CHARACTER_FLIPS: u16 = 0x0c00;

/// ROM: maincpu 0x490f8..0x4917a (pass 2)
pub(super) fn open(bus: &mut Bus) -> OutputStep {
    erase_menu(bus);
    draw_blocks(bus, HEADINGS, HEADING_COUNT);
    for sprite in sprites() {
        let mut hidden = bus.game.sprite(sprite);
        hidden.hide();
        *bus.game.sprite_mut(sprite) = hidden;
    }
    let sprite = Sprite {
        code: SPRITE_CODE,
        attribute: SPRITE_ATTRIBUTE,
        y: SPRITE_Y,
        x: SPRITE_X,
    };
    *bus.game.sprite_mut(FIRST_SPRITE) = sprite;
    set_fg_scroll(bus, FG_SCENE);
    set_bg_scroll(bus, BG_SCENE);
    request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
    OutputStep::ForegroundPalette
}

/// From one sleep to the next, and its frames.
pub(super) fn step(bus: &mut Bus, from: OutputStep) -> (OutputStep, u8) {
    match from {
        OutputStep::ForegroundPalette => {
            request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
            (OutputStep::Ready, 1)
        }
        OutputStep::Ready => {
            all_off(bus);
            (OutputStep::Off { output: 0 }, FRAMES)
        }
        OutputStep::Off { output } => {
            switch_on(bus, output);
            (OutputStep::On { output }, FRAMES)
        }
        OutputStep::On { output } => {
            all_off(bus);
            let output = (output + 1) % OUTPUT_COUNT;
            (OutputStep::Off { output }, FRAMES)
        }
    }
}

/// ROM: maincpu 0x49196..0x491d0 (pass 2)
fn all_off(bus: &mut Bus) {
    set_graphics(bus, GFX_LAYERS);
    aux_control_off(bus, !0);
    coin_control_off(bus, !0);
    let mut sprite = bus.game.sprite(FIRST_SPRITE);
    sprite.attribute &= !SPRITE_FLIPS;
    *bus.game.sprite_mut(FIRST_SPRITE) = sprite;
    bus.ww(CHARACTER, bus.rw(CHARACTER) & !CHARACTER_FLIPS);
}

/// The entry of an output.
fn entry_of(output: u8) -> u32 {
    OUTPUTS + OUTPUT_SIZE * u32::from(output)
}

/// Each output's entry and the bytes it names in its routine's place, for
/// the check at load ([`crate::known`]).
pub(crate) fn routines(rom: Rom<'_>) -> impl Iterator<Item = (u32, u32)> + '_ {
    (0..OUTPUT_COUNT).map(move |output| (entry_of(output), rom.long(entry_of(output))))
}

/// ROM: maincpu 0x491d0..0x4929c (pass 2)
fn switch_on(bus: &mut Bus, output: u8) {
    let entry = entry_of(output);
    let bits = bus.rw(entry + 4);
    let Some(routine) = bus.routine(Handler::<OutputRoutine>::of(bus.rl(entry))) else {
        return;
    };
    match routine {
        OutputRoutine::FlipSprite => {
            let mut sprite = bus.game.sprite(FIRST_SPRITE);
            sprite.attribute |= bits;
            *bus.game.sprite_mut(FIRST_SPRITE) = sprite;
        }
        OutputRoutine::FlipCharacter => bus.ww(CHARACTER, bus.rw(CHARACTER) | bits),
        OutputRoutine::CoinControlOn => coin_control_on(bus, bits),
        OutputRoutine::AuxControlOn => aux_control_on(bus, bits),
        OutputRoutine::GraphicsOff => gfx_off(bus, bits as u8),
        OutputRoutine::GraphicsOn => gfx_on(bus, bits as u8),
    }
}
