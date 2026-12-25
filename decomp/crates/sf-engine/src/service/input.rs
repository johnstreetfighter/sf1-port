//! The service mode's first screen (slot 0): the input ports bit by bit,
//! the strengths of the last punches and kicks, and the sound test.

use super::ram_test::RamErrors;
use super::state::{PORTS_HEADER, PORT_COLUMNS};
use super::{
    clear_strengths, draw_blocks, leaves, open_screen, p1_stick, punched, stick, watch_buttons,
    LABEL_COLOUR, MENU_ENTRY, MENU_SLOT, VALUE_COLOUR,
};
use crate::display::layers::{load_palette_again, palette_loaded, upload_palette, GFX_BOOT_PULSE};
use crate::display::text::write_hex_byte;
use crate::display::{gfx_off, gfx_on};
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::flow::layout::{BLANK, TEXT, TEXT_LAYER};
use crate::flow::state::{GameMode, Scene};
use crate::scheduler::boot::queue_boot_sounds;
use crate::scheduler::layout::BOOT_PALETTES;
use crate::scheduler::Scheduler;
use crate::tasks::{Io, Yield};

/// Where slot 0 sleeps in the service mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputTest {
    /// The task is new.
    Opened {
        errors: RamErrors,
    },
    /// One of the boot's palettes loading, and loading once more.
    Palette {
        palette: u8,
        errors: RamErrors,
    },
    PaletteAgain {
        palette: u8,
        errors: RamErrors,
    },
    /// The screen's loop, with the sound chosen.
    Loop {
        sound: u8,
    },
}

crate::canonical::canonical_enum!(InputTest, "InputTest.v1";
    Opened { errors } => 0,
    Palette { palette, errors } => 1,
    PaletteAgain { palette, errors } => 2,
    Loop { sound } => 3,
);

/// The screen's text blocks, the service mode's heading last: the menu
/// keeps that one.
pub(super) const BLOCKS: u32 = 0x486c0;
const BLOCK_COUNT: u32 = 6;
/// The marks of a RAM that failed: NG, as tiles.
const WORK_MARK: u32 = TEXT_LAYER + 0x6be;
const TEXT_MARK: u32 = TEXT_LAYER + 0x5be;
const NG: u32 = 0x17_0010;

/// The text layer's bytes from a port's row to the next.
const PORT_ROW: usize = 0x80;
/// The two ports with nothing on them are shown as they are read, the
/// others turned over.
const UNUSED_PORTS: std::ops::Range<usize> = 2..4;

/// Where the four strengths are shown, a word each.
const STRENGTH_CELLS: u32 = 0x49a8e;

/// The sound test looks at the stick every fifth frame.
const FRAMES_A_LOOK: u8 = 5;
const SOUND_CELL: u32 = TEXT_LAYER + 0x652;
/// The bit of a sound's number that is not sent.
const NOT_SENT: u8 = 0x40;

/// From one sleep to the next.
///
/// ROM: maincpu 0x483f8..0x484d4 (pass 2)
pub(crate) fn step(
    scheduler: &mut Scheduler,
    bus: &mut Bus,
    io: &Io,
    from: InputTest,
) -> (InputTest, Yield) {
    match from {
        InputTest::Opened { errors } => {
            open_screen(bus);
            load(bus, 0, errors)
        }
        InputTest::Palette { palette, errors } => {
            if !palette_loaded(bus, io) {
                let again = InputTest::PaletteAgain { palette, errors };
                return (again, Yield::Sleep(1));
            }
            if palette as usize + 1 < BOOT_PALETTES.len() {
                return load(bus, palette + 1, errors);
            }
            draw_screen(bus, errors);
            watch_buttons(bus);
            frame(scheduler, bus, io, 0)
        }
        InputTest::PaletteAgain { palette, errors } => {
            let (colours, offset) = BOOT_PALETTES[palette as usize];
            load_palette_again(bus, colours, offset);
            (InputTest::Palette { palette, errors }, Yield::Sleep(1))
        }
        InputTest::Loop { sound } => frame(scheduler, bus, io, sound),
    }
}

fn load(bus: &mut Bus, palette: u8, errors: RamErrors) -> (InputTest, Yield) {
    let (colours, offset) = BOOT_PALETTES[palette as usize];
    upload_palette(bus, colours, offset);
    (InputTest::Palette { palette, errors }, Yield::Sleep(1))
}

fn draw_screen(bus: &mut Bus, errors: RamErrors) {
    draw_blocks(bus, BLOCKS, BLOCK_COUNT);
    if errors.work {
        bus.wl(WORK_MARK, NG);
    }
    if errors.text {
        bus.wl(TEXT_MARK, NG);
    }
    gfx_on(bus, TEXT | GFX_BOOT_PULSE);
    gfx_off(bus, GFX_BOOT_PULSE);
    bus.game.service.input.frames = 0;
    show_strengths(bus, [0; 4]);
}

/// A frame of the screen. It ends the task when P1 goes on to the menu.
///
/// ROM: maincpu 0x484d4..0x48644 (pass 2)
fn frame(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, mut sound: u8) -> (InputTest, Yield) {
    draw_ports(bus, io);
    draw_strengths(bus);
    if choose_sound(bus, io, &mut sound)
        && punched(bus)
        && turn_over(&mut bus.game.service.input.punch_turned)
    {
        bus.queue_sound((sound & !NOT_SENT) as u16);
    }
    let leaves = leaves(bus, io);
    if leaves {
        bus.game.play.mode = GameMode::NoGame;
        bus.game.play.scene = Scene::NONE;
        queue_boot_sounds(bus);
        scheduler.spawn(bus, MENU_SLOT, MENU_ENTRY);
    }
    clear_strengths(bus);
    let then = if leaves { Yield::Exit } else { Yield::Sleep(1) };
    (InputTest::Loop { sound }, then)
}

/// Show the ports, a row each, with a blank between the bytes.
fn draw_ports(bus: &mut Bus, io: &Io) {
    let ports = std::array::from_fn(|port| {
        let read = io.port_word(port);
        match UNUSED_PORTS.contains(&port) {
            true => read,
            false => !read,
        }
    });
    bus.game.service.input.ports = Some(ports);
    let [place, _, attribute] = PORTS_HEADER;
    let first = TEXT_LAYER + u32::from(place);
    for (row, port) in (first..).step_by(PORT_ROW).zip(ports) {
        for (cell, bit) in (row..).step_by(2).zip(PORT_COLUMNS) {
            let tile = bit.map_or(BLANK, |bit| port >> bit & 1);
            bus.ww(cell, tile | attribute);
        }
    }
    // The original has made a text block of them, whose end silences the
    // typewriter.
    bus.game.play.text_sound = 0;
}

/// Show each player's last punch and kick; a new one replaces it.
fn draw_strengths(bus: &mut Bus) {
    let mut shown = bus.game.service.input.strengths;
    let players = [PlayerId::P1, PlayerId::P2];
    let buttons = players
        .into_iter()
        .flat_map(|p| Button::BOTH.map(|b| (p, b)));
    for (shown, (player, button)) in shown.iter_mut().zip(buttons) {
        match bus.player(player).strength(button) {
            0 => {}
            strength => *shown = strength,
        }
    }
    bus.game.service.input.strengths = shown;
    show_strengths(bus, shown);
}

fn show_strengths(bus: &mut Bus, strengths: [u8; 4]) {
    for (at, strength) in (STRENGTH_CELLS..).step_by(2).zip(strengths) {
        let cell = TEXT_LAYER + u32::from(bus.rw(at));
        write_hex_byte(bus, cell, strength, VALUE_COLOUR);
    }
}

/// Every fifth frame, step the sound's number up or down by the stick.
/// Whether the button counts in this frame: not where a direction's turn
/// is the one passed over, kept deliberately.
fn choose_sound(bus: &mut Bus, io: &Io, sound: &mut u8) -> bool {
    let input = &mut bus.game.service.input;
    input.frames = input.frames.wrapping_add(1);
    if input.frames != FRAMES_A_LOOK {
        return true;
    }
    input.frames = 0;
    let (turn, by) = match p1_stick(io) {
        stick::UP => (Some(&mut input.up_turned), 1),
        stick::DOWN => (Some(&mut input.down_turned), 0xff),
        _ => (None, 0),
    };
    if turn.is_some_and(|turn| !turn_over(turn)) {
        return false;
    }
    *sound = sound.wrapping_add(by);
    write_hex_byte(bus, SOUND_CELL, *sound, LABEL_COLOUR);
    true
}

/// Turn a direction or the button over: whether it counts this time.
fn turn_over(turned: &mut bool) -> bool {
    *turned = !*turned;
    *turned
}

impl InputTest {
    /// Where the original goes on from this sleep.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self) -> u32 {
        match self {
            InputTest::Opened { .. } => 0x483f8,
            InputTest::Palette { .. } => 0x3b634,
            InputTest::PaletteAgain { .. } => 0x3b612,
            InputTest::Loop { .. } => 0x485ee,
        }
    }
}
