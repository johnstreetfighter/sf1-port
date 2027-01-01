//! The book's digest, for the gameplay hash (ADR-0044): every fighter's
//! typed data, the ROM's and those given it, in their order. The ROM's
//! layout of a fighter is not taken: it is the ROM's, which the hash takes
//! to be the same.

use super::*;
use crate::canonical::{canonical_enum, canonical_struct, Canonical, CanonicalHasher};

canonical_struct!(FighterData, "FighterData.v9", {
    name, fighter, moves, streams, jump_attacks, landing_centre, damage, reactions, knock_outs,
    attacks, effects, templates, animations, controls, throws, command_normals, balanced,
});
canonical_struct!(Balanced, "Balanced.v1", { starts, frames, damage, cpu_hits, second_strike });
canonical_struct!(MoveStart, "MoveStart.v1", { mv, hold, safe, inner, outer });
canonical_struct!(FrameChange, "FrameChange.v1", {
    frame, inner, outer, attack, body_front, hold, adds_flags, hittable, in_air,
});
canonical_struct!(EntryDamage, "EntryDamage.v1", { entry, damage });
canonical_struct!(CpuHit, "CpuHit.v1", { routine, inner, outer });
canonical_struct!(SecondStrike, "SecondStrike.v1", { mv, after, hit, block });
canonical_struct!(Throws, "Throws.v1", { throw, thrown, back_turned });
canonical_struct!(CommandNormals, "CommandNormals.v1", { ground, air });
canonical_struct!(GroundNormal, "GroundNormal.v1", { mv, strength, header });
canonical_struct!(AirNormal, "AirNormal.v1", { button, strength, held, streams });
canonical_struct!(Held, "Held.v1", { needs, refuses });
canonical_enum!(Way, "Way.v1"; Forward => 0, Back => 1, Down => 2, Up => 3);
canonical_struct!(Controls, "Controls.v2", { commands, strengths, cancels });
canonical_struct!(Cancel, "Cancel.v1", { mv, windows });
canonical_struct!(Command, "Command.v1", { directions, button, fires, special });
canonical_enum!(Direction, "Direction.v1";
    Neutral => 1, Forward => 2, Back => 3, Down => 5, DownForward => 6, DownBack => 7, Up => 9,
    UpForward => 10, UpBack => 11,
);
canonical_enum!(Fires, "Fires.v1"; Forward => 0, Back => 1, DownForward => 2);
canonical_enum!(Button, "Button.v1"; Punch => 0, Kick => 1);
canonical_struct!(Strengths, "Strengths.v1", { standing, low, low_punches_forward, low_punches_back });
canonical_struct!(Buttons, "Buttons.v1", { punch, kick });
canonical_struct!(StrengthTable, "StrengthTable.v1", { above, from, moves });
canonical_enum!(EffectName, "EffectName.v2";
    Hadoken => 0, TigerShot => 1, SilentEffect => 2, Smoke => 3, SteepShuriken => 4,
    MiddleShuriken => 5, FlatShuriken => 6, Explosion => 7, SpentShuriken => 8, Own(number) => 9,
);
canonical_enum!(OnTarget, "OnTarget.v1";
    Rom(routine) => 0,
    Lands { hit, chip, becomes, ends_hold } => 1,
    Scores { routine, score } => 2,
);
canonical_enum!(OnAttack, "OnAttack.v1"; Rom(routine) => 0, BreaksUp(becomes) => 1);
canonical_enum!(OnProjectile, "OnProjectile.v1"; Rom(routine) => 0, BreaksUp(becomes) => 1);
canonical_enum!(OwnCall, "OwnCall.v3";
    Spawn { effect, sound } => 0,
    SpawnByStrength { effects, sound } => 1,
    Teleport { gap } => 2,
    Shift { down, sound } => 3,
    ThrowArc => 4,
    ThrowSlam => 5,
    ThrowGetUp => 6,
);
canonical_struct!(EffectTemplate, "EffectTemplate.v2", {
    sprite, frames, y_step, x_step, half_height, half_width, collides, sound, animation, on_target,
    on_attack, on_projectile,
});
canonical_struct!(EffectFrame, "EffectFrame.v1", {
    frames, attribute, y_step, x_step, half_height, half_width, code,
});
canonical_enum!(EffectEntry, "EffectEntry.v1";
    Frame(frame) => 0,
    Call { routine, parameter } => 1,
    GoTo(place) => 2,
    End => 3,
);
canonical_struct!(Animation, "Animation.v1", { entries });
canonical_struct!(Picks, "Picks.v1", { damage, streams });
canonical_struct!(Header, "Header.v1", {
    pose, state, action, mv, repeats, rows, columns, hold, flags, sounds, step, body, pose_x,
    attack, damage, stream,
});
canonical_struct!(Frame, "Frame.v1", {
    repeats, hold, code, attribute, step, rows, columns, body, flags, pose_x, attack, damage,
});
canonical_struct!(Body, "Body.v1", { reach, inner, outer, attack });
canonical_struct!(Stream, "Stream.v1", { name, entries });
canonical_enum!(StreamName, "StreamName.v3";
    Move(mv) => 0,
    JumpAttack { jump, button, strength } => 1,
    Reaction(mv) => 2,
    KnockOut(mv) => 3,
    GoesOn(order) => 4,
    Throw => 5,
    Thrown => 6,
    GroundNormal(normal) => 7,
    AirNormal { normal, jump } => 8,
);
canonical_enum!(Entry, "Entry.v2";
    Frame(frame) => 0,
    Call { routine, parameter } => 1,
    GoTo(place) => 2,
    End => 3,
    Own(call) => 4,
);
canonical_struct!(JumpAttack, "JumpAttack.v2", { picks, streams });
canonical_struct!(Damage, "Damage.v1", { points, damage, reactions, knock_outs });
canonical_struct!(Reaction, "Reaction.v1", { stream, action, sound });
canonical_enum!(TournamentFighter, "TournamentFighter.v1";
    Ryu => 0, Ken => 1, Retsu => 2, Geki => 3, Joe => 4, Mike => 5,
    Lee => 6, Gen => 7, Birdie => 8, Eagle => 9, Adon => 10, Sagat => 11,
);

impl Book {
    /// What the fight reads of the book, as one number: two books whose
    /// fighters differ in anything digest apart.
    pub(crate) fn digest(&self) -> u64 {
        let mut out = CanonicalHasher::new();
        out.tag("Book.v1");
        self.encode_fighters(&mut out);
        out.finish()
    }
}

/// The book a fight reads, shared between a machine and its snapshots, and
/// its digest, taken once where the book is made.
#[derive(Clone, Debug, Eq)]
pub struct SharedBook {
    book: std::sync::Arc<Book>,
    digest: u64,
}

impl SharedBook {
    pub fn new(book: Book) -> Self {
        SharedBook {
            digest: book.digest(),
            book: std::sync::Arc::new(book),
        }
    }

    /// What the fight reads of the book, as one number, which the gameplay
    /// hash takes.
    pub fn digest(&self) -> u64 {
        self.digest
    }
}

impl Default for SharedBook {
    fn default() -> Self {
        SharedBook::new(Book::default())
    }
}

impl std::ops::Deref for SharedBook {
    type Target = Book;
    fn deref(&self) -> &Book {
        &self.book
    }
}

/// The same book, or two whose fighters, and the ROM's layout of them, are
/// the same.
impl PartialEq for SharedBook {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.book, &other.book)
            || (self.digest == other.digest && self.book == other.book)
    }
}

impl Canonical for SharedBook {
    fn encode(&self, out: &mut CanonicalHasher) {
        out.tag("SharedBook.v1");
        self.digest.encode(out);
    }
}
