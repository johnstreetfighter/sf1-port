//! Emptying the object table between scenes.

use crate::fighter::Bus;

/// Clear the effects and both fighters.
pub(crate) fn clear_all(bus: &mut Bus) {
    bus.game.effects.clear();
    bus.game.fighters.clear();
}
