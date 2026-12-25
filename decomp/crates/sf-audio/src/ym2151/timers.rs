//! The two timers, whose flags raise the interrupt the music program runs in.
//!
//! The chip is stepped a sample at a time, but the program's reads and writes
//! fall between samples. So a timer's end is a clock, not a sample: its flag
//! stands from that clock on, and a reset clears it only if it was written at
//! or after it (as MAME's timers do).

/// Chip clocks in a sample: what both timers count in, B in 16 of them.
const SAMPLE: i64 = 64;

#[derive(Debug, Clone, Default)]
pub(super) struct Timer {
    /// When it ends, if it runs.
    end: Option<i64>,
    /// Whether its end raises the flag and the interrupt.
    enabled: bool,
    /// The clock the flag stands from, unless it was reset since.
    raised_at: Option<i64>,
    /// Its last end that raised the flag. The chip can have passed it in this
    /// sample already when an earlier reset comes: the flag then stands again.
    last_end: i64,
    reset_at: i64,
}

impl Timer {
    fn stands(&self) -> bool {
        self.raised_at.is_some_and(|raised| self.reset_at < raised)
    }

    pub fn flag_at(&self, clock: i64) -> bool {
        self.stands() && self.raised_at <= Some(clock)
    }

    /// The clock it raised the interrupt at, if it holds it.
    pub fn interrupts_since(&self) -> Option<i64> {
        self.raised_at.filter(|_| self.enabled && self.stands())
    }

    pub fn end(&self) -> Option<i64> {
        self.end
    }

    /// A write to its bits of the control register.
    pub fn control(&mut self, now: i64, load: bool, enable: bool, reset: bool, samples: i64) {
        if reset {
            self.reset_at = now;
            if self.last_end > now {
                self.raised_at = Some(self.last_end);
            }
        }
        self.enabled = enable;
        if !load {
            self.end = None;
        } else if self.end.is_none() {
            self.end = Some(now + samples * SAMPLE);
        }
    }

    /// The chip has reached clock `now`: if the timer has ended, it starts
    /// again from its end. True if it had.
    pub fn pass(&mut self, now: i64, samples: i64) -> bool {
        let Some(end) = self.end.filter(|&end| end <= now) else {
            return false;
        };
        if self.enabled {
            self.last_end = end;
            if !self.stands() {
                self.raised_at = Some(end);
            }
        }
        self.end = Some(end + samples * SAMPLE);
        true
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb(&mut self) {
        self.end = self.end.map(|end| end + 1);
    }
}
