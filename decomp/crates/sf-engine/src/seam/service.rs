//! The seam for the service mode's RAM test. Its tasks' steps
//! are in [`super::places`].

use super::places::ram_errors_register;
use super::{Exit, Regs};
use crate::fighter::Bus;
use crate::scheduler::Scheduler;
use crate::service::ram_test::{self, RamErrors};

/// 0x4834e: the whole test, to the scheduler, with the service mode's first
/// task spawned.
pub fn ram_test(bus: &mut Bus, r: &mut Regs) -> Exit {
    ram_test::start(bus);
    r.ram.fill(0);
    ram_test::hand_over(&mut Scheduler::new(), bus);
    r.d[7] = ram_errors_register(RamErrors::default());
    Exit::Pc(0x3b19a)
}

/// 0x48382: a word that did not read back as it was written, which ends
/// that part's test. The register turns over after each part, so the part
/// in hand is in its lower half here, and in its upper half at the end.
pub fn ram_failed(_: &mut Bus, r: &mut Regs) -> Exit {
    r.d[7] = (r.d[7] & 0xffff_0000 | 1).rotate_left(16);
    r.d[1] = r.d[1].rotate_left(16);
    r.flags_nz(r.d[7], 32);
    Exit::Pc(r.a[3])
}
