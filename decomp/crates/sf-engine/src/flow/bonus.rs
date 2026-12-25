//! What the two kinds of bonus stage share: the timing stages
//! ([`super::timing`]) and the breaking stages ([`super::breaking`]). One
//! follows each country but the last.

use super::layout::sound;
use super::state::{GameMode, Scene};
use super::{stage, Next};
use crate::display::draw_number;
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::tasks::Io;

/// The prompt blinks five times: the frames it is shown, and gone.
pub(super) const BLINK_FRAMES: u8 = 12;
pub(super) const BLINKS_AFTER_FIRST: u16 = 4;

/// The hold of a screen: 120 frames, the count the original's sleep helper
/// loads. The engine reads it from there, so a changed ROM changes it.
pub(super) const HOLD_FRAMES: u32 = 0x3b56c;

pub(super) fn hold_frames(bus: &Bus) -> u8 {
    bus.rw(HOLD_FRAMES) as u8
}

/// The player who plays on alone.
pub(super) fn player(bus: &Bus) -> PlayerId {
    if bus.game.play.mode == GameMode::P2VsCpu {
        PlayerId::P2
    } else {
        PlayerId::P1
    }
}

/// Draw the countdown: its seconds at one cell, its hundredths at another.
pub(super) fn draw_timer(bus: &mut Bus, cells: [u32; 2], attribute: u16) {
    let time = bus.game.timers.select;
    draw_number(bus, &time.seconds, cells[0], attribute);
    draw_number(bus, &time.hundredths, cells[1], attribute);
}

/// The stage is over: on to the next country.
pub(super) fn leave(bus: &mut Bus, io: &Io) -> Next {
    bus.queue_sound(sound::STOP);
    bus.game.play.scene = Scene::NONE;
    stage::next_country(bus, io)
}
