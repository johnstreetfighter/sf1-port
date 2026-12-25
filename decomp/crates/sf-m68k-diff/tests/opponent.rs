//! Pass 1 of the CPU opponent: its decision each frame, what
//! it does at the end of each of its streams, and the tables it decides by.

mod routines;

use std::collections::BTreeSet;

use routines::{broken, check, covered, engine, How};
use sf_engine::fighter::Bus;
use sf_engine::seam::places::CPU_PLAYER;
use sf_engine::seam::{opponent as seam, Exit as Left, Regs};
use sf_m68k_diff::{Entry, Rng, Routine, State, DATA};

const PLAYERS: [u32; 2] = [0xff_86b0, 0xff_86da];
const OBJECTS: u32 = 0xff_e000;
const FIGHTERS: [u32; 2] = [0xff_e400, 0xff_ea00];
/// The move tables of the CPU's ten fighters, of at least 13 moves each.
const MOVES: [u32; 10] = [
    0x1_6bfc, 0x1_6e6c, 0x1_70dc, 0x1_734c, 0x1_75bc, 0x1_782c, 0x1_7a9c, 0x1_7d0c, 0x1_7f7c,
    0x1_81ec,
];
const WHY: &str = "its callers load it before they read it";
const FLAGS: &[(&str, &str)] = &[("CCR", "no caller tests the flags")];

fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

fn one_in(rng: &mut Rng, n: u64) -> bool {
    rng.below(n) == 0
}

/// Fill `bytes` bytes with values below `below`.
fn fill(s: &mut State, rng: &mut Rng, at: u32, bytes: u32, below: u64) {
    for i in 0..bytes {
        s.set_byte(at + i, rng.below(below) as u8);
    }
}

fn fighter(s: &mut State, rng: &mut Rng, object: u32, player: u32) {
    let rows = rng.below(6) as u8;
    s.set_byte(object + 0xc, rows);
    s.set_byte(object + 0xd, rng.below(24 / (rows as u64 + 1)) as u8);
    s.set_word(object + 2, pick(rng, &[0, 0x400, 0x500]));
    if !one_in(rng, 16) {
        s.set_word(object + 6, 0x60 + rng.below(0x120) as u16);
    }
    s.set_byte(object + 8, pick(rng, &[1, 2, 2, 2, 2, 8]));
    s.set_byte(object + 0x37, pick(rng, &[2, 4]));
    s.set_long(object + 0x38, player);
}

/// A fight against the CPU, with the tables it decides by. Returns its
/// fighter's object and the other's.
fn fight(s: &mut State, rng: &mut Rng) -> (u32, u32) {
    routines::either_mode(s, rng);
    let k = rng.below(2) as usize;
    let first = rng.below(2) as usize;
    let (me, other) = (FIGHTERS[first], FIGHTERS[1 - first]);
    s.set_byte(0xff_c002, [2, 4][k]);
    for (player, object, against) in [(CPU_PLAYER, me, other), (PLAYERS[k], other, me)] {
        fighter(s, rng, object, player);
        s.set_word(player + 0xe, (against - OBJECTS) as u16);
        s.set_word(player + 0x10, (object - OBJECTS) as u16);
    }
    s.set_long(CPU_PLAYER + 0x12, pick(rng, &MOVES));
    s.set_byte(0xff_8003, pick(rng, &[0, 0xff, 0xff]));
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);

    // The range classes, and a range for each: a band, near and far. The
    // band and class in use, and whether another is asked for.
    fill(s, rng, 0xff_c058, 16, 3);
    for class in 0..3 {
        let near = rng.below(0x80) as u8;
        s.set_byte(0xff_c068 + 2 * class, near);
        let far = near.saturating_add(rng.below(0x80) as u8);
        s.set_byte(0xff_c069 + 2 * class, far);
    }
    let class = rng.below(3) as u32;
    s.set_byte(CPU_PLAYER + 0x18, class as u8);
    let band = s.word(0xff_c068 + 2 * class);
    s.set_word(CPU_PLAYER + 0x16, band);
    s.set_byte(CPU_PLAYER + 0x1b, pick(rng, &[0, 0, 0x80]));
    // The distance limits, and the moves by them.
    let near = rng.below(0x40) as u16;
    s.set_word(0xff_c06e, near);
    s.set_word(0xff_c070, near + rng.below(0x40) as u16);
    fill(s, rng, 0xff_c074, 0x30, 12);
    for i in 0..16 {
        s.set_byte(0xff_c0a4 + 2 * i, rng.below(13) as u8);
        // The rolls: another range, and a reaction.
        s.set_byte(0xff_c0c4 + i, pick(rng, &[0x20, 0x40, 0x40]));
        s.set_byte(0xff_c0d4 + i, pick(rng, &[0x20, 0x20, 0x40]));
    }
    // The 176 records' actions: some a jump.
    for i in 0..176 {
        let action = pick(rng, &[0x81, 0xc2, 0xc4, 0xc1]);
        s.set_byte(0xff_c0e4 + 8 * i + 4, action);
    }
    (me, other)
}

// ---- its decision -----------------------------------------------------------

fn deciding(s: &mut State, rng: &mut Rng) {
    let (me, _) = fight(s, rng);
    s.set_byte(me + 9, pick(rng, &[0, 0, 0, 0, 1, 8, 9, 0x80]));
    let wait = if one_in(rng, 8) { rng.byte() } else { 0 };
    s.set_byte(me + 0x1a, wait);
    // The tables are read by D0's word with only its low byte loaded. The
    // fight's loop leaves the byte above it clear.
    s.regs.d[0] &= 0xffff_00ff;
}

fn decision() -> Routine<'static> {
    Routine {
        name: "the CPU's decision",
        entry: Entry::call(0x4_0bd4),
        dead: &[
            ("D0", WHY),
            ("D1", WHY),
            ("D2", WHY),
            ("D3", WHY),
            ("D4", WHY),
            ("D5", WHY),
            ("D6", WHY),
            ("D7", WHY),
            ("A0", WHY),
            ("A1", WHY),
            ("A2", WHY),
            ("A3", WHY),
            ("CCR", WHY),
        ],
    }
}

#[test]
fn every_decision_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(&decision(), &rom, 0x43_0001, 8_000, deciding, |t| {
        engine(t, How::Call, seam::decide)
    });
    covered("the decision", &[(0x4_0bd4, 0x4_0d30)], &[], &ran);
}

/// `move.w #$1` at 0x40cee made `#$2`: too close, it picks another move.
#[test]
fn a_broken_decision_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &decision(),
        &routines::patched(&rom, 0x4_0cf1, 1, 2),
        4_000,
        deciding,
        |t| engine(t, How::Call, seam::decide),
        "RAM 0xff",
    );
}

// ---- the end of a stream ------------------------------------------------------

fn at_the_end(s: &mut State, rng: &mut Rng) {
    let (me, other) = fight(s, rng);
    s.set_byte(CPU_PLAYER + 0x19, pick(rng, &[0, 0, 0, 0, 0, 1, 9]));
    // The other one, attacking or not, and the time.
    s.set_byte(other + 9, pick(rng, &[0, 1, 2, 4, 0xc1, 0xc2, 0xc4, 0x81]));
    s.set_byte(other + 0xa, 0xd + rng.below(0x18) as u8);
    for digit in 0..3 {
        let time = if one_in(rng, 3) {
            0
        } else {
            rng.below(10) as u8
        };
        s.set_byte(0xff_8e18 + digit, time);
    }
    s.regs.d[1] = (other - OBJECTS) << 16 | (me - OBJECTS);
    s.regs.a[1] = 2 * rng.below(0x2_0000) as u32;
}

fn follow_up() -> Routine<'static> {
    const NEXT: &str = "the stream's next entry loads it before it reads it";
    Routine {
        name: "the end of a stream",
        entry: Entry::call(0x4_5630).within(&[(0x4_5630, 0x4_594c), (0x4_3be8, 0x4_3c18)]),
        dead: &[
            ("D0", NEXT),
            ("D2", NEXT),
            ("D6", NEXT),
            ("D7", NEXT),
            ("A0", NEXT),
            ("A3", NEXT),
            ("CCR", NEXT),
        ],
    }
}

#[test]
fn every_follow_up_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(&follow_up(), &rom, 0x43_0002, 20_000, at_the_end, |t| {
        engine(t, How::Call, seam::follow_up)
    });
    covered(
        "the end of a stream",
        &[(0x4_5630, 0x4_594c)],
        &[(
            0x4_56a0,
            "the branch before it goes on after it, and nothing goes to it",
        )],
        &ran,
    );
}

/// `cmpi.b #$20` at 0x45680 made `#$21`: it never reads an attack.
#[test]
fn a_broken_reaction_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &follow_up(),
        &routines::patched(&rom, 0x4_5683, 0x20, 0x21),
        8_000,
        at_the_end,
        |t| engine(t, How::Call, seam::follow_up),
        "first difference",
    );
}

// ---- the tables -----------------------------------------------------------------

/// The pointers to the route's tables, each to a pointer for each of the
/// ten opponents, to random data here; the difficulty and the route.
fn route(s: &mut State, rng: &mut Rng) {
    routines::either_mode(s, rng);
    for table in 0..13 {
        let pointers = DATA + 0x40 * table;
        s.set_long(0xff_c01c + 4 * table, pointers);
        for opponent in 0..12 {
            s.set_long(pointers + 4 * opponent, 2 * rng.below(0x2_f000) as u32);
        }
    }
    s.set_byte(0xff_c003, rng.below(5) as u8);
    s.set_byte(0xff_c004, rng.below(2) as u8);
    s.set_byte(0xff_c007, rng.below(4) as u8);
}

#[test]
fn the_tables_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    let mut run = |at: u32, dead, states, routine: fn(&mut Bus<'_>, &mut Regs) -> Left| {
        ran.extend(check(
            &Routine {
                name: "the tables",
                entry: Entry::call(at),
                dead,
            },
            &rom,
            at as u64,
            states,
            route,
            |t| engine(t, How::Call, routine),
        ));
    };
    let copied: &[(&str, &str)] = &[
        ("D0", WHY),
        ("D1", WHY),
        ("D2", WHY),
        ("D3", WHY),
        ("A0", WHY),
        ("A1", WHY),
        ("CCR", WHY),
    ];
    run(0x4_4860, copied, 1_000, seam::moves);
    run(0x4_4880, copied, 2_000, seam::tables);
    covered(
        "the tables",
        &[(0x4_4860, 0x4_4a40)],
        &[(0x4_4a08, "a branch after a return, which nothing goes to")],
        &ran,
    );
}

/// `addi.w #$c0` at 0x44916 made `#$c2`: the moves of a game that
/// started in the USA.
#[test]
fn a_broken_table_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &Routine {
            name: "the tables",
            entry: Entry::call(0x4_4880),
            dead: FLAGS,
        },
        &routines::patched(&rom, 0x4_4919, 0xc0, 0xc2),
        1_000,
        route,
        |t| engine(t, How::Call, seam::tables),
        "first difference",
    );
}
