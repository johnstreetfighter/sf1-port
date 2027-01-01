//! What a move's stream calls: the original's routines, by name.

use super::layout::*;
use super::Resume;
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::{FighterSlot, Spin};
use crate::fighters::values::{Action, Facing, FrameFlags, Move};
use crate::flow::numbers;
use crate::rom::Rom;
use crate::fighter_data::{At, CommandNormals, JumpAttack, OwnCall, Place, TournamentFighter, Way};
use crate::fighters::commands::STICK;
use crate::fighters::input::pad;
use crate::routines::StreamRoutine;
use std::cmp::Ordering;

/// For each way to jump (up, forward, back), the punch's and the kick's
/// strength table and their streams by strength, by address.
pub(crate) type JumpTables = [[(u32, [u32; 3]); 2]; 3];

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

    /// For each way to jump, the punch's and the kick's strength table and
    /// streams by strength, as [`Bus::jump_top`] reads them: for the loader
    /// of typed fighters ([`crate::fighter_data::rom`]).
    pub(crate) fn tables(&self, rom: Rom<'_>) -> JumpTables {
        std::array::from_fn(|jump| {
            [self.punches, self.kicks].map(|table| {
                let attack = Self::entry(table, jump as u32);
                let streams = rom.long(attack + JUMP_STREAMS);
                let stream = |index: u32| u32::from(rom.word(Self::stream(streams, index)));
                (rom.long(attack), [0, 1, 2].map(stream))
            })
        })
    }

    /// The bytes [`Self::tables`] reads.
    pub(crate) fn sources(&self, rom: Rom<'_>) -> Vec<std::ops::Range<u32>> {
        let mut sources = Vec::new();
        for table in [self.punches, self.kicks] {
            for jump in 0..3 {
                let attack = Self::entry(table, jump);
                sources.push(attack..attack + JUMP_ENTRY_SIZE);
                // A strength table's three strengths and the one above any.
                let picks = rom.long(attack);
                sources.push(picks..picks + 7);
                let streams = rom.long(attack + JUMP_STREAMS);
                sources.push(streams..Self::stream(streams, u32::from(STRENGTHS)));
            }
        }
        sources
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
pub(crate) const HADOKEN_EFFECT: u32 = 0x186dc;
pub(crate) const TIGER_SHOT_EFFECT: u32 = 0x1873c;
pub(crate) const SILENT_EFFECT: u32 = 0x1871c;
pub(crate) const SMOKE_EFFECT: u32 = 0x1847c;
/// The shurikens, from the steepest, which comes down near him, to the
/// flattest.
pub(crate) const SHURIKEN_EFFECTS: [u32; 3] = [0x1849c, 0x184bc, 0x184dc];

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
const TELEPORT_ROLLS: u32 = 16;

/// The strengths a jump's top can attack with, from 1.
const STRENGTHS: u8 = 3;

/// Where a stream's call can take a move, for the check at load
/// ([`crate::known`]): the streams it can go on with, the effects it can
/// make, and whether the stream can go on past it.
pub(crate) struct Reach {
    pub(crate) streams: Vec<u32>,
    pub(crate) templates: Vec<u32>,
    pub(crate) goes_on: bool,
}

/// Where the call at `entry` can take a move. It goes with
/// [`Bus::stream_call`], which runs the same routines.
pub(crate) fn reach(rom: Rom<'_>, routine: StreamRoutine, entry: u32) -> Reach {
    use StreamRoutine::*;
    let mut reach = Reach {
        streams: Vec::new(),
        templates: Vec::new(),
        goes_on: true,
    };
    let jump = |attacks: JumpAttacks| -> Vec<u32> {
        (1..=STRENGTHS).flat_map(|strength| attacks.streams(rom.0, strength)).collect()
    };
    match routine {
        RyuJumpTop => reach.streams = jump(RYU_JUMP),
        KenJumpTop => reach.streams = jump(KEN_JUMP),
        Hadoken => reach.templates.push(HADOKEN_EFFECT),
        TigerShot => reach.templates.push(TIGER_SHOT_EFFECT),
        SilentEffect => reach.templates.push(SILENT_EFFECT),
        Smoke => reach.templates.push(SMOKE_EFFECT),
        Shurikens => reach.templates.extend(SHURIKEN_EFFECTS),
        Teleport => {
            reach.streams = (0..TELEPORT_ROLLS)
                .map(|roll| teleport_place(At::Rom(entry), rom.byte(TELEPORT_PLACES + roll)).address())
                .collect();
            reach.goes_on = false;
        }
        // While the CPU waits it goes on past the move's end.
        CpuFollowUp => reach.streams.push(crate::opponent::past_the_end(At::Rom(entry)).address()),
        Rising | Falling | Low | LandingSound | MissSound | Sound | RyuSpin | RyuSpinAgain
        | KenSpin | KenSpinAgain | Turn | LowPunch => {}
    }
    reach
}

/// Where Geki comes out of the smoke: the entry has three frames after it,
/// each after a call entry's worth of bytes.
fn teleport_place(entry: At, place: u8) -> At {
    (0..place).fold(entry.after(CALL_SIZE), |at, _| at.after(frame::SIZE).after(CALL_SIZE))
}

/// The two spins of the state.
const RYU_SPIN: usize = 0;
const KEN_SPIN: usize = 1;

impl Bus<'_> {
    /// Do what the entry at `entry` calls; how the move goes on.
    ///
    /// ROM: maincpu 0x4594c..0x45a6a (pass 2); maincpu 0x45a7a..0x45af0 (pass 2); maincpu 0x4548c..0x45630 (pass 2)
    pub(super) fn stream_call(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
        routine: StreamRoutine,
        parameter: u8,
        entry: At,
    ) -> Resume {
        use StreamRoutine::*;
        match routine {
            Rising => self.set_posture(me, Action::RISING),
            Falling => self.set_posture(me, Action::FALLING),
            Low => self.set_posture(me, Action::LOW),
            LandingSound => {
                self.rules_flight_ends(self.player_of(me));
                self.sound_unless_0(self.fighter(me).landing_sound);
            }
            // A hit has cleared the flag.
            MissSound => {
                if self.fighter(me).flags.has(FrameFlags::CAN_HIT) {
                    self.sound_unless_0(self.fighter(me).miss_sound);
                }
            }
            Sound => self.queue_sound(u16::from(parameter)),
            RyuJumpTop => return self.jump_top(me, TournamentFighter::Ryu),
            KenJumpTop => return self.jump_top(me, TournamentFighter::Ken),
            Hadoken => {
                self.queue_sound(PROJECTILE_SOUND);
                self.spawn_effect(me, HADOKEN_EFFECT);
            }
            TigerShot => {
                self.queue_sound(PROJECTILE_SOUND);
                self.spawn_effect(me, TIGER_SHOT_EFFECT);
            }
            SilentEffect => self.spawn_effect(me, SILENT_EFFECT),
            Shurikens => self.throw_shurikens(me, other),
            Smoke => {
                self.spawn_effect(me, SMOKE_EFFECT);
                self.queue_sound(GEKI_SOUND);
            }
            RyuSpin => self.begin_spin(RYU_SPIN, parameter, entry),
            KenSpin => self.begin_spin(KEN_SPIN, parameter, entry),
            RyuSpinAgain => return self.spin_again(RYU_SPIN),
            KenSpinAgain => return self.spin_again(KEN_SPIN),
            Turn => {
                self.turn_to(me, other);
            }
            LowPunch => return self.hold_low_punch(me),
            // What follows is the CPU's to choose. On a person's side, one
            // of its fighters goes on to the move's end.
            CpuFollowUp if self.player_of(me).is_person() => {
                return Resume::ControlAt(entry.after(CALL_SIZE));
            }
            CpuFollowUp => return self.cpu_follow_up(me, other, entry),
            Teleport => return self.teleport(entry),
        }
        Resume::Load
    }

    /// Do what a call of the fighter's own does (ADR-0049); how the move
    /// goes on.
    pub(super) fn own_call(&mut self, me: FighterSlot, other: FighterSlot, call: OwnCall) -> Resume {
        match call {
            OwnCall::Spawn { effect, sound } => {
                self.sound_unless_0(sound);
                self.spawn_own_effect(me, effect);
            }
            OwnCall::SpawnByStrength { effects, sound } => {
                self.sound_unless_0(sound);
                let strength = usize::from(self.fighter(me).strength.clamp(1, STRENGTHS));
                self.spawn_own_effect(me, effects[strength - 1]);
            }
            // He moves as he is, so the frame's step, the push apart and
            // the screen's edges apply after, as to any step.
            OwnCall::Teleport { gap } => {
                let them = self.fighter(other).centre_x();
                let to = if self.fighter(me).faces_left() { them.wrapping_add(gap) } else { them.wrapping_sub(gap) };
                let by = to.wrapping_sub(self.fighter(me).centre_x());
                self.fighter_mut(me).shift_x(by);
                return Resume::Control;
            }
            OwnCall::Shift { down, sound } => {
                self.sound_unless_0(sound);
                self.fighter_mut(me).shift_y(down as u16);
                return Resume::Control;
            }
            // Only a fighter being thrown calls these, and a rule does them.
            OwnCall::ThrowArc | OwnCall::ThrowSlam | OwnCall::ThrowGetUp => {
                return self.rules_own_call(me, other, call).unwrap_or(Resume::Load);
            }
        }
        Resume::Load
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
    /// punch before the kick, the jump becomes its attack. A given fighter's
    /// air command normal for the button, its strength and the stick loads
    /// its own stream instead (ADR-0064).
    ///
    /// Kept deliberately: this is the one place a jump becomes an attack, so
    /// there is none early or late in it (the fix is `anytime_jump_attacks`);
    /// and the kick too clears the player's punch, not its own latch. That
    /// never shows: a fighter with a button held for the jump's top is
    /// attacking, so its player's latches are cleared in every frame.
    ///
    /// ROM: maincpu 0x452e0..0x45386 (pass 2); maincpu 0x453b6..0x4545c (pass 2)
    pub(crate) fn jump_top(&mut self, me: FighterSlot, fighter: TournamentFighter) -> Resume {
        if self.fighter(me).action != Action::JUMP_ATTACK {
            return Resume::Load;
        }
        // A jump's move, from the first of the three.
        let jump = u32::from(self.fighter(me).mv.0).wrapping_sub(u32::from(Move::JUMP_UP.0));
        // The attacks are the fighter's own at this seat: a given fighter's
        // are his data's, whoever the routine was written for.
        if let Some(loaded) = self.loaded(me) {
            if let Some(attacks) = loaded.data.jump_attacks.as_ref().and_then(|attacks| attacks.get(jump as usize)) {
                for (button, attack) in Button::BOTH.into_iter().zip(attacks) {
                    let strength = self.fighter(me).held(button);
                    let Some(mv) = self.pick_jump_attack(strength, attack, me) else {
                        continue;
                    };
                    self.take_jump_attack(me, button, mv);
                    let strength = self.fighter(me).strength;
                    let normal = self.air_normal(me, &loaded.data.command_normals, button, strength, jump as usize);
                    let stream = normal.unwrap_or(attack.streams[usize::from(strength) - 1]);
                    return Resume::LoadAt(loaded.at(stream));
                }
                return Resume::Load;
            }
        }
        let attacks = match fighter {
            TournamentFighter::Ken => KEN_JUMP,
            _ => RYU_JUMP,
        };
        for (button, table) in Button::BOTH
            .into_iter()
            .zip([attacks.punches, attacks.kicks])
        {
            let attack = JumpAttacks::entry(table, jump);
            let strength = self.fighter(me).held(button);
            let Some(mv) = self.attack_for(strength, self.rl(attack), me) else {
                continue;
            };
            self.take_jump_attack(me, button, mv);
            let strength = u32::from(self.fighter(me).strength) - 1;
            let streams = self.rl(attack + JUMP_STREAMS);
            let stream = u32::from(self.rw(JumpAttacks::stream(streams, strength)));
            return Resume::LoadAt(At::Rom(stream));
        }
        Resume::Load
    }

    /// The stream one of his air command normals (ADR-0064) loads at the
    /// top of `jump` in place of his attack's: the button at this strength,
    /// with the stick held as it is now, as he faces.
    fn air_normal(&self, me: FighterSlot, normals: &CommandNormals, button: Button, strength: u8, jump: usize) -> Option<Place> {
        let held = self.pad_directions(self.player_of(me));
        let [forward, back, ..] = STICK[usize::from(self.fighter(me).faces_left())];
        let holds = |way| {
            let bit = match way {
                Way::Forward => forward,
                Way::Back => back,
                Way::Down => pad::DOWN,
                Way::Up => pad::UP,
            };
            held & bit != 0
        };
        normals.stream(button, strength, jump, holds)
    }

    /// The move a button of this strength picks at a jump's top, as
    /// [`Bus::attack_for`] picks from the ROM's table.
    fn pick_jump_attack(&mut self, button: u8, attack: &JumpAttack, me: FighterSlot) -> Option<Move> {
        let (strength, mv) = attack.picks.pick(button)?;
        self.fighter_mut(me).strength = strength;
        Some(mv)
    }

    fn take_jump_attack(&mut self, me: FighterSlot, button: Button, mv: Move) {
        let id = self.player_of(me);
        self.player_mut(id).punch = 0;
        self.fighter_mut(me).mv = mv;
        if button == Button::Kick {
            self.fighter_mut(me).held_kick = 0;
        }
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

    /// Geki comes out of the smoke at one of three places.
    fn teleport(&self, entry: At) -> Resume {
        let roll = u32::from(self.game.inputs.random.nibble(TELEPORT_ROLL));
        Resume::LoadAt(teleport_place(entry, self.rb(TELEPORT_PLACES + roll)))
    }

    /// The entry's parameter is how many more turns the spin has; the frame
    /// after the entry is where each begins.
    fn begin_spin(&mut self, spin: usize, turns: u8, entry: At) {
        self.game.fighters.spins[spin] = Spin {
            turns,
            frame: entry.after(CALL_SIZE),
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
