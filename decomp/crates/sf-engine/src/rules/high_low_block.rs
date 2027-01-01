//! The standard high and low block (`OptionalFixes::standard_high_low_block`):
//! the stick back guards high and down-back low, whichever way the fighter
//! faces; a low attack must be guarded low and a jump's high; the guard can
//! be held from a walk; Lee's, Birdie's and Adon's guards keep their standing boxes; and
//! a shuriken can be guarded.

use crate::fighter::Bus;
use crate::fighter_data::MoveTable;
use crate::fighters::layout::*;
use crate::fighters::player::PlayerId;
use crate::fighters::state::{FighterSlot, HitBox};
use crate::fighters::values::{Action, Move};
use crate::hits::attacks::Height;

/// The boxes of a fighter that stands: the inner and the outer.
type Standing = [HitBox; 2];
const LEE_STANDING: Standing = [HitBox::of([32, 8, -8, 8]), HitBox::of([-4, 44, -16, 16])];
const BIRDIE_STANDING: Standing = [HitBox::of([24, 8, 0, 8]), HitBox::of([-4, 60, -8, 16])];
const ADON_STANDING: Standing = [HitBox::of([24, 8, 0, 8]), HitBox::of([0, 48, -8, 16])];

/// The frames of their guards, and of what a guarded attack does to them.
const LEE_GUARD: u32 = 0x0f236;
const BIRDIE_GUARD: u32 = 0x1138c;
const ADON_GUARD: [u32; 2] = [0x1324c, 0x1326c];

/// The boxes a fighter's guard should have, by its table of moves.
fn guard_boxes(moves: u32) -> Option<Standing> {
    match moves {
        LEE_MOVES => Some(LEE_STANDING),
        BIRDIE_MOVES => Some(BIRDIE_STANDING),
        ADON_MOVES => Some(ADON_STANDING),
        _ => None,
    }
}

/// The same by the frame, for the frames that have smaller ones.
fn guard_frame_boxes(frame: u32) -> Option<Standing> {
    match frame {
        LEE_GUARD => Some(LEE_STANDING),
        BIRDIE_GUARD => Some(BIRDIE_STANDING),
        _ if ADON_GUARD.contains(&frame) => Some(ADON_STANDING),
        _ => None,
    }
}

impl Bus<'_> {
    /// A guard just begun keeps its fighter's standing boxes.
    pub(super) fn guard_keeps_boxes(&mut self, e: FighterSlot, moves: u32, mv: Move) {
        if self.fixes.standard_high_low_block && mv.is_guard() {
            self.set_boxes(e, guard_boxes(moves));
        }
    }

    /// So does a guard's frame just loaded.
    pub(super) fn guard_frame_keeps_boxes(&mut self, e: FighterSlot, frame: u32) {
        if self.fixes.standard_high_low_block {
            self.set_boxes(e, guard_frame_boxes(frame));
        }
    }

    fn set_boxes(&mut self, e: FighterSlot, boxes: Option<Standing>) {
        if let Some([inner, outer]) = boxes {
            let fighter = self.fighter_mut(e);
            (fighter.inner, fighter.outer) = (inner, outer);
        }
    }

    /// Whether the fighter, walking, guards: the stick held back against a
    /// standing attack, or down-back against a low one.
    pub(super) fn guards_from_walk(&self, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        let facing = usize::from(self.fighter(me).faces_left());
        let [_, back, _, down_back] = crate::fighters::commands::STICK[facing];
        let walking = self.fighter(me).is_busy() && self.fighter(me).mv.is_walk();
        self.fixes.standard_high_low_block
            && walking
            && ((held == back && self.attacked_from(other, false))
                || (held == down_back && self.attacked_from(other, true)))
    }

    /// Whether the other's attack is one to guard from, standing or low: a
    /// projectile while it flies, an attack of its height, and a jump's
    /// standing, but for the two that are low in the air.
    pub(super) fn attacked_by_height(&self, other: FighterSlot, low: bool) -> Option<bool> {
        if !self.fixes.standard_high_low_block {
            return None;
        }
        let action = self.fighter(other).action;
        Some(
            self.has_incoming_projectile(other)
                || matches!(action, Action::HIGH_ATTACK | Action::LOW_ATTACK)
                // In the air these two are low; the rest of a jump's are
                // not.
                || (action == Action::JUMP_ATTACK
                    && (!low || self.fighter(other).mv.is_rising_special())),
        )
    }

    /// Whether a guard begun from the walk with the stick to the left keeps
    /// the commands and buttons, as one with the stick to the right does.
    pub(super) fn keeps_commands_in_guard(&self) -> bool {
        self.fixes.standard_high_low_block
    }

    /// Whether the low guard stops a standing attack too.
    pub(super) fn low_guard_stops(&self, other: FighterSlot, height: Height) -> bool {
        self.fixes.standard_high_low_block
            && height == Height::High
            && self.fighter(other).mv == Move::LOW_GUARD
    }

    /// Whether the fighter guards against an attack of the CPU's: a low one
    /// or Retsu's kick only crouching, and one from a jump only standing.
    pub(super) fn guards_cpu_by_height(
        &self,
        me: FighterSlot,
        other: FighterSlot,
        guard: Option<Height>,
    ) -> Option<bool> {
        if !self.fixes.standard_high_low_block {
            return None;
        }
        let action = self.fighter(other).action;
        let low_in_air = self.fighter(me).mv.is_rising_special();
        let mine = self.fighter(me).action;
        let in_jump = mine.has(Action::RISING) && !mine.has(Action::FALLING);
        Some(if matches!(guard, None | Some(Height::Low)) {
            // Only crouching.
            action == Action::CROUCHING_GUARD || self.fighter(other).mv == Move::LOW_GUARD
        } else if in_jump && !low_in_air {
            // From a jump: only standing.
            action == Action::STANDING_GUARD || self.fighter(other).mv == Move::GUARD
        } else {
            self.is_guarding(other)
        })
    }

    /// Whether a shuriken is guarded.
    pub(super) fn guards_shuriken_too(&self, other: FighterSlot) -> bool {
        self.fixes.standard_high_low_block && self.holds_guard(other)
    }

    /// Adon's guard, as the CPU's, ends with no wait: the CPU counts its
    /// waits in the box's height that the rule has put back.
    pub(super) fn guard_ends_without_wait(&mut self, me: FighterSlot) {
        let id = self.player_of(me);
        if self.fixes.standard_high_low_block
            && id == PlayerId::Cpu
            && self.player(id).moves == MoveTable::Rom(ADON_MOVES)
            && self.fighter(me).mv == Move::GUARD
        {
            self.fighter_mut(me).inner.up = 0;
        }
    }
}
