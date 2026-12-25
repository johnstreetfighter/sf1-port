//! What each piece of the music program costs, in T-states: one name for
//! each path between two of the program's looks at the clock.
//!
//! A module here is a routine of the program, by its Rust name. A cost is the
//! sum of the original instructions its path stands for, one number for each
//! instruction, in order. The clock matters: it decides when each chip write
//! lands and which timer interrupts are lost (see [`super`]).

/// `call`, and one whose condition holds.
pub const CALL: u64 = 17;
/// A `call` whose condition does not hold.
pub const NO_CALL: u64 = 10;
/// `jp`.
pub const JUMP: u64 = 10;
/// `ret`.
pub const RETURN: u64 = 10;
/// A `ret` whose condition holds.
pub const RETURN_IF: u64 = 11;
/// One whose condition does not.
pub const NO_RETURN: u64 = 5;
/// `jr`, and one whose condition holds.
pub const BRANCH: u64 = 12;
/// A `jr` whose condition does not hold.
pub const NO_BRANCH: u64 = 7;

/// Accepting an NMI.
pub const NMI_ACCEPT: u64 = 11;
/// Accepting the chip's interrupt (IM 1).
pub const IRQ_ACCEPT: u64 = 13;

/// A `jr` with a condition.
pub const fn branch_if(holds: bool) -> u64 {
    if holds {
        BRANCH
    } else {
        NO_BRANCH
    }
}

/// The `djnz` at a loop's end: back for another round, or out.
pub const fn again(more: bool) -> u64 {
    if more {
        13
    } else {
        8
    }
}

/// The `jr nc` of a lookup in the table at `table`, taken unless the index
/// crosses into the next 256-byte page, when `inc h` follows it.
const fn page(table: u16, index: u8) -> u64 {
    if (table & 0xff) + index as u16 > 0xff {
        NO_BRANCH + 4
    } else {
        BRANCH
    }
}

/// A lookup by `rst 0x20`: `rst`, `add a,l`, `ld l,a`, the page, `ld a,(hl)`,
/// `ret`.
pub const fn lookup(table: u16, index: u8) -> u64 {
    11 + 4 + 4 + page(table, index) + 7 + 10
}

// ---- the interrupts and the timers -------------------------------------------

/// [`super::MusicCpu::nmi`].
pub mod nmi {
    /// `push af`.
    pub const ENTER: u64 = 11;
    /// `ld a,(0xc800)`.
    pub const READ_LATCH: u64 = 13;
    /// `ld (0xc000),a`, `pop af`, `retn`.
    pub const LEAVE: u64 = 13 + 10 + 14;
}

/// [`super::MusicCpu::idle`].
pub mod idle {
    /// `ei`.
    pub const ENABLE: u64 = 4;
    /// `jr 0x0009`.
    pub const LOOP: u64 = 12;
}

/// [`super::MusicCpu::table_jump`].
pub mod table_jump {
    /// The jump: `rst`, `pop hl`, `rst 0x28` (its `rst`, `add a,a`, `rst
    /// 0x18` whole, the entry read, `ret`), `ex de,hl`, `jp (hl)`.
    pub const JUMP_THROUGH: u64 = 11 + 10 + 11 + 4 + 41 + 26 + 10 + 4 + 4;
}

/// [`super::MusicCpu::power_on`].
pub mod power_on {
    /// `di`, `im 1`, `ld sp,0xc800`, `jp 0x0070`.
    pub const RESET: u64 = 4 + 8 + 10 + 10;
    /// The RAM cleared: `ld hl`, `ld de`, `ld bc`, `ld (hl),0`, `ldir` over
    /// the rest.
    pub const CLEAR_RAM: u64 = 10 + 10 + 10 + 10 + 21 * 0x7fe + 16;
    /// To the mutes: `call 0x0092`, `ld c,8`.
    pub const TO_MUTES: u64 = 17 + 7;
    /// A channel's mute or key-off: `dec c`, `call`.
    pub const EACH_CHANNEL: u64 = 4 + 17;
    /// After it: `ld a,c`, `or a`, and the branch back.
    pub const NEXT_CHANNEL: u64 = 4 + 4;
    /// To the key-offs: `ret`, `call 0x00ae`, `ld c,8`.
    pub const TO_KEY_OFFS: u64 = 10 + 17 + 7;
    /// To the timers' stop: `ret`, `call`, `ld d,0`, `ld a,0x14`, `call`.
    pub const TO_STOP_TIMERS: u64 = 10 + 17 + 7 + 7 + 17;
    /// To timer A's load: `ret`, `call 0x00ca`.
    pub const TO_TIMER_A: u64 = 10 + 17;
    /// The delay: `call`, `ld bc,3`, three rounds of 256 `djnz` with `dec c`
    /// and `jr nz`, `ret`.
    pub const DELAY: u64 = 17 + 10 + 3 * (255 * 13 + 8 + 4) + 12 + 12 + 7 + 10;
}

/// [`super::MusicCpu::interrupt`].
pub mod interrupt {
    /// `di`, `ld bc,0xe001`.
    pub const ENTER: u64 = 4 + 10;
    /// The timers' flags read and one tested: `ld a,(bc)`, `bit n,a`.
    pub const READ_STATUS: u64 = 7 + 8;
    /// Timer A's flag is set: the branch not taken, `call`.
    pub const TIMER_A: u64 = 7 + 17;
    /// Timer A's work done: `ld bc,0xe001`.
    pub const AFTER_TIMER_A: u64 = 10;
    /// `ei`.
    pub const ENABLE: u64 = 4;
}

/// [`super::MusicCpu::reti`].
pub mod reti {
    /// `reti`.
    pub const RETURN: u64 = 14;
}

/// [`super::MusicCpu::rearm_timer_a`].
pub mod rearm_timer_a {
    /// A register and its value loaded, and the write called.
    pub const LOAD_WRITE: u64 = 7 + 7 + 17;
    /// The same for the timer control.
    pub const LOAD_CONTROL: u64 = 7 + 8 + 7 + 17;
}

/// [`super::MusicCpu::rearm_timer_b`].
pub mod rearm_timer_b {
    /// A register and its value loaded, and the write called.
    pub const LOAD_WRITE: u64 = 7 + 7 + 17;
    /// The same for the timer control.
    pub const LOAD_CONTROL: u64 = 7 + 8 + 7 + 17;
}

// ---- the chip ----------------------------------------------------------------

/// [`super::MusicCpu::chip_write`].
pub mod chip_write {
    /// `ld bc,0xe001`, `push af`.
    pub const ENTER: u64 = 10 + 11;
    /// The busy flag read and tested: `ld a,(bc)`, `bit 7,a`.
    pub const TEST_BUSY: u64 = 7 + 8;
    /// Not busy, to the address's write: `pop af`, `dec c`.
    pub const TO_ADDRESS: u64 = 10 + 4;
    /// The address written, to the data's: `ld (bc),a`, `inc c`, `push af`,
    /// `ld a,d`.
    pub const TO_DATA: u64 = 7 + 4 + 11 + 4;
    /// The data written: `ld (bc),a`, `pop af`, `ret`.
    pub const LEAVE: u64 = 7 + 10 + 10;
}

/// [`super::MusicCpu::mute`].
pub mod mute {
    /// To the first operator's level.
    pub const ENTER: u64 = 7 + 4 + 7 + 7;
    /// An operator's write: `push bc`, `call`.
    pub const WRITE: u64 = 11 + 17;
    /// To the next operator's register, and the loop's branch.
    pub const NEXT_OPERATOR: u64 = 7 + 10;
}

/// [`super::MusicCpu::key_off`].
pub mod key_off {
    /// To the write: the register and the channel loaded, `call`.
    pub const ENTER: u64 = 7 + 4 + 11 + 17;
    /// After the write.
    pub const LEAVE: u64 = 10 + 10;
}

/// [`super::MusicCpu::effect_owns_channel`].
pub mod effect_owns_channel {
    /// The check: `ex af,af'`, its `call`, `ld a,(0xc023)`, `bit 7,a`.
    pub const CHECK: u64 = 4 + 17 + 13 + 8;
    /// The channel is the music's: the check's return, `ex af,af'`.
    pub const FREE: u64 = 11 + 4;
    /// An effect owns it: the check's return not taken, the write's return
    /// dropped into `iy`, `ex af,af'`, `ret`.
    pub const OWNED: u64 = 5 + 14 + 4 + 10;
}

// ---- arithmetic --------------------------------------------------------------

/// [`super::MusicCpu::multiply`].
pub mod multiply {
    /// The count of bits loaded.
    pub const ENTER: u64 = 7;
    /// A set bit: the product shifted, the branch not taken, the factor
    /// added.
    pub const ADD: u64 = 11 + 7 + 11;
    /// A clear bit: the product shifted, the branch taken.
    pub const SHIFT: u64 = 11 + 12;
}

/// [`super::MusicCpu::divide`].
pub mod divide {
    /// The quotient and the count cleared.
    pub const ENTER: u64 = 10 + 4;
    /// A step counted, and the divisor's top bit tested.
    pub const TEST_ALIGNED: u64 = 4 + 8;
    /// The divisor shifted up.
    pub const ALIGN: u64 = 7 + 8 + 8 + 12;
    /// The divisor subtracted.
    pub const SUBTRACT: u64 = 4 + 15;
    /// It fits: the branch taken, the quotient's bit set.
    pub const FITS: u64 = 12 + 8;
    /// It does not: the divisor added back.
    pub const PUT_BACK: u64 = 7 + 11 + 12;
    /// The step counted.
    pub const COUNT_STEP: u64 = 4;
    /// To the next step: the quotient shifted up and the divisor down.
    pub const NEXT_STEP: u64 = 7 + 8 + 8 + 8 + 8 + 12;
    /// The quotient moved to its place, `ret`.
    pub const LEAVE: u64 = 4 + 10;
}

/// [`super::MusicCpu::fraction`].
pub mod fraction {
    /// The remainder tested for zero.
    pub const TEST_ZERO: u64 = 4 + 4;
    /// Not zero: the registers saved, the count of bits loaded.
    pub const ENTER: u64 = 5 + 11 + 11 + 4 + 11 + 10 + 4 + 7;
    /// A step: the fraction and the rest shifted up, the divisor subtracted.
    pub const SUBTRACT: u64 = 8 + 8 + 8 + 4 + 15;
    /// It fits: the branch taken, the fraction's bit set.
    pub const FITS: u64 = 12 + 8;
    /// It does not: the divisor added back.
    pub const PUT_BACK: u64 = 7 + 11 + 12;
    /// The registers restored, `ret`.
    pub const LEAVE: u64 = 10 + 10 + 10;
}

/// [`super::MusicCpu::divide_8`].
pub mod divide_8 {
    /// The quotient and the count cleared.
    pub const ENTER: u64 = 7 + 7;
    /// A step counted, and the divisor's top bit tested: `inc h`, `bit 7,b`.
    pub const TEST_ALIGNED: u64 = 4 + 8;
    /// The divisor shifted up: `jr nz` not taken, `sla b`, `jr`.
    pub const ALIGN: u64 = 7 + 8 + 12;
    /// `sub b`.
    pub const SUBTRACT: u64 = 4;
    /// It does not fit: `jr nc` not taken, `add a,b`, `jr`.
    pub const PUT_BACK: u64 = 7 + 4 + 12;
    /// It fits: `jr nc` taken, `set 0,d`.
    pub const FITS: u64 = 12 + 8;
    /// `dec h`.
    pub const COUNT_STEP: u64 = 4;
    /// To the next step: `jr z` not taken, `sla d`, `srl b`, `jr`.
    pub const NEXT_STEP: u64 = 7 + 8 + 8 + 12;
    /// The results moved to their places, `ret`.
    pub const LEAVE: u64 = 4 + 4 + 10;
}

/// [`super::MusicCpu::ratio_8`].
pub mod ratio_8 {
    /// The numerator tested for zero.
    pub const TEST_ZERO: u64 = 4 + 4;
    /// Not zero: `ret z` not taken, `push` three times, `pop de`, `ld h,0`,
    /// `ld b,8`.
    pub const ENTER: u64 = 5 + 11 + 11 + 11 + 10 + 7 + 7;
    /// A step: `sla h`, `sla a`, `sub`.
    pub const SUBTRACT: u64 = 8 + 8 + 4;
    /// It does not fit: `jr nc` not taken, `add`, `jr`.
    pub const PUT_BACK: u64 = 7 + 4 + 12;
    /// It fits: `jr nc` taken, `set 0,h`.
    pub const FITS: u64 = 12 + 8;
    /// The registers restored, `ret`.
    pub const LEAVE: u64 = 4 + 10 + 10 + 10;
}

// ---- the levels --------------------------------------------------------------

/// [`super::MusicCpu::operator_levels`].
pub mod operator_levels {
    /// The patch's pointer taken from the record, to the first operator.
    pub const ENTER: u64 = 15 + 19 + 19 + 11 + 14 + 17;
    /// An operator's weight and parameter read, and the key scaling called.
    pub const EACH_OPERATOR: u64 = 19 + 19 + 17;
    /// An operator's base level read, and the clamp's `call`; the last
    /// operator's clamp is a copy in place.
    pub const fn read_base(call: bool) -> u64 {
        19 + 7 + if call { super::CALL } else { 0 }
    }
    /// `ld b,a`, `add a,b`.
    pub const BEFORE_CLAMP: u64 = 4 + 4;
    /// To the write: the channel read, the operator's register made, `call`.
    pub const TO_WRITE: u64 = 13 + 7 + 4 + 17;
    /// `pop ix`, `ret`.
    pub const LEAVE: u64 = 14 + 10;
}

/// [`super::MusicCpu::clamp_level`].
pub mod clamp_level {
    /// The sum carries: `jr c` taken, `ld a,0x7f`.
    pub const CARRY: u64 = 12 + 7;
    /// It is past the largest level: `jr c` not taken, `jp p` not taken, `ld
    /// a,0x7f`.
    pub const PAST: u64 = 7 + 10 + 7;
    /// It is not: `jr c` not taken, `jp p` taken.
    pub const WITHIN: u64 = 7 + 10;
}

/// [`super::MusicCpu::key_scale`].
pub mod key_scale {
    /// The parameter split, and the curve called.
    pub const ENTER: u64 = 4 + 7 + 4 + 4 + 16 + 7 + 4 + 11 + 13 + 17;
    /// The parameter's offset added to the curve's value.
    pub const ADD_OFFSET: u64 = 10 + 4;
    /// The depth doubled, the patch's scaling read and its direction tested.
    pub const TO_SCALING: u64 = 4 + 11 + 4 + 4 + 7 + 4 + 19 + 4 + 8;
    /// One direction: the branch not taken, the amount inverted.
    pub const INVERT: u64 = 7 + 7;
    /// The amount shifted, and the product called.
    pub const TO_PRODUCT: u64 = 4 + 7 + 17;
    /// The product's high nibble taken, and the direction tested again.
    pub const AFTER_PRODUCT: u64 = 10 + 16 + 7 + 8;
    /// The other direction: the branch not taken, the adjustment negated.
    pub const NEGATE: u64 = 7 + 7 + 7;
    /// The adjustment added.
    pub const ADD_ADJUSTMENT: u64 = 4;
}

/// [`super::MusicCpu::curve`].
pub mod curve {
    /// The key code halved, and the weight's half tested.
    pub const ENTER: u64 = 4 + 4 + 7 + 8;
    /// The curve's second half: the branch not taken, the index moved.
    pub const SECOND_HALF: u64 = 7 + 7;
    /// The table's address loaded.
    pub const LOAD_TABLE: u64 = 10;
    /// To the product of the entry's low nibble.
    pub const TO_LOW: u64 = 11 + 4 + 17;
    /// To the product of its high nibble.
    pub const TO_HIGH: u64 = 4 + 10 + 4 + 16 + 17;
    /// The two added, the sum cut to five bits, `ret`.
    pub const LEAVE: u64 = 16 + 7 + 4 + 12 + 7 + 10;
}

/// [`super::MusicCpu::product`].
pub mod product {
    /// The nibbles joined to an index, the table's address loaded.
    pub const ENTER: u64 = 7 + 4 + 4 + 7 + 4 + 10;
}

// ---- the commands ------------------------------------------------------------

/// [`super::MusicCpu::take_command`].
pub mod take_command {
    /// `ld a,(0xc001)`, `ld c,a`.
    pub const READ_LAST: u64 = 13 + 4;
    /// `ld a,(0xc800)`, `cp c`.
    pub const READ_LATCH: u64 = 13 + 4;
    /// A new value: `ret z` not taken, `bit 7,a`.
    pub const TEST_NUMBER: u64 = 5 + 8;
    /// Bit 7 is set: the branch not taken, `cp 0xff`.
    pub const TEST_IDLE: u64 = 7 + 7;
    /// The idle value: recorded, `ret`.
    pub const RECORD_IDLE: u64 = 5 + 13 + 10;
    /// A command: `jr z` taken, `ld (0xc001),a`, `ld hl,0x1011`.
    pub const RECORD: u64 = 12 + 13 + 10;
    /// `ld a,d`, `cp 0xff`, `jp z`.
    pub const TEST_SPECIAL: u64 = 4 + 7 + 10;
    /// `ld a,(de)`, `bit 7,a`, `jp nz`.
    pub const TEST_EFFECT: u64 = 7 + 8 + 10;
    /// A tune: its priority and the current tune's taken and compared.
    pub const COMPARE_PRIORITY: u64 = 4 + 7 + 4 + 13 + 4 + 7 + 4;
    /// It outranks the current tune: that one's header and channels copied to
    /// the saved slot (`ldir`).
    pub const SAVE_CURRENT: u64 = 12 + 4 + 13 + 11 + 11 + 10 + 10 + 10 + 21 * 0x17e + 16 + 10 + 10;
    /// It does not: the saved tune's priority read and compared.
    pub const READ_SAVED: u64 = 7 + 13 + 7 + 4;
    /// The saved slot's header stored, to the channels' load.
    pub const LOAD_SAVED: u64 = 4 + 13 + 10 + 12;
    /// The current tune's header stored, and the channels' load called.
    pub const LOAD_CURRENT: u64 = 4 + 13 + 10 + 17;
    /// Both effect masks read and joined, the count of channels loaded.
    pub const READ_OWNED: u64 = 14 + 19 + 14 + 19 + 4 + 7;
    /// A channel: its number made, its ownership bit tested.
    pub const TEST_OWNED: u64 = 11 + 7 + 4 + 4 + 8;
    /// No effect owns it: the branch not taken, the mute's `call`.
    pub const SILENCE: u64 = 7 + 17;
    /// The ownership bits shifted, `pop bc`, and the loop's branch.
    pub const NEXT_CHANNEL: u64 = 8 + 10;
    /// The command's entry in the table, by `rst 0x28`: `rst`, `add a,a`,
    /// `rst 0x18` whole, `ld e,(hl)`, `inc hl`, `ld d,(hl)`, `inc hl`, `ret`.
    pub const fn look_up(offset: u8) -> u64 {
        let add = 11 + 4 + 4 + super::page(crate::music::layout::rom::COMMANDS, offset) + 10;
        11 + 4 + add + 7 + 6 + 7 + 6 + 10
    }
}

/// [`super::MusicCpu::load_channels`].
pub mod load_channels {
    /// The count of channels loaded.
    pub const ENTER: u64 = 7;
    /// A channel's stream pointer copied, low byte first.
    pub const LOAD_STREAM: u64 = 11 + 6 + 7 + 4 + 6 + 7 + 4 + 7 + 6 + 7 + 6 + 7 + 4;
    /// The rest of its record cleared, a byte at a time.
    pub const CLEAR_RECORD: u64 = (7 + 6) * 0x2e + 13 * 0x2d + 8;
    /// `pop bc`, and the loop's branch.
    pub const NEXT_CHANNEL: u64 = 10;
}

/// [`super::MusicCpu::special_command`].
pub mod special_command {
    /// `ld a,e`.
    pub const ENTER: u64 = 4;
}

/// [`super::MusicCpu::stop_effect`].
pub mod stop_effect {
    /// The priority cleared, the mask's bit for channel 7 tested: `xor a`,
    /// `ld (nn),a`, `ld iy,nn`, `bit 0,(iy+0)`.
    pub const ENTER: u64 = 4 + 13 + 14 + 20;
    /// It played channel 7: the noise register's write.
    pub const CLEAR_NOISE: u64 = 7 + 7 + 7 + 17;
    /// `ld a,(iy+0)`, `or a`.
    pub const TEST_EMPTY: u64 = 19 + 4;
    /// The slot was not empty: `jr z` not taken, `cpl`.
    pub const INVERT_MASK: u64 = 7 + 4;
    /// To the music's restore: `ld iy,nn`, `or (iy+0)`, `ld e,a`, `ld
    /// (0xc023),a`, `call`.
    pub const TO_RESTORE: u64 = 14 + 19 + 4 + 13 + 17;
    /// The slot cleared: `ld hl`, `ld de`, `ld bc`, `ld (hl),0`, `ldir`,
    /// `ret`.
    pub const CLEAR_SLOT: u64 = 10 + 10 + 10 + 10 + 21 * 0x4e + 16 + 10;
}

/// [`super::MusicCpu::restore_music`].
pub mod restore_music {
    /// `ld ix,0xc100`, `ld b,8`.
    pub const ENTER: u64 = 14 + 7;
    /// A channel: `push bc`, `ld a,8`, `sub b`, `ld (0xc014),a`, `push de`,
    /// `bit 7,e`.
    pub const EACH_CHANNEL: u64 = 11 + 7 + 4 + 13 + 11 + 8;
    /// The music's: `jr nz` not taken, `ld a,(ix+0)`, `or (ix+1)`.
    pub const TEST_STREAM: u64 = 7 + 19 + 19;
    /// No stream: `jr nz` not taken, `ld a,(0xc014)`, `ld c,a`, `ld
    /// a,(0xc024)`, `or a`.
    pub const WITHOUT_STREAM: u64 = 7 + 13 + 4 + 13 + 4;
    /// A stream: `jr nz` taken, `ld a,(0xc014)`, `ld c,a`, the mute's `call`.
    pub const WITH_STREAM: u64 = 12 + 13 + 4 + 17;
    /// Its patch's pointer, moved to the voice: `ld h`, `ld l`, `ld bc,5`,
    /// `add hl,bc`, `call`.
    pub const LOAD_VOICE: u64 = 19 + 19 + 10 + 11 + 17;
    /// `ld a,(ix+0x0e)`, `or a`.
    pub const TEST_NOTE: u64 = 19 + 4;
    /// `pop de`, `rlc e`, the ownership bits rotated, `ld bc,0x30`, `add
    /// ix,bc`, `pop bc`, and the loop's branch.
    pub const NEXT_CHANNEL: u64 = 10 + 8 + 13 + 4 + 13 + 10 + 15 + 10;
    /// The first LFO register's write, from its copy: `ld hl,0xc015`,
    /// `ld d,(hl)`, `ld a,n`, `call`.
    pub const FIRST_LFO: u64 = 10 + 7 + 7 + 17;
    /// The next one's: `inc hl`, and the same.
    pub const NEXT_LFO: u64 = 6 + 7 + 7 + 17;
}

/// [`super::MusicCpu::discard_saved`].
pub mod discard_saved {
    /// The header and the channels cleared: `xor a`, `ld (nn),a`, `ld hl`,
    /// `ld de`, `ld bc`, `ld (hl),0`, `ldir`, `ret`.
    pub const WHOLE: u64 = 4 + 13 + 10 + 10 + 10 + 10 + 21 * 0x17e + 16 + 10;
}

/// [`super::MusicCpu::resume_saved`].
pub mod resume_saved {
    /// The header and the channels copied back: `ld a,(0xc012)`, `ld
    /// (0xc011),a`, `ld hl`, `ld de`, `ld bc`, `ldir`, and the discard's
    /// `call`.
    pub const COPY_BACK: u64 = 13 + 13 + 10 + 10 + 10 + 21 * 0x17e + 16 + 17;
    /// Both effect masks read and joined, and kept: `ld iy`, `ld a,(iy+0)`,
    /// `ld iy`, `or (iy+0)`, `ld (0xc023),a`, `ld ix,0xc100`, `ld b,8`.
    pub const READ_OWNED: u64 = 14 + 19 + 14 + 19 + 13 + 14 + 7;
    /// A channel: `push bc`, `ld a,8`, `sub b`, `ld (0xc014),a`, `ld
    /// a,(0xc023)`, `bit 7,a`.
    pub const EACH_CHANNEL: u64 = 11 + 7 + 4 + 13 + 13 + 8;
    /// No effect owns it: `jr nz` not taken, `ld a,(0xc014)`, `ld c,a`, the
    /// mute's `call`.
    pub const SILENCE: u64 = 7 + 13 + 4 + 17;
    /// `ld a,(ix+0)`, `or (ix+1)`.
    pub const TEST_STREAM: u64 = 19 + 19;
    /// A stream: `jr z` not taken, `ld h`, `ld l`, `call 0x08e4`.
    pub const LOAD_PATCH: u64 = 7 + 19 + 19 + 17;
    /// `ld a,(ix+0x0e)`, `or a`.
    pub const TEST_NOTE: u64 = 19 + 4;
    /// The ownership bits rotated, `ld bc,0x30`, `add ix,bc`, `pop bc`, and
    /// the loop's branch.
    pub const NEXT_CHANNEL: u64 = 13 + 4 + 13 + 10 + 15 + 10;
}

/// [`super::MusicCpu::start_effect`].
pub mod start_effect {
    /// `bit 6,a`, `jp nz`.
    pub const TEST_SLOT: u64 = 8 + 10;
    /// `ld iy`, `ld hl`, `and 0x0f`, `ld b,a`, `ld a,(nn)`, `cp b`.
    pub const COMPARE_PRIORITY: u64 = 14 + 10 + 7 + 4 + 13 + 4;
    /// Slot A's test of it, a `jp z`.
    pub const SLOT_A_TEST: u64 = 10;
    /// The mask compared with the slot's last, and the slot cleared: `inc
    /// de`, `ld a,(de)`, `xor (iy+0)`, `push af`, `push de`, `push hl`, `pop
    /// de`, `inc de`, `ld bc,0x4f`, `ld (hl),0`, `ldir`.
    pub const CLEAR_SLOT: u64 = 6 + 7 + 19 + 11 + 11 + 11 + 10 + 6 + 10 + 10 + 21 * 0x4e + 16;
    /// The mask and the stream stored, and the mask's bit for channel 7
    /// tested: `pop de`, `ld a,(de)`, `ld (iy+0),a`, `inc de`, `ld (iy+1),d`,
    /// `ld (iy+2),e`, `bit 0,(iy+0)`.
    pub const LOAD_SLOT: u64 = 10 + 7 + 19 + 6 + 19 + 19 + 20;
    /// It plays channel 7: the noise register's write.
    pub const CLEAR_NOISE: u64 = 7 + 7 + 7 + 17;
    /// `pop af`, `or a`.
    pub const TEST_CHANGED: u64 = 10 + 4;
    /// The mask changed: `ret z` not taken, `cpl`, `ld e,a`, `jp 0x032b`.
    pub const TO_RESTORE: u64 = 5 + 4 + 4 + 10;
    /// The new effect's priority recorded, in slot A: `ret nc` not taken,
    /// `ld a,b`, `ld (nn),a`, `jp`.
    pub const RECORD_PRIORITY_A: u64 = 5 + 4 + 13 + 10;
    /// The same in slot B, which needs no jump.
    pub const RECORD_PRIORITY_B: u64 = 5 + 4 + 13;
}

// ---- the sequencer -----------------------------------------------------------

/// [`super::MusicCpu::sequencer_tick`].
pub mod sequencer_tick {
    /// The tick counted, both effect masks joined and kept, and the channels'
    /// tick called.
    pub const ENTER: u64 = 10 + 11 + 14 + 19 + 14 + 19 + 13 + 14 + 17;
    /// The ownership bits cleared, and the current tune's header tested.
    pub const TEST_SAVED: u64 = 4 + 13 + 13 + 8;
    /// The saved tune keeps time: the silent flag set, to its channels.
    pub const TO_SAVED: u64 = 5 + 7 + 13 + 14;
}

/// [`super::MusicCpu::tick_channels`].
pub mod tick_channels {
    /// The count of channels loaded.
    pub const ENTER: u64 = 7;
    /// A channel: its number kept, its ticks counted, its stream tested.
    pub const EACH_CHANNEL: u64 = 7 + 4 + 13 + 11 + 23 + 19 + 19;
    /// To the next channel, the ownership bits rotated, and the loop's
    /// branch.
    pub const NEXT_CHANNEL: u64 = 10 + 15 + 13 + 4 + 13 + 10;
    /// The silent flag cleared, `ret`.
    pub const LEAVE: u64 = 4 + 13 + 10;
}

/// [`super::MusicCpu::channel_tick`].
pub mod channel_tick {
    /// Double speed tested.
    pub const TEST_DOUBLE: u64 = 20;
    /// Double speed: the tick tested for odd.
    pub const TEST_ODD: u64 = 7 + 13 + 7;
    /// An odd tick: the branch not taken, the first count-down's `call`.
    pub const COUNT_TWICE: u64 = 7 + 17;
}

/// [`super::MusicCpu::count_down`].
pub mod count_down {
    /// The count read and tested.
    pub const READ: u64 = 19 + 19 + 4 + 4;
    /// Not zero: one less stored, and the gate called.
    pub const COUNT: u64 = 7 + 6 + 19 + 19 + 11 + 17;
    /// The count tested again.
    pub const TEST_ZERO: u64 = 10 + 4 + 4;
    /// It ran out: to the next events.
    pub const TO_EVENTS: u64 = 5 + 12;
}

/// [`super::MusicCpu::gate`].
pub mod gate {
    /// The tie count tested.
    pub const TEST_TIE: u64 = 19 + 7;
    /// No tie: the gate read and tested.
    pub const READ: u64 = 5 + 19 + 19 + 4 + 4;
    /// Not zero: one less stored and tested.
    pub const COUNT: u64 = 5 + 6 + 19 + 19 + 4 + 4;
    /// It ran out: the silent flag tested.
    pub const TEST_SILENT: u64 = 5 + 13 + 4;
    /// Not silent: the channel's number read, to the key-off.
    pub const TO_KEY_OFF: u64 = 5 + 13 + 7 + 4 + 10;
}

/// [`super::MusicCpu::next_events`].
pub mod next_events {
    /// `res n,(ix+n)`.
    pub const CLEAR_DOUBLE: u64 = 23;
}

/// [`super::MusicCpu::read_events`].
pub mod read_events {
    /// `and 0xf0`, `jp z`.
    pub const TEST_OPCODE: u64 = 7 + 10;
    /// A tie: its count kept, the pending one cleared, and the nested read
    /// called.
    pub const TIE: u64 = 7 + 12 + 4 + 7 + 11 + 19 + 17;
    /// A tie's count put back: `pop af`, `ld (ix+0xc),a`, `ret`.
    pub const PUT_TIE_BACK: u64 = 10 + 19 + 10;
    /// Double speed set, to the next event.
    pub const DOUBLE_SPEED: u64 = 7 + 7 + 7 + 12 + 23 + 12;
    /// A note or a rest: the pending tie tested.
    pub const TEST_TIE: u64 = 7 + 7 + 7 + 7 + 19 + 7;
    /// A tie is pending: one less stored.
    pub const COUNT_TIE: u64 = 7 + 4 + 19 + 12;
    /// `ld hl,0x0a2a`.
    pub const LOAD_LENGTHS: u64 = 10;
}

/// [`super::MusicCpu::note_event`].
pub mod note_event {
    /// To the duration: the event kept, `call`.
    pub const ENTER: u64 = 11 + 17;
    /// The event's pitch taken and tested.
    pub const TEST_REST: u64 = 10 + 4 + 7;
    /// A rest: the note cleared, the silent flag tested.
    pub const REST: u64 = 7 + 19 + 13 + 4;
    /// Not silent: the tie count tested.
    pub const TEST_TIE: u64 = 5 + 19 + 7;
    /// No tie: the channel's number read, to the key-off.
    pub const TO_KEY_OFF: u64 = 5 + 13 + 7 + 4 + 10;
    /// A note: the channel's and the patch's transposition added.
    pub const TRANSPOSE: u64 = 12 + 19 + 19 + 19 + 7 + 10;
    /// The note stored, the silent flag tested.
    pub const KEEP_NOTE: u64 = 19 + 13 + 4;
}

/// [`super::MusicCpu::set_duration`].
pub mod set_duration {
    /// The event's top three bits taken as an index.
    pub const LENGTH_INDEX: u64 = 4 + 4 + 4 + 4 + 4 + 7;
    /// To the duration: the length unit read, the multiply called.
    pub const TO_DURATION: u64 = 19 + 7 + 7 + 4 + 17;
    /// The duration stored, the tie count tested.
    pub const KEEP_DURATION: u64 = 19 + 19 + 19 + 7;
    /// No tie: the event's pitch tested.
    pub const TEST_REST: u64 = 5 + 4 + 7;
    /// A rest: the gate cleared, `ret`.
    pub const NO_GATE: u64 = 7 + 19 + 19 + 10;
    /// A note: the duration's divide by 255 called.
    pub const TO_DIVIDE: u64 = 12 + 10 + 17;
    /// The gate percentage read, the whole part's multiply called.
    pub const TO_WHOLE: u64 = 4 + 7 + 7 + 19 + 17;
    /// The fraction tested for zero.
    pub const TEST_FRACTION: u64 = 4;
    /// Not zero: its own multiply called.
    pub const TO_PART: u64 = 7 + 11 + 19 + 7 + 7 + 4 + 17;
    /// Its high byte added to the gate.
    pub const ADD_PART: u64 = 7 + 4 + 10 + 11;
    /// The gate stored, `ret`.
    pub const KEEP_GATE: u64 = 19 + 19 + 10;
}

/// [`super::MusicCpu::opcode`].
pub mod opcode {
    /// `ld a,b`.
    pub const ENTER: u64 = 4;
    /// Opcode 1's value stored, its ticks cleared, `ret`.
    pub const KEEP_OPCODE_1: u64 = 19 + 4 + 19 + 10;
    /// A value stored, `ret`.
    pub const KEEP_VALUE: u64 = 19 + 10;
    /// A value tested for zero.
    pub const TEST_VALUE: u64 = 4;
    /// The table's entry dropped, the event's read called.
    pub const TO_NOTE: u64 = 10 + 17;
    /// The second length table loaded, to the note.
    pub const PLAY_NOTE: u64 = 10 + 10;
    /// The patch's number stored, the silent flag tested.
    pub const KEEP_PATCH: u64 = 19 + 13 + 4;
    /// Not silent: the multiply for the patch's address called.
    pub const TO_PATCH: u64 = 5 + 4 + 4 + 7 + 7 + 7 + 17;
    /// The patch's address made and stored.
    pub const KEEP_PATCH_ADDRESS: u64 = 10 + 11 + 19 + 19;
    /// The output bits put into the channel's connection value, and its write
    /// called.
    pub const OUTPUT: u64 = 4 + 4 + 4 + 19 + 7 + 4 + 19 + 4 + 13 + 7 + 17;
    /// A repeat with a count: one more counted and compared.
    pub const COUNT_REPEAT: u64 = 7 + 4 + 23 + 19;
    /// The last one: the counter cleared.
    pub const END_REPEAT: u64 = 7 + 4 + 19 + 12;
    /// The address's low byte kept, the high one's read called.
    pub const READ_HIGH: u64 = 4 + 17;
    /// The stream's new address stored, `ret`.
    pub const KEEP_STREAM: u64 = 19 + 19 + 10;
    /// The stream moved past the address, `ret`.
    pub const SKIP_ADDRESS: u64 = 19 + 19 + 10 + 11 + 19 + 19 + 10;
    /// Opcode 5's flag set: the branch not taken, `set`, `ret`.
    pub const SET_FLAG: u64 = 7 + 23 + 10;
    /// The flag cleared: the branch taken, `res`, `ret`.
    pub const CLEAR_FLAG: u64 = 12 + 23 + 10;
}

/// [`super::MusicCpu::end_tune`].
pub mod end_tune {
    /// The three returns dropped, the silent flag tested.
    pub const TEST_SILENT: u64 = 10 + 10 + 10 + 13 + 4;
    /// The saved tune ended: `jp z` not taken, `xor a`, `ld (0xc010),a`,
    /// `jp`.
    pub const SAVED_TUNE: u64 = 10 + 4 + 13 + 10;
}

/// [`super::MusicCpu::load_patch`].
pub mod load_patch {
    /// The patch's flags tested for an LFO block.
    pub const TEST_LFO: u64 = 10 + 11 + 12;
    /// It has one: the waveform kept and written.
    pub const WAVEFORM: u64 = 12 + 7 + 4 + 4 + 4 + 7 + 13 + 4 + 7 + 17;
    /// The next LFO value kept and written.
    pub const LFO_VALUE: u64 = 6 + 7 + 4 + 13 + 7 + 17;
    /// The phase depth, with its bit 7 set, kept and written.
    pub const LFO_PHASE: u64 = 6 + 7 + 7 + 13 + 4 + 7 + 17;
    /// It has none: the block skipped.
    pub const SKIP_LFO: u64 = 7 + 10 + 11 + 12;
}

/// [`super::MusicCpu::load_voice`].
pub mod load_voice {
    /// The connection value made, kept and written.
    pub const CONNECT: u64 = 6 + 7 + 19 + 7 + 4 + 19 + 4 + 13 + 7 + 17;
    /// PMS and AMS written.
    pub const PMS_AMS: u64 = 6 + 7 + 13 + 7 + 17;
    /// To the first operator register.
    pub const TO_OPERATORS: u64 = 10 + 11 + 13 + 7 + 4 + 7;
    /// An operator register's value read and written.
    pub const WRITE_OPERATOR: u64 = 11 + 4 + 7 + 17;
    /// The next register, and its test for the total levels.
    pub const NEXT_REGISTER: u64 = 7 + 4 + 7 + 7;
    /// The total levels skipped (they are the key-on's).
    pub const PAST_LEVELS: u64 = 17 + 4 + 7 + 4 + 10;
    /// To the next value, and the loop's branch.
    pub const NEXT_OPERATOR: u64 = 6 + 10;
}

/// [`super::MusicCpu::key_on`].
pub mod key_on {
    /// The note read, the key codes' address loaded.
    pub const ENTER: u64 = 19 + 10;
    /// The key code kept, the levels called.
    pub const KEEP_KEY_CODE: u64 = 13 + 17;
    /// The key code written.
    pub const KEY_CODE: u64 = 13 + 4 + 13 + 7 + 17;
    /// The key fraction written.
    pub const KEY_FRACTION: u64 = 7 + 7 + 17;
    /// The patch's operators read, and the key-on written.
    pub const KEY_ON: u64 = 19 + 19 + 11 + 10 + 11 + 13 + 7 + 4 + 7 + 17;
    /// The patch's flags tested for the LFO's reset.
    pub const TEST_LFO_RESET: u64 = 10 + 10 + 11 + 12;
    /// The LFO's reset written.
    pub const LFO_RESET: u64 = 5 + 7 + 7 + 17;
    /// And its release.
    pub const LFO_RUN: u64 = 7 + 17;
}

// ---- the effects -------------------------------------------------------------

/// [`super::MusicCpu::effects_tick`].
pub mod effects_tick {
    /// A slot's mask tested: `ld iy`, `ld ix`, `ld a,(iy+0)`, `or a`.
    pub const TEST_SLOT: u64 = 14 + 14 + 19 + 4;
    /// Slot A plays: `jr z` not taken, `call 0x0ab9`.
    pub const SLOT_A: u64 = 7 + 17;
}

/// [`super::MusicCpu::effect_tick`].
pub mod effect_tick {
    /// `ld h,(iy+3)`, `ld l,(iy+4)`, `ld a,h`, `or l`.
    pub const READ_COUNT: u64 = 19 + 19 + 4 + 4;
    /// The count is zero: `jr z` taken, `ld b,8`.
    pub const TO_EVENTS: u64 = 12 + 7;
    /// A channel: `ld a,b`, `dec a`, `ld (0xc022),a`, `push bc`, `bit
    /// 0,(iy+0)`.
    pub const EACH_CHANNEL: u64 = 4 + 4 + 13 + 11 + 20;
    /// `rrc (iy+0)`, `ld bc,8`, `add ix,bc`, `pop bc`, and the loop's branch.
    pub const NEXT_CHANNEL: u64 = 23 + 10 + 15 + 10;
    /// Not zero: `jr z` not taken, `dec hl`, `ld (iy+3),h`, `ld (iy+4),l`,
    /// `ld b,8`.
    pub const COUNT: u64 = 7 + 6 + 19 + 19 + 7;
    /// `ld a,(iy+7)`, `or a`.
    pub const TEST_NOISE: u64 = 19 + 4;
    /// The noise steps: `ret z` not taken, `add a,(iy+6)`, `ld (iy+6),a`,
    /// `rrca` three times, `and 0x1f`, `or 0x80`, `ld d,a`, `ld a,0x0f`,
    /// `call`.
    pub const STEP_NOISE: u64 = 5 + 19 + 19 + 12 + 7 + 7 + 4 + 7 + 17;
}

/// [`super::MusicCpu::slide`].
pub mod slide {
    /// `ld a,(ix+2)`, `or a`.
    pub const READ_STEP: u64 = 19 + 4;
    /// A step: `ret z` not taken, `ld h`, `ld l`, `ld d,0`, `ld e,a`, `bit
    /// 7,e`.
    pub const READ_PITCH: u64 = 5 + 19 + 19 + 7 + 4 + 8;
    /// A negative one: `jr z` not taken, `dec d`.
    pub const DOWNWARD: u64 = 7 + 4;
    /// `add hl,de`, `ld (ix+1),l`, `ld a,h`, `cp (ix+0)`.
    pub const ADD_STEP: u64 = 11 + 19 + 4 + 19;
    /// The note changed: `jr z` not taken, `ld (ix+0),a`, `call 0x0b9f`.
    pub const NEW_NOTE: u64 = 7 + 19 + 17;
    /// `ld d,(ix+1)`, `ld a,(0xc022)`, `add 0x30`, `call`.
    pub const KEY_FRACTION: u64 = 19 + 13 + 7 + 17;
}

/// [`super::MusicCpu::effect_events`].
pub mod effect_events {
    /// `bit 7,a`, `jp z`.
    pub const TEST_OPCODE: u64 = 8 + 10;
    /// The opcode's `ret`, and `jp 0x0b49`.
    pub const AFTER_OPCODE: u64 = 10 + 10;
    /// `cp 0xff`.
    pub const TEST_SLIDE: u64 = 7;
    /// A new slide step: `jr nz` not taken, `call`.
    pub const SLIDE: u64 = 7 + 17;
    /// `ld (ix+2),a`, `ret`.
    pub const KEEP_SLIDE: u64 = 19 + 10;
    /// A note or a rest: `jr nz` taken, `push af`, `ld a,(0xc022)`, `and 7`,
    /// `ld c,a`, `call 0x00b9`.
    pub const TO_KEY_OFF: u64 = 12 + 11 + 13 + 7 + 4 + 17;
    /// `pop af`, `and 0x7f`.
    pub const TEST_REST: u64 = 10 + 7;
    /// A rest: `jr nz` not taken, `ld (ix+0),a`, `call`.
    pub const REST: u64 = 7 + 19 + 17;
    /// The fraction and the slide cleared, and the key fraction written: `xor
    /// a`, `ld (ix+1),a`, `ld (ix+2),a`, `ld b,0x30`, `ld a,(0xc022)`, `add
    /// a,b`, `ld d,0`, `call`.
    pub const REST_FRACTION: u64 = 4 + 19 + 19 + 7 + 13 + 4 + 7 + 17;
    /// A note: `jr nz` taken, `ld (ix+0),a`, `call`.
    pub const NOTE: u64 = 12 + 19 + 17;
    /// The slide kept and the fraction cleared, and the key fraction written:
    /// `ld (ix+2),a`, `xor a`, `ld (ix+1),a`, `ld b,0x30`, `ld a,(0xc022)`,
    /// `add a,b`, `ld d,0`, `call`.
    pub const NOTE_FRACTION: u64 = 19 + 4 + 19 + 7 + 13 + 4 + 7 + 17;
}

/// [`super::MusicCpu::effect_opcode`].
pub mod effect_opcode {
    /// `ld (iy+3),b`, `call`.
    pub const KEEP_COUNT_HIGH: u64 = 19 + 17;
    /// A value stored in the slot's record or the channel's.
    pub const KEEP_VALUE: u64 = 19;
    /// `cp 0xff`.
    pub const TEST_NOISE: u64 = 7;
    /// A noise value: `jr z` not taken, `ld d,a`, `ld a,0x0f`, `call`.
    pub const NOISE: u64 = 7 + 4 + 7 + 17;
    /// `ld a,d`, `and 0x1f`, `rlca` three times, `ld (iy+6),a`.
    pub const KEEP_NOISE: u64 = 4 + 7 + 12 + 19;
    /// The output bits put into the connection value, and its write: `rrca`
    /// twice, `ld b,a`, `ld a,(ix+6)`, `and 0x3f`, `or b`, `ld (ix+6),a`, `ld
    /// d,a`, `ld a,(0xc022)`, `add 0x20`, `call`.
    pub const OUTPUT: u64 = 8 + 4 + 19 + 7 + 4 + 19 + 4 + 13 + 7 + 17;
    /// `or a`.
    pub const TEST_COUNT: u64 = 4;
    /// A loop with a count: `jr z` not taken, `inc (iy+0xf)`, `cp (iy+0xf)`.
    pub const COUNT_LOOP: u64 = 7 + 23 + 19;
    /// The last one: `jr nz` not taken, `xor a`, `ld (iy+0xf),a`, `jr`.
    pub const END_LOOP: u64 = 7 + 4 + 19 + 12;
    /// `ld e,a`, `call`.
    pub const READ_HIGH: u64 = 4 + 17;
    /// `ld (iy+2),e`, `ld (iy+1),a`.
    pub const KEEP_STREAM: u64 = 19 + 19;
    /// The stream moved past the address: `ld h`, `ld l`, `ld de,2`, `add
    /// hl,de`, `ld (iy+1),h`, `ld (iy+2),l`.
    pub const SKIP_ADDRESS: u64 = 19 + 19 + 10 + 11 + 19 + 19;
    /// The end: three returns dropped, the ending flag set and the slot
    /// compared: `pop` three times, `ld a,1`, `ld (0xc024),a`, `push iy`,
    /// `pop hl`, `ld bc,0xc500`, `or a`, `sbc hl,bc`.
    pub const END: u64 = 10 + 10 + 10 + 7 + 13 + 15 + 10 + 10 + 4 + 15;
    /// `xor a`, `ld (0xc024),a`, `ret`.
    pub const LEAVE_END: u64 = 4 + 13 + 10;
}

/// [`super::MusicCpu::stream_byte`].
pub mod stream_byte {
    /// `ld h,(i+n)`, `ld l,(i+n)`.
    pub const READ_POINTER: u64 = 19 + 19;
    /// The byte, and the pointer advanced: `ld a,(hl)`, `ld b,a`, `inc hl`,
    /// the two stores, `ret`.
    pub const READ: u64 = 7 + 4 + 6 + 19 + 19 + 10;
}

/// [`super::MusicCpu::effect_load_patch`].
pub mod effect_load_patch {
    /// `ld a,(ix+3)`, `ld h,a`, `ld l,0`, `ld d,0`, `ld e,0x29`, and the
    /// multiply's `call`.
    pub const ENTER: u64 = 19 + 4 + 7 + 7 + 7 + 17;
    /// The patch's address stored, its flags tested for an LFO block: `ld
    /// de,0x6b00`, `add hl,de`, `ld (ix+4),h`, `ld (ix+5),l`, `ld bc,2`, `add
    /// hl,bc`, `bit 7,(hl)`.
    pub const TEST_LFO: u64 = 10 + 11 + 19 + 19 + 10 + 11 + 12;
    /// It has one: `jr nz` taken, `ld a,(hl)`, `rlca` three times, `and 3`,
    /// `ld d,a`, `ld a,0x1b`, `call`.
    pub const WAVEFORM: u64 = 12 + 7 + 12 + 7 + 4 + 7 + 17;
    /// `inc hl`, `ld d,(hl)`, `ld a,n`, `call`.
    pub const LFO_VALUE: u64 = 6 + 7 + 7 + 17;
    /// `inc hl`, `ld a,(hl)`, `or 0x80`, `ld d,a`, `ld a,0x19`, `call`.
    pub const LFO_PHASE: u64 = 6 + 7 + 7 + 4 + 7 + 17;
    /// It has none: `jr nz` not taken, `ld de,3`, `add hl,de`, `jr`.
    pub const SKIP_LFO: u64 = 7 + 10 + 11 + 12;
    /// The connection value made, kept and written: `inc hl`, `ld a,(hl)`,
    /// `and 0x3f`, `ld b,a`, `ld a,(ix+6)`, `and 0xc0`, `or b`, `ld
    /// (ix+6),a`, `ld d,a`, `ld a,(0xc022)`, `add 0x20`, `call`.
    pub const CONNECT: u64 = 6 + 7 + 7 + 4 + 19 + 7 + 4 + 19 + 4 + 13 + 7 + 17;
    /// `inc hl`, `ld d,(hl)`, `ld a,(0xc022)`, `add 0x38`, `call`.
    pub const PMS_AMS: u64 = 6 + 7 + 13 + 7 + 17;
    /// `ld bc,0xe`, `add hl,bc`, `ld a,(0xc022)`, `add 0x40`, `ld b,0x14`.
    pub const TO_OPERATORS: u64 = 10 + 11 + 13 + 7 + 7;
    /// `push bc`, `ld d,(hl)`, `call`.
    pub const WRITE_OPERATOR: u64 = 11 + 7 + 17;
    /// `add 8`, `ld e,a`, `pop bc`, `ld a,b`, `cp 0x11`.
    pub const NEXT_REGISTER: u64 = 7 + 4 + 10 + 4 + 7;
    /// The total levels skipped: `call z,0x0f45`, `ld a,0x20`, `add a,e`, `ld
    /// e,a`, `ret`.
    pub const PAST_LEVELS: u64 = 17 + 7 + 4 + 4 + 10;
    /// `ld a,e`, `inc hl`, and the loop's branch.
    pub const NEXT_OPERATOR: u64 = 4 + 6;
}

/// [`super::MusicCpu::effect_key_on`].
pub mod effect_key_on {
    /// `ld a,(ix+0)`, `ld h,(ix+4)`, `ld l,(ix+5)`, `add a,(hl)`, `jp m`.
    pub const TRANSPOSE: u64 = 19 + 19 + 19 + 7 + 10;
    /// `ld (ix+0),a`, `ld hl,0x0fb0`.
    pub const KEEP_NOTE: u64 = 19 + 10;
    /// `ld (0xc002),a`, and the levels' `call`.
    pub const KEEP_KEY_CODE: u64 = 13 + 17;
    /// `ld a,(0xc002)`, `ld d,a`, `ld a,(0xc022)`, `add 0x28`, `call`.
    pub const KEY_CODE: u64 = 13 + 4 + 13 + 7 + 17;
    /// `ld h`, `ld l`, `push hl`, `ld bc,8`, `add hl,bc`, `ld a,(0xc022)`,
    /// `or (hl)`, `ld d,a`, `ld a,8`, `call`.
    pub const KEY_ON: u64 = 19 + 19 + 11 + 10 + 11 + 13 + 7 + 4 + 7 + 17;
    /// `pop hl`, `ld bc,2`, `add hl,bc`, `bit 1,(hl)`.
    pub const TEST_LFO_RESET: u64 = 10 + 10 + 11 + 12;
    /// The LFO's reset: `ret z` not taken, `ld d,2`, `ld a,1`, `call`.
    pub const LFO_RESET: u64 = 5 + 7 + 7 + 17;
    /// And its release: `ld d,0`, `call`.
    pub const LFO_RUN: u64 = 7 + 17;
}

/// [`super::MusicCpu::fold_into_range`].
pub mod fold_into_range {
    /// An octave up: `add a,0x0c`, `jp m`.
    pub const OCTAVE_UP: u64 = 7 + 10;
    /// `cp 0x61`.
    pub const TEST_TOP: u64 = 7;
    /// An octave down: `jr c` not taken, `sub 0x0c`, `jr`.
    pub const OCTAVE_DOWN: u64 = 7 + 7 + 12;
}
