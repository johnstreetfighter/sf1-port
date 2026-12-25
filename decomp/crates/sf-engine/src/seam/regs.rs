//! The 68000's registers and flags, for the seam: the register file, its
//! two stacks in the harness's RAM, and the flag results of the instructions the
//! seam stands in for. The engine itself keeps none of this.

use crate::fighter::Bus;

/// A5, the work RAM's base, which these routines address from.
pub(crate) const A5: u32 = 0xff8000;

/// The 68000's status register bits (T, S, the interrupt mask, the flags):
/// what a write to SR keeps.
pub(crate) const SR_BITS: u16 = 0xa71f;

/// The condition codes in SR.
pub(crate) const C: u16 = 0x01;
pub(crate) const V: u16 = 0x02;
pub(crate) const Z: u16 = 0x04;
pub(crate) const N: u16 = 0x08;
pub(crate) const X: u16 = 0x10;

/// The 68000's registers: D0-D7, A0-A6, the two stack pointers and SR. A7
/// is `ssp` while SR's S bit (0x2000) is set, `usp` otherwise. With them the
/// RAM they point into, less the game's state ([`super::memory`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Regs {
    pub d: [u32; 8],
    pub a: [u32; 7],
    pub ssp: u32,
    pub usp: u32,
    pub sr: u16,
    pub ram: Vec<u8>,
}

impl Regs {
    pub(crate) fn supervisor(&self) -> bool {
        self.sr & 0x2000 != 0
    }

    /// A7.
    pub(crate) fn sp(&self) -> u32 {
        if self.supervisor() {
            self.ssp
        } else {
            self.usp
        }
    }

    pub(crate) fn set_sp(&mut self, v: u32) {
        if self.supervisor() {
            self.ssp = v;
        } else {
            self.usp = v;
        }
    }

    pub(crate) fn push_long(&mut self, bus: &mut Bus, v: u32) {
        let sp = self.sp().wrapping_sub(4);
        self.wl(bus, sp, v);
        self.set_sp(sp);
    }

    pub(crate) fn push_word(&mut self, bus: &mut Bus, v: u16) {
        let sp = self.sp().wrapping_sub(2);
        self.ww(bus, sp, v);
        self.set_sp(sp);
    }

    pub(crate) fn pop_long(&mut self, bus: &Bus) -> u32 {
        let sp = self.sp();
        self.set_sp(sp.wrapping_add(4));
        self.rl(bus, sp)
    }

    pub(crate) fn pop_word(&mut self, bus: &Bus) -> u16 {
        let sp = self.sp();
        self.set_sp(sp.wrapping_add(2));
        self.rw(bus, sp)
    }

    /// `movem.l <list>,-(A7)`: registers by number (0-7 D0-D7, 8-14
    /// A0-A6), stored in ascending order from the new A7.
    pub(crate) fn movem_push(&mut self, bus: &mut Bus, list: &[usize]) {
        let base = self.sp().wrapping_sub(4 * list.len() as u32);
        for (i, &r) in list.iter().enumerate() {
            self.wl(bus, base + 4 * i as u32, self.reg(r));
        }
        self.set_sp(base);
    }

    /// `movem.l (A7)+,<list>`.
    pub(crate) fn movem_pop(&mut self, bus: &Bus, list: &[usize]) {
        let base = self.sp();
        for (i, &r) in list.iter().enumerate() {
            let v = self.rl(bus, base + 4 * i as u32);
            self.set_reg(r, v);
        }
        self.set_sp(base + 4 * list.len() as u32);
    }

    fn reg(&self, r: usize) -> u32 {
        if r < 8 {
            self.d[r]
        } else {
            self.a[r - 8]
        }
    }

    fn set_reg(&mut self, r: usize, v: u32) {
        if r < 8 {
            self.d[r] = v;
        } else {
            self.a[r - 8] = v;
        }
    }

    /// The low word of Dn set, the high word kept.
    pub(crate) fn set_dw(&mut self, n: usize, v: u16) {
        self.d[n] = (self.d[n] & 0xffff_0000) | v as u32;
    }

    /// The low byte of Dn set, the rest kept.
    pub(crate) fn set_db(&mut self, n: usize, v: u8) {
        self.d[n] = (self.d[n] & 0xffff_ff00) | v as u32;
    }

    /// `rte`: SR, then PC, off the supervisor stack.
    pub(crate) fn rte(&mut self, bus: &Bus) -> u32 {
        let sr = self.rw(bus, self.ssp);
        let pc = self.rl(bus, self.ssp.wrapping_add(2));
        self.ssp = self.ssp.wrapping_add(6);
        self.sr = sr & SR_BITS;
        pc
    }

    /// A write to SR: its bits (T, S, mask, flags) as given.
    pub(crate) fn set_sr(&mut self, v: u16) {
        self.sr = v & SR_BITS;
    }

    /// The flags a move, a `clr`, an `and` or an `or` leaves: N and Z from
    /// the value of `bits` bits, V and C cleared, X kept.
    pub(crate) fn flags_nz(&mut self, v: u32, bits: u32) {
        let v = v & mask(bits);
        let mut f = self.sr & X;
        if v == 0 {
            f |= Z;
        }
        if v >> (bits - 1) & 1 != 0 {
            f |= N;
        }
        self.sr = (self.sr & !0x1f) | f;
    }

    /// `add`/`addq`/`addi` of `bits` bits: the sum, and every flag.
    pub(crate) fn add(&mut self, a: u32, b: u32, bits: u32) -> u32 {
        let m = mask(bits);
        let (a, b) = (a & m, b & m);
        let r = a.wrapping_add(b) & m;
        let top = 1u32 << (bits - 1);
        let carry = (a as u64 + b as u64) > m as u64;
        let overflow = (!(a ^ b) & (a ^ r) & top) != 0;
        self.arith_flags(r, top, carry, overflow);
        self.sr = (self.sr & !X) | if carry { X } else { 0 };
        r
    }

    /// `sub`/`subq`/`subi` of `bits` bits (`a - b`): the difference, and
    /// every flag.
    pub(crate) fn sub(&mut self, a: u32, b: u32, bits: u32) -> u32 {
        let r = self.compare(a, b, bits);
        self.sr = (self.sr & !X) | if self.sr & C != 0 { X } else { 0 };
        r
    }

    /// `cmp`/`cmpi`/`cmpa` (`a - b`): N, Z, V and C; X kept. Returns the
    /// difference.
    pub(crate) fn compare(&mut self, a: u32, b: u32, bits: u32) -> u32 {
        let m = mask(bits);
        let (a, b) = (a & m, b & m);
        let r = a.wrapping_sub(b) & m;
        let top = 1u32 << (bits - 1);
        let overflow = ((a ^ b) & (a ^ r) & top) != 0;
        self.arith_flags(r, top, b > a, overflow);
        r
    }

    fn arith_flags(&mut self, r: u32, top: u32, carry: bool, overflow: bool) {
        let mut f = self.sr & X;
        if carry {
            f |= C;
        }
        if overflow {
            f |= V;
        }
        if r == 0 {
            f |= Z;
        }
        if r & top != 0 {
            f |= N;
        }
        self.sr = (self.sr & !0x1f) | f;
    }

    /// `asl.w #n,Dn`'s result and flags on the low word `v` (n in 1..=8):
    /// C and X the last bit out, V if the sign changed at any step.
    pub(crate) fn asl_word(&mut self, v: u16, n: u32) -> u16 {
        let r = ((v as u32) << n) as u16;
        let last = (v as u32 >> (16 - n)) & 1 != 0;
        // The bits that pass through the sign position, bit 15 down to bit
        // 15 - n, must all be equal, or the sign changed.
        let span = (v as u32) >> (15 - n);
        let overflow = span != 0 && span != (1u32 << (n + 1)) - 1;
        let mut f = 0;
        if last {
            f |= C | X;
        }
        if overflow {
            f |= V;
        }
        if r == 0 {
            f |= Z;
        }
        if r & 0x8000 != 0 {
            f |= N;
        }
        self.sr = (self.sr & !0x1f) | f;
        r
    }
}

fn mask(bits: u32) -> u32 {
    if bits == 32 {
        u32::MAX
    } else {
        (1 << bits) - 1
    }
}

/// What a routine did at its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// It went on at this address: `rts`, `rte` or a jump.
    Pc(u32),
    /// It reached `trap #n` at this address, before the trap was taken.
    Trap { n: u8, at: u32 },
    /// The vblank was taken before the instruction at this address.
    Vblank { at: u32 },
}
