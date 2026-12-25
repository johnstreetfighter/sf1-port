//! Where the music program keeps things: its RAM state in the original's
//! packed layout, the ROM tables it reads, and the YM2151 registers it
//! writes.
//!
//! The state stays in the packed layout on purpose. The program addresses
//! its records through a base register, and a quirk walks those records at
//! addresses that are no record's start: after a tune ends inside a tie,
//! the channel loop goes on with its base past the eight channels (0xc280,
//! 0xc2b0, 0xc2e0), over the saved tune's records (see
//! [`super::sequencer`]). A stream pointer may also run into RAM and read
//! the state itself as events. Separate structs per record could not hold
//! either, so each record is a handle on the packed bytes, with its fields
//! named.

/// The program's RAM: 0xc000-0xc7ff.
pub const RAM_START: u16 = 0xc000;
pub const RAM_SIZE: usize = 0x800;
/// The first address past the program's state: from here to the end of RAM
/// is unused space and the stack.
pub const STACK_SPACE: u16 = 0xc5d0;
/// The sound latch and the chip's two ports, as the program addresses them.
pub const LATCH: u16 = 0xc800;
pub const CHIP_ADDRESS: u16 = 0xe000;
pub const CHIP_DATA: u16 = 0xe001;

/// The globals, from 0xc000.
pub mod global {
    /// The NMI's copy of the latch.
    pub const NMI_COPY: u16 = 0xc000;
    /// The last command taken from the latch.
    pub const LAST_COMMAND: u16 = 0xc001;
    /// The key code of the note being keyed on.
    pub const KEY_CODE: u16 = 0xc002;
    /// Set while the saved tune advances silently.
    pub const SILENT: u16 = 0xc010;
    /// The current tune's header: bits 0-3 its priority, bit 6 "the saved
    /// tune keeps time".
    pub const MUSIC: u16 = 0xc011;
    pub const SAVED_KEEPS_TIME: u8 = 0x40;
    /// The saved tune's header.
    pub const SAVED: u16 = 0xc012;
    /// The sequencer's tick count.
    pub const TICKS: u16 = 0xc013;
    /// The music channel being processed.
    pub const CHANNEL: u16 = 0xc014;
    /// 0xc015-0xc018: the LFO registers' last values (waveform, frequency,
    /// phase depth, amplitude depth), rewritten when the music returns.
    pub const LFO: u16 = 0xc015;
    /// Effect slot A / B priorities (cleared only by the slot stops).
    pub const EFFECT_A_PRIORITY: u16 = 0xc020;
    pub const EFFECT_B_PRIORITY: u16 = 0xc021;
    /// The effects player's channel being processed (7 down to 0), the
    /// player's counterpart of [`CHANNEL`].
    pub const EFFECT_CHANNEL: u16 = 0xc022;
    /// One bit per channel, "an effect owns this channel", rotated with
    /// the channel loops: bit 7 is the current channel's.
    pub const OWNED: u16 = 0xc023;
    pub const OWNS_CURRENT: u8 = 0x80;
    /// Set only while an effect ends by itself: the music's return then
    /// leaves a free channel's levels alone.
    pub const EFFECT_ENDING: u16 = 0xc024;
}

/// The eight music channels, their saved copy, and the two effect slots.
pub const MUSIC_CHANNELS: u16 = 0xc100;
pub const SAVED_CHANNELS: u16 = 0xc300;
pub const CHANNELS: u8 = 8;
/// The bytes the tune copies move and the saved tune's clear clears.
///
/// **Quirk** (kept deliberately): the copies move 0x17f bytes, one short of
/// the eight records, so channel 7's last byte (its third repeat counter)
/// stays as it was in both directions.
pub const TUNE_COPY: u16 = 0x17f;
pub const TUNE_CLEAR: u16 = 0x180;
pub const EFFECT_SLOT_A: u16 = 0xc500;
pub const EFFECT_SLOT_B: u16 = 0xc580;
/// The bytes a slot's start and stop clear.
pub const EFFECT_SLOT_CLEAR: u16 = 0x50;

/// A music channel's record, 0x30 bytes at its base. Words are big-endian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Channel(pub u16);

impl Channel {
    pub const SIZE: u16 = 0x30;
    /// The stream pointer; 0 when the channel has no stream.
    pub const STREAM: u16 = 0x00;
    /// Ticks left of the current note.
    pub const COUNTDOWN: u16 = 0x02;
    /// The ticks a length step lasts (opcode 0).
    pub const LENGTH_UNIT: u16 = 0x04;
    /// Opcode 1's value, and a count of ticks since it came. The program
    /// keeps both and never reads them.
    pub const OPCODE_1: u16 = 0x06;
    pub const TICKS_SINCE_OPCODE_1: u16 = 0x07;
    /// Ticks left before the gate ends the sound (0: none pending).
    pub const GATE: u16 = 0x08;
    /// The gate as a fraction of the note, in 255ths (opcode 2).
    pub const GATE_PERCENT: u16 = 0x0a;
    /// [`Self::DOUBLE_SPEED`] and opcode 5's flag (never read).
    pub const FLAGS: u16 = 0x0b;
    pub const DOUBLE_SPEED: u8 = 0x80;
    pub const OPCODE_5: u8 = 0x01;
    /// The notes left to tie, in the low nibble.
    pub const TIE: u16 = 0x0c;
    pub const TIE_COUNT: u8 = 0x0f;
    /// Semitones added to every note (opcode 3).
    pub const TRANSPOSE: u16 = 0x0d;
    /// The note sounding, transposed and folded; 0 after a rest.
    pub const NOTE: u16 = 0x0e;
    /// Opcode 4's value (never read).
    pub const OPCODE_4: u16 = 0x12;
    pub const PATCH_NUMBER: u16 = 0x17;
    /// The patch pointer, [`super::rom::PATCHES`] + its number x its size.
    pub const PATCH: u16 = 0x18;
    /// The channel's copy of register 0x20: output bits 6-7 (opcode 9),
    /// feedback and connection from the patch.
    pub const CONNECT: u16 = 0x1a;
    /// Opcodes 0xc-0xe's three repeat counters.
    pub const REPEATS: u16 = 0x2d;

    /// The address of `field`.
    pub fn at(self, field: u16) -> u16 {
        self.0.wrapping_add(field)
    }

    /// The record after this one.
    pub fn next(self) -> Channel {
        Channel(self.0.wrapping_add(Self::SIZE))
    }

    /// The eight records from `base`.
    pub fn all(base: u16) -> impl Iterator<Item = (u8, Channel)> {
        (0..CHANNELS).map(move |ch| (ch, Channel(base + Self::SIZE * ch as u16)))
    }
}

/// An effect slot, 0x80 bytes at its base, with eight channel records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectSlot(pub u16);

impl EffectSlot {
    /// Bit 7 - n: the effect plays channel n. 0: the slot is empty.
    pub const MASK: u16 = 0x00;
    /// The stream pointer.
    pub const STREAM: u16 = 0x01;
    /// Ticks left before the next events.
    pub const COUNTDOWN: u16 = 0x03;
    /// The noise frequency accumulator and its increment per tick.
    pub const NOISE: u16 = 0x06;
    pub const NOISE_STEP: u16 = 0x07;
    /// Opcode 4's loop counter.
    pub const LOOP: u16 = 0x0f;
    /// The first channel record; channel 7's comes first.
    pub const RECORDS: u16 = 0x10;

    pub fn at(self, field: u16) -> u16 {
        self.0.wrapping_add(field)
    }

    /// The record for the `k`th channel the player visits (channel 7 - k).
    pub fn record(self, k: u8) -> EffectRecord {
        EffectRecord(self.at(Self::RECORDS + EffectRecord::SIZE * k as u16))
    }

    /// The other slot, and this slot's priority byte.
    pub fn other(self) -> EffectSlot {
        if self.0 == EFFECT_SLOT_A {
            EffectSlot(EFFECT_SLOT_B)
        } else {
            EffectSlot(EFFECT_SLOT_A)
        }
    }

    pub fn priority(self) -> u16 {
        if self.0 == EFFECT_SLOT_A {
            global::EFFECT_A_PRIORITY
        } else {
            global::EFFECT_B_PRIORITY
        }
    }
}

/// An effect channel's record, 8 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectRecord(pub u16);

impl EffectRecord {
    pub const SIZE: u16 = 8;
    /// The note and its fraction (key fraction), slid by the step.
    pub const NOTE: u16 = 0x00;
    pub const FRACTION: u16 = 0x01;
    /// The signed slide step per tick.
    pub const SLIDE: u16 = 0x02;
    pub const PATCH_NUMBER: u16 = 0x03;
    pub const PATCH: u16 = 0x04;
    /// The record's copy of register 0x20.
    pub const CONNECT: u16 = 0x06;

    pub fn at(self, field: u16) -> u16 {
        self.0.wrapping_add(field)
    }
}

/// The ROM tables.
pub mod rom {
    /// 0x40 little-endian entries, one per command: a tune's or an
    /// effect's header, or 0xffnn for special command nn.
    ///
    /// **Quirk** (kept deliberately): commands 0x40-0x7f are taken too, and
    /// read their entries from the bytes past the table.
    pub const COMMANDS: u16 = 0x1011;
    /// The eight note lengths in length units, for events (by bits 5-7)
    /// and for opcode 6's note.
    pub const LENGTHS: u16 = 0x0a2a;
    pub const OPCODE_6_LENGTHS: u16 = 0x0a32;
    /// Key codes by note: the music's and the effects player's.
    pub const KEY_CODES: u16 = 0x0a3a;
    pub const EFFECT_KEY_CODES: u16 = 0x0fb0;
    /// The patches, 0x29 bytes each.
    pub const PATCHES: u16 = 0x6b00;
    pub const PATCH_SIZE: u8 = 0x29;
    /// The key-scaling curve (64 entries per half) and the 16 x 16 product
    /// table, in the music's copy and the effects player's.
    pub const CURVE: u16 = 0x0675;
    pub const PRODUCT: u16 = 0x0701;
    pub const EFFECT_CURVE: u16 = 0x0cd6;
    pub const EFFECT_PRODUCT: u16 = 0x0d62;
}

/// A patch's fields, from its start.
pub mod patch {
    /// Semitones added to every note.
    pub const TRANSPOSE: u16 = 0x00;
    /// Bit 7: the key scaling's direction; the rest its depth.
    pub const SCALING: u16 = 0x01;
    /// Bit 7: the patch sets the LFO (waveform in bits 5-6, then
    /// [`LFO`]); bit 1: key-on resets the LFO.
    pub const FLAGS: u16 = 0x02;
    pub const HAS_LFO: u8 = 0x80;
    pub const LFO_RESET: u8 = 0x02;
    /// The LFO's frequency, phase depth and amplitude depth.
    pub const LFO: u16 = 0x03;
    /// Register 0x20's feedback and connection, then 0x38's PMS/AMS.
    pub const CONNECT: u16 = 0x06;
    pub const PMS_AMS: u16 = 0x07;
    /// The operators key-on turns on (register 8's bits 3-6).
    pub const KEY_ON_MASK: u16 = 0x08;
    /// Per operator, three bytes: its base level, the curve weight, and
    /// the key-scaling parameter.
    pub const LEVELS: u16 = 0x09;
    /// The 20 operator registers 0x40-0x58, 0x80-0xf8, in order.
    pub const OPERATORS: u16 = 0x15;
}

/// The YM2151 registers the program writes.
pub mod reg {
    pub const LFO_RESET: u8 = 0x01;
    pub const KEY_ON: u8 = 0x08;
    pub const NOISE: u8 = 0x0f;
    pub const TIMER_A_HIGH: u8 = 0x10;
    pub const TIMER_A_LOW: u8 = 0x11;
    pub const TIMER_B: u8 = 0x12;
    pub const TIMER_CONTROL: u8 = 0x14;
    pub const LFO_FREQUENCY: u8 = 0x18;
    pub const LFO_DEPTH: u8 = 0x19;
    pub const WAVEFORM: u8 = 0x1b;
    /// Per channel: + the channel.
    pub const CONNECT: u8 = 0x20;
    pub const KEY_CODE: u8 = 0x28;
    pub const KEY_FRACTION: u8 = 0x30;
    pub const PMS_AMS: u8 = 0x38;
    pub const FIRST_OPERATOR: u8 = 0x40;
    pub const TOTAL_LEVEL: u8 = 0x60;
    /// Operator registers step by 8; the total levels (0x60-0x78) are
    /// skipped when a patch is written.
    pub const OPERATOR_STEP: u8 = 8;
    pub const PAST_TOTAL_LEVELS: u8 = 0x20;
    pub const PATCH_OPERATORS: u8 = 20;
}
