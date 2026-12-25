//! A reference 68000 for one instruction, written from the M68000 User's
//! Manual (M68000UM/AD): its results and flags from section 4's
//! instruction pages, its cycles from section 8's tables. It covers the
//! forms the game program uses (and the divides, which the manual times
//! separately); anything else panics.
//!
//! Cycles are clock periods on a 68000 with no wait states, the manual's
//! figures: each includes the instruction's own fetches.

use super::Bus;
use m68k::AddressBus;
use sf_m68k_diff::isa::{Ea, Insn, Op, Shift, Size};

pub const C: u16 = 1;
pub const V: u16 = 2;
pub const Z: u16 = 4;
pub const N: u16 = 8;
pub const X: u16 = 16;
const S: u16 = 0x2000;
const T: u16 = 0x8000;
/// The SR bits a 68000 has.
pub const SR_MASK: u16 = 0xa71f;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regs {
    pub d: [u32; 8],
    /// A0-A6, and A7 is whichever of `ssp` and `usp` SR's S bit selects.
    pub a: [u32; 7],
    pub ssp: u32,
    pub usp: u32,
    pub sr: u16,
    pub pc: u32,
}

impl Regs {
    pub fn an(&self, n: u8) -> u32 {
        match n {
            7 if self.sr & S != 0 => self.ssp,
            7 => self.usp,
            n => self.a[n as usize],
        }
    }
    pub fn set_an(&mut self, n: u8, v: u32) {
        match n {
            7 if self.sr & S != 0 => self.ssp = v,
            7 => self.usp = v,
            n => self.a[n as usize] = v,
        }
    }
}

/// Where an operand is.
#[derive(Debug, Clone, Copy)]
enum Loc {
    D(u8),
    A(u8),
    Mem(u32),
    Imm(u32),
}

/// The manual's table 8-1: the time to calculate an effective address and
/// read its operand (byte or word, and long).
fn ea_time(ea: Ea, size: Size) -> u32 {
    let (bw, l) = match ea {
        Ea::D(_) | Ea::A(_) => (0, 0),
        Ea::Ind(_) | Ea::PostInc(_) => (4, 8),
        Ea::PreDec(_) => (6, 10),
        Ea::Disp(..) | Ea::AbsW(_) | Ea::PcDisp(_) => (8, 12),
        Ea::Indexed(..) | Ea::PcIndexed(..) => (10, 14),
        Ea::AbsL(_) => (12, 16),
        Ea::Imm(_) => (4, 8),
        e => panic!("no effective-address time for {e:?}"),
    };
    if size == Size::Long {
        l
    } else {
        bw
    }
}

/// Tables 8-2 and 8-3 by their pattern: a move's destination costs its
/// effective-address time, except that `-(An)` costs what `(An)` does.
fn move_dst_time(ea: Ea, size: Size) -> u32 {
    match ea {
        Ea::PreDec(r) => ea_time(Ea::Ind(r), size),
        ea => ea_time(ea, size),
    }
}

/// Table 8-10: `jmp`, `jsr`, `lea` and `pea` by their addressing mode.
fn control_time(op: Op, ea: Ea) -> u32 {
    let col = match ea {
        Ea::Ind(_) => 0,
        Ea::Disp(..) => 1,
        Ea::Indexed(..) => 2,
        Ea::AbsW(_) => 3,
        Ea::AbsL(_) => 4,
        Ea::PcDisp(_) => 5,
        Ea::PcIndexed(..) => 6,
        e => panic!("no control mode {e:?}"),
    };
    let row: [u32; 7] = match op {
        Op::Jmp => [8, 10, 14, 10, 12, 10, 14],
        Op::Jsr => [16, 18, 22, 18, 20, 18, 22],
        Op::Lea => [4, 8, 12, 8, 12, 8, 12],
        Op::Pea => [12, 16, 20, 16, 20, 16, 20],
        op => panic!("{op:?} is not a control instruction"),
    };
    row[col]
}

/// Table 8-10's `movem` base times, before 4 (word) or 8 (long) per
/// register.
fn movem_time(to_registers: bool, ea: Ea) -> u32 {
    match (to_registers, ea) {
        (true, Ea::Ind(_) | Ea::PostInc(_)) => 12,
        (true, Ea::Disp(..) | Ea::AbsW(_) | Ea::PcDisp(_)) => 16,
        (true, Ea::Indexed(..) | Ea::PcIndexed(..)) => 18,
        (true, Ea::AbsL(_)) => 20,
        (false, Ea::Ind(_) | Ea::PreDec(_)) => 8,
        (false, Ea::Disp(..) | Ea::AbsW(_)) => 12,
        (false, Ea::Indexed(..)) => 14,
        (false, Ea::AbsL(_)) => 16,
        (_, e) => panic!("no movem mode {e:?}"),
    }
}

fn msb(size: Size) -> u32 {
    match size {
        Size::Byte => 0x80,
        Size::Word | Size::None => 0x8000,
        Size::Long => 0x8000_0000,
    }
}

fn sign_extend(v: u32, size: Size) -> u32 {
    match size {
        Size::Byte => v as u8 as i8 as i32 as u32,
        Size::Word | Size::None => v as u16 as i16 as i32 as u32,
        Size::Long => v,
    }
}

fn is_register_or_immediate(ea: Ea) -> bool {
    matches!(ea, Ea::D(_) | Ea::A(_) | Ea::Imm(_))
}

pub struct Cpu<'a> {
    pub r: Regs,
    pub bus: &'a mut Bus,
    /// Where the instruction is.
    at: u32,
}

impl<'a> Cpu<'a> {
    pub fn new(r: Regs, bus: &'a mut Bus) -> Self {
        let at = r.pc;
        Cpu { r, bus, at }
    }

    fn nz(&mut self, v: u32, size: Size) {
        let v = v & size.mask();
        let mut ccr = self.r.sr & !(N | Z | V | C);
        if v & msb(size) != 0 {
            ccr |= N;
        }
        if v == 0 {
            ccr |= Z;
        }
        self.r.sr = ccr;
    }

    /// The flags of `dst + src = res`, or of `dst - src = res`; with
    /// `x` the X flag follows C, and with `keep_z` (`addx`, `subx`) Z is
    /// only ever cleared.
    #[allow(clippy::too_many_arguments)]
    fn arith_flags(
        &mut self,
        src: u32,
        dst: u32,
        res: u32,
        size: Size,
        sub: bool,
        x: bool,
        keep_z: bool,
    ) {
        let m = msb(size);
        let (src, dst, res) = (src & size.mask(), dst & size.mask(), res & size.mask());
        let (carry, overflow) = if sub {
            (
                (src & !dst | res & !dst | src & res) & m != 0,
                (src ^ dst) & (res ^ dst) & m != 0,
            )
        } else {
            (
                (src & dst | !res & dst | src & !res) & m != 0,
                (src ^ res) & (dst ^ res) & m != 0,
            )
        };
        let mut sr = self.r.sr & !(N | V | C);
        if !keep_z || res != 0 {
            sr &= !Z;
        }
        if x {
            sr &= !X;
            if carry {
                sr |= X;
            }
        }
        if carry {
            sr |= C;
        }
        if overflow {
            sr |= V;
        }
        if res & m != 0 {
            sr |= N;
        }
        if res == 0 && !keep_z {
            sr |= Z;
        }
        self.r.sr = sr;
    }

    fn condition(&self, cond: u8) -> bool {
        let f = |bit| self.r.sr & bit != 0;
        let (n, z, v, c) = (f(N), f(Z), f(V), f(C));
        match cond {
            0 => true,
            1 => false,
            2 => !c && !z,
            3 => c || z,
            4 => !c,
            5 => c,
            6 => !z,
            7 => z,
            8 => !v,
            9 => v,
            10 => !n,
            11 => n,
            12 => n == v,
            13 => n != v,
            14 => !z && n == v,
            _ => z || n != v,
        }
    }

    fn index(&self, ix: sf_m68k_diff::isa::Index) -> u32 {
        let v = if ix.reg < 8 {
            self.r.d[ix.reg as usize]
        } else {
            self.r.an(ix.reg - 8)
        };
        if ix.long {
            v
        } else {
            sign_extend(v, Size::Word)
        }
    }

    /// The location of `ea`, with `(An)+` and `-(An)` applied. PC-relative
    /// modes are relative to their extension word, which for the forms
    /// here is the first after the opcode.
    fn locate(&mut self, ea: Ea, size: Size) -> Loc {
        let step = |r: u8| {
            if r == 7 && size == Size::Byte {
                2
            } else {
                size.bytes()
            }
        };
        match ea {
            Ea::D(r) => Loc::D(r),
            Ea::A(r) => Loc::A(r),
            Ea::Ind(r) => Loc::Mem(self.r.an(r)),
            Ea::PostInc(r) => {
                let a = self.r.an(r);
                self.r.set_an(r, a.wrapping_add(step(r)));
                Loc::Mem(a)
            }
            Ea::PreDec(r) => {
                let a = self.r.an(r).wrapping_sub(step(r));
                self.r.set_an(r, a);
                Loc::Mem(a)
            }
            Ea::Disp(r, d) => Loc::Mem(self.r.an(r).wrapping_add(d as i32 as u32)),
            Ea::Indexed(r, ix, d) => Loc::Mem(
                self.r
                    .an(r)
                    .wrapping_add(d as i32 as u32)
                    .wrapping_add(self.index(ix)),
            ),
            Ea::AbsW(a) => Loc::Mem(a as i16 as i32 as u32),
            Ea::AbsL(a) => Loc::Mem(a),
            Ea::PcDisp(d) => Loc::Mem((self.at + 2).wrapping_add(d as i32 as u32)),
            Ea::PcIndexed(ix, d) => Loc::Mem(
                (self.at + 2)
                    .wrapping_add(d as i32 as u32)
                    .wrapping_add(self.index(ix)),
            ),
            Ea::Imm(v) => Loc::Imm(v),
            e => panic!("no location for {e:?}"),
        }
    }

    fn address(loc: Loc) -> u32 {
        match loc {
            Loc::Mem(a) => a,
            l => panic!("{l:?} has no address"),
        }
    }

    fn read(&mut self, loc: Loc, size: Size) -> u32 {
        match loc {
            Loc::D(r) => self.r.d[r as usize] & size.mask(),
            Loc::A(r) => self.r.an(r) & size.mask(),
            Loc::Imm(v) => v & size.mask(),
            Loc::Mem(a) => match size {
                Size::Byte => self.bus.read_byte(a) as u32,
                Size::Word | Size::None => self.bus.read_word(a) as u32,
                Size::Long => self.bus.read_long(a),
            },
        }
    }

    fn write(&mut self, loc: Loc, size: Size, v: u32) {
        match loc {
            Loc::D(r) => {
                let d = &mut self.r.d[r as usize];
                *d = (*d & !size.mask()) | (v & size.mask());
            }
            Loc::A(r) => self.r.set_an(r, v),
            Loc::Mem(a) => match size {
                Size::Byte => self.bus.write_byte(a, v as u8),
                Size::Word | Size::None => self.bus.write_word(a, v as u16),
                Size::Long => self.bus.write_long(a, v),
            },
            Loc::Imm(_) => panic!("write to an immediate"),
        }
    }

    fn push_long(&mut self, v: u32) {
        let sp = self.r.an(7).wrapping_sub(4);
        self.r.set_an(7, sp);
        self.bus.write_long(sp, v);
    }

    fn pop_long(&mut self) -> u32 {
        let sp = self.r.an(7);
        self.r.set_an(7, sp.wrapping_add(4));
        self.bus.read_long(sp)
    }

    /// A group 1 or 2 exception (`trap`, line 1111, divide by zero): the
    /// PC and SR go on the supervisor stack and the vector is taken.
    fn exception(&mut self, vector: u32, pc: u32) {
        let sr = self.r.sr;
        self.r.sr = (sr | S) & !T;
        self.push_long(pc);
        let sp = self.r.ssp.wrapping_sub(2);
        self.r.ssp = sp;
        self.bus.write_word(sp, sr);
        self.r.pc = self.bus.read_long(4 * vector);
    }

    fn set_sr(&mut self, v: u16) {
        self.r.sr = v & SR_MASK;
    }

    /// Run `insn`, at the PC: its cycles.
    pub fn run(&mut self, insn: &Insn) -> u32 {
        let size = insn.size;
        let next = self.at + insn.len;
        self.r.pc = next;
        let src = insn.src;
        let dst = insn.dst;
        let (s, d) = (src.unwrap_or(Ea::Sr), dst.unwrap_or(Ea::Sr));
        match insn.op {
            Op::Move => {
                let from = self.locate(s, size);
                let v = self.read(from, size);
                let to = self.locate(d, size);
                self.write(to, size, v);
                self.nz(v, size);
                4 + ea_time(s, size) + move_dst_time(d, size)
            }
            Op::Movea => {
                let from = self.locate(s, size);
                let v = sign_extend(self.read(from, size), size);
                let Ea::A(r) = d else { unreachable!() };
                self.r.set_an(r, v);
                4 + ea_time(s, size)
            }
            Op::Moveq => {
                let Ea::Imm(v) = s else { unreachable!() };
                let Ea::D(r) = d else { unreachable!() };
                self.r.d[r as usize] = v;
                self.nz(v, Size::Long);
                4
            }
            Op::Ori | Op::Andi | Op::Eori if matches!(d, Ea::Ccr | Ea::Sr) => {
                let Ea::Imm(i) = s else { unreachable!() };
                let keep = if d == Ea::Ccr { 0xff00 } else { 0 };
                let i = i as u16 | keep;
                let sr = self.r.sr;
                self.set_sr(match insn.op {
                    Op::Ori => sr | (i & !keep),
                    Op::Andi => sr & i,
                    _ => sr ^ (i & !keep),
                });
                20
            }
            Op::Ori | Op::Andi | Op::Eori | Op::Subi | Op::Addi | Op::Cmpi => {
                let Ea::Imm(i) = s else { unreachable!() };
                let to = self.locate(d, size);
                let v = self.read(to, size);
                let res = match insn.op {
                    Op::Ori => v | i,
                    Op::Andi => v & i,
                    Op::Eori => v ^ i,
                    Op::Addi => v.wrapping_add(i),
                    _ => v.wrapping_sub(i),
                };
                match insn.op {
                    Op::Addi => self.arith_flags(i, v, res, size, false, true, false),
                    Op::Subi => self.arith_flags(i, v, res, size, true, true, false),
                    Op::Cmpi => self.arith_flags(i, v, res, size, true, false, false),
                    _ => self.nz(res, size),
                }
                if insn.op != Op::Cmpi {
                    self.write(to, size, res);
                }
                // Table 8-5; its "+" is the destination's time alone.
                let long = size == Size::Long;
                match (d, insn.op, long) {
                    (Ea::D(_), Op::Cmpi | Op::Andi, true) => 14,
                    (Ea::D(_), _, true) => 16,
                    (Ea::D(_), _, false) => 8,
                    (_, Op::Cmpi, false) => 8 + ea_time(d, size),
                    (_, Op::Cmpi, true) => 12 + ea_time(d, size),
                    (_, _, false) => 12 + ea_time(d, size),
                    (_, _, true) => 20 + ea_time(d, size),
                }
            }
            Op::Addq | Op::Subq => {
                let Ea::Imm(i) = s else { unreachable!() };
                let sub = insn.op == Op::Subq;
                if let Ea::A(_) = d {
                    // Table 8-5 gives ADDQ 4 and SUBQ 8 here, both starred;
                    // the program has neither, so the reference does not
                    // pick one.
                    panic!("no reference for addq/subq to An");
                }
                let to = self.locate(d, size);
                let v = self.read(to, size);
                let res = if sub {
                    v.wrapping_sub(i)
                } else {
                    v.wrapping_add(i)
                };
                self.arith_flags(i, v, res, size, sub, true, false);
                self.write(to, size, res);
                match (d, size) {
                    (Ea::D(_), Size::Long) => 8,
                    (Ea::D(_), _) => 4,
                    (_, Size::Long) => 12 + ea_time(d, size),
                    _ => 8 + ea_time(d, size),
                }
            }
            Op::MoveToCcr | Op::MoveToSr => {
                let from = self.locate(s, Size::Word);
                let v = self.read(from, Size::Word) as u16;
                if insn.op == Op::MoveToCcr {
                    self.set_sr((self.r.sr & 0xff00) | (v & 0xff));
                } else {
                    self.set_sr(v);
                }
                12 + ea_time(s, Size::Word)
            }
            Op::MoveFromSr => {
                let to = self.locate(d, Size::Word);
                let sr = self.r.sr as u32;
                self.write(to, Size::Word, sr);
                if let Ea::D(_) = d {
                    6
                } else {
                    8 + ea_time(d, Size::Word)
                }
            }
            Op::MoveUsp => {
                match (s, d) {
                    (Ea::A(r), Ea::Usp) => self.r.usp = self.r.an(r),
                    (Ea::Usp, Ea::A(r)) => {
                        let usp = self.r.usp;
                        self.r.set_an(r, usp);
                    }
                    _ => unreachable!(),
                }
                4
            }
            Op::Clr | Op::Neg | Op::Not => {
                let to = self.locate(s, size);
                let v = self.read(to, size);
                let res = match insn.op {
                    Op::Clr => 0,
                    Op::Not => !v,
                    _ => 0u32.wrapping_sub(v),
                };
                match insn.op {
                    Op::Neg => self.arith_flags(v, 0, res, size, true, true, false),
                    _ => self.nz(res, size),
                }
                self.write(to, size, res);
                // Table 8-6.
                match (s, size) {
                    (Ea::D(_), Size::Long) => 6,
                    (Ea::D(_), _) => 4,
                    (_, Size::Long) => 12 + ea_time(s, size),
                    _ => 8 + ea_time(s, size),
                }
            }
            Op::Ext => {
                let Ea::D(r) = s else { unreachable!() };
                let v = self.r.d[r as usize];
                let (res, to) = if size == Size::Word {
                    (sign_extend(v, Size::Byte), Size::Word)
                } else {
                    (sign_extend(v, Size::Word), Size::Long)
                };
                self.write(Loc::D(r), to, res);
                self.nz(res, to);
                4
            }
            Op::Swap => {
                let Ea::D(r) = s else { unreachable!() };
                let v = self.r.d[r as usize].rotate_left(16);
                self.r.d[r as usize] = v;
                self.nz(v, Size::Long);
                4
            }
            Op::Movem => {
                let (to_registers, ea, list) = match (s, d) {
                    (Ea::List(l), ea) => (false, ea, l),
                    (ea, Ea::List(l)) => (true, ea, l),
                    _ => unreachable!(),
                };
                let n = list.count_ones();
                let bytes = size.bytes();
                match (to_registers, ea) {
                    (true, Ea::PostInc(base)) => {
                        let mut a = self.r.an(base);
                        for reg in 0..16u8 {
                            if list & (1 << reg) != 0 {
                                let v = sign_extend(self.read(Loc::Mem(a), size), size);
                                if reg < 8 {
                                    self.r.d[reg as usize] = v;
                                } else {
                                    self.r.set_an(reg - 8, v);
                                }
                                a = a.wrapping_add(bytes);
                            }
                        }
                        self.r.set_an(base, a);
                    }
                    (false, Ea::PreDec(base)) => {
                        let start = self.r.an(base).wrapping_sub(bytes * n);
                        let mut a = start;
                        for reg in 0..16u8 {
                            if list & (1 << reg) != 0 {
                                let v = if reg < 8 {
                                    self.r.d[reg as usize]
                                } else {
                                    self.r.an(reg - 8)
                                };
                                self.write(Loc::Mem(a), size, v);
                                a = a.wrapping_add(bytes);
                            }
                        }
                        self.r.set_an(base, start);
                    }
                    other => panic!("no reference movem for {other:?}"),
                }
                movem_time(to_registers, ea) + n * if size == Size::Long { 8 } else { 4 }
            }
            Op::Lea => {
                let a = Self::address(self.locate(s, Size::Long));
                let Ea::A(r) = d else { unreachable!() };
                self.r.set_an(r, a);
                control_time(Op::Lea, s)
            }
            Op::Jmp | Op::Jsr => {
                let a = Self::address(self.locate(s, Size::Long));
                if insn.op == Op::Jsr {
                    self.push_long(next);
                }
                self.r.pc = a;
                control_time(insn.op, s)
            }
            Op::Nop => 4,
            Op::Rts => {
                self.r.pc = self.pop_long();
                16
            }
            Op::Rte => {
                let sp = self.r.ssp;
                let sr = self.bus.read_word(sp);
                let pc = self.bus.read_long(sp + 2);
                self.r.ssp = sp + 6;
                self.set_sr(sr);
                self.r.pc = pc;
                20
            }
            Op::Trap => {
                let Ea::Imm(n) = s else { unreachable!() };
                self.exception(32 + n, next);
                34
            }
            Op::LineF => {
                let at = self.at;
                self.exception(11, at);
                34
            }
            Op::Bcc(_) | Op::Bra | Op::Bsr => {
                let Ea::PcDisp(disp) = s else { unreachable!() };
                let target = (self.at + 2).wrapping_add(disp as i32 as u32);
                let taken = match insn.op {
                    Op::Bcc(c) => self.condition(c),
                    _ => true,
                };
                if insn.op == Op::Bsr {
                    self.push_long(next);
                    self.r.pc = target;
                    return 18;
                }
                if taken {
                    self.r.pc = target;
                    10
                } else if insn.len == 2 {
                    8
                } else {
                    12
                }
            }
            Op::Dbcc(c) => {
                let Ea::D(r) = s else { unreachable!() };
                let Ea::PcDisp(disp) = d else { unreachable!() };
                if self.condition(c) {
                    return 12;
                }
                let count = (self.r.d[r as usize] as u16).wrapping_sub(1);
                self.write(Loc::D(r), Size::Word, count as u32);
                if count == 0xffff {
                    14
                } else {
                    self.r.pc = (self.at + 2).wrapping_add(disp as i32 as u32);
                    10
                }
            }
            Op::Or | Op::And | Op::Eor | Op::Add | Op::Sub | Op::Cmp => {
                let from = self.locate(s, size);
                let v = self.read(from, size);
                let to = self.locate(d, size);
                let w = self.read(to, size);
                let res = match insn.op {
                    Op::Or => w | v,
                    Op::And => w & v,
                    Op::Eor => w ^ v,
                    Op::Add => w.wrapping_add(v),
                    _ => w.wrapping_sub(v),
                };
                match insn.op {
                    Op::Add => self.arith_flags(v, w, res, size, false, true, false),
                    Op::Sub => self.arith_flags(v, w, res, size, true, true, false),
                    Op::Cmp => self.arith_flags(v, w, res, size, true, false, false),
                    _ => self.nz(res, size),
                }
                if insn.op != Op::Cmp {
                    self.write(to, size, res);
                }
                // Table 8-4.
                let long = size == Size::Long;
                match (d, long) {
                    (Ea::D(_), false) => 4 + ea_time(s, size),
                    (Ea::D(_), true) if insn.op == Op::Cmp => 6 + ea_time(s, size),
                    (Ea::D(_), true) if is_register_or_immediate(s) => 8 + ea_time(s, size),
                    (Ea::D(_), true) => 6 + ea_time(s, size),
                    (_, false) => 8 + ea_time(d, size),
                    (_, true) => 12 + ea_time(d, size),
                }
            }
            Op::Adda | Op::Suba | Op::Cmpa => {
                let from = self.locate(s, size);
                let v = sign_extend(self.read(from, size), size);
                let Ea::A(r) = d else { unreachable!() };
                let a = self.r.an(r);
                match insn.op {
                    Op::Adda => self.r.set_an(r, a.wrapping_add(v)),
                    Op::Suba => self.r.set_an(r, a.wrapping_sub(v)),
                    _ => {
                        let res = a.wrapping_sub(v);
                        self.arith_flags(v, a, res, Size::Long, true, false, false);
                    }
                }
                match insn.op {
                    Op::Cmpa => 6 + ea_time(s, size),
                    _ if size == Size::Long && is_register_or_immediate(s) => 8 + ea_time(s, size),
                    _ if size == Size::Long => 6 + ea_time(s, size),
                    _ => 8 + ea_time(s, size),
                }
            }
            Op::Addx | Op::Subx => {
                let (Ea::D(y), Ea::D(x)) = (s, d) else {
                    panic!("no reference memory addx/subx")
                };
                let v = self.r.d[y as usize] & size.mask();
                let w = self.r.d[x as usize] & size.mask();
                let xf = (self.r.sr & X != 0) as u32;
                let sub = insn.op == Op::Subx;
                let res = if sub {
                    w.wrapping_sub(v).wrapping_sub(xf)
                } else {
                    w.wrapping_add(v).wrapping_add(xf)
                };
                self.arith_flags(v, w, res, size, sub, true, true);
                self.write(Loc::D(x), size, res);
                if size == Size::Long {
                    8
                } else {
                    4
                }
            }
            Op::Cmpm => {
                let from = self.locate(s, size);
                let v = self.read(from, size);
                let to = self.locate(d, size);
                let w = self.read(to, size);
                self.arith_flags(v, w, w.wrapping_sub(v), size, true, false, false);
                if size == Size::Long {
                    20
                } else {
                    12
                }
            }
            Op::Mulu | Op::Muls => {
                let from = self.locate(s, Size::Word);
                let v = self.read(from, Size::Word);
                let Ea::D(r) = d else { unreachable!() };
                let w = self.r.d[r as usize] & 0xffff;
                let (res, n) = if insn.op == Op::Mulu {
                    (w * v, v.count_ones())
                } else {
                    let res = (w as i16 as i32).wrapping_mul(v as i16 as i32) as u32;
                    // n: the 01 and 10 pairs in the source with a 0 below it.
                    let s17 = v << 1;
                    (res, ((s17 ^ (s17 >> 1)) & 0xffff).count_ones())
                };
                self.r.d[r as usize] = res;
                self.nz(res, Size::Long);
                38 + 2 * n + ea_time(s, Size::Word)
            }
            Op::Shift { kind, left } => {
                let count = match s {
                    Ea::Imm(n) => n,
                    Ea::D(r) => self.r.d[r as usize] % 64,
                    _ => unreachable!(),
                };
                let Ea::D(r) = d else { unreachable!() };
                let v = self.r.d[r as usize] & size.mask();
                let res = self.shift(kind, left, v, count, size);
                self.write(Loc::D(r), size, res);
                let base = if size == Size::Long { 8 } else { 6 };
                base + 2 * count
            }
            op => panic!("no reference for {op:?}"),
        }
    }

    /// The shifts by `count` (0-63) bit by bit, as section 4 describes
    /// them: C and X take each bit shifted out (a count of 0 clears C and
    /// keeps X), and `asl` sets V if the sign bit changed at any time.
    fn shift(&mut self, kind: Shift, left: bool, mut v: u32, count: u32, size: Size) -> u32 {
        let m = msb(size);
        let mut sr = self.r.sr & !(N | Z | V | C);
        let mut x = self.r.sr & X;
        let mut overflow = false;
        for _ in 0..count {
            let out = if left { v & m != 0 } else { v & 1 != 0 };
            v = match (kind, left) {
                (Shift::As | Shift::Ls, true) => v << 1,
                (Shift::Ls, false) => v >> 1,
                (Shift::As, false) => (v >> 1) | (v & m),
                (Shift::Ro, true) => (v << 1) | out as u32,
                (Shift::Ro, false) => (v >> 1) | if out { m } else { 0 },
                (Shift::Rox, true) => (v << 1) | (x != 0) as u32,
                (Shift::Rox, false) => (v >> 1) | if x != 0 { m } else { 0 },
            } & size.mask();
            if kind == Shift::As && left && (v & m != 0) != out {
                overflow = true;
            }
            if kind != Shift::Ro {
                x = if out { X } else { 0 };
            }
            if out {
                sr |= C;
            } else {
                sr &= !C;
            }
        }
        if kind == Shift::Rox && count == 0 && x != 0 {
            sr |= C;
        }
        if kind != Shift::Ro {
            sr = (sr & !X) | x;
        }
        if overflow {
            sr |= V;
        }
        if v & m != 0 {
            sr |= N;
        }
        if v == 0 {
            sr |= Z;
        }
        self.r.sr = sr;
        v
    }
}
