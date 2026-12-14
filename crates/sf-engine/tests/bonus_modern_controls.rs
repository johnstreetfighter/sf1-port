//! #344, #355: modern controls' shortcuts for the bonus challengers start
//! their own specials, from their own kits, never through his host:
//!
//! - **Evil Ryu**: projectile his Hadoken (the Shakunetsu at heavy
//!   strength), anti-air his Metsu Shoryuken, advance his Tatsumaki,
//!   extra his forward Ashura Senku; no finisher.
//! - **M. Bison**: his charge specials without the charge, by the twelve's
//!   slots: projectile the Psycho Crusher, anti-air the Head Press,
//!   advance the Double Knee Press, extra the Devil Reverse; no finisher.
//!
//! Local ROMs and the local art pack only; each test skips without them.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::DataBank;
use sf_engine::fair_cpu::FIGHT_LOOP;
use sf_engine::front::cabinet::{flow_position, Players};
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::{BonusChallenger, PlayMode, RosterFighter, TournamentFighter};
use sf_engine::session_io::ControlScheme;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 2] = [include_str!("../../../art/recipes/ryu.json"), include_str!("../../../art/recipes/bison.json")];
const REVIEWS: [&str; 2] = [include_str!("../../../art/review/ryu.json"), include_str!("../../../art/review/bison.json")];

/// Hadoken, Shoryuken, Tatsumaki: Ryu's specials' moves, and Evil Ryu's.
const RYU_SPECIALS: [u8; 3] = [0x1a, 0x19, 0x1b];
/// Evil Ryu's forward Ashura Senku.
const ASHURA_FORWARD: u8 = sf_engine::fighter::EVIL_RYU_ASHURA_FORWARD;
/// The first special move; below it are the normals, walks and stance.
const FIRST_SPECIAL: u8 = 0x19;

struct Data {
    assets: Assets,
    roster: Arc<DataBank>,
}

fn data() -> Option<&'static Data> {
    static DATA: OnceLock<Option<Data>> = OnceLock::new();
    DATA.get_or_init(|| {
        if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
            eprintln!("skipping: local ROM set or art pack not present");
            return None;
        }
        let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
        let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
        let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) })
            .expect("the art loads");
        let roster = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
        Some(Data { assets, roster })
    })
    .as_ref()
}

/// A Local Versus fight of `p1` on modern controls against a still Ken,
/// at a playable stance.
fn ready(p1: RosterFighter) -> Fight {
    let d = data().unwrap();
    let mut config = MatchConfig::from_preset(RulesetPreset::ClassicCompetitive);
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = p1;
    config.roster.p2 = TournamentFighter::Ken.into();
    config.p1_scheme = ControlScheme::Modern;
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips::default().dsw2(),
    };
    let mut fight = Fight::start_banked(&d.assets.maincpu, setup, Some(0), None, Some(d.roster.clone())).unwrap();
    for _ in 0..3_000 {
        tick(&mut fight, PlayerInputs::default());
        if flow_position(fight.machine()) == FIGHT_LOOP && fight.fight_read().fighters[0].move_id == 1 {
            return fight;
        }
    }
    panic!("{p1:?}: the fight did not reach a playable stance");
}

fn tick(fight: &mut Fight, p1: PlayerInputs) {
    let d = data().unwrap();
    let out = fight.step(&d.assets, p1, PlayerInputs::default(), false);
    assert!(out.event.is_none(), "{:?}", out.event);
}

/// Directions as bits (right 1, left 2, down 4) and the special button.
fn pad(bits: u8, special: bool) -> PlayerInputs {
    PlayerInputs {
        directions: std::array::from_fn(|i| bits & (1 << i) != 0),
        buttons: std::array::from_fn(|i| special && i == 3),
    }
}

/// The shortcuts by their stick: none (projectile), forward (anti-air),
/// back (advance), down (extra), down-forward (finisher).
const SHORTCUTS: [(&str, u8); 5] = [("projectile", 0), ("anti-air", 1), ("advance", 2), ("extra", 4), ("finisher", 5)];

/// The special moves P1 starts in the 60 frames after `bits` and the
/// special button.
fn specials_after(ready: &Fight, bits: u8) -> BTreeSet<u8> {
    let mut fight = ready.clone();
    let mut seen = BTreeSet::new();
    for f in 0..60 {
        tick(&mut fight, if f < 2 { pad(bits, f == 1) } else { PlayerInputs::default() });
        let mv = fight.fight_read().fighters[0].move_id;
        if mv >= FIRST_SPECIAL {
            seen.insert(mv);
        }
    }
    seen
}

#[test]
fn ryus_shortcuts_start_only_his_specials() {
    let Some(_) = data() else { return };
    let fight = ready(TournamentFighter::Ryu.into());
    for (name, bits) in SHORTCUTS {
        let seen = specials_after(&fight, bits);
        assert!(seen.iter().all(|mv| RYU_SPECIALS.contains(mv)), "Ryu {name}: {seen:x?}");
        if name == "projectile" {
            assert!(seen.contains(&0x1a), "Ryu: the projectile shortcut is his Hadoken: {seen:x?}");
        }
    }
}

/// Each challenger's shortcuts, by stick, start the one move his kit
/// names, and the finisher nothing.
#[test]
fn each_challengers_shortcuts_start_his_own_kits_moves() {
    let Some(_) = data() else { return };
    let expected: [(BonusChallenger, [Option<u8>; 5]); 2] = [
        (BonusChallenger::EvilRyu, [Some(0x1a), Some(0x19), Some(0x1b), Some(ASHURA_FORWARD), None]),
        (BonusChallenger::Bison, [Some(0x1a), Some(0x19), Some(0x1b), Some(0x1f), None]),
    ];
    for (challenger, moves) in expected {
        let fight = ready(challenger.into());
        for ((name, bits), mv) in SHORTCUTS.into_iter().zip(moves) {
            let seen = specials_after(&fight, bits);
            assert_eq!(seen, mv.into_iter().collect(), "{challenger:?} {name}: {seen:x?}");
        }
    }
}
