//! Lee's and Eagle's command normals in the bank, copied from the
//! translation's `data_bank/command_normals.rs` and cut to theirs: each is
//! written once in its fighter's slot and kept out of his move table, and
//! its pointers sit in the slot's command-normal area, right after the
//! slot's records. The loader reads them as his typed command normals,
//! each with what starts it, as the translation's
//! `fighter/command_normals.rs` tests for it.

use super::super::{Button, Held, Move, TournamentFighter, Way};
use super::SLOT_RECORDS;

/// The pointers a slot's command-normal area keeps: a ground move's
/// header takes one, an air move's streams one for each jump (straight
/// up, forward, back).
pub(super) const POINTERS: u32 = 6;

/// The move the player handler starts for a down-forward punch at medium
/// and heavy strength.
const DOWN_FORWARD_PUNCH: Move = Move(0x1d);
/// The medium and heavy strengths.
const MEDIUM: u8 = 2;
const HEAVY: u8 = 3;

/// One of the command normals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommandNormal {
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
}

/// What starts a command normal.
pub(crate) enum Starts {
    /// A move at a strength, on the ground: it starts from the normal's
    /// header.
    Ground { mv: Move, strength: u8 },
    /// A jump attack's button at a strength, with the stick held: the
    /// jump's top loads the normal's stream for the jump.
    Air { button: Button, strength: u8, held: Held },
}

impl CommandNormal {
    pub(crate) const ALL: [CommandNormal; 4] =
        [CommandNormal::EagleTwoStickThrust, CommandNormal::EagleDiveThrust, CommandNormal::LeeKneeUpKick, CommandNormal::LeeDiveKick];

    /// Whether it is one in the air, with a stream a jump.
    pub(crate) const fn airborne(self) -> bool {
        matches!(self, CommandNormal::EagleDiveThrust | CommandNormal::LeeKneeUpKick | CommandNormal::LeeDiveKick)
    }

    /// The fighter whose slot holds it.
    pub(crate) const fn fighter(self) -> TournamentFighter {
        match self {
            CommandNormal::EagleTwoStickThrust | CommandNormal::EagleDiveThrust => TournamentFighter::Eagle,
            CommandNormal::LeeKneeUpKick | CommandNormal::LeeDiveKick => TournamentFighter::Lee,
        }
    }

    /// What starts it: Eagle's move `0x1d` at heavy strength (the medium
    /// one stays his low thrust); in a jump, Eagle's heavy punch and Lee's
    /// medium kick with down held, and Lee's heavy kick with forward held
    /// and not down.
    pub(crate) fn starts(self) -> Starts {
        let held = |needs: &[Way], refuses: &[Way]| Held { needs: needs.to_vec(), refuses: refuses.to_vec() };
        match self {
            CommandNormal::EagleTwoStickThrust => Starts::Ground { mv: DOWN_FORWARD_PUNCH, strength: HEAVY },
            CommandNormal::EagleDiveThrust => Starts::Air { button: Button::Punch, strength: HEAVY, held: held(&[Way::Down], &[]) },
            CommandNormal::LeeKneeUpKick => {
                Starts::Air { button: Button::Kick, strength: HEAVY, held: held(&[Way::Forward], &[Way::Down]) }
            }
            CommandNormal::LeeDiveKick => Starts::Air { button: Button::Kick, strength: MEDIUM, held: held(&[Way::Down], &[]) },
        }
    }

    /// Its first pointer's index in the fighter's area.
    const fn first(self) -> u32 {
        match self {
            CommandNormal::EagleTwoStickThrust => 0,
            CommandNormal::EagleDiveThrust => 1,
            CommandNormal::LeeKneeUpKick => 0,
            CommandNormal::LeeDiveKick => 3,
        }
    }

    /// Where its header's pointer sits, from the fighter's table (a ground
    /// move's).
    pub(crate) const fn offset(self) -> u32 {
        SLOT_RECORDS + self.first() * 4
    }

    /// Where the pointer to its stream for `jump` (0 straight up, 1
    /// forward, 2 back) sits, from the fighter's table (an air move's).
    pub(crate) const fn jump_offset(self, jump: u32) -> u32 {
        SLOT_RECORDS + (self.first() + jump) * 4
    }

    /// Where its pointers sit, from the fighter's table: a ground move's
    /// one, an air move's one a jump.
    pub(crate) fn pointers(self) -> Vec<u32> {
        if self.airborne() {
            (0..3).map(|jump| self.jump_offset(jump)).collect()
        } else {
            vec![self.offset()]
        }
    }
}

/// Whether `fighter`'s slot keeps a command-normal area: Eagle's and
/// Lee's.
pub(crate) const fn has_command_normals(fighter: TournamentFighter) -> bool {
    matches!(fighter, TournamentFighter::Eagle | TournamentFighter::Lee)
}
