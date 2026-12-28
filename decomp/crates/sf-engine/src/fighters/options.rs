//! What the engine's options change of the fighters' input: buttons on
//! their press, specials on their release, a button kept through a move,
//! easier commands, a walk left at once, and an attack at any point of a
//! jump. None of it is the original's.

use crate::fighter_data::TournamentFighter;
use super::data::Step;
use super::commands::*;
use super::input::pad;
use super::layout::*;
use super::Resume;
use crate::config::{AirCorrection, KeptButton};
use crate::fighter::Bus;
use crate::fighter_data::{At, MoveTable};
use crate::routines::Handler;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move, State};
use crate::routines::StreamRoutine;

/// The least strength of a button that is kept.
const HELD_ABOVE: u8 = 0x10;

/// A jump's attack begins no later than this many frames before the
/// landing.
const LATEST_ATTACK: u16 = 4;
/// How far down the screen the middle of Ryu's or Ken's fighter is as he
/// lands. An attack begun on the way up, while he is still lower than this,
/// first goes on up by as much.
const LANDING_Y: i16 = 0xb0;
const STILL_LOW: i16 = 0x90;
const REST_OF_RISE: i16 = 24;

/// The directions as the commands have them.
mod toward {
    pub(super) const FORWARD: u8 = 2;
    pub(super) const DOWN: u8 = 5;
    pub(super) const DOWN_FORWARD: u8 = 6;
    pub(super) const DOWN_BACK: u8 = 7;
}

/// The stick's directions: forward, back, down-forward and down-back,
/// facing right and facing left.
const STICK: [[u8; 4]; 2] = [
    [pad::RIGHT, pad::LEFT, pad::DOWN_RIGHT, pad::DOWN_LEFT],
    [pad::LEFT, pad::RIGHT, pad::DOWN_LEFT, pad::DOWN_RIGHT],
];

impl Bus<'_> {
    pub(super) fn clear_latches(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            *self.player_mut(id).strength_mut(button) = 0;
        }
        self.clear_neg_edge_latches_for_player(id);
    }

    pub(super) fn clear_commands(&mut self, id: PlayerId) {
        for command in &COMMANDS {
            self.clear_command(id, command);
        }
    }

    /// Whether the button fires a special with the stick held `toward`: with
    /// easier commands any it has done, with the stick anywhere but up;
    /// otherwise one whose last direction is held.
    fn special_ready_toward(
        &self,
        id: PlayerId,
        me: FighterSlot,
        toward: u8,
        button: Button,
    ) -> bool {
        let [forward, back, down_forward, _] = STICK[usize::from(self.fighter(me).faces_left())];
        COMMANDS.iter().any(|command| {
            let last = [back, down_forward, forward][command.index];
            command.button == button
                && self.command_done(id, command)
                && if self.fixes.lenient_command_trackers {
                    toward <= pad::DOWN_LEFT
                } else {
                    toward == last
                }
        })
    }

    /// With easier commands, the special a button fires from any
    /// direction: of two done, the one let go of last; if neither is, the
    /// Shoryuken with the stick held down-forward, else the Hadoken.
    pub(super) fn lenient_special(
        &self,
        id: PlayerId,
        me: FighterSlot,
        button: Button,
    ) -> Option<Move> {
        if !self.fixes.lenient_command_trackers {
            return None;
        }
        let slot = id.slot();
        let ages = self.fix_state.tracker_release_age[slot];
        let [_, _, down_forward, _] = STICK[usize::from(self.fighter(me).faces_left())];
        let held = self.pad_directions(id);
        COMMANDS
            .iter()
            .filter(|c| c.button == button && self.command_done(id, c))
            .min_by_key(|c| {
                let first = if held == down_forward {
                    Move::SHORYUKEN
                } else {
                    Move::HADOKEN
                };
                (ages[c.index], c.special != first)
            })
            .map(|c| c.special)
    }

    /// Whether `direction` is the command's one for `stage`. The Shoryuken
    /// has more than one for each: down-forward for forward, down-back for
    /// down, and forward for down-forward, unless that ends a Hadoken.
    fn makes_leniently(&self, id: PlayerId, command: &Command, stage: u8, direction: u8) -> bool {
        if command.index != SHORYUKEN_COMMAND.index {
            return direction == self.rb(command.directions + u32::from(stage));
        }
        match (stage, direction) {
            (0, toward::FORWARD | toward::DOWN_FORWARD) => true,
            (1, toward::DOWN | toward::DOWN_BACK) => true,
            (2, toward::DOWN_FORWARD) => true,
            (2, toward::FORWARD) => self.tracker(id, &HADOKEN_COMMAND).stage < 2,
            _ => false,
        }
    }

    pub(super) fn track_leniently(&mut self, id: PlayerId, command: &Command, direction: u8) {
        let tracker = *self.tracker(id, command);
        let stage = tracker.stage;
        let slot = id.slot();
        let window = self.fixes.command_tracker_window;
        let count = tracker.frames;
        match stage {
            1 | 2 => {
                if self.makes_leniently(id, command, stage, direction) {
                    self.tracker_mut(id, command).stage = stage + 1;
                    if stage + 1 == HELD {
                        self.tracker_mut(id, command).done = true;
                        self.fix_state.tracker_release_age[slot][command.index] = 0;
                    }
                }
            }
            HELD if count >= window => {}
            HELD => {
                let age = self.fix_state.tracker_release_age[slot][command.index];
                let next = age.saturating_add(1);
                if self.makes_leniently(id, command, HELD - 1, direction) {
                    self.fix_state.tracker_release_age[slot][command.index] = 0;
                } else if next > self.fixes.command_release_grace {
                    self.clear_command(id, command);
                    return;
                } else {
                    self.fix_state.tracker_release_age[slot][command.index] = next;
                }
            }
            _ => {
                if self.makes_leniently(id, command, 0, direction) {
                    let tracker = self.tracker_mut(id, command);
                    tracker.stage = stage.wrapping_add(1);
                    tracker.frames = 0;
                }
                return;
            }
        }
        if count >= window {
            self.clear_command(id, command);
        } else {
            self.tracker_mut(id, command).frames = count.wrapping_add(1);
        }
    }

    /// Whether the fighter may leave its walk at once: always with one
    /// option, to guard with another.
    pub(super) fn may_leave_walk(&self, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        let [_, back, _, down_back] = STICK[usize::from(self.fighter(me).faces_left())];
        let guards = || {
            (held == back && self.attacked_from(other, false))
                || (held == down_back && self.attacked_from(other, true))
        };
        self.fighter(me).is_busy()
            && self.fighter(me).mv.is_walk()
            && (self.fixes.interruptible_walk_cycle
                || (self.fixes.standard_high_low_block && guards()))
    }

    /// The place of a button's mark among the four.
    fn mark(id: PlayerId, button: Button) -> usize {
        2 * id.slot() + button as usize
    }

    pub(crate) fn set_neg_edge_latch(&mut self, id: PlayerId, button: Button, neg_edge: bool) {
        self.fix_state.neg_edge_latch[Self::mark(id, button)] = neg_edge;
    }

    fn is_neg_edge_latch(&self, id: PlayerId, button: Button) -> bool {
        self.fix_state.neg_edge_latch[Self::mark(id, button)]
    }

    pub(super) fn clear_neg_edge_latches_for_player(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            self.set_neg_edge_latch(id, button, false);
        }
    }

    /// Forget a strength that a release gave, unless it fires a special with
    /// the stick as it is held.
    pub(super) fn filter_neg_edge_latches(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        if !self.fixes.positive_edge_attacks {
            return;
        }
        for button in Button::BOTH {
            if self.is_neg_edge_latch(id, button)
                && !self.special_ready_toward(id, me, held, button)
            {
                *self.player_mut(id).strength_mut(button) = 0;
                self.set_neg_edge_latch(id, button, false);
            }
        }
    }

    /// Whether the fighter is in an attack, hit, or held by what it guarded
    /// from: in a move that is neither a walk, a jump nor a pose.
    pub(super) fn is_in_recovery_or_stun(&self, me: FighterSlot) -> bool {
        let fighter = self.fighter(me);
        let poses = [Move::ENTER, Move::STANCE, Move::VICTORY];
        let mv = fighter.mv;
        fighter.is_busy() && !(poses.contains(&mv) || mv.is_walk() || mv.is_jump())
    }

    pub(super) fn clear_recovery_buffer(&mut self, id: PlayerId) {
        self.fix_state.recovery_buffer[id.slot()] = None;
    }

    /// Which of the player's commands are done.
    fn commands_done(&self, id: PlayerId) -> [bool; 3] {
        COMMANDS.map(|command| self.command_done(id, &command))
    }

    /// A frame in which the fighter cannot act: keep the button pressed in
    /// it, and count how old a kept one is.
    pub(super) fn keep_button(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        let window = self.fixes.recovery_buffer_window;
        if !self.fixes.recovery_input_buffer || window == 0 {
            self.clear_recovery_buffer(id);
            return;
        }
        if !self.is_in_recovery_or_stun(me) {
            return;
        }
        let kept = self.fix_state.recovery_buffer[id.slot()].take();
        let kept = kept.and_then(|mut kept| {
            kept.age = kept.age.saturating_add(1);
            if kept.age > window {
                return None;
            }
            for (done, now) in kept.commands_done.iter_mut().zip(self.commands_done(id)) {
                *done |= now;
            }
            let fires = |button| {
                kept.strength(button) > HELD_ABOVE
                    && self.special_ready_toward(id, me, held, button)
            };
            if Button::BOTH.into_iter().any(fires) {
                kept.held = held;
            }
            Some(kept)
        });
        self.fix_state.recovery_buffer[id.slot()] = kept;
        let [punch, kick] = Button::BOTH.map(|button| self.player(id).strength(button));
        if punch > HELD_ABOVE || kick > HELD_ABOVE {
            self.fix_state.recovery_buffer[id.slot()] = Some(KeptButton {
                punch,
                kick,
                held,
                commands_done: self.commands_done(id),
                age: 1,
            });
            self.clear_latches(id);
        }
    }

    /// The first frame in which the fighter can act: give a kept button back
    /// with its commands, unless another is pressed. Returns the stick to
    /// act on: as it is held, or as it was when that fires the special, or
    /// when it is let go or up now.
    pub(super) fn take_kept_button(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> u8 {
        let Some(kept) = self.fix_state.recovery_buffer[id.slot()].take() else {
            return held;
        };
        let pressed = |button| self.player(id).strength(button) > HELD_ABOVE;
        if !self.fixes.recovery_input_buffer
            || kept.age > self.fixes.recovery_buffer_window
            || Button::BOTH.into_iter().any(pressed)
        {
            return held;
        }
        for button in Button::BOTH {
            if kept.strength(button) > HELD_ABOVE {
                *self.player_mut(id).strength_mut(button) = kept.strength(button);
            }
        }
        for (command, done) in COMMANDS.iter().zip(kept.commands_done) {
            if done {
                self.tracker_mut(id, command).done = true;
            }
        }
        for button in Button::BOTH {
            if kept.strength(button) > HELD_ABOVE {
                for toward in [held, kept.held] {
                    if self.special_ready_toward(id, me, toward, button) {
                        return toward;
                    }
                }
            }
        }
        if (pad::RIGHT..=pad::DOWN_LEFT).contains(&held) {
            held
        } else if kept.held <= pad::DOWN_LEFT {
            kept.held
        } else {
            0
        }
    }

    /// Whether the fighter has left the ground: its jump has gone on from
    /// where its stream begins.
    fn is_jump_airborne(&self, me: FighterSlot) -> bool {
        let mv = self.fighter(me).mv;
        if !mv.is_jump() || self.fighter(me).state == State::BEGUN {
            return false;
        }
        let id = self.player_of(me);
        self.fighter(me).stream != self.header_stream(id, mv)
    }

    /// The frames of a stream from `entry` to the call its landing makes,
    /// and whether it makes one: not if it ends or jumps before.
    fn frames_to_landing(&self, me: FighterSlot, mut entry: At) -> (Vec<At>, bool) {
        const MOST_ENTRIES: usize = 64;
        let mut frames = Vec::new();
        for _ in 0..MOST_ENTRIES {
            match self.step_ahead(me, entry) {
                Step::Call { routine: Handler::Named(StreamRoutine::LandingSound), .. } => {
                    return (frames, true)
                }
                Step::Call { .. } => entry = entry.after(CALL_SIZE),
                Step::End | Step::GoTo(_) => break,
                Step::Frame => {
                    frames.push(entry);
                    entry = entry.after(frame::SIZE);
                }
            }
        }
        (frames, false)
    }

    /// How long the fighter still is in the air: 0 if its stream does not
    /// land.
    fn frames_until_landing(&self, me: FighterSlot) -> u16 {
        let mv = self.fighter(me).mv;
        if !(mv.is_jump() || mv.is_jump_attack()) || self.fighter(me).state == State::BEGUN {
            return 0;
        }
        let fighter = self.fighter(me);
        let (frames, lands) = self.frames_to_landing(me, fighter.stream);
        if !lands {
            return 0;
        }
        let now = u16::from(fighter.hold_left)
            + u16::from(fighter.repeats) * (u16::from(fighter.hold) + 1);
        frames.into_iter().fold(now, |total, frame| {
            let hold = self.frame_ahead(me, frame).0.hold;
            total.saturating_add(self.repeats(me, frame).saturating_mul(u16::from(hold) + 1))
        })
    }

    /// How many times a frame's step is made.
    fn repeats(&self, me: FighterSlot, frame: At) -> u16 {
        u16::from(self.frame_ahead(me, frame).0.repeats) + 1
    }

    pub(crate) fn end_air_corrections(&mut self, id: PlayerId) {
        self.fix_state.air_corrections[id.slot()] = Default::default();
    }

    /// How long a jump attack's stream is in the air, and how far down it
    /// goes in that time.
    fn air_time_and_fall(&self, me: FighterSlot, stream: At) -> (u8, i16) {
        let (frames, _) = self.frames_to_landing(me, stream);
        let (mut time, mut fall) = (0u16, 0i16);
        for frame in frames {
            let repeats = self.repeats(me, frame);
            let step = i16::from(self.frame_ahead(me, frame).0.step[0]);
            let hold = u16::from(self.hold_in_air(me, frame));
            time = time.saturating_add(repeats.saturating_mul(hold + 1));
            fall = fall.saturating_add((repeats as i16).saturating_mul(step));
        }
        (time.min(u16::from(u8::MAX)) as u8, fall)
    }

    /// A frame of an early or a late jump attack: its part of the way that
    /// the attack's own stream does not go.
    pub(super) fn correct_air_attack(&mut self, me: FighterSlot) {
        if !self.fixes.anytime_jump_attacks || !self.fighter(me).mv.is_jump_attack() {
            return;
        }
        let slot = self.player_of(me).slot();
        let corrections = &mut self.fix_state.air_corrections[slot];
        if let Some(correction) = corrections.iter_mut().find(|c| c.frames > 0) {
            let step = correction.step();
            self.fighter_mut(me).shift_y(step as u16);
        }
    }

    /// Begin the attack of a button pressed anywhere in a jump, if the
    /// fighter is Ryu or Ken in one; whether it began.
    pub(super) fn try_anytime_jump_attack(&mut self, me: FighterSlot, other: FighterSlot) -> bool {
        let id = self.player_of(me);
        let table = self.player(id).moves;
        if !id.is_person()
            || !matches!(table.rom(), Some(RYU_MOVES | KEN_MOVES))
            || self.fighter(me).action != Action::JUMP_ATTACK
            || !self.is_jump_airborne(me)
        {
            return false;
        }
        if self.frames_until_landing(me) < LATEST_ATTACK {
            // Too late: the jump lands without it.
            self.fighter_mut(me).action = Action::JUMP;
            self.fighter_mut(me).strength = 0;
            self.fighter_mut(me).held_kick = 0;
            return false;
        }
        let from = self.fighter(me).centre_y() as i16;
        let early = self.fighter(me).y_step < 0 && from > STILL_LOW;
        let attack = if table == MoveTable::Rom(KEN_MOVES) {
            self.jump_top(me, TournamentFighter::Ken)
        } else {
            self.jump_top(me, TournamentFighter::Ryu)
        };
        if let Resume::LoadAt(stream) = attack {
            let (time, fall) = self.air_time_and_fall(me, stream);
            if time > 0 {
                // What is missing to the landing, over the two halves of the
                // time: the rest of the rise comes in the first.
                let missing = LANDING_Y - (from + fall);
                let first = if early {
                    missing - REST_OF_RISE
                } else {
                    missing / 2
                };
                let half = time / 2;
                self.fix_state.air_corrections[id.slot()] = [
                    AirCorrection {
                        frames: half,
                        pixels: first,
                    },
                    AirCorrection {
                        frames: time - half,
                        pixels: missing - first,
                    },
                ];
            }
            self.fighter_mut(me).age = self.fighter(me).age.wrapping_add(1);
            self.load_frame(me, stream);
            self.correct_air_attack(me);
            let (me, other) = self.swap_if_asked(me, other);
            self.keep_in_place(me, other);
            self.strike(me, other);
            return true;
        }
        false
    }
}
