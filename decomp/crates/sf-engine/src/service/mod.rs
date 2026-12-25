//! The service mode, which the self-test switch starts in place of the
//! game (subsystem 8 of docs/lift-plan.md). It keeps
//! three slots busy, one after the other:
//!
//! | Slot | Module | What it does |
//! | --- | --- | --- |
//! | | [`ram_test`] | the RAM test, before the scheduler runs |
//! | 0 | [`input`] | the inputs, the DIP switches and the sounds |
//! | 1 | [`menu`] | the menu of the seven tests, once the first screen is left |
//! | 2 | [`item`] | the test chosen: [`patterns`], [`characters`], [`sprites`], [`scroll`], [`outputs`] |

pub(crate) mod characters;
pub(crate) mod input;
pub(crate) mod item;
pub(crate) mod menu;
pub(crate) mod outputs;
pub(crate) mod patterns;
pub mod ram_test;
pub(crate) mod scroll;
pub(crate) mod sprites;
pub(crate) mod state;

use crate::display::layers::set_fg_scroll_register;
use crate::display::{clear_text_layer, erase_block, gfx_off, text_block};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::flow::state::{GameMode, Scene};
use crate::inputs::buttons::reset_latches;
use crate::inputs::outputs::{aux_control_off, coin_control_off};
use crate::scheduler::boot::boot_init;
use crate::scheduler::layout::SERVICE_ENTRY;
use crate::tasks::{Io, Task};

/// The menu's slot and its entry; the tests' slot.
const MENU_SLOT: u8 = 1;
const MENU_ENTRY: u32 = 0x48644;
const ITEM_SLOT: u8 = 2;

/// The layers a test shows.
const ALL_LAYERS: u8 = 0xff;
/// The bits of the auxiliary control a new screen clears.
const AUX_BITS: u16 = 0x00ff;

/// The text blocks of the menu, its heading first; the same list once more
/// where the tests erase it.
const MENU_BLOCKS: u32 = 0x486d4;
const MENU_BLOCKS_ERASED: u32 = 0x492b2;
const MENU_BLOCK_COUNT: u32 = 9;

/// Text cells' colours, by what they are used for.
const LABEL_COLOUR: u16 = 0x9000;
const VALUE_COLOUR: u16 = 0x5000;

/// P1's stick in IN1's low byte, once turned over.
pub(crate) mod stick {
    pub(crate) const RIGHT: u8 = 1;
    pub(crate) const LEFT: u8 = 2;
    pub(crate) const DOWN: u8 = 4;
    pub(crate) const UP: u8 = 8;
}

fn p1_stick(io: &Io) -> u8 {
    !io.in1 as u8 & 0x0f
}

/// Whether a latched strength is one of the medium or the heavy button.
/// The light one's does not count.
fn pressed(strength: u8) -> bool {
    strength > 4
}

fn punched(bus: &Bus) -> bool {
    pressed(bus.player(PlayerId::P1).punch)
}

/// Whether P1 leaves the screen: a kick with the stick held up.
fn leaves(bus: &Bus, io: &Io) -> bool {
    p1_stick(io) & stick::UP != 0 && pressed(bus.player(PlayerId::P1).kick)
}

fn clear_strengths(bus: &mut Bus) {
    bus.player_mut(PlayerId::P1).clear_strengths();
    bus.player_mut(PlayerId::P2).clear_strengths();
}

/// Let the vblank latch both players' buttons, as in a versus fight.
fn watch_buttons(bus: &mut Bus) {
    reset_latches(bus);
    bus.game.play.mode = GameMode::Versus;
    bus.game.play.scene = Scene::FIGHT;
}

/// Start a screen: no layers, no text, the outputs off.
///
/// ROM: maincpu 0x3b5c8..0x3b5f8 (pass 2)
fn open_screen(bus: &mut Bus) {
    boot_init(bus);
    clear_text_layer(bus);
    gfx_off(bus, ALL_LAYERS);
    coin_control_off(bus, !0);
    aux_control_off(bus, AUX_BITS);
    set_fg_scroll_register(bus, 0);
}

/// Draw the text blocks a list of pointers names.
fn draw_blocks(bus: &mut Bus, list: u32, count: u32) {
    for k in 0..count {
        text_block(bus, bus.rl(list + 4 * k));
    }
}

fn erase_blocks(bus: &mut Bus, list: u32, count: u32) {
    for k in 0..count {
        erase_block(bus, bus.rl(list + 4 * k));
    }
}

/// ROM: maincpu 0x4929c..0x492b2 (pass 2)
fn erase_menu(bus: &mut Bus) {
    erase_blocks(bus, MENU_BLOCKS_ERASED, MENU_BLOCK_COUNT);
}

/// A row of the sixteen hex digits, two cells apart.
fn draw_digit_row(bus: &mut Bus, cell: u32, colour: u16) {
    for digit in 0..16 {
        bus.ww(cell + 4 * digit as u32, colour + digit);
    }
}

/// The service mode's task a slot's new entry starts.
pub(crate) fn entered(slot: u8, entry: u32) -> Option<Task> {
    match (slot, entry) {
        (0, SERVICE_ENTRY) => {
            // The engine's RAM never fails.
            let errors = ram_test::RamErrors::default();
            Some(Task::ServiceInput(input::InputTest::Opened { errors }))
        }
        (MENU_SLOT, MENU_ENTRY) => Some(Task::ServiceMenu(menu::Menu::Opened)),
        (ITEM_SLOT, _) => item::entered(entry).map(Task::ServiceItem),
        _ => None,
    }
}
