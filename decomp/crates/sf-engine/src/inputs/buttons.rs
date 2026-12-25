//! The attack buttons. The game was made for pads that sense how hard they
//! are hit; the six-button cabinet stands in for them here, in the vblank.
//! Each player has a latch for the punches and one for the kicks. While
//! any of a latch's three buttons is held it keeps the strongest, and on
//! release it gives the player the pad strength that button stands for.

use super::layout::{KICK_STRENGTHS, PUNCH_STRENGTHS};
use super::state::{Latch, Latches, Stick};
use crate::cycles::buttons as cycles;
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::flow::state::{GameMode, Scene};

/// The frame count at which a held latch stops: its release gives nothing.
const HELD_TOO_LONG: u8 = 0xff;
/// What the heavy button counts as.
const HEAVY: u8 = 3;

/// One player's punches or kicks: which latch it is, where its strength
/// goes, and its buttons in the ports (all active low).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ButtonLatch {
    latch: fn(&mut Latches) -> &mut Latch,
    /// Whose strength, and which.
    player: PlayerId,
    button: Button,
    /// The strength table's address.
    table: u32,
    /// IN1's bit of the light button; the medium one's is next.
    light: u32,
    /// IN0's mask of the heavy button.
    heavy: u16,
    /// The cycles its own shift of the buttons takes, and its jump past
    /// the other player's entry with the heavy button held (0 for none).
    shift_cycles: u32,
    jump_cycles: u32,
}

pub(crate) const P1_PUNCH_LATCH: ButtonLatch = ButtonLatch {
    latch: |all| &mut all.p1_punches,
    player: PlayerId::P1,
    button: Button::Punch,
    table: PUNCH_STRENGTHS,
    light: 4,
    heavy: 0x0200,
    shift_cycles: cycles::PUNCH_SHIFT,
    jump_cycles: cycles::P1_JUMP,
};
pub(crate) const P1_KICK_LATCH: ButtonLatch = ButtonLatch {
    latch: |all| &mut all.p1_kicks,
    player: PlayerId::P1,
    button: Button::Kick,
    table: KICK_STRENGTHS,
    light: 6,
    heavy: 0x0004,
    shift_cycles: cycles::KICK_SHIFT,
    jump_cycles: cycles::P1_JUMP,
};
pub(crate) const P2_PUNCH_LATCH: ButtonLatch = ButtonLatch {
    latch: |all| &mut all.p2_punches,
    player: PlayerId::P2,
    button: Button::Punch,
    table: PUNCH_STRENGTHS,
    light: 12,
    heavy: 0x0400,
    shift_cycles: cycles::PUNCH_SHIFT,
    jump_cycles: cycles::P2_JUMP,
};
pub(crate) const P2_KICK_LATCH: ButtonLatch = ButtonLatch {
    latch: |all| &mut all.p2_kicks,
    player: PlayerId::P2,
    button: Button::Kick,
    table: KICK_STRENGTHS,
    light: 14,
    heavy: 0x0100,
    shift_cycles: cycles::KICK_SHIFT,
    jump_cycles: cycles::P2_JUMP,
};

/// What a latch did in a frame, which decides its cycles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LatchStep {
    /// Nothing held, nothing pressed.
    Idle,
    /// The first frame of a press.
    Pressed,
    /// Still held; `counted` unless the frame count was at its end, and
    /// `stronger` if a stronger button took over.
    Held { counted: bool, stronger: bool },
    /// Released; `given` if the strength went to the player.
    Released { given: bool },
}

impl LatchStep {
    /// Its 68000 cycles past [`cycles::LATCH_TEST`] and the latch's shift.
    fn cycles(self) -> u32 {
        match self {
            LatchStep::Idle => cycles::IDLE,
            LatchStep::Pressed => cycles::PRESSED,
            LatchStep::Held { counted, stronger } => {
                let count = if counted {
                    cycles::COUNTED
                } else {
                    cycles::NOT_COUNTED
                };
                let keep = if stronger {
                    cycles::STRONGER
                } else {
                    cycles::NOT_STRONGER
                };
                cycles::HELD + count + keep
            }
            LatchStep::Released { given } => {
                let give = if given {
                    cycles::GIVEN
                } else {
                    cycles::NOT_GIVEN
                };
                cycles::RELEASED + give
            }
        }
    }
}

impl ButtonLatch {
    /// The button held, as the latch keeps it: 0 none, 1 light, 2 medium,
    /// 3 heavy. Light and medium together also read as heavy, kept
    /// deliberately.
    fn held(self, in0: u16, in1: u16) -> u8 {
        let light_and_medium = (!in1 >> self.light) as u8 & 3;
        if self.heavy_held(in0) {
            HEAVY
        } else {
            light_and_medium
        }
    }

    fn heavy_held(self, in0: u16) -> bool {
        in0 & self.heavy == 0
    }

    pub(crate) fn state<'a>(self, bus: &'a mut Bus) -> &'a mut Latch {
        (self.latch)(&mut bus.game.inputs.latches)
    }

    /// Give the player the strength `button` stands for.
    fn give(self, bus: &mut Bus, button: u8) {
        let strength = bus.rom.byte(self.table + button.wrapping_sub(1) as u32);
        *bus.player_mut(self.player).strength_mut(self.button) = strength;
    }

    /// One frame of the latch with `button` held (0 for none).
    ///
    /// Kept deliberately (the fix is `positive_edge_attacks`): the strength
    /// is given when the button is let go, not when it is pressed, and a
    /// button held for 255 frames gives none.
    ///
    /// ROM: maincpu 0x3b3ee..0x3b464 (pass 2); maincpu 0x3b4a4..0x3b51a (pass 2)
    pub(crate) fn step(self, bus: &mut Bus, button: u8) -> LatchStep {
        if bus.fixes.positive_edge_attacks {
            return self.step_on_press(bus, button);
        }
        let latch = self.state(bus);
        if !latch.held {
            if button == 0 {
                return LatchStep::Idle;
            }
            latch.held = true;
            latch.strongest = button;
            return LatchStep::Pressed;
        }
        let counted = latch.frames != HELD_TOO_LONG;
        if button != 0 {
            if counted {
                latch.frames += 1;
            }
            let stronger = button > latch.strongest;
            if stronger {
                latch.strongest = button;
            }
            return LatchStep::Held { counted, stronger };
        }
        let Latch { strongest, .. } = std::mem::take(latch);
        let given = counted;
        if given {
            self.give(bus, strongest);
        }
        LatchStep::Released { given }
    }

    /// The optional fix `positive_edge_attacks`: the strength is given on
    /// the press, and again when a stronger button joins it. With
    /// `negative_edge_specials` the release gives it too, marked so that
    /// only a special move takes it.
    fn step_on_press(self, bus: &mut Bus, button: u8) -> LatchStep {
        let give_press = |bus: &mut Bus| {
            self.state(bus).strongest = button;
            self.give(bus, button);
            bus.set_neg_edge_latch(self.player, self.button, false);
        };
        let latch = self.state(bus);
        if !latch.held {
            if button == 0 {
                return LatchStep::Idle;
            }
            latch.held = true;
            latch.frames = 0;
            give_press(bus);
            return LatchStep::Pressed;
        }
        let strongest = latch.strongest;
        if button != 0 {
            if latch.frames < HELD_TOO_LONG - 1 {
                latch.frames += 1;
            }
            let stronger = button > strongest;
            if stronger {
                give_press(bus);
            }
            return LatchStep::Held {
                counted: true,
                stronger,
            };
        }
        if bus.fixes.negative_edge_specials
            && matches!(bus.game.play.scene, Scene::FIGHT | Scene::BONUS_FIGHT)
            && bus.player(self.player).strength(self.button) == 0
            && strongest != 0
        {
            self.give(bus, strongest);
            bus.set_neg_edge_latch(self.player, self.button, true);
        }
        *self.state(bus) = Latch::default();
        LatchStep::Released { given: true }
    }

    /// Read the latch's buttons and step it. Returns its cycles.
    ///
    /// ROM: maincpu 0x3b3ae..0x3b3ee (pass 2); maincpu 0x3b464..0x3b4a4 (pass 2)
    fn read(self, bus: &mut Bus, in0: u16, in1: u16) -> u32 {
        let heavy = if self.heavy_held(in0) {
            cycles::HEAVY_DOWN + self.jump_cycles
        } else {
            cycles::HEAVY_UP
        };
        let step = self.step(bus, self.held(in0, in1));
        cycles::LATCH_READ + heavy + cycles::LATCH_TEST + self.shift_cycles + step.cycles()
    }
}

/// The vblank's button latches: player 1's in scene mode 2 and player 2's
/// in 1; in the two fight scenes (0x80 and 0xc0), by the game mode, both
/// players' (1), player 1's (2) or player 2's (4). Returns the 68000
/// cycles, for the vblank's account.
///
/// ROM: maincpu 0x3b05a..0x3b0cc (pass 2)
pub(crate) fn latch_buttons(bus: &mut Bus, in0: u16, in1: u16) -> u32 {
    let by_game_mode = |bus: &Bus, scene: u32| match bus.game.play.mode {
        GameMode::Versus => (true, true, scene + cycles::MODE_BOTH),
        GameMode::P1VsCpu => (true, false, scene + cycles::MODE_P1),
        GameMode::P2VsCpu => (false, true, scene + cycles::MODE_P2),
        GameMode::NoGame => (false, false, scene + cycles::MODE_OTHER),
    };
    let (p1, p2, mut cycles) = match bus.game.play.scene {
        Scene::P1_ALONE => (true, false, cycles::SCENE_P1),
        Scene::P2_ALONE => (false, true, cycles::SCENE_P2),
        Scene::BONUS_FIGHT => by_game_mode(bus, cycles::SCENE_ROUND),
        Scene::FIGHT => by_game_mode(bus, cycles::SCENE_FIGHT),
        _ => (false, false, cycles::SCENE_OTHER),
    };
    if p1 {
        cycles +=
            P1_PUNCH_LATCH.read(bus, in0, in1) + P1_KICK_LATCH.read(bus, in0, in1) + cycles::P1_END;
    }
    if p2 {
        cycles += P2_PUNCH_LATCH.read(bus, in0, in1) + P2_KICK_LATCH.read(bus, in0, in1);
    }
    cycles
}

/// The vblank's copy of IN1, where the game reads the sticks from.
///
/// ROM: maincpu 0x3b10a..0x3b12c (pass 2)
pub(crate) fn copy_in1(bus: &mut Bus, in1: u16) {
    bus.game.inputs.in1 = in1;
}

/// Clear the four latches, so that no press from before counts.
///
/// ROM: maincpu 0x3b6c6..0x3b72a (pass 2)
pub(crate) fn reset_latches(bus: &mut Bus) {
    bus.game.inputs.latches = Latches::default();
}

impl Bus<'_> {
    /// A stick's input byte, active low: the player's half of IN1 as the
    /// vblank read it. Without a stick the original reads the ROM's first
    /// byte, kept deliberately.
    pub(crate) fn input_byte(&self, stick: Option<Stick>) -> u8 {
        let [p2, p1] = self.game.inputs.in1.to_be_bytes();
        match stick {
            Some(Stick::P1) => p1,
            Some(Stick::P2) => p2,
            None => self.rb(0),
        }
    }

    /// Put `value` in place of a stick's input byte.
    pub(crate) fn set_input_byte(&mut self, stick: Option<Stick>, value: u8) {
        let [p2, p1] = self.game.inputs.in1.to_be_bytes();
        self.game.inputs.in1 = u16::from_be_bytes(match stick {
            Some(Stick::P1) => [p2, value],
            Some(Stick::P2) => [value, p1],
            None => [p2, p1],
        });
    }
}
