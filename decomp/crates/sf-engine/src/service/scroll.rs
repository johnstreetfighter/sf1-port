//! The scroll test: P1's stick moves the foreground, P2's the background,
//! and each layer loads the colours of the part of it that is in view.

use super::state::{LayerControl, ServiceScreens};
use super::{draw_blocks, erase_menu, LABEL_COLOUR, VALUE_COLOUR};
use crate::display::text::write_hex_word;
use crate::display::{add_bg_scroll, add_fg_scroll, gfx_on, request_palette};
use crate::fighter::Bus;
use crate::flow::layout::{BACKGROUND, BG_PALETTE, FG_PALETTE, FOREGROUND, TEXT_LAYER};
use crate::tasks::Io;

/// Where the scroll test sleeps, a frame each time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScrollStep {
    /// The colours loading: the foreground's, then the background's.
    ForegroundPalette,
    Ready,
    /// The test's loop.
    Loop,
    /// The foreground's new colours loading; the background's half of the
    /// frame is still to come.
    BackgroundNext,
}

crate::canonical::canonical_enum!(ScrollStep, "ScrollStep.v1";
    ForegroundPalette => 0,
    Ready => 1,
    Loop => 2,
    BackgroundNext => 3,
);

const HEADINGS: u32 = 0x48dd6;
const HEADING_COUNT: u32 = 5;

/// The grid: a tick at each of 7 rows of 6; the numbers along its top and
/// down its side.
const TICKS: u32 = TEXT_LAYER + 0x1c0;
const TICK: u16 = 0x6045;
const GRID_ROWS: u32 = 7;
const GRID_COLUMNS: u32 = 6;
const GRID_ROW: u32 = 0x200;
const GRID_COLUMN: u32 = 8;
const TOP_NUMBERS: u32 = TEXT_LAYER + 0x1c4;
const SIDE_NUMBERS: u32 = TEXT_LAYER + 0x2bc;
/// The corner's 0; and the side's last number, which is a line too high, kept
/// deliberately.
const CORNER: u32 = TEXT_LAYER + 0x1bc;
const LAST_NUMBER: u32 = TEXT_LAYER + 0xe3c;
const NUMBER_COLOUR: u16 = 0x6000;

/// One of the two layers in the test.
#[derive(Clone, Copy, Debug)]
struct Layer {
    control: fn(&mut ServiceScreens) -> &mut LayerControl,
    scroll: fn(&Bus) -> u16,
    add_scroll: fn(&mut Bus, u16),
    /// The stretches of the layer, its first place and its last, and the
    /// colours of each.
    stretches: u32,
    colours: u32,
    palette: u16,
    /// Where its two edges are shown.
    left_cell: u32,
    right_cell: u32,
}

const FG: Layer = Layer {
    control: |screens| &mut screens.foreground,
    scroll: |bus| bus.game.view.fg_scroll,
    add_scroll: add_fg_scroll,
    stretches: 0x48f10,
    colours: 0x48f28,
    palette: FG_PALETTE,
    left_cell: TEXT_LAYER + 0x69c,
    right_cell: TEXT_LAYER + 0x6a8,
};
const BG: Layer = Layer {
    control: |screens| &mut screens.background,
    scroll: |bus| bus.game.view.bg_scroll,
    add_scroll: add_bg_scroll,
    stretches: 0x48fba,
    colours: 0x48fd2,
    palette: BG_PALETTE,
    left_cell: TEXT_LAYER + 0x51c,
    right_cell: TEXT_LAYER + 0x528,
};

/// A direction held counts again after so many looks.
const LOOKS_AGAIN: u8 = 4;

const STRETCH_COUNT: u32 = 6;
/// The screen's width.
const SCREEN: u16 = 0x100;
/// The four directions, a byte each; and a step and a wait for each, the
/// last direction's first.
const DIRECTIONS: u32 = 0x49060;
const DIRECTION_COUNT: u32 = 4;
const DIRECTION_STEPS: u32 = 0x49064;

/// ROM: maincpu 0x48da4..0x48e6a (pass 2)
pub(super) fn open(bus: &mut Bus) -> ScrollStep {
    erase_menu(bus);
    draw_blocks(bus, HEADINGS, HEADING_COUNT);
    for row in 0..GRID_ROWS {
        for column in 0..GRID_COLUMNS {
            bus.ww(TICKS + GRID_ROW * row + GRID_COLUMN * column, TICK);
        }
    }
    bus.ww(CORNER, NUMBER_COLOUR);
    for k in 0..GRID_COLUMNS {
        let number = NUMBER_COLOUR + k as u16;
        bus.ww(TOP_NUMBERS + GRID_COLUMN * k, number);
        bus.ww(SIDE_NUMBERS + GRID_ROW * k, number + 1);
    }
    bus.ww(LAST_NUMBER, NUMBER_COLOUR + GRID_ROWS as u16);
    bus.game.view.fg_scroll = 0;
    bus.game.view.bg_scroll = 0;
    // Each layer clears twice its own state: the foreground the
    // background's too, and the background the strengths that the first
    // screen showed.
    bus.game.service.background = LayerControl::default();
    show_first(bus, FG);
    ScrollStep::ForegroundPalette
}

/// From one sleep to the next. Only the foreground's new colours keep the
/// background waiting for a frame.
pub(super) fn step(bus: &mut Bus, io: &Io, from: ScrollStep) -> ScrollStep {
    match from {
        ScrollStep::ForegroundPalette => {
            begin_background(bus);
            return ScrollStep::Ready;
        }
        ScrollStep::Ready => gfx_on(bus, FOREGROUND | BACKGROUND),
        ScrollStep::Loop | ScrollStep::BackgroundNext => {}
    }
    if from != ScrollStep::BackgroundNext && move_foreground(bus, io) {
        return ScrollStep::BackgroundNext;
    }
    move_background(bus, io);
    ScrollStep::Loop
}

/// ROM: maincpu 0x48e6a..0x48e96 (pass 2)
fn begin_background(bus: &mut Bus) {
    bus.game.service.input.strengths = [0; 4];
    show_first(bus, BG);
}

impl Layer {
    fn control<'a>(self, bus: &'a mut Bus) -> &'a mut LayerControl {
        (self.control)(&mut bus.game.service)
    }
}

/// The layer at its start, with the first stretch's colours.
fn show_first(bus: &mut Bus, layer: Layer) {
    *layer.control(bus) = LayerControl::default();
    (layer.add_scroll)(bus, 0);
    draw_edges(bus, layer);
    load_colours(bus, layer, bus.rl(layer.colours));
}

/// ROM: maincpu 0x48e96..0x48f10 (pass 2)
fn move_foreground(bus: &mut Bus, io: &Io) -> bool {
    move_layer(bus, FG, !io.in1 as u8)
}

/// ROM: maincpu 0x48f40..0x48ff4 (pass 2)
fn move_background(bus: &mut Bus, io: &Io) {
    move_layer(bus, BG, (!io.in1 >> 8) as u8);
}

/// A frame of a layer. Whether it asks for new colours.
fn move_layer(bus: &mut Bus, layer: Layer, stick: u8) -> bool {
    look_at_stick(bus, layer, stick & 0xf);
    let control = layer.control(bus);
    if control.wait != 0 {
        control.wait -= 1;
        return false;
    }
    let step = std::mem::take(&mut control.step);
    if step != 0 {
        (layer.add_scroll)(bus, step as u16);
        draw_edges(bus, layer);
    }
    let place = (layer.scroll)(bus);
    let last = |k| bus.rw(layer.stretches + 4 * k + 2);
    let Some(stretch) = (0..STRETCH_COUNT).find(|&k| place <= last(k)) else {
        return false;
    };
    let colours = bus.rl(layer.colours + 4 * stretch);
    if colours == layer.control(bus).colours {
        return false;
    }
    load_colours(bus, layer, colours);
    true
}

fn load_colours(bus: &mut Bus, layer: Layer, colours: u32) {
    layer.control(bus).colours = colours;
    request_palette(bus, colours, layer.palette);
}

/// Take a step from the stick, unless one is still to be made. Two
/// directions at once are none.
///
/// ROM: maincpu 0x48ff4..0x490a4 (pass 2)
fn look_at_stick(bus: &mut Bus, layer: Layer, stick: u8) {
    let direction = (0..DIRECTION_COUNT).find(|&k| bus.rb(DIRECTIONS + k) == stick);
    let step = direction.map(|direction| {
        let step = DIRECTION_STEPS + 2 * (DIRECTION_COUNT - 1 - direction);
        (bus.rb(step) as i8, bus.rb(step + 1))
    });
    let control = layer.control(bus);
    if control.step != 0 {
        return;
    }
    let Some((step, wait)) = step else {
        (control.held, control.looks) = (0, 0);
        return;
    };
    if control.held == stick {
        control.looks = control.looks.wrapping_add(1) % LOOKS_AGAIN;
        if control.looks == 0 {
            control.held = 0;
        }
        return;
    }
    *control = LayerControl {
        wait,
        step,
        held: stick,
        looks: 0,
        ..*control
    };
}

/// ROM: maincpu 0x490a4..0x490ce (pass 2); maincpu 0x490ce..0x490f8 (pass 2)
fn draw_edges(bus: &mut Bus, layer: Layer) {
    let left = (layer.scroll)(bus);
    write_hex_word(bus, layer.left_cell, left, LABEL_COLOUR);
    write_hex_word(
        bus,
        layer.right_cell,
        left.wrapping_add(SCREEN),
        VALUE_COLOUR,
    );
}
