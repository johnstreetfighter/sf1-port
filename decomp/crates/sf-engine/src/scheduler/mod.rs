//! The task scheduler, the vblank and power-on: the part of the game
//! program everything else runs under (subsystem 1 of docs/lift-plan.md).
//!
//! The program runs its game as up to 16 cooperative tasks, one in each
//! slot of the table at 0xff8006. Each vblank ([`vblank`])
//! counts the sleeping slots down and makes those that reach zero ready;
//! the scheduler ([`Scheduler::run`]) then runs the new and ready slots in
//! slot order, each until it sleeps, and scans again from slot 0 after
//! every sleep. The reset and slot 0's boot task are in [`boot`], the sound
//! queue the vblank sends from in [`sound`], and the supervisor-level
//! routines no recording reaches in [`supervisor`]. The state is in
//! [`state`].
//!
//! The engine holds a task's place as its continuation (a [`Task`]), not
//! as the registers and stack the original keeps. Those bytes are no
//! type's: [`restore`] reads a recording's, and the differential harness has
//! its own.

pub(crate) mod boot;
pub(crate) mod layout;
#[cfg(any(test, feature = "projection"))]
pub(crate) mod restore;
pub(crate) mod sound;
pub(crate) mod state;
pub(crate) mod supervisor;
pub(crate) mod vblank;

use crate::fighter::Bus;
use crate::tasks::{Io, Task, Yield};
use layout::SLOT_COUNT;
use state::{SlotRecord, SlotState};

/// One slot of the table, by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slot(pub(crate) u8);

impl Slot {
    /// The slot the scheduler last took.
    ///
    /// ROM: maincpu 0x3b2b8..0x3b2be (pass 2)
    pub(crate) fn current(bus: &Bus) -> Slot {
        Slot(bus.game.system.current_slot)
    }

    pub(crate) fn all() -> impl Iterator<Item = Slot> {
        (0..SLOT_COUNT).map(Slot)
    }

    pub(crate) fn index(self) -> usize {
        self.0 as usize
    }

    pub(crate) fn record(self, bus: &Bus) -> SlotRecord {
        bus.game.system.slots[self.index()]
    }

    pub(crate) fn record_mut<'a>(self, bus: &'a mut Bus) -> &'a mut SlotRecord {
        &mut bus.game.system.slots[self.index()]
    }

    /// Spawn (trap #0): a new task at `entry`.
    ///
    /// ROM: maincpu 0x3b20a..0x3b230 (pass 2)
    pub(crate) fn spawn(self, bus: &mut Bus, entry: u32) {
        *self.record_mut(bus) = SlotRecord {
            state: SlotState::New,
            sleep: 0,
            entry,
        };
    }

    /// Kill (trap #1), or a task's own end (trap #3): the slot emptied.
    ///
    /// ROM: maincpu 0x3b230..0x3b24e (pass 2)
    pub(crate) fn kill(self, bus: &mut Bus) {
        self.record_mut(bus).state = SlotState::Empty;
    }

    /// Sleep (trap #2): `frames` vblanks before the slot is ready again.
    /// The sleep helpers each name their count; the tasks name it
    /// directly.
    ///
    /// ROM: maincpu 0x3b24e..0x3b28c (pass 2); maincpu 0x3b51a..0x3b5aa (pass 2)
    pub(crate) fn put_to_sleep(self, bus: &mut Bus, frames: u8) {
        let slot = self.record_mut(bus);
        slot.state = SlotState::Sleeping;
        slot.sleep = frames;
    }

    /// Whether the scheduler takes the slot: new or ready.
    fn wants_to_run(self, bus: &Bus) -> bool {
        matches!(self.record(bus).state, SlotState::New | SlotState::Ready)
    }

    /// The scheduler takes the slot: it becomes the current slot, running,
    /// its sleep count 0. Returns whether it was new.
    pub(crate) fn claim(self, bus: &mut Bus) -> bool {
        bus.game.system.current_slot = self.0;
        let slot = self.record_mut(bus);
        let was = std::mem::replace(&mut slot.state, SlotState::Running);
        slot.sleep = 0;
        was == SlotState::New
    }
}

/// A slot's first byte (for tooling and tests).
#[cfg(any(test, feature = "projection"))]
pub fn slot_address(slot: u8) -> u32 {
    Slot(slot).address()
}

/// The scheduler: which task each slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scheduler {
    pub(crate) tasks: [Option<Task>; SLOT_COUNT as usize],
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    /// No tasks: the table before the reset spawns slot 0.
    pub fn new() -> Self {
        Scheduler {
            tasks: [None; SLOT_COUNT as usize],
        }
    }

    /// Spawn a task in `slot` at `entry`; the scheduler enters it when its
    /// scan reaches the slot.
    pub fn spawn(&mut self, bus: &mut Bus, slot: u8, entry: u32) {
        Slot(slot).spawn(bus, entry);
        self.tasks[slot as usize] = Some(Task::New { entry });
    }

    /// Put `task` in `slot`, asleep for `frames`, as if it had run there
    /// and slept (a direct start's flow, sf1-port's SM3).
    pub(crate) fn sleep_task(&mut self, bus: &mut Bus, slot: u8, task: Task, frames: u8) {
        Slot(slot).put_to_sleep(bus, frames);
        self.tasks[slot as usize] = Some(task);
    }

    /// Kill the task in `slot`.
    pub fn kill(&mut self, bus: &mut Bus, slot: u8) {
        Slot(slot).kill(bus);
        self.tasks[slot as usize] = None;
    }

    /// What a task's stop does to its slot. Returns whether the scheduler
    /// scans again from slot 0: after a sleep or a task's end. A task that
    /// overran the frame stays running across the vblank; one that halted
    /// at untranslated code loses its continuation.
    ///
    /// ROM: maincpu 0x3b29a..0x3b2b8 (pass 2)
    fn stop(&mut self, bus: &mut Bus, slot: Slot, y: Yield) -> bool {
        match y {
            Yield::Sleep(frames) => {
                Slot::current(bus).put_to_sleep(bus, frames);
                true
            }
            Yield::Exit => {
                Slot::current(bus).kill(bus);
                self.tasks[slot.index()] = None;
                true
            }
            Yield::Overrun => false,
            Yield::Halt => {
                self.tasks[slot.index()] = None;
                false
            }
        }
    }

    /// Run `slot`'s task to its stop; `false` if the slot has none.
    fn run_task(&mut self, bus: &mut Bus, io: &Io, slot: Slot) -> Option<Yield> {
        let mut task = self.tasks[slot.index()]?;
        let y = task.run(self, bus, io);
        self.tasks[slot.index()] = Some(task);
        Some(y)
    }

    /// The scheduler, for one frame: first the task that overran the last
    /// frame, if one is still running; then the new and ready slots in slot
    /// order, scanning again from slot 0 after every sleep, until a scan
    /// finds none (the original then waits there for the vblank).
    ///
    /// ROM: maincpu 0x3b19a..0x3b1e8 (pass 2); maincpu 0x3b1e8..0x3b20a (pass 2)
    pub fn run(&mut self, bus: &mut Bus, io: &Io) {
        let running = Slot::current(bus);
        if running.0 < SLOT_COUNT && running.record(bus).state == SlotState::Running {
            // A running slot with no task is one that halted: it reported
            // the untranslated code it reached, and the original would be
            // running that code still.
            let Some(y) = self.run_task(bus, io, running) else {
                return;
            };
            if !self.stop(bus, running, y) {
                return;
            }
        }
        'scan: loop {
            bus.game.system.vblank_done = false;
            for slot in Slot::all() {
                if !slot.wants_to_run(bus) {
                    continue;
                }
                if slot.claim(bus) {
                    // A new task enters at its slot's entry; an entry with
                    // no translated task reports itself, and the slot is
                    // left empty.
                    let entry = slot.record(bus).entry;
                    self.tasks[slot.index()] = Task::entered(slot.0, entry, bus);
                    if self.tasks[slot.index()].is_none() {
                        slot.kill(bus);
                        continue;
                    }
                }
                // A woken sleeper always has its task (every sleeping slot
                // the engine starts from or makes does); one without is
                // reported by its entry.
                let Some(y) = self.run_task(bus, io, slot) else {
                    bus.note(slot.record(bus).entry);
                    continue;
                };
                if self.stop(bus, slot, y) {
                    continue 'scan;
                }
                if matches!(y, Yield::Overrun) {
                    return;
                }
            }
            break;
        }
    }
}

/// The speed sleep: one frame, or six with the Speed switch set to slow
/// (DSW1 bit 12 low) or in the KO slow motion.
///
/// ROM: maincpu 0x3b5aa..0x3b5c8 (pass 2)
pub(crate) fn speed_sleep_frames(bus: &Bus, dsw1: u16) -> u8 {
    const SPEED_NORMAL: u16 = 0x1000;
    if dsw1 & SPEED_NORMAL != 0 && !bus.game.play.slow_motion {
        1
    } else {
        6
    }
}
