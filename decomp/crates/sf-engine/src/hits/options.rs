//! What the optional fixes change of the hits. None of it is the
//! original's but the cases with no fix on, and what they answer then is
//! the original's rule.

use super::attacks::{Height, SHORYUKEN_HIT, TATSUMAKI_HIT};
use super::projectiles::{HADOKEN_HIT, TIGER_SHOT_HIT};
use crate::balanced_roster;
use crate::routines::AttackRoutine;
use crate::display::effects::HITS_TARGET;
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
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
            Height::High => {
                guard == Move::GUARD
                    || self.fixes.standard_high_low_block && guard == Move::LOW_GUARD
            }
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
        let action = self.fighter(other).action;
        if !self.fixes.standard_high_low_block {
            return match guard {
                // The one attack without a guard, Retsu's kick, kept
                // deliberately (the fix is `fair_cpu_and_sagat_scaling`).
                None => self.fixes.fair_cpu_and_sagat_scaling && self.is_guarding(other),
                Some(Height::Low) => action == Action::CROUCHING_GUARD,
                Some(_) => action == Action::STANDING_GUARD,
            };
        }
        let low_in_air = self.fighter(me).mv.is_rising_special();
        let mine = self.fighter(me).action;
        let in_jump = mine.has(Action::RISING) && !mine.has(Action::FALLING);
        if matches!(guard, None | Some(Height::Low)) {
            // Only crouching.
            action == Action::CROUCHING_GUARD || self.fighter(other).mv == Move::LOW_GUARD
        } else if in_jump && !low_in_air {
            // From a jump: only standing.
            action == Action::STANDING_GUARD || self.fighter(other).mv == Move::GUARD
        } else {
            self.is_guarding(other)
        }
    }

    /// In either guard, by its action or its move.
    fn is_guarding(&self, fighter: FighterSlot) -> bool {
        matches!(
            self.fighter(fighter).action,
            Action::STANDING_GUARD | Action::CROUCHING_GUARD
        ) || self.fighter(fighter).mv.is_guard()
    }

    fn holds_guard(&self, fighter: FighterSlot) -> bool {
        self.fighter(fighter).action.has(Action::GUARDING) || self.fighter(fighter).mv.is_guard()
    }

    /// The original's Shoryuken cannot be guarded, kept deliberately (the
    /// fix is `balanced_roster`).
    pub(super) fn guards_shoryuken(&self, other: FighterSlot) -> bool {
        self.fixes.balanced_roster && self.holds_guard(other)
    }

    /// The original's shurikens cannot be guarded.
    pub(super) fn guards_shuriken(&self, other: FighterSlot) -> bool {
        self.fixes.standard_high_low_block && self.holds_guard(other)
    }

    // ---- the damage -----------------------------------------------------------

    /// Whether a guarded special does the same in every country, as it
    /// does between two players.
    pub(super) fn chips_are_alike(&self) -> bool {
        self.fixes.balanced_roster || self.game.play.mode == GameMode::Versus
    }

    /// The health a player's hit takes, or Sagat's Tiger Shot. The ROM's
    /// numbers, 20 for each special and 30 for the Tiger Shot out of 48, are
    /// kept deliberately (the fix is `balanced_roster`).
    pub(super) fn entry_damage(&mut self, me: FighterSlot, entry: u32, guarded: bool) -> u8 {
        let original = self.damage_entry(me, entry).damage;
        if !self.fixes.balanced_roster {
            return original;
        }
        if guarded {
            // The same everywhere, Thailand too: 1/48 of the health.
            return 1;
        }
        match entry {
            HADOKEN_HIT => 9,     // 20 in the original
            SHORYUKEN_HIT => 10,  // 20 a frame
            TATSUMAKI_HIT => 9,   // 20 a hit
            TIGER_SHOT_HIT => 10, // 30
            _ => balanced_roster::shoto_entry_damage(entry).unwrap_or(original),
        }
    }

    /// The health a fighter's own projectile takes (ADR-0049): its entry's,
    /// or guarded under `balanced_roster` 1/48, as every guarded special.
    pub(super) fn own_entry_damage(&self, quarters: u8, guarded: bool) -> u8 {
        if guarded && self.fixes.balanced_roster {
            return 1;
        }
        quarters
    }

    /// The health an attack of the CPU's takes.
    pub(super) fn cpu_damage(&mut self, me: FighterSlot, routine: AttackRoutine, entry: u32, inner: bool) -> u8 {
        let original = self.damage_entry(me, entry).damage;
        if !self.fixes.balanced_roster {
            return original;
        }
        match balanced_roster::cpu_damage(routine) {
            Some((damage, _)) if inner => damage,
            Some((_, damage)) => damage,
            None => original.min(balanced_roster::CPU_DAMAGE_CAP),
        }
    }

    /// What a guarded special takes: the original's can knock out, kept
    /// deliberately (the fix is `balanced_roster`, without `chip_death`).
    pub(super) fn chip(&self, target: PlayerId, quarters: u8) -> u8 {
        let health = self.player(target).health.points();
        if !self.fixes.balanced_roster || self.fixes.chip_death || health == 0 {
            return quarters;
        }
        (health - 1).min(quarters as u16) as u8
    }

    /// The fight slows down after a projectile's hit, whether it ends the
    /// round or not, kept deliberately. With the fix
    /// `disable_fireball_slowdown`, only after a knock-out.
    pub(super) fn slow_down(&mut self, me: FighterSlot) {
        let knocked_out = !self.has_health(self.opponent_of(me));
        if !self.fixes.disable_fireball_slowdown || knocked_out {
            self.game.play.scene.event = true;
            self.game.play.event = Event::SlowMotion;
        }
    }

    /// The balanced roster lets a Shoryuken and a Tatsumaki hit once.
    pub(super) fn special_connected(&mut self, me: FighterSlot) {
        if self.fixes.balanced_roster {
            let slot = self.place_of(self.player_of(me));
            self.fix_state.dp_connected[slot] = true;
        }
    }
}
