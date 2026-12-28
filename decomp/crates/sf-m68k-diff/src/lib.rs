//! The differential harness for the 68000 game program (ADR-0002,
//! ADR-0005).
//!
//! An original routine runs in a CPU emulator (the `m68k` crate, used only
//! here; `tests/emulator.rs` checks it against the M68000 manual first) and
//! its Rust translation in `sf-engine` runs from the same synthesized
//! state; what each did must match:
//!
//! - how the routine ended: returned to its caller (`rts`, or `rte` for a
//!   handler), stopped at a `trap` (a task's sleep is `trap #2`), or ran
//!   into the vblank (a task that overruns its frame);
//! - every register, except those a routine declares dead at its exit
//!   (with the reason): the translation's [`Regs`] start as the state's,
//!   and it sets the ones the original leaves changed;
//! - the work and object RAM (0xff8000-0xffffff), the text layer
//!   (0x800000-0x800fff) and the palette (0xb00000-0xb007ff), each as the
//!   image the routine leaves, except the routine's own stack frame: the
//!   bytes below the stack pointer it entered with, which the original
//!   uses and the translation does not;
//! - the output registers (0xc00010-0xc0001f) as the machine state holds
//!   them: the original's last write to each against the translation's
//!   value.
//!
//! The original's cycles, from its first instruction to its exit, are part
//! of every run; a translation that counts its own cycles returns them,
//! and they are compared too.
//!
//! **The memory map** is the board's (MAME's `sfus_map`): the program ROM
//! (0x000000-0x05ffff, the original's), the text layer, the palette, the
//! input ports (0xc00000-0xc0000f), the output registers, and the RAM.
//! Any other access is a fault, and so is a write to the ROM or a read of
//! an output register: a routine that makes one fails. The one read of an
//! output register allowed is the read half of a `clr`, which the 68000
//! makes and discards: a word read that the same instruction writes back.
//!
//! **Synthesized states.** Every register, every byte of RAM, the text
//! layer and the palette, the input ports and the output registers start
//! random (from a seeded generator), then a routine's preconditions, the
//! invariants the program keeps, are applied. Both sides start from that
//! one image. `docs/reference/m68k-differential.md` explains the method
//! and its limits.
//!
//! The harness needs the original program, so its tests skip without the
//! ROM set.

use std::collections::BTreeSet;

use m68k::{AddressBus, CpuCore, CpuType, HleHandler, StepResult};
use sf_engine::config::{FixState, MatchConfig};
use sf_engine::fighter;
use sf_engine::rom::Rom;
use sf_engine::seam;
use sf_engine::state::GameState;

pub mod isa;

/// The program ROM's size: 0x000000-0x05ffff.
pub const ROM_LEN: usize = 0x6_0000;
pub const VIDEO: u32 = 0x80_0000;
pub const VIDEO_LEN: usize = 0x1000;
pub const PALETTE: u32 = 0xb0_0000;
pub const PALETTE_LEN: usize = 0x800;
/// The input ports (IN0, IN1, IN2 and the rest, DSW1 at 0xc00008):
/// read-only words.
pub const INPUTS: u32 = 0xc0_0000;
/// The output registers (coin control 0xc00010, the fg scroll 0xc00014,
/// the bg scroll 0xc00018, gfxctrl 0xc0001a, the sound latch 0xc0001c):
/// write-only words.
pub const OUTPUTS: u32 = 0xc0_0010;
/// The work RAM (0xff8000-0xffdfff) and the object RAM after it.
pub const RAM: u32 = 0xff_8000;
pub const RAM_LEN: usize = 0x8000;
/// Made-up ROM data ([`State::data`]), past the ROM's end at 0x5ffff.
pub const DATA: u32 = 0x06_0000;
/// Where the harness's call returns: a word of the ROM's 0xff padding that
/// no code reaches.
pub const SENTINEL: u32 = 0x05_fff0;
/// The status register's bits on a 68000.
const SR_MASK: u16 = 0xa71f;
/// The vblank's interrupt level (MAME raises IRQ1).
pub const VBLANK_LEVEL: u16 = 1;

/// The instruction starts of a code map (`tools/reference/coverage/code-*.txt`:
/// one instruction a line, address and length).
pub fn code_starts(code_map: &str) -> Vec<u32> {
    code_map
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| u32::from_str_radix(l.split_whitespace().next().unwrap(), 16).unwrap())
        .collect()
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

    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    pub fn byte(&mut self) -> u8 {
        (self.next_u64() >> 24) as u8
    }

    pub fn word(&mut self) -> u16 {
        (self.next_u64() >> 24) as u16
    }

    pub fn long(&mut self) -> u32 {
        (self.next_u64() >> 16) as u32
    }

    /// A value that is an edge case half the time (0, 1, the sign bits and
    /// all ones, of each size), else random.
    pub fn value(&mut self) -> u32 {
        const EDGES: [u32; 10] = [
            0,
            1,
            0x7f,
            0x80,
            0xff,
            0x7fff,
            0x8000,
            0xffff,
            0x8000_0000,
            0xffff_ffff,
        ];
        if self.below(2) == 0 {
            EDGES[self.below(EDGES.len() as u64) as usize]
        } else {
            self.long()
        }
    }
}

/// The registers, as a starting state or a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regs {
    pub d: [u32; 8],
    /// A0-A6; A7 is whichever of `ssp` and `usp` SR's S bit selects.
    pub a: [u32; 7],
    pub ssp: u32,
    pub usp: u32,
    pub sr: u16,
}

impl Regs {
    pub fn random(rng: &mut Rng) -> Regs {
        Regs {
            d: std::array::from_fn(|_| rng.value()),
            a: std::array::from_fn(|_| rng.long()),
            ssp: rng.long(),
            usp: rng.long(),
            // Any mode, mask and flags; never tracing (the program does not).
            sr: rng.word() & 0x271f,
        }
    }

    pub fn supervisor(&self) -> bool {
        self.sr & 0x2000 != 0
    }

    /// The active stack pointer, A7.
    pub fn sp(&self) -> u32 {
        if self.supervisor() {
            self.ssp
        } else {
            self.usp
        }
    }

    pub fn set_sp(&mut self, v: u32) {
        if self.supervisor() {
            self.ssp = v
        } else {
            self.usp = v
        }
    }

    /// Each register by name, in the order differences are reported.
    pub fn named(&self) -> [(&'static str, u32); 18] {
        let d = self.d;
        let a = self.a;
        [
            ("D0", d[0]),
            ("D1", d[1]),
            ("D2", d[2]),
            ("D3", d[3]),
            ("D4", d[4]),
            ("D5", d[5]),
            ("D6", d[6]),
            ("D7", d[7]),
            ("A0", a[0]),
            ("A1", a[1]),
            ("A2", a[2]),
            ("A3", a[3]),
            ("A4", a[4]),
            ("A5", a[5]),
            ("A6", a[6]),
            ("SSP", self.ssp),
            ("USP", self.usp),
            ("SR", self.sr as u32),
        ]
    }
}

impl Translation<'_, '_> {
    /// The engine's register file ([`sf_engine::seam::Regs`]), with the RAM
    /// it points into, for its register-level routines.
    pub fn engine_regs(&mut self) -> seam::Regs {
        seam::Regs {
            d: self.regs.d,
            a: self.regs.a,
            ssp: self.regs.ssp,
            usp: self.regs.usp,
            sr: self.regs.sr,
            ram: std::mem::take(self.ram),
        }
    }

    /// What a routine left of [`Translation::engine_regs`].
    pub fn set_engine_regs(&mut self, r: seam::Regs) {
        *self.regs = Regs {
            d: r.d,
            a: r.a,
            ssp: r.ssp,
            usp: r.usp,
            sr: r.sr,
        };
        *self.ram = r.ram;
    }
}

impl Exit {
    /// An engine routine's exit in the harness's terms: going on at the
    /// sentinel is the return to the harness.
    pub fn of(e: seam::Exit) -> Exit {
        match e {
            seam::Exit::Pc(SENTINEL) => Exit::Return,
            seam::Exit::Pc(to) => Exit::Jump { to },
            seam::Exit::Trap { n, at } => Exit::Trap { n, at },
            seam::Exit::Vblank { at } => Exit::Vblank { at },
        }
    }
}

/// Where in [`State::data`] an address is.
fn data_place(a: u32) -> Option<usize> {
    (DATA..DATA + RAM_LEN as u32)
        .contains(&a)
        .then(|| (a - DATA) as usize)
}

/// A whole machine state: the registers and every writable image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub regs: Regs,
    /// 0xff8000-0xffffff.
    pub ram: Vec<u8>,
    /// Tables, streams and texts a test makes up, which both sides read as
    /// ROM at [`DATA`]. Empty until a test writes one; then what it does not
    /// write is as random as the RAM.
    pub data: Vec<u8>,
    /// 0x800000-0x800fff.
    pub video: Vec<u8>,
    /// 0xb00000-0xb007ff.
    pub palette: Vec<u8>,
    /// 0xc00000-0xc0000f, by word.
    pub inputs: [u16; 8],
    /// 0xc00010-0xc0001f, by word: the values the registers hold.
    pub outputs: [u16; 8],
    /// By input word from 0xc00000: successive word reads of the port take
    /// these values in order, then [`State::inputs`]' word. A port that
    /// changes while a routine polls it (the system port, DSW1's Freeze
    /// switch). Empty unless a routine's preconditions set them.
    pub reads: [Vec<u16>; 8],
}

impl State {
    pub fn random(rng: &mut Rng) -> State {
        let mut bytes = |n: usize| (0..n).map(|_| rng.byte()).collect::<Vec<u8>>();
        let ram = bytes(RAM_LEN);
        let video = bytes(VIDEO_LEN);
        let palette = bytes(PALETTE_LEN);
        State {
            regs: Regs::random(rng),
            ram,
            data: Vec::new(),
            video,
            palette,
            inputs: std::array::from_fn(|_| rng.word()),
            outputs: std::array::from_fn(|_| rng.word()),
            reads: Default::default(),
        }
    }

    /// Make the state one the engine's types can hold: each byte of theirs
    /// goes through them and back. Both sides of a check start from the
    /// result, so a random byte the types have no value for (a latch that
    /// is neither held nor not) never tells the sides apart.
    pub fn through_the_types(&mut self) {
        let ram = &mut self.ram;
        GameState::load(ram).project(ram);
    }

    /// The byte at `a`, in the RAM or the made-up ROM data.
    pub fn byte(&self, a: u32) -> u8 {
        if let Some(at) = data_place(a) {
            return self.data[at];
        }
        self.ram[(a - RAM) as usize]
    }

    pub fn set_byte(&mut self, a: u32, v: u8) {
        if let Some(at) = data_place(a) {
            if self.data.is_empty() {
                self.data = self.ram.clone();
            }
            self.data[at] = v;
            return;
        }
        self.ram[(a - RAM) as usize] = v;
    }

    pub fn word(&self, a: u32) -> u16 {
        u16::from_be_bytes([self.byte(a), self.byte(a + 1)])
    }

    pub fn set_word(&mut self, a: u32, v: u16) {
        let [h, l] = v.to_be_bytes();
        self.set_byte(a, h);
        self.set_byte(a + 1, l);
    }

    pub fn set_long(&mut self, a: u32, v: u32) {
        self.set_word(a, (v >> 16) as u16);
        self.set_word(a + 2, v as u16);
    }
}

/// How a routine ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// It returned to the harness's call (`rts`), or from the harness's
    /// interrupt frame (`rte`).
    Return,
    /// It reached `trap #n` at this address (a sleep is `trap #2`, a task
    /// exit `trap #3`), before the trap was taken.
    Trap { n: u8, at: u32 },
    /// The vblank arrived, with interrupts unmasked, before the
    /// instruction at this address.
    Vblank { at: u32 },
    /// It went to this address, outside the ranges the entry gives
    /// ([`Entry::within`]): the scheduler entering a task, a handler
    /// jumping back into the scheduler, a task chaining to another body.
    Jump { to: u32 },
}

/// How the original is entered.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub at: u32,
    /// Entered as an interrupt handler: the harness's frame is SR and the
    /// sentinel on the supervisor stack, and the routine ends with `rte`.
    /// Otherwise it is called: the sentinel on the active stack, and
    /// `rts`.
    pub interrupt: bool,
    /// The cycles from the routine's first instruction at which the vblank
    /// arrives, if it can arrive during this run.
    pub vblank_after: Option<u64>,
    /// Entered part way, past a point where the routine had pushed this
    /// many bytes onto the active stack (saved registers, a counter) above
    /// its caller's return address. The state holds them; the harness
    /// writes its sentinel at that depth, as the return address, instead
    /// of pushing it. A task resuming after its sleep is one.
    pub resume: Option<u32>,
    /// The ranges the routine runs in, the routines it calls included:
    /// reaching any other address (other than the sentinel) ends the run
    /// with [`Exit::Jump`]. `None` for a routine that only returns.
    pub within: Option<&'static [(u32, u32)]>,
    /// `trap #0` and `trap #1`, a task's spawn and kill, are taken through
    /// the program's own handlers rather than ending the run (see
    /// [`Entry::task`]).
    pub spawns: bool,
}

impl Entry {
    pub fn call(at: u32) -> Entry {
        Entry {
            at,
            interrupt: false,
            vblank_after: None,
            resume: None,
            within: None,
            spawns: false,
        }
    }

    /// A task's step: like [`Entry::resume`], but a spawn or a kill on the
    /// way does not end it. The supervisor stack must be the program's.
    pub fn task(at: u32, depth: u32) -> Entry {
        Entry {
            spawns: true,
            ..Entry::resume(at, depth)
        }
    }

    /// Entered as an interrupt or trap handler (see [`Entry::interrupt`]).
    pub fn handler(at: u32) -> Entry {
        Entry {
            interrupt: true,
            ..Entry::call(at)
        }
    }

    /// Entered part way, `depth` bytes above the caller's return address
    /// (see [`Entry::resume`]).
    pub fn resume(at: u32, depth: u32) -> Entry {
        Entry {
            resume: Some(depth),
            ..Entry::call(at)
        }
    }

    /// The same entry, ending with [`Exit::Jump`] outside `ranges`.
    pub fn within(self, ranges: &'static [(u32, u32)]) -> Entry {
        Entry {
            within: Some(ranges),
            ..self
        }
    }
}

/// What a run left.
#[derive(Debug, Clone)]
pub struct Run {
    pub exit: Exit,
    pub state: State,
    /// The output-register writes, in order: address and word (a byte
    /// write is merged into its word).
    pub writes: Vec<(u32, u16)>,
    /// The cycles from the first instruction to the exit (for a trap or
    /// the vblank, to the start of the instruction it stops at).
    pub cycles: u64,
    /// The addresses of the instructions that ran.
    pub ran: BTreeSet<u32>,
    /// The routine's own stack frame: from the lowest its stack pointer
    /// went up to the stack pointer it was called with (the harness's
    /// return address or interrupt frame included).
    pub frame: std::ops::Range<u32>,
    /// The same of the supervisor stack, for a task that took a trap (empty
    /// for one that did not, and for a routine called on that stack).
    pub trap_frame: std::ops::Range<u32>,
}

/// The original's memory: the board's map over a [`State`].
struct Board<'a> {
    rom: &'a [u8],
    state: State,
    writes: Vec<(u32, u16)>,
    faults: Vec<String>,
    /// The reads taken from each port's [`State::reads`].
    next_read: [usize; 8],
    /// An output word read in this instruction, allowed only if the
    /// instruction writes it (a `clr`'s read).
    output_read: Option<u32>,
}

impl Board<'_> {
    fn fault(&mut self, what: &str, a: u32) {
        if self.faults.len() < 8 {
            self.faults.push(format!("{what} {a:#08x}"));
        }
    }

    fn output_write(&mut self, a: u32, v: u16) {
        if self.output_read == Some(a & !1) {
            self.output_read = None;
        }
        let i = ((a - OUTPUTS) / 2) as usize;
        self.state.outputs[i] = v;
        self.writes.push((a & !1, v));
    }
}

impl AddressBus for Board<'_> {
    fn read_byte(&mut self, a: u32) -> u8 {
        let a = a & 0xff_ffff;
        match a {
            0..=0x05_ffff => self.rom.get(a as usize).copied().unwrap_or(0xff),
            _ if data_place(a).is_some_and(|at| at < self.state.data.len()) => self.state.byte(a),
            0x80_0000..=0x80_0fff => self.state.video[(a - VIDEO) as usize],
            0xb0_0000..=0xb0_07ff => self.state.palette[(a - PALETTE) as usize],
            0xc0_0000..=0xc0_000f => {
                let w = self.state.inputs[((a - INPUTS) / 2) as usize];
                if a & 1 == 0 {
                    (w >> 8) as u8
                } else {
                    w as u8
                }
            }
            0xff_8000..=0xff_ffff => self.state.ram[(a - RAM) as usize],
            _ => {
                self.fault("read of", a);
                0xff
            }
        }
    }

    fn write_byte(&mut self, a: u32, v: u8) {
        let a = a & 0xff_ffff;
        match a {
            0x80_0000..=0x80_0fff => self.state.video[(a - VIDEO) as usize] = v,
            0xb0_0000..=0xb0_07ff => self.state.palette[(a - PALETTE) as usize] = v,
            0xc0_0010..=0xc0_001f => {
                // A byte write drives its half of the 16-bit bus.
                let old = self.state.outputs[((a - OUTPUTS) / 2) as usize];
                let w = if a & 1 == 0 {
                    (old & 0x00ff) | (v as u16) << 8
                } else {
                    (old & 0xff00) | v as u16
                };
                self.output_write(a, w);
            }
            0xff_8000..=0xff_ffff => self.state.ram[(a - RAM) as usize] = v,
            _ => self.fault("write to", a),
        }
    }

    fn read_word(&mut self, a: u32) -> u16 {
        if (0xc0_0010..=0xc0_001f).contains(&(a & 0xff_ffff)) {
            if let Some(b) = self.output_read.replace(a & 0xff_fffe) {
                self.fault("read of the output register", b);
            }
            return 0xffff;
        }
        let m = a & 0xff_ffff;
        if (INPUTS..INPUTS + 0x10).contains(&m) && m & 1 == 0 {
            let port = ((m - INPUTS) / 2) as usize;
            if let Some(&v) = self.state.reads[port].get(self.next_read[port]) {
                self.next_read[port] += 1;
                return v;
            }
        }
        u16::from_be_bytes([self.read_byte(a), self.read_byte(a.wrapping_add(1))])
    }

    fn write_word(&mut self, a: u32, v: u16) {
        let m = a & 0xff_ffff;
        if (0xc0_0010..=0xc0_001f).contains(&m) {
            return self.output_write(m, v);
        }
        let [h, l] = v.to_be_bytes();
        self.write_byte(a, h);
        self.write_byte(a.wrapping_add(1), l);
    }

    fn read_long(&mut self, a: u32) -> u32 {
        ((self.read_word(a) as u32) << 16) | self.read_word(a.wrapping_add(2)) as u32
    }

    fn write_long(&mut self, a: u32, v: u32) {
        self.write_word(a, (v >> 16) as u16);
        self.write_word(a.wrapping_add(2), v as u16);
    }
}

/// Stops the run at a `trap` instead of taking it.
#[derive(Default)]
struct Traps {
    hit: Option<u8>,
    spawns: bool,
}

impl HleHandler for Traps {
    fn handle_trap(&mut self, _cpu: &mut CpuCore, _bus: &mut dyn AddressBus, n: u8) -> bool {
        if self.spawns && n < 2 {
            // Not handled here: the CPU takes the exception.
            return false;
        }
        self.hit = Some(n);
        true
    }
}

/// Run the original from `start` until it exits (or `limit` instructions
/// have run).
pub fn run_original(rom: &[u8], start: &State, entry: Entry, limit: usize) -> Result<Run, String> {
    let mut board = Board {
        rom,
        state: start.clone(),
        writes: Vec::new(),
        faults: Vec::new(),
        next_read: [0; 8],
        output_read: None,
    };
    let mut regs = start.regs;
    // The harness's call: the sentinel (and for a handler, SR) pushed. The
    // frame is on the stack the call used.
    let on_ssp = entry.interrupt || regs.supervisor();
    let mut top = if on_ssp { regs.ssp } else { regs.usp };
    if let Some(depth) = entry.resume {
        // The routine's own pushes are in the state; the caller's return
        // address is the sentinel.
        let at = regs.sp().wrapping_add(depth);
        board.write_long(at, SENTINEL);
        top = at.wrapping_add(4);
    } else if entry.interrupt {
        board.write_long(regs.ssp.wrapping_sub(4), SENTINEL);
        board.write_word(regs.ssp.wrapping_sub(6), regs.sr);
        regs.ssp = regs.ssp.wrapping_sub(6);
        regs.sr = (regs.sr | 0x2000) & !0x8000;
    } else {
        board.write_long(regs.sp().wrapping_sub(4), SENTINEL);
        regs.set_sp(regs.sp().wrapping_sub(4));
    }
    let mut cpu = CpuCore::new();
    cpu.set_cpu_type(CpuType::M68000);
    load(&mut cpu, &mut board, &regs, entry.at);
    let mut traps = Traps {
        hit: None,
        spawns: entry.spawns,
    };
    let ssp_top = regs.ssp;
    let mut low_ssp = ssp_top;
    let mut ran = BTreeSet::new();
    let mut cycles = 0u64;
    // The trap handlers' work on the supervisor stack, when the routine is
    // on the user stack.
    let trap_frame = |low: u32| if on_ssp { 0..0 } else { low..ssp_top };
    let stack = |cpu: &CpuCore| {
        let r = regs_of(cpu);
        if on_ssp {
            r.ssp
        } else {
            r.usp
        }
    };
    let mut low_sp = stack(&cpu);
    for _ in 0..limit {
        let pc = cpu.pc;
        if pc == SENTINEL {
            return finish(
                &cpu,
                board,
                Exit::Return,
                cycles,
                ran,
                low_sp..top,
                trap_frame(low_ssp),
            );
        }
        if let Some(within) = entry.within {
            if !within.iter().any(|&(s, e)| (s..e).contains(&pc)) {
                return finish(
                    &cpu,
                    board,
                    Exit::Jump { to: pc },
                    cycles,
                    ran,
                    low_sp..top,
                    trap_frame(low_ssp),
                );
            }
        }
        if let Some(after) = entry.vblank_after {
            let mask = (cpu.get_sr() >> 8) & 7;
            if cycles >= after && mask < VBLANK_LEVEL {
                return finish(
                    &cpu,
                    board,
                    Exit::Vblank { at: pc },
                    cycles,
                    ran,
                    low_sp..top,
                    trap_frame(low_ssp),
                );
            }
        }
        ran.insert(pc);
        cpu.last_exception_vector = None;
        let step = cpu.step_with_hle_handler(&mut board, &mut traps);
        if let Some(n) = traps.hit {
            return finish(
                &cpu,
                board,
                Exit::Trap { n, at: pc },
                cycles,
                ran,
                low_sp..top,
                trap_frame(low_ssp),
            );
        }
        match step {
            StepResult::Ok { cycles: c } => cycles += c as u64,
            other => return Err(format!("{pc:#07x}: {other:?}")),
        }
        if let Some(v) = cpu.last_exception_vector {
            if !(entry.spawns && (32..34).contains(&v)) {
                return Err(format!("{pc:#07x}: took exception vector {v}"));
            }
        }
        if let Some(a) = board.output_read.take() {
            board.fault("read of the output register", a);
        }
        if !board.faults.is_empty() {
            return Err(format!("{pc:#07x}: {}", board.faults.join(", ")));
        }
        low_sp = low_sp.min(stack(&cpu));
        low_ssp = low_ssp.min(regs_of(&cpu).ssp);
    }
    Err(format!(
        "no exit after {limit} instructions (at {:#07x})",
        cpu.pc
    ))
}

/// Reset the CPU (it reads the ROM's vectors), then set every register
/// and the entry.
fn load(cpu: &mut CpuCore, board: &mut Board, regs: &Regs, pc: u32) {
    cpu.reset(board);
    cpu.set_sr(regs.sr | 0x2000);
    cpu.set_a(7, regs.ssp);
    cpu.set_usp(regs.usp);
    cpu.set_sr(regs.sr);
    for (n, v) in regs.d.iter().enumerate() {
        cpu.set_d(n, *v);
    }
    for (n, v) in regs.a.iter().enumerate() {
        cpu.set_a(n, *v);
    }
    cpu.pc = pc;
    cpu.invalidate_prefetch();
}

fn regs_of(cpu: &CpuCore) -> Regs {
    let sr = cpu.get_sr() & SR_MASK;
    let a7 = cpu.a(7);
    Regs {
        d: std::array::from_fn(|n| cpu.d(n)),
        a: std::array::from_fn(|n| cpu.a(n)),
        ssp: if sr & 0x2000 != 0 { a7 } else { cpu.sp[4] },
        usp: cpu.get_usp(),
        sr,
    }
}

fn finish(
    cpu: &CpuCore,
    board: Board,
    exit: Exit,
    cycles: u64,
    ran: BTreeSet<u32>,
    frame: std::ops::Range<u32>,
    trap_frame: std::ops::Range<u32>,
) -> Result<Run, String> {
    let mut state = board.state;
    state.regs = regs_of(cpu);
    Ok(Run {
        exit,
        state,
        writes: board.writes,
        cycles,
        ran,
        frame,
        trap_frame,
    })
}

/// What the translation side sees: the registers and the engine's memory
/// view over the state.
pub struct Translation<'a, 'b> {
    pub regs: &'a mut Regs,
    pub bus: &'a mut fighter::Bus<'b>,
    /// The RAM. What is the game's state is in [`fighter::Bus::game`], and
    /// its bytes here are dead.
    pub ram: &'a mut Vec<u8>,
    /// The output registers the engine does not hold (the
    /// sound latch at 0xc0001c, and the words of 0xc00012, 0xc00016 and
    /// 0xc0001e), by word from 0xc00010.
    pub outputs: &'a mut [u16; 8],
    /// The input ports, by word from 0xc00000 (the engine
    /// holds only DSW1).
    pub inputs: [u16; 8],
    /// The state's [`State::reads`].
    pub reads: &'a [Vec<u16>; 8],
}

/// What a translation reports besides its state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Translated {
    pub exit: Exit,
    /// Its own count of the original's cycles, if it keeps one.
    pub cycles: Option<u64>,
}

/// Run a translation from `start`: the state it leaves, and what it
/// reports.
pub fn run_translation<F>(rom: &[u8], start: &State, f: F) -> Result<(State, Translated), String>
where
    F: FnOnce(&mut Translation) -> Translated,
{
    let mut state = start.clone();
    let mut game = GameState::load(&state.ram);
    let mut with_data = Vec::new();
    if !state.data.is_empty() {
        with_data.extend_from_slice(rom);
        with_data.resize(DATA as usize, 0xff);
        with_data.extend_from_slice(&state.data);
    }
    let rom = if with_data.is_empty() {
        rom
    } else {
        &with_data
    };
    let mut fg_scroll = state.outputs[2];
    let mut bg_scroll = state.outputs[4];
    let mut gfxctrl = state.outputs[5] as u8;
    let mut flip_screen = gfxctrl & 4 != 0;
    let mut coin_ctrl = state.outputs[0];
    let mut unrecovered = BTreeSet::new();
    let mut effect_stream_calls = BTreeSet::new();
    let mut fix_state = FixState::default();
    let no_fighters = sf_engine::fighter_data::Book::default();
    let mut regs = start.regs;
    let mut outputs = start.outputs;
    let reported = {
        let mut bus = fighter::Bus {
            rom: Rom(rom),
            // From a state no load made, a routine reads the ROM, as the
            // original does: no typed fighters (ADR-0041).
            book: &no_fighters,
            game: &mut game,
            video: &mut state.video,
            fg_scroll: &mut fg_scroll,
            bg_scroll: &mut bg_scroll,
            gfxctrl: &mut gfxctrl,
            flip_screen: &mut flip_screen,
            coin_ctrl: &mut coin_ctrl,
            palette: &mut state.palette,
            dsw1: start.inputs[4],
            unrecovered: &mut unrecovered,
            effect_stream_calls: &mut effect_stream_calls,
            fixes: MatchConfig::faithful().fixes,
            fix_state: &mut fix_state,
            rules: &mut Default::default(),
        };
        f(&mut Translation {
            regs: &mut regs,
            bus: &mut bus,
            ram: &mut state.ram,
            outputs: &mut outputs,
            inputs: start.inputs,
            reads: &start.reads,
        })
    };
    game.project(&mut state.ram);
    if !unrecovered.is_empty() {
        return Err(format!(
            "the translation reached untranslated code at {unrecovered:x?}"
        ));
    }
    if flip_screen != (gfxctrl & 4 != 0) {
        return Err("the translation's flip_screen is not gfxctrl bit 2".into());
    }
    outputs[0] = coin_ctrl;
    outputs[2] = fg_scroll;
    outputs[4] = bg_scroll;
    outputs[5] = (outputs[5] & 0xff00) | gfxctrl as u16;
    state.outputs = outputs;
    state.regs = regs;
    Ok((state, reported))
}

/// A routine the harness checks.
pub struct Routine<'a> {
    pub name: &'a str,
    pub entry: Entry,
    /// Registers dead at the exit, by [`Regs::named`] name ("CCR" for the
    /// flags alone), with the reason.
    pub dead: &'a [(&'a str, &'a str)],
}

/// The first difference between the original's run and the translation's,
/// if any, in this order: the exit, the registers, the RAM, the text
/// layer, the palette, the output registers, the cycles.
pub fn first_difference(
    routine: &Routine,
    original: &Run,
    translated: &(State, Translated),
) -> Option<String> {
    let (t, report) = translated;
    let o = &original.state;
    if report.exit != original.exit {
        return Some(format!(
            "exit differs: original {:x?}, translation {:x?}",
            original.exit, report.exit
        ));
    }
    let dead = |name: &str| routine.dead.iter().any(|(d, _)| *d == name);
    for ((name, ov), (_, tv)) in o.regs.named().into_iter().zip(t.regs.named()) {
        let (ov, tv) = if name == "SR" && dead("CCR") {
            (ov & !0x1f, tv & !0x1f)
        } else {
            (ov, tv)
        };
        if ov != tv && !dead(name) {
            return Some(format!(
                "{name} differs: original {ov:#x}, translation {tv:#x}"
            ));
        }
    }
    let frame = &original.frame;
    for (i, (ob, tb)) in o.ram.iter().zip(&t.ram).enumerate() {
        let a = RAM + i as u32;
        if ob != tb && !frame.contains(&a) && !original.trap_frame.contains(&a) {
            return Some(format!(
                "RAM {a:#08x} differs: original {ob:#04x}, translation {tb:#04x}"
            ));
        }
    }
    for (what, base, ov, tv) in [
        ("text layer", VIDEO, &o.video, &t.video),
        ("palette", PALETTE, &o.palette, &t.palette),
    ] {
        if let Some(i) = (0..ov.len()).find(|&i| ov[i] != tv[i]) {
            return Some(format!(
                "{what} {:#08x} differs: original {:#04x}, translation {:#04x}",
                base + i as u32,
                ov[i],
                tv[i]
            ));
        }
    }
    if let Some(i) = (0..8).find(|&i| o.outputs[i] != t.outputs[i]) {
        return Some(format!(
            "output {:#08x} differs: original {:#06x}, translation {:#06x}",
            OUTPUTS + 2 * i as u32,
            o.outputs[i],
            t.outputs[i]
        ));
    }
    if let Some(c) = report.cycles {
        if c != original.cycles {
            return Some(format!(
                "cycles differ: original {}, translation {c}",
                original.cycles
            ));
        }
    }
    None
}

/// Check that every instruction of `covers` ran, and that none of `dead`
/// did.
pub fn coverage(
    name: &str,
    starts: &[u32],
    covers: &[(u32, u32)],
    dead: &[(u32, &str)],
    ran: &BTreeSet<u32>,
) -> Result<(), String> {
    if let Some((a, _)) = dead.iter().find(|(a, _)| ran.contains(a)) {
        return Err(format!("{name}: {a:#07x} is declared dead but ran"));
    }
    let unrun: Vec<String> = starts
        .iter()
        .copied()
        .filter(|a| covers.iter().any(|&(s, e)| (s..e).contains(a)))
        .filter(|a| !ran.contains(a) && !dead.iter().any(|(d, _)| d == a))
        .map(|a| format!("{a:#07x}"))
        .collect();
    if !unrun.is_empty() {
        return Err(format!("{name}: no state ran {}", unrun.join(", ")));
    }
    Ok(())
}

/// Run `states` synthesized states of `routine` through both sides: the
/// first that differs is the error, with its seed and state number. Every
/// state starts random, then `prepare` applies the routine's
/// preconditions; the original runs from `rom` (which a test may have
/// broken); the addresses that ran in any state are returned for the
/// coverage check.
pub fn check<P, F>(
    routine: &Routine,
    rom: &[u8],
    seed: u64,
    states: usize,
    mut prepare: P,
    mut translation: F,
) -> Result<BTreeSet<u32>, String>
where
    P: FnMut(&mut State, &mut Rng),
    F: FnMut(&mut Translation) -> Translated,
{
    let mut rng = Rng::new(seed);
    let mut ran = BTreeSet::new();
    for n in 0..states {
        let mut start = State::random(&mut rng);
        prepare(&mut start, &mut rng);
        start.through_the_types();
        let original = run_original(rom, &start, routine.entry, LIMIT).map_err(|e| {
            format!(
                "{} state {n} (seed {seed:#x}): the original: {e}",
                routine.name
            )
        })?;
        let translated = run_translation(rom, &start, &mut translation)
            .map_err(|e| format!("{} state {n} (seed {seed:#x}): {e}", routine.name))?;
        if let Some(d) = first_difference(routine, &original, &translated) {
            return Err(format!(
                "{} state {n} (seed {seed:#x}): first difference: {d}\n  start {:x?}",
                routine.name, start.regs
            ));
        }
        ran.extend(original.ran);
    }
    Ok(ran)
}

/// The instructions a run may take. The longest, the service mode's RAM
/// test, takes about 205,000.
const LIMIT: usize = 300_000;
