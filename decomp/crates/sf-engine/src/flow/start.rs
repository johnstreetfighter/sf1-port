//! The start screen, which the first credit brings up: it waits for a
//! start button.

use super::layout::{
    sound, text, BACKGROUND, FOREGROUND, SPRITES, START_TEXTS_1P, START_TEXTS_2P, START_TEXT_COUNT,
    TEXT,
};
use super::state::{Event, GameMode, Scene};
use super::watch::{P1_START, P2_START};
use super::{objects, pause, select, Flow, Next};
use crate::display::hud::{draw_credit_digits, erase_credit_digits};
use crate::display::{clear_text_layer, erase_block, gfx_off, gfx_on, text_block};
use crate::fighter::Bus;
use crate::scheduler::state::Mode;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The blinking line is erased every 15th pass and drawn every 30th: on
/// for half the time.
const ERASE_PASSES: u8 = 15;
const DRAW_PASSES: u8 = 30;

/// The credits, one digit a byte: they compare as a number does.
pub(super) fn credits(bus: &Bus) -> u32 {
    bus.game.inputs.credits.number()
}

/// ROM: maincpu 0x3dec2..0x3df4c (pass 2)
pub(super) fn open(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    set_up(bus);
    let texts = if credits(bus) > 1 {
        START_TEXTS_2P
    } else {
        START_TEXTS_1P
    };
    for i in 0..START_TEXT_COUNT {
        text_block(bus, bus.rl(texts + 4 * i));
    }
    bus.game.play.blink_erase = 0;
    bus.game.play.blink_draw = 0;
    frame(scheduler, bus, io)
}

/// A game begun with no start screen (a direct start, sf1-port's SM3): the
/// screen's set-up, and the mode its start button would give.
pub(super) fn begin_directly(bus: &mut Bus, mode: GameMode) {
    set_up(bus);
    bus.game.play.mode = mode;
}

/// The game's mode, no objects, the sound stopped, nothing played yet, and
/// only the cleared text layer shown: the start of [`open`].
fn set_up(bus: &mut Bus) {
    bus.game.system.mode = Mode::Game;
    objects::clear_all(bus);
    bus.queue_sound(sound::STOP);
    bus.queue_sound(sound::RESET);
    let play = &mut bus.game.play;
    play.slow_motion = false;
    play.mode = GameMode::NoGame;
    play.scene = Scene::NONE;
    play.event = Event::None;
    gfx_off(bus, SPRITES | FOREGROUND | BACKGROUND | TEXT);
    gfx_on(bus, TEXT);
    clear_text_layer(bus);
}

/// One pass: the blink, the credits, the start buttons. A second player's
/// button alone starts a two-player game, kept deliberately. One player's
/// start does not look for the credit: the screen comes up with one.
///
/// ROM: maincpu 0x3df4c..0x3e024 (pass 2)
pub(super) fn frame(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    let line = if credits(bus) > 1 {
        text::ONE_OR_TWO_PLAYERS
    } else {
        text::ONE_PLAYER
    };
    if passes(&mut bus.game.play.blink_erase, ERASE_PASSES) {
        erase_block(bus, line);
    }
    if passes(&mut bus.game.play.blink_draw, DRAW_PASSES) {
        text_block(bus, line);
    }
    draw_credit_digits(bus);

    let (mode, cost) = match !io.system & (P1_START | P2_START) {
        0 => return pause(bus, io, Flow::StartScreen),
        P1_START => (GameMode::P1VsCpu, 1),
        _ => (GameMode::Versus, 2),
    };
    if mode == GameMode::Versus && credits(bus) < cost {
        return pause(bus, io, Flow::StartScreen);
    }
    bus.game.play.mode = mode;
    for _ in 0..cost {
        bus.game.inputs.take_credit();
    }
    erase_credit_digits(bus);
    // Always the two-player texts: they cover the one-player ones.
    for i in 0..START_TEXT_COUNT {
        erase_block(bus, bus.rl(START_TEXTS_2P + 4 * i));
    }
    select::open(scheduler, bus, io)
}

/// Count a pass: whether it is the last, from which the count starts over.
fn passes(count: &mut u8, last: u8) -> bool {
    let passes = count.wrapping_add(1);
    let over = passes == last;
    *count = if over { 0 } else { passes };
    over
}
