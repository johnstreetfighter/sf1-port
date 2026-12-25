//! The tasks the original's scheduler runs: what each slot does, and where
//! it sleeps. The scheduler itself, the vblank and the power-on are in
//! [`crate::scheduler`], which this module re-exports for the rest of the
//! engine; slot 1's task is in [`crate::flow`], slot 2's screens in
//! [`crate::display`], and the service mode's in [`crate::service`].
//!
//! A task is a state machine: each place it sleeps in is a value of its
//! enum, with what the original keeps in registers. The original's
//! addresses for those places are used here only, by the tests: to start from
//! a recording's memory ([`Scheduler::from_fixture`]) and to name a place in
//! a report ([`Scheduler::positions`]).
//!
//! Tasks of the fight (slots as the fixtures show them):
//!
//! | Slot | Task | Resume point(s) |
//! | --- | --- | --- |
//! | 0 | boot setup (0x3c0c4), round timer and screen/countdown timers (0x3f4e2) | 0x3c0ce, 0x3b634, 0x3f7ac |
//! | 1 | game flow: attract (0x3ccec..), start screen (0x3dfce), round start, fight loop (0x3e9bc..) | 0x3ccec, 0x3cd50, 0x3cd86, 0x3cda8, 0x3b588, 0x3cdb8, 0x3dfce, 0x3ea30, 0x3ea3e, 0x3eafa |
//! | 2 | screen events (0x3f7b0) | 0x3f7d6 |
//! | 3 | attract texts / challenger watch (0x3f374) | 0x3f3a2 |
//! | 7 | random state and coins (0x4813e) | 0x48270, 0x4819e, 0x481e8, 0x48212, 0x4824e, 0x48344 |
//!
//! A fixture's task positions come from each sleeping task's stack: the
//! return address past the sleep wrapper (0x3b5a8) is the resume point in
//! the task body. An occupied slot whose position is not translated is
//! refused rather than guessed.

pub use crate::cycles::power_on::{
    RESET_TO_VBLANK1_CYCLES, SERVICE_RAM_TEST_DONE_FRAME, SERVICE_RAM_TEST_END_CYCLES,
    SERVICE_RAM_TEST_FRAMES, SERVICE_RAM_TEST_TO_VBLANK_CYCLES,
};
use crate::display::screens::{self, Screen};
use crate::fighter::Bus;
use crate::flow::layout::{SCREEN_ENTRY, WATCH_ENTRY};
pub use crate::flow::timers::run_timers as round_timer;
use crate::flow::{self, watch, Flow};
use crate::inputs::random::Random;
pub(crate) use crate::scheduler::boot::reset;
use crate::scheduler::boot::{boot, Boot};
use crate::scheduler::layout::{ATTRACT_ENTRY, BOOT_ENTRY, RANDOM_ENTRY};
#[cfg(any(test, feature = "projection"))]
pub use crate::scheduler::slot_address;
pub(crate) use crate::scheduler::vblank::vblank_frame;
pub use crate::scheduler::vblank::{HeldVblank, LatchWrite, VblankRead};
pub use crate::scheduler::Scheduler;
use crate::service;
use crate::service::input::InputTest;
use crate::service::item::TestItem;
use crate::service::menu::Menu;

/// The hardware inputs vblank and the tasks read (active low except the
/// DIP switches' settings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Io {
    /// 0xc00000: coins, P1 HP / HK, P2 HP / HK.
    pub in0: u16,
    /// 0xc00002: P2 byte : P1 byte.
    pub in1: u16,
    /// 0xc00004: unmapped (`sfus_map` `nopr()` with `unmap_value_high()`,
    /// `sf-mame0289.cpp:167, 173`).
    pub unmap_c00004: u16,
    /// 0xc00006: unmapped (`sfus_map` `nopr()` with `unmap_value_high()`,
    /// `sf-mame0289.cpp:167, 174`).
    pub unmap_c00006: u16,
    /// 0xc0000c: start buttons, service.
    pub system: u16,
    /// 0xc0000e: unmapped (`sfus_map` `nopr()` with `unmap_value_high()`,
    /// `sf-mame0289.cpp:167, 178`).
    pub unmap_c0000e: u16,
    /// 0xc00008.
    pub dsw1: u16,
    /// 0xc0000a.
    pub dsw2: u16,
}

// Canonical gameplay schema: explicit tags and exhaustive fields.
crate::canonical::canonical_struct!(Io, "Io.v1", {
    in0, in1, unmap_c00004, unmap_c00006, system, unmap_c0000e, dsw1, dsw2,
});

crate::canonical::canonical_struct!(Scheduler, "Scheduler.v1", {
    tasks,
});

crate::canonical::canonical_enum!(Task, "Task.v2";
    New { entry } => 0,
    Boot(value0) => 1,
    ServiceInput(value0) => 2,
    Timer => 3,
    Flow(value0) => 4,
    ServiceMenu(value0) => 5,
    Screen(value0) => 6,
    ServiceItem(value0) => 7,
    Watch { count } => 8,
    Random(value0) => 9,
);

impl Io {
    /// No input pressed; DIP switches at the pinned baseline's defaults
    /// (sf.cpp; DSW1 0xdfff: Freeze off, Speed normal; DSW2 0xffff; unmapped
    /// ports 0xc00004, 0xc00006 and 0xc0000e at MAME's `unmap_value_high()`
    /// 0xffff).
    pub fn idle() -> Self {
        Io {
            in0: 0xffff,
            in1: 0xffff,
            unmap_c00004: 0xffff,
            unmap_c00006: 0xffff,
            system: 0xff7f,
            unmap_c0000e: 0xffff,
            dsw1: 0xdfff,
            dsw2: 0xffff,
        }
    }

    /// The port word `index`, in the order the service mode shows them in.
    pub fn port_word(&self, index: usize) -> u16 {
        match index {
            0 => self.in0,
            1 => self.in1,
            2 => self.unmap_c00004,
            3 => self.unmap_c00006,
            4 => self.dsw1,
            5 => self.dsw2,
            6 => self.system,
            7 => self.unmap_c0000e,
            _ => 0xffff,
        }
    }
}

/// What a task does when it stops running this frame.
#[derive(Clone, Copy)]
pub(crate) enum Yield {
    /// Sleep `n` frames (trap #2): ready again `n` vblanks later.
    Sleep(u8),
    /// Exit the current task (trap #3, 0x3b29a..0x3b2b2): clear the running
    /// slot's state byte (+0) through 0x3b2b8 and rescan from slot 0
    /// (0x3b19a).
    Exit,
    /// The task's work overran this frame's cycle budget before reaching
    /// trap #2: the slot stays in state 4 (running) across vblank and
    /// continues in the next frame before rescanning from slot 0.
    Overrun,
    /// An untranslated branch was reached; the slot stops (the address is
    /// already recorded on the bus).
    Halt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Task {
    /// Newly spawned slot (0x3b20a) awaiting its first entry at
    /// 0x3b1e8..0x3b1f8.
    New {
        entry: u32,
    },
    /// Slot 0's boot task (0x3c0c4..0x3c20a).
    Boot(Boot),
    /// The service mode's three slots ([`crate::service`]).
    ServiceInput(InputTest),
    /// Slot 0's round timer and screen/countdown timers (0x3f4e2 loop).
    Timer,
    Flow(Flow),
    ServiceMenu(Menu),
    /// Slot 2 (0x3f7b4 loop).
    Screen(Screen),
    ServiceItem(TestItem),
    /// Slot 3 ([`crate::flow::watch`]); `count` is what it counts or waits
    /// for across its sleeps.
    Watch {
        count: u16,
    },
    Random(Random),
}

impl Task {
    /// The task a slot's new entry starts, or `None` for an entry with no
    /// translated task, which reports itself.
    pub(crate) fn entered(slot: u8, entry: u32, bus: &mut Bus) -> Option<Task> {
        match (slot, entry) {
            (0, BOOT_ENTRY) => Some(Task::Boot(Boot::Entry)),
            (1, ATTRACT_ENTRY) => Some(Task::Flow(Flow::AttractJoin)),
            (1, 0x3dec2) => Some(Task::Flow(Flow::StartScreenEntry)),
            (2, SCREEN_ENTRY) => Some(Task::Screen(Screen::Poll)),
            (3, WATCH_ENTRY) => {
                watch::begin(bus);
                Some(Task::Watch { count: 0 })
            }
            (7, RANDOM_ENTRY) => Some(Task::Random(Random::Pass)),
            _ => {
                let task = service::entered(slot, entry);
                if task.is_none() {
                    bus.note(entry);
                }
                task
            }
        }
    }
}

impl Scheduler {
    /// The occupied slots and the original resume address each task's
    /// translation continues from (for tooling and tests).
    #[cfg(any(test, feature = "projection"))]
    pub fn positions(&self) -> Vec<(u32, u32)> {
        self.tasks
            .iter()
            .enumerate()
            .filter_map(|(k, t)| {
                let resume = match t.as_ref()? {
                    Task::New { entry } => *entry,
                    Task::Boot(Boot::Entry) => 0x3c0c4,
                    Task::Boot(Boot::Upload(0)) => 0x3c0ce,
                    Task::Boot(Boot::Upload(_)) => 0x3b634,
                    Task::Boot(Boot::UploadAgain(_)) => 0x3b612,
                    Task::Boot(Boot::SettleOverrun) => 0x3c204,
                    Task::Boot(Boot::Warning) => 0x3c210,
                    Task::Boot(Boot::WarningTyping { .. }) => 0x3bc10,
                    Task::Boot(Boot::WarningPause { .. }) => 0x3c23e,
                    Task::Boot(Boot::WarningHold) => 0x3c25a,
                    Task::Timer => 0x3f7ac,
                    Task::Flow(Flow::RoundStart) => 0x3ea3e,
                    Task::Flow(Flow::FightLoop) => 0x3eafa,
                    Task::Flow(Flow::KoStart) => 0x3eb28,
                    Task::Flow(Flow::KoSettle) => 0x3eb62,
                    Task::Flow(Flow::Victory) => 0x3ec0e,
                    Task::Flow(Flow::AwaitResult) => 0x3ec2a,
                    Task::Flow(
                        Flow::AwaitWipe
                        | Flow::AwaitAnnounce { .. }
                        | Flow::AwaitWinScreen { .. }
                        | Flow::AwaitMatchWipe { .. }
                        | Flow::AwaitCpuWinScreen
                        | Flow::AwaitCpuMatchWipe
                        | Flow::AwaitCountryScreen
                        | Flow::AwaitOpponentIntro
                        | Flow::AwaitDraw
                        | Flow::AwaitGameOverWipe
                        | Flow::ChallengerWipe,
                    ) => 0x422e0,
                    Task::Flow(Flow::ChallengerHold1) => 0x423de,
                    Task::Flow(Flow::ChallengerTyping { .. }) => 0x3bc10,
                    Task::Flow(Flow::ChallengerHold2) => 0x423f4,
                    Task::Flow(Flow::NameEntryPalette { .. }) => 0x42552,
                    Task::Flow(Flow::NameEntryLoop { .. }) => 0x42584,
                    Task::Flow(Flow::RankingMarked { .. }) => 0x4275c,
                    Task::Flow(Flow::Timing(stage, at)) => at.resume(*stage),
                    Task::Flow(Flow::Breaking(stage, at)) => at.resume(*stage),
                    Task::Flow(Flow::Ending(at)) => at.resume(),
                    Task::Flow(Flow::VersusCarryStagePalette) => 0x3eee6,
                    Task::Flow(Flow::VersusCarryCountryPalette) => 0x3eeec,
                    Task::Flow(Flow::ContinuePalette1) => 0x3f04c,
                    Task::Flow(Flow::ContinuePalette2) => 0x3f066,
                    Task::Flow(Flow::ContinueLoop) => 0x3f162,
                    Task::Flow(Flow::ContinueAccept) => 0x3f172,
                    Task::Flow(Flow::ContinueCountryPalette) => 0x3f1b2,
                    Task::Flow(Flow::ContinueStagePalette) => 0x3f1b8,
                    Task::Flow(Flow::GameOverCycle { .. }) => 0x3f204,
                    Task::Flow(Flow::GameOverDrain) => 0x3f25a,
                    Task::Flow(Flow::GameOverAwaitEvent) => 0x3f26a,
                    Task::Flow(Flow::GameOverPalette) => 0x3f32c,
                    Task::Flow(Flow::GameOverHold) => 0x3f33c,
                    Task::Flow(Flow::StageStart) => 0x3e59c,
                    Task::Flow(Flow::DemoCountryPalette) => 0x436e6,
                    Task::Flow(Flow::DemoStagePalette) => 0x43776,
                    Task::Flow(Flow::TimeOverStart) => 0x3ed26,
                    Task::Flow(Flow::TimeOverHold { .. }) => 0x3ed96,
                    Task::Flow(Flow::DoubleKoSettle) => 0x3ecca,
                    Task::Flow(Flow::DoubleKoHold { .. }) => 0x3ed00,
                    Task::Flow(Flow::Intro) => 0x3ea30,
                    Task::Flow(Flow::FightShown { .. }) => 0x3ea0e,
                    Task::Flow(Flow::AttractJoin) => 0x3ccae,
                    Task::Flow(Flow::AttractStart) => 0x3ccec,
                    Task::Flow(Flow::AttractScroll { .. }) => 0x3cd50,
                    Task::Flow(Flow::AttractTitleBlock { .. }) => 0x3cd86,
                    Task::Flow(Flow::AttractLogoHold) => 0x3cda8,
                    Task::Flow(Flow::AttractWait300 {
                        second_sleep: false,
                    }) => 0x3b588,
                    Task::Flow(Flow::AttractWait300 { second_sleep: true }) => 0x3cdb8,
                    Task::Flow(Flow::AttractRanking) => 0x42736,
                    Task::Flow(Flow::StartScreenEntry) => 0x3dec2,
                    Task::Flow(Flow::StartScreen) => 0x3dfce,
                    Task::Flow(Flow::CountrySelectArm) => 0x3e0e6,
                    Task::Flow(Flow::CountrySelectLoop { first: true }) => 0x3e110,
                    Task::Flow(Flow::CountrySelectLoop { first: false }) => 0x3e13a,
                    Task::Flow(Flow::CountrySelect4Arm) => 0x3e252,
                    Task::Flow(Flow::CountrySelect4Loop { first: true, .. }) => 0x3e27c,
                    Task::Flow(Flow::CountrySelect4Loop { first: false, .. }) => 0x3e32c,
                    Task::Screen(Screen::Wipe { .. }) => 0x3fc28,
                    Task::Screen(Screen::AnnounceCleared) => 0x3fbc2,
                    Task::Screen(Screen::AnnounceHeld) => 0x3fbf8,
                    Task::Screen(Screen::AnnounceSound { .. }) => 0x3fc48,
                    Task::Screen(Screen::SlowMotion { first: true }) => 0x3ff3c,
                    Task::Screen(Screen::SlowMotion { first: false }) => 0x3ff42,
                    Task::Screen(Screen::Poll) => 0x3f7d6,
                    Task::Screen(Screen::ResultTyping { .. }) => 0x3bc10,
                    Task::Screen(Screen::ResultHeld { .. }) => 0x3fd46,
                    Task::Screen(Screen::ResultSettle) => 0x3fee0,
                    Task::Screen(Screen::ResultTyped { .. }) => 0x3fd94,
                    Task::Screen(Screen::TallyStart) => 0x3fdf8,
                    Task::Screen(Screen::TallyTime) => 0x3fe62,
                    Task::Screen(Screen::TallyVitality) => 0x3fece,
                    Task::Screen(Screen::WinText { .. }) => 0x40104,
                    Task::Screen(Screen::WinCard { held: false }) => 0x401e6,
                    Task::Screen(Screen::WinCard { held: true }) => 0x401ec,
                    Task::Screen(Screen::WinCardCpu) => 0x4029a,
                    Task::Screen(Screen::VersusWinCard { shown: false }) => 0x400c2,
                    Task::Screen(Screen::VersusWinCard { shown: true }) => 0x400d4,
                    Task::Screen(Screen::OpponentIntro { stage: 0 }) => 0x43776,
                    Task::Screen(Screen::OpponentIntro { stage: 1 }) => 0x3fb2e,
                    Task::Screen(Screen::OpponentIntro { .. }) => 0x3fb34,
                    Task::Screen(Screen::VersusIntro { stage: 0 }) => 0x3fa46,
                    Task::Screen(Screen::VersusIntro { stage: 1 }) => 0x3fa4c,
                    Task::Screen(Screen::VersusIntro { .. }) => 0x43776,
                    Task::Screen(Screen::TravelMapSpawn { .. }) => 0x3f87c,
                    Task::Screen(Screen::TravelMapLoop) => 0x3f890,
                    Task::Screen(Screen::TravelMapEnd) => 0x3f8a0,
                    Task::Screen(Screen::CountryIntro { stage: 0, .. }) => 0x436e6,
                    Task::Screen(Screen::CountryIntro { stage: 1, .. }) => 0x3f95e,
                    Task::Screen(Screen::CountryIntro { .. }) => 0x3f964,
                    Task::Screen(Screen::DrawTyping { .. }) => 0x3bc10,
                    Task::Screen(Screen::DrawHeld) => 0x3ff0e,
                    Task::Screen(Screen::GameOverPalette { .. }) => 0x3ff82,
                    Task::Screen(Screen::GameOverHeld) => 0x3ffae,
                    Task::Watch { .. } => 0x3f3a2,
                    Task::ServiceInput(at) => at.resume(),
                    Task::ServiceMenu(at) => at.resume(),
                    Task::ServiceItem(at) => at.resume(),
                    Task::Random(Random::Pass) => 0x48270,
                    Task::Random(Random::Coins) => 0x4819e,
                    Task::Random(Random::ServiceDebounce) => 0x481e8,
                    Task::Random(Random::ServiceCooldown) => 0x48212,
                    Task::Random(Random::AttractStarted) => 0x4824e,
                    Task::Random(Random::Pulse { .. }) => 0x48344,
                };
                Some((k as u32, resume))
            })
            .collect()
    }
}

impl Task {
    pub(crate) fn run(&mut self, scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Yield {
        match self {
            Task::New { entry } => {
                bus.note(*entry);
                Yield::Halt
            }
            Task::Boot(at) => {
                let (next_task, y) = boot(scheduler, bus, io, at);
                if let Some(t) = next_task {
                    *self = t;
                }
                y
            }
            Task::ServiceInput(at) => {
                let (next, then) = service::input::step(scheduler, bus, io, *at);
                *at = next;
                then
            }
            Task::Timer => {
                round_timer(bus);
                Yield::Sleep(1)
            }
            Task::Flow(at) => flow::run(scheduler, bus, io, at),
            Task::ServiceMenu(at) => {
                let (next, then) = service::menu::step(scheduler, bus, io, *at);
                *at = next;
                then
            }
            Task::Screen(at) => screens::run(bus, io, at),
            Task::ServiceItem(at) => {
                let (next, then) = service::item::step(bus, io, *at);
                *at = next;
                then
            }
            Task::Watch { count } => watch::run(bus, io, count),
            Task::Random(at) => at.run(scheduler, bus, io),
        }
    }
}
