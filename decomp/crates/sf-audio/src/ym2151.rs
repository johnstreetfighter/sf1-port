//! The YM2151 (OPM), the music's sound chip: eight channels of four sine
//! waves that move each other (FM synthesis), a slow wave for a tremolo and a
//! vibrato, a noise, and two timers.
//!
//! What it does was learned from ymfm (Aaron Giles, BSD-3-Clause:
//! `crates/sf-audio/LICENSE-ymfm`), the YM2151 of the pinned MAME 0.289, and
//! it gives the same samples: `sf-ym2151-diff` drives both with the same
//! writes. ymfm looks at a channel only after a write, or every 4,096
//! samples, to save time. That shows in two things the game never uses, which
//! here are as if it always looked: the noise fades out rather than being cut
//! short, and the keys that a timer strikes (CSM) come up in the next sample.
//!
//! The clock is 3.579545 MHz and a sample is 64 clocks. MAME runs the chip's
//! sound at 55,930 Hz, the whole number below, but its timers at the true
//! clock, so sample `n` ends at clock `n * 3579545 / 55930`. A read or write is
//! at the clock last given to [`Ym2151::at_clock`]: as in MAME, the sample it
//! falls in has been made by then, and it is heard from the next one on.

mod channel;
mod envelope;
mod lfo;
mod pitch;
mod tables;
mod timers;

use channel::Channel;
use lfo::{Lfo, Noise, Wave};
use timers::Timer;

/// The chip's clock (sf.cpp: `YM2151(config, "ymsnd", 3.579545_MHz_XTAL)`).
pub const CLOCK: u32 = 3_579_545;
/// Samples a second.
pub const RATE: u32 = CLOCK / 64;
/// Clocks the chip is busy after a write to a register.
const BUSY: i64 = 64;
/// Samples to a tick of the envelopes.
const ENVELOPE_SAMPLES: u8 = 3;
/// The channel whose last operator the noise can take the place of.
const NOISE_CHANNEL: usize = 7;

/// Where an operator's registers are: the first operator's, then the third's,
/// the second's and the fourth's.
const REGISTER_ORDER: [usize; 4] = [0, 2, 1, 3];

#[derive(Debug, Clone)]
pub struct Ym2151 {
    channels: [Channel; 8],
    lfo: Lfo,
    noise: Noise,
    noise_on: bool,
    /// The register the next data goes to.
    register: u8,

    timer_a: Timer,
    timer_b: Timer,
    /// 0 to 1023 and 0 to 255: the higher, the shorter.
    timer_a_value: u16,
    timer_b_value: u8,
    /// CSM: timer A strikes every key.
    timer_strikes: bool,
    struck: bool,

    /// The clock now, and until when the chip is busy.
    now: i64,
    busy_until: i64,
    samples: u64,
    /// Samples since the envelopes' last tick, and their ticks.
    envelope_samples: u8,
    envelope_ticks: u32,
}

impl Default for Ym2151 {
    fn default() -> Self {
        Self::new()
    }
}

impl Ym2151 {
    /// The chip after its reset.
    pub fn new() -> Self {
        Ym2151 {
            channels: std::array::from_fn(|_| Channel::new()),
            lfo: Lfo::new(),
            noise: Noise::new(),
            noise_on: false,
            register: 0,
            timer_a: Timer::default(),
            timer_b: Timer::default(),
            timer_a_value: 0,
            timer_b_value: 0,
            timer_strikes: false,
            struck: false,
            now: 0,
            busy_until: 0,
            samples: 0,
            envelope_samples: 0,
            envelope_ticks: 0,
        }
    }

    /// The reads and writes that follow are at this clock, which is in the
    /// sample last made.
    pub fn at_clock(&mut self, clock: u64) {
        self.now = clock as i64;
    }

    /// Write the address port (0) or the data port (1).
    pub fn write(&mut self, port: u8, data: u8) {
        if port & 1 == 0 {
            self.register = data;
        } else {
            self.write_register(self.register, data);
            self.busy_until = self.now + BUSY;
        }
    }

    fn write_register(&mut self, register: u8, data: u8) {
        let bit = |n: u8| data >> n & 1 != 0;
        match register {
            0x01 => self.lfo.held = bit(1),
            0x08 => {
                let channel = &mut self.channels[usize::from(data & 7)];
                for (n, operator) in (3..).zip(&mut channel.operators) {
                    operator.key = bit(n);
                }
            }
            0x0f => {
                self.noise_on = bit(7);
                self.noise.period = !data & 0x1f;
            }
            0x10 => self.timer_a_value = u16::from(data) << 2 | self.timer_a_value & 3,
            0x11 => self.timer_a_value = self.timer_a_value & !3 | u16::from(data & 3),
            0x12 => self.timer_b_value = data,
            0x14 => {
                self.timer_strikes = bit(7);
                // Timer B counts every 16th sample, whenever it is started.
                let part = (self.samples % 16) as i64;
                let (a, b) = (self.timer_a_samples(), self.timer_b_samples() - part);
                self.timer_a.control(self.now, bit(0), bit(2), bit(4), a);
                self.timer_b.control(self.now, bit(1), bit(3), bit(5), b);
            }
            0x18 => self.lfo.rate = data,
            0x19 if bit(7) => self.lfo.vibrato_depth = data & 0x7f,
            0x19 => self.lfo.tremolo_depth = data,
            0x1b => self.lfo.wave = Wave::from_register(data),
            0x20..=0x3f => self.write_channel(register, data),
            0x40.. => self.write_operator(register, data),
            // Nothing is there, or nothing that is heard.
            _ => {}
        }
    }

    fn write_channel(&mut self, register: u8, data: u8) {
        let channel = &mut self.channels[usize::from(register & 7)];
        match register & 0x38 {
            0x20 => {
                channel.right = data & 0x80 != 0;
                channel.left = data & 0x40 != 0;
                channel.feedback = data >> 3 & 7;
                channel.algorithm = data & 7;
            }
            0x28 => {
                channel.key.octave = data >> 4 & 7;
                channel.key.note = data & 15;
            }
            0x30 => channel.key.fraction = data >> 2,
            _ => {
                channel.vibrato = data >> 4 & 7;
                channel.tremolo = data & 3;
            }
        }
    }

    fn write_operator(&mut self, register: u8, data: u8) {
        let channel = &mut self.channels[usize::from(register & 7)];
        let operator = &mut channel.operators[REGISTER_ORDER[usize::from(register >> 3 & 3)]];
        let shape = &mut operator.envelope.shape;
        match register & 0xe0 {
            0x40 => {
                operator.tuning.detune = data >> 4 & 7;
                operator.tuning.multiple = data & 15;
            }
            0x60 => operator.level = data & 0x7f,
            0x80 => {
                shape.key_scaling = data >> 6;
                shape.attack = data & 0x1f;
            }
            0xa0 => {
                operator.tremolo = data & 0x80 != 0;
                shape.decay = data & 0x1f;
            }
            0xc0 => {
                operator.tuning.coarse_detune = data >> 6;
                shape.sustain = data & 0x1f;
            }
            _ => {
                shape.sustain_level = data >> 4;
                shape.release = data & 15;
            }
        }
    }

    fn timer_a_samples(&self) -> i64 {
        1024 - i64::from(self.timer_a_value)
    }

    fn timer_b_samples(&self) -> i64 {
        (256 - i64::from(self.timer_b_value)) * 16
    }

    /// Read the status port: timer A's flag (bit 0), timer B's (bit 1), and
    /// whether the chip is busy (bit 7).
    pub fn status(&self) -> u8 {
        u8::from(self.timer_a.flag_at(self.now))
            | u8::from(self.timer_b.flag_at(self.now)) << 1
            | u8::from(self.now < self.busy_until) << 7
    }

    /// The clock since which the chip has asked for an interrupt.
    pub fn interrupts_since(&self) -> Option<i64> {
        let timers = [&self.timer_a, &self.timer_b];
        timers.iter().filter_map(|t| t.interrupts_since()).min()
    }

    /// Whether the chip asks for an interrupt at a clock.
    pub fn interrupts_at(&self, clock: u64) -> bool {
        self.interrupts_since()
            .is_some_and(|since| since <= clock as i64)
    }

    /// When the running timers end.
    pub fn timer_ends(&self) -> [Option<i64>; 2] {
        [self.timer_a.end(), self.timer_b.end()]
    }

    /// Samples given so far.
    pub fn samples(&self) -> u64 {
        self.samples
    }

    /// The next sample, left and right, in 16 bits.
    pub fn sample(&mut self) -> [i32; 2] {
        self.noise.clock();
        self.lfo.clock(&self.noise);
        self.envelope_samples += 1;
        let envelopes = (self.envelope_samples == ENVELOPE_SAMPLES).then(|| {
            self.envelope_samples = 0;
            self.envelope_ticks = self.envelope_ticks.wrapping_add(1);
            self.envelope_ticks
        });
        let struck = std::mem::take(&mut self.struck);

        let mut mix = [0; 2];
        for (n, channel) in self.channels.iter_mut().enumerate() {
            channel.clock(struck, envelopes, &self.lfo);
            let noise = (self.noise_on && n == NOISE_CHANNEL).then_some(&self.noise);
            let output = channel.output(&self.lfo, noise);
            mix[0] += if channel.left { output } else { 0 };
            mix[1] += if channel.right { output } else { 0 };
        }
        self.pass_sample();
        mix.map(through_the_converter)
    }

    /// Bring the clock to the sample's end, and the timers with it.
    fn pass_sample(&mut self) {
        self.samples += 1;
        self.now = (self.samples * u64::from(CLOCK) / u64::from(RATE)) as i64;
        let (a, b) = (self.timer_a_samples(), self.timer_b_samples());
        self.struck = self.timer_a.pass(self.now, a) && self.timer_strikes;
        self.timer_b.pass(self.now, b);
    }
}

/// What the converter behind the chip (a YM3012) makes of a sample: it takes
/// ten bits and how far to shift them, so a loud one loses its lowest bits. One
/// that is too loud for it is the loudest there is, whole.
fn through_the_converter(sample: i32) -> i32 {
    if !(-0x8000..=0x7fff).contains(&sample) {
        return sample.clamp(-0x8000, 0x7fff);
    }
    let size = 32 - (sample ^ sample >> 31).leading_zeros();
    let lost = size.saturating_sub(9);
    sample >> lost << lost
}

/// A part of the chip that [`Ym2151::disturb`] can put wrong.
#[cfg(feature = "projection")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Envelope,
    Wave,
    Feedback,
    Lfo,
    Noise,
    TimerA,
    TimerB,
}

impl Ym2151 {
    /// Put one part a little wrong, once, for a test to notice.
    #[cfg(feature = "projection")]
    pub fn disturb(&mut self, part: Part) {
        for channel in &mut self.channels {
            match part {
                Part::Envelope => channel.operators[3].envelope.disturb(),
                Part::Wave => channel.disturb_wave(),
                Part::Feedback => channel.disturb_feedback(),
                _ => {}
            }
        }
        match part {
            Part::Lfo => self.lfo.disturb(),
            Part::Noise => self.noise.disturb(),
            Part::TimerA => self.timer_a.disturb(),
            Part::TimerB => self.timer_b.disturb(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reset_chip_is_silent() {
        let mut chip = Ym2151::new();
        assert!((0..10_000).all(|_| chip.sample() == [0, 0]));
    }

    #[test]
    fn the_converter_keeps_ten_bits() {
        assert_eq!(through_the_converter(511), 511);
        assert_eq!(through_the_converter(1023), 1022);
        assert_eq!(through_the_converter(-1), -1);
        assert_eq!(through_the_converter(32_767), 32_704);
        assert_eq!(through_the_converter(40_000), 32_767);
        assert_eq!(through_the_converter(-40_000), -32_768);
    }
}
