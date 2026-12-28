//! A fighter's moves. A move begins with its header, copied over the
//! object; its stream then gives a frame at a time, each held, repeated a
//! step on, or followed by what the stream calls ([`super::calls`]).

use super::layout::*;
use super::state::FighterSlot;
use super::values::{Action, Facing, Move, State};
use crate::display::state::Sprite;
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::flow::state::GameMode;
use super::data::Step;
use crate::fighter_data::{At, MoveTable};

/// Which fighter runs first: a table by a random nibble, then for each
/// game mode the two orders of its players.
const RUN_ORDERS: u32 = 0x42a4e;
const VERSUS_ORDERS: u32 = 0x42a3e;
const P1_ORDERS: u32 = 0x42a88;
const P2_ORDERS: u32 = 0x42ac0;
/// The byte of the random state the order is drawn from.
const ORDER_ROLL: usize = 2;

/// The least strength of a button that a jump holds, and of one that it
/// gives back at its end.
const HELD_ABOVE: u8 = 0x10;
const GIVEN_BACK_FROM: u8 = 0x10;

/// The bonus stage's starting place.
const BONUS_X: u16 = 0x100;


/// How a move's frame goes on after what its stream called.
pub(crate) enum Resume {
    /// The next entry is a frame, whatever its first byte.
    Load,
    /// The frame there.
    LoadAt(At),
    /// The next entry.
    Control,
    /// The entry there.
    ControlAt(At),
    /// The step over again, from the next entry.
    Restart,
}

impl Bus<'_> {
    // ---- the start of a move -------------------------------------------------

    /// Begin the move `mv` of the player `id`, the fighter's middle staying
    /// where it is.
    ///
    /// ROM: maincpu 0x441b0..0x441c4 (pass 2)
    pub fn start_move(&mut self, e: FighterSlot, id: PlayerId, mv: Move) {
        let middle = self.fighter(e).middle();
        self.start_move_at(e, id, mv, middle);
    }

    /// Begin the move `mv` with the middle at `middle`, or for 0 where the
    /// move's header says.
    ///
    /// Kept deliberately, both in the headers: Ryu's and Ken's walk back
    /// begins 16 pixels back (the fix is `interruptible_walk_cycle`), and
    /// Lee, Birdie and Adon lose part of their boxes in their guard (the fix
    /// is `standard_high_low_block`).
    ///
    /// ROM: maincpu 0x441c4..0x442e2 (pass 2)
    pub fn start_move_at(&mut self, e: FighterSlot, id: PlayerId, mv: Move, middle: u16) {
        let moves = self.player(id).moves;
        let (header, hit_function, stream) = self.header_of(id, mv);
        self.fighter_mut(e).take_header(&header, hit_function, stream);
        self.move_started(e, id, moves, mv);
        let fighter = self.fighter_mut(e);
        let step = fighter.cells[0].x;
        if middle != 0 {
            let step = if fighter.faces_left() {
                step.wrapping_neg()
            } else {
                step
            };
            fighter.cells[0].x = middle.wrapping_sub(fighter.half_width()).wrapping_add(step);
        }
        // Drawn as if to the right: the move's first frame turns it.
        let Sprite { code, x, y, .. } = fighter.cells[0];
        fighter.draw_pose(code, (x, y), false);
    }

    /// The player's fighter standing in the middle, for a bonus stage.
    ///
    /// ROM: maincpu 0x44174..0x441b0 (pass 2)
    pub fn place_bonus_player(&mut self, id: PlayerId) {
        let me = self.fighter_of(id);
        self.fighter_mut(me).facing = Facing::RIGHT;
        self.start_move_at(me, id, Move::STANCE, BONUS_X);
    }

    // ---- a frame of the fight ------------------------------------------------

    /// The two players in the order their fighters run in this frame.
    ///
    /// ROM: maincpu 0x429f2..0x42a1c (pass 2)
    pub(crate) fn dispatch_order(&self) -> [PlayerId; 2] {
        let roll = self.game.inputs.random.nibble(ORDER_ROLL);
        let orders = match self.game.play.mode {
            GameMode::P1VsCpu => P1_ORDERS,
            GameMode::P2VsCpu => P2_ORDERS,
            _ => VERSUS_ORDERS,
        };
        let order = orders + 8 * u32::from(self.rb(RUN_ORDERS + u32::from(roll)));
        [order, order + 4].map(|at| PlayerId::of_structure(self.rl(at)).expect("a player"))
    }

    /// ROM: maincpu 0x42a1c..0x42ac0 (pass 2)
    pub fn run_player(&mut self, id: PlayerId) {
        let (me, other) = self.player_entities(id);
        self.run_fighter(me, other);
    }

    pub(crate) fn dispatch_fighters(&mut self) {
        if self.game.lineup.is_some() {
            // A line-up's fighters run in the players' order (ADR-0043).
            return PlayerId::ALL.into_iter().for_each(|id| self.run_player(id));
        }
        for id in self.dispatch_order() {
            self.run_player(id);
        }
    }

    /// A fighter's frame.
    ///
    /// ROM: maincpu 0x42ad0..0x42b34 (pass 2)
    pub fn run_fighter(&mut self, me: FighterSlot, other: FighterSlot) {
        let slot = self.place_of(self.player_of(me));
        let attacks = self.fighter(me).action.has(Action::ATTACKING);
        let frames = &mut self.fix_state.human_attack_frames[slot];
        *frames = if attacks { frames.saturating_add(1) } else { 0 };
        if self.fighter(me).state == State::BEGUN {
            self.fighter_mut(me).hold_left = self.fighter(me).hold;
            self.fighter_mut(me).state = State::RUNNING;
            if self.fighter(me).faces_left() {
                self.fighter_mut(me).face_left();
            }
            let sound = self.fighter(me).start_sound;
            if sound != 0 {
                self.queue_sound(u16::from(sound));
            }
            self.keep_in_place(me, other);
            let (me, other) = self.swap_if_asked(me, other);
            self.strike_others(me, other);
            return;
        }
        if self.fighter(me).action == Action::JUMP {
            self.hold_jump_attack(me);
        }
        self.run_move(me, other);
    }

    /// Out of the other's body, and on the screen.
    pub(super) fn keep_in_place(&mut self, me: FighterSlot, other: FighterSlot) {
        self.push_out(me, other);
        self.clamp_y(me);
        self.clamp_x(me);
    }

    /// A button pressed in a jump is held for the jump's top. The original
    /// has this once for each way to jump.
    ///
    /// ROM: maincpu 0x42b34..0x42be2 (pass 2)
    fn hold_jump_attack(&mut self, me: FighterSlot) {
        let id = self.player_of(me);
        for button in Button::BOTH {
            let strength = self.player(id).strength(button);
            if strength > HELD_ABOVE {
                *self.player_mut(id).strength_mut(button) = 0;
                let fighter = self.fighter_mut(me);
                *fighter.held_mut(button) = strength;
                fighter.action = fighter.action.with(Action::ATTACKING);
                return;
            }
        }
    }

    /// A frame of the fighter's move, if it is in one.
    ///
    /// ROM: maincpu 0x42be2..0x42c4a (pass 2)
    fn run_move(&mut self, me: FighterSlot, other: FighterSlot) {
        if !self.fighter(me).is_busy() {
            return;
        }
        if self.fixes.anytime_jump_attacks && self.try_anytime_jump_attack(me, other) {
            return;
        }
        let fighter = self.fighter_mut(me);
        fighter.age = fighter.age.wrapping_add(1);
        let hold = self.fighter(me).hold_left;
        if hold != 0 {
            self.fighter_mut(me).hold_left = hold - 1;
            self.correct_air_attack(me);
            self.strike_others(me, other);
            return;
        }
        self.fighter_mut(me).hold_left = self.fighter(me).hold;
        let repeats = self.fighter(me).repeats;
        if repeats != 0 {
            self.fighter_mut(me).repeats = repeats - 1;
            let fighter = self.fighter_mut(me);
            fighter.shift_y(fighter.y_step as u16);
            fighter.shift_x(fighter.x_step as u16);
            self.correct_air_attack(me);
            self.keep_in_place(me, other);
            self.strike_others(me, other);
            return;
        }
        let mut entry = self.fighter(me).stream;
        let frame = loop {
            let resume = match self.step(me, entry) {
                Step::Call { routine, parameter } => {
                    let Some(routine) = self.routine(routine) else {
                        return;
                    };
                    self.stream_call(me, other, routine, parameter, entry)
                }
                Step::Own(call) => self.own_call(me, other, call),
                Step::GoTo(target) => {
                    entry = target;
                    continue;
                }
                Step::End => return self.end_move(me),
                Step::Frame => break entry,
            };
            let next = entry.after(CALL_SIZE);
            match resume {
                Resume::Load => break next,
                Resume::LoadAt(frame) => break frame,
                Resume::Control => entry = next,
                Resume::ControlAt(at) => entry = at,
                Resume::Restart => {
                    self.fighter_mut(me).stream = next;
                    self.run_move(me, other);
                    return;
                }
            }
        };
        self.load_frame(me, frame);
        self.correct_air_attack(me);
        let (me, other) = self.swap_if_asked(me, other);
        self.keep_in_place(me, other);
        self.strike_others(me, other);
    }

    /// The fighter takes the frame at `from`, its middle staying where it
    /// is but for the frame's step.
    ///
    /// ROM: maincpu 0x442e2..0x443c6 (pass 2)
    pub(super) fn load_frame(&mut self, e: FighterSlot, from: At) {
        let (frame, hit_function) = self.frame_at(e, from);
        let fighter = self.fighter_mut(e);
        (fighter.cells[0].x, fighter.cells[0].y) = (fighter.middle(), fighter.centre_y());
        fighter.take_frame(&frame, hit_function);
        self.frame_loaded(e, from);
        let code = frame.code;
        let fighter = self.fighter_mut(e);
        fighter.stream = from.after(frame::SIZE);
        let left = fighter.faces_left();
        if left {
            fighter.mirror_measures();
        }
        let place = fighter.place_frame();
        fighter.draw_pose(code, place, left);
    }

    /// The end of a move. A button held in a jump that never came to its
    /// attack is given back to the player.
    ///
    /// Kept deliberately: the test for a jump looks at three bits of the
    /// move, which most other moves have one of too. Only a jump is in the
    /// state it asks for as well.
    ///
    /// ROM: maincpu 0x42c4a..0x42d22 (pass 2)
    fn end_move(&mut self, me: FighterSlot) {
        const JUMP_BITS: u8 = 0x0b;
        let id = self.player_of(me);
        if self.fighter(me).mv.has_bits(JUMP_BITS) && self.fighter(me).action == Action::JUMP_ATTACK {
            for button in Button::BOTH {
                let strength = std::mem::take(self.fighter_mut(me).held_mut(button));
                if strength >= GIVEN_BACK_FROM && self.player(id).strength(button) == 0 {
                    *self.player_mut(id).strength_mut(button) = strength;
                }
            }
        }
        self.end_air_corrections(id);
        if self.fixes.standard_high_low_block
            && id == PlayerId::Cpu
            && self.player(id).moves == MoveTable::Rom(ADON_MOVES)
            && self.fighter(me).mv == Move::GUARD
        {
            // The CPU counts its waits in the box's height that the option has
            // put back: no wait.
            self.fighter_mut(me).inner.up = 0;
        }
        let action = &mut self.fighter_mut(me).action;
        *action = action.without(Action::BUSY.with(Action::ATTACKING));
    }
}
