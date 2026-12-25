//! The ending, after the last country: five scenes with two cards each, a
//! message, and the staff's names.

use super::bonus::hold_frames;
use super::layout::{BACKGROUND, BG_PALETTE, FOREGROUND, RANKING_COLOURS, SPRITES, TEXT};
use super::state::GameMode;
use super::{sleep, stage, Flow, Next};
use crate::display::layers::set_bg_scroll;
use crate::display::{
    clear_text_layer, erase_block, erase_block_2x2, gfx_off, gfx_on, request_palette,
    text_block_2x2, TextWriter,
};
use crate::fighter::Bus;
use crate::scheduler::boot::queue_boot_sounds;
#[cfg(any(test, feature = "projection"))]
use crate::scheduler::restore::Saved;
use crate::tasks::Io;

/// Where the ending sleeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The screen is dark: before the scenes, the message, the staff.
    Dark,
    MessageDark,
    StaffDark,
    /// A scene's first or second card is shown: the card's number.
    Scene {
        scene: u8,
        second: bool,
        card: u8,
    },
    /// The message being typed, held, and gone.
    Message {
        writer: TextWriter,
    },
    MessageHeld,
    MessageGone,
    /// The staff's heading alone; then a block of names being typed, and
    /// held.
    StaffHeading,
    Staff {
        block: u8,
        writer: TextWriter,
    },
    StaffHeld {
        block: u8,
    },
    /// The last words.
    LastWords,
}

crate::canonical::canonical_enum!(Ending, "Ending.v1";
    Dark => 0,
    MessageDark => 1,
    StaffDark => 2,
    Scene { scene, second, card } => 3,
    Message { writer } => 4,
    MessageHeld => 5,
    MessageGone => 6,
    StaffHeading => 7,
    Staff { block, writer } => 8,
    StaffHeld { block } => 9,
    LastWords => 10,
);

const SCENES: u8 = 5;
/// For each route a pointer to its scenes, 4 bytes each: the palette, then
/// each card's byte, with the scene's place in the upper half and the card
/// in the lower.
const ROUTE_SCENES: u32 = 0x44c1c;
const SCENE_SIZE: u32 = 4;
const SCENE_COLOURS: u32 = 0x44c7c;
const SCENE_PLACES: u32 = 0x44c90;
const CARDS: u32 = 0x44ca4;

/// The message, and where its picture is on the background, for P1 and for
/// P2.
const MESSAGE: u32 = 0x44d60;
const P1_PICTURE: u32 = 0x44d5c;
const P2_PICTURE: u32 = 0x44d5e;
const MESSAGE_DELAY: u8 = 5;
const MESSAGE_SOUND: u16 = 0x0d;

/// The staff roll's pointers: the heading, the blocks of names, the last
/// words.
const HEADING: u32 = 0x44f58;
const STAFF: u32 = 0x44f5c;
const STAFF_BLOCKS: u8 = 8;
const LAST_WORDS: u32 = 0x44f7c;
const STAFF_DELAY: u8 = 2;
/// The heading's frames before the names: 2, the count the original's
/// sleep helper loads.
const HEADING_FRAMES: u32 = 0x3b524;

const LAYERS: u8 = SPRITES | FOREGROUND | BACKGROUND | TEXT;
const PICTURE_AND_TEXT: u8 = BACKGROUND | TEXT;

const SCENES_MUSIC: u16 = 0x32;
const STAFF_MUSIC: u16 = 0x36;
const SILENCE: u16 = 0xff;

fn at(frames: u8, next: Ending) -> Next {
    sleep(frames, Flow::Ending(next))
}

fn hold(bus: &Bus, next: Ending) -> Next {
    at(hold_frames(bus), next)
}

/// Another tune on an empty, dark screen.
fn darken(bus: &mut Bus, music: u16, next: Ending) -> Next {
    bus.queue_sound(music);
    gfx_off(bus, LAYERS);
    clear_text_layer(bus);
    at(1, next)
}

/// Begin the ending.
///
/// ROM: maincpu 0x44a40..0x44a72 (pass 2)
pub(super) fn start(bus: &mut Bus) -> Next {
    darken(bus, SCENES_MUSIC, Ending::Dark)
}

/// From one sleep of the ending to the next.
pub(super) fn step(bus: &mut Bus, io: &Io, from: Ending) -> Next {
    match from {
        Ending::Dark => {
            gfx_on(bus, PICTURE_AND_TEXT);
            show_scene(bus, 0)
        }
        Ending::Scene {
            scene,
            second,
            card,
        } => {
            erase_block_2x2(bus, card_text(bus, card));
            if !second {
                show_card(bus, scene, true)
            } else if scene + 1 < SCENES {
                show_scene(bus, scene + 1)
            } else {
                begin_message(bus)
            }
        }
        Ending::MessageDark => open_message(bus),
        Ending::Message { writer } => type_message(bus, writer),
        Ending::MessageHeld => {
            erase_block(bus, MESSAGE);
            at(1, Ending::MessageGone)
        }
        Ending::MessageGone => darken(bus, STAFF_MUSIC, Ending::StaffDark),
        Ending::StaffDark => {
            gfx_on(bus, TEXT);
            text_block_2x2(bus, bus.rl(HEADING));
            at(bus.rw(HEADING_FRAMES) as u8, Ending::StaffHeading)
        }
        Ending::StaffHeading => begin_staff(bus, 0),
        Ending::Staff { block, writer } => type_staff(bus, block, writer),
        Ending::StaffHeld { block } => {
            erase_block(bus, staff_block(bus, block));
            if block + 1 < STAFF_BLOCKS {
                return begin_staff(bus, block + 1);
            }
            erase_block_2x2(bus, bus.rl(HEADING));
            text_block_2x2(bus, bus.rl(LAST_WORDS));
            hold(bus, Ending::LastWords)
        }
        Ending::LastWords => {
            erase_block_2x2(bus, bus.rl(LAST_WORDS));
            queue_boot_sounds(bus);
            stage::next_country(bus, io)
        }
    }
}

// ---- the scenes --------------------------------------------------------------------

/// A scene's bytes. The original finds the first scene by a word whose
/// upper byte it never clears; it is 0 whenever the ending comes.
fn scene_bytes(bus: &Bus, scene: u8) -> u32 {
    bus.rl(ROUTE_SCENES + 4 * bus.game.play.route as u32) + SCENE_SIZE * scene as u32
}

/// ROM: maincpu 0x44a72..0x44ab4 (pass 2)
fn show_scene(bus: &mut Bus, scene: u8) -> Next {
    let palette = bus.rb(scene_bytes(bus, scene)) as u32 & 0xf;
    let colours = bus.rl(SCENE_COLOURS + 4 * palette);
    request_palette(bus, colours, BG_PALETTE);
    show_card(bus, scene, false)
}

/// ROM: maincpu 0x44ab4..0x44b00 (pass 2)
fn show_card(bus: &mut Bus, scene: u8, second: bool) -> Next {
    let byte = bus.rb(scene_bytes(bus, scene) + 1 + second as u32);
    let (place, card) = (byte >> 4, byte & 0xf);
    set_bg_scroll(bus, bus.rw(SCENE_PLACES + 2 * place as u32));
    text_block_2x2(bus, card_text(bus, card));
    let next = Ending::Scene {
        scene,
        second,
        card,
    };
    hold(bus, next)
}

fn card_text(bus: &Bus, card: u8) -> u32 {
    bus.rl(CARDS + 4 * card as u32)
}

// ---- the message -------------------------------------------------------------------

/// ROM: maincpu 0x44b00..0x44b6c (pass 2)
fn begin_message(bus: &mut Bus) -> Next {
    darken(bus, SILENCE, Ending::MessageDark)
}

fn open_message(bus: &mut Bus) -> Next {
    gfx_on(bus, PICTURE_AND_TEXT);
    request_palette(bus, RANKING_COLOURS, BG_PALETTE);
    let picture = if bus.game.play.mode == GameMode::P1VsCpu {
        P1_PICTURE
    } else {
        P2_PICTURE
    };
    set_bg_scroll(bus, bus.rw(picture));
    bus.game.play.text_sound = MESSAGE_SOUND;
    let writer = TextWriter::new(bus, MESSAGE, MESSAGE_DELAY);
    type_message(bus, writer)
}

/// ROM: maincpu 0x44b6c..0x44bcc (pass 2)
fn type_message(bus: &mut Bus, mut writer: TextWriter) -> Next {
    match writer.run(bus) {
        Some(frames) => at(frames, Ending::Message { writer }),
        None => hold(bus, Ending::MessageHeld),
    }
}

// ---- the staff ---------------------------------------------------------------------

fn staff_block(bus: &Bus, block: u8) -> u32 {
    bus.rl(STAFF + 4 * block as u32)
}

/// ROM: maincpu 0x44bcc..0x44bce (pass 2)
fn begin_staff(bus: &mut Bus, block: u8) -> Next {
    let writer = TextWriter::new(bus, staff_block(bus, block), STAFF_DELAY);
    type_staff(bus, block, writer)
}

/// ROM: maincpu 0x44bce..0x44c1c (pass 2)
fn type_staff(bus: &mut Bus, block: u8, mut writer: TextWriter) -> Next {
    match writer.run(bus) {
        Some(frames) => at(frames, Ending::Staff { block, writer }),
        None => hold(bus, Ending::StaffHeld { block }),
    }
}

// ---- the original's places ---------------------------------------------------------

/// The typewriter's own sleep.
#[cfg(any(test, feature = "projection"))]
const TYPING: u32 = 0x3bc10;

impl Ending {
    /// Where the original goes on from this sleep.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self) -> u32 {
        match self {
            Ending::Dark => 0x44a60,
            Ending::Scene { .. } => 0x44ae8,
            Ending::MessageDark => 0x44b20,
            Ending::Message { .. } | Ending::Staff { .. } => TYPING,
            Ending::MessageHeld => 0x44b78,
            Ending::MessageGone => 0x44b88,
            Ending::StaffDark => 0x44ba8,
            Ending::StaffHeading => 0x44bc8,
            Ending::StaffHeld { .. } => 0x44bda,
            Ending::LastWords => 0x44c04,
        }
    }

    /// The sleep of a task the original's memory holds, by where it goes on
    /// and what it has saved. One in the typewriter is not told from the
    /// other tasks that type.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn saved(resume: u32, task: &Saved) -> Option<Ending> {
        let places = [
            Ending::Dark,
            Ending::Scene {
                scene: task.d(1) as u8,
                second: task.d(4) == 0,
                card: (task.d(5) / 4) as u8,
            },
            Ending::MessageDark,
            Ending::MessageHeld,
            Ending::MessageGone,
            Ending::StaffDark,
            Ending::StaffHeading,
            Ending::StaffHeld {
                block: (STAFF_BLOCKS - 1).wrapping_sub(task.d(1) as u8),
            },
            Ending::LastWords,
        ];
        places.into_iter().find(|at| at.resume() == resume)
    }
}
