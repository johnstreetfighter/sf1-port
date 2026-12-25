//! The `m68k` crate against the M68000 manual, before it is trusted as the
//! oracle (ADR-0005): every instruction form the game program uses, run
//! from random states in `m68k` and in a reference written from the
//! manual (`support/reference.rs`), must leave the same registers, flags,
//! PC and memory writes in the manual's number of cycles. The divides,
//! which the program does not use, are checked against the manual's
//! bounds.

mod support;

use m68k::{CpuCore, CpuType, NoOpHleHandler, StepResult};
use sf_m68k_diff::isa::{self, Ea, Op, Size};
use support::forms::FORMS;
use support::reference::{Cpu, Regs, C, N, SR_MASK, V, Z};
use support::{Bus, Rng};

const CODE: u32 = 0x0000_1000;
const SSP: u32 = 0x00ff_f000;
const USP: u32 = 0x00ff_e000;
const RETURN: u32 = 0x0000_2000;
const HANDLER: u32 = 0x0000_3000;
const TRIALS: u64 = 400;

const EDGES: [u32; 14] = [
    0,
    1,
    2,
    0x7f,
    0x80,
    0xff,
    0x100,
    0x7fff,
    0x8000,
    0xffff,
    0x1_0000,
    0x7fff_ffff,
    0x8000_0000,
    0xffff_ffff,
];

fn value(rng: &mut Rng) -> u32 {
    match rng.below(4) {
        0 | 1 => EDGES[rng.below(EDGES.len() as u64) as usize],
        2 => rng.below(70) as u32,
        _ => rng.next() as u32,
    }
}

fn name_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// The memory every trial starts with, besides the seeded noise: the
/// instruction, the vectors, and a return address (for `rte`, a frame) on
/// the supervisor stack.
fn bus(seed: u64, words: &[u16], rte_sr: Option<u16>) -> Bus {
    let mut bus = Bus::new(seed);
    bus.set_long(0, SSP);
    bus.set_long(4, CODE);
    for vector in 2..64 {
        bus.set_long(4 * vector, HANDLER);
    }
    for (i, w) in words.iter().enumerate() {
        bus.set_word(CODE + 2 * i as u32, *w);
    }
    match rte_sr {
        Some(sr) => {
            bus.set_word(SSP, sr);
            bus.set_long(SSP + 2, RETURN);
        }
        None => bus.set_long(SSP, RETURN),
    }
    bus
}

/// A random start for `insn`: address registers even and in RAM; an index
/// register even when the access through it is a word or long (the
/// program's own indexes are).
fn start(rng: &mut Rng, insn: &isa::Insn) -> Regs {
    let mut r = Regs {
        d: std::array::from_fn(|_| value(rng)),
        a: std::array::from_fn(|_| 0x00ff_8000 + 2 * rng.below(0x2000) as u32),
        ssp: SSP,
        usp: USP,
        sr: 0x2700 | rng.below(32) as u16,
        pc: CODE,
    };
    for ea in [insn.src, insn.dst].into_iter().flatten() {
        if let Ea::Indexed(_, ix, _) | Ea::PcIndexed(ix, _) = ea {
            if ix.reg < 8 && (insn.size != Size::Byte || matches!(insn.op, Op::Jmp | Op::Jsr)) {
                r.d[ix.reg as usize] &= !1;
            }
        }
    }
    r
}

fn run_m68k(r: &Regs, bus: &mut Bus) -> (CpuCore, Result<u32, String>) {
    let mut cpu = CpuCore::new();
    cpu.set_cpu_type(CpuType::M68000);
    cpu.reset(bus);
    cpu.set_sr(r.sr);
    for (n, v) in r.d.iter().enumerate() {
        cpu.set_d(n, *v);
    }
    for (n, v) in r.a.iter().enumerate() {
        cpu.set_a(n, *v);
    }
    cpu.set_usp(r.usp);
    assert!(bus.written.is_empty(), "reset wrote memory");
    let out = match cpu.step_with_hle_handler(bus, &mut NoOpHleHandler) {
        StepResult::Ok { cycles } => Ok(cycles as u32),
        other => Err(format!("{other:?}")),
    };
    (cpu, out)
}

/// What `m68k` left, as the reference's registers.
fn regs_of(cpu: &CpuCore) -> Regs {
    let sr = cpu.get_sr();
    let a7 = cpu.a(7);
    let usp = cpu.get_usp();
    Regs {
        d: std::array::from_fn(|n| cpu.d(n)),
        a: std::array::from_fn(|n| cpu.a(n)),
        ssp: if sr & 0x2000 != 0 { a7 } else { cpu.sp[4] },
        usp,
        sr: sr & SR_MASK,
        pc: cpu.pc,
    }
}

#[test]
fn m68k_runs_every_program_form_as_the_manual_says() {
    let mut failures = Vec::new();
    for (name, words) in FORMS {
        let insn = isa::decode(words).unwrap_or_else(|| panic!("{name}: does not decode"));
        assert_eq!(insn.form().to_string(), *name, "the table's name");
        let mut rng = Rng(name_seed(name));
        for trial in 0..TRIALS {
            let r = start(&mut rng, &insn);
            let rte_sr = (insn.op == Op::Rte).then(|| {
                [0x2700, 0x2000, 0x0000, 0x2300][rng.below(4) as usize] | rng.below(32) as u16
            });
            let seed = rng.next();
            let mut ours = bus(seed, words, rte_sr);
            let (cpu, cycles) = run_m68k(&r, &mut ours);
            let mut theirs = bus(seed, words, rte_sr);
            let mut reference = Cpu::new(r, &mut theirs);
            let want_cycles = reference.run(&insn);
            let want = reference.r;
            let got = regs_of(&cpu);
            let mut diffs = Vec::new();
            match cycles {
                Ok(c) if c == want_cycles => {}
                Ok(c) => diffs.push(format!("cycles {c}, the manual {want_cycles}")),
                Err(e) => diffs.push(format!("step: {e}")),
            }
            if got != want {
                diffs.push(format!(
                    "registers\n  m68k      {got:x?}\n  reference {want:x?}"
                ));
            }
            if ours.written != theirs.written {
                diffs.push(format!(
                    "writes\n  m68k      {:x?}\n  reference {:x?}",
                    ours.written, theirs.written
                ));
            }
            if !diffs.is_empty() {
                failures.push(format!(
                    "{name} (trial {trial}, start {r:x?}): {}",
                    diffs.join("; ")
                ));
                break;
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} forms differ:\n{}",
        failures.len(),
        FORMS.len(),
        failures.join("\n")
    );
}

/// The manual gives the divides' worst cases (table 8-4: `divu` 140,
/// `divs` 158, plus the effective address) and times the divide-by-zero
/// exception (table 8-14: 38); their results and flags are section 4's.
/// The manual also says the best case is within 10% of the worst; `m68k`
/// is not (`divu 0x7f6a46b9 / 0xffff`, no overflow, takes 92), and the
/// program has no divide, so that claim is not tested.
#[test]
fn m68k_divides_within_the_manual() {
    // divu.w D1,D0 and divs.w D1,D0.
    for (signed, word, max) in [(false, 0x80c1u16, 140u32), (true, 0x81c1, 158)] {
        let mut rng = Rng(word as u64);
        for trial in 0..4000 {
            let dividend = value(&mut rng);
            let divisor = if trial % 50 == 0 {
                0
            } else {
                value(&mut rng) & 0xffff
            };
            let sr = 0x2700 | rng.below(32) as u16;
            let r = Regs {
                d: [dividend, divisor, 0, 0, 0, 0, 0, 0],
                a: [0x00ff_8000; 7],
                ssp: SSP,
                usp: USP,
                sr,
                pc: CODE,
            };
            let mut b = bus(trial, &[word], None);
            let (cpu, cycles) = run_m68k(&r, &mut b);
            let cycles = cycles.unwrap();
            let what = format!(
                "{} {dividend:#x} / {divisor:#x}",
                if signed { "divs" } else { "divu" }
            );
            if divisor == 0 {
                assert_eq!(cycles, 38, "{what}: cycles");
                assert_eq!(cpu.pc, HANDLER, "{what}: the vector");
                continue;
            }
            assert!(
                cycles <= max,
                "{what}: {cycles} cycles, the manual's worst {max}"
            );
            let quotient_remainder = if signed {
                let (n, d) = (dividend as i32 as i64, divisor as u16 as i16 as i64);
                let q = n / d;
                (i16::try_from(q).is_ok()).then(|| (q as u32 & 0xffff, (n % d) as u32 & 0xffff))
            } else {
                let q = dividend / divisor;
                (q <= 0xffff).then(|| (q, dividend % divisor))
            };
            let flags = cpu.get_sr() & (N | Z | V | C);
            match quotient_remainder {
                Some((q, rem)) => {
                    assert_eq!(cpu.d(0), (rem << 16) | q, "{what}: the result");
                    let want = if q & 0x8000 != 0 { N } else { 0 } | if q == 0 { Z } else { 0 };
                    assert_eq!(flags, want, "{what}: flags");
                }
                None => {
                    assert_eq!(cpu.d(0), dividend, "{what}: overflow keeps the dividend");
                    assert!(
                        flags & V != 0 && flags & C == 0,
                        "{what}: overflow flags {flags:#x}"
                    );
                }
            }
        }
    }
}
