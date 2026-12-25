//! The RAM the harness's registers point into: the stacks, a sleeping
//! task's registers, what the supervisor's routines record, and numbers in
//! memory no type holds. The engine has none of it, so the seam keeps it
//! with the registers. The game's own state is in [`GameState`], and its
//! bytes here are dead: only [`Regs::image`] and [`Regs::poke`] look there.

use super::regs::Regs;
use crate::fighter::{Bus, WORK_BASE};
use crate::scheduler::supervisor::{Fault, Frame, Saved};
use crate::state::GameState;

/// Trap #4's save area: the trap frame's PC and SR, the supervisor stack
/// pointer past the frame, and the A0 and D0 the way back keeps.
const SAVED_PC: u32 = 0xff8106;
const SAVED_SR: u32 = 0xff810a;
const SAVED_SSP: u32 = 0xff810c;
const SAVED_A0: u32 = 0xff8110;
const SAVED_D0: u32 = 0xff8114;
/// The fault handler's record: the supervisor stack pointer at entry, and
/// the exception frame's SR and PC.
const FAULT_SSP: u32 = 0xff8118;
const FAULT_SR: u32 = 0xff811c;
const FAULT_PC: u32 = 0xff811e;

/// Where a slot of the table has a sleeper's status register and its user
/// stack pointer, by offset.
pub(super) const SLOT_SR: u32 = 2;
pub(super) const SLOT_USP: u32 = 8;

/// The byte's place in the RAM, if it is there and no state is.
fn place(a: u32) -> Option<usize> {
    let a = a & 0xff_ffff;
    let at = a.checked_sub(WORK_BASE)?;
    assert!(!GameState::owns(a), "{a:#x} is state: it is in GameState");
    Some(at as usize)
}

impl Regs {
    pub(crate) fn rb(&self, bus: &Bus, a: u32) -> u8 {
        place(a).map_or_else(|| bus.rb(a), |at| self.ram[at])
    }

    pub(crate) fn wb(&mut self, bus: &mut Bus, a: u32, v: u8) {
        match place(a) {
            Some(at) => self.ram[at] = v,
            None => bus.wb(a, v),
        }
    }

    pub(crate) fn rw(&self, bus: &Bus, a: u32) -> u16 {
        u16::from_be_bytes([0, 1].map(|i| self.rb(bus, a + i)))
    }

    pub(crate) fn rl(&self, bus: &Bus, a: u32) -> u32 {
        u32::from_be_bytes([0, 1, 2, 3].map(|i| self.rb(bus, a + i)))
    }

    pub(crate) fn ww(&mut self, bus: &mut Bus, a: u32, v: u16) {
        self.put(bus, a, &v.to_be_bytes());
    }

    pub(crate) fn wl(&mut self, bus: &mut Bus, a: u32, v: u32) {
        self.put(bus, a, &v.to_be_bytes());
    }

    /// The bytes from `start` to `end`, and to write bytes from `start`.
    pub(crate) fn bytes(&self, bus: &Bus, start: u32, end: u32) -> Vec<u8> {
        (start..end).map(|a| self.rb(bus, a)).collect()
    }

    pub(crate) fn put(&mut self, bus: &mut Bus, start: u32, bytes: &[u8]) {
        for (a, &byte) in (start..).zip(bytes) {
            self.wb(bus, a, byte);
        }
    }

    /// The whole RAM, the state with it.
    pub(crate) fn image(&self, bus: &Bus) -> Vec<u8> {
        let mut ram = self.ram.clone();
        bus.game.project(&mut ram);
        ram
    }

    /// Write a byte wherever it is.
    pub(crate) fn poke(&mut self, bus: &mut Bus, a: u32, v: u8) {
        if GameState::owns(a) {
            bus.poke(a, v);
        } else {
            self.wb(bus, a, v);
        }
    }

    /// The trap or exception frame at `at`.
    pub(crate) fn frame(&self, bus: &Bus, at: u32) -> Frame {
        Frame {
            sr: self.rw(bus, at),
            pc: self.rl(bus, at.wrapping_add(2)),
        }
    }

    pub(crate) fn saved(&self, bus: &Bus) -> Saved {
        Saved {
            frame: Frame {
                sr: self.rw(bus, SAVED_SR),
                pc: self.rl(bus, SAVED_PC),
            },
            ssp: self.rl(bus, SAVED_SSP),
            a0: self.rl(bus, SAVED_A0),
            d0: self.rl(bus, SAVED_D0),
        }
    }

    pub(crate) fn set_saved(&mut self, bus: &mut Bus, saved: Saved) {
        self.ww(bus, SAVED_SR, saved.frame.sr);
        self.wl(bus, SAVED_PC, saved.frame.pc);
        self.wl(bus, SAVED_SSP, saved.ssp);
        self.wl(bus, SAVED_A0, saved.a0);
        self.wl(bus, SAVED_D0, saved.d0);
    }

    pub(crate) fn fault_ssp(&self, bus: &Bus) -> u32 {
        self.rl(bus, FAULT_SSP)
    }

    pub(crate) fn set_fault(&mut self, bus: &mut Bus, fault: Fault) {
        self.wl(bus, FAULT_SSP, fault.ssp);
        self.ww(bus, FAULT_SR, fault.frame.sr);
        self.wl(bus, FAULT_PC, fault.frame.pc);
    }
}
