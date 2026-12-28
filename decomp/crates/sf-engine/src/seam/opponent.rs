//! The seam for the CPU opponent: its decision each frame,
//! the end of its streams, and the tables it decides by.

use super::fighters::fighters_at;
use super::{Exit, Regs};
use crate::fighter::Bus;
use crate::fighters::Resume;

/// Where a stream goes on, at its entry in A1.
const NEXT_ENTRY: u32 = 0x42c20;

/// 0x40bd4: the CPU's frame.
pub fn decide(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.cpu_decide();
    Exit::Pc(r.pop_long(bus))
}

/// 0x45630, which the stream entry at A1 calls for the fighter at D1; the
/// other's is above it.
pub fn follow_up(bus: &mut Bus, r: &mut Regs) -> Exit {
    let (me, other) = fighters_at(r);
    let entry = crate::fighter_data::At::Rom(r.a[1]);
    let Resume::ControlAt(next) = bus.cpu_follow_up(me, other, entry) else {
        panic!("the follow-up goes on at an entry");
    };
    r.a[1] = next.address();
    Exit::Pc(NEXT_ENTRY)
}

/// 0x44860: the CPU's moves.
pub fn moves(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.set_cpu_moves();
    Exit::Pc(r.pop_long(bus))
}

/// 0x44880: the tables it decides by.
pub fn tables(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.read_opponent_tables();
    Exit::Pc(r.pop_long(bus))
}
