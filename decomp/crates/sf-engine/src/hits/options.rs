//! What the hits ask of the rules: whether a fighter guards a player's
//! attack or the CPU's, whether a guarded special does the same in every
//! country, the health a hit takes, and whether the fight slows. With no
//! rule on, each answer is the original's. The helpers the rules share are
//! here too: whether a fighter is guarding or held in his guard, and
//! whether his projectile is on its way.

use super::attacks::Height;
use crate::routines::AttackRoutine;
use crate::display::effects::HITS_TARGET;
use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move};
use crate::flow::state::{Event, GameMode};

impl Bus<'_> {
    pub(crate) fn has_incoming_projectile(&self, attacker: FighterSlot) -> bool {
        let owner = self.player_of(attacker);
        let mut slots = self.game.effects.slots.iter();
        slots.any(|e| e.in_use() && e.collides & HITS_TARGET != 0 && e.owner == Some(owner))
    }

    // ---- the guard ----------------------------------------------------------

    /// Whether the fighter guards against a player's attack.
    ///
    /// Kept deliberately (the fix is `standard_high_low_block`): the low
    /// guard stops only low attacks, though it begins against a jump's too.
    pub(super) fn guards(&self, other: FighterSlot, height: Height) -> bool {
        let guard = self.fighter(other).mv;
        match height {
            Height::High => guard == Move::GUARD || self.rules_guard_stops(other, height),
            Height::Jumping => guard == Move::GUARD,
            Height::Low => guard == Move::LOW_GUARD,
        }
    }

    /// Whether the fighter guards against an attack of the CPU's.
    pub(super) fn guards_against_cpu(
        &self,
        me: FighterSlot,
        other: FighterSlot,
        guard: Option<Height>,
    ) -> bool {
        if let Some(guards) = self.rules_guards_against_cpu(me, other, guard) {
            return guards;
        }
        let action = self.fighter(other).action;
        match guard {
            // The one attack without a guard, Retsu's kick, kept
            // deliberately (the fix is `fair_cpu_and_sagat_scaling`).
            None => self.rules_guards_unguarded(other),
            Some(Height::Low) => action == Action::CROUCHING_GUARD,
            Some(_) => action == Action::STANDING_GUARD,
        }
    }

    /// In either guard, by its action or its move.
    pub(crate) fn is_guarding(&self, fighter: FighterSlot) -> bool {
        matches!(
            self.fighter(fighter).action,
            Action::STANDING_GUARD | Action::CROUCHING_GUARD
        ) || self.fighter(fighter).mv.is_guard()
    }

    pub(crate) fn holds_guard(&self, fighter: FighterSlot) -> bool {
        self.fighter(fighter).action.has(Action::GUARDING) || self.fighter(fighter).mv.is_guard()
    }

    // ---- the damage -----------------------------------------------------------

    /// Whether a guarded special does the same in every country, as it
    /// does between two players.
    pub(super) fn chips_are_alike(&self) -> bool {
        self.rules_chips_alike() || self.game.play.mode == GameMode::Versus
    }

    /// The health a player's hit takes, or Sagat's Tiger Shot. The ROM's
    /// numbers, 20 for each special and 30 for the Tiger Shot out of 48, are
    /// kept deliberately (the fix is `balanced_roster`).
    pub(super) fn entry_damage(&mut self, me: FighterSlot, entry: u32, guarded: bool) -> u8 {
        let original = self.damage_entry(me, entry).damage;
        self.rules_entry_damage(me, entry, guarded, original)
    }

    /// The health an attack of the CPU's takes.
    pub(super) fn cpu_damage(&mut self, me: FighterSlot, routine: AttackRoutine, entry: u32, inner: bool) -> u8 {
        let original = self.damage_entry(me, entry).damage;
        self.rules_cpu_damage(me, routine, inner, original)
    }

    /// The fight slows down after a projectile's hit, whether it ends the
    /// round or not, kept deliberately. With the fix
    /// `disable_fireball_slowdown`, only after a knock-out.
    pub(super) fn slow_down(&mut self, me: FighterSlot) {
        if self.rules_fight_slows(me) {
            self.game.play.scene.event = true;
            self.game.play.event = Event::SlowMotion;
        }
    }
}
