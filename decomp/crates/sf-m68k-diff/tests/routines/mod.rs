//! What the routine checks share: the ROM, the code map, the engine's
//! register-level routines run on the translation's side, and the common
//! preconditions.

#![allow(dead_code)]

pub mod games;
pub mod steps;

use std::collections::BTreeSet;
use std::path::Path;

use sf_engine::fighter::Bus;
use sf_engine::seam;
use sf_m68k_diff::{self as diff, Exit, Rng, Routine, State, Translated, Translation, SENTINEL};

const ROMS: &str = "../../tools/reference/local/roms/sf";
pub const CODE_MAP: &str = include_str!("../../../../tools/reference/coverage/code-maincpu.txt");

pub fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).exists() {
        eprintln!("skipping: no ROM set in {ROMS}");
        return None;
    }
    Some(
        sf_romset::load(Path::new(ROMS))
            .expect("the ROM set loads")
            .assets
            .maincpu,
    )
}

/// How the harness entered the routine, made again on the translation's
/// side so that the routine's own pushes and pops find what the
/// original's do.
#[derive(Clone, Copy)]
pub enum How {
    Call,
    Handler,
    Resume(u32),
}

/// Run an engine routine as the translation: the harness's entry, then
/// the routine on the state's registers, its exit in the harness's terms.
pub fn engine<F>(t: &mut Translation, how: How, f: F) -> Translated
where
    F: FnOnce(&mut Bus, &mut seam::Regs) -> seam::Exit,
{
    let mut r = t.engine_regs();
    match how {
        How::Call => seam::call(t.bus, &mut r, SENTINEL),
        How::Handler => seam::handler(t.bus, &mut r, SENTINEL),
        How::Resume(depth) => seam::resume(t.bus, &mut r, depth, SENTINEL),
    }
    let exit = f(t.bus, &mut r);
    t.set_engine_regs(r);
    Translated {
        exit: Exit::of(exit),
        cycles: None,
    }
}

/// The base registers every routine of the program keeps: A5 the work
/// RAM, A6 the I/O ports, A4 the object RAM.
pub fn bases(s: &mut State) {
    s.regs.a[5] = 0xff_8000;
    s.regs.a[6] = 0xc0_0000;
    s.regs.a[4] = 0xff_e000;
}

/// A stack in the work RAM at 0xff9000..0xffb000, clear of the
/// scheduler's slots and fields, the sound queue and the game's settings
/// at 0xffc000.
pub fn stack(rng: &mut Rng) -> u32 {
    0xff_9000 + 2 * rng.below(0x1000) as u32
}

/// A task's state: user mode, interrupts open, its stack in work RAM.
pub fn task(s: &mut State, rng: &mut Rng) {
    bases(s);
    s.regs.sr &= 0x001f;
    s.regs.usp = stack(rng);
}

/// Either mode, the active stack in work RAM, the mask as it is.
pub fn either_mode(s: &mut State, rng: &mut Rng) {
    bases(s);
    let sp = stack(rng);
    if rng.below(2) == 0 {
        s.regs.sr |= 0x2000;
        s.regs.ssp = sp;
    } else {
        s.regs.sr &= !0x2000;
        s.regs.usp = sp;
    }
}

/// Supervisor mode, the supervisor stack in work RAM.
pub fn supervisor(s: &mut State, rng: &mut Rng) {
    bases(s);
    s.regs.sr |= 0x2000;
    s.regs.ssp = stack(rng);
}

/// Run `states` states of a routine.
pub fn check<P, F>(
    routine: &Routine,
    rom: &[u8],
    seed: u64,
    states: usize,
    prepare: P,
    translation: F,
) -> BTreeSet<u32>
where
    P: FnMut(&mut State, &mut Rng),
    F: FnMut(&mut Translation) -> Translated,
{
    diff::check(routine, rom, seed, states, prepare, translation).unwrap_or_else(|e| panic!("{e}"))
}

/// A check of a broken copy of the original: it must fail, with `expect`
/// in its report.
pub fn broken<P, F>(
    routine: &Routine,
    rom: &[u8],
    states: usize,
    prepare: P,
    translation: F,
    expect: &str,
) where
    P: FnMut(&mut State, &mut Rng),
    F: FnMut(&mut Translation) -> Translated,
{
    let err = diff::check(routine, rom, 0x5eed, states, prepare, translation)
        .expect_err("the broken copy must differ");
    println!("{err}");
    assert!(err.contains(expect), "{err}");
}

/// Every instruction of `ranges` ran, except those declared dead.
pub fn covered(name: &str, ranges: &[(u32, u32)], dead: &[(u32, &str)], ran: &BTreeSet<u32>) {
    let starts = diff::code_starts(CODE_MAP);
    diff::coverage(name, &starts, ranges, dead, ran).unwrap_or_else(|e| panic!("{e}"));
}

/// Patch `at` from `was` to `now` in a copy of the original.
pub fn patched(rom: &[u8], at: u32, was: u8, now: u8) -> Vec<u8> {
    let mut rom = rom.to_vec();
    assert_eq!(rom[at as usize], was, "the byte at {at:#07x}");
    rom[at as usize] = now;
    rom
}
