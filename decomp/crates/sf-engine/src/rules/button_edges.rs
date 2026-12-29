//! Attacks on the press, and specials on the release
//! ([`OptionalFixes::positive_edge_attacks`],
//! [`OptionalFixes::negative_edge_specials`]). The original gives a
//! button's strength when it is let go, none for a button held 255 frames,
//! and keeps a strength pressed while the fighter is hit for after it.
//! With attacks on the press the strength is given on the press, and again
//! when a stronger button joins it, and one pressed while the fighter
//! cannot act is forgotten. With specials on the release, letting go gives
//! the strength too, marked so that only a special takes it.
//!
//! [`OptionalFixes::positive_edge_attacks`]: crate::config::OptionalFixes::positive_edge_attacks
//! [`OptionalFixes::negative_edge_specials`]: crate::config::OptionalFixes::negative_edge_specials

use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::flow::state::Scene;
use crate::inputs::buttons::{ButtonLatch, LatchStep, HELD_TOO_LONG};
use crate::inputs::state::Latch;

impl Bus<'_> {
    /// One frame of the latch with `button` held (0 for none), the strength
    /// given on the press.
    pub(super) fn step_on_press(&mut self, latch: ButtonLatch, button: u8) -> LatchStep {
        let give_press = |bus: &mut Bus| {
            latch.state(bus).strongest = button;
            latch.give(bus, button);
            bus.set_release_mark(latch.player, latch.button, false);
        };
        let state = latch.state(self);
        if !state.held {
            if button == 0 {
                return LatchStep::Idle;
            }
            state.held = true;
            state.frames = 0;
            give_press(self);
            return LatchStep::Pressed;
        }
        let strongest = state.strongest;
        if button != 0 {
            if state.frames < HELD_TOO_LONG - 1 {
                state.frames += 1;
            }
            let stronger = button > strongest;
            if stronger {
                give_press(self);
            }
            return LatchStep::Held { counted: true, stronger };
        }
        if self.fixes.negative_edge_specials
            && matches!(self.game.play.scene, Scene::FIGHT | Scene::BONUS_FIGHT)
            && self.player(latch.player).strength(latch.button) == 0
            && strongest != 0
        {
            latch.give(self, strongest);
            self.set_release_mark(latch.player, latch.button, true);
        }
        *latch.state(self) = Latch::default();
        LatchStep::Released { given: true }
    }

    /// The place of a button's mark among the four, or the six of a
    /// line-up.
    fn mark(&self, id: PlayerId, button: Button) -> usize {
        2 * self.place_of(id) + button as usize
    }

    fn set_release_mark(&mut self, id: PlayerId, button: Button, released: bool) {
        let mark = self.mark(id, button);
        self.rules.release_marks[mark] = released;
    }

    /// Forget which of the player's strengths a release gave.
    pub(super) fn clear_release_marks(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            self.set_release_mark(id, button, false);
        }
    }

    /// Forget a strength that a release gave, unless it fires a special with
    /// the stick as it is held.
    pub(super) fn forget_released_strengths(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        if !self.fixes.positive_edge_attacks {
            return;
        }
        for button in Button::BOTH {
            if self.rules.release_marks[self.mark(id, button)]
                && !self.special_ready_toward(id, me, held, button)
            {
                *self.player_mut(id).strength_mut(button) = 0;
                self.set_release_mark(id, button, false);
            }
        }
    }
}
