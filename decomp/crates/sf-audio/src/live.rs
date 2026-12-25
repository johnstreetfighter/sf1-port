//! Live sound: the music CPU run from power-on while the game is still
//! producing its sound-latch writes, for a runner that plays as it goes.
//!
//! A music-CPU handler cannot stop halfway, and its chains can run past a
//! frame boundary, so the CPU may reach a time that the writes known so far
//! do not cover. It then asks the host's [`LatchFeed`] for the next frame's
//! writes, and the feed may block until the game has stepped that frame. The
//! output is therefore the same as a batch run with every write known from
//! the start (`check::run_music_from_power_on`, which the tests compare it with), by construction.
//!
//! The library does no I/O and starts no threads: blocking, if any, is the
//! host's, inside its feed. The samples CPU needs no feed, because its
//! handler is short: the host runs [`crate::SamplesSound`] only to a little
//! before the first unknown write.
//!
//! Adapted from sf1-port's `check::LatchFeed` and `mix::GameSound` music
//! thread (see docs/provenance.md).

use crate::music::{MusicCpu, RunsOff};
use crate::timed_chip::TimedChip;
use crate::{LatchTimeline, FRAME_HZ};

/// One frame's sound-latch writes, as the game produced them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatchFrame {
    /// The game frame (the engine's frame counter after its step).
    pub frame: u32,
    /// The frame's writes in bus order: (value, the vblank handler's cycles
    /// to the write). Usually one; none while the game is frozen or in the
    /// service RAM test, two when a freeze ends.
    pub writes: Vec<(u8, u32)>,
    /// The interrupt latency assumed, cycles ([`crate::IRQ_LATENCY_CYCLES`]).
    pub latency: u32,
}

/// The host's side of the latch for a live run.
pub trait LatchFeed {
    /// Take the music chip's output generated so far: `left` and `right`
    /// (1/32768 scale) from sample index `first`. The caller clears them
    /// afterwards.
    fn flush(&mut self, first: u64, left: &mut Vec<f32>, right: &mut Vec<f32>);
    /// The next frame's writes, in frame order. The feed may block until the
    /// game has produced them. `None` ends the run's input: no more writes
    /// will arrive.
    fn next(&mut self) -> Option<LatchFrame>;
}

/// The music CPU and its YM2151 from power-on, fed frame by frame.
pub struct LiveMusic {
    cpu: MusicCpu,
    chip: TimedChip,
}

impl LiveMusic {
    /// The music program `rom` at power-on. Writes before frame `first`'s
    /// start are none; the feed supplies frames `first`, `first + 1`, ...
    /// (the engine's first step is frame 1).
    pub fn power_on(rom: Vec<u8>, first: u32, feed: Box<dyn LatchFeed>) -> Self {
        let clock = crate::ym2151::CLOCK as f64;
        let mut chip = TimedChip::new(LatchTimeline::default(), u64::MAX);
        let horizon = (first as f64 / FRAME_HZ as f64 * clock).floor() as u64;
        chip.set_feed(feed, horizon);
        let mut cpu = MusicCpu::new(rom, vec![0; 0x800]);
        cpu.power_on(&mut chip);
        LiveMusic { cpu, chip }
    }

    /// Run to chip clock `end` (the CPU stops at the top of its idle loop,
    /// at or past `end`) and hand every sample before `end` to the feed.
    pub fn run_to(&mut self, end: u64) {
        self.cpu.idle(&mut self.chip, end, u64::MAX);
        self.chip.sync(end);
        self.chip.flush();
    }

    /// The CPU's time, chip clocks.
    pub fn clock(&self) -> u64 {
        self.cpu.t
    }

    /// Where the original would have run off its program so far.
    pub fn ran_off(&self) -> Vec<RunsOff> {
        self.cpu.ran_off.iter().copied().collect()
    }
}
