//! Pass 1 of the inputs subsystem: the vblank's button
//! latches, IN1 copy and coin debounce, the control outputs, the coinage
//! decode, the decimal count-up, and slot 7's task (the random state, the
//! coins, the service switch and the coin counters), against the engine.

mod routines;

use std::collections::BTreeSet;

use routines::{broken, check, covered, engine, How};
use sf_engine::seam::inputs as seam;
use sf_m68k_diff::{Entry, Rng, Routine, State, Translated, Translation};

const STATES: usize = 3_000;

/// Inside the vblank handler, whose `movem.l (A7)+` restores every
/// register but the stack pointers.
const IN_VBLANK: &[(&str, &str)] = &[
    ("D0", "the vblank restores it"),
    ("D1", "the vblank restores it"),
    ("A0", "the vblank restores it"),
    ("A1", "the vblank restores it"),
    ("CCR", "the vblank's rte restores it"),
];

const BUTTONS: &[(u32, u32)] = &[(0x3b05a, 0x3b0cc), (0x3b3ae, 0x3b51a)];
const IN1: &[(u32, u32)] = &[(0x3b10a, 0x3b12c)];

fn routine(
    name: &'static str,
    entry: Entry,
    dead: &'static [(&'static str, &'static str)],
) -> Routine<'static> {
    Routine { name, entry, dead }
}

/// The latches run for the scene (0xffc008) and the game mode (0xffc002):
/// mostly the values they test, else any. Each latch structure is as the
/// latches leave it: +0 0 (idle) or 0xff (held), +4 the strongest button,
/// 1 to 3, while held, else 0, and +3 its frame count, often at its end.
fn latches(s: &mut State, rng: &mut Rng) {
    routines::supervisor(s, rng);
    if rng.below(8) != 0 {
        s.set_byte(0xff_c008, [0x80, 0xc0, 1, 2][rng.below(4) as usize]);
    }
    if rng.below(8) != 0 {
        s.set_byte(0xff_c002, [1, 2, 4][rng.below(3) as usize]);
    }
    for latch in [0xff_8690, 0xff_8698, 0xff_86a0, 0xff_86a8] {
        let held = rng.below(3) != 0;
        s.set_byte(latch, if held { 0xff } else { 0 });
        s.set_byte(latch + 4, if held { 1 + rng.below(3) as u8 } else { 0 });
        if rng.below(3) == 0 {
            s.set_byte(latch + 3, 0xfe + rng.below(2) as u8);
        }
    }
    // Buttons up (high) more often than a random port has them.
    if rng.below(2) == 0 {
        s.inputs[0] |= rng.word();
        s.inputs[1] |= rng.word();
    }
}

fn buttons(t: &mut Translation) -> Translated {
    let inputs = t.inputs;
    let mut cycles = 0;
    let done = engine(t, How::Call, |bus, _| {
        let (exit, c) = seam::vblank_buttons(bus, inputs);
        cycles = c;
        exit
    });
    Translated {
        cycles: Some(cycles),
        ..done
    }
}

#[test]
fn the_button_latches_match_with_their_cycles() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &routine(
            "vblank_buttons",
            Entry::call(0x3b05a).within(BUTTONS),
            IN_VBLANK,
        ),
        &rom,
        0x33_01,
        2 * STATES,
        latches,
        buttons,
    );
    covered("the button latches", BUTTONS, &[], &ran);
}

#[test]
fn the_in1_copy_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &routine("latch_in1", Entry::call(0x3b10a).within(IN1), IN_VBLANK),
        &rom,
        0x33_02,
        STATES,
        |s, rng| {
            routines::supervisor(s, rng);
            if rng.below(4) == 0 {
                s.set_byte(0xff_8003, 0xff);
            }
        },
        |t| {
            let inputs = t.inputs;
            let mut high = 0;
            let done = engine(t, How::Call, |bus, r| {
                let (exit, h) = seam::latch_in1(bus, r, inputs);
                high = h;
                exit
            });
            t.outputs[5] = (t.outputs[5] & 0x00ff) | (high as u16) << 8;
            done
        },
    );
    covered("the IN1 copy", IN1, &[], &ran);
}

/// A1 is one of the four coin structures and D0.w the input's bit. The
/// press count is any byte, often at the ends the routine tests.
fn debounce(s: &mut State, rng: &mut Rng) {
    routines::supervisor(s, rng);
    s.regs.a[1] = 0xff_863a + 8 * rng.below(4) as u32;
    s.regs.d[0] = (s.regs.d[0] & 0xffff_0000) | 1 << rng.below(16);
    let count = [0, 1, 2, 0x63, 0x64, 0x65, 0x7f, 0x80, 0xff, rng.byte()];
    s.set_byte(s.regs.a[1], count[rng.below(10) as usize]);
}

#[test]
fn the_coin_debounce_matches_with_its_cycles() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &routine("coin_debounce", Entry::call(0x3b31a), IN_VBLANK),
        &rom,
        0x33_03,
        STATES,
        debounce,
        |t| {
            let inputs = t.inputs;
            let mut cycles = 0;
            let done = engine(t, How::Call, |bus, r| {
                let (exit, c) = seam::coin_debounce(bus, r, inputs);
                cycles = c;
                exit
            });
            Translated {
                cycles: Some(cycles),
                ..done
            }
        },
    );
    covered("the coin debounce", &[(0x3b31a, 0x3b362)], &[], &ran);
}

fn coinage(t: &mut Translation) -> Translated {
    let inputs = t.inputs;
    engine(t, How::Call, |bus, r| seam::decode_coinage(bus, r, inputs))
}

#[test]
fn the_coinage_decode_matches() {
    let Some(rom) = routines::rom() else { return };
    // The credits a coin gives, the low byte of each word, are few: the
    // coin slot's unsigned count of a negative one never runs in the game.
    assert!(rom[0x1456a..0x1457a]
        .chunks(2)
        .all(|w| (1..=9).contains(&w[1])));
    let ran = check(
        &routine("decode_coinage", Entry::call(0x3b2e4), &[]),
        &rom,
        0x33_04,
        STATES,
        routines::either_mode,
        coinage,
    );
    covered("the coinage decode", &[(0x3b2e4, 0x3b31a)], &[], &ran);
}

#[test]
fn the_control_outputs_and_the_latch_reset_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for (k, at) in [0x3b654, 0x3b664, 0x3b6a2, 0x3b6b4].into_iter().enumerate() {
        ran.extend(check(
            &routine("control output", Entry::call(at), &[]),
            &rom,
            0x33_10 + k as u64,
            STATES,
            routines::either_mode,
            |t| {
                let mut port = None;
                let done = engine(t, How::Call, |bus, r| {
                    let (exit, w) = seam::control(bus, r, at);
                    port = w;
                    exit
                });
                if let Some(w) = port {
                    t.outputs[1] = w;
                }
                done
            },
        ));
    }
    ran.extend(check(
        &routine("reset_button_latches", Entry::call(0x3b6c6), &[]),
        &rom,
        0x33_14,
        STATES,
        routines::either_mode,
        |t| engine(t, How::Call, seam::reset_button_latches),
    ));
    covered(
        "the control outputs and the latch reset",
        &[(0x3b654, 0x3b674), (0x3b6a2, 0x3b72a)],
        &[],
        &ran,
    );
}

/// A0 the end of a decimal number in work RAM, clear of the stack, often
/// with 9s at its low end. 0x3bb5c takes any bytes; `digits` makes the
/// number's eight all digits.
fn number(s: &mut State, rng: &mut Rng, digits: bool) {
    routines::either_mode(s, rng);
    let end = 0xff_b800 + rng.below(0x700) as u32;
    s.regs.a[0] = end;
    let nines = rng.below(6) as u32;
    for i in 1..=8 {
        if i <= nines {
            s.set_byte(end - i, 9);
        } else if digits {
            s.set_byte(end - i, rng.below(10) as u8);
        }
    }
    if !digits && rng.below(8) == 0 {
        s.set_byte(end - nines - 1, 0xff);
    }
    if digits {
        // Room for the carry out of the top.
        s.set_byte(end - 8, 0);
    }
}

#[test]
fn the_decimal_counts_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = check(
        &routine("decimal_up", Entry::call(0x3bb5c), &[]),
        &rom,
        0x33_20,
        STATES,
        |s, rng| number(s, rng, false),
        |t| engine(t, How::Call, seam::decimal_up),
    );
    ran.extend(check(
        &routine("decimal_up_times", Entry::call(0x3bb34), &[]),
        &rom,
        0x33_21,
        STATES,
        |s, rng| number(s, rng, true),
        |t| engine(t, How::Call, seam::decimal_up_times),
    ));
    covered(
        "the decimal counts",
        &[(0x3bb34, 0x3bb48), (0x3bb5c, 0x3bb74)],
        &[],
        &ran,
    );
}

/// Slot 7's task with the routines it calls: the sleeps and the trap
/// callers up to their traps, and the sound queue.
const TASK: &[(u32, u32)] = &[
    (0x4813e, 0x48274),
    (0x4827c, 0x4834e),
    (0x3b20a, 0x3b210),
    (0x3b230, 0x3b236),
    (0x3b24e, 0x3b254),
    (0x3b51a, 0x3b5aa),
    (0x3b654, 0x3b664),
    (0x3b6a2, 0x3b6b4),
    (0x3b802, 0x3b828),
    (0x3bb5c, 0x3bb74),
];

/// What the coins work on: the credits two decimal digits (0xff865c), often
/// about to reach 9; the sound queue's write index an even offset into its
/// ring; and each coin structure any bytes, often with a coin pending that
/// completes a credit. The coin control's enables are often off.
fn coins(s: &mut State, rng: &mut Rng) {
    let tens = if rng.below(4) == 0 { rng.below(10) } else { 0 };
    s.set_byte(0xff_865c, tens as u8);
    s.set_byte(0xff_865d, rng.below(10) as u8);
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    for slot in [0xff_863a, 0xff_8642, 0xff_864a, 0xff_8652] {
        match rng.below(4) {
            0 => s.set_byte(slot + 1, 0),
            1 => {}
            _ => {
                let needed = 1 + rng.below(4) as u8;
                s.set_byte(slot + 1, 1 + rng.below(3) as u8);
                s.set_byte(slot + 2, needed);
                s.set_byte(slot + 4, needed - 1);
                if rng.below(4) != 0 {
                    s.set_byte(slot + 3, rng.below(5) as u8);
                }
            }
        }
        if rng.below(2) == 0 {
            s.set_byte(slot + 6, 0);
        }
    }
    if rng.below(2) == 0 {
        let off = s.word(0xff_8684) & !0x01e0;
        s.set_word(0xff_8684, off);
    }
}

/// Slot 7's task as it stands at `at`: a task on its own stack, which
/// 0x4813e sets to 0xff8622. The attract mode (0xff8003 at 0) half the
/// time, a third of those with the credit digits all 0. The random state's
/// input byte (+2 of each player's structure) is in RAM, clear of the
/// stack, or in ROM. In a pulse, D1.w is its count, D2.w its mask, A1 its
/// coin structure, and its caller's return address is on the stack.
fn random_task(at: u32) -> impl FnMut(&mut State, &mut Rng) {
    move |s, rng| {
        routines::task(s, rng);
        s.regs.usp = 0xff_8622 - 2 * rng.below(4) as u32;
        coins(s, rng);
        if rng.below(2) == 0 {
            s.set_byte(0xff_8003, 0);
            if rng.below(3) == 0 {
                s.set_long(0xff_865a, 0);
            }
        }
        if rng.below(2) == 0 {
            s.set_byte(0xff_c002, 2);
        }
        for player in [0xff_86b0, 0xff_86da] {
            s.set_long(player + 2, 0xff_868e + rng.below(2) as u32);
        }
        if at == 0x48344 {
            let k = rng.below(4) as u32;
            s.regs.d[1] = (s.regs.d[1] & 0xffff_0000) | k;
            let mask = [0x0200, 0x0100, 0x0002, 0x0001][k as usize];
            s.regs.d[2] = (s.regs.d[2] & 0xffff_0000) | mask;
            s.regs.a[1] = 0xff_863a + 8 * (3 - k);
            s.regs.usp = 0xff_861e;
            s.set_long(0xff_861e, 0x4_8262);
        }
    }
}

fn task_entry(at: u32) -> (Entry, How) {
    if at == 0x48344 {
        (Entry::resume(at, 4).within(TASK), How::Resume(4))
    } else {
        (Entry::call(at).within(TASK), How::Call)
    }
}

fn task_translation(at: u32) -> impl FnMut(&mut Translation) -> Translated {
    move |t| {
        let inputs = t.inputs;
        engine(t, task_entry(at).1, |bus, r| {
            seam::random(bus, r, inputs, at)
        })
    }
}

#[test]
fn a_coin_slot_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &routine("coin_slot", Entry::call(0x4827c), &[]),
        &rom,
        0x33_30,
        2 * STATES,
        |s, rng| {
            routines::task(s, rng);
            coins(s, rng);
            s.regs.a[1] = 0xff_863a + 8 * rng.below(4) as u32;
        },
        |t| engine(t, How::Call, seam::coin_slot),
    );
    covered("a coin slot", &[(0x4827c, 0x48326)], &[], &ran);
}

#[test]
fn the_random_state_task_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    let entries = [
        0x4813e, 0x48270, 0x4819e, 0x481e8, 0x48212, 0x48238, 0x48248, 0x4824e, 0x48344,
    ];
    for (k, at) in entries.into_iter().enumerate() {
        ran.extend(check(
            &routine("the random-state task", task_entry(at).0, &[]),
            &rom,
            0x33_40 + k as u64,
            STATES,
            random_task(at),
            task_translation(at),
        ));
    }
    covered(
        "the random-state task",
        &[(0x4813e, 0x48274), (0x4827c, 0x4834e)],
        &[],
        &ran,
    );
}

/// `addi.b #$f,D0` at 0x48192 made `#$e`: the random state's last byte.
#[test]
fn a_broken_random_step_fails_on_the_state() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &routine("the random-state task", task_entry(0x4813e).0, &[]),
        &routines::patched(&rom, 0x48195, 0x0f, 0x0e),
        STATES,
        random_task(0x4813e),
        task_translation(0x4813e),
        "first difference: RAM 0xff8e51",
    );
}

/// `cmpi.w #$9,($65c,A5)` at 0x481be made `#$8`: the coins switched off a
/// credit early.
#[test]
fn a_broken_credit_limit_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &routine("the random-state task", task_entry(0x4819e).0, &[]),
        &routines::patched(&rom, 0x481c1, 0x09, 0x08),
        STATES,
        random_task(0x4819e),
        task_translation(0x4819e),
        "first difference:",
    );
}

/// `lsr.w #4,D0` at 0x3b3f4 made `lsr.w #5,D0`: a light button is read as
/// none and a medium one as light, and the shift takes 2 cycles more.
#[test]
fn a_broken_latch_shift_fails_on_its_cycles() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &routine(
            "vblank_buttons",
            Entry::call(0x3b05a).within(BUTTONS),
            IN_VBLANK,
        ),
        &routines::patched(&rom, 0x3b3f4, 0xe8, 0xea),
        STATES,
        latches,
        buttons,
        "first difference: cycles differ",
    );
}

/// `andi.w #$7,D0` at 0x3b2f6 made `#$3`: slot 1's coinage from two of its
/// three switches.
#[test]
fn a_broken_coinage_mask_fails_on_the_slot() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &routine("decode_coinage", Entry::call(0x3b2e4), &[]),
        &routines::patched(&rom, 0x3b2f9, 0x07, 0x03),
        STATES,
        routines::either_mode,
        coinage,
        "first difference: RAM 0xff863",
    );
}
