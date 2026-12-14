//! Command normals for the bosses (spec #259; design
//! `docs/design/2026-11-20-eagle-lee-command-normals-design.md`): normals
//! that need a stick direction held with their button. Each one is authored
//! once in its fighter's slot and kept out of the move table: pointers to it
//! sit in the slot's command-normal area, right after [`ERA_HEADER_END`],
//! and the fighter code starts it by redirecting the table move (on the
//! ground) or the apex record's stream (in the air) its input would
//! otherwise start.

use super::ERA_HEADER_END;
use crate::roster::{BonusChallenger, RosterFighter, TournamentFighter};

/// The command-normal pointers a fighter that has them keeps: a ground
/// move's header takes one, an air move's streams one for each jump
/// (straight up, forward, back).
const POINTERS: usize = 6;
/// M. Bison keeps more: his Axe, his Skull Diver and its window, the light
/// and medium Crusher and Knee Press, and his SF1+ extras (BC4b, #345): the
/// light and medium Psycho Shot, Blast and Inferno and his two warps on
/// three kicks.
const BISON_POINTERS: usize = 16;
/// The area Sagat's slot keeps: as long as M. Bison's was when his BC9
/// playtest table sat there (#35), so the shared bank's bytes stay as they
/// were.
const SAGAT_POINTERS: usize = 8;

/// M. Bison's roster slot.
const BISON: RosterFighter = RosterFighter::Bonus(BonusChallenger::Bison);

/// The bytes `new_roster_slot` keeps for `fighter`'s. Sagat's slot keeps
/// an empty area as long as M. Bison's was, where his BC9 playtest table
/// once sat in Sagat's slot (#35), so the shared bank's bytes stay as they
/// were ([`SAGAT_POINTERS`]); M. Bison's own slot is only in the Local and
/// Training bank.
pub(super) const fn area_bytes(fighter: RosterFighter) -> usize {
    match fighter {
        RosterFighter::Tournament(TournamentFighter::Sagat) => SAGAT_POINTERS * 4,
        RosterFighter::Bonus(BonusChallenger::Bison) => BISON_POINTERS * 4,
        _ => POINTERS * 4,
    }
}

/// One of the bosses' command normals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandNormal {
    /// Eagle's down-forward + HP on the ground: a two-stick low thrust.
    EagleTwoStickThrust,
    /// Eagle's down + HP in a jump: a two-stick thrust driven down.
    EagleDiveThrust,
    /// Lee's forward + HK in a straight-up or back jump: a knee-up kick
    /// (no stream for the forward jump, whose HK stays his flying kick).
    LeeKneeUpKick,
    /// Lee's down + MK in a jump: a dive kick that drops steeply toward the
    /// opponent.
    LeeDiveKick,
    /// M. Bison's forward + HP on the ground: the Psycho Axe (SF1+, BC9
    /// #35).
    BisonPsychoAxe,
    /// M. Bison's punch in his Head Press's bounce: the Somersault Skull
    /// Diver (BC9 #35). Its area keeps two more pointers after its header:
    /// the window, in stream-pointer values, in which a punch follows up
    /// (the bounce on screen; [`Self::window_offset`]).
    BisonSkullDiver,
    /// M. Bison's Psycho Crusher and Double Knee Press on a light or medium
    /// button: Super Turbo times each strength apart (BC9 #35). The heavy
    /// ones are his table's.
    BisonLightCrusher,
    BisonMediumCrusher,
    BisonLightKneePress,
    BisonMediumKneePress,
    /// M. Bison's SF1+ extras on a light or medium punch (BC4b, #345): the
    /// heavy ones are his table's (moves `0x29..=0x2b`).
    BisonLightPsychoShot,
    BisonMediumPsychoShot,
    BisonLightPsychoBlast,
    BisonMediumPsychoBlast,
    BisonLightPsychoInferno,
    BisonMediumPsychoInferno,
    /// His Bison Warps on three kicks: in front of the opponent (623) and
    /// as far back as the screen allows (421). Three punches are his
    /// table's (moves `0x2c` and `0x2d`).
    BisonKickWarpForward,
    BisonKickWarpBack,
}

impl CommandNormal {
    /// The roster fighter whose slot holds it.
    pub const fn fighter(self) -> RosterFighter {
        match self {
            CommandNormal::EagleTwoStickThrust | CommandNormal::EagleDiveThrust => {
                RosterFighter::Tournament(TournamentFighter::Eagle)
            }
            CommandNormal::LeeKneeUpKick | CommandNormal::LeeDiveKick => RosterFighter::Tournament(TournamentFighter::Lee),
            CommandNormal::BisonPsychoAxe
            | CommandNormal::BisonSkullDiver
            | CommandNormal::BisonLightCrusher
            | CommandNormal::BisonMediumCrusher
            | CommandNormal::BisonLightKneePress
            | CommandNormal::BisonMediumKneePress
            | CommandNormal::BisonLightPsychoShot
            | CommandNormal::BisonMediumPsychoShot
            | CommandNormal::BisonLightPsychoBlast
            | CommandNormal::BisonMediumPsychoBlast
            | CommandNormal::BisonLightPsychoInferno
            | CommandNormal::BisonMediumPsychoInferno
            | CommandNormal::BisonKickWarpForward
            | CommandNormal::BisonKickWarpBack => BISON,
        }
    }

    /// Whether it is started in a jump (its pointers name streams, one a
    /// jump) rather than on the ground (one header).
    pub const fn airborne(self) -> bool {
        matches!(self, CommandNormal::EagleDiveThrust | CommandNormal::LeeKneeUpKick | CommandNormal::LeeDiveKick)
    }

    /// Its first pointer's index in the fighter's area.
    const fn first(self) -> u32 {
        match self {
            CommandNormal::EagleTwoStickThrust => 0,
            CommandNormal::EagleDiveThrust => 1,
            CommandNormal::LeeKneeUpKick => 0,
            CommandNormal::LeeDiveKick => 3,
            CommandNormal::BisonPsychoAxe => 0,
            CommandNormal::BisonSkullDiver => 1,
            CommandNormal::BisonLightCrusher => 4,
            CommandNormal::BisonMediumCrusher => 5,
            CommandNormal::BisonLightKneePress => 6,
            CommandNormal::BisonMediumKneePress => 7,
            CommandNormal::BisonLightPsychoShot => 8,
            CommandNormal::BisonMediumPsychoShot => 9,
            CommandNormal::BisonLightPsychoBlast => 10,
            CommandNormal::BisonMediumPsychoBlast => 11,
            CommandNormal::BisonLightPsychoInferno => 12,
            CommandNormal::BisonMediumPsychoInferno => 13,
            CommandNormal::BisonKickWarpForward => 14,
            CommandNormal::BisonKickWarpBack => 15,
        }
    }

    /// Where its header's pointer sits, from the fighter's table (a ground
    /// move's).
    pub(super) const fn offset(self) -> u32 {
        ERA_HEADER_END + self.first() * 4
    }

    /// Where the pointers of its follow-up window sit (the Skull Diver's:
    /// the first record it opens on, then the record it closes on).
    pub(super) const fn window_offset(self) -> u32 {
        ERA_HEADER_END + (self.first() + 1) * 4
    }

    /// Where the pointer to its stream for `jump` (0 straight up, 1
    /// forward, 2 back) sits, from the fighter's table (an air move's).
    pub(super) const fn jump_offset(self, jump: u32) -> u32 {
        ERA_HEADER_END + (self.first() + jump) * 4
    }
}

/// Whether `fighter`'s slot keeps a command-normal area: Eagle's, Lee's,
/// M. Bison's, and Sagat's (always empty: see [`area_bytes`]).
pub(super) const fn has_area(fighter: RosterFighter) -> bool {
    matches!(
        fighter,
        RosterFighter::Tournament(TournamentFighter::Eagle | TournamentFighter::Lee | TournamentFighter::Sagat)
            | RosterFighter::Bonus(BonusChallenger::Bison)
    )
}
