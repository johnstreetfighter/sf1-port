//! What the engine's options change of the fighters' input: a walk left at
//! once or for a guard, and an attack at any point of a jump. None of it is
//! the original's. Attacks on the press, specials on the release, the
//! recovery buffer and lenient commands are rules (`crate::rules`). Here
//! too are the helpers they and the input handler share: forgetting a
//! player's strengths and commands, and whether his fighter cannot act.

use crate::fighter_data::TournamentFighter;
use super::data::Step;
use super::commands::*;
use crate::fighter_data::MOST_COMMANDS;
use super::layout::*;
use super::Resume;
use crate::config::AirCorrection;
use crate::fighter::Bus;
use crate::fighter_data::{At, MoveTable};
use crate::routines::Handler;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move, State};
use crate::routines::StreamRoutine;

/// A jump's attack begins no later than this many frames before the
/// landing.
const LATEST_ATTACK: u16 = 4;
/// How far down the screen the middle of Ryu's or Ken's fighter is as he
/// lands. An attack begun on the way up, while he is still lower than this,
/// first goes on up by as much.
const LANDING_Y: i16 = 0xb0;
const STILL_LOW: i16 = 0x90;
const REST_OF_RISE: i16 = 24;

impl Bus<'_> {
    pub(crate) fn clear_latches(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            *self.player_mut(id).strength_mut(button) = 0;
        }
        self.rules_strengths_forgotten(id);
    }

    /// End every tracker of the player's: past his fighter's commands too,
    /// so a fighter he changes to finds none done.
    pub(super) fn clear_commands(&mut self, id: PlayerId) {
        for k in 0..MOST_COMMANDS {
            self.clear_command(id, k);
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

    /// Whether the fighter is in an attack, hit, or held by what it guarded
    /// from: in a move that is neither a walk, a jump nor a pose.
    pub(crate) fn is_in_recovery_or_stun(&self, me: FighterSlot) -> bool {
        let fighter = self.fighter(me);
        let poses = [Move::ENTER, Move::STANCE, Move::VICTORY];
        let mv = fighter.mv;
        fighter.is_busy() && !(poses.contains(&mv) || mv.is_walk() || mv.is_jump())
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
                Step::Call { .. } | Step::Own(_) => entry = entry.after(CALL_SIZE),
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
        self.fix_state.air_corrections[self.place_of(id)] = Default::default();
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
        let slot = self.place_of(self.player_of(me));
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
                self.fix_state.air_corrections[self.place_of(id)] = [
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
            self.strike_others(me, other);
            return true;
        }
        false
    }
}
