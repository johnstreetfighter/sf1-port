//! A 68000 decoder for the instructions the game program uses, and their
//! forms: what decides an instruction's cycles and flags (its operation,
//! size and addressing modes), without its registers and operand values.
//!
//! It decodes only what the program has: anything else is `None`, and the
//! tests that walk the code map fail on it.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Size {
    Byte,
    Word,
    Long,
    /// Operations without a size (branches, `lea`, `nop` ...).
    None,
}

impl Size {
    fn suffix(self) -> &'static str {
        match self {
            Size::Byte => ".b",
            Size::Word => ".w",
            Size::Long => ".l",
            Size::None => "",
        }
    }

    pub fn bytes(self) -> u32 {
        match self {
            Size::Byte => 1,
            Size::Word | Size::None => 2,
            Size::Long => 4,
        }
    }

    pub fn mask(self) -> u32 {
        match self {
            Size::Byte => 0xff,
            Size::Word | Size::None => 0xffff,
            Size::Long => 0xffff_ffff,
        }
    }
}

/// An index register of `d(An,Xn)` and `d(PC,Xn)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Index {
    /// 0-7 the data registers, 8-15 the address registers.
    pub reg: u8,
    pub long: bool,
}

/// An effective address, or one of the special operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ea {
    D(u8),
    A(u8),
    Ind(u8),
    PostInc(u8),
    PreDec(u8),
    Disp(u8, i16),
    Indexed(u8, Index, i8),
    AbsW(u16),
    AbsL(u32),
    PcDisp(i16),
    PcIndexed(Index, i8),
    Imm(u32),
    Sr,
    Ccr,
    Usp,
    /// A `movem` register list (bit n: register n, D0 first, as in the
    /// mask for every mode but predecrement).
    List(u16),
}

/// An addressing mode: an effective address without its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    D,
    A,
    Ind,
    PostInc,
    PreDec,
    Disp,
    Indexed,
    AbsW,
    AbsL,
    PcDisp,
    PcIndexed,
    Imm,
    Sr,
    Ccr,
    Usp,
    List,
}

impl Ea {
    pub fn mode(self) -> Mode {
        match self {
            Ea::D(_) => Mode::D,
            Ea::A(_) => Mode::A,
            Ea::Ind(_) => Mode::Ind,
            Ea::PostInc(_) => Mode::PostInc,
            Ea::PreDec(_) => Mode::PreDec,
            Ea::Disp(..) => Mode::Disp,
            Ea::Indexed(..) => Mode::Indexed,
            Ea::AbsW(_) => Mode::AbsW,
            Ea::AbsL(_) => Mode::AbsL,
            Ea::PcDisp(_) => Mode::PcDisp,
            Ea::PcIndexed(..) => Mode::PcIndexed,
            Ea::Imm(_) => Mode::Imm,
            Ea::Sr => Mode::Sr,
            Ea::Ccr => Mode::Ccr,
            Ea::Usp => Mode::Usp,
            Ea::List(_) => Mode::List,
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Mode::D => "Dn",
            Mode::A => "An",
            Mode::Ind => "(An)",
            Mode::PostInc => "(An)+",
            Mode::PreDec => "-(An)",
            Mode::Disp => "d(An)",
            Mode::Indexed => "d(An,Xn)",
            Mode::AbsW => "abs.w",
            Mode::AbsL => "abs.l",
            Mode::PcDisp => "d(PC)",
            Mode::PcIndexed => "d(PC,Xn)",
            Mode::Imm => "#",
            Mode::Sr => "SR",
            Mode::Ccr => "CCR",
            Mode::Usp => "USP",
            Mode::List => "list",
        })
    }
}

/// The 68000's condition codes, by their encoding.
pub const CONDITIONS: [&str; 16] = [
    "t", "f", "hi", "ls", "cc", "cs", "ne", "eq", "vc", "vs", "pl", "mi", "ge", "lt", "gt", "le",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shift {
    As,
    Ls,
    Rox,
    Ro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    Ori,
    Andi,
    Subi,
    Addi,
    Eori,
    Cmpi,
    Move,
    Movea,
    MoveFromSr,
    MoveToCcr,
    MoveToSr,
    MoveUsp,
    Clr,
    Neg,
    Negx,
    Not,
    Tst,
    Ext,
    Swap,
    Movem,
    Lea,
    Pea,
    Nop,
    Rte,
    Rts,
    Trap,
    Jsr,
    Jmp,
    Addq,
    Subq,
    Scc(u8),
    Dbcc(u8),
    Bcc(u8),
    Bra,
    Bsr,
    Moveq,
    Or,
    And,
    Eor,
    Sub,
    Add,
    Cmp,
    Suba,
    Adda,
    Cmpa,
    Subx,
    Addx,
    Cmpm,
    Mulu,
    Muls,
    Divu,
    Divs,
    /// A register shift, by an immediate count or by a data register.
    Shift {
        kind: Shift,
        left: bool,
    },
    /// A memory shift by one.
    ShiftMemory {
        kind: Shift,
        left: bool,
    },
    /// Line 1111: no instruction; the CPU takes its exception.
    LineF,
}

/// A decoded instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insn {
    pub op: Op,
    pub size: Size,
    pub src: Option<Ea>,
    pub dst: Option<Ea>,
    /// Its length in bytes.
    pub len: u32,
}

/// What decides an instruction's cycles and flags: its operation, size and
/// modes, and the operand values that change its timing when they are in
/// the instruction itself (a branch's displacement size, an immediate
/// shift count, the number of registers `movem` moves).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Form {
    pub op: Op,
    pub size: Size,
    pub src: Option<Mode>,
    pub dst: Option<Mode>,
    pub detail: Option<u32>,
}

impl Insn {
    pub fn form(&self) -> Form {
        let detail = match (self.op, self.src) {
            (Op::Bcc(_) | Op::Bra | Op::Bsr, _) => Some(self.len),
            (Op::Shift { .. }, Some(Ea::Imm(n))) => Some(n),
            (Op::Movem, _) => {
                let list = match (self.src, self.dst) {
                    (Some(Ea::List(l)), _) | (_, Some(Ea::List(l))) => l,
                    _ => 0,
                };
                Some(list.count_ones())
            }
            _ => None,
        };
        Form {
            op: self.op,
            size: self.size,
            src: self.src.map(Ea::mode),
            dst: self.dst.map(Ea::mode),
            detail,
        }
    }
}

impl fmt::Display for Form {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self.op {
            Op::Scc(c) => format!("s{}", CONDITIONS[c as usize]),
            Op::Dbcc(c) => format!("db{}", CONDITIONS[c as usize]),
            Op::Bcc(c) => format!("b{}", CONDITIONS[c as usize]),
            Op::Shift { kind, left } | Op::ShiftMemory { kind, left } => format!(
                "{}{}",
                match kind {
                    Shift::As => "as",
                    Shift::Ls => "ls",
                    Shift::Rox => "rox",
                    Shift::Ro => "ro",
                },
                if left { "l" } else { "r" }
            ),
            op => format!("{op:?}").to_lowercase(),
        };
        write!(f, "{name}{}", self.size.suffix())?;
        let modes: Vec<String> = [self.src, self.dst]
            .into_iter()
            .flatten()
            .map(|m| m.to_string())
            .collect();
        if !modes.is_empty() {
            write!(f, " {}", modes.join(","))?;
        }
        match (self.op, self.detail) {
            (Op::Bcc(_) | Op::Bra | Op::Bsr, Some(2)) => write!(f, " (short)"),
            (Op::Bcc(_) | Op::Bra | Op::Bsr, Some(_)) => write!(f, " (word)"),
            (_, Some(n)) => write!(f, " ({n})"),
            _ => Ok(()),
        }
    }
}

/// Reads an instruction's words in order.
struct Words<'a> {
    words: &'a [u16],
    at: usize,
}

impl Words<'_> {
    fn next(&mut self) -> Option<u16> {
        let w = *self.words.get(self.at)?;
        self.at += 1;
        Some(w)
    }

    fn long(&mut self) -> Option<u32> {
        Some(((self.next()? as u32) << 16) | self.next()? as u32)
    }

    /// The effective address of `mode` and `reg`, with its extension words.
    fn ea(&mut self, mode: u16, reg: u16, size: Size) -> Option<Ea> {
        let r = reg as u8;
        Some(match mode {
            0 => Ea::D(r),
            1 => Ea::A(r),
            2 => Ea::Ind(r),
            3 => Ea::PostInc(r),
            4 => Ea::PreDec(r),
            5 => Ea::Disp(r, self.next()? as i16),
            6 => {
                let (index, disp) = self.brief()?;
                Ea::Indexed(r, index, disp)
            }
            7 => match reg {
                0 => Ea::AbsW(self.next()?),
                1 => Ea::AbsL(self.long()?),
                2 => Ea::PcDisp(self.next()? as i16),
                3 => {
                    let (index, disp) = self.brief()?;
                    Ea::PcIndexed(index, disp)
                }
                4 => Ea::Imm(self.imm(size)?),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn brief(&mut self) -> Option<(Index, i8)> {
        let w = self.next()?;
        if w & 0x0700 != 0 {
            return None; // not a 68000 brief extension word
        }
        Some((
            Index {
                reg: (w >> 12) as u8,
                long: w & 0x0800 != 0,
            },
            w as u8 as i8,
        ))
    }

    fn imm(&mut self, size: Size) -> Option<u32> {
        Some(match size {
            Size::Byte => (self.next()? & 0xff) as u32,
            Size::Word | Size::None => self.next()? as u32,
            Size::Long => self.long()?,
        })
    }
}

fn size_bits(bits: u16) -> Option<Size> {
    match bits {
        0 => Some(Size::Byte),
        1 => Some(Size::Word),
        2 => Some(Size::Long),
        _ => None,
    }
}

/// Decode the instruction whose words start `words`.
pub fn decode(words: &[u16]) -> Option<Insn> {
    let mut w = Words { words, at: 0 };
    let op = w.next()?;
    let (mode, reg) = ((op >> 3) & 7, op & 7);
    let reg9 = (op >> 9) & 7;
    let insn = |op: Op, size: Size, src: Option<Ea>, dst: Option<Ea>, w: &Words| Insn {
        op,
        size,
        src,
        dst,
        len: 2 * w.at as u32,
    };
    let out = match op >> 12 {
        0x0 => {
            let kind = match reg9 {
                0 => Op::Ori,
                1 => Op::Andi,
                2 => Op::Subi,
                3 => Op::Addi,
                5 => Op::Eori,
                6 => Op::Cmpi,
                _ => return None,
            };
            if op & 0x0100 != 0 {
                return None; // bit operations: not in the program
            }
            match op & 0xff {
                0x3c if matches!(kind, Op::Ori | Op::Andi | Op::Eori) => {
                    let i = w.imm(Size::Byte)?;
                    insn(kind, Size::Byte, Some(Ea::Imm(i)), Some(Ea::Ccr), &w)
                }
                0x7c if matches!(kind, Op::Ori | Op::Andi | Op::Eori) => {
                    let i = w.imm(Size::Word)?;
                    insn(kind, Size::Word, Some(Ea::Imm(i)), Some(Ea::Sr), &w)
                }
                _ => {
                    let size = size_bits((op >> 6) & 3)?;
                    let i = w.imm(size)?;
                    let dst = w.ea(mode, reg, size)?;
                    insn(kind, size, Some(Ea::Imm(i)), Some(dst), &w)
                }
            }
        }
        0x1..=0x3 => {
            let size = match op >> 12 {
                1 => Size::Byte,
                3 => Size::Word,
                _ => Size::Long,
            };
            let src = w.ea(mode, reg, size)?;
            let dst_mode = (op >> 6) & 7;
            let dst = w.ea(dst_mode, reg9, size)?;
            let kind = if dst_mode == 1 { Op::Movea } else { Op::Move };
            if kind == Op::Movea && size == Size::Byte {
                return None;
            }
            insn(kind, size, Some(src), Some(dst), &w)
        }
        0x4 => match op {
            0x4e71 => insn(Op::Nop, Size::None, None, None, &w),
            0x4e73 => insn(Op::Rte, Size::None, None, None, &w),
            0x4e75 => insn(Op::Rts, Size::None, None, None, &w),
            _ if op & 0xfff0 == 0x4e40 => insn(
                Op::Trap,
                Size::None,
                Some(Ea::Imm((op & 15) as u32)),
                None,
                &w,
            ),
            _ if op & 0xfff8 == 0x4e60 => insn(
                Op::MoveUsp,
                Size::Long,
                Some(Ea::A(reg as u8)),
                Some(Ea::Usp),
                &w,
            ),
            _ if op & 0xfff8 == 0x4e68 => insn(
                Op::MoveUsp,
                Size::Long,
                Some(Ea::Usp),
                Some(Ea::A(reg as u8)),
                &w,
            ),
            _ if op & 0xffc0 == 0x4e80 => {
                let ea = w.ea(mode, reg, Size::None)?;
                insn(Op::Jsr, Size::None, Some(ea), None, &w)
            }
            _ if op & 0xffc0 == 0x4ec0 => {
                let ea = w.ea(mode, reg, Size::None)?;
                insn(Op::Jmp, Size::None, Some(ea), None, &w)
            }
            _ if op & 0xf1c0 == 0x41c0 => {
                let ea = w.ea(mode, reg, Size::Long)?;
                insn(Op::Lea, Size::Long, Some(ea), Some(Ea::A(reg9 as u8)), &w)
            }
            _ if op & 0xffc0 == 0x40c0 => {
                let ea = w.ea(mode, reg, Size::Word)?;
                insn(Op::MoveFromSr, Size::Word, Some(Ea::Sr), Some(ea), &w)
            }
            _ if op & 0xffc0 == 0x44c0 => {
                let ea = w.ea(mode, reg, Size::Word)?;
                insn(Op::MoveToCcr, Size::Word, Some(ea), Some(Ea::Ccr), &w)
            }
            _ if op & 0xffc0 == 0x46c0 => {
                let ea = w.ea(mode, reg, Size::Word)?;
                insn(Op::MoveToSr, Size::Word, Some(ea), Some(Ea::Sr), &w)
            }
            _ if op & 0xfff8 == 0x4840 => {
                insn(Op::Swap, Size::Word, Some(Ea::D(reg as u8)), None, &w)
            }
            _ if op & 0xffc0 == 0x4840 => {
                let ea = w.ea(mode, reg, Size::Long)?;
                insn(Op::Pea, Size::Long, Some(ea), None, &w)
            }
            _ if op & 0xfff8 == 0x4880 => {
                insn(Op::Ext, Size::Word, Some(Ea::D(reg as u8)), None, &w)
            }
            _ if op & 0xfff8 == 0x48c0 => {
                insn(Op::Ext, Size::Long, Some(Ea::D(reg as u8)), None, &w)
            }
            _ if op & 0xfb80 == 0x4880 => {
                let size = if op & 0x40 != 0 {
                    Size::Long
                } else {
                    Size::Word
                };
                let list = w.next()?;
                let ea = w.ea(mode, reg, size)?;
                let list = if mode == 4 { list.reverse_bits() } else { list };
                if op & 0x0400 == 0 {
                    insn(Op::Movem, size, Some(Ea::List(list)), Some(ea), &w)
                } else {
                    insn(Op::Movem, size, Some(ea), Some(Ea::List(list)), &w)
                }
            }
            _ => {
                let kind = match op & 0xff00 {
                    0x4000 => Op::Negx,
                    0x4200 => Op::Clr,
                    0x4400 => Op::Neg,
                    0x4600 => Op::Not,
                    0x4a00 => Op::Tst,
                    _ => return None,
                };
                let size = size_bits((op >> 6) & 3)?;
                let ea = w.ea(mode, reg, size)?;
                insn(kind, size, Some(ea), None, &w)
            }
        },
        0x5 => {
            let cond = ((op >> 8) & 15) as u8;
            match size_bits((op >> 6) & 3) {
                Some(size) => {
                    let data = if reg9 == 0 { 8 } else { reg9 as u32 };
                    let ea = w.ea(mode, reg, size)?;
                    let kind = if op & 0x0100 == 0 { Op::Addq } else { Op::Subq };
                    insn(kind, size, Some(Ea::Imm(data)), Some(ea), &w)
                }
                None if mode == 1 => {
                    let disp = w.next()? as i16;
                    insn(
                        Op::Dbcc(cond),
                        Size::Word,
                        Some(Ea::D(reg as u8)),
                        Some(Ea::PcDisp(disp)),
                        &w,
                    )
                }
                None => {
                    let ea = w.ea(mode, reg, Size::Byte)?;
                    insn(Op::Scc(cond), Size::Byte, Some(ea), None, &w)
                }
            }
        }
        0x6 => {
            let cond = ((op >> 8) & 15) as u8;
            let disp = match op as u8 {
                0 => w.next()? as i16,
                d => d as i8 as i16,
            };
            let kind = match cond {
                0 => Op::Bra,
                1 => Op::Bsr,
                c => Op::Bcc(c),
            };
            insn(kind, Size::None, Some(Ea::PcDisp(disp)), None, &w)
        }
        0x7 if op & 0x0100 == 0 => insn(
            Op::Moveq,
            Size::Long,
            Some(Ea::Imm(op as u8 as i8 as i32 as u32)),
            Some(Ea::D(reg9 as u8)),
            &w,
        ),
        0x8 | 0x9 | 0xb | 0xc | 0xd => {
            let line = op >> 12;
            let opmode = (op >> 6) & 7;
            let dn = Ea::D(reg9 as u8);
            match opmode {
                0..=2 => {
                    let size = size_bits(opmode)?;
                    let kind = match line {
                        0x8 => Op::Or,
                        0x9 => Op::Sub,
                        0xb => Op::Cmp,
                        0xc => Op::And,
                        _ => Op::Add,
                    };
                    let ea = w.ea(mode, reg, size)?;
                    insn(kind, size, Some(ea), Some(dn), &w)
                }
                3 | 7 => {
                    let long = opmode == 7;
                    let (kind, size) = match (line, long) {
                        (0x8, false) => (Op::Divu, Size::Word),
                        (0x8, true) => (Op::Divs, Size::Word),
                        (0xc, false) => (Op::Mulu, Size::Word),
                        (0xc, true) => (Op::Muls, Size::Word),
                        (0x9, _) => (Op::Suba, if long { Size::Long } else { Size::Word }),
                        (0xb, _) => (Op::Cmpa, if long { Size::Long } else { Size::Word }),
                        _ => (Op::Adda, if long { Size::Long } else { Size::Word }),
                    };
                    let ea = w.ea(mode, reg, size)?;
                    let dst = if matches!(kind, Op::Suba | Op::Cmpa | Op::Adda) {
                        Ea::A(reg9 as u8)
                    } else {
                        dn
                    };
                    insn(kind, size, Some(ea), Some(dst), &w)
                }
                _ => {
                    let size = size_bits(opmode - 4)?;
                    match (line, mode) {
                        (0x9 | 0xd, 0) => insn(
                            if line == 0x9 { Op::Subx } else { Op::Addx },
                            size,
                            Some(Ea::D(reg as u8)),
                            Some(dn),
                            &w,
                        ),
                        (0x9 | 0xd, 1) => insn(
                            if line == 0x9 { Op::Subx } else { Op::Addx },
                            size,
                            Some(Ea::PreDec(reg as u8)),
                            Some(Ea::PreDec(reg9 as u8)),
                            &w,
                        ),
                        (0xb, 1) => insn(
                            Op::Cmpm,
                            size,
                            Some(Ea::PostInc(reg as u8)),
                            Some(Ea::PostInc(reg9 as u8)),
                            &w,
                        ),
                        (0x8 | 0xc, 0 | 1) => return None, // sbcd, abcd, exg
                        _ => {
                            let kind = match line {
                                0x8 => Op::Or,
                                0x9 => Op::Sub,
                                0xb => Op::Eor,
                                0xc => Op::And,
                                _ => Op::Add,
                            };
                            let ea = w.ea(mode, reg, size)?;
                            insn(kind, size, Some(dn), Some(ea), &w)
                        }
                    }
                }
            }
        }
        0xe => {
            let left = op & 0x0100 != 0;
            match size_bits((op >> 6) & 3) {
                Some(size) => {
                    let kind =
                        [Shift::As, Shift::Ls, Shift::Rox, Shift::Ro][((op >> 3) & 3) as usize];
                    let count = if op & 0x20 == 0 {
                        Ea::Imm(if reg9 == 0 { 8 } else { reg9 as u32 })
                    } else {
                        Ea::D(reg9 as u8)
                    };
                    insn(
                        Op::Shift { kind, left },
                        size,
                        Some(count),
                        Some(Ea::D(reg as u8)),
                        &w,
                    )
                }
                None => {
                    let kind =
                        [Shift::As, Shift::Ls, Shift::Rox, Shift::Ro][((op >> 9) & 3) as usize];
                    let ea = w.ea(mode, reg, Size::Word)?;
                    insn(
                        Op::ShiftMemory { kind, left },
                        Size::Word,
                        Some(ea),
                        None,
                        &w,
                    )
                }
            }
        }
        0xf => insn(Op::LineF, Size::None, None, None, &w),
        _ => return None,
    };
    Some(out)
}

/// The big-endian words of `bytes` (a trailing odd byte is dropped).
pub fn words(bytes: &[u8]) -> Vec<u16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|w| u16::from_be_bytes(*w))
        .collect()
}
