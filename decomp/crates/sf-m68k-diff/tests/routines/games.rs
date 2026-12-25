//! The memory the flow's steps start with: random but for what the program
//! keeps in range, or a frame of a game the engine plays.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::steps;
use sf_engine::power_on::PowerOnMachine;
use sf_engine::seam::places::{self, At};
use sf_m68k_diff::{self as diff, Exit, Rng, State, Translated};

pub fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

/// What the game flow reads, as the program keeps it: the settings and the
/// match's counters in their ranges, and pointers to what they point to.
/// The rest of the memory is random.
pub fn settings(s: &mut State, rng: &mut Rng) {
    // Demo (0) or a game, the mode, the stage and its fight, the country.
    s.set_byte(0xff_8003, pick(rng, &[0, 0xff]));
    s.set_byte(0xff_c002, pick(rng, &[1, 2, 4]));
    s.set_byte(0xff_c003, rng.below(5) as u8);
    s.set_byte(0xff_c004, rng.below(2) as u8);
    s.set_byte(0xff_c006, rng.below(4) as u8);
    s.set_byte(0xff_c009, pick(rng, &[0, 1, 2, 4]));
    s.set_byte(0xff_c00a, rng.below(3) as u8);
    // The event waits' bit, the sound queue, the credits.
    if rng.below(2) == 0 {
        s.set_byte(0xff_c008, s.byte(0xff_c008) & !0x20);
    }
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
    s.set_long(0xff_865a, pick(rng, &[0, 1, 2, 0x100, 9]));
    // The players: their inputs, the fighters' owners, the round's winner.
    s.set_long(0xff_86b2, 0xff_868f);
    s.set_long(0xff_86dc, 0xff_868e);
    let mode = s.byte(0xff_c002);
    let (a, b) = match mode {
        2 => (0xff_86b0, places::CPU_PLAYER),
        4 => (0xff_86da, places::CPU_PLAYER),
        _ => (0xff_86b0, 0xff_86da),
    };
    for (own, other, fighter, theirs) in [(a, b, 0xff_e400, 0xa00), (b, a, 0xff_ea00, 0x400)] {
        s.set_long(fighter + 0x38, own);
        s.set_long(fighter + 0x3c, other);
        s.set_word(own + 0x0e, theirs);
        s.set_word(own + 0x10, 0xe00 - theirs);
    }
    s.set_long(0xff_8e38, pick(rng, &[a, b]));
    ranking(s, rng);
    start_screens(s, rng);
}

/// What the start screen, the country select and the continue screen test:
/// their blink counts and timers about to end or at the values they wait
/// for, the stick's directions, a button let go, the continues left.
pub fn start_screens(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_c01a, pick(rng, &[0x0d, 0x0e, 0x0f]));
    s.set_byte(0xff_c01b, pick(rng, &[0x1c, 0x1d, 0x1e]));
    s.set_byte(0xff_c005, pick(rng, &[0, 1]));
    s.set_byte(0xff_8e35, pick(rng, &[0, 0, 0, 1]));
    if rng.below(4) != 0 {
        s.set_word(0xff_86b0, 0);
    }
    s.set_byte(0xff_868f, !pick(rng, &[0, 1, 2, 4, 8, 3, 0x0c]));
    s.set_byte(0xff_8e1e, rng.below(10) as u8);
    s.set_byte(0xff_8e1f, rng.below(10) as u8);
    for timer in [0xff_8e20, 0xff_8e2c] {
        s.set_word(timer, pick(rng, &[0x909, 0x303, 0x501]));
    }
    for done in [0xff_8e23, 0xff_8e29, 0xff_8e2f] {
        s.set_byte(done, pick(rng, &[0, 1]));
    }
    s.set_byte(0xff_c000, rng.below(7) as u8);
    s.set_byte(0xff_c001, rng.below(7) as u8);
    s.inputs[6] |= rng.word();
}

/// The ranking, ten entries, each two text cells, a mark and digits, and
/// the name entry's player and entry in it.
pub fn ranking(s: &mut State, rng: &mut Rng) {
    for k in 0..10 {
        let e = 0xff_8e6e + 16 * k;
        s.set_word(e, 2 * rng.below(0x700) as u16);
        s.set_word(e + 2, 2 * rng.below(0x700) as u16);
        s.set_byte(e + 4, 0);
        for i in 5..13 {
            s.set_byte(e + i, rng.below(10) as u8);
        }
    }
    // Some scores in it are the player's own; mostly one entry is marked.
    for player in [0xff_86b0, 0xff_86da] {
        if rng.below(2) == 0 {
            let e = 0xff_8e6e + 16 * rng.below(10) as u32;
            for i in 0..7 {
                s.set_byte(player + 0x22 + i, s.byte(e + 5 + i));
            }
        }
    }
    if rng.below(4) != 0 {
        s.set_byte(0xff_8e6e + 16 * rng.below(10) as u32 + 4, 0xff);
    }
    let player = pick(rng, &[0xff_86b0, 0xff_86da]);
    s.set_long(0xff_8e5e, player);
    s.set_long(
        0xff_8e62,
        if player == 0xff_86b0 {
            0xff_868f
        } else {
            0xff_868e
        },
    );
    s.set_long(0xff_8e66, 0xff_8e6e + 16 * rng.below(10) as u32);
}

/// Games the engine plays from power-on: the memory of each frame in which
/// slot 1's fight runs.
pub fn games(rom: &[u8]) -> &'static [State] {
    static GAMES: OnceLock<Vec<State>> = OnceLock::new();
    GAMES.get_or_init(|| play(rom))
}

pub fn play(rom: &[u8]) -> Vec<State> {
    let mut rng = Rng::new(0x35);
    let mut kept = Vec::new();
    // One player; two; and two where P1 stands still, so that P2 wins the
    // match and goes on alone against the CPU.
    for (two, idle) in [(false, false), (true, false), (true, true)] {
        let mut m = PowerOnMachine::new(rom.to_vec());
        for frame in 0..12_000u32 {
            let coin = (800..805).contains(&frame) || (840..845).contains(&frame);
            let start = frame > 900 && frame % 40 < 5;
            m.set_cabinet_inputs(coin, false, start && !two, start && two, false);
            if frame % 7 == 0 {
                let b = |rng: &mut Rng| rng.below(4) == 0;
                m.set_p1_direction(b(&mut rng), b(&mut rng), b(&mut rng), b(&mut rng));
                m.set_p2_direction(b(&mut rng), b(&mut rng), b(&mut rng), b(&mut rng));
                m.set_p1_buttons(std::array::from_fn(|_| b(&mut rng) && !idle));
                m.set_p2_buttons(std::array::from_fn(|_| b(&mut rng)));
            }
            m.step();
            if frame % 5 == 0 && places::sleeping(&m, 1).is_some_and(|at| at.in_round()) {
                let mut s = State::random(&mut rng);
                steps::state_of(&m, &mut s);
                kept.push(s);
            }
        }
    }
    kept
}

/// A frame of a game, with what the flow tests about it changed: the
/// round's counters and winner, the time, a fighter knocked out or still
/// in a move.
pub fn fighting(s: &mut State, rng: &mut Rng, games: &[State], at: &At) {
    *s = pick_state(games, rng);
    if !at.fights() {
        ranking(s, rng);
        start_screens(s, rng);
    }
    s.set_byte(0xff_c00a, rng.below(3) as u8);
    s.set_byte(0xff_c009, pick(rng, &[0, 1, 2, 4]));
    if !at.in_round() {
        s.set_byte(0xff_c003, rng.below(5) as u8);
        s.set_byte(0xff_c004, rng.below(2) as u8);
    }
    if rng.below(2) == 0 {
        s.set_byte(0xff_c008, s.byte(0xff_c008) ^ 0x20);
    }
    if rng.below(4) == 0 {
        s.set_byte(0xff_c008, 0x10);
    }
    if rng.below(4) == 0 {
        s.set_byte(0xff_8003, 0);
    }
    if rng.below(4) == 0 {
        s.set_word(0xff_8e18, 0);
        s.set_byte(0xff_8e1a, 0);
    }
    let fighters = [0xff_e400, 0xff_ea00];
    for f in fighters {
        if rng.below(4) == 0 {
            s.set_byte(f + 8, 8);
        }
        if rng.below(2) == 0 {
            s.set_byte(f + 9, s.byte(f + 9) & 0x7f);
        }
        let player = (s.word(f + 0x38) as u32) << 16 | s.word(f + 0x3a) as u32;
        s.set_byte(player + 8, rng.below(3) as u8);
        // A round's result has a winner; the first round has none before it.
        if rng.below(4) == 0 || (s.word(0xff_8e38), s.word(0xff_8e3a)) == (0, 0) {
            s.set_long(0xff_8e38, player);
        }
    }
    if at.settles_ko() && fighters.iter().all(|f| s.byte(f + 8) != 8) {
        s.set_byte(pick(rng, &fighters) + 8, 8);
    }
}

pub fn pick_state(games: &[State], rng: &mut Rng) -> State {
    let mut s = games[rng.below(games.len() as u64) as usize].clone();
    let r = State::random(rng);
    s.regs = r.regs;
    s.inputs = r.inputs;
    s
}

/// The memory a step from `at` starts with: random but for what the flow
/// keeps in range, or a frame of a game. The fight's own code (the
/// fighters, the CPU, the camera) is only given the latter.
pub fn memory(s: &mut State, rng: &mut Rng, games: &[State], at: &At) {
    if at.fights() || rng.below(2) == 0 {
        fighting(s, rng, games, at);
    } else {
        settings(s, rng);
        no_effects(s, rng);
    }
    if at.marks_entry() {
        s.set_byte(0xff_8e6e + 16 * rng.below(10) as u32 + 4, 0xff);
    }
}

/// The effects' slots, empty.
pub fn no_effects(s: &mut State, rng: &mut Rng) {
    for a in (0xff_e000..0xff_e400).step_by(0x40) {
        s.set_long(a + 4, 0);
        s.set_byte(a + 8, 0);
        // A new effect keeps the owners its slot had.
        let players = [0, 0xff_86b0, 0xff_86da, places::CPU_PLAYER];
        s.set_long(a + 0x20, pick(rng, &players));
        s.set_long(a + 0x24, pick(rng, &players));
    }
}

/// What `f` makes of the engine's view of a state.
pub fn with_bus<T>(rom: &[u8], s: &State, f: impl FnOnce(&mut sf_engine::fighter::Bus) -> T) -> T {
    let mut made = None;
    diff::run_translation(rom, s, |t| {
        made = Some(f(t.bus));
        Translated {
            exit: Exit::Return,
            cycles: None,
        }
    })
    .unwrap();
    made.unwrap()
}

pub fn step(
    rom: &[u8],
    seed: u64,
    states: usize,
    slot: u8,
    at: At,
    entry: Option<u32>,
    prepare: impl FnMut(&mut State, &mut Rng),
) -> BTreeSet<u32> {
    steps::check(rom, seed, states, slot, at, entry, prepare).unwrap_or_else(|e| panic!("{e}"))
}

/// States a broken copy gets to show itself.
const BROKEN_STATES: usize = 2_000;

/// Steps of a broken copy of the original: one must fail, with `expect` in
/// its report.
pub fn broken_step(
    rom: &[u8],
    slot: u8,
    at: At,
    expect: &str,
    prepare: impl FnMut(&mut State, &mut Rng),
) {
    let err = steps::check(rom, 0x5eed, BROKEN_STATES, slot, at, None, prepare)
        .expect_err("the broken copy must differ");
    println!("{err}");
    assert!(err.contains(expect), "{err}");
}
