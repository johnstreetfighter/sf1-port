//! Found during BC4a (#344): Sagat on his ROM table (no art, no data bank)
//! played by a human stops the engine at the untranslated branch
//! `0x44506`. Ken against him in Local Versus, both human, Classic
//! Competitive: about frame 545 of a scripted walk-in exchange. It does
//! not need M. Bison, the Local and Training bank or the era engine.
//!
//! Ignored until it is fixed; run it with `--ignored`. Local ROMs only;
//! skips without them.

use std::path::Path;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::front::cabinet::Players;
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::{PlayMode, TournamentFighter};
use sf_video::romset::load_assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn pad(dirs: &[usize], buttons: &[usize]) -> PlayerInputs {
    let mut p = PlayerInputs::default();
    dirs.iter().for_each(|&d| p.directions[d] = true);
    buttons.iter().for_each(|&b| p.buttons[b] = true);
    p
}

/// Both walk in and press buttons (right 0, left 1, down 2; MP 1, HP 2,
/// LK 3).
fn exchange(i: u32) -> (PlayerInputs, PlayerInputs) {
    let p1 = match i % 50 {
        0..=19 => pad(&[0], &[]),
        20 => pad(&[], &[2]),
        30 => pad(&[2], &[3]),
        _ => PlayerInputs::default(),
    };
    let p2 = match (i + 25) % 50 {
        0..=19 => pad(&[1], &[]),
        20 => pad(&[], &[1]),
        _ => PlayerInputs::default(),
    };
    (p1, p2)
}

#[test]
#[ignore = "known: the engine stops at 0x44506 (found in #344, to be ticketed)"]
fn sagat_on_his_rom_table_as_a_human_plays_on() {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let mut config = MatchConfig::from_preset(RulesetPreset::ClassicCompetitive);
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = TournamentFighter::Ken.into();
    config.roster.p2 = TournamentFighter::Sagat.into();
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: config.difficulty, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&assets.maincpu, setup, Some(0), None, None).expect("the fight starts");
    for i in 0..3_000 {
        let (a, b) = exchange(i);
        fight.step(&assets, a, b, false);
        assert!(fight.machine().unrecovered().is_empty(), "frame {i}: engine stops at {:x?}", fight.machine().unrecovered());
    }
}
