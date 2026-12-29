//! The movement and guard rules: walk cancel, anytime jump attacks, the
//! fast crouch before a jump, and the standard high and low block run in
//! the rules layer (ADR-0042, ADR-0054). What they keep from frame to frame
//! is the layer's own state, saved and hashed with the game's: the way an
//! early jump attack still has to go is kept there, by anytime jump attacks
//! alone. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn fight(rom: &[u8], config: MatchConfig) -> PowerOnMachine {
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    let mut m = PowerOnMachine::start_fight(rom.to_vec(), Io::idle(), config, &start).expect("the fight begins");
    for _ in 0..3000 {
        if m.read().player(PlayerId::P1).is_some_and(|p| p.current_move.name == Some("stance")) {
            return m;
        }
        m.step();
    }
    panic!("P1 does not stand");
}

/// P1 jumps straight up and presses his fierce punch `after` frames into
/// the jump. Whether the layer keeps a way for the attack to go, in any
/// frame of the jump.
fn keeps_a_way(rom: &[u8], config: MatchConfig, after: u32) -> bool {
    let mut m = fight(rom, config);
    let mut kept = false;
    for frame in 0..80 {
        m.set_p1_direction(false, false, false, frame < 2);
        m.set_p1_buttons([false, false, frame == after, false, false, false]);
        m.step();
        kept |= m.rules().air_corrections[0].iter().any(|c| c.frames > 0);
    }
    kept
}

#[test]
fn an_early_jump_attack_s_way_is_kept_by_the_layer_with_anytime_jump_attacks_alone() {
    let Some(rom) = rom() else { return };
    let anytime = MatchConfig::faithful().with_positive_edge_attacks(true).with_anytime_jump_attacks(true);
    assert!(keeps_a_way(&rom, anytime, 16), "an attack early in the jump has a way to go");
    let faithful = MatchConfig::faithful().with_positive_edge_attacks(true);
    assert!(!keeps_a_way(&rom, faithful, 16), "1987 keeps none");
}
