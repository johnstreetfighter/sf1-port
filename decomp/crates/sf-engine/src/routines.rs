//! The original's routines that the ROM's records name by address: what a
//! frame does where its attack touches, what an effect does where it
//! touches a fighter, an attack or another projectile, what a move's
//! stream and an effect's animation call, and what the service mode's
//! output test switches on. This module is the
//! one place their addresses are: the rest of the engine has their names,
//! and dispatches on them (ADR-0040).
//!
//! A record's address becomes a name where the record's bytes are read.
//! A record that never calls its routine (a frame that cannot hit, an
//! effect that collides with nothing) may hold any bytes there: those are
//! kept as [`Handler::NeverCalled`], so the record's bytes stay the original's.
//! A record that calls an address no name maps is a ROM this engine does
//! not know. The game refuses such a ROM when it loads ([`crate::known`]);
//! a run of one anyway, as the copied tamper tests make, notes the call as
//! an untranslated branch, which stops every run of the engine there
//! ([`Bus::routine`]).

use crate::canonical::{Canonical, CanonicalHasher};
use crate::fighter::Bus;

/// A family of the original's routines, each by its name and its address.
pub(crate) trait Routine: Copy + Eq + std::fmt::Debug + 'static {
    /// The family's name.
    const FAMILY: &'static str;
    /// Every routine of the family, in the ROM's order.
    const ALL: &'static [Self];
    /// Where the original has it.
    fn address(self) -> u32;
    /// The routine at `address`, if the family has one there.
    fn of_address(address: u32) -> Option<Self>;
}

macro_rules! routines {
    ($(#[$meta:meta])* enum $name:ident { $($(#[$doc:meta])* $variant:ident = $address:literal,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        pub enum $name { $($(#[$doc])* $variant,)* }

        impl Routine for $name {
            const FAMILY: &'static str = stringify!($name);
            const ALL: &'static [Self] = &[$($name::$variant,)*];

            fn address(self) -> u32 {
                match self { $($name::$variant => $address,)* }
            }

            fn of_address(address: u32) -> Option<Self> {
                match address { $($address => Some($name::$variant),)* _ => None }
            }
        }
    };
}

/// What a record names in a routine's place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Handler<R> {
    Named(R),
    /// Bytes no routine has, in a record that never calls them: 0, mostly,
    /// or the next record's bytes.
    NeverCalled(u32),
}

impl<R> Default for Handler<R> {
    fn default() -> Self {
        Handler::NeverCalled(0)
    }
}

impl<R: Routine> Handler<R> {
    /// The routine of the record's bytes, as they are read.
    pub(crate) fn of(address: u32) -> Self {
        R::of_address(address).map_or(Handler::NeverCalled(address), Handler::Named)
    }

    /// The address the original has in the record.
    pub(crate) fn address(self) -> u32 {
        match self {
            Handler::Named(routine) => routine.address(),
            Handler::NeverCalled(address) => address,
        }
    }

    /// The routine, if the bytes name one.
    pub(crate) fn named(self) -> Option<R> {
        match self {
            Handler::Named(routine) => Some(routine),
            Handler::NeverCalled(_) => None,
        }
    }
}

impl Bus<'_> {
    /// The routine a record calls. A record that calls bytes no name maps
    /// is a ROM this engine does not know, which the 1987 ROM is not: the
    /// call is noted as an untranslated branch, and does nothing.
    pub(crate) fn routine<R: Routine>(&mut self, handler: Handler<R>) -> Option<R> {
        let routine = handler.named();
        if routine.is_none() {
            self.note(handler.address());
        }
        routine
    }
}

/// A record's bytes, as the checksum has always had them.
impl<R: Routine> Canonical for Handler<R> {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

impl AttackRoutine {
    /// Where the ROM has the behaviour.
    pub fn rom_address(self) -> u32 {
        self.address()
    }
}

/// A typed frame's behaviours, by the address the original has them at,
/// as the state's records are hashed.
impl Canonical for AttackRoutine {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

impl Canonical for StreamRoutine {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

impl Canonical for EffectRoutine {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

impl Canonical for MeetingRoutine {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

impl Canonical for AnimationRoutine {
    fn encode(&self, out: &mut CanonicalHasher) {
        self.address().encode(out);
    }
}

routines! {
    /// A frame's attack routine: what its attack does where it touches.
    /// Ryu's and Ken's are named by their moves; the CPU's fighters' by
    /// fighter and number, in the ROM's order, as all of a fighter's
    /// attacks are in the stream of one move. The balanced roster's damage
    /// table has the research's names of 39 of them.
    enum AttackRoutine {
        RyuLightPunch = 0x45af0,
        KenLightPunch = 0x45afa,
        /// Move 0xe, a punch no button picks.
        RyuPunchNoButtonPicks = 0x45b7e,
        KenPunchNoButtonPicks = 0x45b88,
        RyuMediumPunch = 0x45c0c,
        KenMediumPunch = 0x45c16,
        RyuHeavyPunch = 0x45c98,
        KenHeavyPunch = 0x45ca2,
        RyuCrouchingPunch = 0x45d26,
        KenCrouchingPunch = 0x45d44,
        RyuJumpPunch = 0x45e10,
        KenJumpPunch = 0x45e2e,
        RyuShoryuken = 0x45efa,
        KenShoryuken = 0x45f04,
        RyuTatsumaki = 0x45f5a,
        KenTatsumaki = 0x45f64,
        RyuLightKick = 0x4602a,
        KenLightKick = 0x46034,
        RyuMediumKick = 0x460b8,
        KenMediumKick = 0x460d8,
        RyuHeavyKick = 0x46164,
        RyuHeavyKickLater = 0x46184,
        KenHeavyKick = 0x461a4,
        KenHeavyKickLater = 0x461c4,
        RyuCrouchingKick = 0x46250,
        KenCrouchingKick = 0x4625a,
        RyuSweep = 0x46300,
        KenSweep = 0x4630a,
        RyuJumpKickUp = 0x4638e,
        KenJumpKickUp = 0x46398,
        RyuJumpKickUpLater = 0x463ae,
        KenJumpKickUpLater = 0x463b8,
        RyuJumpKickAcross = 0x463ce,
        KenJumpKickAcross = 0x463d8,

        Geki1 = 0x46492,
        Geki2 = 0x46500,
        Geki3 = 0x4656e,
        Geki4 = 0x465dc,

        Retsu1 = 0x4664a,
        Retsu2 = 0x466b8,
        Retsu3 = 0x46726,
        Retsu4 = 0x46794,
        Retsu5 = 0x46802,
        Retsu6 = 0x46870,
        Retsu7 = 0x468de,

        Mike1 = 0x4692e,
        Mike2 = 0x4699c,
        Mike3 = 0x46a0a,
        Mike4 = 0x46a78,

        Joe1 = 0x46ae6,
        Joe2 = 0x46b54,
        Joe3 = 0x46bc2,
        Joe4 = 0x46c30,
        Joe5 = 0x46c9e,
        Joe6 = 0x46d0c,
        Joe7 = 0x46d7a,
        Joe8 = 0x46de8,

        Lee1 = 0x46e56,
        Lee2 = 0x46ec4,
        Lee3 = 0x46f32,
        Lee4 = 0x46fa0,
        Lee5 = 0x4700e,
        Lee6 = 0x4707c,
        Lee7 = 0x470ea,
        Lee8 = 0x47158,
        Lee9 = 0x471c6,

        Gen1 = 0x47234,
        Gen2 = 0x472a2,
        Gen3 = 0x47310,
        Gen4 = 0x4737e,
        Gen5 = 0x473ec,
        Gen6 = 0x4745a,
        Gen7 = 0x474c8,
        Gen8 = 0x47536,

        Birdie1 = 0x475a4,
        Birdie2 = 0x47612,
        Birdie3 = 0x47680,
        Birdie4 = 0x476ee,
        Birdie5 = 0x4775c,
        Birdie6 = 0x477ca,
        Birdie7 = 0x47838,
        Birdie8 = 0x478a6,

        Eagle1 = 0x47914,
        Eagle2 = 0x47982,
        Eagle3 = 0x479f0,
        Eagle4 = 0x47a5e,
        Eagle5 = 0x47acc,
        Eagle6 = 0x47b3a,
        Eagle7 = 0x47ba8,

        Adon1 = 0x47c16,
        Adon2 = 0x47c84,
        Adon3 = 0x47cf2,
        Adon4 = 0x47d60,
        Adon5 = 0x47dce,
        Adon6 = 0x47e3c,

        Sagat1 = 0x47eaa,
        Sagat2 = 0x47f18,
        Sagat3 = 0x47f86,
        Sagat4 = 0x47ff4,
        Sagat5 = 0x48062,
        Sagat6 = 0x480d0,
    }
}

routines! {
    /// What an effect does where it touches the fighter it is aimed at, or
    /// that fighter's attack: Geki's shuriken against each; the Hadoken
    /// against each; the Tiger Shot against a fighter; a stack of blocks of
    /// a breaking stage, each its own; and two that only end the effect.
    enum EffectRoutine {
        /// It ends the effect, as [`EffectRoutine::Ends`] does; no template
        /// names it.
        EndsUnnamed = 0x4333a,
        ShurikenHits = 0x43348,
        /// The shuriken against an attack; the smoke Geki leaves has it too.
        ShurikenStruck = 0x43396,
        HadokenHits = 0x433ba,
        HadokenStruck = 0x43490,
        Ends = 0x434d6,
        FirstBlocks = 0x434e4,
        SecondBlocks = 0x4352c,
        ThirdBlocks = 0x4357a,
        FourthBlocks = 0x435c2,
        FifthBlocks = 0x4360a,
        TigerShotHits = 0x43652,
    }
}

routines! {
    /// What a projectile does where it meets another: only the Hadoken's.
    enum MeetingRoutine {
        HadokenMeets = 0x43476,
    }
}

routines! {
    /// What an entry of a move's stream calls.
    enum StreamRoutine {
        /// The top of a jump, where a held button makes it an attack.
        RyuJumpTop = 0x452e0,
        KenJumpTop = 0x453b6,
        /// The Hadoken's projectile, with its sound.
        Hadoken = 0x4548c,
        /// An effect without a sound, which nothing in the ROM asks for.
        SilentEffect = 0x454ae,
        /// The move's sound on a miss, and on landing.
        MissSound = 0x454c6,
        LandingSound = 0x454ee,
        /// The Tatsumaki's turns: the first, and back to it.
        RyuSpin = 0x4550a,
        RyuSpinAgain = 0x45526,
        KenSpin = 0x4554a,
        KenSpinAgain = 0x45566,
        /// Turn to the other fighter.
        Turn = 0x4558a,
        /// The sound the entry names.
        Sound = 0x455de,
        /// The longer first frame of a strong crouching punch.
        LowPunch = 0x455fc,
        /// The CPU's next move.
        CpuFollowUp = 0x45630,
        /// Geki's smoke, his shurikens, and where he comes out of the smoke.
        Smoke = 0x4594c,
        Shurikens = 0x4596e,
        Teleport = 0x45a34,
        /// The body's posture.
        Rising = 0x45a7a,
        Low = 0x45a96,
        Falling = 0x45ab2,
        /// The Tiger Shot, with its sound.
        TigerShot = 0x45ace,
    }
}

routines! {
    /// What an entry of an effect's animation calls.
    enum AnimationRoutine {
        /// The ranking's name entry: the cursor, and the letter it picks.
        MoveCursor = 0x427e2,
        ChooseLetter = 0x42920,
        /// A loop: its start, and its end.
        LoopStart = 0x432c4,
        LoopNext = 0x432e0,
        /// Turn the effect upside down.
        TurnOver = 0x43306,
        /// The sound the entry names.
        PlaySound = 0x4331a,
    }
}

routines! {
    /// What an entry of the service mode's output test calls to switch its
    /// output on.
    enum OutputRoutine {
        /// Layers of the graphics on.
        GraphicsOn = 0x3b644,
        /// Bits of the coin control, and of the other control port.
        CoinControlOn = 0x3b654,
        AuxControlOn = 0x3b664,
        /// Layers of the graphics off.
        GraphicsOff = 0x3b690,
        /// The scene's sprite flipped, and a character of the heading.
        FlipSprite = 0x49284,
        FlipCharacter = 0x49290,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn each_name_has_one_address<R: Routine>() {
        for &routine in R::ALL {
            assert_eq!(R::of_address(routine.address()), Some(routine));
        }
        let mut addresses: Vec<u32> = R::ALL.iter().map(|r| r.address()).collect();
        addresses.dedup();
        assert_eq!(addresses.len(), R::ALL.len(), "in the ROM's order, once each");
        assert!(addresses.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn each_routine_has_one_address_and_back() {
        each_name_has_one_address::<AttackRoutine>();
        each_name_has_one_address::<EffectRoutine>();
        each_name_has_one_address::<MeetingRoutine>();
        each_name_has_one_address::<StreamRoutine>();
        each_name_has_one_address::<AnimationRoutine>();
        each_name_has_one_address::<OutputRoutine>();
    }

    #[test]
    fn a_record_keeps_its_bytes() {
        for address in [0, 8, 0xfd00, 0x45af0, 0x43476] {
            assert_eq!(Handler::<AttackRoutine>::of(address).address(), address);
        }
        assert_eq!(
            Handler::of(0x45af0),
            Handler::Named(AttackRoutine::RyuLightPunch)
        );
        assert_eq!(Handler::<AttackRoutine>::of(0x8), Handler::NeverCalled(8));
        assert_eq!(Handler::<EffectRoutine>::of(0x45af0).named(), None);
    }
}
