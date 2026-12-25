//! The differential harness's view of the 68000 translation (ADR-0002):
//! runs one translated routine from the original's registers
//! and memory and leaves what it did in the same terms. Only the harness
//! (`crates/sf-m68k-diff`) turns this on (feature `seam`).
//!
//! The engine keeps no 68000 registers: its tasks hold their places as
//! continuations, and its routines take and return values. So each routine
//! here runs the engine's own code for what reaches memory and the ports,
//! and keeps the registers the original leaves: the stack pointers and the
//! pushes on them (which go to the RAM the harness hands over with them), the values
//! left in registers, and the flags. Where a register's value comes from
//! memory the engine wrote, it is read back from there.
//!
//! The entry helpers ([`call`], [`handler`], [`resume`]) make the harness's
//! own entry on the translation's side, so that the routines' `rts` and
//! `rte` find the return address the original finds.

pub mod display;
pub mod fighters;
pub mod flow;
pub mod hits;
pub mod inputs;
mod memory;
pub mod opponent;
pub mod places;
mod regs;
pub mod service;

use crate::fighter::Bus;
use crate::scheduler::boot;
use crate::scheduler::state::{SlotState, VBLANK_DONE};
use crate::scheduler::supervisor::{self, Frame, IO_BASE, USER_BYTE};
use crate::scheduler::vblank::{self, VblankRead, VblankStep};
use crate::scheduler::{speed_sleep_frames, Slot};
use crate::tasks::Io;
use memory::{SLOT_SR, SLOT_USP};
pub use regs::{Exit, Regs};
use regs::{A5, X};

/// The sleep helpers 0x3b51a..0x3b582: each loads its frame count into D0
/// and goes to 0x3b5a2, which calls 0x3b24e (`trap #2`). The tasks name
/// their counts directly.
const SLEEP_WRAPPERS: [(u32, u16); 13] = [
    (0x3b51a, 1),
    (0x3b522, 2),
    (0x3b52a, 3),
    (0x3b532, 6),
    (0x3b53a, 12),
    (0x3b542, 18),
    (0x3b54a, 24),
    (0x3b552, 30),
    (0x3b55a, 44),
    (0x3b562, 60),
    (0x3b56a, 120),
    (0x3b572, 180),
    (0x3b57a, 240),
];

/// D0-D7/A0-A6 by number, as `movem.l` lists them.
const ALL: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
/// D0-D7/A1-A6: what 0x3b20a saves around `trap #0` (A0 carries the entry).
const SPAWN_SAVE: [usize; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14];

/// The harness's call: `ret` pushed on the active stack.
pub fn call(bus: &mut Bus, r: &mut Regs, ret: u32) {
    r.push_long(bus, ret);
}

/// The harness's entry to a handler: supervisor mode, trace off, and the
/// frame (`ret`, then the SR it interrupted) on the supervisor stack.
pub fn handler(bus: &mut Bus, r: &mut Regs, ret: u32) {
    let sr = r.sr;
    r.sr = (r.sr | 0x2000) & !0x8000;
    r.push_long(bus, ret);
    r.push_word(bus, sr);
}

/// The harness's entry part way into a routine: `ret` at `depth` bytes
/// above the active stack pointer, where the routine's pushes end.
pub fn resume(bus: &mut Bus, r: &mut Regs, depth: u32, ret: u32) {
    // Slot 7's stack ends where the count of boots stands, so the address
    // may land on it.
    let at = r.sp().wrapping_add(depth);
    for (i, byte) in (0..).zip(ret.to_be_bytes()) {
        r.poke(bus, at + i, byte);
    }
}

/// 0x3b2be: D0's slot in the table: `asl.w #4,D0`, A1 = A5 + 6 + D0.w,
/// `rts`.
pub fn slot_address(bus: &mut Bus, r: &mut Regs) -> Exit {
    let d0 = r.d[0] as u16;
    let w = r.asl_word(d0, 4);
    r.set_dw(0, w);
    r.a[1] = Slot::address_of(d0);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b2b8: the current slot (0xff8001) into 0x3b2be: `clr.w D0`,
/// `move.b ($1,A5),D0`.
pub fn current_slot_address(bus: &mut Bus, r: &mut Regs) -> Exit {
    let cs = bus.game.system.current_slot;
    let w = r.asl_word(cs as u16, 4);
    r.set_dw(0, w);
    r.a[1] = Slot::current(bus).address();
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b28c: the I/O base check, with A6 the I/O base (any other crashes).
pub fn io_base_check(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.compare(r.a[6], IO_BASE, 32);
    assert!(supervisor::io_base_check(r.a[6]), "A6 is the I/O base");
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b2ca, as a handler.
pub fn count_frame(bus: &mut Bus, r: &mut Regs) -> Exit {
    supervisor::count_frame(bus);
    Exit::Pc(r.rte(bus))
}

/// 0x3b2d0, as a handler: it waits at 0x3b2dc for an interrupt.
pub fn record_fault(bus: &mut Bus, r: &mut Regs) -> Exit {
    let ssp = r.ssp;
    let frame = r.frame(bus, ssp);
    r.set_fault(bus, supervisor::record_fault(ssp, frame));
    // Each of its three moves leaves the flags of what it moved.
    r.ssp = ssp.wrapping_add(6);
    r.flags_nz(frame.pc, 32);
    Exit::Vblank { at: 0x3b2dc }
}

/// 0x3b2de, called.
pub fn resume_fault(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.ssp = supervisor::resume_fault(r.fault_ssp(bus));
    Exit::Pc(r.rte(bus))
}

/// 0x3b72a, as the trap #4 handler.
pub fn enter_supervisor(bus: &mut Bus, r: &mut Regs) -> Exit {
    let sr = r.pop_word(bus);
    let pc = r.pop_long(bus);
    let mut saved = r.saved(bus);
    supervisor::enter_supervisor(&mut saved, Frame { sr, pc }, r.a[0], r.ssp);
    r.set_saved(bus, saved);
    let go = saved.frame;
    // A7, the supervisor's, takes the user stack pointer; A0 the PC.
    r.ssp = r.usp;
    r.a[0] = go.pc;
    r.set_sr(go.sr);
    Exit::Pc(go.pc)
}

/// 0x3b74e, called.
pub fn leave_supervisor(bus: &mut Bus, r: &mut Regs) -> Exit {
    let (a0, d0) = (r.a[0], r.d[0]);
    let ret = r.pop_long(bus);
    let mut saved = r.saved(bus);
    let ssp = supervisor::leave_supervisor(&mut saved, a0, d0, ret);
    r.set_saved(bus, saved);
    // The flags `move SR,D0` reads are the return address's move's.
    r.flags_nz(ret, 32);
    r.usp = r.sp();
    r.ssp = ssp;
    let sr = r.sr & USER_BYTE;
    r.set_dw(0, sr);
    r.flags_nz(sr as u32, 16);
    r.push_long(bus, saved.frame.pc);
    r.push_word(bus, sr);
    (r.a[0], r.d[0]) = (saved.a0, saved.d0);
    Exit::Pc(r.rte(bus))
}

/// The trap callers: 0x3b20a (spawn, `trap #0`), 0x3b230 (kill, `trap #1`)
/// and 0x3b24e (sleep, `trap #2`) save their registers and stop at the
/// trap; 0x3b29a (`trap #3`, a task's end) stops at once.
pub fn trap_call(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    match at {
        0x3b20a => {
            r.movem_push(bus, &SPAWN_SAVE);
            Exit::Trap { n: 0, at: 0x3b20e }
        }
        0x3b230 => {
            r.movem_push(bus, &ALL);
            Exit::Trap { n: 1, at: 0x3b234 }
        }
        0x3b24e => {
            r.movem_push(bus, &ALL);
            Exit::Trap { n: 2, at: 0x3b252 }
        }
        0x3b29a => Exit::Trap { n: 3, at: 0x3b29a },
        _ => panic!("no trap caller at {at:#x}"),
    }
}

/// Where the trap callers go on after their trap: 0x3b210, 0x3b236 and
/// 0x3b254 restore the registers they saved and return.
pub fn trap_return(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    match at {
        0x3b210 => r.movem_pop(bus, &SPAWN_SAVE),
        0x3b236 | 0x3b254 => r.movem_pop(bus, &ALL),
        _ => panic!("no trap return at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b29c: `bra` to itself after `trap #3`, which never comes back: it
/// waits for an interrupt.
pub fn exit_spin() -> Exit {
    Exit::Vblank { at: 0x3b29c }
}

/// The slot-address call the trap handlers make (`jsr $3b2be.l` from the
/// D0 the caller gave, or `jsr $3b2b8.l` for the current slot), with its
/// return address `ret` pushed and popped.
fn handler_slot(bus: &mut Bus, r: &mut Regs, ret: u32, current: bool) -> u32 {
    r.push_long(bus, ret);
    let (exit, a1) = if current {
        r.set_dw(0, 0);
        (current_slot_address(bus, r), r.a[1])
    } else {
        (slot_address(bus, r), r.a[1])
    };
    debug_assert_eq!(exit, Exit::Pc(ret));
    a1
}

/// 0x3b216, the `trap #0` handler: spawn slot D0 at A0.
pub fn spawn_trap(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.set_sr(0x2700);
    let a1 = handler_slot(bus, r, 0x3b220, false);
    Slot::from_address(a1).spawn(bus, r.a[0]);
    Exit::Pc(r.rte(bus))
}

/// 0x3b23c, the `trap #1` handler: kill slot D0.
pub fn kill_trap(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.set_sr(0x2700);
    let a1 = handler_slot(bus, r, 0x3b246, false);
    Slot::from_address(a1).kill(bus);
    Exit::Pc(r.rte(bus))
}

/// 0x3b25a, the `trap #2` handler: the current slot sleeps D0.b frames,
/// its place recorded, and the scheduler goes on (0x3b19a).
pub fn sleep_trap(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.set_sr(0x2700);
    r.d[0] = r.d[0].rotate_left(16);
    let a1 = handler_slot(bus, r, 0x3b266, true);
    r.d[0] = r.d[0].rotate_left(16);
    let sleeper = Slot::from_address(a1);
    sleeper.put_to_sleep(bus, r.d[0] as u8);
    let usp = r.usp;
    let at = r.ssp;
    r.a[0] = at + 6;
    // Its place, which the engine holds as the task's continuation.
    let frame = r.frame(bus, at);
    r.wl(bus, a1 + SLOT_USP, usp);
    r.ww(bus, a1 + SLOT_SR, frame.sr);
    sleeper.record_mut(bus).entry = frame.pc;
    r.set_sr(0x2000);
    Exit::Pc(0x3b19a)
}

/// 0x3b29e, the `trap #3` handler: the current slot ends, and the scheduler
/// goes on.
pub fn exit_trap(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.set_sr(0x2700);
    let a1 = handler_slot(bus, r, 0x3b2a8, true);
    Slot::from_address(a1).kill(bus);
    r.set_sr(0x2000);
    Exit::Pc(0x3b19a)
}

/// 0x3b19a..0x3b20a: the scheduler, from its entry to the task it enters,
/// or to the vblank if `vblank_after` (in cycles from its first
/// instruction) comes with its interrupts open. It scans the 16 slots with
/// the interrupt masked at each slot's test and open between slots,
/// rescanning from slot 0 until one is ready. Returns the exit and the
/// cycles to it, by the 68000's instruction times.
pub fn scheduler(bus: &mut Bus, r: &mut Regs, vblank_after: Option<u64>) -> (Exit, u64) {
    let mut c = 0u64;
    // Before the instruction at `at`: the vblank, if it has come and the
    // mask is below its level.
    macro_rules! at {
        ($at:expr) => {
            if let Some(v) = vblank_after {
                if c >= v && (r.sr >> 8) & 7 < 1 {
                    return (Exit::Vblank { at: $at }, c);
                }
            }
        };
    }
    at!(0x3b19a);
    r.ssp = A5 + 0x222;
    c += 8;
    let k = 'scan: loop {
        at!(0x3b19e);
        bus.game.system.vblank_done = false;
        r.flags_nz(0, 8);
        c += 16;
        at!(0x3b1a2);
        r.a[2] = A5 + 6;
        c += 8;
        at!(0x3b1a6);
        r.set_dw(0, 0);
        r.flags_nz(0, 16);
        c += 4;
        at!(0x3b1a8);
        r.set_dw(2, 0);
        c += 4;
        at!(0x3b1aa);
        r.set_dw(1, 0xf);
        r.flags_nz(0xf, 16);
        c += 8;
        loop {
            // 0x3b1ae: move #$2700,SR 16 (12 and the immediate's 4).
            at!(0x3b1ae);
            r.set_sr(0x2700);
            c += 16;
            // 0x3b1b2: cmpi.b #$88,($0,A5) 16, beq.s 8 not taken, 10 taken
            // (the vblank flag comes only from the vblank, and the mask
            // holds it off here).
            let done = bus.game.system.vblank_done;
            r.compare(if done { VBLANK_DONE as u32 } else { 0 }, 0x88, 8);
            c += 16;
            if done {
                c += 10;
                continue 'scan;
            }
            c += 8;
            // 0x3b1ba: move.b (A2,D0.w),D3 14, andi.b #3,D3 8, bne.w.
            let k = r.d[2] as u8;
            let d3 = Slot(k).record(bus).state.byte();
            r.set_db(3, d3 & 3);
            r.flags_nz((d3 & 3) as u32, 8);
            c += 14 + 8;
            if d3 & 3 != 0 {
                c += 10;
                break 'scan k;
            }
            c += 12;
            at!(0x3b1c6);
            r.set_sr(0x2000);
            c += 16;
            at!(0x3b1ca);
            let w = r.add(r.d[0], 0x10, 16);
            r.set_dw(0, w as u16);
            c += 8;
            at!(0x3b1ce);
            let w = r.add(r.d[2], 1, 16);
            r.set_dw(2, w as u16);
            c += 4;
            at!(0x3b1d0);
            let d1 = (r.d[1] as u16).wrapping_sub(1);
            r.set_dw(1, d1);
            if d1 != 0xffff {
                c += 10;
                continue;
            }
            c += 14;
            at!(0x3b1d4);
            c += 10;
            continue 'scan;
        }
    };
    // 0x3b1d6 (mask 7 from 0x3b1ae): move.b D2,($1,A5) 12, move.b
    // (A2,D0.w),D3 14, move.b #4,(A2,D0.w) 18, clr.b ($1,A2,D0.w) 18,
    // andi.b #1,D3 8, beq.w.
    let taken = Slot(k);
    let d3 = taken.record(bus).state.byte();
    let new = taken.claim(bus);
    debug_assert_eq!(new, d3 == SlotState::New.byte());
    let slot = taken.address();
    r.set_db(3, d3 & 1);
    r.flags_nz((d3 & 1) as u32, 8);
    c += 12 + 14 + 18 + 18 + 8;
    if d3 & 1 != 0 {
        // A new task: movea.l ($4,A2,D0.w),A3 18, move #0,SR 16, jmp (A3) 8.
        c += 12 + 18;
        r.a[3] = taken.record(bus).entry;
        r.set_sr(0);
        c += 16;
        at!(0x3b1f8);
        c += 8;
        return (Exit::Pc(r.a[3]), c);
    }
    // A sleeper woken: movea.l ($8,A2,D0.w),A3 18, move A3,USP 4,
    // move.l ($4,A2,D0.w),-(A7) 26, move.w ($2,A2,D0.w),-(A7) 18, rte 20.
    c += 10 + 18 + 4 + 26 + 18 + 20;
    r.a[3] = r.rl(bus, slot + SLOT_USP);
    r.usp = r.a[3];
    r.push_long(bus, taken.record(bus).entry);
    let sr = r.rw(bus, slot + SLOT_SR);
    r.push_word(bus, sr);
    (Exit::Pc(r.rte(bus)), c)
}

/// The sleep routines: 0x3b24e (`trap #2` with D0's count), 0x3b5a2 (its
/// call), the wrappers 0x3b51a..0x3b582 (a count each), 0x3b582 (240 frames
/// then 60), 0x3b588 (the 60), 0x3b58a and 0x3b596 (D0.w times 6 or 60
/// frames), and 0x3b5aa (the speed sleep: 1 frame or 6). Each runs to its
/// `trap #2`.
pub fn sleep(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    if let Some(&(_, n)) = SLEEP_WRAPPERS.iter().find(|w| w.0 == at) {
        r.set_dw(0, n);
        r.flags_nz(n as u32, 16);
        return sleep(bus, r, 0x3b5a2);
    }
    match at {
        0x3b24e => trap_call(bus, r, 0x3b24e),
        0x3b5a2 => {
            r.push_long(bus, 0x3b5a8);
            trap_call(bus, r, 0x3b24e)
        }
        0x3b582 => {
            r.push_long(bus, 0x3b588);
            sleep(bus, r, 0x3b57a)
        }
        0x3b588 => sleep(bus, r, 0x3b562),
        0x3b58a | 0x3b596 => {
            r.push_long(bus, r.d[0]);
            r.push_long(bus, at + 4);
            sleep(bus, r, if at == 0x3b58a { 0x3b532 } else { 0x3b562 })
        }
        0x3b5aa => {
            // move.w ($8,A6),D0, andi.w #$1000,D0, then cmpi.b
            // #0,($400b,A5): the wrapper's move.w sets D0.w and the flags
            // after them, and none of them touches X.
            let frames = speed_sleep_frames(bus, bus.dsw1);
            sleep(bus, r, if frames == 1 { 0x3b51a } else { 0x3b532 })
        }
        _ => panic!("no sleep routine at {at:#x}"),
    }
}

/// Where the sleep loops go on after a sleep: 0x3b58e and 0x3b59a pop the
/// count, count it down, and sleep again or return; 0x3b5a8 returns.
pub fn sleep_return(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    match at {
        0x3b5a8 => Exit::Pc(r.pop_long(bus)),
        0x3b58e | 0x3b59a => {
            r.d[0] = r.pop_long(bus);
            r.flags_nz(r.d[0], 32);
            let w = r.sub(r.d[0], 1, 16) as u16;
            r.set_dw(0, w);
            if w != 0 {
                sleep(bus, r, at - 4)
            } else {
                Exit::Pc(r.pop_long(bus))
            }
        }
        _ => panic!("no sleep return at {at:#x}"),
    }
}

/// The fills 0x3b900..0x3b930: D0.w into D1.w + 1 words from A0, D1
/// loaded first (0x3b904: 4 words, 0x3b90c: 8, 0x3b914: 16, 0x3b91c: 32,
/// 0x3b924: 64) or, at 0x3b900, as the caller left it.
pub fn fill(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let n = match at {
        0x3b900 => None,
        0x3b904 => Some(4),
        0x3b90c => Some(8),
        0x3b914 => Some(16),
        0x3b91c => Some(32),
        0x3b924 => Some(64),
        _ => panic!("no fill at {at:#x}"),
    };
    if let Some(n) = n {
        r.set_dw(1, n - 1);
        r.flags_nz((n - 1) as u32, 16);
    }
    let count = (r.d[1] as u16) as u32 + 1;
    let value = r.d[0] as u16;
    boot::fill_words(bus, r.a[0], value, count);
    r.a[0] = r.a[0].wrapping_add(2 * count);
    r.set_dw(1, 0xffff);
    r.flags_nz(value as u32, 16);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b7a8: the boot sounds, each queued through 0x3b802, which keeps
/// every register but leaves the flags of the D1 it restores; its `addq.w
/// #2` to the ring's write index (an even offset below 0x20) never
/// carries, so X is clear.
pub fn queue_boot_sounds(bus: &mut Bus, r: &mut Regs) -> Exit {
    boot::queue_boot_sounds(bus);
    boot_sounds_regs(r);
    Exit::Pc(r.pop_long(bus))
}

fn boot_sounds_regs(r: &mut Regs) {
    r.set_dw(0, 0x80);
    r.sr &= !X;
    r.flags_nz(r.d[1], 32);
}

/// 0x3b77a: gfxctrl bit 0 pulsed (0x3b644 / 0x3b690, which leave D6.b the
/// copy they read), the queue's indices cleared, its 16 words filled
/// (0x3b914), and the boot sounds queued.
pub fn boot_init(bus: &mut Bus, r: &mut Regs) -> Exit {
    boot_init_regs(bus, r);
    Exit::Pc(r.pop_long(bus))
}

fn boot_init_regs(bus: &mut Bus, r: &mut Regs) {
    let copy = bus.game.system.graphics;
    boot::boot_init(bus);
    r.set_db(6, copy | 1);
    r.a[0] = A5 + 0x662 + 0x20;
    r.set_dw(1, 0xffff);
    boot_sounds_regs(r);
}

/// The input ports as the engine reads them, by word from 0xc00000.
fn io_of(inputs: [u16; 8]) -> Io {
    Io {
        in0: inputs[0],
        in1: inputs[1],
        unmap_c00004: inputs[2],
        unmap_c00006: inputs[3],
        system: inputs[6],
        unmap_c0000e: inputs[7],
        dsw1: inputs[4],
        dsw2: inputs[5],
    }
}

/// The reset path (0x3b000..0x3b052), from each place it goes on after a
/// call: to the call of the next routine outside it, the RAM test
/// (0x4834e, the self-test switch on), the `trap #0` of slot 0's spawn,
/// or the scheduler (0x3b19a).
pub fn reset(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8], at: u32) -> Exit {
    match at {
        0x3b000 => {
            r.a[5] = A5;
            r.a[6] = 0xc00000;
            r.a[4] = 0xffe000;
            // 0x3b012..0x3b01a: the clear, A0 from A5 by 0x1800 longs, D0
            // its count; then move.w ($8,A6),D0, andi.w #$8000,D0.
            r.a[0] = A5 + 0x6000;
            let dsw1 = inputs[4];
            r.set_dw(0, dsw1 & 0x8000);
            r.flags_nz((dsw1 & 0x8000) as u32, 16);
            r.ram[..0x6000].fill(0);
            if !boot::reset_clear(bus, dsw1) {
                return Exit::Pc(0x4834e);
            }
            // 0x3b030: bsr $3b2e4 (decode_coinage).
            r.push_long(bus, 0x3b034);
            Exit::Pc(0x3b2e4)
        }
        0x3b034 => {
            r.push_long(bus, 0x3b03a);
            Exit::Pc(0x3b77a)
        }
        0x3b03a => {
            // move.w #0,D0, movea.l #$3c0c4,A0, jsr $3b20a.l.
            r.set_dw(0, 0);
            r.flags_nz(0, 16);
            r.a[0] = 0x3c0c4;
            r.push_long(bus, 0x3b04a);
            trap_call(bus, r, 0x3b20a)
        }
        0x3b04a => {
            r.set_sr(0x2000);
            Exit::Pc(0x3b19a)
        }
        _ => panic!("no reset segment at {at:#x}"),
    }
}

/// `jsr` to `to`, returning to `ret`.
fn jsr(bus: &mut Bus, r: &mut Regs, to: u32, ret: u32) -> Exit {
    r.push_long(bus, ret);
    Exit::Pc(to)
}

/// `move.w #v,Dn`.
fn move_w(r: &mut Regs, n: usize, v: u16) {
    r.set_dw(n, v);
    r.flags_nz(v as u32, 16);
}

/// Slot 0's boot task (0x3c0c4..0x3c296), from each place it goes on
/// after a call or a sleep: to the next call outside the scheduler, the
/// `trap #2` of its next sleep, the `trap #0` of a spawn, or the timer
/// task (0x3f4de). Also returns the word it writes to 0xc00016 (0x3c124),
/// a port the board does not use.
pub fn boot(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8], at: u32) -> (Exit, Option<u16>) {
    let io = io_of(inputs);
    let exit = match at {
        0x3c0c4 => {
            r.set_sp(A5 + 0x2a2);
            r.push_long(bus, 0x3c0ce);
            sleep(bus, r, 0x3b51a)
        }
        0x3c0ce => {
            let n = bus.game.system.boots;
            boot::count_boot(bus);
            r.add(n as u32, 1, 16);
            r.a[0] = 0x1ae68;
            move_w(r, 1, 0);
            jsr(bus, r, 0x3b5f8, 0x3c0e2)
        }
        0x3c0e2 | 0x3c0f2 | 0x3c102 => {
            let k = ((at - 0x3c0e2) / 0x10) as usize;
            let (src, off) = [(0x1a268, 0x200), (0x1ba68, 0x400), (0x1bc68, 0x600)][k];
            r.a[0] = src;
            move_w(r, 1, off);
            jsr(bus, r, 0x3b5f8, at + 0x10)
        }
        0x3c112 => {
            boot::boot_clear_objects(bus);
            r.ram[0x6000..].fill(0);
            r.a[0] = r.a[4].wrapping_add(0x2000);
            r.set_dw(0, 0xffff);
            r.flags_nz(0, 32);
            jsr(bus, r, 0x3bdb0, 0x3c124)
        }
        0x3c124 => {
            move_w(r, 0, 0xe8);
            jsr(bus, r, 0x3b690, 0x3c132)
        }
        0x3c132 => {
            // The decodes leave D0.w, then `andi.b #1` of DSW1's high
            // byte; the last shift (0x3c17c, `lsr.w #7` of a value in bits
            // 7-9) clears X.
            let flipped = boot::boot_settings(bus, &io);
            r.sr &= !X;
            if flipped {
                move_w(r, 0, 4);
                jsr(bus, r, 0x3b644, 0x3c1c2)
            } else {
                boot_copies(bus, r)
            }
        }
        0x3c1c2 => boot_copies(bus, r),
        0x3c204 => jsr(bus, r, 0x3bdb0, 0x3c20a),
        0x3c20a => {
            r.push_long(bus, 0x3c210);
            sleep(bus, r, 0x3b51a)
        }
        0x3c210 => {
            move_w(r, 0, 8);
            jsr(bus, r, 0x3b644, 0x3c21a)
        }
        0x3c21a => {
            // move.b ($3cc9a),D0 into the D0.w that 0x3b644 left at 8:
            // the table's offset.
            let b = bus.rb(0x3cc9a);
            r.set_db(0, b);
            r.a[1] = boot::warning_table(bus);
            r.a[2] = 0x3cc9a;
            r.set_dw(2, 3);
            move_w(r, 4, 2);
            warning_block(bus, r)
        }
        0x3c238 => {
            r.push_long(bus, 0x3c23e);
            sleep(bus, r, 0x3b53a)
        }
        0x3c23e => {
            if dbra(r, 2) {
                warning_block(bus, r)
            } else {
                let b = bus.rb(0x3cc9a);
                r.set_db(0, b);
                r.a[1] = boot::warning_table(bus);
                r.a[2] = 0x3cc9a;
                move_w(r, 2, 3);
                r.push_long(bus, 0x3c25a);
                sleep(bus, r, 0x3b57a)
            }
        }
        0x3c25a => erase_block(bus, r),
        0x3c262 => {
            if dbra(r, 2) {
                erase_block(bus, r)
            } else {
                move_w(r, 0, 0x7070);
                jsr(bus, r, 0x3b654, 0x3c270)
            }
        }
        0x3c270 | 0x3c280 => {
            let (slot, entry) = if at == 0x3c270 {
                (1, 0x3ccae)
            } else {
                (7, 0x4813e)
            };
            move_w(r, 0, slot);
            r.a[0] = entry;
            r.push_long(bus, at + 0x10);
            trap_call(bus, r, 0x3b20a)
        }
        0x3c290 => Exit::Pc(0x3f4de),
        _ => panic!("no boot segment at {at:#x}"),
    };
    (exit, (at == 0x3c124).then_some(0))
}

/// `dbra Dn`: whether it loops.
fn dbra(r: &mut Regs, n: usize) -> bool {
    let w = (r.d[n] as u16).wrapping_sub(1);
    r.set_dw(n, w);
    w != 0xffff
}

/// 0x3c1c2..0x3c204: the copies, their pointers and counts left in A0,
/// A1 and D0, then `move.w #$e8,D0` and the call of 0x3b690.
fn boot_copies(bus: &mut Bus, r: &mut Regs) -> Exit {
    boot::boot_copy_tables(bus);
    r.a[1] = 0x3c296 + 0x60;
    r.a[0] = A5 + 0x6b0 + 0x60;
    move_w(r, 0, 0xe8);
    jsr(bus, r, 0x3b690, 0x3c204)
}

/// 0x3c230: the next warning block's pointer into A0, typed by 0x3bb98.
fn warning_block(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.a[0] = bus.rl(r.a[1]);
    r.a[1] = r.a[1].wrapping_add(4);
    jsr(bus, r, 0x3bb98, 0x3c238)
}

/// 0x3c25a: the next warning block's pointer into A0, erased by 0x3bd00.
fn erase_block(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.a[0] = bus.rl(r.a[1]);
    r.a[1] = r.a[1].wrapping_add(4);
    jsr(bus, r, 0x3bd00, 0x3c262)
}

/// The ports' successive word reads, for [`vblank`].
struct Reads<'a> {
    inputs: [u16; 8],
    reads: &'a [Vec<u16>; 8],
    next: [usize; 8],
}

impl Reads<'_> {
    fn read(&mut self, port: usize) -> u16 {
        match self.reads[port].get(self.next[port]) {
            Some(&v) => {
                self.next[port] += 1;
                v
            }
            None => self.inputs[port],
        }
    }
}

/// What [`vblank`] wrote to the output words the engine does not hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VblankWrites {
    /// The sound latch word (0xc0001c): the queue word the handler popped,
    /// its low byte the engine's latch.
    pub latch: Option<u16>,
    /// 0xc0001a's high byte, which `move.b D0,($1a,A6)` (0x3b122) writes:
    /// D0 is 0x4000 from the Freeze read, so 0x00. The board takes only
    /// gfxctrl's low byte.
    pub gfxctrl_high: Option<u8>,
}

/// 0x3b052, the vblank interrupt's handler, entered as a handler: its
/// registers saved and restored around its work, each port read at its
/// place from `inputs` and the successive values in `reads` (by word
/// from 0xc00000).
pub fn vblank(
    bus: &mut Bus,
    r: &mut Regs,
    inputs: [u16; 8],
    reads: &[Vec<u16>; 8],
) -> (Exit, VblankWrites) {
    r.movem_push(bus, &ALL);
    let mut ports = Reads {
        inputs,
        reads,
        next: [0; 8],
    };
    let mut io = io_of(inputs);
    io.system = ports.read(6);
    let mut step = vblank::vblank_prefix(bus, &io);
    let mut writes = VblankWrites::default();
    loop {
        match step {
            VblankStep::Read { held, .. } => {
                match held.at {
                    VblankRead::Palette => io.system = ports.read(6),
                    VblankRead::Freeze => io.dsw1 = ports.read(4),
                }
                step = vblank::vblank_read(bus, &io, held);
            }
            VblankStep::Skipped => break,
            VblankStep::Ready(cycles) => {
                let sounds = &bus.game.system.sounds;
                let queued = sounds.ring[sounds.read as usize];
                let latch = vblank::vblank_suffix(bus, &io, cycles).latch.value;
                writes.latch = Some((queued & 0xff00) | latch as u16);
                writes.gfxctrl_high = Some(0);
                break;
            }
        }
    }
    r.movem_pop(bus, &ALL);
    (Exit::Pc(r.rte(bus)), writes)
}
