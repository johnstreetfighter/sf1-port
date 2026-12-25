//! A task's steps, each from one sleep to the next: the original resumed
//! where the engine's continuation stands ([`places`]), and both run to
//! their next sleep.

use std::collections::BTreeSet;

use sf_engine::fighter::Bus;
use sf_engine::power_on::PowerOnMachine;
use sf_engine::seam::places::{self, At, Place, Stop};
use sf_m68k_diff::{self as diff, Entry, Exit, Regs, Rng, Routine, State, Translated};

/// Where a sleep returns: `movem.l (A7)+,D0-D7/A0-A6`, then the returns
/// through 0x3b5a8 into the task.
const WAKE: u32 = 0x3b254;
const SLEEP_RETURN: u32 = 0x3b5a8;
const SLEEP: Exit = Exit::Trap { n: 2, at: 0x3b252 };
/// The auxiliary control's port, of the output words, and its copy.
const AUX_PORT: usize = 1;
const AUX_CONTROL: u32 = 0xff_8686;
/// Where a task ends itself.
const TASK_EXIT: Exit = Exit::Trap { n: 3, at: 0x3b29a };
/// The supervisor stack the scheduler sets (0x3b19a).
const SUPERVISOR_STACK: u32 = 0xff_8222;
/// The registers a sleep saves, then its return and the task's.
const SAVED: u32 = 60;
const FRAME: u32 = SAVED + 8;

const REGISTERS: &[(&str, &str)] = {
    const WHY: &str = "saved on the task's stack: the place is compared there";
    &[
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
        ("USP", WHY),
        ("CCR", WHY),
    ]
};

fn place_in(rom: &[u8], s: &State, of: impl FnOnce(&Bus) -> Place) -> Place {
    let mut place = None;
    diff::run_translation(rom, s, |t| {
        place = Some(of(t.bus));
        Translated {
            exit: Exit::Return,
            cycles: None,
        }
    })
    .unwrap();
    place.unwrap()
}

fn long(s: &State, a: u32) -> u32 {
    (s.word(a) as u32) << 16 | s.word(a + 2) as u32
}

/// The state's registers and stack made those of `slot`'s task, asleep at
/// `at` and just woken. Every register the task does not read is random.
/// Returns the bytes from the stack pointer to the stack's top, and how
/// many of them the power meter left there.
fn asleep(s: &mut State, rng: &mut Rng, slot: u8, place: &Place) -> (u32, u32) {
    let place = match &place.other {
        Some(other) if rng.below(2) == 0 => other,
        _ => place,
    };
    let left = match place.struck {
        true => pick(rng, &LEFT),
        false => 0,
    };
    super::bases(s);
    for live in place.live.iter().chain(&place.given) {
        let v = live.values[rng.below(live.values.len() as u64) as usize];
        let r = match live.reg {
            n @ 0..=7 => &mut s.regs.d[n],
            n => &mut s.regs.a[n - 8],
        };
        *r = (*r & !live.mask) | v;
    }
    let depth = FRAME + place.stack.len() as u32 + left;
    let top = places::stack_top(slot);
    let usp = top - depth;
    s.regs.sr &= 0x001f;
    s.regs.usp = usp;
    s.regs.ssp = SUPERVISOR_STACK;
    for n in 0..8 {
        s.set_long(usp + 4 * n as u32, s.regs.d[n]);
    }
    for n in 0..7 {
        s.set_long(usp + 32 + 4 * n as u32, s.regs.a[n]);
    }
    s.set_long(usp + SAVED, SLEEP_RETURN);
    let resume = place.resume[rng.below(place.resume.len() as u64) as usize];
    s.set_long(usp + SAVED + 4, resume);
    for (i, b) in place.stack.iter().enumerate() {
        s.set_byte(usp + FRAME + i as u32, b.unwrap_or(rng.byte()));
    }
    (depth, left)
}

/// What the power meter may leave on the stack for good: nothing, or its
/// count.
const LEFT: [u32; 2] = [0, 2];

fn pick<T: Copy>(rng: &mut Rng, of: &[T]) -> T {
    of[rng.below(of.len() as u64) as usize]
}

/// The original's task, asleep in `s`, stands at `place`, with one of
/// `left` bytes left on its stack.
fn stands_at(s: &State, slot: u8, place: &Place, left: &[u32]) -> Result<(), String> {
    match (stands_at_one(s, slot, place, left), &place.other) {
        (Err(_), Some(other)) => stands_at_one(s, slot, other, left),
        (stands, _) => stands,
    }
}

fn stands_at_one(s: &State, slot: u8, place: &Place, left: &[u32]) -> Result<(), String> {
    let usp = s.regs.usp;
    if long(s, usp + SAVED) != SLEEP_RETURN {
        return Err("it does not sleep through the sleep helpers".into());
    }
    let resume = long(s, usp + SAVED + 4);
    if !place.resume.contains(&resume) {
        return Err(format!(
            "it goes on at {resume:#x}, not {:x?}",
            place.resume
        ));
    }
    let depth = places::stack_top(slot).wrapping_sub(usp);
    let expected = FRAME + place.stack.len() as u32;
    if !left.iter().any(|left| depth == expected + left) {
        return Err(format!(
            "{depth} bytes on its stack, not {}",
            FRAME as usize + place.stack.len()
        ));
    }
    for (i, b) in place.stack.iter().enumerate() {
        let a = usp + FRAME + i as u32;
        if b.is_some_and(|b| b != s.byte(a)) {
            return Err(format!(
                "its stack at {a:#x} is {:#x}, not {:#x}",
                s.byte(a),
                b.unwrap()
            ));
        }
    }
    for live in &place.live {
        let v = long(s, usp + 4 * live.reg as u32) & live.mask;
        if !live.values.contains(&v) {
            return Err(format!(
                "its register {} is {v:#x}, not {:x?}",
                live.reg, live.values
            ));
        }
    }
    Ok(())
}

/// One state through both sides. `entry` is the address a new task enters
/// at; a sleeper's comes from its place.
pub fn compare(
    rom: &[u8],
    start: &State,
    rng: &mut Rng,
    slot: u8,
    at: At,
    entry: Option<u32>,
) -> Result<BTreeSet<u32>, String> {
    let step = |bus: &mut Bus, inputs| places::step(bus, inputs, slot, at);
    let place = |bus: &Bus| places::place(bus, &at);
    run_both(rom, start, rng, slot, entry, place, step).map(|(ran, _, _)| ran)
}

/// One state through both sides, the task entered new at `entry` as the
/// scheduler enters it.
pub fn compare_entered(
    rom: &[u8],
    start: &State,
    rng: &mut Rng,
    slot: u8,
    entry: u32,
) -> Result<BTreeSet<u32>, String> {
    let step = |bus: &mut Bus, inputs| {
        let at = places::entered(bus, slot, entry);
        places::step(bus, inputs, slot, at)
    };
    let place = |_: &Bus| unreachable!("a new task has no place yet");
    run_both(rom, start, rng, slot, Some(entry), place, step).map(|(ran, _, _)| ran)
}

/// One step from `at` in `s`, which it leaves with the memory the step
/// made. Returns what ran and the task's next place.
pub fn follow(
    rom: &[u8],
    s: &mut State,
    rng: &mut Rng,
    slot: u8,
    at: At,
) -> Result<(BTreeSet<u32>, At), String> {
    let step = |bus: &mut Bus, inputs| places::step(bus, inputs, slot, at);
    let place = |bus: &Bus| places::place(bus, &at);
    let (ran, next, after) = run_both(rom, s, rng, slot, None, place, step)?;
    s.ram = after.ram;
    s.video = after.video;
    s.palette = after.palette;
    s.outputs = after.outputs;
    s.regs = Regs::random(rng);
    Ok((ran, next))
}

fn run_both(
    rom: &[u8],
    start: &State,
    rng: &mut Rng,
    slot: u8,
    entry: Option<u32>,
    place: impl FnOnce(&Bus) -> Place,
    step: impl FnOnce(&mut Bus, [u16; 8]) -> (Stop, At),
) -> Result<(BTreeSet<u32>, At, State), String> {
    let mut start = start.clone();
    start.through_the_types();
    // The scheduler has taken the slot: running, its sleep over.
    start.set_byte(0xff_8001, slot);
    start.set_byte(0xff_8006 + 16 * slot as u32, 4);
    start.set_byte(0xff_8007 + 16 * slot as u32, 0);
    // What the meter has left, and what it can have by the next sleep.
    let mut left = vec![0];
    let mut struck = false;
    let entry = match entry {
        Some(entry) => {
            super::bases(&mut start);
            start.regs.sr &= 0x001f;
            start.regs.usp = places::stack_top(slot);
            start.regs.ssp = SUPERVISOR_STACK;
            Entry::task(entry, 0)
        }
        None => {
            let place = place_in(rom, &start, place);
            let (depth, already) = asleep(&mut start, rng, slot, &place);
            left = vec![already];
            struck = place.struck;
            Entry::task(WAKE, depth)
        }
    };
    // The auxiliary control's port, which the board does nothing with,
    // always has what its copy in work RAM has: the engine keeps only that.
    start.outputs[AUX_PORT] = start.word(AUX_CONTROL);
    let routine = Routine {
        name: "a task's step",
        entry,
        dead: REGISTERS,
    };
    let original = diff::run_original(rom, &start, entry, 1_000_000)
        .map_err(|e| format!("the original: {e}"))?;
    let mut reached = None;
    let translated = diff::run_translation(rom, &start, |t| {
        let (stop, next) = step(t.bus, t.inputs);
        reached = Some((stop, next));
        t.outputs[AUX_PORT] = sf_engine::seam::inputs::aux_control(t.bus);
        Translated {
            exit: match stop {
                Stop::Sleep(_) => SLEEP,
                Stop::Exit => TASK_EXIT,
                Stop::Other => Exit::Return,
            },
            cycles: None,
        }
    })?;
    let (stop, next) = reached.unwrap();
    if let Some(d) = diff::first_difference(&routine, &original, &translated) {
        return Err(format!("first difference: {d}"));
    }
    if stop == Stop::Exit {
        return Ok((original.ran, next, translated.0));
    }
    let frames = original.state.regs.d[0] as u8;
    if stop != Stop::Sleep(frames) {
        return Err(format!("the original sleeps {frames} frames, not {stop:?}"));
    }
    let place = place_in(rom, &original.state, |bus| places::place(bus, &next));
    if place.struck && !struck {
        left = LEFT.to_vec();
    }
    stands_at(&original.state, slot, &place, &left)
        .map_err(|e| format!("the original does not stand at {next:x?}: {e}"))?;
    restores(rom, &original.state, slot, next)?;
    Ok((original.ran, next, translated.0))
}

/// The task asleep in `s`, read back from the work RAM as the engine does
/// for a recording it starts from, stands where `at` does. (A value the
/// original no longer reads there may differ.) The engine refuses the
/// places it cannot read.
fn restores(rom: &[u8], s: &State, slot: u8, at: At) -> Result<(), String> {
    let mut s = s.clone();
    for other in 0..16 {
        s.set_byte(0xff_8006 + 16 * other, 0);
    }
    let own = 0xff_8006 + 16 * slot as u32;
    s.set_byte(own, 8);
    s.set_long(own + 8, s.regs.usp);
    match places::restored(&s.ram, slot) {
        Ok(read) if read != at => {
            let [read_place, place] =
                [read, at].map(|at| place_in(rom, &s, |bus| places::place(bus, &at)));
            if read_place == place {
                return Ok(());
            }
            Err(format!("{at:x?} is read back as {read:x?}"))
        }
        _ => Ok(()),
    }
}

/// Run `states` states of a step, each from `prepare`.
#[allow(clippy::too_many_arguments)]
pub fn check(
    rom: &[u8],
    seed: u64,
    states: usize,
    slot: u8,
    at: At,
    entry: Option<u32>,
    mut prepare: impl FnMut(&mut State, &mut Rng),
) -> Result<BTreeSet<u32>, String> {
    let mut rng = Rng::new(seed);
    let mut ran = BTreeSet::new();
    for n in 0..states {
        let mut start = State::random(&mut rng);
        prepare(&mut start, &mut rng);
        ran.extend(
            compare(rom, &start, &mut rng, slot, at, entry)
                .map_err(|e| format!("{at:x?} state {n} (seed {seed:#x}): {e}"))?,
        );
    }
    Ok(ran)
}

/// A running machine's memory, as a state.
pub fn state_of(machine: &PowerOnMachine, s: &mut State) {
    s.ram.copy_from_slice(&machine.ram());
    s.video.copy_from_slice(&machine.state.videoram);
    s.palette.copy_from_slice(&machine.state.paletteram);
    s.outputs[0] = machine.state.coin_ctrl;
    s.outputs[2] = machine.state.fg_scroll;
    s.outputs[4] = machine.state.bg_scroll;
    s.outputs[5] = (s.outputs[5] & 0xff00) | machine.state.gfxctrl as u16;
}
