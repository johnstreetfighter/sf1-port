//! A seated fighter's health in sub-HP (sf1-port's ADR-0065): twenty to each
//! quarter of a cell, out of [`FULL_SUB_HP`]. In what the lifted engine
//! plays, sf1-port takes every blow in whole points of the 1987 game's 48
//! and then makes each point twenty, so its sub-HP is twenty to each point
//! of the health, but in one case. A guarded special that the
//! balanced roster keeps from knocking him out, with chip death off, leaves
//! him one sub-HP (`preserve_one`), where his health keeps a quarter. The
//! rules state keeps that. Some of sf1-port's controls, modes and later styles
//! deal blows finer than a point; they come with sub-HP kept as state.

use super::RulesState;
use crate::config::OptionalFixes;
use crate::fighter::{Bus, PlayerId};
use crate::read::FULL_SUB_HP;
use crate::state::GameState;

/// The sub-HP to each quarter of a cell.
pub(crate) const PER_QUARTER: u16 = 20;

/// The sub-HP `id` has left, if he is seated in a style.
pub(crate) fn of(game: &GameState, fixes: &OptionalFixes, rules: &RulesState, id: PlayerId) -> Option<u16> {
    crate::style::seated(game, fixes, id)?;
    let health = game.players[id].health.points();
    let left = if health == 1 && rules.kept_at_one_sub_hp[id.index()] { 1 } else { PER_QUARTER * health };
    debug_assert!(left <= FULL_SUB_HP);
    Some(left)
}

impl Bus<'_> {
    /// What a time over weighs `one` and `other` by. While both are seated
    /// in a style it is their sub-HP: sf1-port's judge weighs each one's
    /// sub-HP times the other's full, and both fulls are [`FULL_SUB_HP`]
    /// here, so the sub-HP alone weighs the same. Else it is their health.
    pub(super) fn time_over_health(&self, one: PlayerId, other: PlayerId) -> (u32, u32) {
        let sub_hp = |id| of(self.game, &self.fixes, self.rules, id);
        match (sub_hp(one), sub_hp(other)) {
            (Some(a), Some(b)) => (u32::from(a), u32::from(b)),
            _ => (u32::from(self.player(one).health.points()), u32::from(self.player(other).health.points())),
        }
    }

    /// A blow took `taken` quarters of `target`'s health, or was kept from
    /// knocking him out: he is kept at one sub-HP from then while a style is
    /// seated, until a blow takes his health.
    pub(super) fn sub_hp_taken(&mut self, target: PlayerId, taken: u8, kept_from_knock_out: bool) {
        let seated = crate::style::seats_styles(self.game, &self.fixes);
        let kept = &mut self.rules.kept_at_one_sub_hp[target.index()];
        if kept_from_knock_out && seated {
            *kept = true;
        } else if taken > 0 {
            *kept = false;
        }
    }
}
