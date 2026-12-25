//! The noise, and the slow wave (the LFO) that makes a tremolo and a vibrato.

/// The noise: a shift register clocked twice a sample, whose newest bit but
/// 17 is heard at the noise's own pace.
#[derive(Debug, Clone)]
pub(super) struct Noise {
    /// 0 to 31: how many clocks a heard bit lasts, less one.
    pub period: u8,
    register: u32,
    clocks: u8,
    /// The bit heard now.
    pub bit: bool,
}

impl Noise {
    pub fn new() -> Self {
        Noise {
            period: 31,
            register: 1,
            clocks: 0,
            bit: false,
        }
    }

    pub fn clock(&mut self) {
        for _ in 0..2 {
            self.register <<= 1;
            self.register |= (self.register >> 17 ^ self.register >> 14 ^ 1) & 1;
            if self.clocks >= self.period {
                self.clocks = 0;
                self.bit = self.register >> 17 & 1 != 0;
            } else {
                self.clocks += 1;
            }
        }
    }

    /// The register's oldest eight bits, the LFO's noise wave.
    fn byte(&self) -> u8 {
        (self.register >> 17) as u8
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb(&mut self) {
        self.register ^= 0x100;
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) enum Wave {
    #[default]
    Saw,
    Square,
    Triangle,
    Noise,
}

impl Wave {
    pub fn from_register(data: u8) -> Self {
        match data & 3 {
            0 => Wave::Saw,
            1 => Wave::Square,
            2 => Wave::Triangle,
            _ => Wave::Noise,
        }
    }
}

/// The place in the wave, in 1/2^22 of its 256 steps.
const STEP_BITS: u32 = 22;

#[derive(Debug, Clone)]
pub(super) struct Lfo {
    /// The frequency, as a register has it: a power of two and 16ths.
    pub rate: u8,
    pub wave: Wave,
    /// 0 to 127 each.
    pub tremolo_depth: u8,
    pub vibrato_depth: u8,
    /// Held at its start by the test register.
    pub held: bool,
    place: u32,
    /// The noise wave: each step is written while the one before it plays, so
    /// it stands still while it plays itself. (Held at its start, the LFO
    /// plays what was written there at the end of its last turn.)
    noise: [u8; 256],
    /// This sample's volume (0 to 253) and pitch, both by their depths.
    pub tremolo: u8,
    pub vibrato: i32,
}

impl Lfo {
    pub fn new() -> Self {
        Lfo {
            rate: 0,
            wave: Wave::default(),
            tremolo_depth: 0,
            vibrato_depth: 0,
            held: false,
            place: 0,
            noise: [0; 256],
            tremolo: 0,
            vibrato: 0,
        }
    }

    pub fn clock(&mut self, noise: &Noise) {
        let step = u32::from(16 + (self.rate & 15)) << (self.rate >> 4);
        self.place = if self.held {
            0
        } else {
            self.place.wrapping_add(step)
        };
        let step = (self.place >> STEP_BITS) as u8;
        self.noise[usize::from(step.wrapping_add(1))] = noise.byte();

        let second_half = step >= 128;
        // How far down the volume goes, and how the pitch bends.
        let (down, bend) = match self.wave {
            Wave::Saw => (!step, step as i8),
            Wave::Square if second_half => (0, i8::MIN),
            Wave::Square => (0xff, i8::MAX),
            Wave::Triangle => {
                let down = if second_half { step << 1 } else { !step << 1 };
                let bend = if step & 0x40 != 0 { down } else { !down };
                (down, bend as i8)
            }
            Wave::Noise => {
                let noise = self.noise[usize::from(step)];
                (noise, noise as i8)
            }
        };
        self.tremolo = (u16::from(down) * u16::from(self.tremolo_depth) >> 7) as u8;
        self.vibrato = i32::from(bend) * i32::from(self.vibrato_depth) >> 7;
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb(&mut self) {
        self.place ^= 0x0800_0000;
    }
}
