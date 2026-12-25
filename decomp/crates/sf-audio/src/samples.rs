//! The samples CPU's program, lifted, with its timing.
//!
//! The second Z80 (`audio2`: sfu-00.1h + sf-01.1k, no RAM) plays ADPCM
//! samples on two MSM5205 chips. Its whole program is a scheduler for two
//! [`Voice`]s that runs inside the 8 kHz interrupt (sf.cpp:
//! `set_periodic_int(irq0_line_hold, 8000 Hz)`):
//!
//! - Each interrupt switches to the other voice and counts its wait down.
//!   When the wait runs out, the voice takes its chip's next [`Step`]: the
//!   voices alternate, so the voice on chip 0 runs on odd interrupts and the
//!   one on chip 1 on even ones.
//! - **Listening** reads the sound latch. A request has bit 7 set: 0xff
//!   marks the latch idle, 0x80 stops the voice, and any other sample
//!   different from the last one accepted starts, if the ROM's chip table
//!   gives it to this voice's chip. Then a playing voice plays its next
//!   nibble at once, and an idle one rests: its chip is held in reset and
//!   it listens again three services later.
//! - **Starting** a sample looks up its bank in the ROM's bank table, its
//!   address in a pointer table (in the fixed ROM for samples below 0x10,
//!   at the start of the sample's bank otherwise), and its length, a
//!   big-endian byte count, at that address. The chip stays in reset for one
//!   service, is released (a 0 nibble) at the next, and the first nibble
//!   follows two services later.
//! - **Playing** selects the voice's bank (the bank latch is shared by both
//!   voices) and writes one nibble, the high one of each byte first, so a
//!   sample plays at 4 kHz.
//!
//! The original keeps each voice in one of the Z80's two register sets and
//! each chip's next step in IX or IY. The RAM projection writes this state
//! back into that layout for the tests ([`projection`],
//! docs/reference/ram-projection.md), and each function's `ROM:` line names
//! the original code it stands for.
//!
//! **Timing.** The CPU runs at [`CLOCK_HZ`]. Every path costs exactly the
//! T-states of the original instructions it stands for ([`cost`]), so each
//! port write and the latch read get their exact time. Between interrupts the
//! program waits in a two-instruction loop (16 T-states a lap). An interrupt
//! requested at time r (the k-th at k / 8 kHz) is accepted as the pinned MAME
//! does it: the CPU runs the whole T-states up to r and stops there (inside an
//! instruction if need be), the request is taken at the next instruction start
//! where interrupts are enabled and not blocked by `ei`'s delay, which is the
//! end of the loop's jump, and the response costs 13 T-states before the
//! handler runs. So the acceptance is the first jump end at or after floor(r).
//! A request that arrives while a handler runs is taken 16 T-states after it
//! returns to the loop. A MAME instruction trace of the samples CPU confirmed
//! each of these. An I/O access happens 4 T-states before the end of its
//! instruction: the writes' times match the reference's tap log, and the latch
//! is read at that point.
//!
//! The port writes, with their times, are what the reference comparison
//! checks; [`crate::msm5205`] turns them into audio.

use crate::TICK_HZ;

/// The samples CPU's clock (sf.cpp: 3.579545 MHz).
pub const CLOCK_HZ: f64 = 3_579_545.0;
/// T-states before the end of an I/O instruction at which the I/O happens.
const IO_LEAD: f64 = 4.0;

/// The bank latch's port.
const BANK_PORT: u8 = 2;
/// A chip write that holds the chip in reset (bit 7) and stops its clock
/// (bit 6 set, as the program always writes it).
const CHIP_RESET: u8 = 0xc0;
/// A chip write that takes the chip out of reset with `nibble` as its next
/// ADPCM code.
fn chip_nibble(nibble: u8) -> u8 {
    0x40 | nibble
}

/// The latch value that marks it idle.
const LATCH_IDLE: u8 = 0xff;
/// A latch value is a request for this CPU when this bit is set.
const LATCH_FOR_SAMPLES: u8 = 0x80;

/// The waits a step sets: services until the voice's next step.
const WAIT_AFTER_REST: u8 = 3;
const WAIT_AFTER_START: u8 = 3;
const WAIT_AFTER_RELEASE: u8 = 2;
const WAIT_AFTER_NIBBLE: u8 = 1;

/// The ROM's tables, in the fixed program ROM (0x0000-0x7fff).
mod table {
    /// The chip each sample plays on (0 or 1), by sample number.
    pub const CHIP: u16 = 0x01b1;
    /// Each sample's bank, in bits 5-7, by sample number.
    pub const BANK: u16 = 0x01f1;
    /// The addresses of samples 0x00-0x0f: two bytes each, low first.
    pub const FIXED_POINTERS: u16 = 0x0231;
    /// Samples 0x10 and up: the pointer table at the start of each sample's
    /// bank window, indexed from the first sample of its range.
    pub const BANKED_POINTERS: u16 = super::WINDOW;
    /// The first sample of each banked range, whose pointers are indexed
    /// from it; the last range runs to the end.
    pub const RANGE_FIRSTS: [u8; 7] = [0x10, 0x1c, 0x1f, 0x29, 0x32, 0x3a, 0x3e];
}

/// One port write of the samples CPU: port 0 / 1 = MSM5205 #0 / #1 (bit 7
/// reset, bits 0-3 data, each write clocks one decode), port 2 = bank;
/// `t` is the write's machine time in seconds. Equality compares the tick,
/// port and data (the reference's attribution); the time is checked
/// separately.
#[derive(Debug, Clone, Copy)]
pub struct PortWrite {
    pub tick: u64,
    pub port: u8,
    pub data: u8,
    pub t: f64,
}

impl PartialEq for PortWrite {
    fn eq(&self, other: &Self) -> bool {
        (self.tick, self.port, self.data) == (other.tick, other.port, other.data)
    }
}

/// What a chip's voice does when its wait runs out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Read the latch, then play or rest.
    Listen,
    /// Take the chip out of reset.
    Release,
    /// Play the next nibble.
    Play,
}

/// A voice's flags, packed as the original packs them, since a start ORs a
/// table byte straight into them (see [`Voice::take_bank_entry`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VoiceFlags {
    /// The chip this voice drives (0 or 1).
    chip: u8,
    /// Three bits the program never reads but carries (bits 1-3). Only a
    /// bank-table byte with low bits set can change them.
    spare: u8,
    /// The next nibble to play is the high one of its byte.
    high_nibble_next: bool,
    /// The bank the voice's sample is in (0-7).
    bank: u8,
}

impl VoiceFlags {
    fn from_byte(b: u8) -> Self {
        VoiceFlags {
            chip: b & 1,
            spare: (b >> 1) & 7,
            high_nibble_next: b & 0x10 != 0,
            bank: b >> 5,
        }
    }

    #[cfg(feature = "projection")]
    fn to_byte(self) -> u8 {
        self.chip | self.spare << 1 | (self.high_nibble_next as u8) << 4 | self.bank << 5
    }
}

/// One of the two voices (the original's two register sets).
#[derive(Debug, Clone, Copy)]
struct Voice {
    /// Services left before the voice's next step.
    wait: u8,
    /// Sample bytes left to play.
    bytes_left: u16,
    /// The last sample this voice was asked for.
    last_request: u8,
    flags: VoiceFlags,
    /// Where the next sample byte is read: an address in the CPU's view, the
    /// bank window at 0x8000-0xffff. It wraps at the end of the window into
    /// the fixed program ROM (a quirk no sample reaches).
    read_at: u16,
}

impl Voice {
    /// A voice on `chip`, idle, as power-on leaves it: listening, with the
    /// high nibble next.
    fn idle(chip: u8) -> Self {
        Voice {
            wait: WAIT_AFTER_REST,
            bytes_left: 0,
            last_request: 0,
            flags: VoiceFlags {
                chip,
                spare: 0,
                high_nibble_next: true,
                bank: 0,
            },
            read_at: 0,
        }
    }

    /// Take a sample's bank-table byte: its bank, and its low five bits ORed
    /// into the chip, spare and nibble flags.
    ///
    /// **Quirk** (kept deliberately): for the samples in use the low bits
    /// are 0. A request of 0x4f or more reads past the bank table into the
    /// pointer table, whose bytes can set the spare bits and even move the
    /// voice to chip 1 (docs/reference/z80-differential.md#the-unrun-code).
    fn take_bank_entry(&mut self, entry: u8) {
        let low = VoiceFlags::from_byte(entry & 0x1f);
        self.flags = VoiceFlags {
            chip: self.flags.chip | low.chip,
            spare: self.flags.spare | low.spare,
            high_nibble_next: self.flags.high_nibble_next || low.high_nibble_next,
            bank: entry >> 5,
        };
    }
}

/// The samples CPU's state: the two voices, each chip's next step, which
/// voice the last interrupt switched to, the last sample accepted (shared
/// by both voices), the bank latch, and the clock.
pub struct SamplesCpu {
    voices: [Voice; 2],
    /// Each chip's next step. A step belongs to the chip, not to the voice:
    /// a voice moved to the other chip takes that chip's step from then on.
    steps: [Step; 2],
    /// The voice the last interrupt switched to.
    current: usize,
    /// The last sample accepted. 0xff after the latch was idle, 0 after a
    /// stop, so the same sample can be asked for again after either.
    last_accepted: u8,
    /// The bank latch: which 32 KiB of the region the window at 0x8000
    /// shows.
    bank: u8,
    /// Interrupts taken so far (interrupt k is requested at k / 8000 s).
    tick: u64,
    /// The T-state at which the CPU last went back to waiting.
    idle_at: f64,
}

/// The `audio2` region (0x40000 bytes) as the CPU sees it: 0x0000-0x7fff
/// the fixed program ROM and its tables, 0x8000-0xffff a 32 KiB window
/// selected by the bank latch (bank n = region offset 0x8000 + n * 0x8000).
pub struct SampleRom<'a>(pub &'a [u8]);

/// Where the bank window starts in the CPU's view, and its size: bank n is
/// region offset `WINDOW + n * WINDOW`.
const WINDOW: u16 = 0x8000;
/// What a read past the end of the region returns.
const OPEN_BUS: u8 = 0xff;

impl SampleRom<'_> {
    fn read(&self, bank: u8, addr: u16) -> u8 {
        let window = WINDOW as usize;
        let off = if addr < WINDOW {
            addr as usize
        } else {
            window + bank as usize * window + (addr - WINDOW) as usize
        };
        self.0.get(off).copied().unwrap_or(OPEN_BUS)
    }

    /// Entry `index` of the table at `table` in the fixed ROM.
    ///
    /// **Quirk** (kept deliberately): there is no bound. A sample number
    /// past a table's end reads the next table's bytes.
    fn table_entry(&self, table: u16, index: u8) -> u8 {
        self.read(0, table + index as u16)
    }

    /// A two-byte pointer, low byte first, at `at` with the bank latch at
    /// `bank`.
    fn pointer(&self, bank: u8, at: u16) -> u16 {
        u16::from_le_bytes([self.read(bank, at), self.read(bank, at.wrapping_add(1))])
    }
}

impl Default for SamplesCpu {
    fn default() -> Self {
        Self::power_on(&mut |_| {})
    }
}

/// T-states, by path: each is the sum of the original instructions the
/// path stands for, listed in its doc.
mod cost {
    /// Power-on, to the first chip reset: `im 1`, `di`, `xor a`, `ld i,a`,
    /// `exx`, `ld bc,0`, `ld e,0x10`, `exx`, `ex af,af'`, `ld a,0xc0`.
    pub const POWER_ON_TO_FIRST_RESET: f64 = 61.0;
    /// Then to the second: `ld a,3`, `ex af,af'`, `ld ix,0x0046`,
    /// `ld bc,0`, `ld e,0x11`, `ld a,0xc0`.
    pub const POWER_ON_TO_SECOND_RESET: f64 = 49.0;
    /// Then to the wait loop: `ld a,3`, `ld iy,0x0046`.
    pub const POWER_ON_TO_WAIT: f64 = 21.0;

    /// The wait loop's lap: `ei`, `jr $-1`.
    pub const WAIT_LAP: f64 = 16.0;
    /// The IM 1 interrupt response.
    pub const INTERRUPT_RESPONSE: f64 = 13.0;

    /// The interrupt's switch to the other voice: `di`, `ex af,af'`, `exx`,
    /// `dec a`.
    pub const SWITCH_VOICE: f64 = 16.0;
    /// The wait has not run out: `jr nz,0x0028` taken.
    pub const STILL_WAITING: f64 = 12.0;
    /// It has, to the chip's step: `jr nz` not taken, `bit 0,e`,
    /// `jr nz,0x0044` (taken for chip 1), `jp (ix)` / `jp (iy)`.
    pub const TO_STEP: [f64; 2] = [30.0, 35.0];

    /// Loading a chip write: `ld a,n`.
    pub const LOAD_CHIP_WRITE: f64 = 7.0;
    /// Setting the next wait and step and going back to waiting:
    /// `ld a,n`, `ld ix,nn` / `ld iy,nn`, `jp 0x0028`.
    pub const SET_NEXT_STEP: f64 = 31.0;
    /// An I/O instruction: `out (n),a` or `in a,(n)`.
    pub const IO: f64 = 11.0;

    /// Listening: after the read, `bit 7,a`.
    pub const TEST_FOR_SAMPLES: f64 = 8.0;
    /// Not a request for this CPU: `jr z,0x0065` taken.
    pub const NOT_FOR_SAMPLES: f64 = 12.0;
    /// A request: `jr z` not taken, `cp 0xff`.
    pub const REQUEST: f64 = 14.0;
    /// The idle mark: `jr nz` not taken, `ld i,a`, `jr 0x0065`.
    pub const IDLE_MARK: f64 = 28.0;
    /// Not the idle mark: `jr nz` taken, `and 0x7f`.
    pub const NOT_IDLE: f64 = 19.0;
    /// A stop: `jr nz` not taken, `ld i,a`, `ld bc,0`, `jr 0x0065`.
    pub const STOP: f64 = 38.0;
    /// A sample: `jr nz` taken, `ld d,a`, `ld a,i`, `cp d`.
    pub const SAMPLE_REQUEST: f64 = 29.0;
    /// A new sample: `jr nz,0x008d` taken.
    pub const NEW_SAMPLE: f64 = 12.0;
    /// The sample already accepted: `jr nz` not taken.
    pub const SAME_SAMPLE: f64 = 7.0;
    /// After listening, to playing or resting: `bit 0,e`, `jr nz,0x007b`
    /// (taken for chip 1), `ld a,b`, `or c`, `jp nz`.
    pub const PLAY_OR_REST: [f64; 2] = [33.0, 38.0];

    /// Starting, to the chip-table lookup: `ld sp,hl`, `ld a,d`,
    /// `ld hl,0x01b1`, `add a,l`, `ld l,a`.
    pub const START: f64 = 28.0;
    /// A table lookup's `jr nc`: taken (12) unless the index crosses into
    /// the next 256-byte page, when it falls through to `inc h` (7 + 4).
    pub fn lookup(table: u16, index: u8) -> f64 {
        if (table & 0xff) + index as u16 >= 0x100 {
            11.0
        } else {
            12.0
        }
    }
    /// The chip-table test: `ld a,(hl)`, `ld h,a`, `ld a,e`, `and 1`, `cp h`.
    pub const CHIP_TEST: f64 = 26.0;
    /// Another chip's sample, back to playing or resting: `jr z` not taken,
    /// `ld hl,0`, `add hl,sp`, `jp 0x0065`.
    pub const OTHER_CHIP: f64 = 38.0;
    /// This chip's, to the bank-table lookup: `jr z` taken, `ld a,d`,
    /// `ld i,a`, `ld hl,0x01f1`, `add a,l`, `ld l,a`.
    pub const ACCEPT: f64 = 43.0;
    /// Taking the bank entry and testing for a fixed-ROM sample: `ld a,e`,
    /// `and 0x1f`, `or (hl)`, `ld e,a`, `ld a,d`, `ld bc,0x0231`, `cp 0x10`.
    pub const TAKE_BANK: f64 = 43.0;
    /// A fixed-ROM sample: `jr c,0x00f3` taken.
    pub const FIXED_SAMPLE: f64 = 12.0;
    /// A banked sample, to its range: `jr c` not taken, `ld bc,0x8000`, then
    /// for each range passed `cp n` and `jr nc` taken, then for the
    /// sample's own range `cp n`, `jr nc` not taken, `sub n`, `jr 0x00f3`,
    /// or for the last range `sub 0x3e` alone.
    pub fn banked_sample(range: usize) -> f64 {
        let passed = range as f64 * 19.0;
        if range < super::table::RANGE_FIRSTS.len() - 1 {
            17.0 + passed + 33.0
        } else {
            17.0 + passed + 7.0
        }
    }
    /// The pointer's address: `add a,a`, `add a,c`, `ld c,a`, and `jr nc`
    /// taken. The add never carries (the largest index, 0x41, doubled is
    /// 0x82, and the fixed table's 0x31 plus 0x1e is 0x4f), so its `inc b`
    /// never runs and is left out.
    pub const POINTER_ADDRESS: f64 = 24.0;
    /// To the bank select: `ld a,e`, `rlca` three times, `and 7`.
    pub const TO_BANK_SELECT: f64 = 23.0;
    /// Reading the pointer and the length, and flagging the high nibble:
    /// `ld a,(bc)`, `ld l,a`, `inc bc`, `ld a,(bc)`, `ld h,a`, `ld b,(hl)`,
    /// `inc hl`, `ld c,(hl)`, `inc hl`, `set 4,e`, `bit 0,e`, `jp nz,0x0161`.
    pub const READ_HEADER: f64 = 80.0;

    /// Playing, after the bank select: `bit 4,e`.
    pub const TEST_NIBBLE: f64 = 8.0;
    /// The high nibble: `jr nz` taken, `ld a,(hl)`, `rrca` four times,
    /// `and 0x0f`, `or 0x40`.
    pub const HIGH_NIBBLE: f64 = 49.0;
    /// The low nibble: `jr nz` not taken, `ld a,(hl)`, `and 0x0f`, `or 0x40`.
    pub const LOW_NIBBLE: f64 = 28.0;
    /// After the high nibble: `res 4,e`.
    pub const AFTER_HIGH: f64 = 8.0;
    /// After the low nibble: `inc hl`, `dec bc`, `set 4,e`.
    pub const AFTER_LOW: f64 = 20.0;
}

/// The wait loop, entered at T-state `idle_at`: the T-state at which it
/// takes an interrupt requested at `request` (see the module doc), at least
/// one lap after it was entered. The interrupt response follows.
///
/// ROM: audio2 0x0028..0x002b (pass 2)
fn accept_time(idle_at: f64, request: f64) -> f64 {
    let first = idle_at + cost::WAIT_LAP;
    let laps = ((request.floor() - first) / cost::WAIT_LAP).ceil().max(0.0);
    first + cost::WAIT_LAP * laps
}

/// The handler's clock: `t` is the T-state at which the next original
/// instruction would start; `tick` the interrupt being handled.
struct Clock {
    t: f64,
    tick: u64,
}

impl Clock {
    fn spend(&mut self, t_states: f64) {
        self.t += t_states;
    }

    /// A port write, its I/O 4 T-states before its instruction's end.
    fn write(&mut self, port: u8, data: u8, out: &mut impl FnMut(PortWrite)) {
        self.t += cost::IO;
        out(PortWrite {
            tick: self.tick,
            port,
            data,
            t: (self.t - IO_LEAD) / CLOCK_HZ,
        });
    }

    /// A latch read, its I/O 4 T-states before its instruction's end.
    fn read_latch(&mut self, latch: &mut impl FnMut(f64) -> u8) -> u8 {
        self.t += cost::IO;
        latch((self.t - IO_LEAD) / CLOCK_HZ)
    }
}

impl SamplesCpu {
    /// Power-on: no sample accepted (0), both chips held in reset, both
    /// voices idle and listening in three services, voice 0 on chip 0 and
    /// voice 1 on chip 1. Voice 1 is current, so the first interrupt
    /// switches to voice 0.
    ///
    /// ROM: audio2 0x0000..0x0028 (pass 2)
    pub fn power_on(out: &mut impl FnMut(PortWrite)) -> Self {
        let mut c = Clock { t: 0.0, tick: 0 };
        c.spend(cost::POWER_ON_TO_FIRST_RESET);
        c.write(0, CHIP_RESET, out);
        c.spend(cost::POWER_ON_TO_SECOND_RESET);
        c.write(1, CHIP_RESET, out);
        c.spend(cost::POWER_ON_TO_WAIT);
        SamplesCpu {
            voices: [Voice::idle(0), Voice::idle(1)],
            steps: [Step::Listen; 2],
            current: 1,
            last_accepted: 0,
            bank: 0,
            tick: 0,
            idle_at: c.t,
        }
    }

    /// Interrupts taken so far.
    pub fn ticks(&self) -> u64 {
        self.tick
    }

    /// Take the next 8 kHz interrupt. `latch` reads the sound latch at a
    /// machine time in seconds; port writes go to `out`.
    pub fn interrupt(
        &mut self,
        rom: &SampleRom,
        latch: &mut impl FnMut(f64) -> u8,
        out: &mut impl FnMut(PortWrite),
    ) {
        self.tick += 1;
        let request = self.tick as f64 * CLOCK_HZ / TICK_HZ as f64;
        let mut c = Clock {
            t: accept_time(self.idle_at, request) + cost::INTERRUPT_RESPONSE,
            tick: self.tick,
        };
        if let Some(v) = self.switch_voice(&mut c) {
            match self.steps[self.chip(v) as usize] {
                Step::Listen => self.listen(v, rom, latch, out, &mut c),
                Step::Release => self.release_chip(v, out, &mut c),
                Step::Play => self.play_nibble(v, rom, out, &mut c),
            }
        }
        self.idle_at = c.t;
    }

    /// Switch to the other voice and count its wait down: the voice, if its
    /// wait has run out and its chip's step runs now.
    ///
    /// ROM: audio2 0x0038..0x0046 (pass 2)
    fn switch_voice(&mut self, c: &mut Clock) -> Option<usize> {
        c.spend(cost::SWITCH_VOICE);
        self.current ^= 1;
        let v = self.current;
        let voice = &mut self.voices[v];
        voice.wait = voice.wait.wrapping_sub(1);
        if voice.wait != 0 {
            c.spend(cost::STILL_WAITING);
            return None;
        }
        c.spend(cost::TO_STEP[self.chip(v) as usize]);
        Some(v)
    }

    /// The chip voice `v` drives.
    fn chip(&self, v: usize) -> u8 {
        self.voices[v].flags.chip
    }

    /// Set voice `v`'s next wait and its chip's next step, and go back to
    /// waiting.
    fn set_next_step(&mut self, v: usize, wait: u8, step: Step, c: &mut Clock) {
        c.spend(cost::SET_NEXT_STEP);
        self.voices[v].wait = wait;
        self.steps[self.chip(v) as usize] = step;
    }

    /// Take the chip out of reset with a 0 nibble; the first nibble follows
    /// two services later.
    ///
    /// ROM: audio2 0x011e..0x012b (pass 2); audio2 0x016e..0x017b (pass 2)
    fn release_chip(&mut self, v: usize, out: &mut impl FnMut(PortWrite), c: &mut Clock) {
        c.spend(cost::LOAD_CHIP_WRITE);
        c.write(self.chip(v), chip_nibble(0), out);
        self.set_next_step(v, WAIT_AFTER_RELEASE, Step::Play, c);
    }

    /// Read the latch and act on a request for this CPU, then play the next
    /// nibble or rest.
    ///
    /// ROM: audio2 0x0046..0x008d (pass 2)
    fn listen(
        &mut self,
        v: usize,
        rom: &SampleRom,
        latch: &mut impl FnMut(f64) -> u8,
        out: &mut impl FnMut(PortWrite),
        c: &mut Clock,
    ) {
        let value = c.read_latch(latch);
        c.spend(cost::TEST_FOR_SAMPLES);
        if value & LATCH_FOR_SAMPLES == 0 {
            c.spend(cost::NOT_FOR_SAMPLES);
        } else if value == LATCH_IDLE {
            c.spend(cost::REQUEST + cost::IDLE_MARK);
            self.last_accepted = LATCH_IDLE;
        } else {
            c.spend(cost::REQUEST + cost::NOT_IDLE);
            let sample = value & !LATCH_FOR_SAMPLES;
            if sample == 0 {
                // A stop: the voice's sample ends here.
                c.spend(cost::STOP);
                self.last_accepted = 0;
                self.voices[v].bytes_left = 0;
            } else {
                c.spend(cost::SAMPLE_REQUEST);
                self.voices[v].last_request = sample;
                if self.last_accepted != sample {
                    c.spend(cost::NEW_SAMPLE);
                    if self.start_sample(v, rom, sample, out, c) {
                        return;
                    }
                } else {
                    c.spend(cost::SAME_SAMPLE);
                }
            }
        }
        self.play_or_rest(v, rom, out, c);
    }

    /// After listening: play the next nibble if the voice has a sample,
    /// else hold its chip in reset and listen again three services later.
    fn play_or_rest(
        &mut self,
        v: usize,
        rom: &SampleRom,
        out: &mut impl FnMut(PortWrite),
        c: &mut Clock,
    ) {
        c.spend(cost::PLAY_OR_REST[self.chip(v) as usize]);
        if self.voices[v].bytes_left != 0 {
            self.play_nibble(v, rom, out, c);
        } else {
            c.spend(cost::LOAD_CHIP_WRITE);
            c.write(self.chip(v), CHIP_RESET, out);
            self.set_next_step(v, WAIT_AFTER_REST, Step::Listen, c);
        }
    }

    /// Start `sample` on voice `v` if the chip table gives it to the voice's
    /// chip: accept it, select its bank, read its address and length, and
    /// hold the chip in reset until the next service releases it. False if
    /// it is another chip's sample, which goes back to playing or resting.
    ///
    /// ROM: audio2 0x008d..0x011e (pass 2); audio2 0x0161..0x016e (pass 2)
    fn start_sample(
        &mut self,
        v: usize,
        rom: &SampleRom,
        sample: u8,
        out: &mut impl FnMut(PortWrite),
        c: &mut Clock,
    ) -> bool {
        c.spend(cost::START + cost::lookup(table::CHIP, sample) + cost::CHIP_TEST);
        if rom.table_entry(table::CHIP, sample) != self.chip(v) {
            c.spend(cost::OTHER_CHIP);
            return false;
        }
        c.spend(cost::ACCEPT);
        self.last_accepted = sample;
        c.spend(cost::lookup(table::BANK, sample) + cost::TAKE_BANK);
        self.voices[v].take_bank_entry(rom.table_entry(table::BANK, sample));
        let pointer_at = if sample < table::RANGE_FIRSTS[0] {
            c.spend(cost::FIXED_SAMPLE);
            table::FIXED_POINTERS + 2 * sample as u16
        } else {
            let range = table::RANGE_FIRSTS[1..]
                .iter()
                .take_while(|&&s| sample >= s)
                .count();
            c.spend(cost::banked_sample(range));
            table::BANKED_POINTERS + 2 * (sample - table::RANGE_FIRSTS[range]) as u16
        };
        c.spend(cost::POINTER_ADDRESS + cost::TO_BANK_SELECT);
        self.bank = self.voices[v].flags.bank;
        c.write(BANK_PORT, self.bank, out);
        c.spend(cost::READ_HEADER);
        let address = rom.pointer(self.bank, pointer_at);
        let length = u16::from_be_bytes([
            rom.read(self.bank, address),
            rom.read(self.bank, address.wrapping_add(1)),
        ]);
        let voice = &mut self.voices[v];
        voice.read_at = address.wrapping_add(2);
        voice.bytes_left = length;
        voice.flags.high_nibble_next = true;
        c.spend(cost::LOAD_CHIP_WRITE);
        c.write(self.chip(v), CHIP_RESET, out);
        self.set_next_step(v, WAIT_AFTER_START, Step::Release, c);
        true
    }

    /// Play voice `v`'s next nibble, the high one of each byte first.
    ///
    /// **Quirk** (kept deliberately): only listening tests whether the
    /// sample has bytes left, and the step after a release plays without
    /// listening. So a sample of length 0 still plays one nibble, the high
    /// one of the byte after its header.
    ///
    /// ROM: audio2 0x012b..0x0161 (pass 2); audio2 0x017b..0x01b1 (pass 2)
    fn play_nibble(
        &mut self,
        v: usize,
        rom: &SampleRom,
        out: &mut impl FnMut(PortWrite),
        c: &mut Clock,
    ) {
        c.spend(cost::TO_BANK_SELECT);
        self.bank = self.voices[v].flags.bank;
        c.write(BANK_PORT, self.bank, out);
        c.spend(cost::TEST_NIBBLE);
        let byte = rom.read(self.bank, self.voices[v].read_at);
        let high = self.voices[v].flags.high_nibble_next;
        c.spend(if high {
            cost::HIGH_NIBBLE
        } else {
            cost::LOW_NIBBLE
        });
        let nibble = if high { byte >> 4 } else { byte & 0x0f };
        c.write(self.chip(v), chip_nibble(nibble), out);
        let voice = &mut self.voices[v];
        if high {
            c.spend(cost::AFTER_HIGH);
        } else {
            c.spend(cost::AFTER_LOW);
            voice.read_at = voice.read_at.wrapping_add(1);
            voice.bytes_left = voice.bytes_left.wrapping_sub(1);
        }
        voice.flags.high_nibble_next = !high;
        self.set_next_step(v, WAIT_AFTER_NIBBLE, Step::Listen, c);
    }
}

/// The RAM projection of the ADPCM program (docs/reference/ram-projection.md):
/// the translation's state written back into the original's layout, so tests
/// compare it with MAME however the translation comes to hold it. The program
/// has no RAM; its state is the Z80's registers and the bank latch. Only test
/// code turns this on (feature `projection`); the game never reads it.
#[cfg(feature = "projection")]
pub mod projection {
    use super::{SamplesCpu, Step, Voice};

    /// One register set (F aside: the translation holds no flags).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Set {
        pub a: u8,
        pub b: u8,
        pub c: u8,
        pub d: u8,
        pub e: u8,
        pub h: u8,
        pub l: u8,
    }

    /// The registers the translation holds: the main and the alternate set,
    /// each a channel by its E bit 0, and the channels' continuations.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Machine {
        pub main: Set,
        pub alt: Set,
        /// Channel 0's continuation.
        pub ix: u16,
        /// Channel 1's continuation.
        pub iy: u16,
        /// The last accepted command, shared.
        pub i: u8,
    }

    /// The program's whole state, in the original's layout.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Projection {
        pub machine: Machine,
        /// The bank register: port 2's latch, the window at 0x8000.
        pub bank: u8,
    }

    /// The address chip `chip`'s step resumes at: IX for chip 0, IY for
    /// chip 1.
    pub(super) fn resume(chip: usize, step: Step) -> u16 {
        match step {
            Step::Listen => 0x0046,
            Step::Release => [0x011e, 0x016e][chip],
            Step::Play => [0x012b, 0x017b][chip],
        }
    }

    /// The step chip `chip` resumes at `at`.
    #[cfg(feature = "seam")]
    pub(super) fn step(chip: usize, at: u16) -> Result<Step, String> {
        [Step::Listen, Step::Release, Step::Play]
            .into_iter()
            .find(|&s| resume(chip, s) == at)
            .ok_or_else(|| format!("{at:#06x} is not a step of chip {chip}"))
    }

    /// A voice as the original's register set holds it: A the wait, BC the
    /// bytes left, D the last request, E the flags, HL the read address.
    fn set(v: &Voice) -> Set {
        let [b, c] = v.bytes_left.to_be_bytes();
        let [h, l] = v.read_at.to_be_bytes();
        Set {
            a: v.wait,
            b,
            c,
            d: v.last_request,
            e: v.flags.to_byte(),
            h,
            l,
        }
    }

    /// A register set as a voice.
    #[cfg(feature = "seam")]
    pub(super) fn voice(s: Set) -> Voice {
        Voice {
            wait: s.a,
            bytes_left: u16::from_be_bytes([s.b, s.c]),
            last_request: s.d,
            flags: super::VoiceFlags::from_byte(s.e),
            read_at: u16::from_be_bytes([s.h, s.l]),
        }
    }

    /// The registers: the main set is the voice the last interrupt switched
    /// to, the alternate set the other; IX and IY each chip's step; I the
    /// last sample accepted.
    pub(super) fn machine(cpu: &SamplesCpu) -> Machine {
        let v = cpu.current;
        Machine {
            main: set(&cpu.voices[v]),
            alt: set(&cpu.voices[1 - v]),
            ix: resume(0, cpu.steps[0]),
            iy: resume(1, cpu.steps[1]),
            i: cpu.last_accepted,
        }
    }

    impl SamplesCpu {
        /// The projection, between interrupts: the registers as the Z80
        /// holds them in the idle loop. The main set is the one the last
        /// interrupt switched to.
        pub fn project(&self) -> Projection {
            Projection {
                machine: machine(self),
                bank: self.bank,
            }
        }
    }
}

/// The differential harness's view of the translation (`crates/sf-z80-diff`):
/// run one translated routine from the machine's registers, as the original
/// holds them, and report what it did in the original's terms. Only the
/// harness turns this on (feature `seam`).
#[cfg(feature = "seam")]
pub mod seam {
    use super::projection::{machine, resume, step, voice};
    pub use super::projection::{Machine, Set};
    use super::{accept_time, cost, Clock, PortWrite, SampleRom, SamplesCpu, CLOCK_HZ, IO_LEAD};

    /// What a routine did.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Run {
        pub machine: Machine,
        /// The registers of `machine` the routine gives values to, by the
        /// harness's names; the others it leaves as they were.
        pub held: &'static [&'static str],
        /// The bank register (port 2's latch) afterwards.
        pub bank: u8,
        /// Each port write: port, data, and the T-state at which the `out`
        /// ends, counted from the routine's first instruction.
        pub writes: Vec<(u8, u8, u64)>,
        /// The T-state at which each latch read (`in a,(1)`) ends.
        pub reads: Vec<u64>,
        /// Where the routine went on: the idle loop (0x0028), a
        /// continuation, or back into the poll (0x0065).
        pub exit: u16,
        /// T-states from the routine's first instruction to its exit.
        pub t_states: u64,
    }

    /// The translated routines, covering the whole program.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Routine {
        /// 0x0000: power-on, up to the idle loop.
        PowerOn,
        /// 0x0038: switch sets, count down, dispatch.
        Dispatch,
        /// 0x0046: poll the latch, then start, play or idle.
        Poll,
        /// 0x008d: start the command in D, or return to the poll (0x0065).
        Start,
        /// 0x011e / 0x016e: release the chip from reset.
        Release,
        /// 0x012b / 0x017b: output one nibble.
        Play,
    }

    impl Routine {
        /// The routine's first instruction when channel `n` runs it.
        pub fn entry(self, n: usize) -> u16 {
            match self {
                Routine::PowerOn => 0x0000,
                Routine::Dispatch => 0x0038,
                Routine::Poll => 0x0046,
                Routine::Start => 0x008d,
                Routine::Release => [0x011e, 0x016e][n],
                Routine::Play => [0x012b, 0x017b][n],
            }
        }
    }

    const ALL: &[&str] = &[
        "A", "B", "C", "D", "E", "H", "L", "A'", "B'", "C'", "D'", "E'", "H'", "L'", "IX", "IY",
        "I",
    ];
    /// Power-on sets A, BC, E, IX, IY and I and leaves D, HL and SP alone.
    const POWER_ON: &[&str] = &["A", "B", "C", "E", "A'", "B'", "C'", "E'", "IX", "IY", "I"];

    /// The continuations a channel can hold: its IX or IY is one of these.
    pub fn continuations(n: usize) -> [u16; 3] {
        [0x0046, [0x011e, 0x016e][n], [0x012b, 0x017b][n]]
    }

    /// Run `routine` from `m` with the bank register at `bank`. Latch reads
    /// return `latch` in order (0xff past its end).
    pub fn run(
        routine: Routine,
        m: Machine,
        bank: u8,
        rom: &SampleRom,
        latch: &[u8],
    ) -> Result<Run, String> {
        let mut writes = Vec::new();
        let mut out = |w: PortWrite| writes.push((w.port, w.data, at(w.t)));
        if routine == Routine::PowerOn {
            let cpu = SamplesCpu::power_on(&mut out);
            return Ok(Run {
                machine: machine(&cpu),
                held: POWER_ON,
                bank: cpu.bank,
                writes,
                reads: Vec::new(),
                exit: 0x0028,
                t_states: cpu.idle_at.round() as u64,
            });
        }
        // The main set is voice 0 here; which chip it drives, E bit 0 says.
        let n = 0;
        let mut cpu = SamplesCpu {
            voices: [voice(m.main), voice(m.alt)],
            steps: [step(0, m.ix)?, step(1, m.iy)?],
            current: n,
            last_accepted: m.i,
            bank,
            ..SamplesCpu::default()
        };
        let mut reads = Vec::new();
        let mut values = latch.iter().copied();
        let mut read = |t: f64| {
            reads.push(at(t));
            values.next().unwrap_or(0xff)
        };
        let mut c = Clock { t: 0.0, tick: 0 };
        let exit = match routine {
            Routine::PowerOn => unreachable!(),
            Routine::Dispatch => match cpu.switch_voice(&mut c) {
                Some(v) => {
                    let chip = cpu.chip(v) as usize;
                    resume(chip, cpu.steps[chip])
                }
                None => 0x0028,
            },
            Routine::Poll => {
                cpu.listen(n, rom, &mut read, &mut out, &mut c);
                0x0028
            }
            Routine::Start => {
                let sample = cpu.voices[n].last_request;
                if cpu.start_sample(n, rom, sample, &mut out, &mut c) {
                    0x0028
                } else {
                    0x0065
                }
            }
            Routine::Release => {
                cpu.release_chip(n, &mut out, &mut c);
                0x0028
            }
            Routine::Play => {
                cpu.play_nibble(n, rom, &mut out, &mut c);
                0x0028
            }
        };
        Ok(Run {
            machine: machine(&cpu),
            held: ALL,
            bank: cpu.bank,
            writes,
            reads,
            exit,
            t_states: c.t.round() as u64,
        })
    }

    /// The idle loop entered at T-state 0 and an interrupt requested at
    /// T-state `request`: the T-state at which 0x0038 starts (the request
    /// accepted at the end of a `jr`, then the IM 1 response).
    pub fn idle(request: u64) -> u64 {
        (accept_time(0.0, request as f64) + cost::INTERRUPT_RESPONSE).round() as u64
    }

    /// The T-state at which an I/O instruction ends, from the time of its
    /// I/O in seconds.
    fn at(t: f64) -> u64 {
        (t * CLOCK_HZ + IO_LEAD).round() as u64
    }
}
