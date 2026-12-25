//! The harness's exits and its memory map, on the original program: a
//! task's sleep stops at its `trap #2` with its registers saved on the
//! user stack; the vblank stops a routine only when its mask lets it in;
//! a handler entered as an interrupt returns with `rte`; an access off the
//! map fails the run.

use std::path::Path;

use sf_m68k_diff::{run_original, Entry, Exit, Rng, State, OUTPUTS};

const ROMS: &str = "../../tools/reference/local/roms/sf";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).exists() {
        eprintln!("skipping: no ROM set in {ROMS}");
        return None;
    }
    Some(
        sf_romset::load(Path::new(ROMS))
            .expect("the ROM set loads")
            .assets
            .maincpu,
    )
}

/// A random state for the sound queue at 0x3b7c8 (see `sound_queue.rs`),
/// in user mode with interrupts open, as a task runs.
fn task_state(seed: u64) -> State {
    let mut rng = Rng::new(seed);
    let mut s = State::random(&mut rng);
    s.regs.a[5] = 0xff_8000;
    s.regs.a[6] = 0xc0_0000;
    s.set_word(0xff_8660, 4);
    s.regs.usp = 0xff_a000;
    s.regs.ssp = 0xff_81a0;
    s.regs.sr = 0x0000;
    s
}

/// The 6-frame sleep wrapper at 0x3b532 loads its count and calls 0x3b24e,
/// which saves D0-D7/A0-A6 and sleeps with `trap #2` at 0x3b252.
#[test]
fn a_sleep_stops_at_its_trap_on_the_user_stack() {
    let Some(rom) = rom() else { return };
    let start = task_state(1);
    let run = run_original(&rom, &start, Entry::call(0x3b532), 100).unwrap();
    assert_eq!(run.exit, Exit::Trap { n: 2, at: 0x3b252 });
    let r = run.state.regs;
    assert_eq!(r.d[0] & 0xffff, 6, "the frame count");
    assert_eq!(r.sr & 0x2000, 0, "still in user mode");
    // The harness's return address, 0x3b5a2's return address, then the
    // fifteen registers.
    assert_eq!(r.usp, start.regs.usp - 4 - 4 - 15 * 4);
    assert_eq!(run.frame, r.usp..start.regs.usp);
    let saved: Vec<u32> = (0..15)
        .map(|i| {
            let a = r.usp + 4 * i;
            u32::from_be_bytes(std::array::from_fn(|k| run.state.byte(a + k as u32)))
        })
        .collect();
    let mut want: Vec<u32> = run.state.regs.d.to_vec();
    want.extend(start.regs.a);
    assert_eq!(saved, want, "D0-D7/A0-A6 on the user stack");
    assert_eq!(
        run.state.regs.ssp, start.regs.ssp,
        "the supervisor stack is untouched"
    );
    // move.w 8, bra 10, jsr abs.l 20, movem.l 15 registers 8 + 8n.
    assert_eq!(run.cycles, 8 + 10 + 20 + 8 + 8 * 15);
}

/// With interrupts open the vblank stops the sound queue at the first
/// instruction boundary at or past its time; one that falls in its last
/// instruction is taken after the return, in the caller; at mask 7 it
/// never stops it.
#[test]
fn the_vblank_stops_a_routine_its_mask_lets_it_into() {
    let Some(rom) = rom() else { return };
    let start = task_state(2);
    let whole = run_original(&rom, &start, Entry::call(0x3b7c8), 100).unwrap();
    assert_eq!(whole.exit, Exit::Return);
    for after in [0, 1, 20, 40, whole.cycles - 17] {
        let entry = Entry {
            vblank_after: Some(after),
            ..Entry::call(0x3b7c8)
        };
        let run = run_original(&rom, &start, entry, 100).unwrap();
        let Exit::Vblank { at } = run.exit else {
            panic!("after {after}: {:?}", run.exit)
        };
        assert!(
            run.cycles >= after,
            "after {after}: stopped at {}",
            run.cycles
        );
        assert!(run.ran.iter().all(|&pc| pc != at), "{at:#x} did not run");
        assert!((0x3b7c8..0x3b828).contains(&at), "{at:#x}");
    }
    let late = Entry {
        vblank_after: Some(whole.cycles - 1),
        ..Entry::call(0x3b7c8)
    };
    let run = run_original(&rom, &start, late, 100).unwrap();
    assert_eq!(run.exit, Exit::Return, "inside the closing rts (16 cycles)");
    let mut masked = start.clone();
    masked.regs.sr = 0x2700;
    masked.regs.ssp = 0xff_a000;
    let entry = Entry {
        vblank_after: Some(0),
        ..Entry::call(0x3b7c8)
    };
    let run = run_original(&rom, &masked, entry, 100).unwrap();
    assert_eq!(run.exit, Exit::Return, "mask 7 holds the vblank off");
}

/// 0x3b246 (the end of the `trap #1` handler) entered as an interrupt:
/// it clears the slot's state byte and returns with `rte` through the
/// harness's frame, back to the mode it interrupted.
#[test]
fn a_handler_returns_through_the_interrupt_frame() {
    let Some(rom) = rom() else { return };
    let mut start = task_state(3);
    start.regs.a[1] = 0xff_8800;
    let entry = Entry {
        interrupt: true,
        ..Entry::call(0x3b246)
    };
    let run = run_original(&rom, &start, entry, 10).unwrap();
    assert_eq!(run.exit, Exit::Return);
    assert_eq!(run.state.byte(0xff_8800), 0);
    assert_eq!(run.state.regs.sr, start.regs.sr, "the interrupted SR");
    assert_eq!(run.state.regs.ssp, start.regs.ssp);
    assert_eq!(run.frame, start.regs.ssp - 6..start.regs.ssp);
    // move.b #,d(An) 16, rte 20.
    assert_eq!(run.cycles, 16 + 20);
}

/// A write off the map, or a read of an output register, fails the run.
#[test]
fn an_access_off_the_map_fails() {
    let Some(rom) = rom() else { return };
    let mut start = task_state(4);
    // A5 at the I/O base: the write index is read from 0xc00660, off the
    // map.
    start.regs.a[5] = OUTPUTS - 0x10;
    let err = run_original(&rom, &start, Entry::call(0x3b802), 100).unwrap_err();
    assert!(err.contains("read of"), "{err}");
}
