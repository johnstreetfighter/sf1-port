//! The check at load (SM5, ADR-0040): the 1987 ROM is one the engine
//! knows, its walk reaching every named routine but four, and a ROM with a
//! record that calls bytes no name maps is refused, naming the record.
//! They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::known::{self, UnknownCall};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

/// Bytes no routine has: inside Adon's attack routines, as the copied
/// tamper test patches them.
const NO_ROUTINE: u32 = 0x492d6;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn long(rom: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(rom[at..at + 4].try_into().unwrap())
}

/// The first place, at an even address, that holds `value`.
fn first(rom: &[u8], value: u32) -> usize {
    (0..rom.len() - 4).step_by(2).find(|&at| long(rom, at) == value).unwrap()
}

fn refused(rom: &[u8]) -> Vec<UnknownCall> {
    known::check(rom).expect_err("the ROM is refused")
}

#[test]
fn the_1987_rom_is_known_and_reaches_every_routine_but_four() {
    let Some(rom) = rom() else { return };
    let known = known::check(&rom).expect("the 1987 ROM is known");
    // Birdie's seventh: no stream the walk follows reaches its frames. The
    // ends no template names, and the silent effect's, which nothing makes.
    assert_eq!(
        known.unreached(),
        [
            "AttackRoutine::Birdie7",
            "EffectRoutine::EndsUnnamed",
            "EffectRoutine::Ends",
            "StreamRoutine::SilentEffect",
        ]
    );
}

#[test]
fn a_frame_that_hits_with_no_routine_is_refused() {
    let Some(mut rom) = rom() else { return };
    // Ryu's light punch's frame: its hit function is the frame's last long.
    let hit_function = first(&rom, 0x45af0);
    rom[hit_function..hit_function + 4].copy_from_slice(&NO_ROUTINE.to_be_bytes());
    let frame = hit_function as u32 - 0x1c;
    assert_eq!(refused(&rom), [UnknownCall { record: frame, address: NO_ROUTINE }]);
}

#[test]
fn a_stream_call_of_no_routine_is_refused() {
    let Some(mut rom) = rom() else { return };
    // A call of the turn to the other fighter: its routine is from the
    // entry's third byte.
    let routine = first(&rom, 0x4558a);
    assert_eq!(rom[routine - 2], 0xff, "a stream's call");
    rom[routine..routine + 4].copy_from_slice(&NO_ROUTINE.to_be_bytes());
    let entry = routine as u32 - 2;
    assert_eq!(refused(&rom), [UnknownCall { record: entry, address: NO_ROUTINE }]);
}

#[test]
fn an_animation_call_of_no_routine_is_refused() {
    let Some(mut rom) = rom() else { return };
    // The name entry's cursor moves by a call in its animation.
    let routine = first(&rom, 0x427e2);
    assert_eq!(rom[routine - 2], 0xff, "an animation's call");
    rom[routine..routine + 4].copy_from_slice(&NO_ROUTINE.to_be_bytes());
    let entry = routine as u32 - 2;
    assert_eq!(refused(&rom), [UnknownCall { record: entry, address: NO_ROUTINE }]);
}

#[test]
fn joes_crouch_is_walked_once_a_table_of_his_chooses_it() {
    let Some(mut rom) = rom() else { return };
    // The first route's tables: the stores' pointers, 8 bytes each and 2
    // in; table 0 is the opponents' moves, table 4 their moves to choose.
    let stores = long(&rom, 0x3e38a) as usize;
    let table = |number: usize| long(&rom, stores + 8 * number + 2) as usize;
    let joe = (0..10).find(|&opponent| long(&rom, table(0) + 4 * opponent) == 0x1734c).unwrap();
    let choices = long(&rom, table(4) + 4 * joe) as usize;
    rom[choices] = 5;
    // Its stream read out of line has a frame that can hit with no routine.
    assert_eq!(refused(&rom), [UnknownCall { record: 0xe38a, address: 0 }]);
}

#[test]
fn an_output_of_no_routine_is_refused() {
    let Some(mut rom) = rom() else { return };
    // The output test's entries, 6 bytes each from 0x491ee: the routine
    // that switches the output on, then its bits.
    let entry = 0x491ee + 6 * 3;
    rom[entry..entry + 4].copy_from_slice(&NO_ROUTINE.to_be_bytes());
    assert_eq!(refused(&rom), [UnknownCall { record: entry as u32, address: NO_ROUTINE }]);
}
