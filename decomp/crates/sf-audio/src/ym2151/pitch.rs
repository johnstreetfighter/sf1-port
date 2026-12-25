//! From a key to how far a wave moves in each sample.

use super::tables::{DETUNE, KEY_STEPS};

/// 64ths of a semitone in an octave.
const OCTAVE: i32 = 12 * 64;
const TOP_OCTAVE: u8 = 7;

/// The coarse detune, in 64ths of a semitone: none, then 600, 781 and 950
/// cents.
const COARSE_DETUNE: [i32; 4] = [0, 384, 500, 608];

/// The note a channel plays, as its registers have it.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Key {
    /// 0 to 7.
    pub octave: u8,
    /// 0 to 15, of which every fourth is not a note: C# D D# (3) E F F# (7) G
    /// G# A (11) A# B C (15).
    pub note: u8,
    /// 0 to 63: 64ths of a semitone above it.
    pub fraction: u8,
}

/// How an operator's wave differs from its channel's note.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Tuning {
    /// 0 to 15 times the note's frequency; 0 is a half.
    pub multiple: u8,
    /// 0 to 7: a few parts of a step, up (1 to 3) or down (5 to 7).
    pub detune: u8,
    /// 0 to 3.
    pub coarse_detune: u8,
}

impl Key {
    /// The octave and quarter of it: what the detune and the envelopes go by.
    pub fn pitch(&self) -> u8 {
        self.octave << 2 | self.note >> 2
    }

    /// The step of a note `bend` 64ths of a semitone away.
    fn step(&self, bend: i32) -> u32 {
        // Close the gaps. The note 15, past the last one, is the next
        // octave's first.
        let note = self.note - (self.note >> 2);
        let place = i32::from(note) * 64 + i32::from(self.fraction) + bend;
        let octave = i32::from(self.octave) + place.div_euclid(OCTAVE);
        if octave < 0 {
            KEY_STEPS[0] >> TOP_OCTAVE
        } else if octave > i32::from(TOP_OCTAVE) {
            KEY_STEPS[KEY_STEPS.len() - 1]
        } else {
            KEY_STEPS[place.rem_euclid(OCTAVE) as usize] >> (i32::from(TOP_OCTAVE) - octave)
        }
    }
}

impl Tuning {
    /// How far the wave moves in a sample, in 1/2^20 of its length, with the
    /// note bent by the LFO's `vibrato` (64ths of a semitone).
    pub fn step(&self, key: Key, vibrato: i32) -> u32 {
        let step = key.step(COARSE_DETUNE[usize::from(self.coarse_detune)] + vibrato);
        let detune = u32::from(DETUNE[usize::from(key.pitch())][usize::from(self.detune & 3)]);
        let step = if self.detune & 4 == 0 {
            step + detune
        } else {
            step - detune
        };
        match self.multiple {
            0 => step / 2,
            multiple => step * u32::from(multiple),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_octave_up_doubles_the_step() {
        for note in 0..15 {
            let key = |octave| Key {
                octave,
                note,
                fraction: 0,
            };
            assert_eq!(key(6).step(0), key(7).step(0) / 2);
        }
    }

    #[test]
    fn a_bend_past_either_end_stays_at_it() {
        let lowest = Key::default();
        assert_eq!(lowest.step(-1), KEY_STEPS[0] >> 7);
        let highest = Key {
            octave: 7,
            note: 14,
            fraction: 63,
        };
        assert_eq!(highest.step(1), KEY_STEPS[767]);
    }
}
