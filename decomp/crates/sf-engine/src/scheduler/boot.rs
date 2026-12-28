//! Power-on: the reset path (0x3b000) and slot 0's boot task (0x3c0c4).
//!
//! The reset clears the work RAM, goes to the service mode's RAM test if
//! the self-test switch is on, decodes the coinage, sets up the sound
//! queue, spawns the boot task and opens the interrupts. The boot task
//! loads the four palettes, clears the screens, takes the settings from
//! the DIP switches, copies the ranking table and the players' structures
//! from ROM, types the warning screen, holds it, erases it, spawns the
//! game flow (slot 1) and the random-state task (slot 7), and becomes the
//! round timer.

use super::layout::{
    ATTRACT_ENTRY, BOOT_ENTRY, BOOT_PALETTES, BOOT_SOUNDS, BUY_IN_TABLE, CONTINUATION_TABLE,
    PLAYER_DEFAULTS, PLAYER_SIZE, RANDOM_ENTRY, RANKING_DEFAULTS, SPIN_DEFAULTS, WARNING_BLOCKS,
    WARNING_TABLE, WARNING_TABLE_OFFSET,
};
use super::state::{Settings, SoundQueue};
use super::vblank::{vblank_frame, VblankFrame};
use super::Scheduler;
use crate::cycles::power_on::RESET_TO_VBLANK1_CYCLES;
use crate::display::layers::{
    load_palette_again, palette_loaded, upload_palette, GFX_BOOT_PULSE, GFX_FLIP, GFX_LAYERS,
    GFX_TEXT,
};
use crate::display::{clear_text_layer, erase_block, gfx_off, gfx_on, TextWriter};
use crate::fighter::Bus;
use crate::fighters::player::{Player, PlayerId};
use crate::fighters::state::{Spin, SPIN_SIZE};
use crate::flow::state::{RankEntry, RANK_SIZE};
use crate::inputs::coins::decode_coinage;
use crate::inputs::outputs::{coin_control_on, COINS_ON};
use crate::service::ram_test;
use crate::tasks::{round_timer, Io, Task, Yield};

/// DSW1's self-test switch (bit 15, active low).
const SELF_TEST_OFF: u16 = 0x8000;
/// DSW1's flip switch (bit 8, active low).
const FLIP_OFF: u16 = 0x0100;
/// The typewriter's delay for the warning screen.
const WARNING_DELAY: u8 = 2;
/// The pause after each warning block (the sleep helper 0x3b53a).
const WARNING_PAUSE: u8 = 12;
/// The hold after the last block: 240 frames, the count the sleep helper
/// 0x3b57a loads. The engine reads it from the helper's immediate in ROM,
/// as the original does, so a changed ROM changes the hold
/// (`power_on_boot`'s negative control patches it).
const WARNING_HOLD_COUNT: u32 = 0x3b57c;

/// The reset path (0x3b000..0x3b04e).
///
/// The work RAM's clear runs with the interrupts masked (184,398 cycles
/// from the reset's entry, over the 133,333 1/3-cycle frame at 8 MHz),
/// which holds frame 0's vblank across the end of frame 0 into frame 1. In
/// frame 1 the reset finishes ([`reset_setup`]), spawns slot 0's boot task,
/// and opens the interrupts for the held vblank before the scheduler.
///
/// Returns the frame's vblank, or `None` for the RAM test. A vblank that
/// holds (the Freeze switch on at power-on) leaves the scheduler to the
/// frame that lets it go on.
pub(crate) fn reset(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Option<VblankFrame> {
    if !reset_setup(bus, io.dsw1) {
        ram_test::start(bus);
        return None;
    }
    scheduler.spawn(bus, 0, BOOT_ENTRY);
    let mut frame = vblank_frame(bus, io, None);
    if let Some(l) = frame.latches.first_mut() {
        l.cycles += RESET_TO_VBLANK1_CYCLES;
    }
    if frame.held.is_none() {
        scheduler.run(bus, io);
    }
    Some(frame)
}

/// The reset up to slot 0's spawn: clear the work RAM; with the self-test
/// switch on, go to the RAM test (`false`); otherwise decode the coinage
/// and set up the sound queue.
///
/// ROM: maincpu 0x3b030..0x3b052 (pass 2)
pub(crate) fn reset_setup(bus: &mut Bus, dsw1: u16) -> bool {
    if !reset_clear(bus, dsw1) {
        return false;
    }
    decode_coinage(bus, dsw1);
    boot_init(bus);
    true
}

/// Clear the work RAM, and go on (`true`) unless the self-test switch is
/// on.
///
/// ROM: maincpu 0x3b000..0x3b02a (pass 2)
pub(crate) fn reset_clear(bus: &mut Bus, dsw1: u16) -> bool {
    bus.clear_work_ram();
    dsw1 & SELF_TEST_OFF != 0
}

/// Pulse gfxctrl bit 0, empty the sound queue, and queue the boot's
/// sounds.
///
/// ROM: maincpu 0x3b77a..0x3b7a8 (pass 2)
pub(crate) fn boot_init(bus: &mut Bus) {
    gfx_on(bus, GFX_BOOT_PULSE);
    gfx_off(bus, GFX_BOOT_PULSE);
    bus.game.system.sounds = SoundQueue::empty();
    queue_boot_sounds(bus);
}

/// The fills: `value` into `n` words from `addr`. The program has entries
/// for 4, 8, 16, 32 and 64 words, and one that takes the count as its
/// caller left it; the 4- and 16-word entries are reached (the round
/// result's score cells, and the sound queue, [`SoundQueue::empty`]).
///
/// ROM: maincpu 0x3b900..0x3b914 (pass 2); maincpu 0x3b914..0x3b930 (pass 2)
pub(crate) fn fill_words(bus: &mut Bus, addr: u32, value: u16, n: u32) {
    for i in 0..n {
        bus.ww(addr.wrapping_add(2 * i), value);
    }
}

/// Queue the boot's three sound commands, past the DIP switches' filters.
///
/// ROM: maincpu 0x3b7a8..0x3b7c8 (pass 2)
pub(crate) fn queue_boot_sounds(bus: &mut Bus) {
    for cmd in BOOT_SOUNDS {
        bus.queue_sound_unfiltered(cmd);
    }
}

/// The boot task's places (slot 0, 0x3c0c4..0x3c290).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Boot {
    /// 0x3c0c4: newly entered, before its first 1-frame sleep.
    Entry,
    /// After its first sleep (0) and after each palette load's 1-frame
    /// sleep (1..=3 the next load, 4 the set-up).
    Upload(u8),
    /// The set-up's tail: the set-up overruns frame 6 into frame 7
    /// (~139,882 cycles against 133,333 1/3 a frame), so slot 0 stays
    /// running across vblank 7 and sleeps 1 frame in frame 7.
    SettleOverrun,
    /// After that sleep: the text layer on, the first warning block typed.
    Warning,
    /// Inside the typewriter for warning block `index` (0..4).
    WarningTyping { index: u8, writer: TextWriter },
    /// After the pause that follows warning block `index` (0..4).
    WarningPause { index: u8 },
    /// The system port's bit 6 was low after this many palette loads: the
    /// last of them again.
    UploadAgain(u8),
    /// After the warning's hold: the blocks erased, the coin control on,
    /// slots 1 and 7 spawned, and on into the round timer.
    WarningHold,
}

crate::canonical::canonical_enum!(Boot, "Boot.v1";
    Entry => 0,
    Upload(value0) => 1,
    SettleOverrun => 2,
    Warning => 3,
    WarningTyping { index, writer } => 4,
    WarningPause { index } => 5,
    WarningHold => 6,
    UploadAgain(value0) => 7,
);

/// One run of slot 0's boot task, from its place `at` to its next stop;
/// the task it becomes, if it changes.
///
/// ROM: maincpu 0x3c0c4..0x3c0ce (pass 2); maincpu 0x3c0d2..0x3c112 (pass 2); maincpu 0x3c210..0x3c21a (pass 2); maincpu 0x3c242..0x3c296 (pass 2)
pub(crate) fn boot(
    scheduler: &mut Scheduler,
    bus: &mut Bus,
    io: &Io,
    at: &mut Boot,
) -> (Option<Task>, Yield) {
    match *at {
        Boot::Entry => {
            *at = Boot::Upload(0);
            (None, Yield::Sleep(1))
        }
        Boot::Upload(step) => {
            if step == 0 {
                count_boot(bus);
            } else if !palette_loaded(bus, io) {
                *at = Boot::UploadAgain(step);
                return (None, Yield::Sleep(1));
            }
            if let Some(&(src, offset)) = BOOT_PALETTES.get(step as usize) {
                upload_palette(bus, src, offset);
                *at = Boot::Upload(step + 1);
                return (None, Yield::Sleep(1));
            }
            // By summed 68000 costs (~139,882 cycles against 133,333 1/3 a
            // frame) the set-up's second text clear overruns frame 6 into
            // frame 7, before its 1-frame sleep.
            boot_setup(bus, io);
            *at = Boot::SettleOverrun;
            (None, Yield::Overrun)
        }
        Boot::UploadAgain(step) => {
            let (src, offset) = BOOT_PALETTES[step as usize - 1];
            load_palette_again(bus, src, offset);
            *at = Boot::Upload(step);
            (None, Yield::Sleep(1))
        }
        Boot::SettleOverrun => {
            *at = Boot::Warning;
            (None, Yield::Sleep(1))
        }
        Boot::Warning => {
            gfx_on(bus, GFX_TEXT);
            (None, start_warning_block(bus, at, 0))
        }
        Boot::WarningTyping { index, mut writer } => match writer.run(bus) {
            Some(frames) => {
                *at = Boot::WarningTyping { index, writer };
                (None, Yield::Sleep(frames))
            }
            None => {
                *at = Boot::WarningPause { index };
                (None, Yield::Sleep(WARNING_PAUSE))
            }
        },
        Boot::WarningPause { index } => {
            if index + 1 < WARNING_BLOCKS {
                (None, start_warning_block(bus, at, index + 1))
            } else {
                *at = Boot::WarningHold;
                (None, Yield::Sleep(bus.rw(WARNING_HOLD_COUNT) as u8))
            }
        }
        Boot::WarningHold => {
            for i in 0..WARNING_BLOCKS {
                erase_block(bus, warning_block(bus, i));
            }
            coin_control_on(bus, COINS_ON);
            scheduler.spawn(bus, 1, ATTRACT_ENTRY);
            scheduler.spawn(bus, 7, RANDOM_ENTRY);
            round_timer(bus);
            (Some(Task::Timer), Yield::Sleep(1))
        }
    }
}

/// Warning block `index` (0..4), from the table.
///
/// ROM: maincpu 0x3c21a..0x3c230 (pass 2)
fn warning_block(bus: &Bus, index: u8) -> u32 {
    bus.rl(warning_table(bus) + 4 * index as u32)
}

/// The warning blocks' table: its base plus the signed byte in ROM after
/// the boot's code.
pub(crate) fn warning_table(bus: &Bus) -> u32 {
    let offset = bus.rb(WARNING_TABLE_OFFSET) as i8 as i32;
    WARNING_TABLE.wrapping_add(offset as u32)
}

/// Start typing warning block `index`.
///
/// ROM: maincpu 0x3c230..0x3c242 (pass 2)
fn start_warning_block(bus: &mut Bus, at: &mut Boot, index: u8) -> Yield {
    let mut writer = TextWriter::new(bus, warning_block(bus, index), WARNING_DELAY);
    match writer.run(bus) {
        Some(frames) => {
            *at = Boot::WarningTyping { index, writer };
            Yield::Sleep(frames)
        }
        None => {
            *at = Boot::WarningPause { index };
            Yield::Sleep(WARNING_PAUSE)
        }
    }
}

/// The boot's set-up, after its palette loads: the object RAM and the text
/// layer cleared, the layers off, the settings taken (the screen flipped
/// if the switch says so), the tables copied, then the layers off and the
/// text layer cleared again. On the way it writes 0 to 0xc00016, a port
/// the board does not have.
///
/// ROM: maincpu 0x3c11e..0x3c132 (pass 2); maincpu 0x3c1b8..0x3c1c2 (pass 2); maincpu 0x3c1fa..0x3c210 (pass 2)
fn boot_setup(bus: &mut Bus, io: &Io) {
    boot_clear_objects(bus);
    clear_text_layer(bus);
    gfx_off(bus, GFX_LAYERS);
    if boot_settings(bus, io) {
        gfx_on(bus, GFX_FLIP);
    }
    boot_copy_tables(bus);
    gfx_off(bus, GFX_LAYERS);
    clear_text_layer(bus);
}

/// Count the boot.
///
/// ROM: maincpu 0x3c0ce..0x3c0d2 (pass 2)
pub(crate) fn count_boot(bus: &mut Bus) {
    let boots = &mut bus.game.system.boots;
    *boots = boots.wrapping_add(1);
}

/// Clear the object RAM.
///
/// ROM: maincpu 0x3c112..0x3c11e (pass 2)
pub(crate) fn boot_clear_objects(bus: &mut Bus) {
    bus.clear_objects();
}

/// The settings from the DIP switches (active low): from DSW2 the
/// difficulty (bits 5-6), the round time (bits 3-4), the game
/// continuation (bits 0-2, through its table), the buy-in (bits 7-9,
/// through its table) and the countries (bit 10). Returns whether the
/// screen is flipped (DSW1's flip switch on).
///
/// ROM: maincpu 0x3c132..0x3c1b8 (pass 2)
pub(crate) fn boot_settings(bus: &mut Bus, io: &Io) -> bool {
    // DSW2's fields: (mask, shift).
    const DIFFICULTY_BITS: (u16, u32) = (0x0060, 5);
    const TIME_BITS: (u16, u32) = (0x0018, 3);
    const CONTINUATION_BITS: (u16, u32) = (0x0007, 0);
    const BUY_IN_BITS: (u16, u32) = (0x0380, 7);
    const FOUR_COUNTRIES: u16 = 0x0400;
    let dsw2 = !io.dsw2;
    let field = |(mask, shift): (u16, u32)| ((dsw2 & mask) >> shift) as u8;
    let difficulty = field(DIFFICULTY_BITS);
    let from_table = |table, bits| bus.rom.byte(table + field(bits) as u32);
    bus.game.settings = Settings {
        difficulty,
        difficulty_switch: difficulty,
        round_time: field(TIME_BITS),
        continues_before: from_table(CONTINUATION_TABLE, CONTINUATION_BITS),
        buy_ins_before: from_table(BUY_IN_TABLE, BUY_IN_BITS),
        two_countries: dsw2 & FOUR_COUNTRIES == 0,
    };
    io.dsw1 & FLIP_OFF == 0
}

/// The ranking table and the players' structures from their ROM
/// defaults, and the top score from the table's first entry.
///
/// ROM: maincpu 0x3c1c2..0x3c1fa (pass 2)
pub(crate) fn boot_copy_tables(bus: &mut Bus) {
    bus.game.ranking.entries = std::array::from_fn(|k| {
        RankEntry::from_bytes(bus.digits(RANKING_DEFAULTS + RANK_SIZE * k as u32))
    });
    bus.game.ranking.top_score = bus.game.ranking.entries[0].score;
    let defaults = |player| bus.digits(PLAYER_DEFAULTS + PLAYER_SIZE * player);
    let [p1, p2] = [defaults(0), defaults(1)];
    bus.game.players.p1 = Player::from_bytes(&p1, PlayerId::P1);
    bus.game.players.p2 = Player::from_bytes(&p2, PlayerId::P2);
    // The spins' counts and starts come after them.
    bus.game.fighters.spins = [0, 1].map(|k| Spin {
        turns: bus.rb(SPIN_DEFAULTS + SPIN_SIZE * k),
        frame: crate::fighter_data::At::Rom(bus.rl(SPIN_DEFAULTS + SPIN_SIZE * k + 2)),
    });
}
