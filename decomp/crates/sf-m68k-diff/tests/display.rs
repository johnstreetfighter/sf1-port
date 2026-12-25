//! Pass 1 of the display: the screen events, the text blocks
//! and digits, the decimal arithmetic, the palette load, the scroll and
//! layer registers, the effects and the camera.
//!
//! The screen events are slot 2's task, followed a step at a time through
//! each event ([`steps`]); the rest are routines, called.

mod routines;

use std::collections::BTreeSet;

use routines::{broken, check, covered, engine, steps, How};
use sf_engine::fighter::Bus;
use sf_engine::seam::display::{self as seam, Typing};
use sf_engine::seam::places::{self, CPU_PLAYER};
use sf_engine::seam::{Exit as Left, Regs};
use sf_m68k_diff::{self as diff, Entry, Exit, Rng, Routine, State, Translated, DATA};

const STATES: usize = 2_000;
const PLAYERS: [u32; 3] = [0xff_86b0, 0xff_86da, CPU_PLAYER];
const FLAGS: &[(&str, &str)] = &[("CCR", "no caller tests the flags")];

fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

fn low(register: &mut u32, value: u16) {
    *register = (*register & 0xffff_0000) | value as u32;
}

fn digits(s: &mut State, rng: &mut Rng, from: u32, count: u32) {
    let zeros = rng.below(count as u64 + 1) as u32;
    for i in 0..count {
        let digit = if i < zeros { 0 } else { rng.below(10) as u8 };
        s.set_byte(from + i, digit);
    }
}

/// A call checked over `STATES` states, its preconditions on top of a
/// random state in either mode.
fn call(
    rom: &[u8],
    at: u32,
    dead: &[(&str, &str)],
    mut prepare: impl FnMut(&mut State, &mut Rng),
    mut translation: impl FnMut(&mut Bus, &mut Regs) -> Left,
) -> BTreeSet<u32> {
    let name = format!("{at:#x}");
    let routine = Routine {
        name: &name,
        entry: Entry::call(at),
        dead,
    };
    check(
        &routine,
        rom,
        0x37_0000_0000 + at as u64,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            prepare(s, rng);
        },
        |t| engine(t, How::Call, &mut translation),
    )
}

// ---- the screen events ---------------------------------------------------

/// What the screen events read, as the program keeps it.
fn events(s: &mut State, rng: &mut Rng, event: u8) {
    s.set_byte(0xff_8003, pick(rng, &[0, 0xff]));
    let mode = pick(rng, &[1, 2, 4]);
    s.set_byte(0xff_c002, mode);
    s.set_byte(0xff_c003, rng.below(5) as u8);
    s.set_byte(0xff_c004, rng.below(2) as u8);
    s.set_byte(0xff_c006, rng.below(4) as u8);
    // Who has won the match (1 or 2 in a versus game), and the round.
    let who = match mode {
        1 => 1 + rng.below(2),
        // The CPU is 4.
        2 => pick(rng, &[0, 1, 4]),
        _ => pick(rng, &[0, 2, 4]),
    };
    s.set_byte(0xff_c009, who as u8);
    s.set_byte(0xff_c00a, rng.below(5) as u8);
    s.set_byte(0xff_c00b, pick(rng, &[0, 0, 0xff]));
    let scene = pick(rng, &[0x80, s.byte(0xff_c008)]) | 0x20;
    s.set_byte(0xff_c008, scene);
    if event == 5 && rng.below(2) == 0 {
        s.set_byte(0xff_c008, 0xa0);
    }
    s.set_byte(0xff_8e36, event);
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    s.set_word(0xff_868c, pick(rng, &[0, 0x21]));
    let winner = pick(
        rng,
        match mode {
            1 => &[0xff_86b0, 0xff_86da],
            2 => &[0xff_86b0, CPU_PLAYER],
            _ => &[0xff_86da, CPU_PLAYER],
        },
    );
    s.set_long(0xff_8e38, winner);
    for (player, fighter) in PLAYERS.into_iter().zip([0x400, 0xa00, 0xa00]) {
        s.set_word(player + 0x0e, 0xe00 - fighter);
        s.set_word(player + 0x10, fighter);
        digits(s, rng, player + 0x22, 8);
        s.set_word(player + 0x20, 2 * rng.below(0x700) as u16);
        // A health of at most 96 points.
        s.set_byte(player + 6, rng.below(4) as u8);
        s.set_byte(player + 7, rng.below(24) as u8);
    }
    s.set_long(0xff_e438, winner);
    s.set_long(0xff_ea38, winner);
    digits(s, rng, 0xff_c012, 8);
    // TIME, the bonus.
    digits(s, rng, 0xff_8e3c, 3);
    digits(s, rng, 0xff_8e44, 5);
    if rng.below(2) == 0 {
        s.set_byte(0xff_8e3c, 0);
    }
    for slot in (0xff_e100..0xff_e400).step_by(0x40) {
        s.set_byte(slot + 8, 0);
        s.set_long(slot + 0x20, 0xff_86b0);
        s.set_long(slot + 0x24, 0xff_86da);
    }
}

/// Events 2 to 11, each followed from the poll that takes it to the poll
/// after it.
#[test]
fn every_screen_event_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = follow_events(&rom, 24).unwrap_or_else(|e| panic!("{e}"));
    covered("the screen events", SCREENS, &[], &ran);
}

const SCREENS: &[(u32, u32)] = &[(0x3f7b0, 0x402f8)];

fn follow_events(rom: &[u8], runs: usize) -> Result<BTreeSet<u32>, String> {
    let mut ran = BTreeSet::new();
    for event in 2..=11 {
        let mut rng = Rng::new(0x37_1000 + event as u64);
        // The poll with nothing asked, and the task entered new.
        let mut s = State::random(&mut rng);
        events(&mut s, &mut rng, event);
        ran.extend(
            steps::compare_entered(rom, &s, &mut rng, 2, 0x3f7b0)
                .map_err(|e| format!("event {event} entered: {e}"))?,
        );
        s.set_byte(0xff_c008, s.byte(0xff_c008) & !0x20);
        ran.extend(
            steps::compare(rom, &s, &mut rng, 2, places::screens(), None)
                .map_err(|e| format!("no event: {e}"))?,
        );
        // The screens that hang on the stage and the winner are short.
        let runs = if matches!(event, 2..=4 | 11) {
            8 * runs
        } else {
            runs
        };
        for run in 0..runs {
            let mut s = State::random(&mut rng);
            events(&mut s, &mut rng, event);
            let mut at = places::screens();
            for step in 0.. {
                assert!(step < 2_000, "event {event} run {run} does not end");
                let (done, next) = steps::follow(rom, &mut s, &mut rng, 2, at)
                    .map_err(|e| format!("event {event} run {run} step {step} {at:x?}: {e}"))?;
                ran.extend(done);
                if next.waits_for_event() {
                    break;
                }
                at = next;
                // Another event asked for during the slow motion.
                if event == 9 && rng.below(4) == 0 {
                    s.set_byte(0xff_8e36, 7);
                }
                s.inputs = State::random(&mut rng).inputs;
            }
        }
    }
    Ok(ran)
}

/// `addi.w #$80,D2` at 0x3fca8 made `#$82`: the wipe's column leans.
#[test]
fn a_broken_wipe_fails_on_the_text_layer() {
    let Some(rom) = routines::rom() else { return };
    let rom = routines::patched(&rom, 0x3fcab, 0x80, 0x82);
    let e = follow_events(&rom, 1).expect_err("the broken copy must differ");
    println!("{e}");
    assert!(e.contains("event 6") && e.contains("text layer"), "{e}");
}

// ---- text ----------------------------------------------------------------

/// A made-up text block at A0: up to 4 rows of 8 cells, some of them runs of
/// blanks, `size` cells across and down each.
fn block(s: &mut State, rng: &mut Rng, size: u32) -> u32 {
    let at = DATA + 2 * rng.below(0x100) as u32;
    let (rows, cols) = (1 + rng.below(4) as u32, 1 + rng.below(8) as u32);
    let room = 0x800 - 0x40 * size * rows;
    s.set_word(at, 2 * rng.below(room as u64) as u16);
    s.set_byte(at + 2, rows as u8);
    s.set_byte(at + 3, cols as u8);
    s.set_word(at + 4, rng.word() & 0xf000);
    let mut left = rows * cols;
    let mut to = at + 6;
    while left != 0 {
        if rng.below(4) == 0 {
            // A run over the row's end is common.
            let run = 1 + rng.below(left as u64) as u32;
            s.set_word(to, 0xffff);
            s.set_word(to + 2, run as u16);
            to += 4;
            left -= run;
        } else {
            s.set_word(to, rng.word() & 0x0fff);
            to += 2;
            left -= 1;
        }
    }
    s.regs.a[0] = at;
    at
}

const TEXT: &[(u32, u32)] = &[(0x3bb98, 0x3bdce)];

#[test]
fn the_text_blocks_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for at in [0x3bb98, 0x3bba0, 0x3bc36, 0x3bc3e, 0x3bd00, 0x3bd3e] {
        let size = if matches!(at, 0x3bc36 | 0x3bc3e | 0x3bd3e) {
            2
        } else {
            1
        };
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |s, rng| {
                block(s, rng, size);
                if matches!(at, 0x3bb98 | 0x3bc36) {
                    low(&mut s.regs.d[4], 0);
                }
            },
            |bus, r| seam::block(bus, r, at),
        ));
    }
    for at in [0x3bd96, 0x3bdb0] {
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |_, _| {},
            |bus, r| seam::blank(bus, r, at),
        ));
    }
    let mut rng = Rng::new(0x37_2000);
    for at in [0x3bb98, 0x3bc36] {
        for n in 0..300 {
            ran.extend(typed(&rom, &mut rng, at).unwrap_or_else(|e| panic!("{at:#x} {n}: {e}")));
        }
    }
    covered("the text blocks", TEXT, &[], &ran);
}

/// The registers a sleep saves (0x3b20a), its two returns; then the
/// typewriter's cell, row and caller's registers.
const TYPING_DEPTH: u32 = 60 + 8 + 4 + 8 + 28;

/// A block typed at `at`, both sides run from each sleep to the next.
fn typed(rom: &[u8], rng: &mut Rng, at: u32) -> Result<BTreeSet<u32>, String> {
    let mut s = State::random(rng);
    routines::task(&mut s, rng);
    let text = block(&mut s, rng, if at == 0x3bc36 { 2 } else { 1 });
    let delay = 1 + rng.below(0xff) as u8;
    low(&mut s.regs.d[4], delay as u16);
    s.set_word(0xff_868c, pick(rng, &[0, 0x21]));
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    s.through_the_types();
    let saved = s.regs;
    let mut typing = None;
    let mut entry = Entry::call(at);
    let mut ran = BTreeSet::new();
    loop {
        let original = diff::run_original(rom, &s, entry, 100_000)?;
        ran.extend(&original.ran);
        let mut slept = None;
        let translated = diff::run_translation(rom, &s, |t| {
            let typing = typing.get_or_insert_with(|| Typing::new(t.bus, at, text, delay));
            slept = typing.run(t.bus);
            Translated {
                exit: match slept {
                    Some(_) => Exit::Trap { n: 2, at: 0x3b252 },
                    None => Exit::Return,
                },
                cycles: None,
            }
        })?;
        const WHY: &str = "the typewriter's own, compared when it returns";
        let dead: Vec<(&str, &str)> = original.state.regs.named().map(|(n, _)| (n, WHY)).into();
        let routine = Routine {
            name: "typed",
            entry,
            dead: &dead,
        };
        if let Some(d) = diff::first_difference(&routine, &original, &translated) {
            return Err(d);
        }
        let regs = original.state.regs;
        match slept {
            Some(frames) if regs.d[0] as u8 == frames => {}
            Some(frames) => return Err(format!("{frames} frames, not {:#x}", regs.d[0])),
            None => {
                let kept = (regs.d, regs.a, regs.usp) == (saved.d, saved.a, saved.usp);
                return kept.then_some(ran).ok_or("a register is not kept".into());
            }
        }
        s = original.state;
        entry = Entry::resume(0x3b254, TYPING_DEPTH);
    }
}

#[test]
fn the_digits_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    let entries = [
        0x3bdce, 0x3bdda, 0x3bde6, 0x3bdf2, 0x3be1e, 0x3be26, 0x3be42, 0x3be5e, 0x3be66, 0x3be6a,
        0x3be8a, 0x3bea8, 0x3beb4, 0x422ec, 0x42302, 0x42318,
    ];
    for at in entries {
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |s, rng| {
                // A fighter's name is in the ROM, a number in the RAM.
                let name = matches!(at, 0x3be1e | 0x3be26);
                let base = if name { DATA } else { 0xff_b800 };
                let from = base + rng.below(0x100) as u32;
                s.regs.a[0] = from;
                s.regs.a[1] = 0x80_0000 + 2 * rng.below(0x700) as u32;
                low(&mut s.regs.d[1], rng.below(8) as u16);
                digits(s, rng, from, 8);
                digits(s, rng, 0xff_865b, 3);
                digits(s, rng, 0xff_8e3c, 3);
                digits(s, rng, 0xff_8e40, 4);
                for player in PLAYERS {
                    s.set_word(player + 0x20, 2 * rng.below(0x700) as u16);
                }
                if at == 0x3be6a {
                    s.regs.a[0] = pick(rng, &PLAYERS);
                }
            },
            |bus, r| seam::digits(bus, r, at),
        ));
    }
    for at in [0x3bfe4, 0x3bffc, 0x3c014] {
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |s, rng| {
                s.regs.a[0] = 0x80_0000 + 2 * rng.below(0x700) as u32;
                low(&mut s.regs.d[1], rng.word() & 0xf000);
            },
            |bus, r| seam::hex(bus, r, at),
        ));
    }
    covered(
        "the digits",
        &[(0x3bdce, 0x3bed2), (0x3bfe4, 0x3c034), (0x422ec, 0x42332)],
        &[],
        &ran,
    );
}

#[test]
fn the_markers_and_bars_match() {
    let Some(rom) = routines::rom() else { return };
    const WHY: &str = "its callers load it before they read it";
    let mut ran = call(
        &rom,
        0x3bed2,
        &[
            ("D0", WHY),
            ("D1", WHY),
            ("D2", WHY),
            ("D3", WHY),
            ("A1", WHY),
            ("CCR", WHY),
        ],
        |s, rng| {
            let player = pick(rng, &PLAYERS);
            s.regs.a[0] = player;
            s.set_byte(player + 8, rng.below(4) as u8);
            s.set_word(player + 0xc, 2 * rng.below(0x700) as u16);
        },
        seam::round_markers,
    );
    ran.extend(call(
        &rom,
        0x3bf22,
        &[("D0", WHY), ("D2", WHY), ("A0", WHY), ("CCR", WHY)],
        |_, _| {},
        seam::health_bars,
    ));
    ran.extend(call(&rom, 0x422ba, &[], |_, _| {}, seam::blank_screen));
    covered(
        "the markers and bars",
        &[(0x3bed2, 0x3bf5a), (0x422ba, 0x422d0)],
        &[],
        &ran,
    );
}

// ---- numbers -------------------------------------------------------------

/// Two decimal numbers in RAM, before A0 and before A1.
fn two_numbers(s: &mut State, rng: &mut Rng) {
    let a = 0xff_b820 + rng.below(0x40) as u32;
    let b = 0xff_b8a0 + rng.below(0x40) as u32;
    for end in [a, b] {
        for i in 1..=16 {
            // 9s carry on.
            let digit = pick(rng, &[9, 0, s.byte(end - i) % 10]);
            s.set_byte(end - i, digit);
        }
    }
    s.regs.a[0] = a;
    s.regs.a[1] = b;
}

#[test]
fn the_decimal_arithmetic_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for at in [0x3ba0e, 0x3ba12] {
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |s, rng| {
                two_numbers(s, rng);
                low(&mut s.regs.d[0], rng.below(8) as u16);
            },
            |bus, r| seam::decimal_add(bus, r, at),
        ));
    }
    ran.extend(call(
        &rom,
        0x3ba4a,
        &[],
        |s, rng| {
            two_numbers(s, rng);
        },
        seam::decimal_sub,
    ));
    for at in [0x3bac2, 0x3baca, 0x3bad2, 0x3bada] {
        let name = format!("{at:#x}");
        ran.extend(check(
            &Routine {
                name: &name,
                entry: Entry::call(at).within(&[(0x3bac2, 0x3baf6)]),
                dead: FLAGS,
            },
            &rom,
            at as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                let from = 0xff_b800 + rng.below(0x100) as u32;
                s.regs.a[0] = from;
                for i in 0..rng.below(17) as u32 {
                    s.set_byte(from + i, 0);
                }
            },
            |t| engine(t, How::Call, |bus, r| seam::all_zero(bus, r, at)),
        ));
    }
    ran.extend(call(
        &rom,
        0x3bf5a,
        FLAGS,
        |s, rng| {
            let end = 0xff_b820 + rng.below(0x40) as u32;
            s.regs.a[0] = end;
            for i in 1..=8 {
                s.set_byte(end - i, 0);
            }
            let value = pick(rng, &[0, 0x10, 0x100, 0x1000, rng_word(s), 0x60]);
            low(&mut s.regs.d[0], value);
        },
        seam::to_decimal,
    ));
    // The score's sum, which the hits call: the CPU has one too.
    let score = call(
        &rom,
        0x3b9f0,
        FLAGS,
        |s, rng| {
            let fighter = pick(rng, &[0x400, 0xa00]);
            let player = pick(rng, &PLAYERS);
            low(&mut s.regs.d[1], fighter);
            low(&mut s.regs.d[0], 7 * rng.below(16) as u16);
            s.set_long(0xff_e038 + fighter as u32, player);
            digits(s, rng, player + 0x22, 7);
            s.set_byte(0xff_8003, pick(rng, &[0, 0xff]));
        },
        seam::add_score,
    );
    assert!(score.contains(&0x3b9f0));
    covered(
        "the decimal arithmetic",
        &[(0x3ba0e, 0x3ba84), (0x3bac2, 0x3baf6), (0x3bf5a, 0x3bfbc)],
        &[],
        &ran,
    );
}

fn rng_word(s: &State) -> u16 {
    s.regs.d[0] as u16
}

/// `subi.b #$a,D1` at 0x3ba36 made `#$9`: a carried digit is one too high.
#[test]
fn a_broken_carry_fails_on_the_sum() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &Routine {
            name: "decimal_add",
            entry: Entry::call(0x3ba0e),
            dead: FLAGS,
        },
        &routines::patched(&rom, 0x3ba39, 0x0a, 0x09),
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            two_numbers(s, rng);
        },
        |t| engine(t, How::Call, |bus, r| seam::decimal_add(bus, r, 0x3ba0e)),
        "RAM 0xffb8",
    );
}

#[test]
fn the_byte_clears_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for at in (0x3b96c..0x3b9b4).step_by(8) {
        ran.extend(call(
            &rom,
            at,
            &[],
            |s, rng| s.regs.a[0] = 0xff_b800 + rng.below(0x100) as u32,
            |bus, r| seam::clear_bytes(bus, r, at),
        ));
    }
    covered("the byte clears", &[(0x3b96c, 0x3b9bc)], &[], &ran);
}

// ---- the palettes, the layers and the scroll -----------------------------

#[test]
fn the_palette_load_and_the_layers_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    let source = |s: &mut State, rng: &mut Rng| {
        s.regs.a[0] = 0x1_a000 + 2 * rng.below(0x1000) as u32;
        low(&mut s.regs.d[1], pick(rng, &[0, 0x200, 0x400, 0x600]));
        s.regs.a[1] = 0xb0_0000;
    };
    for at in [0x3b5f8, 0x3b61c] {
        ran.extend(call(&rom, at, &[], source, seam::load_palette));
    }
    // Its sleep over, and then its pulse.
    for (at, depth) in [(0x3b634, 8), (0x3b612, 0)] {
        ran.extend(check(
            &Routine {
                name: "the palette load, woken",
                entry: Entry::resume(at, depth),
                dead: &[],
            },
            &rom,
            at as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                source(s, rng);
                let sp = s.regs.sp();
                s.set_long(sp, s.regs.d[1]);
                s.set_long(sp + 4, s.regs.a[0]);
                s.outputs[5] = (s.outputs[5] & 0xff00) | s.byte(0xff_8682) as u16;
            },
            |t| {
                let inputs = t.inputs;
                engine(t, How::Resume(depth), |bus, r| match at {
                    0x3b634 => seam::palette_loaded(bus, r, inputs),
                    _ => seam::load_palette_again(bus, r),
                })
            },
        ));
    }
    for (at, on) in [(0x3b644, true), (0x3b690, false)] {
        ran.extend(call(
            &rom,
            at,
            &[],
            |_, _| {},
            |bus, r| seam::layers(bus, r, on),
        ));
    }
    for (at, foreground) in [(0x3b674, true), (0x3b682, false)] {
        ran.extend(call(
            &rom,
            at,
            &[],
            |_, _| {},
            |bus, r| seam::scroll(bus, r, foreground),
        ));
    }
    covered(
        "the palette load and the layers",
        &[(0x3b5f8, 0x3b654), (0x3b674, 0x3b6a2)],
        &[],
        &ran,
    );
}

/// The country, the stage and its fight, in their ranges.
fn stage(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_c003, rng.below(5) as u8);
    s.set_byte(0xff_c004, rng.below(2) as u8);
    s.set_byte(0xff_c006, rng.below(4) as u8);
}

#[test]
fn the_stage_and_its_palettes_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = call(&rom, 0x437d8, &[], stage, seam::stage_reset);
    for (at, country) in [(0x436b8, true), (0x43748, false)] {
        ran.extend(call(&rom, at, &[], stage, |bus, r| {
            seam::request_palette(bus, r, country)
        }));
        let woken = if country { 0x436e6 } else { 0x43776 };
        ran.extend(resumed(&rom, woken, |_, _| {}, seam::end));
    }
    ran.extend(call(
        &rom,
        0x438ea,
        &[],
        |s, rng| {
            s.set_byte(0xff_c010, pick(rng, &[0, 1, 3, 4, 4, 4, 0x7f, 0xff]));
            let at = pick(rng, &[0x1ff, 0x200, 0x201, rng_word(s)]);
            s.set_word(0xff_c00e, at);
        },
        seam::drift,
    ));
    // An event asked for, and the wait for its end.
    ran.extend(call(
        &rom,
        0x422d0,
        &[],
        // None, and the events there are: 2 to 11.
        |s, rng| {
            low(
                &mut s.regs.d[0],
                pick(rng, &[0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            )
        },
        |bus, r| seam::event(bus, r, true),
    ));
    ran.extend(resumed(
        &rom,
        0x422e0,
        |_, _| {},
        |bus, r| seam::event(bus, r, false),
    ));
    covered(
        "the stage and its palettes",
        &[
            (0x422d0, 0x422ec),
            (0x436b8, 0x436e8),
            (0x43748, 0x43778),
            (0x437d8, 0x4384a),
            (0x438ea, 0x4392c),
        ],
        &[],
        &ran,
    );
}

/// A routine from where its sleep returns, nothing of its own pushed.
fn resumed(
    rom: &[u8],
    at: u32,
    mut prepare: impl FnMut(&mut State, &mut Rng),
    mut translation: impl FnMut(&mut Bus, &mut Regs) -> Left,
) -> BTreeSet<u32> {
    let name = format!("{at:#x}, woken");
    check(
        &Routine {
            name: &name,
            entry: Entry::resume(at, 0),
            dead: &[],
        },
        rom,
        at as u64,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            prepare(s, rng);
        },
        |t| engine(t, How::Resume(0), &mut translation),
    )
}

// ---- the effects ---------------------------------------------------------

const EFFECTS: std::ops::Range<u32> = 0xff_e100..0xff_e400;

fn effect_slots() -> impl Iterator<Item = u32> {
    EFFECTS.step_by(0x40)
}

/// The effects' slots as the program keeps them: some free, their owners
/// players, their collisions off, on the screen or about its edges.
fn effects(s: &mut State, rng: &mut Rng) {
    let free = rng.below(3);
    for slot in effect_slots() {
        let state = match free {
            0 => 0,
            1 => pick(rng, &[1, 2, 0xff]),
            _ => pick(rng, &[0, 1, 2]),
        };
        s.set_byte(slot + 8, state);
        s.set_byte(slot + 0xe, 0);
        s.set_long(slot + 0x20, pick(rng, &PLAYERS));
        s.set_long(slot + 0x24, pick(rng, &PLAYERS));
        let y = pick(rng, &[0, 8, 0x10, 0xd8, 0xe0, 0xe8, rng_byte(s, slot)]);
        s.set_word(slot + 4, y + rng.below(3) as u16);
        let x = pick(rng, &[0x50, 0x58, 0x60, 0x190, 0x198, 0x1a0, 0x100]);
        s.set_word(slot + 6, x + rng.below(3) as u16);
    }
    for player in PLAYERS {
        s.set_word(player + 0xe, 0xa00);
        s.set_word(player + 0x10, 0x400);
    }
    // The two fighters are of two players, each the other's opponent.
    let first = rng.below(3) as usize;
    let of = [first, (first + 1 + rng.below(2) as usize) % 3].map(|k| PLAYERS[k]);
    for (object, [own, other]) in [(0xff_e400, of), (0xff_ea00, [of[1], of[0]])] {
        s.set_long(object + 0x38, own);
        s.set_long(object + 0x3c, other);
    }
}

fn rng_byte(s: &State, at: u32) -> u16 {
    s.byte(at) as u16
}

/// A made-up stream for every live effect: frames, a jump, its end, and the
/// travel map's four calls.
fn streams(s: &mut State, rng: &mut Rng) {
    for (k, slot) in effect_slots().enumerate() {
        let stream = DATA + 0x80 * k as u32;
        s.set_long(slot + 0x10, stream);
        s.set_byte(slot + 9, pick(rng, &[0, 0, 0, 1, 7]));
        s.set_byte(slot + 0xf, pick(rng, &[0, 0x21]));
        s.set_byte(slot + 0x28, rng.below(3) as u8);
        // Where the loop goes back to: a frame of its own.
        s.set_long(slot + 0x2a, stream + 0x60);
        s.set_byte(stream + 0x60, 1 + rng.below(0x40) as u8);
        let mut at = stream;
        for _ in 0..rng.below(4) {
            // Calls that go on at the next entry, by the effect's own
            // place in its stream.
            s.set_word(at, 0xff00 | rng.below(0x40) as u16);
            s.set_long(at + 2, pick(rng, &[0x4_32e0, 0x4_3306, 0x4_331a]));
            at += 6;
        }
        if rng.below(3) == 0 {
            s.set_word(at, 0xff00 | rng.below(4) as u16);
            s.set_long(at + 2, 0x4_32c4);
            at += 6;
        }
        match rng.below(4) {
            0 => s.set_byte(at, 0xfd),
            1 => {
                s.set_byte(at, 0xfe);
                s.set_long(at + 2, stream + 0x60);
            }
            _ => s.set_byte(at, 1 + rng.below(0x40) as u8),
        }
    }
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
}

/// A made-up template, its state one of the three the program tells apart.
fn template_at_a0(s: &mut State, rng: &mut Rng) {
    let at = DATA + 2 * rng.below(0x100) as u32;
    s.regs.a[0] = at;
    s.set_byte(at + 8, rng.below(3) as u8);
}

const FIGHTER: [u16; 2] = [0x400, 0xa00];

fn slot(s: &mut State, rng: &mut Rng) {
    low(&mut s.regs.d[2], 0x100 + 0x40 * rng.below(12) as u16);
}

fn scratch<'a>(names: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    names
        .iter()
        .map(|n| (*n, "its callers load it before they read it"))
        .collect()
}

#[test]
fn the_effects_match() {
    let Some(rom) = routines::rom() else { return };
    let run = scratch(&[
        "D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "A0", "A1", "A2", "A3", "CCR",
    ]);
    let mut ran = call(
        &rom,
        0x42d22,
        &run,
        |s, rng| {
            effects(s, rng);
            streams(s, rng);
        },
        seam::run_effects,
    );
    for at in [0x42e1e, 0x42f1e, 0x42f72] {
        ran.extend(call(
            &rom,
            at,
            FLAGS,
            |s, rng| {
                effects(s, rng);
                let fighter = pick(rng, &FIGHTER);
                low(&mut s.regs.d[1], fighter);
                template_at_a0(s, rng);
            },
            |bus, r| seam::spawn_effect(bus, r, at),
        ));
    }
    let template = |s: &mut State, rng: &mut Rng| {
        effects(s, rng);
        slot(s, rng);
        template_at_a0(s, rng);
    };
    ran.extend(call(&rom, 0x42eb4, FLAGS, template, seam::transform_effect));
    let d0 = scratch(&["D0", "CCR"]);
    ran.extend(call(&rom, 0x42fc6, &d0, template, seam::effect_frame));
    ran.extend(call(&rom, 0x4302c, FLAGS, effects, seam::shift_effects));
    let skips = |at: u32| Entry::call(at).within(&[(0x4304c, 0x430b6)]);
    ran.extend(check(
        &Routine {
            name: "free_slot",
            entry: skips(0x4304c),
            dead: FLAGS,
        },
        &rom,
        0x4304c,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            effects(s, rng);
        },
        |t| engine(t, How::Call, seam::free_slot),
    ));
    ran.extend(check(
        &Routine {
            name: "next_projectile",
            entry: skips(0x43072),
            dead: &scratch(&["D0", "D4", "CCR"]),
        },
        &rom,
        0x43072,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            effects(s, rng);
            slot(s, rng);
            for a in effect_slots() {
                s.set_byte(a + 0xe, pick(rng, &[0, 0, 0xdf, 0x20]));
            }
        },
        |t| engine(t, How::Call, seam::next_projectile),
    ));
    ran.extend(call(
        &rom,
        0x43234,
        FLAGS,
        |s, rng| {
            effects(s, rng);
            slot(s, rng);
        },
        seam::effect_centre,
    ));
    ran.extend(call(
        &rom,
        0x43268,
        &d0,
        |s, rng| {
            effects(s, rng);
            slot(s, rng);
        },
        seam::effect_offscreen,
    ));
    ran.extend(call(&rom, 0x4329c, FLAGS, effects, seam::count_effects));
    // The handler nothing names, entered as its caller would jump to it.
    ran.extend(check(
        &Routine {
            name: "end_effect",
            entry: Entry::resume(0x4333a, 16),
            dead: FLAGS,
        },
        &rom,
        0x4333a,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            slot(s, rng);
        },
        |t| engine(t, How::Resume(16), seam::end_effect),
    ));
    covered(
        "the effects",
        &[(0x42d22, 0x42d6e), (0x42dd2, 0x430b6), (0x43234, 0x43348)],
        &[],
        &ran,
    );
}

/// `move.w #$b,D3` at 0x42d26 made `#$a`: the last effect stands still.
#[test]
fn a_broken_effect_count_fails_on_the_last_slot() {
    let Some(rom) = routines::rom() else { return };
    let dead = scratch(&[
        "D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "A0", "A1", "A2", "A3", "CCR",
    ]);
    broken(
        &Routine {
            name: "run_effects",
            entry: Entry::call(0x42d22),
            dead: &dead,
        },
        &routines::patched(&rom, 0x42d29, 0x0b, 0x0a),
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            effects(s, rng);
            streams(s, rng);
        },
        |t| engine(t, How::Call, seam::run_effects),
        "RAM 0xffe3",
    );
}

// ---- the camera ----------------------------------------------------------

/// Both fighters somewhere on the screen or about its edges, asking for a
/// scroll or not.
fn fighters(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_c002, pick(rng, &[1, 2, 4]));
    let swapped = rng.below(2) as usize;
    for (k, player) in PLAYERS.into_iter().enumerate() {
        // P1 against P2 or the CPU; P2 against the CPU.
        let own = match k {
            0 => FIGHTER[swapped],
            1 if s.byte(0xff_c002) == 4 => FIGHTER[swapped],
            _ => FIGHTER[1 - swapped],
        };
        s.set_word(player + 0xe, 0xe00 - own);
        s.set_word(player + 0x10, own);
    }
    for fighter in FIGHTER {
        let f = 0xff_e000 + fighter as u32;
        s.set_byte(f + 0xc, rng.below(4) as u8);
        s.set_byte(f + 0xd, rng.below(4) as u8);
        s.set_word(f + 2, pick(rng, &[0, 0x400, 0x100, 0x500]));
        let x = pick(rng, &[0x40, 0x60, 0x80, 0x100, 0x160, 0x180]);
        s.set_word(f + 6, x + rng.below(0x20) as u16);
        s.set_byte(f + 0x18, rng.below(0x30) as u8);
        s.set_byte(f + 0x19, rng.below(0x30) as u8);
        s.set_byte(f + 0x37, rng.below(8) as u8);
        let ask = pick(rng, &[0, 1, 2, 4, 8, 0xff, 0xfe, 0xfc, 0xf8]);
        s.set_byte(f + 0x36, ask);
    }
    let camera = pick(rng, &[0, 1, 4, 0xc0, 0x17c, 0x17f, 0x180]);
    s.set_word(0xff_c00c, camera);
}

const CAMERA_DEAD: &[(u32, &str)] = &[
    (0x43a7c, "0x43a74 takes 0 away, which never borrows"),
    (0x43a80, "0x43a74 takes 0 away, which never borrows"),
];

#[test]
fn the_camera_matches() {
    let Some(rom) = routines::rom() else { return };
    let all = scratch(&[
        "D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "A0", "A1", "CCR",
    ]);
    let mut ran = BTreeSet::new();
    for seed in 0..5 {
        ran.extend(check(
            &Routine {
                name: "the camera",
                entry: Entry::call(0x4392c),
                dead: &all,
            },
            &rom,
            0x37_3000 + seed,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                effects(s, rng);
                fighters(s, rng);
            },
            |t| engine(t, How::Call, seam::camera),
        ));
    }
    ran.extend(call(
        &rom,
        0x43aa8,
        &scratch(&["D0", "D2", "D6", "D7", "CCR"]),
        |s, rng| {
            fighters(s, rng);
            let fighter = pick(rng, &FIGHTER);
            low(&mut s.regs.d[1], fighter);
            low(&mut s.regs.d[3], pick(rng, &[1, 4, 0x40, 0xffff, 0xfffc]));
        },
        seam::camera_room,
    ));
    covered("the camera", &[(0x4392c, 0x43b56)], CAMERA_DEAD, &ran);
}

/// `subi.w #$180,D2` at 0x43ad4 made `#$181`: the camera lets a fighter a
/// dot further.
#[test]
fn a_broken_screen_edge_fails_on_the_request() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &Routine {
            name: "camera_room",
            entry: Entry::call(0x43aa8),
            dead: &scratch(&["D0", "D2", "D6", "D7", "CCR"]),
        },
        &routines::patched(&rom, 0x43ad7, 0x80, 0x81),
        2 * STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            fighters(s, rng);
            let fighter = pick(rng, &FIGHTER);
            low(&mut s.regs.d[1], fighter);
        },
        |t| engine(t, How::Call, seam::camera_room),
        "D3 differs",
    );
}
