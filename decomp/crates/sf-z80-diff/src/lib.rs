//! The differential harness for Z80 routines (ADR-0002).
//!
//! An original routine runs in a CPU emulator (the `z80` crate, used only
//! here) and
//! its Rust translation runs from the same synthesized starting state; what
//! each did must match:
//!
//! - the registers the translation holds, at the routine's exit;
//! - every other register, which must come out unchanged, except those a
//!   routine declares dead at its exit (with the reason) and R, the refresh
//!   counter, which no code of these programs reads;
//! - every port write: port, data, and the T-state at which the `out` ends;
//! - every memory write (the ADPCM CPU has no RAM, so there must be none);
//! - the T-states from the routine's first instruction to its exit.
//!
//! **Synthesized states.** Every register starts random (16 bits of a
//! seeded generator each, so any register a routine reads gets a value),
//! then a routine's preconditions, the invariants the program keeps (such
//! as "a routine entered by `jp (ix)` finds its own address in IX"), are
//! applied. Memory is synthesized from the routine's reads: the fixed
//! program ROM (its code and its tables) is the original's, and a byte of
//! the banked sample window gets a random value the first time the routine
//! reads it, kept for the rest of the run. Both sides then read the same
//! image, so the translation sees exactly the bytes the original read. `docs/reference/z80-differential.md` explains
//! the method and its limits.
//!
//! The harness needs the original program, so its tests skip without the
//! ROM set.

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt;

use z80::{Z80_io, Z80};

pub mod music;

/// The instruction starts of a code map (`tools/reference/coverage/code-*.txt`:
/// one instruction a line, address and length).
pub fn code_starts(code_map: &str) -> Vec<u16> {
    code_map
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| u16::from_str_radix(l.split_whitespace().next().unwrap(), 16).unwrap())
        .collect()
}

/// Check that every instruction of `covers` ran, and that none of `dead` did.
fn coverage(
    name: &str,
    starts: &[u16],
    covers: &[(u16, u16)],
    dead: &[(u16, &str)],
    ran: &std::collections::BTreeSet<u16>,
) -> Result<(), String> {
    if let Some((a, _)) = dead.iter().find(|(a, _)| ran.contains(a)) {
        return Err(format!("{name}: {a:#06x} is declared dead but ran"));
    }
    let unrun: Vec<String> = starts
        .iter()
        .copied()
        .filter(|a| covers.iter().any(|&(s, e)| (s..e).contains(a)))
        .filter(|a| !ran.contains(a) && !dead.iter().any(|(d, _)| d == a))
        .map(|a| format!("{a:#06x}"))
        .collect();
    if !unrun.is_empty() {
        return Err(format!("{name}: no state ran {}", unrun.join(", ")));
    }
    Ok(())
}

/// A seeded xorshift generator: the states are reproducible from the seed.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn byte(&mut self) -> u8 {
        (self.next_u64() >> 24) as u8
    }

    pub fn word(&mut self) -> u16 {
        (self.next_u64() >> 24) as u16
    }
}

/// Every register of the Z80, as a starting state or a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,
    /// The alternate set: AF', BC', DE', HL'.
    pub af2: u16,
    pub bc2: u16,
    pub de2: u16,
    pub hl2: u16,
    pub ix: u16,
    pub iy: u16,
    pub sp: u16,
    pub i: u8,
    pub r: u8,
}

impl State {
    /// A random state.
    pub fn random(rng: &mut Rng) -> State {
        State {
            af: rng.word(),
            bc: rng.word(),
            de: rng.word(),
            hl: rng.word(),
            af2: rng.word(),
            bc2: rng.word(),
            de2: rng.word(),
            hl2: rng.word(),
            ix: rng.word(),
            iy: rng.word(),
            sp: rng.word(),
            i: rng.byte(),
            r: rng.byte(),
        }
    }

    /// The registers by name, for comparing and reporting: the 8-bit
    /// registers of both sets, then IX, IY, SP and I.
    pub fn named(&self) -> [(&'static str, u16); 20] {
        let hi = |w: u16| w >> 8;
        let lo = |w: u16| w & 0xff;
        [
            ("A", hi(self.af)),
            ("F", lo(self.af)),
            ("B", hi(self.bc)),
            ("C", lo(self.bc)),
            ("D", hi(self.de)),
            ("E", lo(self.de)),
            ("H", hi(self.hl)),
            ("L", lo(self.hl)),
            ("A'", hi(self.af2)),
            ("F'", lo(self.af2)),
            ("B'", hi(self.bc2)),
            ("C'", lo(self.bc2)),
            ("D'", hi(self.de2)),
            ("E'", lo(self.de2)),
            ("H'", hi(self.hl2)),
            ("L'", lo(self.hl2)),
            ("IX", self.ix),
            ("IY", self.iy),
            ("SP", self.sp),
            ("I", self.i as u16),
        ]
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let parts: Vec<String> = self
            .named()
            .iter()
            .map(|(n, v)| format!("{n}={v:#x}"))
            .collect();
        write!(f, "{}", parts.join(" "))
    }
}

/// The ADPCM CPU's memory: 0x0000-0x7fff the fixed program ROM, 0x8000-0xffff
/// a 32 KiB window of the `audio2` region selected by port 2 (entry n is
/// region offset 0x8000 + n * 0x8000), as `sf_audio::samples::SampleRom`
/// maps it. A window offset past the region reads 0xff.
pub struct AdpcmMemory {
    /// The region image, with the synthesized bytes written into it.
    pub image: Vec<u8>,
    /// The code map's instruction starts.
    pub starts: Vec<u16>,
    /// The region offsets synthesized or read so far.
    seen: HashSet<usize>,
}

impl AdpcmMemory {
    /// `region` is the whole `audio2` region; `code_map` the text of
    /// `tools/reference/coverage/code-audio2.txt`.
    pub fn new(region: &[u8], code_map: &str) -> AdpcmMemory {
        AdpcmMemory {
            image: region.to_vec(),
            starts: code_starts(code_map),
            seen: HashSet::new(),
        }
    }

    /// Put the original bytes back where a run synthesized others, ready
    /// for the next state.
    pub fn reset(&mut self, region: &[u8]) {
        for off in self.seen.drain() {
            self.image[off] = region[off];
        }
    }

    /// Replace a byte of the program, for a deliberately broken copy.
    pub fn patch(&mut self, addr: u16, value: u8) {
        self.image[addr as usize] = value;
    }

    fn offset(bank: u8, addr: u16) -> usize {
        if addr < 0x8000 {
            addr as usize
        } else {
            0x8000 + bank as usize * 0x8000 + (addr as usize - 0x8000)
        }
    }

    /// Read as the routine does: the fixed program ROM (0x0000-0x7fff,
    /// code and tables) is the original's; a byte of the banked window is
    /// synthesized at its first read.
    fn read(&mut self, bank: u8, addr: u16, rng: &mut Rng) -> u8 {
        let off = Self::offset(bank, addr);
        if off >= self.image.len() {
            return 0xff;
        }
        if addr >= 0x8000 && self.seen.insert(off) {
            self.image[off] = rng.byte();
        }
        self.image[off]
    }
}

/// What the original routine did, read from the emulator.
#[derive(Debug, Clone)]
pub struct Original {
    pub end: State,
    /// The bank register (port 2's latch) afterwards.
    pub bank: u8,
    /// Port, data, and the T-state at which the `out` ends.
    pub writes: Vec<(u8, u8, u64)>,
    /// Port, the value read, and the T-state at which the `in` ends.
    pub reads: Vec<(u8, u8, u64)>,
    pub memory_writes: Vec<(u16, u8)>,
    /// The exit the routine reached.
    pub exit: u16,
    pub t_states: u64,
    /// The address of each instruction run, in order.
    pub ran: Vec<u16>,
}

struct Inner<'a> {
    mem: &'a mut AdpcmMemory,
    rng: &'a mut Rng,
    bank: u8,
    /// While a register script runs, the CPU reads these bytes instead of
    /// memory, and its writes go to `pushed`.
    script: Option<Vec<u8>>,
    pushed: Vec<(u16, u8)>,
    writes: Vec<(u8, u8)>,
    reads: Vec<(u8, u8)>,
    memory_writes: Vec<(u16, u8)>,
}

/// The emulator's bus. The `z80` crate reads through `&self`, and a read
/// may synthesize a byte, so the state is behind a `RefCell`.
struct Bus<'a>(RefCell<Inner<'a>>);

impl Z80_io for Bus<'_> {
    fn read_byte(&self, addr: u16) -> u8 {
        let mut b = self.0.borrow_mut();
        if let Some(s) = &b.script {
            return s.get(addr as usize).copied().unwrap_or(0);
        }
        let bank = b.bank;
        let Inner { mem, rng, .. } = &mut *b;
        mem.read(bank, addr, rng)
    }

    fn write_byte(&mut self, addr: u16, value: u8) {
        let b = self.0.get_mut();
        if b.script.is_some() {
            b.pushed.push((addr, value));
        } else {
            b.memory_writes.push((addr, value));
        }
    }

    /// A port read gets a random value, recorded so the translation can be
    /// given the same one.
    fn port_in(&self, addr: u16) -> u8 {
        let mut b = self.0.borrow_mut();
        let v = b.rng.byte();
        b.reads.push((addr as u8, v));
        v
    }

    fn port_out(&mut self, addr: u16, value: u8) {
        let b = self.0.get_mut();
        let port = addr as u8;
        if port == 2 {
            b.bank = value;
        }
        b.writes.push((port, value));
    }
}

/// A bus that can serve the register scripts: while a script runs, the CPU
/// reads its bytes instead of memory, and its writes are kept aside.
trait Scripted: Z80_io {
    fn set_script(&mut self, script: Option<Vec<u8>>);
    fn take_pushed(&mut self) -> Vec<(u16, u8)>;
}

impl Scripted for Bus<'_> {
    fn set_script(&mut self, script: Option<Vec<u8>>) {
        let b = self.0.get_mut();
        b.script = script;
        b.pushed.clear();
    }
    fn take_pushed(&mut self) -> Vec<(u16, u8)> {
        std::mem::take(&mut self.0.get_mut().pushed)
    }
}

/// The `z80` crate exposes PC, SP, IX, IY, I and R, but not the other
/// registers, so they are loaded by popping them and read by pushing them,
/// in scripts the bus serves from address 0 while they run.
const SCRIPT_DATA: u16 = 0x100;
/// pop af; pop bc; pop de; pop hl; exx; ex af,af'; pop af; pop bc; pop de; pop hl
const LOAD: [u8; 10] = [0xf1, 0xc1, 0xd1, 0xe1, 0xd9, 0x08, 0xf1, 0xc1, 0xd1, 0xe1];
/// push af; push bc; push de; push hl; exx; ex af,af'; push af; push bc; push de; push hl
const READ: [u8; 10] = [0xf5, 0xc5, 0xd5, 0xe5, 0xd9, 0x08, 0xf5, 0xc5, 0xd5, 0xe5];

fn run_script(cpu: &mut Z80, bus: &mut impl Scripted, code: &[u8], data: &[u16]) -> Vec<u16> {
    let mut s = vec![0u8; SCRIPT_DATA as usize + 2 * data.len()];
    s[..code.len()].copy_from_slice(code);
    for (k, w) in data.iter().enumerate() {
        s[SCRIPT_DATA as usize + 2 * k..][..2].copy_from_slice(&w.to_le_bytes());
    }
    bus.set_script(Some(s));
    cpu.pc = 0;
    cpu.sp = if data.is_empty() {
        SCRIPT_DATA + 0x40
    } else {
        SCRIPT_DATA
    };
    while (cpu.pc as usize) < code.len() {
        cpu.step(bus);
    }
    let pushed = bus.take_pushed();
    bus.set_script(None);
    // Each push writes two bytes below SP; the lower address holds the low
    // byte, whatever order they were written in.
    pushed
        .chunks(2)
        .map(|p| {
            let (lo, hi) = if p[0].0 < p[1].0 {
                (p[0], p[1])
            } else {
                (p[1], p[0])
            };
            u16::from_le_bytes([lo.1, hi.1])
        })
        .collect()
}

fn bus<'a>(mem: &'a mut AdpcmMemory, rng: &'a mut Rng, bank: u8) -> Bus<'a> {
    Bus(RefCell::new(Inner {
        mem,
        rng,
        bank,
        script: None,
        pushed: Vec::new(),
        writes: Vec::new(),
        reads: Vec::new(),
        memory_writes: Vec::new(),
    }))
}

/// A CPU with `s` loaded, at `pc`.
fn load(bus: &mut impl Scripted, s: &State, pc: u16) -> Z80 {
    let mut cpu = Z80::new();
    // The first four words go to the alternate set (loaded, then swapped
    // away), the last four to the main set.
    run_script(
        &mut cpu,
        bus,
        &LOAD,
        &[s.af2, s.bc2, s.de2, s.hl2, s.af, s.bc, s.de, s.hl],
    );
    cpu.sp = s.sp;
    cpu.ix = s.ix;
    cpu.iy = s.iy;
    cpu.i = s.i;
    cpu.r = s.r;
    cpu.pc = pc;
    cpu
}

fn read_state(cpu: &mut Z80, bus: &mut impl Scripted) -> State {
    let (sp, ix, iy, i, r) = (cpu.sp, cpu.ix, cpu.iy, cpu.i, cpu.r);
    let w = run_script(cpu, bus, &READ, &[]);
    State {
        af: w[0],
        bc: w[1],
        de: w[2],
        hl: w[3],
        af2: w[4],
        bc2: w[5],
        de2: w[6],
        hl2: w[7],
        ix,
        iy,
        sp,
        i,
        r,
    }
}

/// Run the original from `start` at `entry` until the PC reaches one of
/// `exits`. The routine may only run inside `inside` (address ranges, end
/// exclusive), and at most `limit` instructions.
#[allow(clippy::too_many_arguments)]
pub fn run_original(
    mem: &mut AdpcmMemory,
    rng: &mut Rng,
    start: &State,
    bank: u8,
    entry: u16,
    exits: &[u16],
    inside: &[(u16, u16)],
    limit: usize,
) -> Result<Original, String> {
    let mut bus = bus(mem, rng, bank);
    let mut cpu = load(&mut bus, start, entry);
    let mut t_states = 0u64;
    let (mut writes, mut reads, mut ran) = (Vec::new(), Vec::new(), Vec::new());
    let exit = loop {
        let pc = cpu.pc;
        if exits.contains(&pc) {
            break pc;
        }
        if !inside.iter().any(|&(s, e)| (s..e).contains(&pc)) {
            return Err(format!("the original left the routine at {pc:#06x}"));
        }
        if ran.len() == limit {
            return Err(format!(
                "the original ran {limit} instructions without reaching an exit"
            ));
        }
        ran.push(pc);
        t_states += cpu.step(&mut bus) as u64;
        let b = bus.0.get_mut();
        writes.extend(b.writes.drain(..).map(|(p, d)| (p, d, t_states)));
        reads.extend(b.reads.drain(..).map(|(p, d)| (p, d, t_states)));
    };
    let end = read_state(&mut cpu, &mut bus);
    let b = bus.0.into_inner();
    Ok(Original {
        end,
        bank: b.bank,
        writes,
        reads,
        memory_writes: b.memory_writes,
        exit,
        t_states,
        ran,
    })
}

/// Run the original's idle loop from `start` at `entry`, in interrupt mode
/// 1, with an interrupt requested at T-state `request`, until it reaches
/// `handler`; the T-state at which it does, and the instructions run.
///
/// The Z80 samples its interrupt line at the end of each instruction, and
/// the `z80` crate takes a pending request at the end of the instruction it
/// runs; so a first pass finds the instruction that ends at or after the
/// request, and a second asserts the request before running it. Whether it
/// is taken there (not after `ei`) and the response's T-states are the
/// emulator's. The response pushes the return address: the ADPCM CPU has
/// no RAM, so those writes go nowhere and are not compared.
pub fn run_idle(
    mem: &mut AdpcmMemory,
    rng: &mut Rng,
    start: &State,
    entry: u16,
    handler: u16,
    request: u64,
    limit: usize,
) -> Result<(u64, Vec<u16>), String> {
    let mut ends = Vec::new();
    {
        let mut bus = bus(mem, rng, 0);
        let mut cpu = load(&mut bus, start, entry);
        cpu.interrupt_mode = 1;
        let mut t = 0u64;
        while t < request {
            if ends.len() == limit {
                return Err(format!(
                    "no instruction ended by T-state {request} within {limit}"
                ));
            }
            t += cpu.step(&mut bus) as u64;
            ends.push(t);
        }
    }
    // The instruction (counted from 0) at whose end the request is first seen.
    let at = ends.len().saturating_sub(1);
    let mut bus = bus(mem, rng, 0);
    let mut cpu = load(&mut bus, start, entry);
    cpu.interrupt_mode = 1;
    let (mut t, mut ran) = (0u64, Vec::new());
    for k in 0..limit {
        if cpu.pc == handler && k > 0 {
            return Ok((t, ran));
        }
        if k == at {
            cpu.assert_irq(0xff);
        }
        ran.push(cpu.pc);
        t += cpu.step(&mut bus) as u64;
    }
    Err(format!(
        "the interrupt was not taken within {limit} instructions"
    ))
}

/// What the translation reported, in the original's terms.
#[derive(Debug, Clone)]
pub struct Translated {
    /// The registers the translation holds: name and value. Their names
    /// are those of [`State::named`].
    pub regs: Vec<(&'static str, u16)>,
    pub bank: u8,
    pub writes: Vec<(u8, u8, u64)>,
    /// Port and the T-state at which each `in` ends.
    pub reads: Vec<(u8, u64)>,
    pub exit: u16,
    pub t_states: u64,
}

/// The first difference between the original and the translation, or None.
/// Registers the translation does not hold must be unchanged from `start`,
/// unless they are in `dead`.
pub fn first_difference(
    start: &State,
    original: &Original,
    translated: &Translated,
    dead: &[&str],
) -> Option<String> {
    if original.exit != translated.exit {
        return Some(format!(
            "the exit differs: the original went on to {:#06x}, the translation to {:#06x}",
            original.exit, translated.exit
        ));
    }
    let n = original.writes.len().max(translated.writes.len());
    for k in 0..n {
        let (o, t) = (original.writes.get(k), translated.writes.get(k));
        if o != t {
            let show = |w: Option<&(u8, u8, u64)>| match w {
                Some((p, d, at)) => format!("out ({p:#04x}) = {d:#04x} ending at T-state {at}"),
                None => "no write".to_owned(),
            };
            return Some(format!(
                "port write {} differs: the original made {}, the translation {}",
                k + 1,
                show(o),
                show(t)
            ));
        }
    }
    let original_reads: Vec<(u8, u64)> = original.reads.iter().map(|&(p, _, at)| (p, at)).collect();
    if original_reads != translated.reads {
        return Some(format!(
            "the port reads differ: the original read {:?}, the translation {:?} (port, ending T-state)",
            original_reads, translated.reads
        ));
    }
    if let Some((a, v)) = original.memory_writes.first() {
        return Some(format!(
            "the original wrote {v:#04x} to memory at {a:#06x}; the translation writes no memory"
        ));
    }
    for (name, value) in original.end.named() {
        let held = translated
            .regs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, v)| v);
        let want = match held {
            Some(v) => v,
            None if dead.contains(&name) => continue,
            None => start.named().iter().find(|(n, _)| *n == name).unwrap().1,
        };
        if value != want {
            let whose = if held.is_some() {
                "the translation has"
            } else {
                "the translation leaves it unchanged at"
            };
            return Some(format!(
                "{name} differs: the original ends with {value:#x}, {whose} {want:#x}"
            ));
        }
    }
    if original.bank != translated.bank {
        return Some(format!(
            "the bank register differs: the original ends with {:#04x}, the translation {:#04x}",
            original.bank, translated.bank
        ));
    }
    if original.t_states != translated.t_states {
        return Some(format!(
            "the T-states differ: the original takes {}, the translation {}",
            original.t_states, translated.t_states
        ));
    }
    None
}

/// The ADPCM Z80 program's routines, wired to their translations through
/// `sf_audio::samples::seam`.
pub mod adpcm {
    use std::collections::BTreeSet;

    use super::{first_difference, run_idle, run_original, AdpcmMemory, Rng, State, Translated};
    use sf_audio::samples::seam::{self, continuations, Machine, Routine, Set};
    use sf_audio::samples::SampleRom;

    /// Where every routine of this program ends: the jump back to the idle
    /// loop.
    pub const IDLE: u16 = 0x0028;
    /// The interrupt handler.
    pub const HANDLER: u16 = 0x0038;

    /// Registers no routine's translation holds, dead wherever a routine
    /// ends:
    /// - F and F': the next instruction of a channel to touch its flags is
    ///   `dec a` at 0x003b, which writes every flag but carry, and on every
    ///   path from there carry is written (`rlca`, `cp`, `or`, `add`)
    ///   before it is read.
    /// - SP: the program has no RAM and no stack; SP is only a scratch
    ///   register (`ld sp,hl` at 0x008d, `add hl,sp` at 0x00a2), written
    ///   before it is read.
    pub const DEAD: &[&str] = &["F", "F'", "SP"];

    /// What the harness needs to know about a routine.
    pub struct Spec {
        /// The routine's own code, every instruction of which must run.
        pub covers: &'static [(u16, u16)],
        /// The code it may run (its own, and the routines it goes on to).
        pub may_run: &'static [(u16, u16)],
        /// Where it ends.
        pub exits: &'static [u16],
        /// Instructions of `covers` that can never run, and why. They must
        /// not run in any state.
        pub dead: &'static [(u16, &'static str)],
        /// Registers dead at one exit only, besides [`DEAD`]: exit, names.
        pub dead_at: &'static [(u16, &'static [&'static str])],
    }

    const POLL: (u16, u16) = (0x0046, 0x008d);
    const START: [(u16, u16); 2] = [(0x008d, 0x011e), (0x0161, 0x016e)];
    const RELEASE: [(u16, u16); 2] = [(0x011e, 0x012b), (0x016e, 0x017b)];
    const PLAY: [(u16, u16); 2] = [(0x012b, 0x0161), (0x017b, 0x01b1)];
    /// The idle loop, checked with the interrupt that leaves it.
    pub const IDLE_LOOP: (u16, u16) = (0x0028, 0x002b);

    pub fn spec(routine: Routine) -> Spec {
        match routine {
            Routine::PowerOn => Spec { covers: &[(0x0000, 0x0028)], may_run: &[(0x0000, 0x0028)], exits: &[IDLE], dead: &[], dead_at: &[] },
            Routine::Dispatch => Spec {
                covers: &[(0x0038, 0x0046)],
                may_run: &[(0x0038, 0x0046)],
                exits: &[IDLE, 0x0046, 0x011e, 0x016e, 0x012b, 0x017b],
                dead: &[],
                dead_at: &[],
            },
            Routine::Poll => Spec {
                covers: &[POLL],
                may_run: &[POLL, START[0], START[1], PLAY[0], PLAY[1]],
                exits: &[IDLE],
                dead: &[],
                dead_at: &[],
            },
            Routine::Start => Spec {
                covers: &START,
                may_run: &START,
                exits: &[IDLE, 0x0065],
                dead: &[(
                    0x00f8,
                    "inc b, the carry of add a,c at 0x00f4: for a command below 0x10 A is at most 0x1e and C is 0x31; \
                     for the banked tables C is 0, so the add never carries",
                )],
                // Back in the poll, A is written (0x0069 `ld a,b`) before it is read.
                dead_at: &[(0x0065, &["A"])],
            },
            Routine::Release => Spec { covers: &RELEASE, may_run: &RELEASE, exits: &[IDLE], dead: &[], dead_at: &[] },
            Routine::Play => Spec { covers: &PLAY, may_run: &PLAY, exits: &[IDLE], dead: &[], dead_at: &[] },
        }
    }

    /// A synthesized starting state: random registers and bank, with the
    /// program's invariants, for a routine run by channel `p` (the main
    /// set's E bit 0).
    /// - IX and IY each hold one of their channel's continuations, and a
    ///   routine entered by `jp (ix)` / `jp (iy)` finds its own address
    ///   there; the start is entered from the poll, so it finds the poll's.
    /// - The start's D is the command, 0x01..0x7f (the poll masks bit 7 and
    ///   handles 0 itself), and differs from I (the poll checked that).
    /// - Power-on has every register random, and the bank register 0, as
    ///   the translation starts it. Power-on does not write it, and every
    ///   routine that reads the banked window writes it first.
    ///
    /// The other set's E bit 0 is random: a set can come to claim either
    /// channel (see `sf_audio::samples::SamplesCpu::cont`).
    pub fn synthesize(routine: Routine, p: usize, rng: &mut Rng) -> (State, u8) {
        let mut s = State::random(rng);
        let bank = rng.byte();
        if routine == Routine::PowerOn {
            return (s, 0);
        }
        s.de = (s.de & !1) | p as u16;
        s.ix = continuations(0)[(rng.next_u64() % 3) as usize];
        s.iy = continuations(1)[(rng.next_u64() % 3) as usize];
        let own = match routine {
            Routine::Poll | Routine::Start => Some(0x0046),
            Routine::Release | Routine::Play => Some(routine.entry(p)),
            _ => None,
        };
        if let Some(at) = own {
            if p == 0 {
                s.ix = at;
            } else {
                s.iy = at;
            }
        }
        if routine == Routine::Start {
            let d = 1 + (rng.next_u64() % 0x7f) as u16;
            s.de = d << 8 | (s.de & 0xff);
            if s.i as u16 == d {
                s.i ^= 0x80;
            }
        }
        (s, bank)
    }

    fn set(hi: u16, bc: u16, de: u16, hl: u16) -> Set {
        let [b, c] = bc.to_be_bytes();
        let [d, e] = de.to_be_bytes();
        let [h, l] = hl.to_be_bytes();
        Set {
            a: (hi >> 8) as u8,
            b,
            c,
            d,
            e,
            h,
            l,
        }
    }

    fn machine(s: &State) -> Machine {
        Machine {
            main: set(s.af, s.bc, s.de, s.hl),
            alt: set(s.af2, s.bc2, s.de2, s.hl2),
            ix: s.ix,
            iy: s.iy,
            i: s.i,
        }
    }

    fn named(m: &Machine) -> Vec<(&'static str, u16)> {
        let s = |x: &Set| [x.a, x.b, x.c, x.d, x.e, x.h, x.l].map(u16::from);
        let (a, b) = (s(&m.main), s(&m.alt));
        let names = ["A", "B", "C", "D", "E", "H", "L"];
        let alt = ["A'", "B'", "C'", "D'", "E'", "H'", "L'"];
        let mut out: Vec<(&'static str, u16)> = names
            .into_iter()
            .zip(a)
            .chain(alt.into_iter().zip(b))
            .collect();
        out.extend([("IX", m.ix), ("IY", m.iy), ("I", m.i as u16)]);
        out
    }

    /// Run `routine` on both sides from one state: the first difference,
    /// and the instructions the original ran.
    pub fn compare(
        routine: Routine,
        k: usize,
        mem: &mut AdpcmMemory,
        rng: &mut Rng,
        start: &State,
        bank: u8,
    ) -> Result<(Option<String>, Vec<u16>), String> {
        let sp = spec(routine);
        let original = run_original(
            mem,
            rng,
            start,
            bank,
            routine.entry(k),
            sp.exits,
            sp.may_run,
            1000,
        )?;
        let latch: Vec<u8> = original.reads.iter().map(|&(_, v, _)| v).collect();
        let run = seam::run(
            routine,
            machine(start),
            bank,
            &SampleRom(&mem.image),
            &latch,
        )?;
        let mut dead = DEAD.to_vec();
        for (exit, regs) in sp.dead_at {
            if *exit == original.exit {
                dead.extend_from_slice(regs);
            }
        }
        // A register dead at this exit is not compared, held or not.
        let held = named(&run.machine)
            .into_iter()
            .filter(|(n, _)| run.held.contains(n) && !dead.contains(n))
            .collect();
        let translated = Translated {
            regs: held,
            bank: run.bank,
            writes: run.writes,
            reads: run.reads.into_iter().map(|at| (1, at)).collect(),
            exit: run.exit,
            t_states: run.t_states,
        };
        Ok((
            first_difference(start, &original, &translated, &dead),
            original.ran,
        ))
    }

    /// Check that every instruction of `covers` ran, and that none of `dead` did.
    fn coverage(
        name: &str,
        mem: &AdpcmMemory,
        covers: &[(u16, u16)],
        dead: &[(u16, &str)],
        ran: &BTreeSet<u16>,
    ) -> Result<(), String> {
        super::coverage(name, &mem.starts, covers, dead, ran)
    }

    /// Check `routine` over `states` synthesized states from `seed`,
    /// alternating which channel's set is the main one. Each state starts
    /// from `region` with `prepare` applied. Every instruction of the
    /// routine must run in some state. The error names the first state that
    /// differs, the difference and the state, or the instructions not run.
    pub fn check(
        routine: Routine,
        region: &[u8],
        code_map: &str,
        seed: u64,
        states: usize,
        prepare: impl Fn(&mut AdpcmMemory),
    ) -> Result<(), String> {
        let mut rng = Rng::new(seed);
        let mut mem = AdpcmMemory::new(region, code_map);
        prepare(&mut mem);
        let base = mem.image.clone();
        let mut ran = BTreeSet::new();
        for k in 0..states {
            let ch = k % 2;
            let (start, bank) = synthesize(routine, ch, &mut rng);
            let (diff, r) = compare(routine, ch, &mut mem, &mut rng, &start, bank)?;
            ran.extend(r);
            if let Some(d) = diff {
                return Err(format!(
                    "{routine:?} from channel {ch}'s set, state {k} of seed {seed}: first difference: {d}\n  start: {start} bank={bank:#04x}"
                ));
            }
            mem.reset(&base);
        }
        let sp = spec(routine);
        coverage(&format!("{routine:?}"), &mem, sp.covers, sp.dead, &ran)
    }

    /// Check the idle loop and the interrupt that leaves it: from random
    /// registers at 0x0028 and a request at a random T-state up to `span`,
    /// the T-state at which the handler starts.
    pub fn check_idle(
        region: &[u8],
        code_map: &str,
        seed: u64,
        states: usize,
        span: u64,
    ) -> Result<(), String> {
        let mut rng = Rng::new(seed);
        let mut mem = AdpcmMemory::new(region, code_map);
        let mut ran = BTreeSet::new();
        for k in 0..states {
            let start = State::random(&mut rng);
            let request = rng.next_u64() % span;
            let (original, r) = run_idle(&mut mem, &mut rng, &start, IDLE, HANDLER, request, 1000)?;
            ran.extend(r);
            let translated = seam::idle(request);
            if original != translated {
                return Err(format!(
                    "the idle loop, state {k} of seed {seed}: an interrupt requested at T-state {request} reaches 0x0038 at \
                     T-state {original} in the original, {translated} in the translation"
                ));
            }
        }
        coverage("the idle loop", &mem, &[IDLE_LOOP], &[], &ran)
    }

    /// Every routine's own code, with the idle loop: together they must be
    /// the whole program.
    pub fn all_code() -> Vec<(u16, u16)> {
        let mut out = vec![IDLE_LOOP];
        for r in [
            Routine::PowerOn,
            Routine::Dispatch,
            Routine::Poll,
            Routine::Start,
            Routine::Release,
            Routine::Play,
        ] {
            out.extend_from_slice(spec(r).covers);
        }
        out.sort();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program of `code` at 0x0000 in an otherwise empty region, with
    /// `code` as its only instruction bytes.
    fn memory(code: &[u8]) -> AdpcmMemory {
        let mut region = vec![0u8; 0x10000];
        region[..code.len()].copy_from_slice(code);
        AdpcmMemory::new(&region, &format!("# test\n0000 {}\n", code.len()))
    }

    #[test]
    fn registers_go_in_and_come_out_unchanged() {
        let mut rng = Rng::new(1);
        for _ in 0..200 {
            let start = State::random(&mut rng);
            let mut mem = memory(&[0x00]);
            let o = run_original(
                &mut mem,
                &mut rng,
                &start,
                0,
                0x0000,
                &[0x0000],
                &[(0, 1)],
                10,
            )
            .unwrap();
            assert_eq!(
                State {
                    r: start.r,
                    ..o.end
                },
                start
            );
            assert_eq!(o.t_states, 0);
            assert!(o.writes.is_empty() && o.memory_writes.is_empty());
        }
    }

    #[test]
    fn data_reads_are_synthesized_and_kept_and_code_is_the_program() {
        // ld a,(hl); out (0),a; ld a,(hl); out (1),a; ld a,(0x0000); out (2),a; jp 0x0028
        let code = [
            0x7e, 0xd3, 0x00, 0x7e, 0xd3, 0x01, 0x3a, 0x00, 0x00, 0xd3, 0x02, 0xc3, 0x28, 0x00,
        ];
        let mut rng = Rng::new(2);
        for _ in 0..200 {
            let mut start = State::random(&mut rng);
            start.hl = 0x4000 + rng.word() % 0x3000;
            let mut mem = memory(&code);
            let o = run_original(
                &mut mem,
                &mut rng,
                &start,
                0,
                0,
                &[0x0028],
                &[(0, code.len() as u16)],
                20,
            )
            .unwrap();
            let byte = mem.image[start.hl as usize];
            let times = [7 + 11, 7 + 11 + 7 + 11, 7 + 11 + 7 + 11 + 13 + 11];
            assert_eq!(
                o.writes,
                vec![
                    (0, byte, times[0]),
                    (1, byte, times[1]),
                    (2, 0x7e, times[2])
                ]
            );
            assert_eq!(o.t_states, times[2] + 10);
            assert_eq!(o.bank, 0x7e);
        }
    }

    #[test]
    fn the_first_difference_is_reported_in_order() {
        let start = State::random(&mut Rng::new(3));
        let original = Original {
            end: State {
                af: 0x0100 | (start.af & 0xff),
                ..start
            },
            bank: 1,
            writes: vec![(0, 0x41, 20)],
            reads: vec![],
            memory_writes: vec![],
            exit: 0x0028,
            t_states: 30,
            ran: vec![],
        };
        let same = Translated {
            regs: vec![("A", 0x01)],
            bank: 1,
            writes: vec![(0, 0x41, 20)],
            reads: vec![],
            exit: 0x0028,
            t_states: 30,
        };
        assert_eq!(first_difference(&start, &original, &same, &[]), None);
        let late = Translated {
            writes: vec![(0, 0x41, 21)],
            ..same.clone()
        };
        assert!(first_difference(&start, &original, &late, &[])
            .unwrap()
            .starts_with("port write 1 differs"));
        let slow = Translated {
            t_states: 31,
            ..same.clone()
        };
        assert!(first_difference(&start, &original, &slow, &[])
            .unwrap()
            .starts_with("the T-states differ"));
        let mut changed = original.clone();
        changed.end.bc ^= 1;
        let d = first_difference(&start, &changed, &same, &[]).unwrap();
        assert!(
            d.starts_with("C differs") && d.contains("leaves it unchanged"),
            "{d}"
        );
        let elsewhere = Translated {
            exit: 0x0046,
            ..same.clone()
        };
        assert!(first_difference(&start, &original, &elsewhere, &[])
            .unwrap()
            .starts_with("the exit differs"));
        let mut read = original.clone();
        read.reads = vec![(1, 0x85, 11)];
        let early = Translated {
            reads: vec![(1, 10)],
            ..same.clone()
        };
        assert!(first_difference(&start, &read, &early, &[])
            .unwrap()
            .starts_with("the port reads differ"));
        changed.end = State {
            af: 0x0100 | ((start.af ^ 0x0001) & 0xff),
            ..start
        };
        assert!(first_difference(&start, &changed, &same, &[])
            .unwrap()
            .starts_with("F differs"));
        assert_eq!(first_difference(&start, &changed, &same, &["F"]), None);
    }
}
