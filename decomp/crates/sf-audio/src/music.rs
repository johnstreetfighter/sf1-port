//! The music CPU's program, lifted with its timing (pass 2).
//!
//! The first Z80 (`audiocpu`, sf-02.7k; RAM 0xc000-0xc7ff; 3.579545 MHz,
//! the YM2151's clock) drives the YM2151. Its main loop only idles; all
//! work happens in the interrupt the YM2151's timers raise:
//!
//! - **Timer A** (0x356 = 856: 168 x 64 clocks, 3.0 ms): re-armed, then
//!   the two sound-effect players ([`effects`]) and the music sequencer
//!   ([`sequencer`]).
//! - **Timer B** (0xf2: 4.0 ms): re-armed, then the command intake
//!   ([`intake`]), which polls the sound latch.
//! - The NMI the main CPU pulses with each latch write copies the latch to
//!   RAM.
//!
//! **Timing is part of the behavior.** The handler runs with interrupts
//! disabled; loading patches for several channels takes longer than timer
//! A's period, so later expiries wait and two of them can coalesce into one
//! pending flag: the original loses those sequencer ticks (14 in the
//! bounded phrase). The lift therefore keeps the CPU's clock. Every block
//! spends the T-states of the original instructions it stands for (taken
//! and not-taken costs on conditional branches; [`cost`] names each), chip accesses happen at their instruction's memory cycle,
//! the chip write polls the busy flag as the original does, and NMIs are
//! taken between blocks. One T-state is one chip clock.
//!
//! The state lives in RAM in the original's packed layout ([`layout`] says
//! why), through named record handles. Each function names the routine it
//! stands for in its `ROM:` line, and the differential tests
//! (`sf-z80-diff`) still run the original routines against it through
//! [`seam`].

use std::collections::BTreeSet;

/// Count a branch the RAM can't show was reached, for the tests that prove a
/// run reached it. The game keeps no count.
macro_rules! observe {
    ($cpu:ident.$what:ident $op:tt $value:expr) => {
        #[cfg(feature = "projection")]
        {
            $cpu.observations.$what $op $value;
        }
    };
}

mod arithmetic;
mod chip;
mod cost;
mod effects;
mod intake;
pub mod layout;
mod levels;
#[cfg(feature = "projection")]
pub mod projection;
#[cfg(feature = "seam")]
pub mod seam;
mod sequencer;

pub use layout::STACK_SPACE;
use layout::{global, reg, Channel, RAM_SIZE, RAM_START};

/// The music CPU's view of the rest of the machine, all at chip clock `t`.
pub trait MusicBus {
    /// Read the YM2151 status port (0xe001).
    fn status(&mut self, t: u64) -> u8;
    /// Write the YM2151 address (port 0, 0xe000) or data (port 1) port.
    fn write(&mut self, t: u64, port: u8, data: u8);
    /// Read the sound latch (0xc800).
    fn latch(&mut self, t: u64) -> u8;
    /// Take the next NMI if one is due at or before `t` (returns its time).
    fn take_nmi(&mut self, t: u64) -> Option<u64>;
}

/// The YM2151's interrupt line, as the idle loop sees it.
pub trait Timers {
    /// Bring the chip up to clock `t`.
    fn sync(&mut self, t: u64);
    /// Whether the chip requests the interrupt at `t`.
    fn irq_at(&mut self, t: u64) -> bool;
}

/// T-states from an instruction's start to the start of its memory cycle:
/// a 13-T-state absolute load (`ld a,(nn)`: fetch 4, two operand reads 6,
/// the access in the last 3) and a 7-T-state indirect access (`ld a,(bc)`:
/// fetch 4, the access in the last 3). The pinned MAME stamps a bus access
/// at its cycle's start; the music stops' windows showed the value matters
/// beyond the fitted idle phase: with 5 here, handlers the reference
/// accepts within one clock of a timer's deadline came one idle-loop lap
/// late.
const ABSOLUTE_ACCESS: u64 = 10;
const INDIRECT_ACCESS: u64 = 4;

/// Reached branches that RAM alone cannot distinguish.
#[cfg(feature = "projection")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MusicObservations {
    /// Music writes and key-offs skipped because an effect owns the channel.
    pub owned_skips: u64,
    /// Effect slide steps whose signed step is zero.
    pub zero_slides: u64,
    /// Bitset of latch commands active when a zero slide was reached.
    pub zero_slide_commands: u64,
    /// Repeated commands other than 0xff, ignored.
    pub repeated_cmd_ignores: u64,
    /// Tunes started at the current tune's priority.
    pub tune_equal_priority: u64,
    /// Tunes started at a higher priority, saving the current tune.
    pub tune_higher_priority_saves: u64,
    /// Lower-priority tunes loaded into the saved slot.
    pub tune_lower_priority_saved_loads: u64,
    /// Saved tunes resumed.
    pub saved_pops: u64,
    /// Saved tunes discarded.
    pub saved_discards: u64,
}

/// Fault injection for negative control verification of tune
/// priority comparisons and the saved-tune copy.
#[cfg(feature = "projection")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MusicFault {
    /// Swap the priority comparison (cur < c <-> cur > c).
    pub swap_priority_comparison: bool,
    /// Drop the copy of the current tune into the saved slot.
    pub drop_saved_copy: bool,
}

/// Where the original runs off its program: it takes data for code, or its
/// own stack for data. There is no program there to translate, so the
/// translation reports the place and drops what it was doing. None of the
/// 64 commands in the original's table leads to one (`crates/sf-audio-check`,
/// tests/off_the_program.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunsOff {
    /// A special command past the seven in its table: the original jumps to
    /// an address it reads from tune data.
    SpecialCommand,
    /// An effect's opcode past the six in its table: the original jumps to
    /// an address it reads from the code after the table.
    EffectOpcode,
    /// A tune's stream that has run into the stack: the original reads its
    /// own return addresses as notes.
    TuneStream,
    /// An effect's stream that has run into the stack.
    EffectStream,
    /// A tune that ends directly inside double speed: the original returns
    /// to an address it put on the stack as a loop counter.
    TuneEnd,
}

impl RunsOff {
    /// The original's routine that does it.
    pub const fn address(self) -> u16 {
        match self {
            RunsOff::SpecialCommand => 0x02a5,
            RunsOff::EffectOpcode => 0x0e62,
            RunsOff::TuneStream => 0x0a1a,
            RunsOff::EffectStream => 0x0fa0,
            RunsOff::TuneEnd => 0x09e7,
        }
    }
}

impl std::fmt::Display for RunsOff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self {
            RunsOff::SpecialCommand => "a special command past the end of its table",
            RunsOff::EffectOpcode => "an effect opcode past the end of its table",
            RunsOff::TuneStream => "a tune read from the stack",
            RunsOff::EffectStream => "an effect read from the stack",
            RunsOff::TuneEnd => "a tune ended inside double speed",
        };
        write!(f, "{what} ({:#06x})", self.address())
    }
}

/// How the timer interrupt's handler ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handled {
    /// At its `ei`; `reti` follows.
    Ei,
    /// At its `ei`, with an NMI taken in the `ei` (see
    /// [`MusicCpu::interrupt`]).
    NmiAfterEi,
    /// Opcode 0xa restarted the program: power-on ran and the CPU is at the
    /// idle loop, with no `reti` to come.
    Restarted,
}

/// The music CPU: RAM, program ROM, and clock.
pub struct MusicCpu {
    rom: Vec<u8>,
    ram: Vec<u8>,
    /// The clock (chip clocks) the CPU has reached.
    pub t: u64,
    /// Where the original would have run off its program so far.
    pub ran_off: BTreeSet<RunsOff>,
    /// The first of them; past it the translation no longer follows the
    /// original.
    pub first_ran_off: Option<RunsOff>,
    /// Reached branches observed.
    #[cfg(feature = "projection")]
    pub observations: MusicObservations,
    /// The fault a negative control makes.
    #[cfg(feature = "projection")]
    pub fault: MusicFault,
}

impl MusicCpu {
    /// From the program ROM (sf-02.7k) and a RAM image (0xc000-0xc7ff, e.g.
    /// a reference checkpoint's `ram_*_music.bin`).
    pub fn new(rom: Vec<u8>, ram: Vec<u8>) -> Self {
        assert_eq!(ram.len(), RAM_SIZE, "a music RAM image is 2 KiB");
        MusicCpu {
            rom,
            ram,
            t: 0,
            ran_off: BTreeSet::new(),
            first_ran_off: None,
            #[cfg(feature = "projection")]
            observations: MusicObservations::default(),
            #[cfg(feature = "projection")]
            fault: MusicFault::default(),
        }
    }

    /// The NMI: the latch copied to RAM. The caller spends the acceptance.
    /// Its cost is added directly: an NMI is not taken inside another.
    ///
    /// ROM: audiocpu 0x0066..0x0070 (pass 2)
    pub fn nmi(&mut self, bus: &mut impl MusicBus) {
        self.t += cost::nmi::ENTER;
        let command = bus.latch(self.t + ABSOLUTE_ACCESS);
        self.t += cost::nmi::READ_LATCH;
        self.set_byte(global::NMI_COPY, command);
        self.t += cost::nmi::LEAVE;
    }

    // ---- clock and memory ----------------------------------------------

    /// Spend `t_states`; NMIs that came due are taken after the block.
    fn spend(&mut self, bus: &mut impl MusicBus, t_states: u64) {
        self.t += t_states;
        while bus.take_nmi(self.t).is_some() {
            self.t += cost::NMI_ACCEPT;
            self.nmi(bus);
        }
    }

    /// The byte at `at` in the memory map: ROM, RAM, or 0xff past both.
    fn byte(&self, at: u16) -> u8 {
        match at {
            0x0000..=0xbfff => self.rom.get(at as usize).copied().unwrap_or(0xff),
            _ if self.in_ram(at) => self.ram[(at - RAM_START) as usize],
            _ => 0xff,
        }
    }

    fn set_byte(&mut self, at: u16, value: u8) {
        if self.in_ram(at) {
            self.ram[(at - RAM_START) as usize] = value;
        }
    }

    fn in_ram(&self, at: u16) -> bool {
        (RAM_START..RAM_START + RAM_SIZE as u16).contains(&at)
    }

    /// A big-endian word, as the program keeps its pointers and counters.
    fn word(&self, at: u16) -> u16 {
        u16::from_be_bytes([self.byte(at), self.byte(at.wrapping_add(1))])
    }

    fn set_word(&mut self, at: u16, value: u16) {
        let [high, low] = value.to_be_bytes();
        self.set_byte(at, high);
        self.set_byte(at.wrapping_add(1), low);
    }

    /// A little-endian word: the command table's entries.
    fn word_le(&self, at: u16) -> u16 {
        u16::from_le_bytes([self.byte(at), self.byte(at.wrapping_add(1))])
    }

    fn update(&mut self, at: u16, f: impl FnOnce(u8) -> u8) -> u8 {
        let value = f(self.byte(at));
        self.set_byte(at, value);
        value
    }

    fn fill(&mut self, from: u16, len: u16, value: u8) {
        for i in 0..len {
            self.set_byte(from + i, value);
        }
    }

    fn copy(&mut self, from: u16, to: u16, len: u16) {
        for i in 0..len {
            let value = self.byte(from + i);
            self.set_byte(to + i, value);
        }
    }

    fn has_stream(&self, channel: Channel) -> bool {
        self.word(channel.at(Channel::STREAM)) != 0
    }

    /// The ownership bits move to the next channel.
    fn rotate_owned(&mut self) {
        self.update(global::OWNED, |owned| owned.rotate_left(1));
    }

    /// Record that the original runs off its program here.
    fn runs_off(&mut self, at: RunsOff) {
        self.ran_off.insert(at);
        self.first_ran_off.get_or_insert(at);
    }

    /// `table[index]`, looked up by `rst 0x20`.
    ///
    /// ROM: audiocpu 0x0020..0x0027 (pass 2)
    fn lookup(&mut self, bus: &mut impl MusicBus, table: u16, index: u8) -> u8 {
        self.spend(bus, cost::lookup(table, index));
        self.byte(table.wrapping_add(index as u16))
    }

    /// The table jump of `rst 0x30` (and its `rst 0x28` and `rst 0x18`). Its tables
    /// (0x02a7, 0x0863, 0x0e69) follow their `rst` in ROM, and the callers
    /// match on the entry. The command intake uses `rst 0x28` alone.
    ///
    /// ROM: audiocpu 0x0018..0x001e (pass 2); audiocpu 0x0028..0x002f (pass 2); audiocpu 0x0030..0x0034 (pass 2)
    fn table_jump(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::table_jump::JUMP_THROUGH);
    }

    // ---- power-on --------------------------------------------------------

    /// Reset: the RAM cleared, every channel muted and keyed off, the timers
    /// stopped, timer A loaded, a delay, timer B loaded, then into the idle
    /// loop. From reset at clock 0 the first chip write lands at clock
    /// 43,213, as in the reference. Leaves `t` at the idle loop's first
    /// `ei`.
    ///
    /// ROM: audiocpu 0x0000..0x0009 (pass 2); audiocpu 0x0070..0x009d (pass 2)
    pub fn power_on(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::power_on::RESET);
        self.spend(bus, cost::power_on::CLEAR_RAM);
        self.ram.fill(0);
        self.spend(bus, cost::power_on::TO_MUTES);
        for channel in (0..layout::CHANNELS).rev() {
            self.spend(bus, cost::power_on::EACH_CHANNEL);
            self.mute(bus, channel);
            self.spend(bus, cost::power_on::NEXT_CHANNEL + cost::branch_if(channel > 0));
        }
        self.spend(bus, cost::power_on::TO_KEY_OFFS);
        for channel in (0..layout::CHANNELS).rev() {
            self.spend(bus, cost::power_on::EACH_CHANNEL);
            self.key_off(bus, channel);
            self.spend(bus, cost::power_on::NEXT_CHANNEL + cost::branch_if(channel > 0));
        }
        self.spend(bus, cost::power_on::TO_STOP_TIMERS);
        self.chip_write(bus, reg::TIMER_CONTROL, 0x00);
        self.spend(bus, cost::power_on::TO_TIMER_A);
        self.rearm_timer_a(bus);
        self.spend(bus, cost::power_on::DELAY);
        self.spend(bus, cost::CALL);
        self.rearm_timer_b(bus);
        self.spend(bus, cost::JUMP);
    }

    // ---- interrupts ------------------------------------------------------

    /// The idle loop (`ei`, `jr 0x0009`), through clock `end`. NMIs are
    /// taken between its two instructions. The chip's interrupt is taken at
    /// the end of `jr`, since `ei` shadows the instruction after it; or at
    /// `jr`'s start when an NMI was taken after `ei`, because the NMI's
    /// `retn` ends the shadow. The same rule inside a timer handler can
    /// defer its outer `reti` until a nested chain of interrupts unwinds. A
    /// request still pending after `reti` is accepted at once while the
    /// clock is before `chain_end`: the batch runners stop at their end, and
    /// the frame-end RAM audit, which resumes the loop later, passes
    /// `u64::MAX`, so a chain is never cut where a longer run would continue
    /// it. The loop stops only at its top, so a later call resumes it
    /// exactly.
    ///
    /// ROM: audiocpu 0x0009..0x000c (pass 2)
    pub fn idle(&mut self, bus: &mut (impl MusicBus + Timers), end: u64, chain_end: u64) {
        // An interrupt accepted after an NMI at a handler's `ei` runs before
        // that handler's `reti`; the outer returns are kept across the chain.
        let mut deferred_reti = 0u32;
        while self.t < end {
            self.t += cost::idle::ENABLE;
            if self.take_nmis(bus) && self.take_irqs(bus, chain_end, &mut deferred_reti) {
                continue;
            }
            self.t += cost::idle::LOOP;
            self.take_nmis(bus);
            self.take_irqs(bus, chain_end, &mut deferred_reti);
        }
    }

    /// The NMIs due now, each accepted and handled.
    fn take_nmis(&mut self, bus: &mut impl MusicBus) -> bool {
        let mut taken = false;
        while bus.take_nmi(self.t).is_some() {
            self.t += cost::NMI_ACCEPT;
            self.nmi(bus);
            taken = true;
        }
        taken
    }

    /// The timer interrupts due now, each accepted and handled, with the
    /// deferred `reti`s of a chain. True when a handler restarted the
    /// program: the CPU is at the idle loop's `ei` again, with a new stack,
    /// so the chain's `reti`s are gone.
    fn take_irqs(
        &mut self,
        bus: &mut (impl MusicBus + Timers),
        chain_end: u64,
        deferred_reti: &mut u32,
    ) -> bool {
        loop {
            bus.sync(self.t);
            if bus.irq_at(self.t) && self.t < chain_end {
                self.t += cost::IRQ_ACCEPT;
                let handled = self.interrupt(bus);
                bus.sync(self.t);
                match handled {
                    Handled::Restarted => {
                        *deferred_reti = 0;
                        return true;
                    }
                    Handled::NmiAfterEi if bus.irq_at(self.t) => *deferred_reti += 1,
                    _ => self.reti(bus),
                }
            } else if *deferred_reti > 0 && !bus.irq_at(self.t) {
                self.reti(bus);
                *deferred_reti -= 1;
            } else {
                return false;
            }
        }
    }

    /// The timer interrupt, from its first instruction (the caller spends
    /// the acceptance) through `ei`: timer A's work when its flag is set
    /// (status bit 0), then timer B's when its flag is (bit 1, read again
    /// after timer A's work), or timer B's alone. The caller finishes with
    /// [`Self::reti`] unless an NMI after `ei` leaves an interrupt pending:
    /// the NMI's `retn` ends the shadow and that interrupt is then accepted
    /// before `reti`.
    ///
    /// ROM: audiocpu 0x0038..0x0059 (pass 2)
    pub fn interrupt(&mut self, bus: &mut impl MusicBus) -> Handled {
        self.spend(bus, cost::interrupt::ENTER);
        let status = bus.status(self.t + INDIRECT_ACCESS);
        self.spend(bus, cost::interrupt::READ_STATUS);
        let mut timer_b = true;
        if status & 1 != 0 {
            self.spend(bus, cost::interrupt::TIMER_A);
            self.rearm_timer_a(bus);
            self.spend(bus, cost::CALL);
            self.effects_tick(bus);
            self.spend(bus, cost::CALL);
            if self.sequencer_tick(bus) {
                return Handled::Restarted;
            }
            self.spend(bus, cost::interrupt::AFTER_TIMER_A);
            let status = bus.status(self.t + INDIRECT_ACCESS);
            self.spend(bus, cost::interrupt::READ_STATUS);
            if status & 2 == 0 {
                self.spend(bus, cost::BRANCH);
                timer_b = false;
            } else {
                self.spend(bus, cost::NO_BRANCH);
            }
        } else {
            self.spend(bus, cost::BRANCH);
        }
        if timer_b {
            self.spend(bus, cost::CALL);
            self.rearm_timer_b(bus);
            self.spend(bus, cost::CALL);
            self.take_command(bus);
        }
        let end = self.t + cost::interrupt::ENABLE;
        self.spend(bus, cost::interrupt::ENABLE);
        if self.t != end {
            Handled::NmiAfterEi
        } else {
            Handled::Ei
        }
    }

    /// Return from the timer interrupt. An NMI can arrive in this block too;
    /// the pending timer interrupt then follows its `retn`.
    ///
    /// ROM: audiocpu 0x0059..0x005b (pass 2)
    pub fn reti(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::reti::RETURN);
    }

    /// Timer A = 0x356, loaded and its flag reset.
    ///
    /// ROM: audiocpu 0x00ca..0x00e2 (pass 2)
    fn rearm_timer_a(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::rearm_timer_a::LOAD_WRITE);
        self.chip_write(bus, reg::TIMER_A_HIGH, 0xd6);
        self.spend(bus, cost::rearm_timer_a::LOAD_WRITE);
        self.chip_write(bus, reg::TIMER_A_LOW, 0x00);
        self.spend(bus, cost::rearm_timer_a::LOAD_CONTROL);
        self.chip_write(bus, reg::TIMER_CONTROL, 0x1f);
        self.spend(bus, cost::RETURN);
    }

    /// Timer B = 0xf2, loaded and its flag reset.
    ///
    /// ROM: audiocpu 0x00e2..0x00fc (pass 2)
    fn rearm_timer_b(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::rearm_timer_b::LOAD_WRITE);
        self.chip_write(bus, reg::TIMER_B, 0xf2);
        self.spend(bus, cost::rearm_timer_b::LOAD_CONTROL);
        self.chip_write(bus, reg::TIMER_CONTROL, 0x2f);
        self.spend(bus, cost::RETURN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) struct NullBus;
    impl MusicBus for NullBus {
        fn status(&mut self, _t: u64) -> u8 {
            0
        }
        fn write(&mut self, _t: u64, _port: u8, _data: u8) {}
        fn latch(&mut self, _t: u64) -> u8 {
            0xff
        }
        fn take_nmi(&mut self, _t: u64) -> Option<u64> {
            None
        }
    }

    #[test]
    fn arithmetic_matches_the_routines() {
        let mut cpu = MusicCpu::new(vec![0; 0x8000], vec![0; 0x800]);
        let mut bus = NullBus;
        assert_eq!(cpu.multiply(&mut bus, 0x09, 0x30), 0x09 * 0x30);
        assert_eq!(cpu.multiply(&mut bus, 0xff, 0xff), 0xfe01);
        assert_eq!(cpu.divide(&mut bus, 1000, 255), (3, 235));
        assert_eq!(cpu.divide(&mut bus, 254, 255), (0, 254));
        assert_eq!(cpu.fraction(&mut bus, 235, 255), (235u32 * 256 / 255) as u8);
        assert_eq!(cpu.fraction(&mut bus, 0, 255), 0);
    }

    #[test]
    fn a_chip_write_costs_110_t_states_when_not_busy() {
        let mut cpu = MusicCpu::new(vec![0; 0x8000], vec![0; 0x800]);
        let mut bus = NullBus;
        cpu.chip_write(&mut bus, 0x20, 0x00);
        assert_eq!(cpu.t, 110);
    }
}
