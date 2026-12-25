//! The music Z80 program in the differential harness: RAM, the
//! YM2151's status reads and the NMI. The chip write routine (0x00fc) and
//! the NMI handler (0x0066) match their translations over synthesized
//! states, the write routine on both of its busy-flag paths, and broken
//! copies fail with their first difference.

use std::path::Path;

use sf_audio::music::seam::Routine;
use sf_z80_diff::music::{self, Program};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const CODE_MAP: &str = include_str!("../../../tools/reference/coverage/code-audiocpu.txt");
const STATES: usize = 20_000;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).exists() {
        eprintln!("skipping: no ROM set in {ROMS}");
        return None;
    }
    Some(
        sf_romset::load(Path::new(ROMS))
            .expect("the ROM set loads")
            .audiocpu,
    )
}

fn check(
    routine: Routine,
    seed: u64,
    prepare: impl Fn(&mut Program),
) -> Result<music::Coverage, String> {
    let rom = rom().unwrap();
    music::check(routine, &rom, CODE_MAP, seed, STATES, prepare)
}

#[test]
fn the_chip_write_routine_on_both_busy_paths() {
    if rom().is_none() {
        return;
    }
    let cov = check(Routine::ChipWrite, 1, |_| {}).unwrap_or_else(|e| panic!("{e}"));
    // 0x0103 `jr nz,0x0100`: taken while the chip is busy, not taken once
    // it is free.
    assert!(
        cov.steps.contains(&(0x0103, 0x0100)),
        "no state found the chip busy"
    );
    assert!(
        cov.steps.contains(&(0x0103, 0x0105)),
        "no state found the chip free"
    );
}

#[test]
fn the_nmi_handler() {
    if rom().is_none() {
        return;
    }
    check(Routine::Nmi, 2, |_| {}).unwrap_or_else(|e| panic!("{e}"));
}

/// A broken copy must fail, and its first difference must be the one named.
fn fails(routine: Routine, patches: &[(u16, u8)], expect: &str) {
    if rom().is_none() {
        return;
    }
    let e = check(routine, 3, |p| {
        for &(a, v) in patches {
            p.patch(a, v);
        }
    })
    .expect_err("a broken copy must not match");
    assert!(e.contains(expect), "expected {expect:?}, got: {e}");
}

#[test]
fn an_nmi_storing_to_the_wrong_address_fails_on_ram() {
    // 0x006a `ld (0xc000),a` -> `ld (0xc001),a`.
    fails(Routine::Nmi, &[(0x006b, 0x01)], "RAM 0xc000 differs");
}

#[test]
fn a_write_routine_testing_the_wrong_busy_bit_fails_on_its_chip_accesses() {
    // 0x0101 `bit 7,a` -> `bit 6,a`: it waits on another bit.
    fails(
        Routine::ChipWrite,
        &[(0x0102, 0x77)],
        "chip or latch access",
    );
}

#[test]
fn a_write_routine_writing_the_wrong_data_fails_on_its_chip_write() {
    // 0x010a `ld a,d` -> `ld a,e`.
    fails(
        Routine::ChipWrite,
        &[(0x010a, 0x7b)],
        "chip or latch access",
    );
}

#[test]
fn a_slower_write_routine_fails_on_the_timing_of_its_writes() {
    // 0x0106 `dec c` (4 T-states) -> `dec bc` (6): BC is 0xe000 all the
    // same and the flags are set again by `inc c`, so only the time differs.
    fails(Routine::ChipWrite, &[(0x0106, 0x0b)], "Write { port: 0");
}

#[test]
fn a_write_routine_clobbering_a_register_fails() {
    // 0x0105 `pop af` -> `pop hl`: AF is not restored, HL is changed.
    fails(Routine::ChipWrite, &[(0x0105, 0xe1)], "differs");
}

// ---- the core and the command intake ----------------------------

#[test]
fn power_on() {
    if rom().is_none() {
        return;
    }
    let rom = rom().unwrap();
    music::check(Routine::Boot, &rom, CODE_MAP, 11, 300, |_| {}).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_idle_loop_and_the_interrupt_that_leaves_it() {
    let Some(rom) = rom() else { return };
    music::check_idle(&rom, CODE_MAP, 12, STATES, 200).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_interrupt_handler() {
    if rom().is_none() {
        return;
    }
    check(Routine::Interrupt, 13, |_| {}).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_saved_tune_popped() {
    if rom().is_none() {
        return;
    }
    check(Routine::PopSaved, 15, |_| {}).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_command_intake() {
    if rom().is_none() {
        return;
    }
    check(Routine::Commands, 14, |_| {}).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn power_on_muting_at_the_wrong_level_fails_on_its_chip_writes() {
    // 0x00a0 `ld d,0x7f` -> `ld d,0x7e`: every total level written is off.
    if rom().is_none() {
        return;
    }
    let rom = rom().unwrap();
    let e = music::check(Routine::Boot, &rom, CODE_MAP, 11, 50, |p| {
        p.patch(0x00a1, 0x7e)
    })
    .expect_err("a broken copy must not match");
    assert!(e.contains("chip or latch access"), "{e}");
}

#[test]
fn a_handler_testing_the_wrong_timer_flag_fails() {
    // 0x004e `bit 1,a` (timer B) -> `bit 2,a`.
    fails(Routine::Interrupt, &[(0x004f, 0x57)], "differs");
}

#[test]
fn an_intake_comparing_priorities_the_wrong_way_fails() {
    // 0x01d1 `jr c,0x01e5` -> `jr nc,0x01e5`: a lower-priority tune would
    // replace the current one (the negative-control fault of the sound tests).
    fails(Routine::Commands, &[(0x01d1, 0x30)], "differs");
}

#[test]
fn a_pop_skipping_a_byte_of_the_channels_fails_on_ram() {
    // 0x03a7 `ld a,(0xc012)` -> `ld a,(0xc013)`: the wrong header.
    fails(Routine::PopSaved, &[(0x03a8, 0x13)], "RAM 0xc011 differs");
}

// ---- the sound-effect players ------------------------------------

#[test]
fn the_sound_effect_players() {
    if rom().is_none() {
        return;
    }
    let cov = check(Routine::Effects, 21, |_| {}).unwrap_or_else(|e| panic!("{e}"));
    // Random streams often leave the program's data (an opcode past the
    // table, a pointer into the stack); the rest must be the larger part.
    let compared = STATES - cov.out_of_code.len() - cov.hangs;
    assert!(
        compared > STATES / 2,
        "only {compared} of {STATES} states compared in full"
    );
    // 0x0f56 `jr nz`: opcode 4 loops on, and ends its loop.
    assert!(cov.steps.contains(&(0x0f56, 0x0f5e)), "no loop went round");
    assert!(cov.steps.contains(&(0x0f56, 0x0f58)), "no loop ended");
}

#[test]
fn players_counting_down_the_wrong_way_fail_on_ram() {
    // 0x0ac3 `dec hl` (the slot's countdown) -> `inc hl`.
    fails(Routine::Effects, &[(0x0ac3, 0x23)], "RAM 0xc5");
}

#[test]
fn players_rotating_the_rl_bits_the_wrong_way_fail_on_the_chip() {
    // Opcode 2's first `rrca` (0x0e9f) -> `rlca`: register 0x20 + ch gets
    // other bits.
    fails(Routine::Effects, &[(0x0e9f, 0x07)], "differs");
}

#[test]
fn players_not_advancing_the_stream_fail() {
    // 0x0fa8 `inc hl` (the stream pointer) -> `nop`: the same byte again.
    fails(Routine::Effects, &[(0x0fa8, 0x00)], "differs");
}

// ---- the sequencer ------------------------------------------------

#[test]
fn the_sequencer() {
    if rom().is_none() {
        return;
    }
    let cov = check(Routine::Sequencer, 31, |_| {}).unwrap_or_else(|e| panic!("{e}"));
    let compared = STATES - cov.out_of_code.len() - cov.hangs;
    assert!(
        compared > STATES / 2,
        "only {compared} of {STATES} states compared in full"
    );
    // The quirks of opcode 0xa and of opcode 0xf nested, each run: the
    // end routines' `ret`s are 0x0411 (the saved tune popped) and 0x0423
    // (discarded).
    let after_end =
        |to: u16| cov.steps.contains(&(0x0411, to)) || cov.steps.contains(&(0x0423, to));
    assert!(cov.steps.contains(&(0x0033, 0x0000)), "no restart");
    assert!(
        after_end(0x0468),
        "no tie's end went on with the channel loop"
    );
    assert!(after_end(0x04fa), "no tie's end inside a tie");
    assert!(after_end(0x048c), "no tie's end inside double speed");
    println!(
        "{compared} compared, {} out of the program",
        cov.out_of_code.len()
    );
}

#[test]
fn the_routines_no_code_calls() {
    if rom().is_none() {
        return;
    }
    for (routine, seed) in [
        (Routine::Div8, 32),
        (Routine::Ratio8, 33),
        (Routine::MuteCh, 34),
    ] {
        let cov = check(routine, seed, |_| {}).unwrap_or_else(|e| panic!("{e}"));
        println!("{routine:?}: {} hang on both sides", cov.hangs);
    }
}

#[test]
fn a_sequencer_counting_up_fails_on_ram() {
    // 0x0496 `dec hl` (a channel's countdown) -> `inc hl`.
    fails(Routine::Sequencer, &[(0x0496, 0x23)], "RAM 0xc");
}

#[test]
fn a_tie_restoring_the_wrong_byte_fails_on_ram() {
    // 0x04fb `ld (ix+0x0c),a` (the tie count put back) -> `ld (ix+0x0d),a`.
    fails(Routine::Sequencer, &[(0x04fd, 0x0d)], "RAM 0xc");
}

#[test]
fn the_uncalled_routines_broken_fail() {
    // 0x0124 `sub b` -> `sub c`; 0x0147 `sub d` -> `sub e`; 0x0a0d `jp
    // 0x009d` -> `jp 0x00ae` (every channel keyed off instead).
    fails(Routine::Div8, &[(0x0124, 0x91)], "differs");
    fails(Routine::Ratio8, &[(0x0147, 0x93)], "differs");
    fails(Routine::MuteCh, &[(0x0a0e, 0xae)], "differs");
}
