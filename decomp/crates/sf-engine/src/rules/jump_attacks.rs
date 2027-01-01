//! Anytime jump attacks (`OptionalFixes::anytime_jump_attacks`): a
//! player's jump attack begins at any point of the jump, up to a few frames
//! before the landing, and goes the rest of the jump's way down; with it,
//! the fast crouch before a jump (`OptionalFixes::fast_prejump_crouch`).
//! The rule takes the tables the translation's takes (`is_player_table`):
//! Ryu's and Ken's as the ROM has them, and a fighter's given as the bank
//! builds him, whose attacks come down along the bank's arc to his own
//! landing.

use crate::config::AirCorrection;
use crate::fighter::Bus;
use crate::fighter_data::{At, MoveTable, OwnCall, TournamentFighter};
use crate::fighters::data::Step;
use crate::fighters::layout::*;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move, State};
use crate::fighters::Resume;
use crate::routines::{Handler, StreamRoutine};

/// The hold of the crouch before a jump: 4 frames, for the original's 9.
const FAST_CROUCH_HOLD: u8 = 3;

/// A jump's attack begins no later than this many frames before the
/// landing.
const LATEST_ATTACK: u16 = 4;
/// How far down the screen the middle of Ryu's or Ken's fighter is as he
/// lands. An attack begun on the way up, while he is still lower than this,
/// first goes on up by as much.
const LANDING_Y: i16 = 0xb0;
const STILL_LOW: i16 = 0x90;
const REST_OF_RISE: i16 = 24;

/// Where a jump's attack begun anywhere in the jump is brought down to.
#[derive(Clone, Copy)]
enum Landing {
    /// Ryu's or Ken's landing, [`LANDING_Y`]; an attack begun on the way
    /// up while he is still low first goes on up.
    Rom,
    /// A fighter's the bank built, at the height his apex record names.
    /// His attacks' streams reach the ground on their last frame of the
    /// fall, so the way down is made before it; one begun on the way up
    /// first goes on up, however high he is.
    Bank(i16),
}

impl Bus<'_> {
    /// A person's jump, just begun on a table the rule takes, crouches for
    /// less long, with both options.
    pub(super) fn crouch_before_jump(&mut self, e: FighterSlot, id: PlayerId, mv: Move) {
        let both = self.fixes.anytime_jump_attacks && self.fixes.fast_prejump_crouch;
        if both && mv.is_jump() && id.is_person() && self.landing(e, self.player(id).moves).is_some() {
            self.fighter_mut(e).hold = FAST_CROUCH_HOLD;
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
    /// how far its own calls shift the fighter down on the way, and whether
    /// it makes one: not if it ends or jumps before.
    fn frames_to_landing(&self, me: FighterSlot, mut entry: At) -> (Vec<At>, i16, bool) {
        const MOST_ENTRIES: usize = 64;
        let (mut frames, mut shifted) = (Vec::new(), 0i16);
        for _ in 0..MOST_ENTRIES {
            match self.step_ahead(me, entry) {
                Step::Call { routine: Handler::Named(StreamRoutine::LandingSound), .. } => {
                    return (frames, shifted, true)
                }
                Step::Own(OwnCall::Shift { down, .. }) => {
                    shifted = shifted.saturating_add(down);
                    entry = entry.after(CALL_SIZE);
                }
                Step::Call { .. } | Step::Own(_) => entry = entry.after(CALL_SIZE),
                Step::End | Step::GoTo(_) => break,
                Step::Frame => {
                    frames.push(entry);
                    entry = entry.after(frame::SIZE);
                }
            }
        }
        (frames, shifted, false)
    }

    /// How long the fighter still is in the air: 0 if its stream does not
    /// land.
    fn frames_until_landing(&self, me: FighterSlot) -> u16 {
        let mv = self.fighter(me).mv;
        if !(mv.is_jump() || mv.is_jump_attack()) || self.fighter(me).state == State::BEGUN {
            return 0;
        }
        let fighter = self.fighter(me);
        let (frames, _, lands) = self.frames_to_landing(me, fighter.stream);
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

    pub(super) fn end_air_corrections(&mut self, id: PlayerId) {
        self.rules.air_corrections[self.place_of(id)] = Default::default();
    }

    /// How long a jump attack's stream is in the air, and how far down it
    /// goes in that time, its own shifts of the fighter with its steps.
    fn air_time_and_fall(&self, me: FighterSlot, stream: At) -> (u8, i16) {
        let (frames, shifted, _) = self.frames_to_landing(me, stream);
        let (mut time, mut fall) = (0u16, shifted);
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
        let corrections = &mut self.rules.air_corrections[slot];
        if let Some(correction) = corrections.iter_mut().find(|c| c.frames > 0) {
            let step = correction.step();
            self.fighter_mut(me).shift_y(step as u16);
        }
    }

    /// Where a jump's attack on `table` is brought down to, if the rule
    /// takes the table: Ryu's or Ken's as the ROM has them, or one given
    /// with the bank's landing.
    fn landing(&self, me: FighterSlot, table: MoveTable) -> Option<Landing> {
        match table {
            MoveTable::Rom(RYU_MOVES | KEN_MOVES) => Some(Landing::Rom),
            MoveTable::Given(_) => self.loaded(me)?.data.landing_centre.map(Landing::Bank),
            MoveTable::Rom(_) => None,
        }
    }

    /// Begin the attack of a button pressed anywhere in a jump, if the
    /// fighter is in one on a table the rule takes; whether it began.
    pub(super) fn try_anytime_jump_attack(&mut self, me: FighterSlot, other: FighterSlot) -> bool {
        let id = self.player_of(me);
        let table = self.player(id).moves;
        let Some(landing) = self.landing(me, table) else {
            return false;
        };
        if !id.is_person() || self.fighter(me).action != Action::JUMP_ATTACK || !self.is_jump_airborne(me) {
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
        let rising = self.fighter(me).y_step < 0;
        let (landing_y, early) = match landing {
            Landing::Rom => (LANDING_Y, rising && from > STILL_LOW),
            Landing::Bank(y) => (y, rising),
        };
        let attack = if table == MoveTable::Rom(KEN_MOVES) {
            self.jump_top(me, TournamentFighter::Ken)
        } else {
            self.jump_top(me, TournamentFighter::Ryu)
        };
        if let Resume::LoadAt(stream) = attack {
            let (time, fall) = self.air_time_and_fall(me, stream);
            let time = match landing {
                Landing::Rom => time,
                Landing::Bank(_) => time.saturating_sub(1),
            };
            if time > 0 {
                // What is missing to the landing, over the two halves of the
                // time: the rest of the rise comes in the first.
                let missing = landing_y - (from + fall);
                let first = if early {
                    missing - REST_OF_RISE
                } else {
                    missing / 2
                };
                let half = time / 2;
                self.rules.air_corrections[self.place_of(id)] = [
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
