//! The differential harness's view of the translation (ADR-0002): runs one
//! translated routine from a state given in the original's terms (registers
//! and the RAM image) and reports what it did in the same terms. Only the
//! harness turns this on (feature `seam`).

use super::layout::global;
use super::{Handled, MusicBus, MusicCpu, Timers};

/// The routines the harness checks, by their original entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Routine {
    /// 0x00fc: wait for the chip, then write register A = D.
    ChipWrite,
    /// 0x0066: the NMI handler.
    Nmi,
    /// 0x0000: power-on, to the idle loop.
    Boot,
    /// 0x0038: the timer interrupt's handler, through `reti`.
    Interrupt,
    /// 0x019d: the command intake.
    Commands,
    /// 0x03a7: the saved tune popped into the current slot (special
    /// command entry 5, and a tune's end).
    PopSaved,
    /// 0x0a9b: the two sound-effect players' ticks.
    Effects,
    /// 0x0424: one sequencer tick.
    Sequencer,
    /// 0x0117, 0x0138, 0x0a08: the routines no code calls.
    Div8,
    Ratio8,
    MuteCh,
}

impl Routine {
    pub fn entry(self) -> u16 {
        match self {
            Routine::ChipWrite => 0x00fc,
            Routine::Nmi => 0x0066,
            Routine::Boot => 0x0000,
            Routine::Interrupt => 0x0038,
            Routine::Commands => 0x019d,
            Routine::PopSaved => 0x03a7,
            Routine::Effects => 0x0a9b,
            Routine::Sequencer => 0x0424,
            Routine::Div8 => 0x0117,
            Routine::Ratio8 => 0x0138,
            Routine::MuteCh => 0x0a08,
        }
    }
}

/// The main register set and the index registers, as a routine finds
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Regs {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub ix: u16,
    pub iy: u16,
    /// A' and F', which `ex af,af'` brings in.
    pub a2: u8,
    pub f2: u8,
}

/// A chip or latch access, at the T-state its memory cycle starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// A read of the YM2151's status (0xe001).
    Status(u64),
    /// A read of the sound latch (0xc800).
    Latch(u64),
    /// A write of the YM2151's address (port 0, 0xe000) or data (port 1).
    Write { port: u8, data: u8, t: u64 },
}

/// What the translation did.
#[derive(Debug, Clone)]
pub struct Run {
    /// The RAM image afterwards (0xc000-0xc7ff).
    pub ram: Vec<u8>,
    /// The registers the translation holds at the exit, by name.
    pub held: Vec<(&'static str, u16)>,
    pub accesses: Vec<Access>,
    pub t_states: u64,
    /// Opcode 0xa restarted the program: the routine ended at the idle
    /// loop (0x0009) with SP 0xc800, not at its return.
    pub restarted: bool,
}

/// Gives back the reads the original made, in order, and records every
/// access. A read past the original's gets 0; the harness then finds
/// the extra access. No NMI arrives while a routine runs.
///
/// The translation asks for NMIs after every block it charges, so that
/// is where the budget is held: past [`BUDGET`] T-states the run is
/// abandoned. A routine the original never finishes (a stream that jumps
/// in a circle, which hangs the real CPU) never finishes here either.
struct Reads<'a> {
    status: std::slice::Iter<'a, u8>,
    latch: std::slice::Iter<'a, u8>,
    accesses: Vec<Access>,
}

/// The T-states after which a run is abandoned: more than the harness's
/// limit of 5,000,000 original instructions can take (at most 23 each).
pub const BUDGET: u64 = 5_000_000 * 23 + 1;

/// The unwinding that abandons a run.
struct OverBudget;

impl MusicBus for Reads<'_> {
    fn status(&mut self, t: u64) -> u8 {
        self.accesses.push(Access::Status(t));
        self.status.next().copied().unwrap_or(0)
    }
    fn write(&mut self, t: u64, port: u8, data: u8) {
        self.accesses.push(Access::Write { port, data, t });
    }
    fn latch(&mut self, t: u64) -> u8 {
        self.accesses.push(Access::Latch(t));
        self.latch.next().copied().unwrap_or(0)
    }
    fn take_nmi(&mut self, t: u64) -> Option<u64> {
        if t > BUDGET {
            std::panic::resume_unwind(Box::new(OverBudget));
        }
        None
    }
}

/// The idle loop's bus: the chip requests its interrupt from `request`
/// until the handler's first status read (at the handler's start + 18:
/// `di` 4, `ld bc,0xe001` 10, then `ld a,(bc)`'s memory cycle 4), which
/// it records; every read gives 0.
struct Idle {
    request: u64,
    handler: Option<u64>,
}

impl MusicBus for Idle {
    fn status(&mut self, t: u64) -> u8 {
        self.handler.get_or_insert(t - 18);
        0
    }
    fn write(&mut self, _t: u64, _port: u8, _data: u8) {}
    fn latch(&mut self, _t: u64) -> u8 {
        0
    }
    fn take_nmi(&mut self, _t: u64) -> Option<u64> {
        None
    }
}

impl Timers for Idle {
    fn sync(&mut self, _t: u64) {}
    fn irq_at(&mut self, t: u64) -> bool {
        self.handler.is_none() && t >= self.request
    }
}

/// The idle loop from its `ei` at T-state 0, with the chip's interrupt
/// requested at `request`: the T-state at which the handler's first
/// instruction starts.
pub fn idle(request: u64) -> u64 {
    let mut cpu = MusicCpu::new(vec![0; 0x8000], vec![0; 0x800]);
    let mut bus = Idle {
        request,
        handler: None,
    };
    cpu.idle(&mut bus, request + 64, u64::MAX);
    bus.handler.expect("the interrupt is taken")
}

/// Run `routine` from its first instruction (T-state 0) to its exit,
/// with `status` and `latch` the values the original read, in order.
pub fn run(
    routine: Routine,
    regs: &Regs,
    rom: &[u8],
    ram: Vec<u8>,
    status: &[u8],
    latch: &[u8],
) -> Result<Run, String> {
    let mut cpu = MusicCpu::new(rom.to_vec(), ram);
    let mut bus = Reads {
        status: status.iter(),
        latch: latch.iter(),
        accesses: Vec::new(),
    };
    // `resume_unwind` skips the panic hook, so an abandoned run prints
    // nothing.
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_routine(routine, regs, &mut cpu, &mut bus)
    }));
    // Where the original runs off its program is reported before anything else: past it
    // the translation does not follow the original, and may not finish.
    let ran_off = |cpu: &MusicCpu| {
        cpu.first_ran_off.map(|at| {
            format!(
                "{routine:?}: the original runs off its program at {:#06x}",
                at.address()
            )
        })
    };
    let (held, restarted) = match ran {
        Ok(done) => done,
        Err(e) if e.is::<OverBudget>() => {
            if let Some(e) = ran_off(&cpu) {
                return Err(e);
            }
            return Err(format!(
                "{routine:?}: the translation ran past its budget of {BUDGET} T-states"
            ));
        }
        Err(e) => std::panic::resume_unwind(e),
    };
    if let Some(e) = ran_off(&cpu) {
        return Err(e);
    }
    Ok(Run {
        ram: cpu.ram,
        held,
        accesses: bus.accesses,
        t_states: cpu.t,
        restarted,
    })
}

/// The translated routine itself: the registers it holds at its exit, and
/// whether the program restarted.
fn run_routine(
    routine: Routine,
    regs: &Regs,
    cpu: &mut MusicCpu,
    bus: &mut Reads,
) -> (Vec<(&'static str, u16)>, bool) {
    let bus = &mut *bus;
    let held = match routine {
        Routine::ChipWrite => {
            cpu.chip_write(bus, regs.a, regs.d);
            // BC is left at the data port. `pop af` restores A and F,
            // then `inc c` (C 0x00 -> 0x01) sets F to the
            // entry carry alone, and the final `push af` / `pop af`
            // keeps it.
            vec![("B", 0xe0), ("C", 0x01), ("F", (regs.f & 0x01) as u16)]
        }
        Routine::Nmi => {
            cpu.nmi(bus);
            vec![]
        }
        Routine::Boot => {
            cpu.power_on(bus);
            vec![]
        }
        Routine::Interrupt => {
            if cpu.interrupt(bus) == Handled::Restarted {
                return (vec![], true);
            }
            cpu.reti(bus);
            vec![]
        }
        Routine::Commands => {
            cpu.take_command(bus);
            vec![]
        }
        Routine::PopSaved => {
            cpu.resume_saved(bus);
            vec![]
        }
        Routine::Effects => {
            cpu.effects_tick(bus);
            vec![]
        }
        Routine::Sequencer => return (vec![], cpu.sequencer_tick(bus)),
        Routine::Div8 => {
            let (quotient, remainder) = cpu.divide_8(bus, regs.a, regs.b);
            // B is shifted back as it came; `dec h` (1 -> 0) leaves Z and N,
            // and the carry is the last step's borrow: set when the
            // quotient's last bit is 0.
            let f = 0x42 | u8::from(quotient & 1 == 0);
            vec![
                ("A", remainder as u16),
                ("F", f as u16),
                ("B", regs.b as u16),
                ("D", remainder as u16),
                ("H", quotient as u16),
            ]
        }
        Routine::Ratio8 => {
            let ratio = cpu.ratio_8(bus, regs.d, regs.b);
            if regs.d == 0 {
                // `or a` on 0: Z and even parity.
                vec![("A", 0), ("F", 0x44)]
            } else {
                let f = ratio_flags(regs.d, regs.b);
                vec![("A", ratio as u16), ("F", f as u16), ("B", 0)]
            }
        }
        Routine::MuteCh => {
            // 0x0a10 swaps in AF', loads the ownership bits and tests bit 7
            // (Z, H and P/V; S and bits 5 and 3 from it; the carry F' had),
            // then swaps back.
            let owned = cpu.byte(global::OWNED);
            let z = owned & 0x80 == 0;
            let f2 = (owned & 0xa8 & if z { 0x28 } else { 0xa8 })
                | if z { 0x44 } else { 0 }
                | 0x10
                | (regs.f2 & 1);
            let mut held = vec![("A'", owned as u16), ("F'", f2 as u16)];
            if cpu.music_mute(bus, regs.c) {
                held.push(("IY", 0x0a0c));
            } else {
                // The mute's last `add a,8`, after register 0x78 + C.
                let last = 0x78u8.wrapping_add(regs.c);
                held.extend([
                    ("A", last.wrapping_add(8) as u16),
                    ("F", add_flags(last, 8) as u16),
                    ("B", 0),
                    ("C", regs.c as u16),
                    ("D", 0x7f),
                ]);
            }
            held
        }
    };
    (held, false)
}

/// The flags 0x0138 leaves: its last step's, `sub d` when the step
/// subtracted, else `add a,d` after it (the routine's own registers: A the
/// running value, D the divisor).
fn ratio_flags(numerator: u8, divisor: u8) -> u8 {
    let mut rest = numerator;
    let mut flags = 0;
    for _ in 0..8 {
        rest <<= 1;
        let difference = rest.wrapping_sub(divisor);
        if rest < divisor {
            flags = add_flags(difference, divisor);
        } else {
            flags = sub_flags(rest, divisor);
            rest = difference;
        }
    }
    flags
}

/// The Z80's flags after `add a,y` from `x`.
fn add_flags(x: u8, y: u8) -> u8 {
    let (r, carry) = x.overflowing_add(y);
    (r & 0xa8)
        | if r == 0 { 0x40 } else { 0 }
        | if (x & 0x0f) + (y & 0x0f) > 0x0f {
            0x10
        } else {
            0
        }
        | if !(x ^ y) & (x ^ r) & 0x80 != 0 {
            0x04
        } else {
            0
        }
        | u8::from(carry)
}

/// The Z80's flags after `sub y` from `x`.
fn sub_flags(x: u8, y: u8) -> u8 {
    let r = x.wrapping_sub(y);
    (r & 0xa8)
        | if r == 0 { 0x40 } else { 0 }
        | if x & 0x0f < y & 0x0f { 0x10 } else { 0 }
        | if (x ^ y) & (x ^ r) & 0x80 != 0 {
            0x04
        } else {
            0
        }
        | 0x02
        | u8::from(x < y)
}
