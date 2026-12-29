//! The input rules: attacks on the press, specials on the release, and
//! lenient commands run in the rules layer (ADR-0042, ADR-0053). What they
//! keep from frame to frame is the layer's own state, saved and hashed
//! with the game's: a finished command's frames since its last direction
//! was let go are counted there, by lenient commands alone. They need the
//! ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// The Hadoken's place among the trackers: the Tatsumaki's, the
/// Shoryuken's, the Hadoken's.
const HADOKEN: usize = 2;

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

/// P1's Hadoken motion, down, down-forward and forward, with no button,
/// then the stick let go for `after` frames. The ages the layer keeps for
/// his trackers, frame by frame after the stick is let go.
fn ages_after_the_motion(rom: &[u8], config: MatchConfig, after: u32) -> Vec<u8> {
    let mut m = fight(rom, config);
    for (right, down, frames) in [(false, true, 3), (true, true, 3), (true, false, 3)] {
        for _ in 0..frames {
            m.set_p1_direction(right, false, down, false);
            m.step();
        }
    }
    (0..after)
        .map(|_| {
            m.set_p1_direction(false, false, false, false);
            m.step();
            m.rules().tracker_release_age[0][HADOKEN]
        })
        .collect()
}

#[test]
fn a_finished_command_s_release_is_counted_by_the_layer_with_lenient_commands_alone() {
    let Some(rom) = rom() else { return };
    let lenient = MatchConfig::faithful().with_lenient_command_trackers(true);
    let grace = lenient.fixes.command_release_grace;
    let ages = ages_after_the_motion(&rom, lenient, u32::from(grace) + 2);
    let counted: Vec<u8> = (1..=grace).collect();
    assert_eq!(&ages[..usize::from(grace)], &counted[..], "the frames since the stick was let go: {ages:?}");
    assert_eq!(ages[usize::from(grace)], 0, "past the grace, the command ends: {ages:?}");
    let faithful = ages_after_the_motion(&rom, MatchConfig::faithful(), u32::from(grace) + 2);
    assert!(faithful.iter().all(|&age| age == 0), "1987 keeps none: {faithful:?}");
}
