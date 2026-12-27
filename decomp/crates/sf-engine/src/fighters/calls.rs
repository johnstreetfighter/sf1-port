//! What a move's stream calls: the original's routines, by address.

use super::layout::*;
use super::Resume;
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::{FighterSlot, Spin};
use crate::fighters::values::{Action, Facing, FrameFlags, Move};
use crate::flow::numbers;
use std::cmp::Ordering;

/// The routines a stream calls.
mod routine {
    /// The body's posture: rising, falling, low.
    pub(super) const RISING: u32 = 0x45a7a;
    pub(super) const FALLING: u32 = 0x45ab2;
    pub(super) const LOW: u32 = 0x45a96;
    /// Sounds: the move's on landing and on a miss, and the entry's own.
    pub(super) const LANDING_SOUND: u32 = 0x454ee;
    pub(super) const MISS_SOUND: u32 = 0x454c6;
    pub(super) const SOUND: u32 = 0x455de;
    /// The top of a jump.
    pub(super) const RYU_JUMP_TOP: u32 = 0x452e0;
    pub(super) const KEN_JUMP_TOP: u32 = 0x453b6;
    /// Projectiles: the Hadoken's, the Tiger Shot, the shurikens; and an
    /// effect nothing in the ROM asks for.
    pub(super) const HADOKEN: u32 = 0x4548c;
    pub(super) const TIGER_SHOT: u32 = 0x45ace;
    pub(super) const SHURIKENS: u32 = 0x4596e;
    pub(super) const SILENT_EFFECT: u32 = 0x454ae;
    /// The Tatsumaki's turns: the first, and back to it.
    pub(super) const RYU_SPIN: u32 = 0x4550a;
    pub(super) const RYU_SPIN_AGAIN: u32 = 0x45526;
    pub(super) const KEN_SPIN: u32 = 0x4554a;
    pub(super) const KEN_SPIN_AGAIN: u32 = 0x45566;
    /// Turn to the other fighter.
    pub(super) const TURN: u32 = 0x4558a;
    /// The longer first frame of a strong crouching punch.
    pub(super) const LOW_PUNCH: u32 = 0x455fc;
    /// The CPU's next move.
    pub(super) const CPU_FOLLOW_UP: u32 = 0x45630;
    /// Geki's smoke, and where he comes out of it.
    pub(super) const SMOKE: u32 = 0x4594c;
    pub(super) const TELEPORT: u32 = 0x45a34;
}

/// The call a move makes as it lands.
pub(super) const LANDING: u32 = routine::LANDING_SOUND;

/// The attacks at a jump's top, for each way to jump: a strength table, and
/// the streams by strength.
pub(crate) struct JumpAttacks {
    punches: u32,
    kicks: u32,
}
pub(super) const RYU_JUMP: JumpAttacks = JumpAttacks {
    punches: 0x45386,
    kicks: 0x4539e,
};
pub(super) const KEN_JUMP: JumpAttacks = JumpAttacks {
    punches: 0x4545c,
    kicks: 0x45474,
};
const JUMP_ENTRY_SIZE: u32 = 8;
const JUMP_STREAMS: u32 = 4;

impl JumpAttacks {
    /// Ryu's or Ken's, by the move table their player runs.
    pub(crate) fn of_moves(moves: u32) -> Option<JumpAttacks> {
        match moves {
            RYU_MOVES => Some(RYU_JUMP),
            KEN_MOVES => Some(KEN_JUMP),
            _ => None,
        }
    }

    /// Where the jump's top starts an attack of `strength` (1 to 3): a
    /// stream for each way to jump and each of punch and kick, read from
    /// `rom` as [`Bus::jump_top`] reads them. For the read model, which
    /// counts a jump attack's frames from there.
    pub(crate) fn streams(&self, rom: &[u8], strength: u8) -> Vec<u32> {
        let Some(index) = u32::from(strength).checked_sub(1) else {
            return Vec::new();
        };
        [self.punches, self.kicks]
            .into_iter()
            .flat_map(|table| (0..3).map(move |jump| Self::entry(table, jump)))
            .filter_map(|attack| {
                let streams = crate::read::rom_long(rom, attack + JUMP_STREAMS)?;
                crate::read::rom_word(rom, Self::stream(streams, index)).map(u32::from)
            })
            .collect()
    }

    /// A strength table's entry for a way to jump: 0 up, 1 forward, 2 back.
    fn entry(table: u32, jump: u32) -> u32 {
        table.wrapping_add(jump.wrapping_mul(JUMP_ENTRY_SIZE))
    }

    /// Where an entry's streams keep the stream of a strength, from 0 light.
    fn stream(streams: u32, index: u32) -> u32 {
        streams + 2 * index
    }
}

/// The effects' templates.
const HADOKEN_EFFECT: u32 = 0x186dc;
const TIGER_SHOT_EFFECT: u32 = 0x1873c;
const SILENT_EFFECT: u32 = 0x1871c;
const SMOKE_EFFECT: u32 = 0x1847c;
/// The shurikens, from the steepest, which comes down near him, to the
/// flattest.
const SHURIKEN_EFFECTS: [u32; 3] = [0x1849c, 0x184bc, 0x184dc];

const PROJECTILE_SOUND: u16 = 7;
const GEKI_SOUND: u16 = 0x20;

/// Geki throws all his shurikens when TIME is below these two digits and
/// his health below this.
const LAST_SECONDS: u32 = 0x45a18;
const LAST_HEALTH: u16 = 24;
/// The two distances he chooses one by, a near one and a far one.
const SHURIKEN_NEAR: u16 = 0x58;
const SHURIKEN_FAR: u16 = 0x84;

/// By strength from 1, the frames a crouching punch is held longer.
const LOW_PUNCH_HOLDS: u32 = 0x45620;

/// By a random nibble, one of Geki's three places; and its byte of the
/// random state.
const TELEPORT_PLACES: u32 = 0x45a6a;
const TELEPORT_ROLL: usize = 4;

/// The two spins of the state.
const RYU_SPIN: usize = 0;
const KEN_SPIN: usize = 1;

impl Bus<'_> {
    /// Do what the entry at `entry` calls; how the move goes on, or `None`
    /// for a routine that is not one of the ROM's.
    ///
    /// ROM: maincpu 0x4594c..0x45a6a (pass 2); maincpu 0x45a7a..0x45af0 (pass 2); maincpu 0x4548c..0x45630 (pass 2)
    pub(super) fn stream_call(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
        routine: u32,
        entry: u32,
    ) -> Option<Resume> {
        match routine {
            routine::RISING => self.set_posture(me, Action::RISING),
            routine::FALLING => self.set_posture(me, Action::FALLING),
            routine::LOW => self.set_posture(me, Action::LOW),
            routine::LANDING_SOUND => {
                self.end_air_corrections(self.player_of(me));
                self.sound_unless_0(self.fighter(me).landing_sound);
            }
            // A hit has cleared the flag.
            routine::MISS_SOUND => {
                if self.fighter(me).flags.has(FrameFlags::CAN_HIT) {
                    self.sound_unless_0(self.fighter(me).miss_sound);
                }
            }
            routine::SOUND => self.queue_sound(u16::from(self.rb(entry + PARAMETER))),
            routine::RYU_JUMP_TOP => return Some(self.jump_top(me, RYU_JUMP)),
            routine::KEN_JUMP_TOP => return Some(self.jump_top(me, KEN_JUMP)),
            routine::HADOKEN => {
                self.queue_sound(PROJECTILE_SOUND);
                self.spawn_effect(me, HADOKEN_EFFECT);
            }
            routine::TIGER_SHOT => {
                self.queue_sound(PROJECTILE_SOUND);
                self.spawn_effect(me, TIGER_SHOT_EFFECT);
            }
            routine::SILENT_EFFECT => self.spawn_effect(me, SILENT_EFFECT),
            routine::SHURIKENS => self.throw_shurikens(me, other),
            routine::SMOKE => {
                self.spawn_effect(me, SMOKE_EFFECT);
                self.queue_sound(GEKI_SOUND);
            }
            routine::RYU_SPIN => self.begin_spin(RYU_SPIN, entry),
            routine::KEN_SPIN => self.begin_spin(KEN_SPIN, entry),
            routine::RYU_SPIN_AGAIN => return Some(self.spin_again(RYU_SPIN)),
            routine::KEN_SPIN_AGAIN => return Some(self.spin_again(KEN_SPIN)),
            routine::TURN => {
                self.turn_to(me, other);
            }
            routine::LOW_PUNCH => return Some(self.hold_low_punch(me)),
            routine::CPU_FOLLOW_UP => return Some(self.cpu_follow_up(me, other, entry)),
            routine::TELEPORT => return Some(self.teleport(entry)),
            _ => return None,
        }
        Some(Resume::Load)
    }

    fn set_posture(&mut self, me: FighterSlot, posture: Action) {
        let action = &mut self.fighter_mut(me).action;
        *action = action.without(action.posture()).with(posture);
    }

    fn sound_unless_0(&mut self, sound: u8) {
        if sound != 0 {
            self.queue_sound(u16::from(sound));
        }
    }

    /// The top of a jump: with a button held that is strong enough, the
    /// punch before the kick, the jump becomes its attack.
    ///
    /// Kept deliberately: this is the one place a jump becomes an attack, so
    /// there is none early or late in it (the fix is `anytime_jump_attacks`);
    /// and the kick too clears the player's punch, not its own latch. That
    /// never shows: a fighter with a button held for the jump's top is
    /// attacking, so its player's latches are cleared in every frame.
    ///
    /// ROM: maincpu 0x452e0..0x45386 (pass 2); maincpu 0x453b6..0x4545c (pass 2)
    pub(super) fn jump_top(&mut self, me: FighterSlot, attacks: JumpAttacks) -> Resume {
        if self.fighter(me).action != Action::JUMP_ATTACK {
            return Resume::Load;
        }
        // A jump's move, from the first of the three.
        let jump = u32::from(self.fighter(me).mv.0).wrapping_sub(u32::from(Move::JUMP_UP.0));
        for (button, table) in Button::BOTH
            .into_iter()
            .zip([attacks.punches, attacks.kicks])
        {
            let attack = JumpAttacks::entry(table, jump);
            let strength = self.fighter(me).held(button);
            let Some(mv) = self.attack_for(strength, self.rl(attack), me) else {
                continue;
            };
            let id = self.player_of(me);
            self.player_mut(id).punch = 0;
            self.fighter_mut(me).mv = mv;
            if button == Button::Kick {
                self.fighter_mut(me).held_kick = 0;
            }
            let strength = u32::from(self.fighter(me).strength) - 1;
            let streams = self.rl(attack + JUMP_STREAMS);
            return Resume::LoadAt(u32::from(self.rw(JumpAttacks::stream(streams, strength))));
        }
        Resume::Load
    }

    /// Geki throws one of his shurikens, by how far the other fighter is,
    /// or near his end all of them.
    fn throw_shurikens(&mut self, me: FighterSlot, other: FighterSlot) {
        let late = numbers::compare(&self.game.timers.time[..2], &self.digits::<2>(LAST_SECONDS))
            == Ordering::Less;
        if late && self.player(PlayerId::Cpu).health.points() < LAST_HEALTH {
            for shuriken in SHURIKEN_EFFECTS {
                self.spawn_effect(me, shuriken);
            }
        } else {
            let apart = self
                .fighter(other)
                .centre_x()
                .abs_diff(self.fighter(me).centre_x());
            let shuriken = if self.fixes.aimed_shurikens {
                match apart {
                    ..SHURIKEN_NEAR => 0,
                    SHURIKEN_NEAR..SHURIKEN_FAR => 1,
                    SHURIKEN_FAR.. => 2,
                }
            } else if apart >= SHURIKEN_NEAR {
                // Kept deliberately (the fix is `aimed_shurikens`): the
                // original asks whether he is as far as each limit, not
                // nearer. So he throws the steepest from afar, the flattest
                // from near, and never the second.
                0
            } else {
                2
            };
            self.spawn_effect(me, SHURIKEN_EFFECTS[shuriken]);
        }
        self.queue_sound(GEKI_SOUND);
    }

    /// Geki comes out of the smoke at one of three places: the entry has
    /// three frames after it, each after a call entry's worth of bytes.
    fn teleport(&self, entry: u32) -> Resume {
        let roll = u32::from(self.game.inputs.random.nibble(TELEPORT_ROLL));
        let place = u32::from(self.rb(TELEPORT_PLACES + roll));
        Resume::LoadAt(entry + CALL_SIZE + place * (frame::SIZE + CALL_SIZE))
    }

    /// The entry's parameter is how many more turns the spin has; the frame
    /// after the entry is where each begins.
    fn begin_spin(&mut self, spin: usize, entry: u32) {
        self.game.fighters.spins[spin] = Spin {
            turns: self.rb(entry + PARAMETER),
            frame: entry + CALL_SIZE,
        };
    }

    fn spin_again(&mut self, spin: usize) -> Resume {
        let spin = &mut self.game.fighters.spins[spin];
        if spin.turns == 0 {
            return Resume::Load;
        }
        spin.turns -= 1;
        Resume::LoadAt(spin.frame)
    }

    /// Turn to the other fighter, unless the two are at one place;
    /// whether it had to.
    pub(crate) fn turn_to(&mut self, me: FighterSlot, other: FighterSlot) -> bool {
        let facing = match self
            .fighter(me)
            .centre_x()
            .cmp(&self.fighter(other).centre_x())
        {
            Ordering::Less => Facing::RIGHT,
            Ordering::Equal => return false,
            Ordering::Greater => Facing::LEFT,
        };
        if self.fighter(me).facing == facing {
            return false;
        }
        self.fighter_mut(me).facing = facing;
        if facing == Facing::LEFT {
            self.fighter_mut(me).face_left();
        } else {
            self.fighter_mut(me).face_right();
        }
        true
    }

    /// A crouching punch, by its strength, holds the frame it is in.
    fn hold_low_punch(&mut self, me: FighterSlot) -> Resume {
        let strength = self.fighter(me).strength as i8 as i32;
        let hold = self.rb(LOW_PUNCH_HOLDS.wrapping_add_signed(strength - 1));
        if hold == 0 {
            return Resume::Control;
        }
        self.fighter_mut(me).hold_left = hold;
        Resume::Restart
    }
}
