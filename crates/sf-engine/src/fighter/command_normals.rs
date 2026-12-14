//! The bosses' command normals in play (spec #259; design
//! `docs/design/2026-11-20-eagle-lee-command-normals-design.md`).
//!
//! A command normal's header lives in its fighter's bank slot, out of his
//! move table ([`crate::data_bank::command_normals`]). Its input is one the
//! 1987 dispatch already turns into a table move, so the move id stays and
//! only the header is swapped: Eagle's down-forward + HP is move `0x1d`
//! (shared with down-forward + MP; the strength byte `+0x34` tells them
//! apart) and starts his two-stick thrust instead of his 1987 low thrust.
//! In the air the jump attack keeps its move id (`0x20..=0x22` for a
//! punch) and loads the command normal's stream for its jump instead of
//! the apex record's: Eagle's down + HP is his dive thrust, Lee's forward
//! + HK in a straight-up or back jump his knee-up kick, his down + MK in
//! any jump his dive kick.
//!
//! They come out in SF1+ and every what-if style. Faithful 1987 never has
//! a bank, so never reaches them; Eagle's canon SFZ3 kit and the 1987 era
//! style are left out by the style check.

use super::Bus;
use crate::data_bank::command_normals::CommandNormal;
use crate::data_bank::bison::extras;
use crate::data_bank::roster_fighter_of_table;
use crate::era::EraFamily;
use crate::roster::{BonusChallenger, RosterFighter, TournamentFighter};

/// The 1987 dispatch's down-forward punch at medium and heavy strength.
const DOWN_FORWARD_PUNCH: u8 = 0x1d;
/// The 1987 dispatch's heavy punch, standing or with forward held.
const HEAVY_PUNCH: u8 = 0x10;
/// M. Bison's Head Press, in the Shoryuken's slot.
const HEAD_PRESS: u8 = 0x19;
/// M. Bison's Psycho Crusher and Double Knee Press, in the Hadoken's and
/// Tatsumaki's slots.
const CRUSHER: u8 = 0x1a;
const KNEE_PRESS: u8 = 0x1b;
/// M. Bison, at his own roster slot (BC4a, #344).
pub(super) const BISON: RosterFighter = RosterFighter::Bonus(BonusChallenger::Bison);
/// The strength byte's light value.
const LIGHT: u8 = 1;
/// The strength byte's medium and heavy values.
const MEDIUM: u8 = 2;
const HEAVY: u8 = 3;
/// The pad's down bit (`pad_directions`; forward and back are bits 0
/// and 1 once made relative to his facing).
const DOWN: u8 = 4;
/// Forward, once the pad is made relative to his facing.
const FORWARD: u8 = 1;

impl Bus<'_> {
    /// The roster fighter whose bank table the player structure `ps` runs,
    /// when it is a bank table: a bonus challenger at his own slot too
    /// (BC3a, #338).
    pub(super) fn bank_fighter(&self, ps: u32) -> Option<RosterFighter> {
        self.data_bank?;
        roster_fighter_of_table(self.rl(ps + 0x12))
    }

    /// Whether `ps` plays a style with the bosses' command normals: SF1+
    /// (an overhaul fight without a chosen style plays as SF1+) and every
    /// what-if style (CN7). Eagle's canon SFZ3 kit is not a what-if style,
    /// so it keeps Capcom's moves.
    pub(super) fn command_normal_style(&self, ps: u32) -> bool {
        matches!(self.chosen_era(ps), None | Some(EraFamily::Sf1Plus))
            || self.era_state(ps).is_some_and(|era| era.what_if_active())
    }

    /// The header move `mv` should start from instead of its table's, when
    /// its input makes a command normal.
    pub(super) fn command_normal_header(&self, ps: u32, entity: u16, mv: u8) -> Option<u32> {
        let normal = match self.bank_fighter(ps)? {
            RosterFighter::Tournament(TournamentFighter::Eagle) if mv == DOWN_FORWARD_PUNCH && self.eb(entity, 0x34) == HEAVY => {
                CommandNormal::EagleTwoStickThrust
            }
            // M. Bison's forward + HP.
            f if f == BISON
                && mv == HEAVY_PUNCH
                && self.eb(entity, 0x34) == HEAVY
                && self.relative_directions(entity, self.pad_directions(ps)) & (FORWARD | DOWN) == FORWARD =>
            {
                CommandNormal::BisonPsychoAxe
            }
            // His Head Press restarted by a punch in its bounce
            // ([`Self::try_skull_diver`]).
            f if f == BISON && mv == HEAD_PRESS && self.eb(entity, 0xa) == HEAD_PRESS => {
                CommandNormal::BisonSkullDiver
            }
            // His Crusher and Knee Press on a light or medium button.
            f if f == BISON && matches!(mv, CRUSHER | KNEE_PRESS) => {
                match (mv, self.eb(entity, 0x34)) {
                    (CRUSHER, LIGHT) => CommandNormal::BisonLightCrusher,
                    (CRUSHER, MEDIUM) => CommandNormal::BisonMediumCrusher,
                    (KNEE_PRESS, LIGHT) => CommandNormal::BisonLightKneePress,
                    (KNEE_PRESS, MEDIUM) => CommandNormal::BisonMediumKneePress,
                    _ => return None,
                }
            }
            // His SF1+ extras on a light or medium button, and his warps on
            // three kicks (BC4b, #345; [`Self::try_bison_extra`]).
            f if f == BISON && (extras::SHOT..=extras::WARP_BACK).contains(&mv) => {
                match (mv, self.eb(entity, 0x34)) {
                    (extras::SHOT, LIGHT) => CommandNormal::BisonLightPsychoShot,
                    (extras::SHOT, MEDIUM) => CommandNormal::BisonMediumPsychoShot,
                    (extras::BLAST, LIGHT) => CommandNormal::BisonLightPsychoBlast,
                    (extras::BLAST, MEDIUM) => CommandNormal::BisonMediumPsychoBlast,
                    (extras::INFERNO, LIGHT) => CommandNormal::BisonLightPsychoInferno,
                    (extras::INFERNO, MEDIUM) => CommandNormal::BisonMediumPsychoInferno,
                    (extras::WARP_FORWARD, LIGHT) => CommandNormal::BisonKickWarpForward,
                    (extras::WARP_BACK, LIGHT) => CommandNormal::BisonKickWarpBack,
                    _ => return None,
                }
            }
            _ => return None,
        };
        if !self.command_normal_style(ps) {
            return None;
        }
        self.data_bank?.command_normal_header(normal)
    }

    /// While M. Bison's Psycho Crusher torpedo flies (BC9 #35): whether it
    /// shows upside down, its spin's other half.
    pub(super) fn bison_crusher_flight(&self, entity: u16) -> Option<bool> {
        let ps = self.el(entity, 0x38);
        if self.bank_fighter(ps) != Some(BISON) || self.eb(entity, 0xa) != CRUSHER {
            return None;
        }
        // A bank without his table leaves his command normals out.
        self.data_bank?.command_normal_header(CommandNormal::BisonPsychoAxe)?;
        let grid = (self.eb(entity, 0xc), self.eb(entity, 0xd));
        (grid == crate::data_bank::bison::TORPEDO_GRID && self.is_big(entity)).then(|| self.ew(entity, 2) & 0x200 != 0)
    }

    /// Whether the frame M. Bison shows is a Crusher torpedo whose attack a
    /// hit or block has spent (its attack bit cleared), before the next
    /// record loads over it.
    pub(super) fn bison_torpedo_spent(&self, entity: u16) -> bool {
        self.eb(entity, 0xf) & 0x80 == 0 && self.bison_crusher_flight(entity).is_some()
    }

    /// A punch latched while M. Bison's Head Press is in its bounce: the
    /// Skull Diver follows (BC9 #35). True when it started.
    pub(super) fn try_skull_diver(&mut self, ps: u32, me: u16) -> bool {
        if self.eb(me, 0xa) != HEAD_PRESS
            || self.eb(me, 9) & 0x80 == 0
            || self.bank_fighter(ps) != Some(BISON)
            || !self.command_normal_style(ps)
        {
            return false;
        }
        let Some((from, to)) = self.data_bank.and_then(|bank| bank.skull_diver_window()) else { return false };
        let at = self.el(me, 0x2c);
        if at < from {
            // Before the bounce a punch is dropped: Super Turbo's early
            // punch gives the stomp alone.
            self.wb(ps, 0);
        }
        if !(from..to).contains(&at) {
            return false;
        }
        let Some(strength) = self.latched_strength(ps, 0x405b6) else { return false };
        self.set_eb(me, 0x34, strength);
        self.wb(ps, 0);
        self.start_move(me, ps, HEAD_PRESS);
        true
    }

    /// The stream a jump attack should load instead of its apex record's,
    /// when the stick held as it starts makes it a command normal: `kick`
    /// and `strength` (1 to 3) are the button, `jump` the jump (0 straight
    /// up, 1 forward, 2 back). Both jump-attack paths (the apex record and
    /// ANYTIME JUMP ATTACKS) come through here, so the toggle means the
    /// same for these as for every jump attack.
    pub(super) fn air_command_normal(&self, ps: u32, entity: u16, kick: bool, strength: u8, jump: u32) -> Option<u32> {
        let held = self.relative_directions(entity, self.pad_directions(ps));
        let down = held & DOWN != 0;
        let forward = held & FORWARD != 0;
        let normal = match self.bank_fighter(ps)?.tournament()? {
            TournamentFighter::Eagle if !kick && strength == HEAVY && down => CommandNormal::EagleDiveThrust,
            // Not in a forward jump (`jump` 1): its HK is his flying kick.
            TournamentFighter::Lee if kick && strength == HEAVY && forward && !down && jump != 1 => {
                CommandNormal::LeeKneeUpKick
            }
            TournamentFighter::Lee if kick && strength == MEDIUM && down => CommandNormal::LeeDiveKick,
            _ => return None,
        };
        if !self.command_normal_style(ps) {
            return None;
        }
        self.data_bank?.command_normal_stream(normal, jump)
    }
}
