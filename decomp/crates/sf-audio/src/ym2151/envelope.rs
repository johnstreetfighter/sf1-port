//! An operator's envelope: how its volume rises and falls with its key.

/// How far down the volume is, in 1/64 of a halving (3/32 dB): 0 is loudest.
pub(super) const SILENT: u16 = 0x3ff;

/// The fastest rates. An attack this fast is over at once.
const TOP_RATE: u8 = 63;
const INSTANT_ATTACK: u8 = 62;
/// From this rate on, the volume moves at every tick.
const EVERY_TICK: u8 = 48;

/// The eight ticks of a slow rate: on which of them the volume moves. A rate
/// is four of these, then the same half as slow again.
const SLOW: [[u8; 8]; 4] = [
    [0, 1, 0, 1, 0, 1, 0, 1],
    [0, 1, 0, 1, 1, 1, 0, 1],
    [0, 1, 1, 1, 0, 1, 1, 1],
    [0, 1, 1, 1, 1, 1, 1, 1],
];
/// The same for the fast rates: how far. Every four rates double it.
const FAST: [[u8; 8]; 4] = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 2, 1, 1, 1, 2],
    [1, 2, 1, 2, 1, 2, 1, 2],
    [1, 2, 2, 2, 1, 2, 2, 2],
];
/// The slowest rates move on every other tick, or on three of four.
const SLOWEST: std::ops::RangeInclusive<u8> = 2..=7;

/// The settings of one operator's envelope.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Shape {
    /// 0 to 31.
    pub attack: u8,
    /// 0 to 31: the fall to the sustain level.
    pub decay: u8,
    /// 0 to 31: the fall from there on, while the key is held.
    pub sustain: u8,
    /// 0 to 15: the fall once the key is let go.
    pub release: u8,
    /// 0 to 15: how far down the decay goes, in 3 dB; 15 is 93 dB.
    pub sustain_level: u8,
    /// 0 to 3: how much faster it all goes for a higher note.
    pub key_scaling: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone)]
pub(super) struct Envelope {
    pub shape: Shape,
    stage: Stage,
    attenuation: u16,
}

impl Shape {
    /// The rate of a stage for a note, from 0 (still) to 63.
    fn rate(&self, stage: Stage, pitch: u8) -> u8 {
        let set = match stage {
            Stage::Attack => self.attack * 2,
            Stage::Decay => self.decay * 2,
            Stage::Sustain => self.sustain * 2,
            Stage::Release => self.release * 4 + 2,
        };
        if set == 0 {
            return 0;
        }
        (set + (pitch >> (3 - self.key_scaling))).min(TOP_RATE)
    }

    fn sustain_attenuation(&self) -> u16 {
        let level = match self.sustain_level {
            15 => 31,
            level => level,
        };
        u16::from(level) << 5
    }
}

/// How far the volume moves at a rate on tick `tick`.
fn movement(rate: u8, tick: u32) -> u8 {
    // A rate below 48 moves only on some ticks: every 2nd, 4th, 8th...
    let halvings = 11u32.saturating_sub(u32::from(rate / 4));
    if tick & ((1 << halvings) - 1) != 0 {
        return 0;
    }
    let of_eight = (tick >> halvings) as usize & 7;
    let of_four = usize::from(rate & 3);
    match rate {
        0 | 1 => 0,
        rate if SLOWEST.contains(&rate) => SLOW[if rate < 6 { 0 } else { 2 }][of_eight],
        rate if rate < EVERY_TICK => SLOW[of_four][of_eight],
        rate => (FAST[of_four][of_eight] << ((rate - EVERY_TICK) / 4)).min(8),
    }
}

impl Envelope {
    pub fn new() -> Self {
        Envelope {
            shape: Shape::default(),
            stage: Stage::Release,
            attenuation: SILENT,
        }
    }

    /// The key goes down. True if the note starts afresh.
    pub fn press(&mut self, pitch: u8) -> bool {
        if self.stage == Stage::Attack {
            return false;
        }
        self.stage = Stage::Attack;
        if self.shape.rate(Stage::Attack, pitch) >= INSTANT_ATTACK {
            self.attenuation = 0;
        }
        true
    }

    /// The key comes up.
    pub fn release(&mut self) {
        self.stage = Stage::Release;
    }

    /// One tick of the envelopes' clock, `tick` being its count.
    pub fn tick(&mut self, tick: u32, pitch: u8) {
        if self.stage == Stage::Attack && self.attenuation == 0 {
            self.stage = Stage::Decay;
        }
        // Straight after, so that a sustain level of 0 has no decay at all.
        if self.stage == Stage::Decay && self.attenuation >= self.shape.sustain_attenuation() {
            self.stage = Stage::Sustain;
        }
        let rate = self.shape.rate(self.stage, pitch);
        let movement = u16::from(movement(rate, tick));
        if self.stage != Stage::Attack {
            self.attenuation = (self.attenuation + movement).min(SILENT);
        } else if rate < INSTANT_ATTACK {
            // The attack closes a part of the way left: fast, then slower. (An
            // instant one set while the key is down stands still.)
            self.attenuation -= ((self.attenuation + 1) * movement).div_ceil(16);
        }
    }

    pub fn attenuation(&self) -> u16 {
        self.attenuation
    }

    #[cfg(feature = "projection")]
    pub(super) fn disturb(&mut self) {
        self.attenuation ^= 0x40;
    }
}
