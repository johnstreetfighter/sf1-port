//! Pass 1 of the hits: a fighter's attack against the other
//! and the frame's hit function, the damage and the reaction; an effect's
//! collisions and their handlers; the health.

mod routines;

use std::collections::BTreeSet;

use routines::{broken, check, covered, engine, How};
use sf_engine::fighter::Bus;
use sf_engine::seam::places::CPU_PLAYER;
use sf_engine::seam::{display, hits as seam, Exit as Left, Regs};
use sf_m68k_diff::{Entry, Rng, Routine, State, DATA};

const P1: u32 = 0xff_86b0;
const P2: u32 = 0xff_86da;
const PLAYERS: [u32; 3] = [P1, P2, CPU_PLAYER];
const OBJECTS: u32 = 0xff_e000;
const FIGHTERS: [u32; 2] = [0xff_e400, 0xff_ea00];
const FLAGS: &[(&str, &str)] = &[("CCR", "no caller tests the flags")];
const WHY: &str = "its callers load it before they read it";

/// The frames' hit functions, by whose attacks they are.
const HIT_FUNCTIONS: [&[u32]; 12] = [
    // Ryu's and Ken's: punches, kicks, low and in a jump.
    &[
        0x45af0, 0x45afa, 0x45b7e, 0x45b88, 0x45c0c, 0x45c16, 0x45c98, 0x45ca2, 0x4602a, 0x46034,
        0x460b8, 0x460d8, 0x46164, 0x46184, 0x461a4, 0x461c4,
    ],
    &[
        0x45d26, 0x45d44, 0x45e10, 0x45e2e, 0x46250, 0x4625a, 0x46300, 0x4630a, 0x4638e, 0x46398,
        0x463ae, 0x463b8, 0x463ce, 0x463d8,
    ],
    // The Shoryuken and the Tatsumaki.
    &[0x45efa, 0x45f04, 0x45f5a, 0x45f64],
    // The CPU's fighters: Geki, Retsu, Mike, Joe, Lee, Gen, Birdie, Eagle,
    // Adon and Sagat.
    &[0x46492, 0x46500, 0x4656e, 0x465dc],
    &[
        0x4664a, 0x466b8, 0x46726, 0x46794, 0x46802, 0x46870, 0x468de,
    ],
    &[0x4692e, 0x4699c, 0x46a0a, 0x46a78],
    &[
        0x46ae6, 0x46b54, 0x46bc2, 0x46c30, 0x46c9e, 0x46d0c, 0x46d7a, 0x46de8,
    ],
    &[
        0x46e56, 0x46ec4, 0x46f32, 0x46fa0, 0x4700e, 0x4707c, 0x470ea, 0x47158, 0x471c6,
    ],
    &[
        0x47234, 0x472a2, 0x47310, 0x4737e, 0x473ec, 0x4745a, 0x474c8, 0x47536,
    ],
    &[
        0x475a4, 0x47612, 0x47680, 0x476ee, 0x4775c, 0x477ca, 0x47838, 0x478a6,
    ],
    &[
        0x47914, 0x47982, 0x479f0, 0x47a5e, 0x47acc, 0x47b3a, 0x47ba8,
    ],
    &[
        0x47c16, 0x47c84, 0x47cf2, 0x47d60, 0x47dce, 0x47e3c, 0x47eaa, 0x47f18, 0x47f86, 0x47ff4,
        0x48062, 0x480d0,
    ],
];

fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

fn one_in(rng: &mut Rng, n: u64) -> bool {
    rng.below(n) == 0
}

fn small(s: &mut State, rng: &mut Rng, at: u32, below: u64) {
    s.set_byte(at, rng.below(below) as u8);
}

/// A fighter near the middle of the screen, or anywhere at all, attacking
/// with `hit`, its boxes about its body.
fn fighter(s: &mut State, rng: &mut Rng, object: u32, player: u32, hit: u32) {
    let rows = rng.below(6) as u8;
    s.set_byte(object + 0xc, rows);
    s.set_byte(object + 0xd, rng.below(24 / (rows as u64 + 1)) as u8);
    s.set_word(
        object + 2,
        pick(rng, &[0, 0x401, 0x100, 0x500]) + (rng.word() & 0xff),
    );
    if !one_in(rng, 16) {
        s.set_word(object + 4, 0x60 + rng.below(0x30) as u16);
        s.set_word(object + 6, 0xe0 + rng.below(0x40) as u16);
    }
    s.set_byte(object + 8, pick(rng, &[1, 2, 2, 2, 8]));
    s.set_byte(
        object + 9,
        pick(
            rng,
            &[
                0, 0x20, 0x22, 0x24, 0x22, 0x24, 0x08, 0x81, 0x82, 0xc1, 0xc4,
            ],
        ),
    );
    s.set_byte(object + 0xa, pick(rng, &[1, 1, 4, 8, 5, 0x20, 0x21]));
    s.set_byte(object + 0xb, rng.below(5) as u8);
    s.set_byte(object + 0x33, pick(rng, &[0, 0, 1, 2, 3, 9]));
    s.set_byte(object + 0xf, pick(rng, &[0x80, 0x80, 0x80, 0x80, 0, 0x88]));
    // The boxes: where from the centre, and half of how far.
    for field in (0x1a..0x26).step_by(2) {
        s.set_byte(object + field, (rng.below(0x20) as u8).wrapping_sub(0x10));
        small(s, rng, object + field + 1, 0x30);
    }
    s.set_long(object + 0x28, hit);
    s.set_byte(object + 0x34, 1 + rng.below(4) as u8);
    s.set_byte(object + 0x37, pick(rng, &[2, 4]));
    s.set_long(object + 0x38, player);
}

fn digits(s: &mut State, rng: &mut Rng, from: u32) {
    for i in 0..8 {
        small(s, rng, from + i, 10);
    }
}

/// Two players, their health, scores and fighters, the CPU's reactions, and
/// the effects' slots. `hits` are the first fighter's hit functions.
fn fight(s: &mut State, rng: &mut Rng, hits: &[u32]) -> [(u32, u32); 2] {
    let mode = pick(rng, &[1, 2, 4]);
    s.set_byte(0xff_c002, mode);
    let mut players = match mode {
        1 => [P1, P2],
        2 => [P1, CPU_PLAYER],
        _ => [P2, CPU_PLAYER],
    };
    if one_in(rng, 2) {
        players.swap(0, 1);
    }
    let first = rng.below(2) as usize;
    let objects = [FIGHTERS[first], FIGHTERS[1 - first]];
    for k in 0..2 {
        let (player, object, other) = (players[k], objects[k], objects[1 - k]);
        let hit = pick(rng, hits);
        fighter(s, rng, object, player, hit);
        s.set_long(object + 0x3c, players[1 - k]);
        s.set_word(player + 0xe, (other - OBJECTS) as u16);
        s.set_word(player + 0x10, (object - OBJECTS) as u16);
        // The health, some near its end.
        small(s, rng, player + 6, 5);
        let cells = pick(rng, &[1, 3, 12]);
        small(s, rng, player + 7, cells);
        s.set_word(player + 0xa, 2 * rng.below(0x600) as u16);
        s.set_word(player + 0x20, 2 * rng.below(0x600) as u16);
        digits(s, rng, player + 0x22);
    }
    digits(s, rng, 0xff_c012);
    digits(s, rng, 0xff_8f18);
    s.set_byte(0xff_8003, pick(rng, &[0, 0xff, 0xff, 0xff]));
    s.set_byte(0xff_c003, rng.below(6) as u8);
    s.set_byte(0xff_c004, rng.below(2) as u8);
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    // The CPU's reactions: a table for each of its fighters.
    for (table, at) in [(0xff_c050, DATA), (0xff_c054, DATA + 0x40)] {
        s.set_long(table, at);
        for k in 0..12 {
            let reactions = pick(rng, &[0x4_4662, 0x4_46ca, 0x4_473a, 0x4_479c, DATA + 0x400]);
            s.set_long(at + 4 * k, reactions);
        }
    }
    for slot in (0xff_e100..0xff_e400).step_by(0x40) {
        s.set_byte(slot + 8, pick(rng, &[0, 1, 2]));
        s.set_byte(slot + 0xe, 0);
        s.set_long(slot + 0x20, players[0]);
        s.set_long(slot + 0x24, players[1]);
    }
    [0, 1].map(|k| (players[k], objects[k]))
}

// ---- a fighter's attack ----------------------------------------------------

fn an_attack(s: &mut State, rng: &mut Rng, hits: &[u32]) {
    routines::either_mode(s, rng);
    let [(player, _), _] = fight(s, rng, hits);
    s.regs.d[1] = (s.word(player + 0xe) as u32) << 16 | s.word(player + 0x10) as u32;
}

fn attack() -> Routine<'static> {
    Routine {
        name: "a fighter's attack",
        entry: Entry::call(0x4_3e82),
        dead: &[("D0", WHY), ("CCR", WHY)],
    }
}

/// The Tatsumaki and the reactions at 0x4814c.. are data; the ranges end
/// where the hit functions do.
const ATTACKS: &[(u32, u32)] = &[
    (0x3_b9f0, 0x3_ba0e),
    (0x3_c034, 0x3_c0a6),
    (0x4_3e82, 0x4_3fa8),
    (0x4_451a, 0x4_4860),
    (0x4_5af0, 0x4_813e),
];

#[test]
fn every_attack_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran: BTreeSet<u32> = std::thread::scope(|scope| {
        let runs: Vec<_> = HIT_FUNCTIONS
            .iter()
            .enumerate()
            .map(|(k, hits)| {
                let rom = &rom;
                scope.spawn(move || {
                    check(
                        &attack(),
                        rom,
                        0x41_0000 + k as u64,
                        400 * hits.len(),
                        |s, rng| an_attack(s, rng, hits),
                        |t| engine(t, How::Call, seam::judge),
                    )
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().expect("the attacks match"))
            .collect()
    });
    covered("the attacks", ATTACKS, &[], &ran);
}

/// `cmpi.b #$4` at 0x45b02 made `#$5`: a light punch is not guarded.
#[test]
fn a_broken_guard_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &attack(),
        &routines::patched(&rom, 0x4_5b05, 4, 5),
        2_000,
        |s, rng| an_attack(s, rng, &[0x4_5af0]),
        |t| engine(t, How::Call, seam::judge),
        "RAM 0xff8",
    );
}

/// `subi.w #$30` at 0x447ea made `#$31`: the CPU reacts with another move.
#[test]
fn a_broken_reaction_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &attack(),
        &routines::patched(&rom, 0x4_47ed, 0x30, 0x31),
        4_000,
        |s, rng| an_attack(s, rng, &[0x4_5af0]),
        |t| engine(t, How::Call, seam::judge),
        "RAM 0xff",
    );
}

// ---- an effect's collisions --------------------------------------------------

/// The ROM's templates that collide: their bits, and the handlers against
/// the fighter, its attack, and another projectile.
const COLLIDING: [(u8, u32, u32, u32); 9] = [
    (0xc0, 0x4_3348, 0x4_3396, 0),        // the shurikens and the smoke
    (0xe0, 0x4_33ba, 0x4_3490, 0x4_3476), // the Hadoken
    (0x80, 0x4_34d6, 0, 0),               // 0x1871c, which no stream makes
    (0xa0, 0x4_3652, 0, 0x4_3476),        // the Tiger Shot
    (0x40, 0, 0x4_34e4, 0),               // the bonus stages' blocks
    (0x40, 0, 0x4_352c, 0),
    (0x40, 0, 0x4_357a, 0),
    (0x40, 0, 0x4_35c2, 0),
    (0x40, 0, 0x4_360a, 0),
];

/// The effects of a fight, each of one of the templates, most of them about
/// the middle of the screen; its stream is a frame or a jump to one.
fn effects(s: &mut State, rng: &mut Rng) {
    routines::either_mode(s, rng);
    let players = fight(s, rng, &[0x4_5af0]);
    let crowd = one_in(rng, 4);
    for (k, slot) in (0xff_e100..0xff_e400).step_by(0x40).enumerate() {
        let live = crowd || k as u64 == rng.below(4);
        s.set_byte(slot + 8, if live { pick(rng, &[1, 2]) } else { 0 });
        s.set_byte(slot + 9, pick(rng, &[0, 1, 7]));
        let (bits, fighter, attack, projectile) = pick(rng, &COLLIDING);
        s.set_byte(slot + 0xe, if live { bits } else { 0 });
        s.set_long(slot + 0x14, fighter);
        s.set_long(slot + 0x18, attack);
        s.set_long(slot + 0x1c, projectile);
        let owner = rng.below(2) as usize;
        s.set_long(slot + 0x20, players[owner].0);
        s.set_long(slot + 0x24, players[1 - owner].0);
        if !one_in(rng, 16) {
            s.set_word(slot + 4, 0x70 + rng.below(0x40) as u16);
            s.set_word(slot + 6, 0xe0 + rng.below(0x50) as u16);
        }
        s.set_word(slot + 2, pick(rng, &[0, 0x400]));
        for step in [0xa, 0xb] {
            s.set_byte(slot + step, (rng.below(9) as u8).wrapping_sub(4));
        }
        small(s, rng, slot + 0xc, 0x20);
        small(s, rng, slot + 0xd, 0x20);
        let stream = DATA + 0x200 + 0x20 * k as u32;
        s.set_long(slot + 0x10, stream);
        s.set_byte(stream, 1 + rng.below(0x40) as u8);
    }
}

fn collisions() -> Routine<'static> {
    Routine {
        name: "the effects' collisions",
        entry: Entry::call(0x4_2d22),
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
fn every_effect_collision_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(&collisions(), &rom, 0x41_1000, 20_000, effects, |t| {
        engine(t, How::Call, display::run_effects)
    });
    covered(
        "the effects' collisions",
        &[
            (0x4_2d6e, 0x4_2dd2),
            (0x4_30b6, 0x4_3234),
            (0x4_3348, 0x4_36b8),
        ],
        &[],
        &ran,
    );
}

/// `andi.b #$20` at 0x433d6 made `#$10`: a guarded Hadoken hits in full.
#[test]
fn a_broken_hadoken_guard_fails() {
    let Some(rom) = routines::rom() else { return };
    broken(
        &collisions(),
        &routines::patched(&rom, 0x4_33d9, 0x20, 0x10),
        4_000,
        effects,
        |t| engine(t, How::Call, display::run_effects),
        "RAM 0xff",
    );
}

// ---- the health ----------------------------------------------------------------

#[test]
fn the_health_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &Routine {
            name: "the health",
            entry: Entry::call(0x3_c0b0),
            dead: FLAGS,
        },
        &rom,
        0x41_2000,
        2_000,
        |s, rng| {
            routines::either_mode(s, rng);
            s.regs.a[0] = pick(rng, &PLAYERS);
        },
        |t| {
            engine(t, How::Call, |bus: &mut Bus, r: &mut Regs| -> Left {
                seam::health(bus, r)
            })
        },
    );
    covered("the health", &[(0x3_c0b0, 0x3_c0c4)], &[], &ran);
}
