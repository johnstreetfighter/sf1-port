//! The balanced roster (`OptionalFixes::balanced_roster`): the fighters
//! evened out with numbers only, which each fighter's typed data holds
//! (`crate::fighter_data::Balanced`), and the rules that go with them. A
//! move begins and a frame loads as his data has them. A Shoryuken can be
//! guarded, and it and a Tatsumaki hit once. A hit takes his data's damage,
//! a guarded special 1/48 of the health, the same in every country, and an
//! attack of the CPU's its data's or at most 12. With the stick to the
//! left, the guard from the walk and a walking button's special are as
//! with the stick to the right.
//!
//! Other rules ask it too. Anytime jump attacks time a jump in the air
//! with the holds his data gives its frames (`rules::jump_attacks`), and
//! true combos deal Joe's second strike the stun his data gives it
//! (`rules::true_combos`). A guarded special's chip cannot knock out
//! unless chip death is on (`rules::chip_death`).

use crate::balanced_roster::{CPU_DAMAGE_CAP, GUARDED_SPECIAL_DAMAGE};
use crate::fighter::Bus;
use crate::fighter_data::{At, FrameChange, Place, SecondStrike};
use crate::fighters::player::PlayerId;
use crate::fighters::state::{FighterSlot, HitBox};
use crate::fighters::values::{FrameFlags, Move};
use crate::routines::AttackRoutine;

impl Bus<'_> {
    /// The fighter's move `mv` begins: a Shoryuken or a Tatsumaki of his
    /// has not connected yet, and the move begins as his data has it.
    pub(super) fn balance_move_begins(&mut self, e: FighterSlot, id: PlayerId, mv: Move) {
        // Cleared with the fix off too, as sf1-decomp and the translation
        // clear it.
        let slot = self.place_of(id);
        self.rules.rising_special_connected[slot] = false;
        if !self.fixes.balanced_roster {
            return;
        }
        let Some(&start) = self.balanced(e).start(mv) else {
            return;
        };
        let fighter = self.fighter_mut(e);
        if let Some(hold) = start.hold {
            fighter.hold = hold;
        }
        if start.safe {
            fighter.flags = fighter.flags.with(FrameFlags::SAFE);
        }
        if let Some(inner) = start.inner {
            fighter.inner = HitBox::of(inner);
        }
        if let Some(outer) = start.outer {
            fighter.outer = HitBox::of(outer);
        }
    }

    /// What the fighter's data changes of his frame at `frame`.
    fn balanced_change(&self, e: FighterSlot, frame: At) -> Option<&FrameChange> {
        self.loaded(e).and_then(|l| l.place_of(frame)).and_then(|p| self.balanced(e).frame(p))
    }

    /// The fighter's frame at `frame` loads, as his data has it: Ken as
    /// fast as Ryu, a Shoryuken that can be hit on its way down, the boxes
    /// and holds; and no frame of a Shoryuken or a Tatsumaki that has
    /// connected can hit.
    pub(super) fn balance_frame(&mut self, e: FighterSlot, frame: At) {
        if !self.fixes.balanced_roster {
            return;
        }
        let slot = self.place_of(self.player_of(e));
        let connected = self.rules.rising_special_connected[slot];
        let change = self.balanced_change(e, frame).copied();
        let fighter = self.fighter_mut(e);
        if let Some(change) = change {
            if let Some(hold) = change.hold {
                (fighter.hold, fighter.hold_left) = (hold, hold);
            }
            if change.hittable {
                fighter.flags = fighter.flags.without(FrameFlags::SAFE);
            }
            for (own, new) in [
                (&mut fighter.inner, change.inner),
                (&mut fighter.outer, change.outer),
                (&mut fighter.attack, change.attack),
            ] {
                if let Some(new) = new {
                    *own = HitBox::of(new);
                }
            }
            if let Some(front) = change.body_front {
                fighter.reach.front = front;
            }
            fighter.flags = fighter.flags.with(FrameFlags(change.adds_flags));
        }
        if connected && fighter.mv.is_rising_special() {
            fighter.flags = fighter.flags.without(FrameFlags::CAN_HIT);
        }
    }

    /// The hold the frame at `frame` of the fighter's will have in the air:
    /// his data's, where a jump's time in the air takes it.
    pub(super) fn hold_in_air(&self, me: FighterSlot, frame: At) -> u8 {
        let change = self.balanced_change(me, frame);
        match change.filter(|c| self.fixes.balanced_roster && c.in_air).and_then(|c| c.hold) {
            Some(hold) => hold,
            None => self.frame_ahead(me, frame).0.hold,
        }
    }

    /// Whether the other guards a Shoryuken: he is held in his guard.
    pub(super) fn guards_a_shoryuken(&self, other: FighterSlot) -> bool {
        self.fixes.balanced_roster && self.holds_guard(other)
    }

    /// A Shoryuken or a Tatsumaki of the fighter's has connected, guarded or
    /// not: it hits no more.
    pub(super) fn rising_special_connects(&mut self, me: FighterSlot) {
        if self.fixes.balanced_roster {
            let slot = self.place_of(self.player_of(me));
            self.rules.rising_special_connected[slot] = true;
        }
    }

    /// What a hit from the damage entry at `entry` of the fighter at `me`'s
    /// takes: 1/48 of the health if guarded, or his data's, or the entry's
    /// `quarters`.
    pub(super) fn balanced_entry_damage(&self, me: FighterSlot, entry: u32, guarded: bool, quarters: u8) -> u8 {
        if !self.fixes.balanced_roster {
            return quarters;
        }
        if guarded {
            return GUARDED_SPECIAL_DAMAGE;
        }
        let index = self.damage_index(me, entry);
        index.and_then(|index| self.balanced(me).entry_damage(index)).unwrap_or(quarters)
    }

    /// What a hit of a fighter's own projectile takes (ADR-0049): 1/48 of
    /// the health if guarded, as every guarded special, or its entry's
    /// `quarters`.
    pub(super) fn balanced_own_projectile_damage(&self, guarded: bool, quarters: u8) -> u8 {
        if guarded && self.fixes.balanced_roster {
            return GUARDED_SPECIAL_DAMAGE;
        }
        quarters
    }

    /// What a hit of the CPU's attack with the behaviour `routine` takes, in
    /// the inner box or not: his data's, or the entry's `quarters` at most
    /// 12.
    pub(super) fn balanced_cpu_damage(&self, me: FighterSlot, routine: AttackRoutine, inner: bool, quarters: u8) -> u8 {
        if !self.fixes.balanced_roster {
            return quarters;
        }
        match self.balanced(me).cpu_hit(routine) {
            Some((damage, _)) if inner => damage,
            Some((_, damage)) => damage,
            None => quarters.min(CPU_DAMAGE_CAP),
        }
    }

    /// The fighter's second strike, if his frame at `at` of the move he is
    /// in is one: the stun his data gives it.
    pub(super) fn balanced_second_strike(&self, me: FighterSlot, at: Option<Place>) -> Option<&SecondStrike> {
        if !self.fixes.balanced_roster {
            return None;
        }
        self.balanced(me).second_strike_at(self.fighter(me).mv, at)
    }

    /// Whether a guarded special chips the same in every country.
    pub(super) fn chips_alike(&self) -> bool {
        self.fixes.balanced_roster
    }

    /// Whether the guard from the walk with the stick to the left keeps the
    /// commands and buttons, as the guard with the stick to the right does.
    pub(super) fn left_guard_keeps_commands(&self) -> bool {
        self.fixes.balanced_roster
    }

    /// Whether a button in the walk with the stick to the left gives its own
    /// special, as with the stick to the right. The original's gives the
    /// special fired back, if its command is done too.
    pub(super) fn left_walk_keeps_its_special(&self) -> bool {
        self.fixes.balanced_roster
    }
}
