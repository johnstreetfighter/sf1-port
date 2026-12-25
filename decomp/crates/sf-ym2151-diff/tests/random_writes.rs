//! Random patches, notes and writes: this project's YM2151 against ymfm's.

use sf_audio::ym2151::Part;
use sf_ym2151_diff::{Pair, Random};

const LFO_HOLD: u8 = 0x01;
const KEYS: u8 = 0x08;
const NOISE: u8 = 0x0f;
const TIMERS: u8 = 0x14;
const LFO_RATE: u8 = 0x18;
const LFO_DEPTH: u8 = 0x19;
const LFO_WAVE: u8 = 0x1b;

const SAMPLES: u64 = 12_000;

/// What a run reaches beyond the notes.
#[derive(Clone, Copy, Default)]
struct Reach {
    noise: bool,
    timers_strike: bool,
}

/// A random patch for every channel, of the kind that is heard: the levels
/// mostly high, the attacks mostly fast.
fn patches(random: &mut Random) -> Vec<(u8, u8)> {
    let mut writes = Vec::new();
    for channel in 0..8u8 {
        let algorithm = random.below(8) as u8;
        let feedback = random.below(8) as u8;
        let sides = if random.one_in(4) {
            random.byte() & 0xc0
        } else {
            0xc0
        };
        writes.push((0x20 + channel, sides | feedback << 3 | algorithm));
        writes.push((0x28 + channel, random.byte()));
        writes.push((0x30 + channel, random.byte()));
        writes.push((0x38 + channel, random.byte()));
        for operator in 0..4u8 {
            let at = channel + operator * 8;
            let quietest = if random.one_in(4) { 128 } else { 40 };
            let level = random.below(quietest) as u8;
            let attack = if random.one_in(3) {
                random.byte()
            } else {
                random.byte() | 0x18
            };
            writes.push((0x40 + at, random.byte()));
            writes.push((0x60 + at, level));
            writes.push((0x80 + at, attack));
            writes.push((0xa0 + at, random.byte()));
            writes.push((0xc0 + at, random.byte()));
            writes.push((0xe0 + at, random.byte()));
        }
    }
    writes.push((LFO_RATE, random.byte() | 0x80));
    writes.push((LFO_DEPTH, random.byte() & 0x7f));
    writes.push((LFO_DEPTH, random.byte() | 0x80));
    writes.push((LFO_WAVE, random.byte()));
    writes
}

/// Another write of a tune: mostly keys, sometimes anything at all.
fn event(random: &mut Random, reach: Reach) -> (u8, u8) {
    match random.below(16) {
        0..=7 => (KEYS, random.byte()),
        8..=10 => (0x28 + random.below(8) as u8, random.byte()),
        11 => (LFO_HOLD, random.byte() & 2),
        12 => (0x10 + random.below(3) as u8, random.byte()),
        13 => {
            let strike = if reach.timers_strike { 0x80 } else { 0 };
            (TIMERS, random.byte() & 0x3f | strike)
        }
        14 if reach.noise => (NOISE, random.byte() | 0x80),
        _ => match random.byte() {
            NOISE => (NOISE, random.byte() & 0x7f),
            TIMERS => (TIMERS, random.byte() & 0x3f),
            register => (register, random.byte()),
        },
    }
}

/// One tune on both chips, with `wrong` put wrong half way. The number of
/// samples that were not silent.
fn play(seed: u64, reach: Reach, wrong: Option<Part>) -> Result<u32, String> {
    let mut random = Random(seed);
    let mut pair = Pair::new();
    pair.always_look = reach.noise || reach.timers_strike;
    let mut heard = 0;
    for n in 0..SAMPLES {
        if n % 4_000 == 0 {
            for (register, data) in patches(&mut random) {
                pair.write(pair.clock(), register, data)?;
            }
            for channel in 0..8 {
                pair.write(pair.clock(), KEYS, 0x78 | channel)?;
            }
        }
        if n == SAMPLES / 2 {
            if let Some(part) = wrong {
                pair.ours.disturb(part);
            }
        }
        // Anywhere in the last sample, which is where the music program's
        // writes fall, and sometimes more than one.
        let mut clock = pair.clock().saturating_sub(64);
        while random.one_in(60) {
            clock = pair.clock().min(clock + random.below(64));
            let (register, data) = event(&mut random, reach);
            pair.write(clock, register, data)?;
        }
        heard += u32::from(pair.sample()? != [0, 0]);
    }
    Ok(heard)
}

/// Tunes from `seeds`, all the same on both chips and most of them heard.
fn play_all(seeds: std::ops::Range<u64>, reach: Reach) {
    let count = seeds.end - seeds.start;
    let mut heard = 0;
    for seed in seeds {
        heard += play(seed, reach, None).unwrap_or_else(|e| panic!("tune {seed}: {e}"));
    }
    let samples = count * SAMPLES;
    assert!(
        u64::from(heard) * 10 > samples * 9,
        "{heard} of {samples} samples heard"
    );
}

#[test]
fn tunes_sound_the_same() {
    play_all(0..150, Reach::default());
}

#[test]
fn tunes_with_noise_sound_the_same() {
    play_all(
        1_000..1_050,
        Reach {
            noise: true,
            timers_strike: false,
        },
    );
}

#[test]
fn tunes_whose_timer_strikes_the_keys_sound_the_same() {
    play_all(
        2_000..2_050,
        Reach {
            noise: false,
            timers_strike: true,
        },
    );
}

/// The envelope alone, at every rate: long enough for the slow ones to move.
#[test]
fn every_rate_moves_the_same() {
    for rate in 0..32u8 {
        let mut pair = Pair::new();
        for channel in 0..8u8 {
            let scaling = channel << 6;
            pair.write(0, 0x20 + channel, 0xc7).unwrap();
            pair.write(0, 0x28 + channel, channel << 4 | 0x0a).unwrap();
            for operator in 0..4 {
                let at = channel + operator * 8;
                pair.write(0, 0x40 + at, 1).unwrap();
                pair.write(0, 0x80 + at, scaling | rate).unwrap();
                pair.write(0, 0xa0 + at, rate).unwrap();
                pair.write(0, 0xc0 + at, rate).unwrap();
                pair.write(0, 0xe0 + at, 0x40 | rate & 15).unwrap();
            }
            pair.write(0, KEYS, 0x78 | channel).unwrap();
        }
        for n in 0..60_000 {
            if n == 40_000 {
                for channel in 0..8 {
                    pair.write(pair.clock(), KEYS, channel).unwrap();
                }
            }
            pair.sample().unwrap_or_else(|e| panic!("rate {rate}: {e}"));
        }
    }
}

/// Every key code, fraction and detune, a wave of each.
#[test]
fn every_key_steps_the_same() {
    let mut random = Random(3);
    let mut pair = Pair::new();
    for channel in 0..8 {
        pair.write(0, 0x20 + channel, 0xc7).unwrap();
        for operator in 0..4 {
            pair.write(0, 0x80 + channel + operator * 8, 0x1f).unwrap();
        }
        pair.write(0, KEYS, 0x78 | channel).unwrap();
    }
    for key in 0..128 {
        for _ in 0..16 {
            for channel in 0..8 {
                pair.write(pair.clock(), 0x28 + channel, key).unwrap();
                pair.write(pair.clock(), 0x30 + channel, random.byte())
                    .unwrap();
                for operator in 0..4 {
                    let at = channel + operator * 8;
                    pair.write(pair.clock(), 0x40 + at, random.byte()).unwrap();
                    pair.write(pair.clock(), 0xc0 + at, random.byte() & 0xc0)
                        .unwrap();
                }
            }
            for _ in 0..24 {
                pair.sample()
                    .unwrap_or_else(|e| panic!("key {key:02x}: {e}"));
            }
        }
    }
}

/// The comparison notices each part of the chip going a little wrong.
#[test]
fn a_part_put_wrong_is_noticed() {
    for part in [
        Part::Envelope,
        Part::Wave,
        Part::Feedback,
        Part::Lfo,
        Part::TimerA,
        Part::TimerB,
    ] {
        let caught = (0..10).filter(|&seed| play(seed, Reach::default(), Some(part)).is_err());
        assert!(caught.count() >= 5, "{part:?} went unnoticed");
    }
    let noise = Reach {
        noise: true,
        timers_strike: false,
    };
    let caught = (1_000..1_010).filter(|&seed| play(seed, noise, Some(Part::Noise)).is_err());
    assert!(caught.count() >= 5, "the noise went unnoticed");
}
