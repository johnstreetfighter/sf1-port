//! A channel: four operators, each a sine wave with an envelope, wired
//! together by an algorithm.

use super::envelope::{Envelope, SILENT};
use super::lfo::{Lfo, Noise};
use super::pitch::{Key, Tuning};
use super::tables::{POWERS, SINE};

/// A wave's length, in the parts its phase counts and the parts it is heard
/// in.
const PHASE_BITS: u32 = 20;
const WAVE_BITS: u32 = 10;

#[derive(Debug, Clone)]
pub(super) struct Operator {
    pub tuning: Tuning,
    pub envelope: Envelope,
    /// 0 to 127: how far down it always is, in 3/4 dB.
    pub level: u8,
    /// Whether the LFO's tremolo moves it.
    pub tremolo: bool,
    /// The key as the registers have it, and as the operator last saw it: it
    /// looks once a sample.
    pub key: bool,
    pressed: bool,
    /// Its place in the wave, in 1/2^20.
    phase: u32,
}

impl Operator {
    fn new() -> Self {
        Operator {
            tuning: Tuning::default(),
            envelope: Envelope::new(),
            level: 0,
            tremolo: false,
            key: false,
            pressed: false,
            phase: 0,
        }
    }

    fn look_at_key(&mut self, struck: bool, pitch: u8) {
        let key = self.key || struck;
        if key == self.pressed {
            return;
        }
        self.pressed = key;
        if !key {
            self.envelope.release();
        } else if self.envelope.press(pitch) {
            self.phase = 0;
        }
    }

    /// How far down it is now, in 3/32 dB.
    fn attenuation(&self, tremolo: u16) -> u16 {
        let tremolo = if self.tremolo { tremolo } else { 0 };
        (self.envelope.attenuation() + tremolo + u16::from(self.level) * 8).min(SILENT)
    }

    /// The wave now (14 bits, signed), moved along by `modulation`.
    fn wave(&self, modulation: i32, tremolo: u16) -> i32 {
        let place = (self.phase >> (PHASE_BITS - WAVE_BITS)) as i32 + modulation;
        // Each quarter is the first one, forward or back.
        let quarter = if place & 0x100 != 0 { !place } else { place };
        let down = SINE[(quarter & 0xff) as usize] + self.attenuation(tremolo) * 4;
        let height = (i32::from(POWERS[usize::from(down & 0xff)]) + 1024) * 4 >> (down >> 8);
        if place & 0x200 != 0 {
            -height
        } else {
            height
        }
    }

    /// The noise in the wave's place, at half its height.
    fn noise(&self, noise: &Noise, tremolo: u16) -> i32 {
        let height = i32::from(SILENT - self.attenuation(tremolo)) * 2;
        if noise.bit {
            -height
        } else {
            height
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Channel {
    /// In the order they play, which is not their registers' order.
    pub operators: [Operator; 4],
    pub key: Key,
    /// 0 to 7: how the operators are wired.
    pub algorithm: u8,
    /// 0 to 7: how much the first operator moves its own wave.
    pub feedback: u8,
    pub left: bool,
    pub right: bool,
    /// 0 to 3 and 0 to 7: how much the LFO moves it.
    pub tremolo: u8,
    pub vibrato: u8,
    /// The first operator's last two waves, the newest first.
    fed_back: [i32; 2],
}

impl Channel {
    pub fn new() -> Self {
        Channel {
            operators: std::array::from_fn(|_| Operator::new()),
            key: Key::default(),
            algorithm: 0,
            feedback: 0,
            left: true,
            right: true,
            tremolo: 0,
            vibrato: 0,
            fed_back: [0; 2],
        }
    }

    /// Move everything on by a sample. `struck` presses all four keys for this
    /// sample alone; `envelopes` is the count of the envelopes' clock, when it
    /// ticks.
    pub fn clock(&mut self, struck: bool, envelopes: Option<u32>, lfo: &Lfo) {
        // From 5 cents either way, about doubling, to 700.
        let bend = match self.vibrato {
            0 => 0,
            amount @ 1..=5 => lfo.vibrato >> (6 - amount),
            amount => lfo.vibrato << (amount - 5),
        };
        let pitch = self.key.pitch();
        for operator in &mut self.operators {
            operator.look_at_key(struck, pitch);
            if let Some(tick) = envelopes {
                operator.envelope.tick(tick, pitch);
            }
            let step = operator.tuning.step(self.key, bend);
            operator.phase = operator.phase.wrapping_add(step);
        }
    }

    /// This sample of the channel. The last operator plays the noise if there
    /// is one.
    pub fn output(&mut self, lfo: &Lfo, noise: Option<&Noise>) -> i32 {
        let tremolo = match self.tremolo {
            0 => 0,
            amount => u16::from(lfo.tremolo) << (amount - 1),
        };
        let [one, two, three, four] = &self.operators;
        let own = match self.feedback {
            0 => 0,
            amount => (self.fed_back[0] + self.fed_back[1]) >> (10 - amount),
        };
        // A wave moves the next one by half its height.
        let wave = |operator: &Operator, by: i32| operator.wave(by >> 1, tremolo);

        let a = one.wave(own, tremolo);
        self.fed_back = [a, self.fed_back[0]];
        let b = wave(
            two,
            if matches!(self.algorithm, 0 | 3..=6) {
                a
            } else {
                0
            },
        );
        let c = wave(
            three,
            match self.algorithm {
                0 | 2 => b,
                1 => a + b,
                5 => a,
                _ => 0,
            },
        );
        let d = match noise {
            Some(noise) => four.noise(noise, tremolo),
            None => wave(
                four,
                match self.algorithm {
                    0 | 1 | 4 => c,
                    2 => a + c,
                    3 => b + c,
                    5 => a,
                    _ => 0,
                },
            ),
        };
        // What is heard: the operators that move no other.
        match self.algorithm {
            0..=3 => d,
            4 => b + d,
            5 | 6 => b + c + d,
            _ => a + b + c + d,
        }
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb_wave(&mut self) {
        self.operators[3].phase ^= 1 << (PHASE_BITS - 2);
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb_feedback(&mut self) {
        self.fed_back[0] ^= 0x400;
    }
}
