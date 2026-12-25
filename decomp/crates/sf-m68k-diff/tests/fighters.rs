//! Pass 1 of the fighters: their frame of the fight, the
//! input handler and its command trackers, the start of a move, the
//! frames of a move and what its stream calls, facing, the clamps and the
//! pushing apart.
//!
//! The hits and the CPU's decisions are kept out: a fighter
//! that attacks meets one that cannot be hit, and no stream here calls the
//! CPU's follow-up.

mod routines;

use std::collections::BTreeSet;

use routines::{broken, check, covered, engine, How};
use sf_engine::fighter::Bus;
use sf_engine::seam::fighters as seam;
use sf_engine::seam::places::CPU_PLAYER;
use sf_engine::seam::{Exit as Left, Regs};
use sf_m68k_diff::{Entry, Rng, Routine, State, DATA};

const STATES: usize = 2_000;
const P1: u32 = 0xff_86b0;
const P2: u32 = 0xff_86da;
const OBJECTS: u32 = 0xff_e000;
/// The buffer of the fighters' swap, and before it the length of its last
/// copy.
const SWAP_LONGS: u32 = 0xff_8710;
const SWAP_BUFFER: u32 = 0xff_8712;
/// Where the fighters' objects are: each the first of 24 cells.
const FIGHTERS: [u32; 2] = [0xff_e400, 0xff_ea00];
/// The move tables of Ryu, Ken and some of the CPU's fighters.
const MOVES: [u32; 5] = [0x1_605c, 0x1_662c, 0x1_70dc, 0x1_7a9c, 0x1_81ec];
const FLAGS: &[(&str, &str)] = &[("CCR", "no caller tests the flags")];
const WHY: &str = "its callers load it before they read it";

fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

fn low(register: &mut u32, value: u16) {
    *register = (*register & 0xffff_0000) | value as u32;
}

fn one_in(rng: &mut Rng, n: u64) -> bool {
    rng.below(n) == 0
}

/// Rows and columns, less one each, of at most 24 cells.
fn grid(rng: &mut Rng) -> (u8, u8) {
    let rows = rng.below(6) as u8;
    (rows, rng.below(24 / (rows as u64 + 1)) as u8)
}

/// An attribute: big cells from 0x400, compared signed. Never 0x200, by
/// which the engine turns a pose upside down: no pose of the ROM has it
/// ([`no_pose_is_upside_down_or_too_big`]).
fn attribute(rng: &mut Rng) -> u16 {
    let size = pick(rng, &[0, 0x1ff, 0x400, 0x401, 0x7dff, 0x8000, 0x8400]);
    (size ^ (rng.word() & 0xff)) & !0x200
}

fn strength(rng: &mut Rng) -> u8 {
    pick(
        rng,
        &[
            0, 0, 1, 2, 3, 0x0f, 0x10, 0x11, 0x12, 0x40, 0x80, 0xc0, 0xfe, 0xff,
        ],
    )
}

fn stage(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_c008, pick(rng, &[0, 0x40, 0x80, 0xc0]));
}

/// A fighter's object as the program keeps it: in the middle of the screen,
/// about its edges, or anywhere.
fn fighter(s: &mut State, rng: &mut Rng, object: u32, player: u32) {
    let (rows, cols) = grid(rng);
    s.set_word(object + 2, attribute(rng));
    s.set_byte(object + 0xc, rows);
    s.set_byte(object + 0xd, cols);
    let anywhere = one_in(rng, 8);
    for k in 0..24 {
        let cell = object + 0x40 * k;
        if !anywhere {
            let y = pick(rng, &[0x08, 0x60, 0x90, 0xe0]) + rng.below(0x20) as u16;
            let x = pick(rng, &[0x40, 0x90, 0x100, 0x160]) + rng.below(0x40) as u16;
            s.set_word(cell + 4, y);
            s.set_word(cell + 6, x);
        }
    }
    s.set_byte(object + 8, pick(rng, &[1, 2, 2, 2, 2]));
    s.set_byte(
        object + 9,
        pick(
            rng,
            &[
                0, 0x40, 0x80, 0x81, 0x81, 0xc1, 0xc1, 0xc2, 0xc4, 0x88, 0x89, 0x8a,
            ],
        ),
    );
    let mv = pick(rng, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 0xa, 0xb, 0xc, 0]);
    s.set_byte(object + 0xa, mv);
    s.set_byte(object + 0xb, pick(rng, &[0, 0, 0, 1, 7]));
    s.set_byte(object + 0x33, pick(rng, &[0, 0, 0, 1, 7]));
    // Attacking or not, it cannot be hit.
    let flags = s.byte(object + 0xf) | 8;
    s.set_byte(object + 0xf, flags);
    for sound in 0x10..0x13 {
        if one_in(rng, 3) {
            s.set_byte(object + sound, 0);
        }
    }
    // Half a body's width, by the side.
    for half in 0x16..0x1a {
        let width = rng.below(0x40) as u8;
        s.set_byte(object + half, width);
    }
    for held in [0x34, 0x35] {
        s.set_byte(object + held, strength(rng));
    }
    s.set_byte(
        object + 0x37,
        pick(rng, &[2, 2, 2, 4, 4, 4, 3, 5, 0, 0x80, 7]),
    );
    s.set_long(object + 0x38, player);
}

/// A table of moves `player` can have: a person has Ryu's or Ken's. The
/// input asks for moves the CPU's do not reach to.
fn moves(rng: &mut Rng, player: u32) -> u32 {
    let table = pick(rng, &MOVES);
    match MOVES.iter().position(|&m| m == table) {
        Some(k) if player != CPU_PLAYER => MOVES[k % 2],
        _ => table,
    }
}

/// The swap's buffer as the program leaves it: of a fighter's cells after the
/// first, only the sprite.
fn swap_buffer(s: &mut State) {
    let cells = s.word(SWAP_LONGS) % 25;
    s.set_word(SWAP_LONGS, (16 * cells).saturating_sub(1));
    for cell in 0..24 {
        for byte in 8..0x40 {
            s.set_byte(SWAP_BUFFER + 0x40 * cell + byte, 0);
        }
    }
}

/// Two players and their fighters, by the game's mode, either in either
/// place.
fn fight(s: &mut State, rng: &mut Rng) -> [(u32, u32); 2] {
    swap_buffer(s);
    let mode = pick(rng, &[1, 2, 4]);
    s.set_byte(0xff_c002, mode);
    let players = match mode {
        1 => [P1, P2],
        2 => [P1, CPU_PLAYER],
        _ => [P2, CPU_PLAYER],
    };
    let first = rng.below(2) as usize;
    let objects = [FIGHTERS[first], FIGHTERS[1 - first]];
    for k in 0..2 {
        let (player, object, other) = (players[k], objects[k], objects[1 - k]);
        fighter(s, rng, object, player);
        s.set_long(object + 0x3c, players[1 - k]);
        s.set_word(player + 0xe, (other - OBJECTS) as u16);
        s.set_word(player + 0x10, (object - OBJECTS) as u16);
        s.set_long(player + 0x12, moves(rng, player));
        s.set_byte(player, strength(rng));
        s.set_byte(player + 1, strength(rng));
    }
    stage(s, rng);
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    s.set_byte(0xff_8003, pick(rng, &[0, 0xff, 0xff]));
    [0, 1].map(|k| (players[k], objects[k]))
}

/// D1 as the routines take it: a fighter, and above it the other.
fn at_d1(s: &mut State, rng: &mut Rng) {
    let players = fight(s, rng);
    let (player, _) = pick(rng, &players);
    s.regs.d[1] = (s.word(player + 0xe) as u32) << 16 | s.word(player + 0x10) as u32;
    s.regs.a[0] = player;
}

fn call(
    rom: &[u8],
    at: u32,
    dead: &[(&str, &str)],
    mut prepare: impl FnMut(&mut State, &mut Rng),
    mut translation: impl FnMut(&mut Bus, &mut Regs) -> Left,
) -> BTreeSet<u32> {
    let name = format!("{at:#x}");
    check(
        &Routine {
            name: &name,
            entry: Entry::call(at),
            dead,
        },
        rom,
        0x39_0000_0000 + at as u64,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            prepare(s, rng);
        },
        |t| engine(t, How::Call, &mut translation),
    )
}

// ---- a frame of the fight ------------------------------------------------

/// What a stream calls that goes on at the next entry's frame. (The jump's
/// two ends are the attacks'.)
const CALLS: &[u32] = &[
    0x4_5a7a, 0x4_5ab2, 0x4_5a96, 0x4_54ee, 0x4_54c6, 0x4_548c, 0x4_5ace, 0x4_54ae, 0x4_55de,
    0x4_550a, 0x4_554a, 0x4_5526, 0x4_5566, 0x4_558a, 0x4_594c, 0x4_596e, 0x4_5a34,
];
const JUMP_ATTACKS: [u32; 2] = [0x4_52e0, 0x4_53b6];
const LOW_PUNCH_HOLD: u32 = 0x4_55fc;

fn frame(s: &mut State, rng: &mut Rng, at: u32, attacks: bool) {
    let (rows, cols) = grid(rng);
    s.set_byte(at, pick(rng, &[0, 1, 5, 0xfc]));
    s.set_word(at + 4, attribute(rng));
    s.set_byte(at + 8, rows);
    s.set_byte(at + 9, cols);
    for half in 0xa..0xe {
        s.set_byte(at + half, rng.below(0x40) as u8);
    }
    let flags = s.byte(at + 0x1a) | 8;
    s.set_byte(at + 0x1a, if attacks { flags } else { flags & 0x7f });
}

fn entry(s: &mut State, at: u32, kind: u8, to: u32) {
    s.set_byte(at, kind);
    s.set_long(at + 2, to);
}

/// A made-up stream for the fighter at `object`. `jump`: it may be a jump's,
/// whose attack goes on in the ROM's own frames; in some of those it can be
/// hit, so the other fighter does not attack.
fn stream(s: &mut State, rng: &mut Rng, object: u32, at: u32, jump: bool) {
    s.set_long(object + 0x2c, at);
    let apart = at + 0x100;
    frame(s, rng, apart, jump);
    let mut to = at;
    if one_in(rng, 4) {
        s.set_byte(object + 0x34, 1 + rng.below(3) as u8);
        entry(s, to, 0xff, LOW_PUNCH_HOLD);
        to += 6;
    }
    match rng.below(8) {
        0 => s.set_byte(to, 0xfd),
        1 => entry(s, to, 0xfe, apart),
        2 => frame(s, rng, to, jump),
        n => {
            let routine = if jump && n < 5 {
                s.set_byte(object + 0xa, 9 + rng.below(3) as u8);
                s.set_byte(object + 9, pick(rng, &[0x81, 0xc1, 0xc1]));
                pick(rng, &JUMP_ATTACKS)
            } else {
                pick(rng, CALLS)
            };
            entry(s, to, 0xff, routine);
            // The teleport's three frames; the first is every other call's.
            for next in [6, 0x2c, 0x52] {
                frame(s, rng, to + next, jump);
            }
        }
    }
    // The spins' loops: their counts, and where they go back to.
    for count in [0xff_8704, 0xff_870a] {
        s.set_byte(count, rng.below(3) as u8);
        s.set_long(count + 2, apart);
    }
}

/// The effects' slots, some free.
fn effects(s: &mut State, rng: &mut Rng) {
    let full = one_in(rng, 8);
    for slot in (0xff_e100..0xff_e400).step_by(0x40) {
        s.set_byte(slot + 8, if full { 1 } else { rng.below(2) as u8 });
    }
}

fn a_frame(s: &mut State, rng: &mut Rng) {
    let players = fight(s, rng);
    let jumps = rng.below(2) as usize;
    for (k, (_, object)) in players.into_iter().enumerate() {
        stream(s, rng, object, DATA + 0x200 * k as u32, k == jumps);
        if k != jumps {
            let flags = s.byte(object + 0xf) & 0x7f;
            s.set_byte(object + 0xf, flags);
        }
    }
    effects(s, rng);
    // TIME and the CPU's health, which the shuriken's throw tests.
    for i in 0..3 {
        s.set_byte(0xff_8e18 + i, if i == 0 { 0 } else { rng.below(10) as u8 });
    }
    s.set_byte(CPU_PLAYER + 6, rng.below(4) as u8);
    s.set_byte(CPU_PLAYER + 7, rng.below(9) as u8);
}

/// 0x429f2's callers read D1 (0x3e9ce) and nothing else.
fn frame_scratch() -> Vec<(&'static str, &'static str)> {
    [
        "D0", "D2", "D3", "D4", "D5", "D6", "D7", "A0", "A1", "A2", "A3", "CCR",
    ]
    .into_iter()
    .map(|r| (r, WHY))
    .collect()
}

fn frames(rom: &[u8], states: usize, seed: u64) -> Result<BTreeSet<u32>, String> {
    let dead = frame_scratch();
    sf_m68k_diff::check(
        &Routine {
            name: "a frame of the fighters",
            entry: Entry::call(0x4_29f2),
            dead: &dead,
        },
        rom,
        seed,
        states,
        |s, rng| {
            routines::either_mode(s, rng);
            a_frame(s, rng);
        },
        |t| engine(t, How::Call, seam::run),
    )
}

const FRAMES: &[(u32, u32)] = &[
    (0x3_b828, 0x3_b900),
    (0x4_29f2, 0x4_2d22),
    (0x4_3b6a, 0x4_3bda),
    (0x4_42e2, 0x4_451a),
    (0x4_52e0, 0x4_5630),
    (0x4_594c, 0x4_5af0),
];

#[test]
fn the_fighters_frame_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = frames(&rom, 40_000, 0x39_1000).unwrap_or_else(|e| panic!("{e}"));
    covered("the fighters' frame", FRAMES, &[], &ran);
}

/// `ori.b #$40` at 0x42bdc made `#$20`: a jump's attack is not held.
#[test]
fn a_broken_held_attack_fails_on_the_state() {
    let Some(rom) = routines::rom() else { return };
    let rom = routines::patched(&rom, 0x4_2bdf, 0x40, 0x20);
    let e = frames(&rom, STATES, 0x5eed).expect_err("the broken copy must differ");
    println!("{e}");
    assert!(e.contains("RAM 0xffe"), "{e}");
}

// ---- the input -----------------------------------------------------------

fn an_input(s: &mut State, rng: &mut Rng) {
    let players = fight(s, rng);
    let (player, object) = players[0];
    s.regs.a[0] = player;
    s.set_byte(object + 8, pick(rng, &[2, 2, 2, 2, 2, 8]));
    s.set_byte(
        object + 9,
        pick(
            rng,
            &[
                0, 0, 0, 1, 8, 9, 0x20, 0x40, 0x80, 0x81, 0x82, 0xa0, 0xc0, 0xc1,
            ],
        ),
    );
    s.set_byte(
        players[1].1 + 9,
        pick(rng, &[0, 0x80, 0xc1, 0xc1, 0xc2, 0xc2, 0xc4, 0xc4]),
    );
    if one_in(rng, 2) {
        s.set_word(player, 0);
    }
    // The stick's byte, active low.
    s.set_long(player + 2, 0xff_868e + rng.below(2) as u32);
    for stick in [0xff_868e, 0xff_868f] {
        let held = pick(rng, &[0, 1, 2, 4, 5, 6, 8, 9, 10, 3, 7, 11, 15]);
        s.set_byte(stick, !held ^ (rng.byte() & 0xf0));
    }
    s.set_word(0xff_8f2a, pick(rng, &[0, 3, 0x300, 0xffb, 0xffc, 0xffd]));
    for tracker in [0x16, 0x19, 0x1c] {
        let at = player + tracker;
        s.set_byte(at, pick(rng, &[0, 1, 2, 3, 3, 4]));
        s.set_byte(at + 1, pick(rng, &[0, 1, 0x11, 0x12, 0x13, 0xff]));
        s.set_byte(at + 2, pick(rng, &[0, 0, 0xff]));
    }
}

/// 0x40a6e..0x40a7e is a table no code names.
const INPUT: &[(u32, u32)] = &[(0x4_02f8, 0x4_0b8e), (0x4_0b90, 0x4_0bd4)];

#[test]
fn the_input_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &Routine {
            name: "the input handler",
            entry: Entry::call(0x4_02f8),
            dead: FLAGS,
        },
        &rom,
        0x39_2000,
        60_000,
        |s, rng| {
            routines::either_mode(s, rng);
            an_input(s, rng);
        },
        |t| engine(t, How::Call, seam::input),
    );
    covered("the input", INPUT, &[], &ran);
}

/// `cmpi.b #$12` at 0x40b20 made `#$11`: a command is given up too soon.
#[test]
fn a_broken_tracker_fails_on_the_player() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &Routine {
            name: "the input handler",
            entry: Entry::call(0x4_02f8),
            dead: FLAGS,
        },
        &routines::patched(&rom, 0x4_0b23, 0x12, 0x11),
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            an_input(s, rng);
        },
        |t| engine(t, How::Call, seam::input),
        "RAM 0xff8",
    );
}

#[test]
fn the_strength_tables_match() {
    let Some(rom) = routines::rom() else { return };
    // The attacks' tables, and the bonus stage's (0x4159e).
    let tables = [
        0x4_05b6, 0x4_05be, 0x4_06de, 0x4_0802, 0x4_0884, 0x4_088c, 0x4_0976, 0x4_0986, 0x4_159e,
    ];
    for (at, kick) in [(0x4_0b72, false), (0x4_0b80, true)] {
        let ran = check(
            &Routine {
                name: "the strength",
                entry: Entry::call(at).within(&[(0x4_0b72, 0x4_0bd4)]),
                dead: &[("D3", WHY), ("D4", WHY), ("CCR", WHY)],
            },
            &rom,
            at as u64,
            STATES,
            |s, rng| {
                routines::either_mode(s, rng);
                at_d1(s, rng);
                s.regs.a[3] = pick(rng, &tables);
                let latch = s.regs.a[0] + kick as u32;
                s.set_byte(latch, rng.byte());
            },
            |t| engine(t, How::Call, |bus, r| seam::pick(bus, r, kick)),
        );
        assert!(ran.contains(&0x4_0bc6) && ran.contains(&0x4_0bd2));
    }
}

// ---- moves and places ----------------------------------------------------

#[test]
fn the_starts_of_moves_match() {
    let Some(rom) = routines::rom() else { return };
    let d0 = [("D0", WHY), ("CCR", WHY)];
    let mut ran = call(
        &rom,
        0x4_41b0,
        &d0,
        |s, rng| {
            at_d1(s, rng);
            low(&mut s.regs.d[2], rng.below(0xd) as u16);
        },
        seam::start_move,
    );
    for at in [0x4_4114, 0x4_4128, 0x4_413c, 0x4_4158] {
        ran.extend(call(
            &rom,
            at,
            &d0,
            |s, rng| {
                fight(s, rng);
                for (player, object) in [(P1, 0x400), (P2, 0xa00), (CPU_PLAYER, 0xa00)] {
                    s.set_word(player + 0xe, 0xe00 - object);
                    s.set_word(player + 0x10, object);
                    s.set_long(player + 0x12, pick(rng, &MOVES));
                }
            },
            |bus, r| seam::enter(bus, r, at),
        ));
    }
    covered(
        "the starts of moves",
        &[(0x4_4114, 0x4_4174), (0x4_41b0, 0x4_42e2)],
        &[],
        &ran,
    );
}

#[test]
fn the_places_and_the_facing_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = BTreeSet::new();
    for (at, across) in [(0x4_3be8, true), (0x4_3bda, false)] {
        ran.extend(call(&rom, at, &[], at_d1, |bus, r| {
            seam::centre(bus, r, across)
        }));
    }
    for at in [0x4_3c18, 0x4_3c9a, 0x4_3d7c, 0x4_3fa8, 0x4_405a] {
        ran.extend(call(
            &rom,
            at,
            &[("D0", WHY), ("CCR", WHY)],
            |s, rng| {
                at_d1(s, rng);
                if at == 0x4_3c18 {
                    let me = OBJECTS + (s.regs.d[1] & 0xffff);
                    s.set_byte(me + 9, pick(rng, &[0x89, 0x8a, 0x89, 0x8a, 0x81]));
                }
            },
            |bus, r| seam::place(bus, r, at),
        ));
    }
    covered(
        "the places and the facing",
        &[(0x4_3bda, 0x4_3e82), (0x4_3fa8, 0x4_4114)],
        &[],
        &ran,
    );
}

/// `subi.w #$180` at 0x43cbe made `#$181`: the edge is a pixel on.
#[test]
fn a_broken_edge_fails_on_the_place() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &Routine {
            name: "0x43c9a",
            entry: Entry::call(0x4_3c9a),
            dead: &[("D0", WHY), ("CCR", WHY)],
        },
        &routines::patched(&rom, 0x4_3cc1, 0x80, 0x81),
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            at_d1(s, rng);
        },
        |t| engine(t, How::Call, |bus, r| seam::place(bus, r, 0x4_3c9a)),
        "RAM 0xffe",
    );
}

/// The moves' headers, 0x30 bytes each: Ryu's, Ken's, then the CPU's
/// fighters'.
const HEADERS: std::ops::Range<u32> = 0x1_605c..0x1_845c;
/// The sixth move of the fourth opponent's: its stream begins six bytes too
/// early, at a frame of 2,616 cells. The opponent's tables never start it.
const BROKEN_HEADER: u32 = 0x1_743c;
/// The frames and the streams of them lie below the first header.
const STREAMS: std::ops::Range<u32> = 0x400..0x1_605c;

/// No pose in the ROM has the attribute 0x200, nor more than the 24 cells a
/// fighter's place has: not in a move's header, nor in a stream that a header, a jump's attack or a CPU's record (a stream,
/// then the state it sets, busy) leads to.
#[test]
fn no_pose_is_upside_down_or_too_big() {
    let Some(rom) = routines::rom() else { return };
    let byte = |a: u32| rom[a as usize];
    let word = |a: u32| (byte(a) as u32) << 8 | byte(a + 1) as u32;
    let long = |a: u32| word(a) << 16 | word(a + 2);
    let cells = |rows: u32| (byte(rows) as u32 + 1) * (byte(rows + 1) as u32 + 1);
    let mut left = Vec::new();
    for header in HEADERS.step_by(0x30) {
        assert_eq!(word(header + 2) & 0x200, 0, "the header at {header:#x}");
        assert!(cells(header + 0xc) <= 24, "the header at {header:#x}");
        if header != BROKEN_HEADER {
            left.push(long(header + 0x2c));
        }
    }
    for table in [0x4_5386, 0x4_539e, 0x4_545c, 0x4_5474] {
        for jump in 0..3 {
            let streams = long(table + 8 * jump + 4);
            left.extend((0..3).map(|k| word(streams + 2 * k)));
        }
    }
    // The records are not all found from the code, so whatever looks like
    // one is taken: it leads to a frame of at most 24 cells whose hit
    // function is one, to a call, or to an end.
    let mut looked_like_one = Vec::new();
    let hits = |a: u32| a == 0 || (0x4_5af0..0x4_8136).contains(&a);
    for record in (0x400..0x3_d000).step_by(2) {
        let stream = long(record);
        if !STREAMS.contains(&stream) || stream & 1 != 0 || byte(record + 4) & 0x80 == 0 {
            continue;
        }
        let is_one = match byte(stream) {
            0xff => (0x4_52e0..0x4_5af0).contains(&long(stream + 2)),
            0xfe => false,
            0xfd => true,
            _ => cells(stream + 8) <= 24 && hits(long(stream + 0x1c)),
        };
        if is_one {
            looked_like_one.push(stream);
        }
    }
    let mut seen = BTreeSet::new();
    let mut frames = 0;
    for (mut left, records) in [(left, false), (looked_like_one, true)] {
        while let Some(at) = left.pop() {
            if !STREAMS.contains(&at) || !seen.insert(at) {
                continue;
            }
            match byte(at) {
                0xff => {
                    let next: &[u32] = match long(at + 2) {
                        // The CPU's follow-up goes on after a word more, too.
                        0x4_5630 => &[6, 8],
                        0x4_5a34 => &[6, 0x2c, 0x52],
                        _ => &[6],
                    };
                    left.extend(next.iter().map(|n| at + n));
                }
                0xfe => left.push(long(at + 2)),
                0xfd => {}
                _ => {
                    assert_eq!(word(at + 4) & 0x200, 0, "the frame at {at:#x}");
                    if records && cells(at + 8) > 24 {
                        // What led here was no record.
                        continue;
                    }
                    assert!(cells(at + 8) <= 24, "the frame at {at:#x}");
                    frames += 1;
                    left.push(at + 0x20);
                }
            }
        }
    }
    println!("{frames} frames");
    assert!(frames > 1_300, "{frames} frames");
}
