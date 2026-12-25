//! Pass 1 of the rest of the game program: the bonus stages,
//! the attract mode's demo, the ending, and the service mode with its RAM
//! test.
//!
//! The tasks are checked a step at a time ([`steps`]), from one sleep to
//! the next.

mod routines;

use std::collections::BTreeSet;

use routines::games::{broken_step, games, memory, pick, pick_state, settings, step, with_bus};
use routines::{check, covered, engine, steps, How};
use sf_engine::seam::{places, service as seam};
use sf_m68k_diff::{Entry, Rng, Routine, State};

/// States of each place a task sleeps.
const STEPS: usize = 100;

const TIMING: &[(u32, u32)] = &[(0x40d30, 0x412aa), (0x4141a, 0x4159e), (0x41a02, 0x41f5e)];
const BREAKING: &[(u32, u32)] = &[(0x41740, 0x41a02), (0x41fe6, 0x422ba), (0x44174, 0x441b0)];
const ENDING: &[(u32, u32)] = &[(0x44a40, 0x44c1c)];
const DEMO: &[(u32, u32)] = &[(0x3ce54, 0x3cebc)];
const SERVICE: &[(u32, u32)] = &[(0x3b5c8, 0x3b5f8), (0x483f8, 0x492b2)];
const SERVICE_DEAD: &[(u32, &str)] = &[(
    0x48c7a,
    "a slot of the jump for two directions at once, which is never taken",
)];
const RAM_TEST: &[(u32, u32)] = &[(0x3b02a, 0x3b030), (0x4834e, 0x483f8)];

fn digits(s: &mut State, rng: &mut Rng, a: u32, n: u32) {
    for i in 0..n {
        s.set_byte(a + i, rng.below(10) as u8);
    }
}

/// A bonus stage's memory: its player, the timer, the power and the score
/// in digits, and what the stage waits for about to come.
fn bonus(s: &mut State, rng: &mut Rng) {
    settings(s, rng);
    let mode = pick(rng, &[2, 4]);
    s.set_byte(0xff_c002, mode);
    // The bonus stages' scene, before their time runs and while it does.
    s.set_byte(0xff_c008, pick(rng, &[0x40, 0xc0]));
    let player = places::PLAYERS[(mode == 4) as usize];
    let fighter = if mode == 4 { 0xa00 } else { 0x400 };
    s.set_long(player + 0x0e, (0xe00 - fighter) << 16 | fighter);
    s.set_long(0xff_8f14, player);
    s.set_word(player, 0);
    if rng.below(3) == 0 {
        s.set_byte(player, rng.byte());
    }
    s.set_byte(0xff_8f0e, rng.below(3) as u8);
    s.set_byte(0xff_8f0f, rng.below(4) as u8);
    digits(s, rng, 0xff_8f11, 3);
    if rng.below(4) == 0 {
        s.set_byte(0xff_8f11, 9);
        s.set_word(0xff_8f12, 0x0909);
    }
    digits(s, rng, 0xff_8f18, 8);
    digits(s, rng, player + 0x22, 8);
    digits(s, rng, 0xff_c012, 8);
    digits(s, rng, 0xff_8e30, 4);
    s.set_byte(0xff_8e35, pick(rng, &[0, 0, 0, 1]));
    s.set_byte(0xff_e034 + fighter, rng.below(12) as u8);
    s.set_long(0xff_e038 + fighter, player);
}

/// What follows a country won, by its number: a bonus stage or the ending.
fn after_country(rom: &[u8], games: &[State], country: u8, runs: usize) -> BTreeSet<u32> {
    let blank = State::random(&mut Rng::new(0x45));
    let (_, won) = with_bus(rom, &blank, |bus| places::flow_places(bus))
        .into_iter()
        .find(|(name, _)| name.starts_with("AwaitMatchWipe { versus: false"))
        .expect("the wait after a match");
    let seed = 0x45_0000 + country as u64;
    step(rom, seed, runs, 1, won, None, |s, rng| {
        memory(s, rng, games, &won);
        won_country(s, country);
    })
}

/// The second fight of a country won.
fn won_country(s: &mut State, country: u8) {
    s.set_byte(0xff_c003, country);
    s.set_byte(0xff_c004, 1);
    s.set_byte(0xff_c008, 0);
    s.set_byte(0xff_8003, 0xff);
}

#[test]
fn the_timing_stages_match() {
    let Some(rom) = routines::rom() else { return };
    let games = games(&rom);
    let mut ran = after_country(&rom, games, 0, STEPS);
    ran.extend(after_country(&rom, games, 2, STEPS));
    let blank = State::random(&mut Rng::new(0x45));
    let all = with_bus(&rom, &blank, |bus| places::timing_places(bus));
    for (k, (_, at)) in all.iter().enumerate() {
        let seed = 0x45_1000 + k as u64;
        ran.extend(step(&rom, seed, 2 * STEPS, 1, *at, None, bonus));
    }
    covered("the timing stages", TIMING, &[], &ran);
}

/// The breaking stages, followed from the match before them: the player's
/// stick and buttons, the timer and the score change at random between the
/// steps.
#[test]
fn the_breaking_stages_match() {
    let Some(rom) = routines::rom() else { return };
    let games = games(&rom);
    let blank = State::random(&mut Rng::new(0x45));
    let (_, won) = with_bus(&rom, &blank, |bus| places::flow_places(bus))
        .into_iter()
        .find(|(name, _)| name.starts_with("AwaitMatchWipe { versus: false"))
        .expect("the wait after a match");
    let mut rng = Rng::new(0x45_2000);
    let mut ran = BTreeSet::new();
    let mut ended = 0;
    for run in 0..24 {
        let mode = [2, 4][run % 2];
        let mut s = loop {
            let s = pick_state(games, &mut rng);
            if s.byte(0xff_c002) == mode {
                break s;
            }
        };
        won_country(&mut s, [1, 3][run / 2 % 2]);
        let player = places::PLAYERS[(mode == 4) as usize];
        let mut at = won;
        for n in 0..400 {
            let (done, next) = steps::follow(&rom, &mut s, &mut rng, 1, at)
                .unwrap_or_else(|e| panic!("{at:x?} run {run} step {n}: {e}"));
            ran.extend(done);
            at = next;
            if !at.in_breaking_stage() {
                ended += 1;
                break;
            }
            s.set_byte(0xff_8e35, 0);
            let buttons = pick(&mut rng, &[0, 0, 0, 1, 3, 6, 0xa]);
            s.set_byte(player + rng.below(2) as u32, buttons);
            if rng.below(6) == 0 {
                s.set_byte(0xff_868e, rng.byte());
                s.set_byte(0xff_868f, rng.byte());
            }
            if n > 20 && rng.below(150) == 0 {
                s.set_byte(0xff_8e35, 1);
            }
            if n > 20 && rng.below(300) == 0 {
                // The most there is to win; or more, or less.
                let most = [0x0500_0000, 0x0800_0000][run / 2 % 2];
                s.set_long(0xff_8f1c, pick(&mut rng, &[most, 0x0900_0000, 0x0100_0000]));
            }
        }
    }
    assert!(ended >= 12, "{ended} of 24 stages ended");
    covered("the breaking stages", BREAKING, &[], &ran);
}

#[test]
fn the_ending_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = after_country(&rom, games(&rom), 4, STEPS);
    let blank = State::random(&mut Rng::new(0x45));
    let all = with_bus(&rom, &blank, |bus| places::ending_places(bus));
    for (k, (name, at)) in all.iter().enumerate() {
        let states = if name.contains("writer") { 8 } else { STEPS };
        let seed = 0x45_3000 + k as u64;
        ran.extend(step(&rom, seed, states, 1, *at, None, settings));
    }
    covered("the ending", ENDING, &[], &ran);
}

/// The demo's start, after the ranking, and its three ends, in each loop of
/// a fight.
#[test]
fn the_demo_matches() {
    let Some(rom) = routines::rom() else { return };
    let games = games(&rom);
    let blank = State::random(&mut Rng::new(0x45));
    let mut ran = BTreeSet::new();
    let around = [
        "AttractRanking",
        "KoSettle",
        "TimeOverHold",
        "DoubleKoSettle",
        "Victory",
        "DoubleKoHold",
        "AwaitDraw",
        "AwaitResult",
        "AwaitWipe",
    ];
    for (k, (name, at)) in with_bus(&rom, &blank, |bus| places::flow_places(bus))
        .iter()
        .enumerate()
    {
        if around.iter().any(|a| name.starts_with(a)) {
            let seed = 0x45_4000 + k as u64;
            ran.extend(step(&rom, seed, 2 * STEPS, 1, *at, None, |s, rng| {
                memory(s, rng, games, at);
                s.set_byte(0xff_8003, 0);
            }));
        }
    }
    covered("the demo", DEMO, &[], &ran);
}

/// The service mode's memory: its cursors and counts in their ranges, the
/// stick mostly one way at a time, the buttons about the strength it takes
/// for a press.
fn service(s: &mut State, rng: &mut Rng) {
    settings(s, rng);
    s.set_byte(0xff_8003, 0x55);
    for latch in [0xff_86b0, 0xff_86b1, 0xff_86da, 0xff_86db] {
        s.set_byte(latch, pick(rng, &[0, 1, 4, 5, 9]));
    }
    let stick = |rng: &mut Rng| pick(rng, &[0, 1, 2, 4, 8, 8, 4, 0x0f, 0x0c]);
    s.inputs[1] = !((stick(rng) as u16) << 8 | stick(rng) as u16);
    // The input screen's text block: its place, size and colour.
    s.set_long(0xff_872c, 0x0936_0811);
    s.set_word(0xff_8730, 0x9000);
    // Its counts, toggles and strengths.
    s.set_byte(0xff_8846, pick(rng, &[0, 0xff]));
    s.set_byte(0xff_8847, pick(rng, &[0, 0xff]));
    s.set_byte(0xff_8848, rng.below(6) as u8);
    s.set_byte(0xff_8849, pick(rng, &[0, 0xff]));
    if rng.below(2) == 0 {
        s.set_long(0xff_8862, 0);
    }
    // The last direction, the pages and the colours.
    s.set_byte(0xff_884a, pick(rng, &[0, 1, 2, 4, 8]));
    s.set_word(0xff_884c, rng.below(4) as u16);
    s.set_word(0xff_884e, rng.below(16) as u16);
    s.set_byte(0xff_8850, rng.below(0x40) as u8);
    s.set_byte(0xff_8851, 0x20 * rng.below(5) as u8);
    s.set_long(0xff_8634, pick(rng, &[0x1_be68, 0x1_bc68]));
    // The scroll test's two planes: the frames left, the step, the last
    // direction and its count, the palette in use.
    for plane in [0xff_8852, 0xff_885a] {
        s.set_byte(plane, pick(rng, &[0, 0, 1, 5]));
        s.set_byte(plane + 1, pick(rng, &[0, 0, 1, 0xff, 0x7f, 0x80]));
        s.set_byte(plane + 2, stick(rng));
        s.set_byte(plane + 3, rng.below(4) as u8);
        s.set_long(plane + 4, pick(rng, &[0x1_a268, 0x1_ae68, rng_long(s)]));
    }
}

fn rng_long(s: &State) -> u32 {
    s.regs.d[0]
}

#[test]
fn the_service_mode_matches() {
    let Some(rom) = routines::rom() else { return };
    let blank = State::random(&mut Rng::new(0x45));
    let mut ran = BTreeSet::new();
    for (k, (slot, entry)) in places::SERVICE_ENTRIES.into_iter().enumerate() {
        let at = with_bus(&rom, &blank, |bus| places::entered(bus, slot, entry));
        let seed = 0x45_5000 + k as u64;
        ran.extend(step(&rom, seed, 20, slot, at, Some(entry), |s, rng| {
            service(s, rng);
            // The RAM test's result, which it leaves for slot 0's task.
            s.regs.d[7] = 0;
        }));
    }
    for (k, (slot, at)) in places::service_places().into_iter().enumerate() {
        let seed = 0x45_5100 + k as u64;
        ran.extend(step(&rom, seed, 3 * STEPS, slot, at, None, service));
    }
    covered("the service mode", SERVICE, SERVICE_DEAD, &ran);
}

/// Where the RAM test runs, the routines it calls included.
const RAM_TEST_RANGES: &[(u32, u32)] = &[
    (0x3b02a, 0x3b030),
    (0x3b0ba, 0x3b19a),
    (0x3b20a, 0x3b2e4),
    (0x3b690, 0x3b6a2),
    (0x4834e, 0x483f8),
];
const FAILED: &[(u32, u32)] = &[(0x48382, 0x4838a), (0x483a4, 0x483aa)];

#[test]
fn the_ram_test_matches() {
    let Some(rom) = routines::rom() else { return };
    const WHY: &str = "the scheduler loads its own; the service mode reads D7 only";
    const DEAD: &[(&str, &str)] = &[
        ("D0", WHY),
        ("D1", WHY),
        ("D2", WHY),
        ("D6", WHY),
        ("A0", WHY),
        ("A1", WHY),
        ("A3", WHY),
        ("SP", WHY),
        ("SR", WHY),
        ("CCR", WHY),
    ];
    let whole = Routine {
        name: "the RAM test",
        entry: Entry {
            spawns: true,
            ..Entry::call(0x3b02a).within(RAM_TEST_RANGES)
        },
        dead: DEAD,
    };
    let mut ran = check(
        &whole,
        &rom,
        0x45_6000,
        3,
        |s, _| {
            // The reset's: supervisor mode, its stack, no interrupts.
            routines::bases(s);
            s.regs.sr |= 0x2700;
            s.regs.ssp = 0xff_8222;
        },
        |t| engine(t, How::Call, seam::ram_test),
    );
    // A RAM that fails: the harness's does not, so the test is entered where
    // it finds out.
    let failed = Routine {
        name: "a RAM word that fails",
        entry: Entry::call(0x48382).within(FAILED),
        dead: &[],
    };
    ran.extend(check(
        &failed,
        &rom,
        0x45_6001,
        2_000,
        |s, rng| {
            routines::supervisor(s, rng);
            s.regs.a[3] = pick(rng, &[0x483aa, 0x483ba]);
        },
        |t| engine(t, How::Call, seam::ram_failed),
    ));
    covered("the RAM test", RAM_TEST, &[], &ran);
}

/// `move.w #$4,D0` at 0x40fea made `#$3`: the power meter's last pictures
/// come once less. It shows on screen first.
#[test]
fn a_broken_power_meter_fails_on_screen() {
    let Some(rom) = routines::rom() else { return };
    let blank = State::random(&mut Rng::new(0x45));
    let (_, at) = with_bus(&rom, &blank, |bus| places::timing_places(bus))
        .into_iter()
        .find(|(name, _)| name == "Timing(First, Meter { next: 4 })")
        .expect("the meter before its count");
    broken_step(
        &routines::patched(&rom, 0x40fed, 0x04, 0x03),
        1,
        at,
        "first difference: text layer 0x800995",
        bonus,
    );
}

/// `move.w #$d,($68c,A5)` at 0x44b62 made `#$c`: the ending's message is
/// typed with another sound.
#[test]
fn a_broken_message_fails_on_its_sound() {
    let Some(rom) = routines::rom() else { return };
    let blank = State::random(&mut Rng::new(0x45));
    let (_, at) = with_bus(&rom, &blank, |bus| places::ending_places(bus))
        .into_iter()
        .find(|(name, _)| name == "Ending(MessageDark)")
        .expect("the message's start");
    broken_step(
        &routines::patched(&rom, 0x44b65, 0x0d, 0x0c),
        1,
        at,
        "first difference: RAM 0xff",
        settings,
    );
}

/// `cmpi.b #$7,D7` at 0x48704 made `#$6`: the service menu's cursor never
/// stands on the last item from above.
#[test]
fn a_broken_service_cursor_fails_on_its_register() {
    let Some(rom) = routines::rom() else { return };
    let (slot, at) = places::service_places()
        .into_iter()
        .find(|(_, at)| format!("{at:?}").contains("Hidden { item: 5 }"))
        .expect("the menu's sixth item");
    broken_step(
        &routines::patched(&rom, 0x48707, 0x07, 0x06),
        slot,
        at,
        "its register 7",
        service,
    );
}
