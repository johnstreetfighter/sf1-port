//! The hit, round and CPU rules: chip death, no fireball slowdown, the
//! real-second timer and draws, and the fair CPU with its reaction delay
//! run in the rules layer (ADR-0042, ADR-0055). What they keep from frame
//! to frame is the layer's own state, saved and hashed with the game's: how
//! long a fighter has been in his attack, which the fair CPU waits for, is
//! counted there, by the fair CPU alone. They need the ROM set, and skip
//! without it.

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

/// P1 jabs; the most frames the layer counts him in his attack.
fn longest_attack(rom: &[u8], config: MatchConfig) -> u8 {
    let mut m = fight(rom, config);
    let mut most = 0;
    for frame in 0..40 {
        m.set_p1_buttons([frame < 2, false, false, false, false, false]);
        m.step();
        most = most.max(m.rules().attack_frames[0]);
    }
    most
}

#[test]
fn an_attack_s_frames_are_counted_by_the_layer_with_the_fair_cpu_alone() {
    let Some(rom) = rom() else { return };
    let fair = MatchConfig::faithful().with_fair_cpu_and_sagat_scaling(true);
    assert!(longest_attack(&rom, fair) > 1, "the jab's frames are counted");
    assert_eq!(longest_attack(&rom, MatchConfig::faithful()), 0, "1987 counts none");
}
