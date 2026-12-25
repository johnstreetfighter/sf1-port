//! The leaf routine: the sound queue (0x3b7c8..0x3b828), against
//! `fighter::Bus::queue_sound` and `queue_sound_unfiltered`. Its two
//! entries together run every instruction, and broken copies of the
//! original fail with their first difference.

use std::path::Path;

use sf_m68k_diff::{self as diff, Entry, Exit, Rng, Routine, State, Translated, Translation};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const CODE_MAP: &str = include_str!("../../../tools/reference/coverage/code-maincpu.txt");
const STATES: usize = 5_000;

/// The routine, entered at 0x3b7c8 (with the DIP-switch filters) and at
/// 0x3b802 (without).
const FILTERED: u32 = 0x3b7c8;
const UNFILTERED: u32 = 0x3b802;
const END: u32 = 0x3b828;

/// The work-RAM fields it uses, as the engine names them.
const MODE_DEMO: u32 = 0xff8003;
const SOUND_WRITE: u32 = 0xff8660;

/// The flags it leaves are `move.l (A7)+,D1`'s, of the restored D1; a
/// Rust call returns none, and a caller that branched on them would show
/// as a difference in its own check.
const DEAD: &[(&str, &str)] = &[("CCR", "the flags of the restored D1: no caller's")];

fn rom() -> Option<Vec<u8>> {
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

/// The invariants the program keeps when it queues a sound: A5 is the
/// work RAM's base and A6 the I/O base; the write index is an even offset
/// into the 16-word ring; the stack is in work RAM, clear of the queue;
/// the caller runs in either mode. The command is a word, often in or near
/// the range the attract-music filter drops (0x28..=0x3e), and the demo
/// flag is often 0.
fn prepare(s: &mut State, rng: &mut Rng) {
    s.regs.a[5] = 0xff_8000;
    s.regs.a[6] = 0xc0_0000;
    s.set_word(SOUND_WRITE, 2 * rng.below(16) as u16);
    let sp = 0xff_9000 + 2 * rng.below(0x2000) as u32;
    if rng.below(2) == 0 {
        s.regs.ssp = sp;
        s.regs.sr |= 0x2000;
    } else {
        s.regs.usp = sp;
        s.regs.sr &= !0x2000;
    }
    if rng.below(2) == 0 {
        let cmd = 0x20 + rng.below(0x28) as u32;
        s.regs.d[0] = (s.regs.d[0] & 0xffff_0000) | cmd;
    }
    if rng.below(2) == 0 {
        s.set_byte(MODE_DEMO, 0);
    }
}

fn routine(at: u32) -> Routine<'static> {
    Routine {
        name: if at == FILTERED {
            "queue_sound"
        } else {
            "queue_sound_unfiltered"
        },
        entry: Entry::call(at),
        dead: DEAD,
    }
}

fn translation(at: u32) -> impl FnMut(&mut Translation) -> Translated {
    move |t| {
        let cmd = t.regs.d[0] as u16;
        if at == FILTERED {
            t.bus.queue_sound(cmd);
        } else {
            t.bus.queue_sound_unfiltered(cmd);
        }
        Translated {
            exit: Exit::Return,
            cycles: None,
        }
    }
}

fn check(rom: &[u8], at: u32, seed: u64) -> Result<std::collections::BTreeSet<u32>, String> {
    diff::check(&routine(at), rom, seed, STATES, prepare, translation(at))
}

#[test]
fn the_sound_queue_matches_its_translation() {
    let Some(rom) = rom() else { return };
    let mut ran = check(&rom, FILTERED, 0x50_0d).unwrap_or_else(|e| panic!("{e}"));
    ran.extend(check(&rom, UNFILTERED, 0x50_0e).unwrap_or_else(|e| panic!("{e}")));
    let starts = diff::code_starts(CODE_MAP);
    diff::coverage("the sound queue", &starts, &[(FILTERED, END)], &[], &ran)
        .unwrap_or_else(|e| panic!("{e}"));
}

/// Patch `at` from `was` to `now` in the original, and check the first
/// difference.
fn broken(entry: u32, at: u32, was: u8, now: u8, expect: &str) {
    let Some(mut rom) = rom() else { return };
    assert_eq!(rom[at as usize], was, "the byte at {at:#07x}");
    rom[at as usize] = now;
    let err = check(&rom, entry, 0x5eed).expect_err("the broken copy must differ");
    println!("{err}");
    assert!(
        err.contains(&format!("first difference: {expect}")),
        "{err}"
    );
}

/// `cmpi.w #$20,D1` at 0x3b814 made `cmpi.w #$1e,D1`: the ring wraps a
/// slot early, and the write index is the first byte to differ.
#[test]
fn a_broken_wrap_fails_on_the_write_index() {
    broken(UNFILTERED, 0x3b817, 0x20, 0x1e, "RAM 0xff8661 differs");
}

/// `andi.w #$200,D1` at 0x3b7d0 made `andi.w #$400,D1`: the attract-music
/// filter reads the wrong DIP switch, and a command is queued or dropped
/// against the translation.
#[test]
fn a_broken_filter_fails_on_the_write_index() {
    broken(FILTERED, 0x3b7d2, 0x02, 0x04, "RAM 0xff8661 differs");
}

/// `move.l (A7)+,D1` at 0x3b824 made `move.l (A7)+,D2`: the saved D1 is
/// restored into D2.
#[test]
fn a_broken_restore_fails_on_its_register() {
    broken(UNFILTERED, 0x3b824, 0x22, 0x24, "D1 differs");
}
