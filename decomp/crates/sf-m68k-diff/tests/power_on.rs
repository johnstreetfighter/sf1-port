//! Pass 1 of the reset path and slot 0's boot task, each
//! from the places it goes on after a call or a sleep to its next call
//! outside the scheduler, sleep or spawn, against the engine.

mod routines;

use routines::{check, covered, engine, How};
use sf_engine::seam;
use sf_m68k_diff::{Entry, Rng, Routine, State, Translated, Translation};

const STATES: usize = 1_000;

const RESET: &[(u32, u32)] = &[(0x3b000, 0x3b052), (0x3b20a, 0x3b216)];
const BOOT: &[(u32, u32)] = &[
    (0x3c0c4, 0x3c296),
    (0x3b20a, 0x3b216),
    (0x3b24e, 0x3b254),
    (0x3b51a, 0x3b5c8),
];

/// The reset path runs in supervisor mode with the interrupts masked, on
/// the stack the reset vector gives (0xff81a2), until 0x3b04a opens them.
fn at_reset(s: &mut State, rng: &mut Rng) {
    routines::bases(s);
    s.regs.sr = (s.regs.sr & 0x001f) | 0x2700;
    s.regs.ssp = 0xff_81a6 - 2 * rng.below(8) as u32;
    if rng.below(2) == 0 {
        s.inputs[4] |= 0x8000;
    }
}

#[test]
fn the_reset_path_matches() {
    let Some(rom) = routines::rom() else { return };
    let mut ran = std::collections::BTreeSet::new();
    for (k, at) in [0x3b000, 0x3b034, 0x3b03a, 0x3b04a].into_iter().enumerate() {
        ran.extend(check(
            &Routine {
                name: "reset",
                entry: Entry::call(at).within(RESET),
                dead: &[],
            },
            &rom,
            0x31_c0 + k as u64,
            STATES,
            at_reset,
            move |t| {
                let inputs = t.inputs;
                engine(t, How::Call, |bus, r| seam::reset(bus, r, inputs, at))
            },
        ));
    }
    covered("the reset path", &[(0x3b000, 0x3b052)], &[], &ran);
}

/// The boot task runs in slot 0 as a task: user mode, interrupts open, its
/// stack its own. Where it resumes after a call, its registers hold what
/// it left in them: D0.w's high byte clear (0x3b644 and the sleeps load
/// D0.w), and in the warning loops D2.w a block's count (0 to 3) with A1
/// at that block's entry in the table.
fn boot_task(at: u32) -> impl FnMut(&mut State, &mut Rng) {
    move |s, rng| {
        routines::task(s, rng);
        if at == 0x3c0c4 {
            s.regs.usp = 0xff_82a6 - 2 * rng.below(8) as u32;
        }
        s.regs.d[0] &= 0xffff_00ff;
        let table = 0x3c300 + s_byte(0x3cc9a) as u32;
        let d2 = rng.below(4) as u32;
        let a1 = match at {
            0x3c23e | 0x3c262 => Some(table + 4 * (4 - d2)),
            0x3c25a => Some(table + 4 * (3 - d2)),
            _ => None,
        };
        if let Some(a1) = a1 {
            s.regs.d[2] = (s.regs.d[2] & 0xffff_0000) | d2;
            s.regs.a[1] = a1;
        }
    }
}

/// The ROM's signed byte at 0x3cc9a, the warning table's offset (0x20).
fn s_byte(_at: u32) -> u8 {
    0x20
}

fn boot_translation(at: u32) -> impl FnMut(&mut Translation) -> Translated {
    move |t| {
        let inputs = t.inputs;
        let mut port = None;
        let done = engine(t, How::Call, |bus, r| {
            let (exit, w) = seam::boot(bus, r, inputs, at);
            port = w;
            exit
        });
        if let Some(w) = port {
            t.outputs[3] = w;
        }
        done
    }
}

#[test]
fn the_boot_task_matches() {
    let Some(rom) = routines::rom() else { return };
    assert_eq!(rom[0x3cc9a], s_byte(0x3cc9a));
    let mut ran = std::collections::BTreeSet::new();
    let entries = [
        0x3c0c4, 0x3c0ce, 0x3c0e2, 0x3c0f2, 0x3c102, 0x3c112, 0x3c124, 0x3c132, 0x3c1c2, 0x3c204,
        0x3c20a, 0x3c210, 0x3c21a, 0x3c238, 0x3c23e, 0x3c25a, 0x3c262, 0x3c270, 0x3c280, 0x3c290,
    ];
    for (k, at) in entries.into_iter().enumerate() {
        ran.extend(check(
            &Routine {
                name: "boot",
                entry: Entry::call(at).within(BOOT),
                dead: &[],
            },
            &rom,
            0x31_d0 + k as u64,
            STATES,
            boot_task(at),
            boot_translation(at),
        ));
    }
    covered("the boot task", &[(0x3c0c4, 0x3c296)], &[], &ran);
}

fn broken_boot(at: u32, patch: (u32, u8, u8), expect: &str) {
    let Some(rom) = routines::rom() else { return };
    let rom = routines::patched(&rom, patch.0, patch.1, patch.2);
    routines::broken(
        &Routine {
            name: "boot",
            entry: Entry::call(at).within(BOOT),
            dead: &[],
        },
        &rom,
        STATES,
        boot_task(at),
        boot_translation(at),
        expect,
    );
}

/// `lsr.b #5,D0` at 0x3c13c made `lsr.b #4,D0`: the difficulty is read
/// from the wrong bits of DSW2, and its copy at 0xff8f28 is the first
/// byte to differ.
#[test]
fn a_broken_difficulty_fails_on_its_setting() {
    broken_boot(
        0x3c132,
        (0x3c13c, 0xea, 0xe8),
        "first difference: RAM 0xff8f28 differs",
    );
}

/// `clr.w ($16,A6)` at 0x3c124 made `tst.w ($16,A6)`: a read of an output
/// register that no write follows fails the run.
#[test]
fn a_read_of_an_output_register_fails() {
    broken_boot(
        0x3c124,
        (0x3c124, 0x42, 0x4a),
        "read of the output register 0xc00016",
    );
}
