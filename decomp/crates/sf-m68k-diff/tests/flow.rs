//! Pass 1 of the game flow: the attract mode, the start screen
//! and the country select, the round's start, fight and end, the match's
//! end, the continue and the game over, the ranking and the name entry, the
//! round timer, and the watch for a second player.
//!
//! The tasks are checked a step at a time ([`steps`]): each step runs the
//! engine's own task and the whole original, every routine it calls
//! included, from one sleep to the next.

mod routines;

use std::collections::BTreeSet;

use routines::games::{broken_step, games, memory, pick, pick_state, settings, step, with_bus};
use routines::{broken, check, covered, engine, steps, How};
use sf_engine::seam::flow as seam;
use sf_engine::seam::places::{self, At};
use sf_m68k_diff::{Entry, Rng, Routine, State};

/// States of each place a task sleeps, and of each helper.
const STEPS: usize = 200;
const STATES: usize = 2_000;

/// The flow task's ranges: the attract mode, then everything from the
/// start screen to the game over, the stage music, and the challenger's
/// screen with the ranking.
const FLOW: &[(u32, u32)] = &[(0x3ccae, 0x3ce54), (0x3dec2, 0x3f374), (0x42332, 0x427e2)];
const FLOW_DEAD: &[(u32, &str)] = &[(
    0x3cd76,
    "no title block has a sound: the three words at 0x3cdce are 0",
)];

#[test]
fn every_step_of_the_flow_matches() {
    let Some(rom) = routines::rom() else { return };
    assert!((0..3).all(|k| rom[0x3cdce + 8 * k..][..2] == [0, 0]));
    let games = games(&rom);
    for mode in [1, 2, 4] {
        let frames = games.iter().filter(|s| s.byte(0xff_c002) == mode).count();
        assert!(frames > 100, "{frames} frames of a game in mode {mode}");
    }
    let blank = State::random(&mut Rng::new(0x35));
    let places = with_bus(&rom, &blank, |bus| places::flow_places(bus));
    let mut ran = BTreeSet::new();
    for (k, (_, at)) in places.iter().enumerate() {
        ran.extend(step(
            &rom,
            0x35_1000 + k as u64,
            STEPS,
            1,
            *at,
            None,
            |s, rng| memory(s, rng, games, at),
        ));
    }
    for (k, entry) in [0x3ccae, 0x3dec2].into_iter().enumerate() {
        let at = with_bus(&rom, &blank, |bus| places::entered(bus, 1, entry));
        ran.extend(step(
            &rom,
            0x35_2000 + k as u64,
            STEPS,
            1,
            at,
            Some(entry),
            |s, rng| memory(s, rng, games, &at),
        ));
    }
    // The bonus stages' ends, which come back to the next country's start.
    for (k, (_, at)) in places::bonus_ends().into_iter().enumerate() {
        ran.extend(step(
            &rom,
            0x35_3000 + k as u64,
            STEPS,
            1,
            at,
            None,
            |s, rng| memory(s, rng, games, &at),
        ));
    }
    covered("the game flow", FLOW, FLOW_DEAD, &ran);
}

/// The name entry followed from its first frame, its cursor an effect
/// object whose stream calls 0x427e2 and 0x42920: the stick, the punch
/// latch and the cursor's place change at random before each step.
#[test]
fn the_name_entry_and_its_cursor_match() {
    let Some(rom) = routines::rom() else { return };
    let games = games(&rom);
    let mut rng = Rng::new(0x35_4000);
    let blank = State::random(&mut rng);
    let first: Vec<At> = with_bus(&rom, &blank, |bus| places::flow_places(bus))
        .into_iter()
        .filter(|(name, _)| name.starts_with("NameEntryPalette"))
        .map(|(_, at)| at)
        .collect();
    assert_eq!(first.len(), 4);
    let mut ran = BTreeSet::new();
    for run in 0..60 {
        let mut at = first[run % first.len()];
        let mut s = State::random(&mut rng);
        settings(&mut s, &mut rng);
        s.ram[0x6000..].copy_from_slice(&pick_state(games, &mut rng).ram[0x6000..]);
        for a in (0xff_e000..0xff_e400).step_by(0x40) {
            s.set_byte(a + 8, 0);
        }
        // The entry's screen (0x42486): the cursor at the grid's corner, no
        // letters yet.
        s.set_word(0xff_8e52, 0);
        s.set_word(0xff_8e54, 0x62e);
        s.set_word(0xff_8e58, 0x444);
        s.set_long(0xff_8e5a, 0xff_8e6a);
        s.set_byte(0xff_8e29, 0);
        for n in 0..80 {
            let (done, next) = steps::follow(&rom, &mut s, &mut rng, 1, at)
                .unwrap_or_else(|e| panic!("{at:x?} run {run} step {n}: {e}"));
            ran.extend(done);
            if !next.enters_name() {
                break;
            }
            at = next;
            s.set_byte(0xff_868e, rng.byte());
            s.set_byte(0xff_868f, rng.byte());
            for latch in [0xff_86b0, 0xff_86da] {
                s.set_byte(latch, pick(&mut rng, &[0, 0, 1, 2, 3, 0xfe]));
            }
            if rng.below(4) == 0 {
                s.set_byte(0xff_8e52, rng.below(3) as u8);
                s.set_byte(0xff_8e53, rng.below(10) as u8);
            }
        }
    }
    covered("the name entry's cursor", &[(0x427e2, 0x429f2)], &[], &ran);
}

/// The timers count decimal digits down, with their frame counts near
/// their ends, and any flags up. A countdown's hundredths are a multiple of
/// 3, as the program's always are (it starts at 0, goes to 99 and takes 3
/// at a time): anything else would borrow from the state before it.
fn timers(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_8e16, pick(rng, &[0, 0, 1, 2, 4, 8, 0x10, 0x20, 0x3f]));
    s.set_byte(0xff_8e1c, rng.below(4) as u8);
    for a in 0xff_8e18..0xff_8e36 {
        if rng.below(2) == 0 {
            s.set_byte(a, rng.below(10) as u8);
        }
    }
    // The time's frames: about the limit, or any count.
    let frames = 0x10 + rng.below(4) as u8;
    s.set_byte(0xff_8e1b, pick(rng, &[frames, frames, 0xff, frames ^ 0x80]));
    if rng.below(4) == 0 {
        s.set_word(0xff_8e18, 0);
        s.set_byte(0xff_8e1a, 0);
    }
    for timer in [0xff_8e1e, 0xff_8e24, 0xff_8e2a, 0xff_8e30] {
        s.set_byte(timer + 4, 1 + rng.below(2) as u8);
        let hundredths = 3 * rng.below(34) as u16;
        s.set_word(timer + 2, (hundredths / 10) << 8 | hundredths % 10);
        for part in [timer, timer + 2] {
            if rng.below(3) == 0 {
                s.set_word(part, 0);
            }
        }
        s.set_byte(timer + 5, rng.below(2) as u8);
    }
}

#[test]
fn the_round_timer_matches() {
    let Some(rom) = routines::rom() else { return };
    let at = places::timer();
    let mut ran = step(&rom, 0x35_5000, 2 * STATES, 0, at, None, timers);
    ran.extend(step(&rom, 0x35_5001, STATES, 0, at, Some(0x3f4de), timers));
    covered("the round timer", &[(0x3f4de, 0x3f7b0)], &[], &ran);
}

/// The watch's two continuations in RAM, each one it can have.
fn watching(s: &mut State, rng: &mut Rng) {
    settings(s, rng);
    for (a, places) in places::WATCH_CONTINUATIONS {
        s.set_long(a, pick(rng, places));
    }
    if rng.below(8) == 0 {
        s.set_byte(0xff_8003, 1 + rng.below(0xfe) as u8);
    }
    s.set_byte(0xff_c008, pick(rng, &[0, 0x80, 0x80, 0x10, 0x90]));
    s.set_byte(0xff_c001, rng.below(6) as u8);
    if rng.below(2) == 0 {
        s.set_long(0xff_865a, 0);
    }
}

#[test]
fn the_watch_for_a_second_player_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for d2 in [1, 2, 0x14] {
        let at = places::watch(d2);
        ran.extend(step(
            &rom,
            0x35_6000 + d2 as u64,
            STATES,
            3,
            at,
            None,
            watching,
        ));
    }
    // Entered, it sets its continuations, then goes round its loop once.
    let mut rng = Rng::new(0x35_6100);
    for n in 0..STEPS {
        let mut s = State::random(&mut rng);
        watching(&mut s, &mut rng);
        ran.extend(
            steps::compare_entered(&rom, &s, &mut rng, 3, 0x3f374)
                .unwrap_or_else(|e| panic!("the watch entered, state {n}: {e}")),
        );
    }
    covered("the watch", &[(0x3f374, 0x3f4de)], &[], &ran);
}

fn helper(name: &'static str, at: u32) -> Routine<'static> {
    Routine {
        name,
        entry: Entry::call(at),
        dead: &[],
    }
}

#[test]
fn the_clears_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    let words = [
        0x3b930, 0x3b934, 0x3b93c, 0x3b944, 0x3b94c, 0x3b954, 0x3b95c,
    ];
    for (k, at) in words.into_iter().enumerate() {
        ran.extend(check(
            &helper("clear_words", at),
            &rom,
            0x35_7000 + k as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                s.regs.a[0] = 0xff_b800 + 2 * rng.below(0x200) as u32;
                s.regs.d[1] = (s.regs.d[1] & 0xffff_0000) | rng.below(0x80) as u32;
            },
            |t| engine(t, How::Call, |bus, r| seam::clear_words(bus, r, at)),
        ));
    }
    for (k, at) in [0x3b9bc, 0x3b9c8, 0x3b9d4].into_iter().enumerate() {
        ran.extend(check(
            &helper("clear_objects", at),
            &rom,
            0x35_7100 + k as u64,
            STATES,
            routines::either_mode,
            |t| engine(t, How::Call, |bus, r| seam::clear_objects(bus, r, at)),
        ));
    }
    covered(
        "the clears",
        &[(0x3b930, 0x3b96c), (0x3b9bc, 0x3b9f0)],
        &[],
        &ran,
    );
}

const COMPARE: &[(u32, u32)] = &[(0x3baf6, 0x3bb34)];
const HISCORE: &[(u32, u32)] = &[(0x3ba84, 0x3bac2), (0x3baf6, 0x3bb34)];

/// Two byte strings that agree for a random length, then differ or not.
fn alike(s: &mut State, rng: &mut Rng, a: u32, b: u32, len: u32) {
    let same = rng.below(len as u64 + 1) as u32;
    for i in 0..same {
        s.set_byte(b + i, s.byte(a + i));
    }
}

#[test]
fn the_compares_and_the_top_score_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for (k, at) in [0x3baf6, 0x3bafe, 0x3bb06, 0x3bb0e].into_iter().enumerate() {
        let entry = Entry::call(at).within(COMPARE);
        ran.extend(check(
            &Routine {
                entry,
                ..helper("compare_bytes", at)
            },
            &rom,
            0x35_7200 + k as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                let (a, b) = (0xff_b800, 0xff_b900 + rng.below(0x80) as u32);
                s.regs.a[0] = a;
                s.regs.a[1] = b;
                s.regs.d[0] = (s.regs.d[0] & 0xffff_0000) | rng.below(0x20) as u32;
                alike(s, rng, a, b, 0x20);
            },
            |t| engine(t, How::Call, |bus, r| seam::compare_bytes(bus, r, at)),
        ));
    }
    let entry = Entry::call(0x3ba84).within(HISCORE);
    ran.extend(check(
        &Routine {
            entry,
            ..helper("check_hiscore", 0x3ba84)
        },
        &rom,
        0x35_7300,
        2 * STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            s.set_byte(0xff_8003, pick(rng, &[0, 0xff, 0xff, 1]));
            let fighter = pick(rng, &[0x400, 0xa00]);
            s.regs.d[1] = (s.regs.d[1] & 0xffff_0000) | fighter;
            let player = pick(rng, &[0xff_86b0, 0xff_86da, places::CPU_PLAYER]);
            s.set_long(0xff_e038 + fighter, player);
            alike(s, rng, 0xff_c012, player + 0x22, 8);
        },
        |t| engine(t, How::Call, seam::check_hiscore),
    ));
    covered("the compares and the top score", HISCORE, &[], &ran);
}

#[test]
fn the_decimal_count_downs_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for (k, at) in [0x3bb74, 0x3bb48].into_iter().enumerate() {
        ran.extend(check(
            &helper("decimal_down", at),
            &rom,
            0x35_7400 + k as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                // Digits, the low ones often 0; the top one lasts the 256
                // counts D0.b can ask for.
                let end = 0xff_b800 + rng.below(0x700) as u32;
                s.regs.a[0] = end;
                let zeros = rng.below(5) as u32;
                for i in 1..=8 {
                    let digit = if i <= zeros { 0 } else { rng.below(10) as u8 };
                    s.set_byte(end - i, digit);
                }
                s.set_byte(end - 8, 1 + rng.below(9) as u8);
            },
            |t| engine(t, How::Call, |bus, r| seam::decimal_down(bus, r, at)),
        ));
    }
    covered(
        "the decimal count-downs",
        &[(0x3bb48, 0x3bb5c), (0x3bb74, 0x3bb98)],
        &[],
        &ran,
    );
}

/// `cmpi.b #$12,($e1b,A5)` at 0x3f4fc made `#$11`: a tick of the time comes
/// a frame early.
#[test]
fn a_broken_time_limit_fails_on_its_frames() {
    let Some(rom) = routines::rom() else { return };
    broken_step(
        &routines::patched(&rom, 0x3f4ff, 0x12, 0x11),
        0,
        places::timer(),
        "first difference: RAM 0xff8e1",
        timers,
    );
}

/// `ble` at 0x3f4aa made `blt`: a second player joins at the last stage a
/// buy-in is allowed for.
#[test]
fn a_broken_buy_in_limit_fails_on_the_scene() {
    let Some(rom) = routines::rom() else { return };
    broken_step(
        &routines::patched(&rom, 0x3f4aa, 0x6f, 0x6d),
        3,
        places::watch(1),
        "first difference: RAM 0xff",
        watching,
    );
}

/// `move.w #$82,-(A7)` at 0x3ed46 made `#$81`: TIME OVER is held a frame
/// less. The count is on the task's stack, so only the place the original
/// sleeps at tells.
#[test]
fn a_broken_hold_fails_on_its_place() {
    let Some(rom) = routines::rom() else { return };
    let games = games(&rom);
    let blank = State::random(&mut Rng::new(0x35));
    let at = with_bus(&rom, &blank, |bus| places::flow_places(bus))
        .into_iter()
        .find(|(name, _)| name.starts_with("TimeOverStart"))
        .expect("the time-over loop")
        .1;
    broken_step(
        &routines::patched(&rom, 0x3ed49, 0x82, 0x81),
        1,
        at,
        "the original does not stand at",
        |s, rng| memory(s, rng, games, &at),
    );
}

/// `adda.l #$8,A0` at 0x3bb22 made `#$6`: the compare's "above" return.
#[test]
fn a_broken_compare_fails_on_its_return() {
    let Some(rom) = routines::rom() else { return };
    let entry = Entry::call(0x3bafe).within(COMPARE);
    broken(
        &Routine {
            entry,
            ..helper("compare_bytes", 0x3bafe)
        },
        &routines::patched(&rom, 0x3bb27, 0x08, 0x06),
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            s.regs.a[0] = 0xff_b800;
            s.regs.a[1] = 0xff_b900;
        },
        |t| engine(t, How::Call, |bus, r| seam::compare_bytes(bus, r, 0x3bafe)),
        "exit",
    );
}
