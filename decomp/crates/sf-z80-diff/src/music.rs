//! The music Z80 program's routines in the differential harness, wired to
//! their translations through `sf_audio::music::seam`.
//!
//! **The memory map** is the music CPU's: the program ROM at 0x0000-0x7fff
//! (the original's, code and tables), RAM at 0xc000-0xc7ff, the sound latch
//! at 0xc800 (read only) and the YM2151 at 0xe000 (address port) and 0xe001
//! (data port; reads of either give the status). Other addresses read 0xff,
//! as the translation reads them, and a write to one is a difference.
//!
//! **RAM** starts random, then a routine's preconditions are applied, and
//! both sides start from the same image. What is compared is the image the
//! routine leaves in the state region (0xc000-0xc5cf, the RAM projection's
//! region), not the order of the writes. The rest of RAM is the stack:
//! the harness starts SP inside it with a return address ([`RETURN`]) on
//! top, so a routine runs as if called. Below SP the stack is not state and
//! is not compared; a write at or above SP is a difference.
//!
//! **Chip and latch reads** get random values, recorded and replayed to the
//! translation in order. A status read with bit 7 set means busy, so a
//! random status takes the write routine's wait loop about half the time.
//! Every access to the chip or the latch is compared, with the T-state at
//! which its memory cycle starts. The emulator gives only each instruction's
//! total, so that T-state is the instruction's start plus the cycle's
//! offset for its form ([`access_offset`]), the offsets the translation
//! charges.
//!
//! **NMIs** don't arrive while a routine runs here. The NMI handler is
//! checked as a routine of its own; where the translation takes an NMI
//! inside a routine (after a block, not after an instruction) only the
//! scenario comparisons check it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use z80::Z80_io;

use super::{load, read_state, Rng, Scripted, State};
use sf_audio::music::projection::STATE_END;
use sf_audio::music::seam::{self, Access, Regs, Routine};

pub const RAM: u16 = 0xc000;
pub const RAM_LEN: usize = 0x800;
pub const LATCH: u16 = 0xc800;
/// The YM2151's address port; the data port is the next address.
pub const CHIP: u16 = 0xe000;
/// The return address the harness leaves on the stack. No code is there.
pub const RETURN: u16 = 0xfff0;

/// The program: the ROM (patchable, for broken copies) and the code map's
/// instruction starts.
pub struct Program {
    pub rom: Vec<u8>,
    pub starts: Vec<u16>,
    /// The same starts, for the check that the original runs only code.
    pub code: HashSet<u16>,
}

impl Program {
    /// `rom` is the 32 KiB `audiocpu` region; `code_map` the text of
    /// `tools/reference/coverage/code-audiocpu.txt`.
    pub fn new(rom: &[u8], code_map: &str) -> Program {
        let starts = super::code_starts(code_map);
        Program {
            rom: rom.to_vec(),
            code: starts.iter().copied().collect(),
            starts,
        }
    }

    /// Replace a byte of the program, for a deliberately broken copy.
    pub fn patch(&mut self, addr: u16, value: u8) {
        self.rom[addr as usize] = value;
    }
}

/// The T-states from an instruction's start to the start of its memory
/// cycle, for the instruction forms that reach the chip or the latch:
/// `ld a,(bc)` / `ld a,(de)` / `ld (bc),a` / `ld (de),a` and `ld r,(hl)` /
/// `ld (hl),r` 4 (after the opcode fetch), `ld (hl),n` 7, `ld a,(nn)` /
/// `ld (nn),a` 10 (after the fetch and two operand reads). None for any
/// other form: the harness then reports it rather than guess.
pub fn access_offset(opcode: u8) -> Option<u64> {
    match opcode {
        0x0a | 0x1a | 0x02 | 0x12 => Some(4),
        0x36 => Some(7),
        0x3a | 0x32 => Some(10),
        0x76 => None, // halt
        0x46 | 0x4e | 0x56 | 0x5e | 0x66 | 0x6e | 0x7e => Some(4),
        0x70..=0x77 => Some(4),
        _ => None,
    }
}

/// A chip or latch access seen during one instruction.
enum Raw {
    Status,
    Latch,
    Write(u8, u8),
}

struct Inner<'a> {
    rom: &'a [u8],
    ram: Vec<u8>,
    rng: &'a mut Rng,
    script: Option<Vec<u8>>,
    pushed: Vec<(u16, u8)>,
    raw: Vec<Raw>,
    status: Vec<u8>,
    latch: Vec<u8>,
    ram_writes: Vec<u16>,
    outside: Vec<(u16, u8)>,
    /// Set by a read in the stack's space during a step.
    stack_read: bool,
}

struct Bus<'a>(RefCell<Inner<'a>>);

impl Z80_io for Bus<'_> {
    fn read_byte(&self, addr: u16) -> u8 {
        let mut b = self.0.borrow_mut();
        if let Some(s) = &b.script {
            return s.get(addr as usize).copied().unwrap_or(0);
        }
        match addr {
            0x0000..=0x7fff => b.rom[addr as usize],
            0xc000..=0xc7ff => {
                if addr >= sf_audio::music::STACK_SPACE {
                    b.stack_read = true;
                }
                b.ram[(addr - RAM) as usize]
            }
            LATCH => {
                let v = b.rng.byte();
                b.latch.push(v);
                b.raw.push(Raw::Latch);
                v
            }
            0xe000 | 0xe001 => {
                let v = b.rng.byte();
                b.status.push(v);
                b.raw.push(Raw::Status);
                v
            }
            _ => 0xff,
        }
    }

    fn write_byte(&mut self, addr: u16, value: u8) {
        let b = self.0.get_mut();
        if b.script.is_some() {
            b.pushed.push((addr, value));
            return;
        }
        match addr {
            0xc000..=0xc7ff => {
                b.ram[(addr - RAM) as usize] = value;
                b.ram_writes.push(addr);
            }
            0xe000 | 0xe001 => b.raw.push(Raw::Write((addr - CHIP) as u8, value)),
            _ => b.outside.push((addr, value)),
        }
    }

    fn port_in(&self, addr: u16) -> u8 {
        panic!("the music program has no port reads, but one read port {addr:#06x}")
    }

    fn port_out(&mut self, addr: u16, _value: u8) {
        panic!("the music program has no port writes, but one wrote port {addr:#06x}")
    }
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

/// What the original routine did.
#[derive(Debug, Clone)]
pub struct Original {
    pub end: State,
    /// The RAM image afterwards.
    pub ram: Vec<u8>,
    /// Every chip and latch access, in order, with its memory cycle's start.
    pub accesses: Vec<Access>,
    /// The values the status and latch reads got, in order.
    pub status: Vec<u8>,
    pub latch: Vec<u8>,
    /// RAM addresses written, in order.
    pub ram_writes: Vec<u16>,
    /// Writes outside RAM and the chip: address, value.
    pub outside: Vec<(u16, u8)>,
    pub exit: u16,
    pub t_states: u64,
    /// The address of each instruction run, in order.
    pub ran: Vec<u16>,
    /// Set when the run stopped at a boundary of the program ([`RAN_DATA`],
    /// [`PAST_TABLE`], [`STACK_STREAM`], [`LOOPS`]) instead of an exit;
    /// `exit` is then where. With it, where the translation must stop
    /// too, when that is known. The reads it made so far are
    /// kept, for the translation.
    pub stopped: Option<(String, Option<u16>)>,
}

/// Run the original from `start` and `ram` at `entry` until the PC reaches
/// one of `exits`, running only inside `inside` and at most `limit`
/// instructions.
#[allow(clippy::too_many_arguments)]
pub fn run_original(
    program: &Program,
    rng: &mut Rng,
    start: &State,
    ram: Vec<u8>,
    entry: u16,
    exits: &[u16],
    inside: &[(u16, u16)],
    limit: usize,
) -> Result<Original, String> {
    let mut bus = Bus(RefCell::new(Inner {
        rom: &program.rom,
        ram,
        rng,
        script: None,
        pushed: Vec::new(),
        raw: Vec::new(),
        status: Vec::new(),
        latch: Vec::new(),
        ram_writes: Vec::new(),
        stack_read: false,
        outside: Vec::new(),
    }));
    let mut cpu = load(&mut bus, start, entry);
    let (mut t_states, mut ran, mut accesses) = (0u64, Vec::new(), Vec::new());
    // The `rst 0x30` site of the jump in progress, while it runs.
    let mut dispatch: Option<u16> = None;
    let mut stopped = None;
    // The stack words a `call` or `rst` pushed (by their low address),
    // including the harness's own return address; a write over one, or its
    // pop, removes it.
    let mut returns: HashSet<u16> = HashSet::from([start.sp]);
    let exit = loop {
        let pc = cpu.pc;
        if exits.contains(&pc) {
            break pc;
        }
        if let Some(site) = dispatch {
            if ran.last() == Some(&0x0033) {
                dispatch = None;
                if let Some(&(_, base, len, stops)) = TABLES.iter().find(|t| t.0 == site) {
                    let entries: Vec<u16> = (0..len)
                        .map(|k| {
                            let at = (base + 2 * k) as usize;
                            u16::from_le_bytes([program.rom[at], program.rom[at + 1]])
                        })
                        .collect();
                    if !entries.contains(&pc) {
                        let why = format!("{PAST_TABLE}{site:#06x}, to {pc:#06x}");
                        stopped = Some((why, Some(stops)));
                        break pc;
                    }
                }
            }
        } else if program.rom.get(pc as usize) == Some(&0xf7) {
            dispatch = Some(pc);
        }
        if !program.code.contains(&pc) {
            stopped = Some((format!("{RAN_DATA}{pc:#06x}"), None));
            break pc;
        }
        if !inside.iter().any(|&(s, e)| (s..e).contains(&pc)) {
            return Err(format!("the original left the routine at {pc:#06x}"));
        }
        if ran.len() == limit {
            let tail: BTreeSet<u16> = ran[limit - 200..].iter().copied().collect();
            let tail: Vec<String> = tail.iter().map(|a| format!("{a:04x}")).collect();
            let why = format!(
                "{LOOPS}{limit} instructions without an exit; at the end it ran {}",
                tail.join(" ")
            );
            stopped = Some((why, None));
            break pc;
        }
        ran.push(pc);
        let at = t_states;
        let (sp0, writes0) = (cpu.sp, bus.0.get_mut().ram_writes.len());
        t_states += cpu.step(&mut bus) as u64;
        for &a in &bus.0.get_mut().ram_writes[writes0..] {
            returns.remove(&a);
            returns.remove(&a.wrapping_sub(1));
        }
        let op = program.rom.get(pc as usize).copied().unwrap_or(0);
        let calls = op == 0xcd || op & 0xc7 == 0xc4 || op & 0xc7 == 0xc7;
        if calls && cpu.sp == sp0.wrapping_sub(2) {
            returns.insert(cpu.sp);
        }
        if is_return(&program.rom, pc) && cpu.sp == sp0.wrapping_add(2) && !returns.remove(&sp0) {
            let to = cpu.pc;
            stopped = Some((format!("{STRAY_RETURN}{pc:#06x}, to {to:#06x}"), None));
            break to;
        }
        let raw = std::mem::take(&mut bus.0.get_mut().raw);
        let stack_read = std::mem::take(&mut bus.0.get_mut().stack_read);
        if let Some(&(_, routine)) = STREAM_READS.iter().find(|r| stack_read && r.0 == pc) {
            stopped = Some((format!("{STACK_STREAM}{pc:#06x}"), Some(routine)));
            break pc;
        }
        if !raw.is_empty() {
            let op = program.rom[pc as usize];
            let Some(off) = access_offset(op) else {
                return Err(format!(
                    "the instruction at {pc:#06x} (opcode {op:#04x}) reaches the chip or the latch, \
                     and the harness has no access timing for its form"
                ));
            };
            for r in raw {
                accesses.push(match r {
                    Raw::Status => Access::Status(at + off),
                    Raw::Latch => Access::Latch(at + off),
                    Raw::Write(port, data) => Access::Write {
                        port,
                        data,
                        t: at + off,
                    },
                });
            }
        }
    };
    let end = read_state(&mut cpu, &mut bus);
    let b = bus.0.into_inner();
    Ok(Original {
        end,
        ram: b.ram,
        accesses,
        status: b.status,
        latch: b.latch,
        ram_writes: b.ram_writes,
        outside: b.outside,
        exit,
        t_states,
        ran,
        stopped,
    })
}

/// How [`run_original`]'s error begins when the original runs an address
/// that is not an instruction of the code map: a jump through a table
/// entry past the table's end, into data. That is outside the program's
/// code, so outside what is ported: the translation must stop there and
/// say so (`RunsOff`), and the state is counted as out of the code.
pub const RAN_DATA: &str = "the original ran data as code at ";

/// The original instructions after which [`compare`] gives up on a run;
/// the seam's T-state budget covers as many.
pub const LIMIT: usize = 5_000_000;

/// How [`run_original`]'s error begins when the original runs its limit
/// of instructions without reaching an exit.
pub const LOOPS: &str = "the original did not finish: ";

/// The jump tables whose ends the program does not check: an `rst 0x30`
/// site, the table after it, the number of entries the program's data
/// uses, and where the translation stops for a larger index. A larger index
/// reads its target from the bytes after the table, code and data, and jumps
/// there.
///
/// - 0x0e68, the effect stream's opcodes 0-5. Every stream behind the
///   command table's 0x40 entries uses only these, as a walk of them
///   shows. Larger opcodes come only from streams elsewhere: those the
///   commands from 0x40 up start from other bytes, and random ones.
pub const TABLES: &[(u16, u16, u16, u16)] = &[(0x0e68, 0x0e69, 6, 0x0e62)];

/// How [`run_original`]'s error begins when the original jumps through
/// one of [`TABLES`] past its end: outside the program's code as written,
/// like [`RAN_DATA`]; the translation must stop there and say so.
pub const PAST_TABLE: &str = "the original jumped past the end of the table at ";

/// The stream reads (`ld a,(hl)` at 0x0a20 and 0x0fa6), whose pointers
/// may run anywhere.
/// Each with the routine it belongs to, where the translation stops.
const STREAM_READS: [(u16, u16); 2] = [(0x0a20, 0x0a1a), (0x0fa6, 0x0fa0)];

/// How [`run_original`]'s stop begins when a stream read reaches the
/// stack's space (`sf_audio::music::STACK_SPACE` on). The ROM's streams
/// are in ROM; one that runs into the stack reads the original's own
/// return addresses, which the translation keeps on the Rust call stack.
/// It is outside the program's data, and the translation stops there
/// and says so.
pub const STACK_STREAM: &str = "a stream read the stack's space at ";

/// The sequencer's code: its tick, the channels' events, opcodes, patches
/// and key-ons (0x0424-0x0a2a), the arithmetic (0x010e-0x019d) and the
/// table read `rst 0x20`.
const SEQUENCER: &[(u16, u16)] = &[
    (0x0020, 0x0027),
    (0x010e, 0x0117),
    (0x0155, 0x019d),
    (0x0424, 0x0a08),
    (0x0a10, 0x0a2a),
];

/// A routine no code calls, run on its own from random registers and RAM;
/// it may run the code it jumps to.
const fn uncalled(covers: &'static [(u16, u16)], held: &'static [&'static str]) -> Spec {
    Spec {
        covers,
        may_run: ANYWHERE,
        exits: &[RETURN],
        dead: &[],
        dead_regs: held,
        sp: None,
    }
}

/// How [`run_original`]'s stop begins when a return pops a word that no
/// `call` or `rst` pushed: opcode 0xf's unwinding inside double speed
/// takes the channel loop's saved BC as a return address. Where it goes
/// then depends on a register the program never meant as an address;
/// it is outside the program's control flow, and the translation stops
/// there and says so.
pub const STRAY_RETURN: &str = "a return went where no call returns, at ";

/// Whether the instruction at `pc` is a return (`ret`, `ret cc`, `reti`,
/// `retn`; a `ret cc` not taken goes on to `pc + 1`).
fn is_return(rom: &[u8], pc: u16) -> bool {
    let op = rom.get(pc as usize).copied().unwrap_or(0);
    op == 0xc9
        || op & 0xc7 == 0xc0
        || (op == 0xed && matches!(rom.get(pc as usize + 1), Some(0x4d | 0x45)))
}

/// What the harness needs to know about a routine.
pub struct Spec {
    /// The routine's own code, every instruction of which must run.
    pub covers: &'static [(u16, u16)],
    /// The code it may run (its own, and the routines it calls).
    pub may_run: &'static [(u16, u16)],
    /// Where it ends.
    pub exits: &'static [u16],
    /// Instructions of `covers` that can never run, and why.
    pub dead: &'static [(u16, &'static str)],
    /// Registers dead at its exits, with the reason in the routine's docs.
    pub dead_regs: &'static [&'static str],
    /// SP at the exit: None for a called routine (it pops its return
    /// address), or the value it is left at.
    pub sp: Option<u16>,
}

/// Every register but SP and I: dead where a routine ends in the idle
/// loop, directly or through the handler's `ei; reti`. The idle loop reads
/// no register, and the handler and every routine it calls are checked
/// from random registers, so nothing reads a register left from before.
pub const ALL: &[&str] = &[
    "A", "F", "B", "C", "D", "E", "H", "L", "A'", "F'", "B'", "C'", "D'", "E'", "H'", "L'", "IX",
    "IY",
];

/// The whole program's code, for routines that may run anything.
const ANYWHERE: &[(u16, u16)] = &[(0x0000, 0x8000)];

/// The command intake and what it reaches: the intake, channel loading,
/// the effect start, the special commands, the effect-slot stops, the
/// re-establishing of the music, the stop of the music and the saved
/// tune's discard; and the `rst` helpers it uses (0x18 add A to HL, 0x28 a
/// table's word, 0x30 a jump through a table). The saved tune's pop
/// (0x03a7..0x0412) is checked on its own: from the intake it always
/// follows the discard, so its path for a channel with a stream never runs
/// there.
const INTAKE: &[(u16, u16)] = &[
    (0x0018, 0x001e),
    (0x0028, 0x002f),
    (0x0030, 0x0034),
    (0x019d, 0x03a7),
    (0x0412, 0x0424),
];

pub fn spec(routine: Routine) -> Spec {
    match routine {
        Routine::ChipWrite => Spec {
            covers: &[(0x00fc, 0x010e)],
            may_run: &[(0x00fc, 0x010e)],
            exits: &[RETURN],
            dead: &[],
            dead_regs: &[],
            sp: None,
        },
        Routine::Nmi => Spec {
            covers: &[(0x0066, 0x0070)],
            may_run: &[(0x0066, 0x0070)],
            exits: &[RETURN],
            dead: &[],
            dead_regs: &[],
            sp: None,
        },
        // Power-on: the reset code, then 0x0070 on (RAM cleared, every
        // channel muted and keyed off, the timers stopped and loaded, a
        // delay), ending at the idle loop with SP at the stack's top.
        Routine::Boot => Spec {
            covers: &[(0x0000, 0x0009), (0x0070, 0x00fc)],
            may_run: &[(0x0000, 0x0009), (0x0070, 0x010e)],
            exits: &[0x0009],
            dead: &[],
            dead_regs: ALL,
            sp: Some(0xc800),
        },
        Routine::Interrupt => Spec {
            covers: &[(0x0038, 0x005b)],
            may_run: ANYWHERE,
            // Or the idle loop, after opcode 0xa restarts the program.
            exits: &[RETURN, IDLE_LOOP.0],
            dead: &[],
            dead_regs: ALL,
            sp: None,
        },
        Routine::Commands => Spec {
            covers: INTAKE,
            may_run: ANYWHERE,
            exits: &[RETURN],
            dead: &[],
            dead_regs: ALL,
            sp: None,
        },
        // Its callers continue in the handler's `ei; reti` (through the
        // stop of the music) or at 0x0440 after a tune's end, inside the
        // sequencer's tick, whose own check runs this pop inside it: so no
        // register it leaves is read unchecked.
        // The players: both slots' ticks, the slides, the event reads and
        // opcodes, the patch loads, and the key-on with the players' copy of
        // the operator levels. The handler goes on to the sequencer, which
        // its check runs from random registers.
        Routine::Effects => Spec {
            covers: &[(0x0a9b, 0x0fb0)],
            may_run: ANYWHERE,
            exits: &[RETURN],
            dead: &[(
                0x0c7b,
                "`ld a,0x7f`, the first clamp of the players' key scaling: 0x0cac returns \
                 at most 0x1f (`and 0x1f`) and the nibble added is at most 0x0f, so the \
                 sum never carries or reaches 0x80",
            )],
            dead_regs: ALL,
            sp: None,
        },
        // The sequencer: the music's channels and the saved tune's, their
        // count-downs and gates, the event reads and opcodes, the patch
        // loads, the key-ons and their levels, and the arithmetic. It is
        // the handler's last call; the handler reads no register after it
        // before `ei; reti`, so every register is dead at its exit.
        Routine::Sequencer => Spec {
            covers: SEQUENCER,
            may_run: ANYWHERE,
            // Or the idle loop, after opcode 0xa restarts the program.
            exits: &[RETURN, IDLE_LOOP.0],
            dead: &[(
                0x061a,
                "`ld a,0x7f`, the first clamp of the music's key scaling: 0x064b returns \
                 at most 0x1f (`and 0x1f`) and the nibble added is at most 0x0f, so the \
                 sum never carries or reaches 0x80",
            )],
            dead_regs: ALL,
            sp: None,
        },
        // These three have no caller, so their registers are compared in
        // full: every one is held or left unchanged.
        Routine::Div8 => uncalled(&[(0x0117, 0x0138)], &[]),
        Routine::Ratio8 => uncalled(&[(0x0138, 0x0155)], &[]),
        Routine::MuteCh => uncalled(&[(0x0a08, 0x0a10)], &[]),
        Routine::PopSaved => Spec {
            covers: &[(0x03a7, 0x0412)],
            may_run: ANYWHERE,
            exits: &[RETURN],
            dead: &[],
            dead_regs: ALL,
            sp: None,
        },
    }
}

/// The channel blocks (eight at 0xc100, their saved copy at 0xc300).
const CHANNELS: [u16; 2] = [0xc100, 0xc300];
/// The two sound-effect slots, each with eight 8-byte channel records from
/// +0x10.
const EFFECT_SLOTS: [u16; 2] = [0xc500, 0xc580];

/// A synthesized starting state: random registers and RAM, with SP inside
/// the stack (0xc7e0-0xc7fe, where the program's calls run) and [`RETURN`]
/// on top of it, and the invariants the program keeps:
/// - each channel's patch pointer (+0x18/+0x19, big-endian) is 0x6b00 +
///   0x29 x its patch number (+0x17), as the music's patch loading
///   (0x08c4) sets both;
/// - each effect channel record's patch pointer (+4/+5) is 0x6b00 + 0x29 x
///   its patch number (+3), as the players' patch loading (0x0ebc) sets
///   both.
///
/// A patch number is any byte (it comes from a stream), so a pointer runs
/// up to 0x9557 and a patch's 0x29 bytes up to 0x957f: past the ROM they
/// read 0xff on both sides, and never reach RAM, the latch or the chip.
/// Every other byte is random.
///
/// Some states are targeted at rare paths (below), without narrowing them.
///
/// The handler gets the players' and the sequencer's targeted states
/// together, so the whole of a timer interrupt runs from random RAM.
pub fn synthesize(routine: Routine, rng: &mut Rng) -> (State, Vec<u8>) {
    let mut s = State::random(rng);
    let mut ram: Vec<u8> = (0..RAM_LEN).map(|_| rng.byte()).collect();
    let pointer = |patch: u8| (0x6b00 + 0x29 * patch as u16).to_be_bytes();
    for base in CHANNELS {
        for ch in 0..8 {
            let at = (base - RAM) as usize + 0x30 * ch;
            let p = pointer(ram[at + 0x17]);
            ram[at + 0x18..at + 0x1a].copy_from_slice(&p);
        }
    }
    for slot in EFFECT_SLOTS {
        for k in 0..8 {
            let at = (slot - RAM) as usize + 0x10 + 8 * k;
            let p = pointer(ram[at + 3]);
            ram[at + 4..at + 6].copy_from_slice(&p);
        }
    }
    // Targeted states for the players (not a narrowing: every value stays
    // possible).
    // - A slot's countdown (+3/+4) reaches zero once per event, and only
    //   then are its events read; random RAM would make it zero one time
    //   in 65,536, so half the states start a slot at zero.
    // - Opcode 4 ends its loop when its counter (+0xf) reaches the count;
    //   an eighth of those slots get an opcode 4 at their stream pointer
    //   (somewhere in 0xc040-0xc0bf) with the counter one short.
    let whole = routine == Routine::Interrupt;
    if routine == Routine::Effects || whole {
        for slot in EFFECT_SLOTS {
            let at = (slot - RAM) as usize;
            if rng.next_u64().is_multiple_of(2) {
                ram[at + 3] = 0;
                ram[at + 4] = 0;
                if rng.next_u64().is_multiple_of(8) {
                    let stream = 0x40 + (rng.next_u64() % 0x80) as usize;
                    let count = rng.byte() | 1;
                    ram[stream] = 4;
                    ram[stream + 1] = count;
                    ram[at + 0xf] = count - 1;
                    ram[at + 1..at + 3].copy_from_slice(&(RAM + stream as u16).to_be_bytes());
                }
            }
        }
    }
    // The sequencer: 0xc010 (the saved tune's silent tick) is clear between
    // ticks; the sequencer alone writes it, and clears it before it
    // returns. Targeted states, as for the players: half the channels with
    // their countdown (+2/+3) at 0 or 1, so their events are read; half
    // with no tie count (+0xc low nibble), so their notes key on; a
    // quarter with their gate (+8/+9) about to end; an eighth of the
    // channels reading events at a repeat that ends. Three quarters of the
    // streams start in the state region: a random pointer into the ROM
    // often meets its zero padding, which reads as opcode 0 with its byte
    // for tens of thousands of events before an end.
    if routine == Routine::Sequencer || whole {
        ram[0x010] = 0;
        for base in CHANNELS {
            for ch in 0..8 {
                let at = (base - RAM) as usize + 0x30 * ch;
                if !rng.next_u64().is_multiple_of(4) {
                    let stream = RAM + (rng.next_u64() % STATE_END as u64) as u16;
                    ram[at..at + 2].copy_from_slice(&stream.to_be_bytes());
                }
                if rng.next_u64().is_multiple_of(2) {
                    ram[at + 2] = 0;
                    ram[at + 3] = (rng.next_u64() % 2) as u8;
                    // An eighth of those read a repeat (opcode 0xc-0xe) whose
                    // counter is at its count, so the repeat ends.
                    if rng.next_u64().is_multiple_of(8) {
                        let stream = 0x40 + (rng.next_u64() % 0x80) as usize;
                        let op = 0x0c + (rng.next_u64() % 3) as u8;
                        let count = rng.byte() | 1;
                        ram[stream] = op;
                        ram[stream + 1] = count;
                        ram[at + 0x2d + (op - 0x0c) as usize] = count;
                        ram[at..at + 2].copy_from_slice(&(RAM + stream as u16).to_be_bytes());
                    }
                }
                if rng.next_u64().is_multiple_of(2) {
                    ram[at + 0xc] &= 0xf0;
                }
                if rng.next_u64().is_multiple_of(4) {
                    ram[at + 8] = 0;
                    ram[at + 9] = 1;
                }
            }
        }
    }
    let top = 0xc800 - 2 * (rng.next_u64() % 16) as u16;
    s.sp = top - 2;
    let at = (s.sp - RAM) as usize;
    ram[at..at + 2].copy_from_slice(&RETURN.to_le_bytes());
    (s, ram)
}

fn regs(s: &State) -> Regs {
    let [a, f] = s.af.to_be_bytes();
    let [b, c] = s.bc.to_be_bytes();
    let [d, e] = s.de.to_be_bytes();
    let [h, l] = s.hl.to_be_bytes();
    Regs {
        a,
        f,
        b,
        c,
        d,
        e,
        h,
        l,
        ix: s.ix,
        iy: s.iy,
        a2: (s.af2 >> 8) as u8,
        f2: s.af2 as u8,
    }
}

/// The first difference between the original and the translation, or None:
/// the exit, writes outside RAM and the chip, the chip and latch accesses
/// in order, the state region of RAM, the stack above the routine's frame,
/// the registers, SP, the T-states.
pub fn first_difference(
    start: &State,
    start_ram: &[u8],
    original: &Original,
    run: &seam::Run,
    exit: u16,
    dead: &[&str],
    sp: Option<u16>,
) -> Option<String> {
    if original.exit != exit {
        return Some(format!(
            "the exit differs: the original went on to {:#06x}, the translation to {exit:#06x}",
            original.exit
        ));
    }
    if let Some((a, v)) = original.outside.first() {
        return Some(format!(
            "the original wrote {v:#04x} at {a:#06x}, outside RAM and the chip"
        ));
    }
    let n = original.accesses.len().max(run.accesses.len());
    for k in 0..n {
        let (o, t) = (original.accesses.get(k), run.accesses.get(k));
        if o != t {
            return Some(format!(
                "chip or latch access {} differs: the original made {o:?}, the translation {t:?}",
                k + 1
            ));
        }
    }
    for i in 0..STATE_END {
        if original.ram[i] != run.ram[i] {
            return Some(format!(
                "RAM {:#06x} differs: the original leaves {:#04x}, the translation {:#04x} (it was {:#04x})",
                RAM as usize + i,
                original.ram[i],
                run.ram[i],
                start_ram[i]
            ));
        }
    }
    // The return address sits at the entry SP; the frame is below it. (A
    // routine that sets SP itself, power-on, owns the whole stack.)
    if let Some(a) = original.ram_writes.iter().find(|&&a| {
        sp.is_none()
            && a >= start.sp
            && original.ram[(a - RAM) as usize] != start_ram[(a - RAM) as usize]
    }) {
        return Some(format!(
            "the original changed {a:#06x}, at or above its stack frame (SP was {:#06x})",
            start.sp
        ));
    }
    for (name, value) in original.end.named() {
        let want = if name == "SP" {
            // A called routine returns by popping its return address.
            sp.unwrap_or(start.sp.wrapping_add(2))
        } else if let Some(&(_, v)) = run.held.iter().find(|(n, _)| *n == name) {
            v
        } else if dead.contains(&name) {
            continue;
        } else {
            start.named().iter().find(|(n, _)| *n == name).unwrap().1
        };
        if value != want {
            let whose = if name == "SP" {
                "the return leaves"
            } else if run.held.iter().any(|(n, _)| *n == name) {
                "the translation has"
            } else {
                "the translation leaves it unchanged at"
            };
            return Some(format!(
                "{name} differs: the original ends with {value:#x}, {whose} {want:#x}"
            ));
        }
    }
    if original.t_states != run.t_states {
        return Some(format!(
            "the T-states differ: the original takes {}, the translation {}",
            original.t_states, run.t_states
        ));
    }
    None
}

/// How one state came out.
pub enum Compared {
    /// Both ran: the first difference, and the instructions the original
    /// ran.
    Ran(Option<String>, Vec<u16>),
    /// The original ran off its program at this address, and the translation
    /// said so.
    OutOfCode(u16),
    /// Neither side finished: the original ran its limit of instructions
    /// and the translation its budget of T-states.
    Hangs,
}

/// Run `routine` on both sides from one state.
pub fn compare(
    routine: Routine,
    program: &Program,
    rng: &mut Rng,
    start: &State,
    ram: &[u8],
) -> Result<Compared, String> {
    let sp = spec(routine);
    let original = run_original(
        program,
        rng,
        start,
        ram.to_vec(),
        routine.entry(),
        sp.exits,
        sp.may_run,
        // An effect stream may run through tens of thousands of opcode 0
        // bytes (ROM padding, RAM) in one tick: long, but finite.
        LIMIT,
    )?;
    if let Some((e, site)) = &original.stopped {
        let ran = seam::run(
            routine,
            &regs(start),
            &program.rom,
            ram.to_vec(),
            &original.status,
            &original.latch,
        );
        return Ok(match ran {
            Err(t) if e.starts_with(LOOPS) && t.contains("budget") => Compared::Hangs,
            Err(t)
                if !e.starts_with(LOOPS)
                    && t.contains("runs off its program")
                    && site.is_none_or(|s| t.ends_with(&format!("{s:#06x}"))) =>
            {
                Compared::OutOfCode(original.exit)
            }
            Err(t) => Compared::Ran(
                Some(format!("{e}, and the translation failed: {t}")),
                vec![],
            ),
            Ok(_) => Compared::Ran(Some(format!("{e}, but the translation finished")), vec![]),
        });
    }
    let run = seam::run(
        routine,
        &regs(start),
        &program.rom,
        ram.to_vec(),
        &original.status,
        &original.latch,
    )?;
    // A restart ends at the idle loop with power-on's stack, which owns the
    // whole of it.
    let (exit, end_sp) = if run.restarted {
        (IDLE_LOOP.0, Some(0xc800))
    } else {
        (sp.exits[0], sp.sp)
    };
    Ok(Compared::Ran(
        first_difference(start, ram, &original, &run, exit, sp.dead_regs, end_sp),
        original.ran,
    ))
}

/// The idle loop (0x0009..0x000c), where power-on leaves the CPU.
pub const IDLE_LOOP: (u16, u16) = (0x0009, 0x000c);
/// The timer interrupt's handler.
pub const HANDLER: u16 = 0x0038;

fn idle_bus<'a>(program: &'a Program, rng: &'a mut Rng) -> Bus<'a> {
    Bus(RefCell::new(Inner {
        rom: &program.rom,
        ram: vec![0u8; RAM_LEN],
        rng,
        script: None,
        pushed: Vec::new(),
        raw: Vec::new(),
        status: Vec::new(),
        latch: Vec::new(),
        ram_writes: Vec::new(),
        stack_read: false,
        outside: Vec::new(),
    }))
}

/// Run the original's idle loop from its `ei` (T-state 0), with the
/// interrupt in mode 1 requested at T-state `request`, until it reaches the
/// handler: the T-state at which it does, and the instructions run. As for
/// the ADPCM program's loop, a first pass finds the instruction that ends
/// at or after the request and a second asserts the request before it;
/// whether it is taken there (not at the end of `ei`) and the acceptance's
/// T-states are the emulator's.
pub fn run_idle(
    program: &Program,
    rng: &mut Rng,
    start: &State,
    request: u64,
) -> Result<(u64, Vec<u16>), String> {
    let mut ends = Vec::new();
    {
        let mut bus = idle_bus(program, rng);
        let mut cpu = load(&mut bus, start, IDLE_LOOP.0);
        cpu.interrupt_mode = 1;
        let mut t = 0u64;
        while t < request {
            if ends.len() == 1000 {
                return Err(format!("no instruction ended by T-state {request}"));
            }
            t += cpu.step(&mut bus) as u64;
            ends.push(t);
        }
    }
    let at = ends.len().saturating_sub(1);
    let mut bus = idle_bus(program, rng);
    let mut cpu = load(&mut bus, start, IDLE_LOOP.0);
    cpu.interrupt_mode = 1;
    let (mut t, mut ran) = (0u64, Vec::new());
    for k in 0..1000 {
        if cpu.pc == HANDLER && k > 0 {
            return Ok((t, ran));
        }
        if k == at {
            cpu.assert_irq(0xff);
        }
        ran.push(cpu.pc);
        t += cpu.step(&mut bus) as u64;
    }
    Err("the interrupt was not taken within 1000 instructions".to_owned())
}

/// Check the idle loop and the interrupt that leaves it: from random
/// registers at its `ei` and a request at a random T-state up to `span`,
/// the T-state at which the handler starts.
pub fn check_idle(
    rom: &[u8],
    code_map: &str,
    seed: u64,
    states: usize,
    span: u64,
) -> Result<(), String> {
    let mut rng = Rng::new(seed);
    let program = Program::new(rom, code_map);
    let mut ran = BTreeSet::new();
    for k in 0..states {
        let mut start = State::random(&mut rng);
        start.sp = 0xc800;
        let request = rng.next_u64() % span;
        let (original, r) = run_idle(&program, &mut rng, &start, request)?;
        ran.extend(r);
        let translated = seam::idle(request);
        if original != translated {
            return Err(format!(
                "the idle loop, state {k} of seed {seed}: an interrupt requested at T-state {request} \
                 reaches 0x0038 at T-state {original} in the original, {translated} in the translation"
            ));
        }
    }
    super::coverage("the idle loop", &program.starts, &[IDLE_LOOP], &[], &ran)
}

/// The instructions run over a check, and the transitions between them
/// (an instruction and the next one run), for branch coverage.
#[derive(Debug, Default)]
pub struct Coverage {
    pub ran: BTreeSet<u16>,
    pub steps: BTreeSet<(u16, u16)>,
    /// States in which the original ran data as code, by where.
    pub out_of_code: Vec<u16>,
    /// States in which neither side finished.
    pub hangs: usize,
}

/// Check `routine` over `states` synthesized states from `seed`, with
/// `prepare` applied to the program. Every instruction of the routine must
/// run in some state; the error names the first state that differs, the
/// difference and the state, or the instructions not run.
pub fn check(
    routine: Routine,
    rom: &[u8],
    code_map: &str,
    seed: u64,
    states: usize,
    prepare: impl Fn(&mut Program),
) -> Result<Coverage, String> {
    let mut rng = Rng::new(seed);
    let mut program = Program::new(rom, code_map);
    prepare(&mut program);
    let mut cov = Coverage::default();
    for k in 0..states {
        let (start, ram) = synthesize(routine, &mut rng);
        let (diff, ran) = match compare(routine, &program, &mut rng, &start, &ram)? {
            Compared::Ran(diff, ran) => (diff, ran),
            Compared::OutOfCode(at) => {
                cov.out_of_code.push(at);
                continue;
            }
            Compared::Hangs => {
                cov.hangs += 1;
                continue;
            }
        };
        if let Some(d) = diff {
            return Err(format!(
                "{routine:?}, state {k} of seed {seed}: first difference: {d}\n  start: {start}"
            ));
        }
        cov.steps.extend(ran.windows(2).map(|w| (w[0], w[1])));
        cov.ran.extend(ran);
    }
    let sp = spec(routine);
    super::coverage(
        &format!("{routine:?}"),
        &program.starts,
        sp.covers,
        sp.dead,
        &cov.ran,
    )?;
    Ok(cov)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `code` at 0x0000 of an otherwise empty ROM.
    fn program(code: &[u8]) -> Program {
        let mut rom = vec![0u8; 0x8000];
        rom[..code.len()].copy_from_slice(code);
        Program {
            rom,
            starts: vec![0],
            code: (0..code.len() as u16).collect(),
        }
    }

    fn run(code: &[u8], seed: u64) -> (State, Vec<u8>, Original) {
        let p = program(code);
        let mut rng = Rng::new(seed);
        let (start, ram) = synthesize(Routine::Nmi, &mut rng);
        let o = run_original(
            &p,
            &mut rng,
            &start,
            ram.clone(),
            0,
            &[RETURN],
            &[(0, code.len() as u16)],
            100,
        )
        .unwrap();
        (start, ram, o)
    }

    #[test]
    fn a_called_routine_returns_to_the_harness_with_sp_balanced() {
        for seed in 0..50 {
            let (start, _, o) = run(&[0xc9], seed); // ret
            assert_eq!(o.exit, RETURN);
            assert_eq!(o.end.sp, start.sp + 2);
            assert_eq!(o.t_states, 10);
        }
    }

    #[test]
    fn chip_and_latch_reads_are_recorded_with_their_memory_cycles() {
        // ld a,(0xe001); ld bc,0xc800; ld a,(bc); ld (0xe000),a; ld hl,0xe001; ld (hl),a; ret
        let code = [
            0x3a, 0x01, 0xe0, 0x01, 0x00, 0xc8, 0x0a, 0x32, 0x00, 0xe0, 0x21, 0x01, 0xe0, 0x77,
            0xc9,
        ];
        let (_, _, o) = run(&code, 7);
        let v = o.latch[0];
        assert_eq!(o.status.len(), 1);
        assert_eq!(
            o.accesses,
            vec![
                Access::Status(10),
                Access::Latch(13 + 10 + 4),
                Access::Write {
                    port: 0,
                    data: v,
                    t: 13 + 10 + 7 + 10
                },
                Access::Write {
                    port: 1,
                    data: v,
                    t: 13 + 10 + 7 + 13 + 10 + 4
                },
            ]
        );
    }

    #[test]
    fn an_access_of_an_untimed_form_is_reported() {
        // ld ix,0xe001; ld a,(ix+0); ret
        let p = program(&[0xdd, 0x21, 0x01, 0xe0, 0xdd, 0x7e, 0x00, 0xc9]);
        let mut rng = Rng::new(1);
        let (start, ram) = synthesize(Routine::Nmi, &mut rng);
        let e = run_original(&p, &mut rng, &start, ram, 0, &[RETURN], &[(0, 8)], 10).unwrap_err();
        assert!(e.contains("no access timing"), "{e}");
    }

    fn translated(o: &Original) -> seam::Run {
        seam::Run {
            ram: o.ram.clone(),
            held: vec![],
            accesses: o.accesses.clone(),
            t_states: o.t_states,
            restarted: false,
        }
    }

    #[test]
    fn the_state_region_is_compared_and_the_stack_below_sp_is_not() {
        // push af; pop af; ld (0xc123),a; ret
        let (start, ram, o) = run(&[0xf5, 0xf1, 0x32, 0x23, 0xc1, 0xc9], 3);
        let a = (start.af >> 8) as u8;
        assert_eq!(o.ram[0x123], a);
        assert_eq!(o.ram_writes.len(), 3, "the push and the store");
        // The translation's image needs only the state region right.
        let mut same = translated(&o);
        same.ram[STATE_END..].fill(0);
        assert_eq!(
            first_difference(&start, &ram, &o, &same, RETURN, &[], None),
            None
        );
        let mut wrong = translated(&o);
        wrong.ram[0x123] ^= 1;
        let d = first_difference(&start, &ram, &o, &wrong, RETURN, &[], None).unwrap();
        assert!(d.starts_with("RAM 0xc123 differs"), "{d}");
    }

    #[test]
    fn a_write_at_or_above_the_frame_is_a_difference() {
        // ld hl,0; add hl,sp; inc hl; inc hl; ld (hl),0x55; ret: writes just above the return address
        let (start, ram, o) = run(&[0x21, 0, 0, 0x39, 0x23, 0x23, 0x36, 0x55, 0xc9], 4);
        let d = first_difference(
            &start,
            &ram,
            &o,
            &translated(&o),
            RETURN,
            &["H", "L", "F"],
            None,
        );
        let d = d.unwrap();
        assert!(d.contains("at or above its stack frame"), "{d}");
    }

    #[test]
    fn writes_outside_ram_and_the_chip_are_differences() {
        // ld (0x4000),a; ret
        let (start, ram, o) = run(&[0x32, 0x00, 0x40, 0xc9], 5);
        let d = first_difference(&start, &ram, &o, &translated(&o), RETURN, &[], None).unwrap();
        assert!(d.contains("outside RAM and the chip"), "{d}");
    }

    #[test]
    fn registers_must_be_held_unchanged_or_dead() {
        // inc b; ret
        let (start, ram, o) = run(&[0x04, 0xc9], 6);
        let d = first_difference(&start, &ram, &o, &translated(&o), RETURN, &["F"], None).unwrap();
        assert!(d.starts_with("B differs"), "{d}");
        let mut held = translated(&o);
        held.held = vec![("B", o.end.bc >> 8)];
        assert_eq!(
            first_difference(&start, &ram, &o, &held, RETURN, &["F"], None),
            None
        );
    }
}
