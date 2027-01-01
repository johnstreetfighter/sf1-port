//! The ten stages on the lifted game, against the old engine's (ADR-0066).
//! A versus fight from Japan with a stage chosen on both engines, Ryu
//! against Ken under Faithful 1987, reaches its fight, and at P1's first
//! stance there the two draw the same picture from the same registers,
//! palettes and layers, but for one difference, written down in ADR-0066:
//! the old engine's versus fight, started from its select with no coin,
//! never draws the score row's three numbers (P1's, the top score and
//! P2's), which the lifted game draws as the 1987 game does. The old
//! engine takes its stage from a background bank of the ten, as the
//! translation's game is given one. They need the ROM set, and skip
//! without it.

use std::path::Path;
use std::sync::Arc;

use lifted_engine::config::MatchConfig as LiftedConfig;
use lifted_engine::fighter::PlayerId;
use lifted_engine::read::Place;
use lifted_engine::stages::Stage;
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::fair_cpu::FIGHT_LOOP;
use sf_engine::front::cabinet::{flow_position, Players};
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::{FrameInputs, PlayerInputs};
use sf_engine::roster::{PlayMode, StagePick};
use sf_host::lifted::direct::{Country, DirectStart, Players as Sides};
use sf_host::lifted::{self, LiftedGame};
use sf_video::background_bank::BackgroundBank;
use sf_video::romset::Assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// The stance's slot, the first of each fighter's moves.
const STANCE: u8 = 1;
/// The frames either engine takes to its fight's first stance, with room
/// to spare.
const REACH: u32 = 3000;
/// The text layer's cells of the score row's three numbers, eight each:
/// P1's score, the top score and P2's, as byte places in its RAM.
const SCORES: [std::ops::Range<usize>; 3] = [0x19a..0x1aa, 0x1bc..0x1cc, 0x1dc..0x1ec];
/// The text layer's blank cell.
const BLANK: [u8; 2] = [0x00, 0x3c];
/// The picture's rows the score row is drawn in.
const SCORE_ROWS: std::ops::Range<usize> = 8..16;
/// The picture's width.
const WIDTH: usize = 384;

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_video::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads"))
}

/// The lifted game's versus fight from Japan on `stage`, or on the
/// route's first with none chosen, at P1's first stance in it.
fn lifted_on(stage: Option<Stage>) -> LiftedGame {
    let none = DirectStart::new(Sides::Versus, Country::Japan);
    let start = stage.map_or(none, |stage| none.on(stage));
    let (mut game, _) = lifted::load_fight(Path::new(ROMS), &start, LiftedConfig::faithful()).expect("the fight begins");
    for _ in 0..REACH {
        let read = game.read();
        if read.place == Place::Fight && read.player(PlayerId::P1).is_some_and(|p| p.current_move.slot == STANCE) {
            return game;
        }
        game.step(&FrameInputs::default());
    }
    panic!("{stage:?}: the lifted game reaches P1's stance");
}

/// The old engine's versus fight from Japan on `stage`, picked from a bank
/// of the ten, or on the route's first with none picked, at P1's first
/// stance in it, and what it draws with.
fn old_on(a: &Assets, stage: Option<Stage>) -> (Fight, Assets) {
    let mut bank = BackgroundBank::new();
    bank.add_rom_stages(a).expect("the ten stages read");
    let mut config = MatchConfig::from_preset(RulesetPreset::Faithful1987);
    config.roster.mode = PlayMode::Versus;
    if let Some(stage) = stage {
        let name = format!("{stage:?}").to_lowercase();
        let index = bank.stage_index(&name).unwrap_or_else(|| panic!("{name} is in the bank"));
        config.roster.stage = Some(StagePick::Bank(index));
    }
    let setup = FightSetup { kind: FightKind::Local, players: Players::Two, config, dsw1: FightDips::DSW1, dsw2: FightDips::default().dsw2() };
    let drawn = a.with_background_bank(&bank);
    let mut fight = Fight::start(&a.maincpu, setup, Some(0), Some(Arc::new(bank))).expect("the old engine's fight starts");
    for _ in 0..REACH {
        if flow_position(fight.machine()) == FIGHT_LOOP && fight.fight_read().fighters[0].move_id == STANCE {
            return (fight, drawn);
        }
        fight.step(&drawn, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    panic!("{stage:?}: the old engine reaches P1's stance");
}

/// The two engines' fights drawn the same, as `stage`: the stage's
/// registers, its palettes, the layers' tiles and every pixel of the
/// picture, but for the score row's numbers, which the old engine leaves
/// blank. The lifted game's picture.
fn drawn_alike(stage: Option<Stage>, game: &LiftedGame, fight: &Fight, drawn: &Assets) -> Vec<u32> {
    let (ours, theirs) = (game.machine().scene(), fight.machine().state.scene());
    assert_eq!(
        (ours.fg_scroll, ours.bg_scroll, ours.active, ours.flip_screen),
        (theirs.fg_scroll, theirs.bg_scroll, theirs.active, theirs.flip_screen),
        "{stage:?}: the scroll and graphics registers"
    );
    assert_eq!((theirs.fg_page, theirs.bg_page), (0, 0), "{stage:?}: the old engine's stage is on the ROM's own page");
    let palettes = ours.paletteram.len().min(theirs.paletteram.len());
    let differ = (0..palettes).filter(|&i| ours.paletteram[i] != theirs.paletteram[i]).count();
    assert_eq!(differ, 0, "{stage:?}: palette bytes that differ");
    assert_eq!(ours.videoram.len(), theirs.videoram.len(), "{stage:?}: the layers' RAM");
    let scores = |i: &usize| SCORES.iter().any(|cells| cells.contains(i));
    let differ: Vec<usize> = (0..ours.videoram.len()).filter(|&i| ours.videoram[i] != theirs.videoram[i]).collect();
    assert!(differ.iter().all(scores), "{stage:?}: tiles that differ outside the scores, at {differ:x?}");
    for cell in SCORES.iter().flat_map(|cells| cells.clone().step_by(2)) {
        assert_eq!(theirs.videoram[cell..cell + 2], BLANK, "{stage:?}: the old engine leaves score cell {cell:#x} blank");
    }
    let picture = game.picture();
    let old = sf_video::render::render_frame(drawn, &theirs);
    let differ: Vec<usize> = (0..picture.argb.len()).filter(|&i| picture.argb[i] != old.argb[i]).collect();
    assert!(!differ.is_empty(), "{stage:?}: the lifted game draws the scores");
    assert!(differ.iter().all(|i| SCORE_ROWS.contains(&(i / WIDTH))), "{stage:?}: pixels that differ outside the score row");
    picture.argb
}

/// With no stage chosen on either engine the two fight on the route's
/// first, Retsu's, drawn alike but for the score row, which the old
/// engine's versus fight leaves blank with no stage as with one.
#[test]
fn the_route_s_stage_draws_as_the_old_engine_draws_it() {
    let Some(a) = assets() else { return };
    let game = lifted_on(None);
    let (fight, drawn) = old_on(&a, None);
    assert_eq!(game.read().stage, Some(Stage::Retsu), "the read model names the route's first stage");
    drawn_alike(None, &game, &fight, &drawn);
}

/// Each stage chosen on both engines is drawn alike at P1's first stance
/// in the fight. The ten pictures differ, so a stage drawn for another
/// would be seen.
#[test]
fn each_stage_chosen_draws_as_the_old_engine_draws_it() {
    let Some(a) = assets() else { return };
    let mut pictures = Vec::new();
    for stage in Stage::ALL {
        let game = lifted_on(Some(stage));
        let (fight, drawn) = old_on(&a, Some(stage));
        assert_eq!(game.read().stage, Some(stage), "{stage:?}: the read model names it");
        pictures.push(drawn_alike(Some(stage), &game, &fight, &drawn));
    }
    for (i, one) in pictures.iter().enumerate() {
        for (j, other) in pictures.iter().enumerate().skip(i + 1) {
            assert!(one != other, "{:?} and {:?} draw apart", Stage::ALL[i], Stage::ALL[j]);
        }
    }
}
