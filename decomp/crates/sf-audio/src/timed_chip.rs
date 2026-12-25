//! The YM2151 as the timed music CPU drives it: chip time kept in step with
//! the CPU's, the sound latch and its interrupts read at their time, and the
//! samples generated on the way. The live player ([`crate::live`]) runs on
//! it, and so do the tests' comparisons, which also keep its writes.

use crate::{LatchTimeline, FRAME_HZ};

/// The last sample MAME has generated before a bus access at chip clock `t`.
/// Its stream update includes the current sample. A video update at the same
/// quantized CPU clock can include one more sample when the frame boundary
/// coincides with an FM sample boundary (the screen frame has then already
/// advanced in the write tap, even though the tapped time is just before the
/// nominal frame time).
pub(crate) fn mame_current_sample(t: u64) -> u64 {
    let (clock, rate, frames) = (
        crate::ym2151::CLOCK as u64,
        crate::ym2151::RATE as u64,
        FRAME_HZ as u64,
    );
    let current = t * rate / clock;
    let frame = (t * frames).div_ceil(clock);
    if frame * clock / frames == t {
        current.max(frame * rate / frames)
    } else {
        current
    }
}

/// What the reference comparisons keep of a run.
#[cfg(feature = "projection")]
#[derive(Default)]
pub(crate) struct ChipLog {
    pub(crate) writes: Vec<crate::check::OpmWrite>,
    /// (left + right) / 2 per sample.
    pub(crate) mix: Vec<f32>,
}

/// The chip and the 68000-side inputs as the timed music CPU sees them.
pub(crate) struct TimedChip {
    pub(crate) chip: crate::ym2151::Ym2151,
    /// Left output per sample (1/32768 scale).
    pub(crate) out: Vec<f32>,
    /// Right output per sample (1/32768 scale), kept only for the live
    /// player ([`crate::live`]), which plays both channels.
    pub(crate) right: Vec<f32>,
    /// What the reference comparisons keep of the run.
    #[cfg(feature = "projection")]
    pub(crate) log: Option<ChipLog>,
    pub(crate) latch: LatchTimeline,
    pub(crate) nmis: Vec<u64>,
    nmi_next: usize,
    #[cfg(feature = "projection")]
    addr: u8,
    end_sample: u64,
    /// Every NMI before this clock is in `nmis` and every write before it
    /// in `latch` (`u64::MAX` for the batch runs, which know them all);
    /// `feed` supplies the later ones (the live player).
    horizon: u64,
    feed: Option<Box<dyn crate::live::LatchFeed>>,
}

impl TimedChip {
    /// A chip at power-on whose CPU takes an NMI at `floor(t × clock)` for
    /// every write of `latch`; samples are generated up to `end_sample`.
    pub(crate) fn new(latch: LatchTimeline, end_sample: u64) -> Self {
        let clock = crate::ym2151::CLOCK as f64;
        let nmis: Vec<u64> = latch
            .clone()
            .into_events()
            .iter()
            .map(|e| (e.0 * clock).floor() as u64)
            .collect();
        let capacity = if end_sample == u64::MAX {
            0
        } else {
            end_sample as usize
        };
        TimedChip {
            chip: crate::ym2151::Ym2151::new(),
            out: Vec::with_capacity(capacity),
            right: Vec::new(),
            #[cfg(feature = "projection")]
            log: None,
            latch,
            nmis,
            nmi_next: 0,
            #[cfg(feature = "projection")]
            addr: 0,
            end_sample,
            horizon: u64::MAX,
            feed: None,
        }
    }

    /// The chip, keeping its writes and the mono mix.
    #[cfg(feature = "projection")]
    pub(crate) fn keeping_log(mut self) -> Self {
        self.log = Some(ChipLog::default());
        self
    }

    /// Writes before clock `horizon` are known; `feed` supplies the rest,
    /// and the chip keeps its right channel for it.
    pub(crate) fn set_feed(&mut self, feed: Box<dyn crate::live::LatchFeed>, horizon: u64) {
        self.feed = Some(feed);
        self.horizon = horizon;
    }

    /// Hand the samples generated so far to the feed.
    pub(crate) fn flush(&mut self) {
        if let Some(feed) = self.feed.as_mut() {
            let first = self.chip.samples() - self.out.len() as u64;
            feed.flush(first, &mut self.out, &mut self.right);
            self.out.clear();
            self.right.clear();
            self.out.shrink_to(1 << 16);
            self.right.shrink_to(1 << 16);
        }
    }

    /// Make every latch write before clock `t` known, asking the feed for
    /// the next frame's writes as often as needed. The CPU is at `t`, so
    /// every sample before it is final and is handed over first. Without a
    /// feed every write is known already.
    fn ensure_known(&mut self, t: u64) {
        while t >= self.horizon {
            self.sync(t);
            self.flush();
            let clock = crate::ym2151::CLOCK as f64;
            match self.feed.as_mut().and_then(|f| f.next()) {
                Some(frame) => {
                    // What the CPU has passed is never needed again.
                    self.latch.forget_read();
                    self.nmis.drain(..self.nmi_next);
                    self.nmi_next = 0;
                    for &(value, cycles) in &frame.writes {
                        let wt = crate::latch_write_time(frame.frame, cycles, frame.latency);
                        self.latch
                            .push_frame(frame.frame, value, cycles, frame.latency);
                        self.nmis.push((wt * clock).floor() as u64);
                    }
                    // The next frame's writes lie at or after its start.
                    self.horizon =
                        ((frame.frame + 1) as f64 / FRAME_HZ as f64 * clock).floor() as u64;
                }
                None => {
                    self.feed = None;
                    self.horizon = u64::MAX;
                }
            }
        }
    }
}

impl TimedChip {
    /// Update the stream through MAME's current sample before an access at
    /// chip clock `t`; the access then affects the following sample.
    pub(crate) fn sync(&mut self, t: u64) {
        let current = mame_current_sample(t);
        while self.chip.samples() < self.end_sample && self.chip.samples() <= current {
            self.push_sample();
        }
    }

    pub(crate) fn push_sample(&mut self) {
        let [l, r] = self.chip.sample();
        self.out.push(l as f32 / 32768.0);
        if self.feed.is_some() {
            self.right.push(r as f32 / 32768.0);
        }
        #[cfg(feature = "projection")]
        if let Some(log) = &mut self.log {
            log.mix.push((l + r) as f32 / 65536.0);
        }
    }
}

impl crate::music::MusicBus for TimedChip {
    fn status(&mut self, t: u64) -> u8 {
        self.sync(t);
        self.chip.at_clock(t);
        self.chip.status()
    }
    fn write(&mut self, t: u64, port: u8, data: u8) {
        self.sync(t);
        self.chip.at_clock(t);
        self.chip.write(port, data);
        #[cfg(feature = "projection")]
        if port == 0 {
            self.addr = data;
        }
        #[cfg(feature = "projection")]
        if let Some(log) = self.log.as_mut().filter(|_| port != 0) {
            log.writes.push(crate::check::OpmWrite {
                sample: self.chip.samples(),
                reg: self.addr,
                data,
                clock: t,
            });
        }
    }
    fn latch(&mut self, t: u64) -> u8 {
        self.ensure_known(t);
        self.latch.read_at(t as f64 / crate::ym2151::CLOCK as f64)
    }

    fn take_nmi(&mut self, t: u64) -> Option<u64> {
        self.ensure_known(t);
        let n = *self.nmis.get(self.nmi_next)?;
        if n <= t {
            self.nmi_next += 1;
            Some(n)
        } else {
            None
        }
    }
}

impl crate::music::Timers for TimedChip {
    fn sync(&mut self, t: u64) {
        TimedChip::sync(self, t);
    }
    fn irq_at(&mut self, t: u64) -> bool {
        self.chip.interrupts_at(t)
    }
}
