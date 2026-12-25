//! The seam for the hits: a fighter's attack against the
//! other, an effect's collisions, and the health.

use super::fighters::{fighters_at, player_at};
use super::{Exit, Regs};
use crate::fighter::Bus;

/// 0x43e82: the attack of the object at D1 against the one above it, and
/// the frame's hit function if it touches.
pub fn judge(bus: &mut Bus, r: &mut Regs) -> Exit {
    let (me, other) = fighters_at(r);
    bus.strike(me, other);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3c0b0: D0 the health of the player at A0, D7 its quarters.
pub fn health(bus: &mut Bus, r: &mut Regs) -> Exit {
    let health = bus.player(player_at(r)).health;
    r.d[0] = u32::from(health.points());
    r.set_dw(7, u16::from(health.quarters));
    Exit::Pc(r.pop_long(bus))
}
