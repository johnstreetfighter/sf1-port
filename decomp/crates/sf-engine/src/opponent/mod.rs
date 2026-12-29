//! The CPU opponent: what it does when it is free, and what
//! at the end of a move, both by random numbers and by its own tables
//! ([`state`]).
//!
//! It fights by distance. One of three ranges is in use, a band from near
//! to far. Free, it picks a range and then a move by how far it is from the
//! range's far end. At a move's end it attacks if the player is in the
//! range, and may instead answer an attack that would reach it.

pub(crate) mod range;
pub(crate) mod state;
mod tables;

pub(crate) use tables::{cpu_fighter, deed_streams, move_tables, moves_started, tables_numbered};

use crate::fighters::player::PlayerId;

use crate::fighter::Bus;
use crate::fighters::layout::{CALL_SIZE, END_SIZE};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Facing, Move};
use crate::fighters::Resume;
use crate::fighter_data::At;
use range::RANGE_COUNT;
use state::{Band, Deed, CHANGE, READ, ROLLS};

/// The random byte each roll takes.
mod roll {
    pub(super) const RANGE: usize = 0;
    pub(super) const MOVE: usize = 1;
    pub(super) const MOVE_WHEN_HIT: usize = 2;
    pub(super) const READ: usize = 3;
    pub(super) const ANSWER: usize = 4;
    pub(super) const ATTACK: usize = 5;
    pub(super) const CHANGE: usize = 6;
}

/// How far each attack of a player's reaches, in words: those from
/// [`Move::FIRST_ATTACK`] on, and after them the jumps' from
/// [`Move::PUNCH_JUMPING_UP`] on.
const ATTACK_REACHES: u32 = 0x146aa;
const JUMP_ATTACK_ROW: u8 = 0xe;

/// Where a stream goes on while the CPU waits at the follow-up's call at
/// `entry`: past the move's end after it, where the stream has a jump back.
pub(crate) fn past_the_end(entry: At) -> At {
    entry.after(CALL_SIZE).after(END_SIZE)
}

impl Bus<'_> {
    /// Which of the CPU's ten fighters this fight is against.
    pub(crate) fn cpu_opponent(&self) -> u32 {
        2 * self.game.play.stage as u32 + self.game.play.fight as u32
    }

    /// A random number below [`ROLLS`].
    fn roll(&self, byte: usize) -> usize {
        usize::from(self.game.inputs.random.0[byte]) % ROLLS
    }

    /// How far apart the two fighters are.
    fn distance(&self, me: FighterSlot, other: FighterSlot) -> u16 {
        self.fighter(me)
            .centre_x()
            .abs_diff(self.fighter(other).centre_x())
    }

    // ---- free -----------------------------------------------------------------

    /// A frame of the CPU's: if its fighter is free it turns to the
    /// player, which takes the frame, or starts a move.
    ///
    /// ROM: maincpu 0x40bd4..0x40d30 (pass 2)
    pub(crate) fn cpu_decide(&mut self) {
        self.decide_for(PlayerId::Cpu);
    }

    /// A frame of the CPU's for the player `id`'s fighter: its own, or in a
    /// line-up a person's it drives, with that player's range roll
    /// ([`Bus::drive_as_cpu`]).
    pub(crate) fn decide_for(&mut self, id: PlayerId) {
        let (me, other) = self.player_entities(id);
        if self.fighter(me).is_busy() {
            return;
        }
        // The frames its fighter stands before a decision are counted in the
        // inner box's height, kept deliberately.
        let stand = &mut self.fighter_mut(me).inner.up;
        if *stand != 0 {
            *stand = stand.wrapping_sub(1);
            return;
        }
        if self.turn_to(me, other) || self.fighter(me).is_knocked_out() {
            return;
        }
        if self.fighter(me).action.has(Action::HIT) {
            let choice = self.game.opponent.moves_when_hit[self.roll(roll::MOVE_WHEN_HIT)];
            self.game.players.range.wait = choice.wait;
            self.start_cpu_move(me, id, choice.mv);
            return;
        }
        if !self.game.players.range.keep {
            self.use_range(self.game.opponent.range_choices[self.roll(roll::RANGE)]);
        }
        self.game.players.range.keep = false;
        let mv = self.move_by_distance(self.distance(me, other));
        self.start_cpu_move(me, id, mv);
    }

    /// The CPU begins a move of the country's tables. A person's fighter it
    /// drives in a line-up does not begin one his table lacks.
    fn start_cpu_move(&mut self, me: FighterSlot, id: PlayerId, mv: Move) {
        if id == PlayerId::Cpu || self.has_move(id, mv) {
            self.start_move(me, id, mv);
        }
    }

    /// The move for how far off the range's far end the player is. The
    /// tables have the moves for a player too far away; for one too close
    /// it is the next one, as the walk back comes after the walk forward.
    fn move_by_distance(&self, distance: u16) -> Move {
        let far = u16::from(self.game.players.range.band.far);
        let off = distance.abs_diff(far);
        let tables = &self.game.opponent;
        let moves = if off <= tables.near_limit {
            &tables.moves.close
        } else if off <= tables.middle_limit {
            &tables.moves.middle
        } else {
            &tables.moves.far
        };
        let mv = moves[self.roll(roll::MOVE)];
        if distance < far {
            mv.next()
        } else {
            mv
        }
    }

    fn range(&self, number: u8) -> Band {
        self.game.opponent.ranges[usize::from(number)]
    }

    fn use_range(&mut self, number: u8) {
        let band = self.range(number);
        let range = &mut self.game.players.range;
        (range.number, range.band) = (number, band);
    }

    fn range_in_use(&self) -> Band {
        self.game.players.range.band
    }

    // ---- at the end of a move ----------------------------------------------------

    /// What the CPU goes on to when a stream calls for it, at `entry`: the
    /// answer to an attack that would reach it, an attack, or the stream's
    /// next entry, which is the move's end. While it waits it goes on past
    /// that, where the stream has a jump back to wait for longer.
    ///
    /// ROM: maincpu 0x45630..0x4571a (pass 2)
    pub(crate) fn cpu_follow_up(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
        entry: At,
    ) -> Resume {
        let wait = self.game.players.range.wait;
        if wait != 0 {
            self.game.players.range.wait = wait - 1;
            return Resume::ControlAt(past_the_end(entry));
        }
        let time_is_up = self.game.timers.time_is_up();
        if self.fighter(other).is_knocked_out() || time_is_up {
            return Resume::ControlAt(entry.after(CALL_SIZE));
        }
        let distance = self.distance(me, other);
        let stream = if self.reads_attack(other) {
            self.would_reach(me, other, distance)
                .then(|| self.answer(me, other))
        } else if self.range_in_use().contains(distance) {
            Some(self.attack(me, other))
        } else if self.game.opponent.range_changes[self.roll(roll::CHANGE)] == CHANGE {
            match self.range_around(distance) {
                Some(number) => {
                    self.use_range(number);
                    Some(self.attack(me, other))
                }
                None => {
                    self.game.players.range.keep = true;
                    return Resume::ControlAt(entry.after(CALL_SIZE));
                }
            }
        } else {
            None
        };
        if stream.is_none() {
            self.keep_range_unless_in_it(distance);
        }
        // A deed's stream is the ROM's: the CPU plays a fighter it loaded.
        Resume::ControlAt(stream.map_or(entry.after(CALL_SIZE), At::Rom))
    }

    /// Whether the CPU sees that the player attacks: in the attack's first
    /// frame, kept deliberately (the fix is `fair_cpu_and_sagat_scaling`).
    fn reads_attack(&self, other: FighterSlot) -> bool {
        self.fighter(other).action.has(Action::ATTACKING)
            && self.rules_cpu_sees_attack(other)
            && self.game.opponent.reads[self.roll(roll::READ)] == READ
    }

    /// Whether the player's attack can reach the CPU's body.
    fn would_reach(&self, me: FighterSlot, other: FighterSlot, distance: u16) -> bool {
        let attack = self.fighter(other).mv;
        let row = if attack >= Move::PUNCH_JUMPING_UP {
            attack.0 - Move::PUNCH_JUMPING_UP.0 + JUMP_ATTACK_ROW
        } else {
            attack.0.wrapping_sub(Move::FIRST_ATTACK.0)
        };
        let reach = self.rw(ATTACK_REACHES + 2 * row as u32);
        reach.wrapping_add(u16::from(self.fighter(me).outer.half_width)) >= distance
    }

    /// The next decision keeps the range, if the player is out of it. Only
    /// the distance's low byte is compared, kept deliberately: past 255 it
    /// counts from 0 again.
    fn keep_range_unless_in_it(&mut self, distance: u16) {
        if !self.range_in_use().contains(distance & 0xff) {
            self.game.players.range.keep = true;
        }
    }

    /// The first of the other two ranges, in turn, that the player is in.
    fn range_around(&self, distance: u16) -> Option<u8> {
        let next = |number: u8| match number {
            0 | 1 => number + 1,
            _ => 0,
        };
        let first = next(self.game.players.range.number);
        [first, next(first)]
            .into_iter()
            .find(|&number| self.range(number).contains(distance))
    }

    /// Answer the player's attack; the stream to go on with. A jump has
    /// both its sounds; after anything else the CPU waits instead of the
    /// first.
    ///
    /// ROM: maincpu 0x4571a..0x45734 (pass 2)
    fn answer(&mut self, me: FighterSlot, other: FighterSlot) -> u32 {
        let answers = if self.fighter(other).action.has(Action::RISING.with(Action::FALLING)) {
            &self.game.opponent.high_answers
        } else {
            &self.game.opponent.low_answers
        };
        let answer = answers[self.roll(roll::ANSWER)];
        if answer.action == Action::JUMP {
            self.fighter_mut(me).miss_sound = answer.miss_sound_or_wait;
        } else {
            self.game.players.range.wait = answer.miss_sound_or_wait;
        }
        self.do_deed(me, other, answer)
    }

    /// Attack, by the range and the player's posture; the stream to go on
    /// with.
    ///
    /// ROM: maincpu 0x457fa..0x4594c (pass 2)
    fn attack(&mut self, me: FighterSlot, other: FighterSlot) -> u32 {
        let range = match usize::from(self.game.players.range.number) {
            number if number < RANGE_COUNT => number,
            _ => 0,
        };
        // The original would read past them for a fighter falling and low at
        // once, which none ever is.
        let action = self.fighter(other).action;
        let posture = if action.has(Action::LOW) {
            2
        } else if action.has(Action::FALLING) {
            1
        } else {
            0
        };
        let attack = self.game.opponent.attacks[range][posture][self.roll(roll::ATTACK)];
        self.fighter_mut(me).miss_sound = attack.miss_sound_or_wait;
        self.do_deed(me, other, attack)
    }

    /// Begin a deed, facing the player; the stream it goes on with. The pose
    /// is not turned, as [`Bus::turn_to`] would: the stream draws a new one.
    ///
    /// ROM: maincpu 0x45734..0x457fa (pass 2)
    fn do_deed(&mut self, me: FighterSlot, other: FighterSlot, deed: Deed) -> u32 {
        self.rules_cpu_deed(me);
        let to_the_right = self.fighter(me).centre_x() < self.fighter(other).centre_x();
        let fighter = self.fighter_mut(me);
        fighter.facing = if to_the_right { Facing::RIGHT } else { Facing::LEFT };
        fighter.action = deed.action;
        fighter.mv = deed.mv;
        fighter.landing_sound = deed.landing_sound;
        self.game.players.range.keep = false;
        deed.stream
    }
}
