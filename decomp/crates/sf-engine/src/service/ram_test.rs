//! The RAM test, which runs before the scheduler does. It fills the work
//! RAM and then the text layer with two patterns, and reads them back. The
//! engine's RAM never fails, so all it leaves is the time it takes and the
//! memory cleared.

use super::ALL_LAYERS;
use crate::cycles::power_on::SERVICE_RAM_TEST_TO_VBLANK_CYCLES;
use crate::display::{clear_text_layer, gfx_off};
use crate::fighter::Bus;
use crate::scheduler::layout::SERVICE_ENTRY;
use crate::scheduler::state::Mode;
use crate::scheduler::vblank::{vblank_frame, VblankFrame};
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The memory that failed the test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RamErrors {
    pub(crate) work: bool,
    pub(crate) text: bool,
}

crate::canonical::canonical_struct!(RamErrors, "RamErrors.v1", { work, text });

/// Start the test, in the reset's frame. The interrupts stay off until its
/// end.
///
/// ROM: maincpu 0x3b02a..0x3b030 (pass 2); maincpu 0x4834e..0x483ba (pass 2)
pub(crate) fn start(bus: &mut Bus) {
    gfx_off(bus, ALL_LAYERS);
}

/// The frame the test ends in: the held vblank, then the scheduler with
/// the service mode's first task.
pub(crate) fn finish(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> VblankFrame {
    hand_over(scheduler, bus);
    let mut frame = vblank_frame(bus, io, None);
    if let Some(l) = frame.latches.first_mut() {
        l.cycles += SERVICE_RAM_TEST_TO_VBLANK_CYCLES;
    }
    if frame.held.is_none() {
        scheduler.run(bus, io);
    }
    frame
}

/// Clear what the test has filled, and start the service mode.
///
/// ROM: maincpu 0x483ba..0x483f8 (pass 2)
pub(crate) fn hand_over(scheduler: &mut Scheduler, bus: &mut Bus) {
    bus.clear_work_ram();
    bus.clear_objects();
    clear_text_layer(bus);
    bus.game.system.mode = Mode::Service;
    scheduler.spawn(bus, 0, SERVICE_ENTRY);
}
