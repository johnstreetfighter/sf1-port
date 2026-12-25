//! Pass 1 of the scheduler: the slot helpers, the trap
//! callers and their handlers, the scheduler's scan, the sleeps, the
//! fills, the boot-time sound and layer setup, and the supervisor routines
//! no code reaches, each against the engine.

mod routines;

use routines::{check, covered, engine, How};
use sf_engine::seam;
use sf_m68k_diff::{Entry, Rng, Routine, State, SENTINEL};

const STATES: usize = 2_000;

fn routine(name: &'static str, entry: Entry) -> Routine<'static> {
    Routine {
        name,
        entry,
        dead: &[],
    }
}

/// The current slot (0xff8001): one of the 16.
fn current_slot(s: &mut State, rng: &mut Rng) {
    s.set_byte(0xff_8001, rng.below(16) as u8);
}

/// D0.w a slot number, as the spawn and kill callers pass it.
fn slot_d0(s: &mut State, rng: &mut Rng) {
    s.regs.d[0] = (s.regs.d[0] & 0xffff_0000) | rng.below(16) as u32;
}

#[test]
fn the_slot_helpers_match() {
    let Some(rom) = routines::rom() else { return };
    // 0x3b2be takes any D0: `lea` reads no memory.
    let mut ran = check(
        &routine("slot_address", Entry::call(0x3b2be)),
        &rom,
        0x31_01,
        STATES,
        routines::either_mode,
        |t| engine(t, How::Call, seam::slot_address),
    );
    ran.extend(check(
        &routine("current_slot_address", Entry::call(0x3b2b8)),
        &rom,
        0x31_02,
        STATES,
        |s, rng| {
            routines::either_mode(s, rng);
            current_slot(s, rng);
        },
        |t| engine(t, How::Call, seam::current_slot_address),
    ));
    covered("the slot helpers", &[(0x3b2b8, 0x3b2ca)], &[], &ran);
}

#[test]
fn the_trap_callers_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = std::collections::BTreeSet::new();
    for (k, at) in [0x3b20a, 0x3b230, 0x3b24e, 0x3b29a].into_iter().enumerate() {
        ran.extend(check(
            &routine("trap caller", Entry::call(at)),
            &rom,
            0x31_10 + k as u64,
            STATES,
            routines::either_mode,
            |t| engine(t, How::Call, |bus, r| seam::trap_call(bus, r, at)),
        ));
    }
    // After the trap: the saved registers (random) and the caller's return.
    for (k, (at, depth)) in [(0x3b210, 56), (0x3b236, 60), (0x3b254, 60)]
        .into_iter()
        .enumerate()
    {
        ran.extend(check(
            &routine("trap return", Entry::resume(at, depth)),
            &rom,
            0x31_18 + k as u64,
            STATES,
            routines::either_mode,
            |t| {
                engine(t, How::Resume(depth), |bus, r| {
                    seam::trap_return(bus, r, at)
                })
            },
        ));
    }
    // 0x3b29c, after `trap #3`, waits for the vblank with interrupts open.
    ran.extend(check(
        &routine(
            "the spin after trap #3",
            Entry {
                vblank_after: Some(1),
                ..Entry::call(0x3b29c)
            },
        ),
        &rom,
        0x31_1c,
        200,
        routines::task,
        |t| engine(t, How::Call, |_, _| seam::exit_spin()),
    ));
    covered(
        "the trap callers",
        &[
            (0x3b20a, 0x3b216),
            (0x3b230, 0x3b23c),
            (0x3b24e, 0x3b25a),
            (0x3b29a, 0x3b29e),
        ],
        &[],
        &ran,
    );
}

/// The handlers run with the trap's frame: the task's SR (user mode, its
/// flags) and its return address.
fn trap_frame(s: &mut State, rng: &mut Rng) {
    routines::bases(s);
    s.regs.sr &= 0x001f;
    s.regs.ssp = routines::stack(rng);
    s.regs.usp = routines::stack(rng);
}

const SLEEP_HANDLER: &[(u32, u32)] = &[(0x3b25a, 0x3b28c), (0x3b2b8, 0x3b2ca)];
const EXIT_HANDLER: &[(u32, u32)] = &[(0x3b29e, 0x3b2ca)];

#[test]
fn the_trap_handlers_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = check(
        &routine("trap #0", Entry::handler(0x3b216)),
        &rom,
        0x31_20,
        STATES,
        |s, rng| {
            trap_frame(s, rng);
            slot_d0(s, rng);
        },
        |t| engine(t, How::Handler, seam::spawn_trap),
    );
    ran.extend(check(
        &routine("trap #1", Entry::handler(0x3b23c)),
        &rom,
        0x31_21,
        STATES,
        |s, rng| {
            trap_frame(s, rng);
            slot_d0(s, rng);
        },
        |t| engine(t, How::Handler, seam::kill_trap),
    ));
    ran.extend(check(
        &routine("trap #2", Entry::handler(0x3b25a).within(SLEEP_HANDLER)),
        &rom,
        0x31_22,
        STATES,
        |s, rng| {
            trap_frame(s, rng);
            current_slot(s, rng);
        },
        |t| engine(t, How::Handler, seam::sleep_trap),
    ));
    ran.extend(check(
        &routine("trap #3", Entry::handler(0x3b29e).within(EXIT_HANDLER)),
        &rom,
        0x31_23,
        STATES,
        |s, rng| {
            trap_frame(s, rng);
            current_slot(s, rng);
        },
        |t| engine(t, How::Handler, seam::exit_trap),
    ));
    covered(
        "the trap handlers",
        &[
            (0x3b216, 0x3b230),
            (0x3b23c, 0x3b24e),
            (0x3b25a, 0x3b28c),
            (0x3b29e, 0x3b2b8),
        ],
        &[],
        &ran,
    );
}

const SCHEDULER: &[(u32, u32)] = &[(0x3b19a, 0x3b20a)];

/// The scheduler is entered in supervisor mode with the interrupts open
/// (the trap handlers' `move #$2000,SR`), its stack its own (0xff8222).
/// The slots hold the states the program gives them, with the bits it
/// does not test random half the time; a new slot's entry and a sleeper's
/// PC are even code addresses outside the scheduler, a sleeper's SR user
/// mode with its flags and its stack in work RAM.
fn slots(s: &mut State, rng: &mut Rng, one_ready: bool) {
    routines::bases(s);
    s.regs.sr = (s.regs.sr & 0x001f) | 0x2000;
    s.regs.ssp = 0xff_8226;
    for k in 0..16u32 {
        let slot = 0xff_8006 + 16 * k;
        let state = [0u8, 0, 0, 8, 8, 4, 2, 1][rng.below(8) as usize];
        let state = if rng.below(2) == 0 {
            state
        } else {
            state | (rng.byte() & 0xf0)
        };
        s.set_byte(slot, state);
        s.set_long(slot + 4, 0x3c000 + 2 * rng.below(0x8000) as u32);
        s.set_word(slot + 2, rng.word() & 0x001f);
        s.set_long(slot + 8, routines::stack(rng));
    }
    if one_ready {
        let k = rng.below(16) as u32;
        s.set_byte(0xff_8006 + 16 * k, [1u8, 2][rng.below(2) as usize]);
    } else if rng.below(4) == 0 {
        for k in 0..16u32 {
            let slot = 0xff_8006 + 16 * k;
            s.set_byte(slot, s.byte(slot) & !3);
        }
    }
}

#[test]
fn the_scheduler_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = check(
        &routine("the scheduler", Entry::call(0x3b19a).within(SCHEDULER)),
        &rom,
        0x31_30,
        STATES,
        |s, rng| slots(s, rng, true),
        |t| {
            let mut r = t.engine_regs();
            seam::call(t.bus, &mut r, SENTINEL);
            let (exit, cycles) = seam::scheduler(t.bus, &mut r, None);
            t.set_engine_regs(r);
            sf_m68k_diff::Translated {
                exit: sf_m68k_diff::Exit::of(exit),
                cycles: Some(cycles),
            }
        },
    );
    // With the vblank coming at points through two scans, idle slots
    // included.
    for (k, after) in [0u64, 37, 120, 300, 555, 900, 1_400, 2_100, 3_333]
        .into_iter()
        .enumerate()
    {
        ran.extend(check(
            &routine(
                "the scheduler, with the vblank",
                Entry {
                    vblank_after: Some(after),
                    ..Entry::call(0x3b19a).within(SCHEDULER)
                },
            ),
            &rom,
            0x31_31 + k as u64,
            500,
            |s, rng| slots(s, rng, false),
            move |t| {
                let mut r = t.engine_regs();
                seam::call(t.bus, &mut r, SENTINEL);
                let (exit, cycles) = seam::scheduler(t.bus, &mut r, Some(after));
                t.set_engine_regs(r);
                sf_m68k_diff::Translated {
                    exit: sf_m68k_diff::Exit::of(exit),
                    cycles: Some(cycles),
                }
            },
        ));
    }
    covered("the scheduler", SCHEDULER, &[], &ran);
}

/// The sleeps run in tasks: user mode, interrupts open. The speed sleep
/// reads DSW1's Speed switch and the slow-motion flag (0xffc00b).
fn sleeper(s: &mut State, rng: &mut Rng) {
    routines::task(s, rng);
    if rng.below(2) == 0 {
        s.set_byte(0xff_c00b, 0);
    }
}

#[test]
fn the_sleeps_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = std::collections::BTreeSet::new();
    let mut entries: Vec<u32> = (0x3b51a..=0x3b57a).step_by(8).collect();
    entries.extend([
        0x3b24e, 0x3b5a2, 0x3b582, 0x3b588, 0x3b58a, 0x3b596, 0x3b5aa,
    ]);
    for (k, at) in entries.into_iter().enumerate() {
        ran.extend(check(
            &routine("sleep", Entry::call(at)),
            &rom,
            0x31_40 + k as u64,
            500,
            sleeper,
            move |t| engine(t, How::Call, |bus, r| seam::sleep(bus, r, at)),
        ));
    }
    ran.extend(check(
        &routine("the sleep's return", Entry::call(0x3b5a8)),
        &rom,
        0x31_60,
        200,
        sleeper,
        |t| engine(t, How::Call, |bus, r| seam::sleep_return(bus, r, 0x3b5a8)),
    ));
    // The loops after a sleep: D0 saved above the return address, counted
    // down to 0 (or past it, from 0).
    for (k, at) in [0x3b58e, 0x3b59a].into_iter().enumerate() {
        ran.extend(check(
            &routine("a sleep loop's count", Entry::resume(at, 4)),
            &rom,
            0x31_61 + k as u64,
            STATES,
            |s, rng| {
                sleeper(s, rng);
                let sp = s.regs.usp;
                let d0 = (s.regs.d[0] & 0xffff_0000) | rng.below(4) as u32;
                s.set_long(sp, d0);
            },
            move |t| engine(t, How::Resume(4), |bus, r| seam::sleep_return(bus, r, at)),
        ));
    }
    covered(
        "the sleeps",
        &[(0x3b24e, 0x3b254), (0x3b51a, 0x3b5c8)],
        &[],
        &ran,
    );
}

#[test]
fn the_fills_match() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = std::collections::BTreeSet::new();
    for (k, at) in [0x3b900, 0x3b904, 0x3b90c, 0x3b914, 0x3b91c, 0x3b924]
        .into_iter()
        .enumerate()
    {
        ran.extend(check(
            &routine("fill", Entry::call(at)),
            &rom,
            0x31_70 + k as u64,
            500,
            |s, rng| {
                routines::either_mode(s, rng);
                // The game fills nothing but the text layer by address.
                s.regs.a[0] = 0x80_0000 + 2 * rng.below(0x700) as u32;
                // 0x3b900's count is its caller's D1.
                s.regs.d[1] = (s.regs.d[1] & 0xffff_0000) | rng.below(64) as u32;
            },
            move |t| engine(t, How::Call, |bus, r| seam::fill(bus, r, at)),
        ));
    }
    covered("the fills", &[(0x3b900, 0x3b930)], &[], &ran);
}

/// The sound queue's write index is an even offset into its ring.
fn sound_queue(s: &mut State, rng: &mut Rng) {
    routines::either_mode(s, rng);
    s.set_word(0xff_8660, 2 * rng.below(16) as u16);
}

#[test]
fn the_boot_setup_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = check(
        &routine("boot_init", Entry::call(0x3b77a)),
        &rom,
        0x31_80,
        STATES,
        sound_queue,
        |t| engine(t, How::Call, seam::boot_init),
    );
    ran.extend(check(
        &routine("queue_boot_sounds", Entry::call(0x3b7a8)),
        &rom,
        0x31_81,
        STATES,
        sound_queue,
        |t| engine(t, How::Call, seam::queue_boot_sounds),
    ));
    covered("the boot setup", &[(0x3b77a, 0x3b7c8)], &[], &ran);
}

#[test]
fn the_unreached_supervisor_routines_match() {
    let Some(rom) = routines::rom() else { return };
    // 0x3b28c with A6 the I/O base (any other takes the line-F exception).
    let mut ran = check(
        &routine("io_base_check", Entry::call(0x3b28c)),
        &rom,
        0x31_90,
        200,
        routines::either_mode,
        |t| engine(t, How::Call, seam::io_base_check),
    );
    ran.extend(check(
        &routine("count_frame", Entry::handler(0x3b2ca)),
        &rom,
        0x31_91,
        200,
        trap_frame,
        |t| engine(t, How::Handler, seam::count_frame),
    ));
    // 0x3b2d0 waits at 0x3b2dc for an interrupt its mask lets in.
    ran.extend(check(
        &routine(
            "record_fault",
            Entry {
                vblank_after: Some(60),
                ..Entry::handler(0x3b2d0)
            },
        ),
        &rom,
        0x31_92,
        200,
        |s, rng| {
            trap_frame(s, rng);
            s.regs.sr &= !0x0700;
        },
        |t| engine(t, How::Handler, seam::record_fault),
    ));
    // 0x3b2de takes up a frame at 0xff8118: an SR (any mode, never
    // tracing) and the harness's return, just below the caller's stack.
    ran.extend(check(
        &routine("resume_fault", Entry::call(0x3b2de)),
        &rom,
        0x31_93,
        STATES,
        |s, rng| {
            routines::supervisor(s, rng);
            let frame = s.regs.ssp - 10 - 2 * rng.below(8) as u32;
            s.set_word(frame, rng.word() & 0x271f);
            s.set_long(frame + 2, SENTINEL);
            s.set_long(0xff_8118, frame);
        },
        |t| engine(t, How::Call, seam::resume_fault),
    ));
    // 0x3b72a as the trap #4 handler, from a task whose stack is above the
    // supervisor's.
    ran.extend(check(
        &routine("enter_supervisor", Entry::handler(0x3b72a)),
        &rom,
        0x31_94,
        STATES,
        |s, rng| {
            routines::bases(s);
            s.regs.sr &= 0x001f;
            s.regs.ssp = 0xff_9000 + 2 * rng.below(0x800) as u32;
            s.regs.usp = 0xff_b000 + 2 * rng.below(0x800) as u32;
        },
        |t| engine(t, How::Handler, seam::enter_supervisor),
    ));
    // 0x3b74e called in supervisor mode, the supervisor stack it takes back
    // (0xff810c) above the one it runs on.
    ran.extend(check(
        &routine("leave_supervisor", Entry::call(0x3b74e)),
        &rom,
        0x31_95,
        STATES,
        |s, rng| {
            routines::bases(s);
            s.regs.sr |= 0x2000;
            s.regs.ssp = 0xff_9000 + 2 * rng.below(0x800) as u32;
            s.set_long(0xff_810c, 0xff_b000 + 2 * rng.below(0x800) as u32);
        },
        |t| engine(t, How::Call, seam::leave_supervisor),
    ));
    covered(
        "the unreached supervisor routines",
        &[(0x3b28c, 0x3b29a), (0x3b2ca, 0x3b2e4), (0x3b72a, 0x3b77a)],
        &[(
            0x3b296,
            "the F-line word: its exception's vector is 0xffffffff",
        )],
        &ran,
    );
}

/// `andi.b #3,D3` at 0x3b1be made `andi.b #1,D3`: the scan passes over
/// the sleepers it should wake, and enters another slot or none.
#[test]
fn a_broken_scan_fails() {
    let Some(rom) = routines::rom() else { return };
    let rom = routines::patched(&rom, 0x3b1c1, 0x03, 0x01);
    routines::broken(
        &routine("the scheduler", Entry::call(0x3b19a).within(SCHEDULER)),
        &rom,
        STATES,
        |s, rng| slots(s, rng, true),
        |t| {
            let mut r = t.engine_regs();
            seam::call(t.bus, &mut r, SENTINEL);
            let (exit, cycles) = seam::scheduler(t.bus, &mut r, None);
            t.set_engine_regs(r);
            sf_m68k_diff::Translated {
                exit: sf_m68k_diff::Exit::of(exit),
                cycles: Some(cycles),
            }
        },
        "first difference: exit differs",
    );
}
