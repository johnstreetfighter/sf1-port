//! The supervisor-level routines no recording reaches: a check nothing calls,
//! three exception handlers no vector names, and the trap #4 pair, whose
//! vector is set but which no code runs. Nothing in the engine calls them; the
//! differential harness runs them through `crate::seam` (feature `seam`),
//! which keeps the registers, the stacks and the flags they work on. What they
//! record is here; the game keeps none of it.

#![allow(dead_code)]

use crate::fighter::Bus;

/// The base the program addresses its ports from.
pub(crate) const IO_BASE: u32 = 0xc00000;
/// Supervisor mode with the interrupts masked, as trap #4 sets it.
pub(crate) const SUPERVISOR_MASKED: u16 = 0x2700;
/// The part of the status register the way back keeps: the flags (user
/// mode, interrupts open).
pub(crate) const USER_BYTE: u16 = 0x00ff;

/// What an exception stacks: the status register and the return address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub sr: u16,
    pub pc: u32,
}

/// Whether `base` is the I/O base. Nothing calls it. With any other base
/// the CPU meets the F-line word 0xffff after it and takes the line-F
/// exception, whose vector the program leaves at 0xffffffff: a deliberate
/// crash, which `false` stands for.
///
/// ROM: maincpu 0x3b28c..0x3b29a (pass 2)
pub(crate) fn io_base_check(base: u32) -> bool {
    base == IO_BASE
}

/// An interrupt handler that only counts the frame word. No vector names
/// it.
///
/// ROM: maincpu 0x3b2ca..0x3b2d0 (pass 2)
pub(crate) fn count_frame(bus: &mut Bus) {
    let count = &mut bus.game.system.frame_word;
    *count = count.wrapping_add(1);
}

/// What the fault handler records: the supervisor stack pointer at its
/// entry, and the exception's frame there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    pub ssp: u32,
    pub frame: Frame,
}

/// An exception handler that records the supervisor stack pointer `ssp`
/// at its entry and the exception's `frame` there; it pops the frame and
/// waits forever, until an interrupt above its mask comes. No vector names
/// it.
///
/// ROM: maincpu 0x3b2d0..0x3b2de (pass 2)
pub(crate) fn record_fault(ssp: u32, frame: Frame) -> Fault {
    Fault { ssp, frame }
}

/// Take up the fault [`record_fault`] recorded: the supervisor stack
/// pointer it kept, from which the CPU returns from the exception.
/// Nothing reaches it.
///
/// ROM: maincpu 0x3b2de..0x3b2e4 (pass 2)
pub(crate) fn resume_fault(ssp: u32) -> u32 {
    ssp
}

/// What trap #4 and the way back from it keep: the frame the CPU goes on
/// with, the supervisor stack pointer past the trap's, A0 and D0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Saved {
    pub frame: Frame,
    pub ssp: u32,
    pub a0: u32,
    pub d0: u32,
}

/// Trap #4: go on at the caller in supervisor mode, the interrupts
/// masked, on the user's stack. Keeps the trap's `frame`, its status
/// register masked, which the CPU goes on with, the caller's `a0`, and the
/// supervisor stack pointer past the frame (`ssp`). The vector is set, but
/// no code runs `trap #4`.
///
/// ROM: maincpu 0x3b72a..0x3b74e (pass 2)
pub(crate) fn enter_supervisor(saved: &mut Saved, frame: Frame, a0: u32, ssp: u32) {
    let sr = frame.sr | SUPERVISOR_MASKED;
    *saved = Saved {
        frame: Frame { sr, ..frame },
        ssp,
        a0,
        ..*saved
    };
}

/// The way back from [`enter_supervisor`], called from the code it
/// entered: keeps `a0`, `d0` and the return address `ret`, and returns
/// the supervisor stack pointer trap #4 kept, on which the CPU returns to
/// `ret` in user mode with the flags it has. A0 and D0 come back as they
/// were. Nothing reaches it.
///
/// ROM: maincpu 0x3b74e..0x3b77a (pass 2)
pub(crate) fn leave_supervisor(saved: &mut Saved, a0: u32, d0: u32, ret: u32) -> u32 {
    (saved.a0, saved.d0, saved.frame.pc) = (a0, d0, ret);
    saved.ssp
}
