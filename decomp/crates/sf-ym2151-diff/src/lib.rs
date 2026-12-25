//! Drives this project's YM2151 and ymfm's, the reference, with the same
//! writes at the same clocks, and compares all they give back: both outputs,
//! the status, the interrupt and the timers.

mod reference;

use reference::Opm;
use sf_audio::ym2151::{Ym2151, CLOCK, RATE};

/// A register with nothing behind it.
const NOWHERE: u8 = 0x00;

pub struct Pair {
    pub ours: Ym2151,
    reference: Opm,
    /// Write to nowhere before each sample, so that ymfm looks at its
    /// channels in all of them, as ours does.
    pub always_look: bool,
}

impl Default for Pair {
    fn default() -> Self {
        Self::new()
    }
}

impl Pair {
    pub fn new() -> Self {
        Pair {
            ours: Ym2151::new(),
            reference: Opm::new(),
            always_look: false,
        }
    }

    /// The clock the next sample starts at.
    pub fn clock(&self) -> u64 {
        self.ours.samples() * u64::from(CLOCK) / u64::from(RATE)
    }

    /// Write one port of both at a clock.
    pub fn write_port(&mut self, clock: u64, port: u8, data: u8) -> Result<(), String> {
        self.ours.at_clock(clock);
        self.reference.at_clock(clock);
        self.ours.write(port, data);
        self.reference.write(port, data);
        self.compare_state()
    }

    /// Write one register of both at a clock.
    pub fn write(&mut self, clock: u64, register: u8, data: u8) -> Result<(), String> {
        self.write_port(clock, 0, register)?;
        self.write_port(clock, 1, data)
            .map_err(|e| format!("after {register:02x} = {data:02x}: {e}"))
    }

    /// The next sample of both, if it is the same.
    pub fn sample(&mut self) -> Result<[i32; 2], String> {
        if self.always_look {
            self.write(self.clock(), NOWHERE, 0)?;
        }
        let (ours, reference) = (self.ours.sample(), self.reference.sample());
        if ours != reference {
            let n = self.ours.samples();
            return Err(format!("sample {n}: {ours:?}, and ymfm's {reference:?}"));
        }
        self.compare_state()?;
        Ok(ours)
    }

    fn compare_state(&mut self) -> Result<(), String> {
        let ours = (
            self.ours.status(),
            self.ours.interrupts_since().unwrap_or(i64::MAX),
            self.ours.timer_ends(),
        );
        let reference = (
            self.reference.status(),
            self.reference.irq_since(),
            self.reference.deadlines(),
        );
        if ours != reference {
            let n = self.ours.samples();
            return Err(format!(
                "status, interrupt and timers after sample {n}: {ours:?}, and ymfm's {reference:?}"
            ));
        }
        Ok(())
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }

    pub fn byte(&mut self) -> u8 {
        self.next() as u8
    }

    pub fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }

    pub fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}
