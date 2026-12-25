//! The service mode's menu (slot 1): a cursor that blinks on one of seven
//! tests, and the wait while slot 2 runs the one chosen.

use super::{
    clear_strengths, draw_blocks, erase_blocks, input, leaves, open_screen, p1_stick, patterns,
    punched, stick, watch_buttons, ITEM_SLOT, MENU_BLOCKS, MENU_BLOCK_COUNT,
};
use crate::display::{erase_block, gfx_on, text_block};
use crate::fighter::Bus;
use crate::flow::layout::TEXT;
use crate::scheduler::Scheduler;
use crate::tasks::{Io, Yield};

/// Where slot 1 sleeps in the service mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Menu {
    /// The task is new.
    Opened,
    /// The cursor's test is shown, or not: the two halves of its blink.
    Shown {
        item: u8,
    },
    Hidden {
        item: u8,
    },
    /// Slot 2 runs a test; then the menu comes back.
    InTest {
        item: u8,
    },
    Back {
        item: u8,
    },
}

crate::canonical::canonical_enum!(Menu, "Menu.v1";
    Opened => 0,
    Shown { item } => 1,
    Hidden { item } => 2,
    InTest { item } => 3,
    Back { item } => 4,
);

const ITEMS: u8 = 7;
/// The tests' text blocks, after the two of the menu's heading, and their
/// tasks' entries.
const ITEM_BLOCKS: u32 = MENU_BLOCKS + 8;
const ITEM_ENTRIES: u32 = 0x4874e;
/// The blocks of the first screen that make way for the menu: all but the
/// heading.
const OLD_BLOCK_COUNT: u32 = 5;
const BLINK_FRAMES: u8 = 6;

/// From one sleep to the next.
///
/// ROM: maincpu 0x48644..0x48678 (pass 2)
pub(crate) fn step(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, from: Menu) -> (Menu, Yield) {
    match from {
        Menu::Opened => {
            watch_buttons(bus);
            clear_strengths(bus);
            erase_blocks(bus, input::BLOCKS, OLD_BLOCK_COUNT);
            draw(bus, io, 0)
        }
        Menu::Back { item } => draw(bus, io, item),
        Menu::Shown { item } => {
            erase_block(bus, block(bus, item));
            (Menu::Hidden { item }, Yield::Sleep(BLINK_FRAMES))
        }
        Menu::Hidden { item } if punched(bus) => {
            let entry = bus.rl(ITEM_ENTRIES + 4 * item as u32);
            scheduler.spawn(bus, ITEM_SLOT, entry);
            (Menu::InTest { item }, Yield::Sleep(1))
        }
        Menu::Hidden { item } => {
            text_block(bus, block(bus, item));
            show(bus, io, item)
        }
        Menu::InTest { item } => {
            let leaves = leaves(bus, io);
            if leaves {
                scheduler.kill(bus, ITEM_SLOT);
                open_screen(bus);
                gfx_on(bus, TEXT);
                patterns::restore_colours(bus);
            }
            clear_strengths(bus);
            let next = if leaves {
                Menu::Back { item }
            } else {
                Menu::InTest { item }
            };
            (next, Yield::Sleep(1))
        }
    }
}

fn block(bus: &Bus, item: u8) -> u32 {
    bus.rl(ITEM_BLOCKS + 4 * item as u32)
}

/// Draw the whole menu. The stick counts as held up until it is let go: it
/// was, to come here.
///
/// ROM: maincpu 0x48678..0x48692 (pass 2)
fn draw(bus: &mut Bus, io: &Io, item: u8) -> (Menu, Yield) {
    draw_blocks(bus, MENU_BLOCKS, MENU_BLOCK_COUNT);
    bus.game.service.last_stick = stick::UP;
    show(bus, io, item)
}

/// Move the cursor by the stick, and show where it is.
///
/// ROM: maincpu 0x48692..0x487f8 (pass 2)
fn show(bus: &mut Bus, io: &Io, item: u8) -> (Menu, Yield) {
    let item = match p1_stick(io) & (stick::UP | stick::DOWN) {
        0 => {
            bus.game.service.last_stick = 0;
            item
        }
        stick::UP if moves(bus, stick::UP) => item.checked_sub(1).unwrap_or(ITEMS - 1),
        stick::UP => item,
        _ if moves(bus, stick::DOWN) => (item + 1) % ITEMS,
        _ => item,
    };
    (Menu::Shown { item }, Yield::Sleep(BLINK_FRAMES))
}

/// Whether a direction held moves the cursor: every other look.
fn moves(bus: &mut Bus, direction: u8) -> bool {
    let last = bus.game.service.last_stick ^ direction;
    bus.game.service.last_stick = last;
    last != 0
}

impl Menu {
    /// Where the original goes on from this sleep.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self) -> u32 {
        match self {
            Menu::Opened => 0x48644,
            Menu::Shown { .. } => 0x4871c,
            Menu::Hidden { .. } => 0x48730,
            Menu::InTest { .. } => 0x4877e,
            Menu::Back { .. } => 0x487e4,
        }
    }
}
