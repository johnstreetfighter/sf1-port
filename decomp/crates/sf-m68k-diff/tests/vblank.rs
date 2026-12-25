//! Pass 1 of the vblank handler: 0x3b052 entered as the
//! level-1 interrupt, with its button latches, coin debounce, palette load
//! and its repeat, the Freeze spin, the skip on the system port's bit 7,
//! the sound pop and the sleep countdown, against the engine's vblank.

mod routines;

use routines::{check, covered, engine, How};
use sf_engine::seam;
use sf_m68k_diff::{Entry, Rng, Routine, State};

const STATES: usize = 3_000;

const HANDLER: &[(u32, u32)] = &[
    (0x3b052, 0x3b05a),
    (0x3b0cc, 0x3b10a),
    (0x3b12c, 0x3b19a),
    (0x3b362, 0x3b3ae),
];

/// The vblank interrupts a task or the scheduler, at the interrupt's level
/// (mask 1), with the program's base registers. Its preconditions:
///
/// - the supervisor stack in work RAM, clear of what the handler touches;
/// - the sound queue's read index an even offset into its ring;
/// - a palette request's source a ROM address and its offset one the
///   palette holds 0x200 bytes at (the program's are 0 to 0x600);
/// - the slots in the states the program gives them (empty, new, ready,
///   running, sleeping), a sleeper's count often about to run out;
/// - the four button-latch structures (0xff8690, 0xff8698, 0xff86a0,
///   0xff86a8) as the latches leave them: +0 0 (idle) or 0xff (held), and
///   +4 the strongest button, 1 to 3, while held, else 0;
/// - both coin lockouts off: MAME's coin_w acts on the port, which the
///   harness's board does not model, and the engine applies it in its
///   vblank;
/// - the Freeze switch off once its reads run out, and the system port's
///   bit 6 high once its reads do, so that the handler ends: a few reads
///   with the switch on or the bit low make it spin or repeat first.
fn prepare(s: &mut State, rng: &mut Rng) {
    routines::bases(s);
    s.regs.sr = (s.regs.sr & 0x201f) | 0x0100;
    s.regs.ssp = routines::stack(rng);
    if !s.regs.supervisor() {
        s.regs.usp = routines::stack(rng);
    }
    s.set_word(0xff_865e, 2 * rng.below(16) as u16);
    if rng.below(2) == 0 {
        s.set_word(0xff_8662 + s.word(0xff_865e) as u32, 0xffff);
    }
    if rng.below(2) == 0 {
        s.set_byte(0xff_8633, 0);
    }
    s.set_long(0xff_8634, 2 * rng.below(0x2_ff00) as u32);
    s.set_word(0xff_8638, 2 * rng.below(0x301) as u16);
    for latch in [0xff_8690, 0xff_8698, 0xff_86a0, 0xff_86a8] {
        if rng.below(2) == 0 {
            s.set_byte(latch, 0);
            s.set_byte(latch + 4, 0);
        } else {
            s.set_byte(latch, 0xff);
            s.set_byte(latch + 4, 1 + rng.below(3) as u8);
        }
    }
    for k in 0..16u32 {
        let slot = 0xff_8006 + 16 * k;
        s.set_byte(slot, [0u8, 0, 1, 2, 4, 8, 8, 8][rng.below(8) as usize]);
        s.set_byte(slot + 1, [0u8, 1, 1, 2, rng.byte()][rng.below(5) as usize]);
    }
    s.outputs[0] |= 0x30;
    s.inputs[4] |= 0x4000;
    s.inputs[6] |= 0x40;
    // The system port's bit 7 skips the handler's work a quarter of the
    // time.
    if rng.below(4) != 0 {
        s.inputs[6] &= !0x80;
    }
    if rng.below(3) == 0 {
        let first = s.inputs[6];
        s.reads[6] = std::iter::once(first)
            .chain((0..1 + rng.below(3)).map(|_| rng.word() & !0x40))
            .collect();
    }
    if rng.below(3) == 0 {
        s.reads[4] = (0..1 + rng.below(3))
            .map(|_| rng.word() & !0x4000)
            .collect();
    }
}

fn translation(t: &mut sf_m68k_diff::Translation) -> sf_m68k_diff::Translated {
    let inputs = t.inputs;
    let reads = t.reads.clone();
    let mut writes = seam::VblankWrites::default();
    let done = engine(t, How::Handler, |bus, r| {
        let (exit, w) = seam::vblank(bus, r, inputs, &reads);
        writes = w;
        exit
    });
    if let Some(latch) = writes.latch {
        t.outputs[6] = latch;
    }
    if let Some(high) = writes.gfxctrl_high {
        t.outputs[5] = (t.outputs[5] & 0x00ff) | (high as u16) << 8;
    }
    done
}

#[test]
fn the_vblank_matches() {
    let Some(rom) = routines::rom() else { return };
    let ran = check(
        &Routine {
            name: "vblank",
            entry: Entry::handler(0x3b052),
            dead: &[],
        },
        &rom,
        0x31_a0,
        STATES,
        prepare,
        translation,
    );
    covered("the vblank", HANDLER, &[], &ran);
}

/// `move.b #$2,(A2,D0.w)` at 0x3b186 made `move.b #$1,..`: a sleeper whose
/// count runs out is made new, not ready, and its slot's state differs.
#[test]
fn a_broken_wake_fails_on_the_slot() {
    let Some(rom) = routines::rom() else { return };
    let rom = routines::patched(&rom, 0x3b189, 0x02, 0x01);
    routines::broken(
        &Routine {
            name: "vblank",
            entry: Entry::handler(0x3b052),
            dead: &[],
        },
        &rom,
        STATES,
        prepare,
        translation,
        "first difference: RAM 0xff80",
    );
}
