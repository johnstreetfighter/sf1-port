//! Ticket #339: Evil Ryu's VS screens, Satsui drawings and red eyes are this
//! machine's own, as are M. Bison's VS screens and the Local and Training
//! bank's slots for both (#344). A game with them hashes as a game without
//! them, so online play, replays and the art hash stay exactly as they
//! were:
//!
//! - the online `bank_hash`, the online art hash and the replay `data_hash`
//!   of a game built as `sf-game` builds it equal those of the same game
//!   without his additions (today's game);
//! - a replay recorded by today's game plays back frame for frame in the
//!   game with his additions.
//!
//! Local ROMs and the local art pack only; each test skips without them.

#![allow(dead_code)]

#[path = "../src/bison_vs.rs"]
mod bison_vs;
#[path = "../src/evil_ryu_art.rs"]
mod evil_ryu_art;
#[path = "../src/evil_ryu_vs.rs"]
mod evil_ryu_vs;
#[path = "../src/evil_ryu_vs_name.rs"]
mod evil_ryu_vs_name;
#[path = "../src/kage_frames.rs"]
mod kage_frames;

use std::path::{Path, PathBuf};

use sf_engine::config::{EvilRyuPlaytest, MatchConfig};
use sf_engine::front::{FrameInputs, FrameOutput, GameSession, MenuItem, Transition};
use sf_engine::roster::StagePick;
use sf_host::log::Log;
use sf_video::art::Art;
use sf_video::background_bank::BackgroundBank;
use sf_video::romset::{load_assets, Assets};
use sf_video::vs_screens::vs_key;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn log() -> Log {
    Log::create(&std::env::temp_dir().join("sf1-port-evil-ryu-online-hashes.log"))
}

/// The art as `sf-game` loads it: the bundled pack.
fn art(assets: &Assets) -> Art {
    sf_host::art::load_with_fallbacks(assets, &[], &[PathBuf::from("../../assets")], &mut log()).expect("the art loads")
}

fn stages(assets: &Assets) -> BackgroundBank {
    sf_host::stages::load(assets, &mut log()).expect("the background bank")
}

/// Today's game: the art pack's sprite bank and the stage bank.
fn today() -> GameSession {
    let assets = assets().unwrap();
    let art = art(&assets);
    let bank = stages(&assets);
    GameSession::new(assets, MatchConfig::default())
        .with_sprite_bank(&art.bank)
        .with_player_tables(&art.catalogues)
        .with_background_bank(bank)
}

/// The game as `sf-game` builds it with #339 and #344: Evil Ryu's and
/// M. Bison's VS screens in the stage bank's local part, Evil Ryu's Satsui
/// drawings and eyes in the sprite bank's.
fn with_evil_ryu() -> GameSession {
    let assets = assets().unwrap();
    let art = art(&assets);
    let mut bank = stages(&assets);
    bank.begin_local();
    assert_eq!(evil_ryu_vs::add_vs_screens(&assets, &mut bank), Ok(25));
    assert_eq!(bison_vs::add_vs_screens(&assets, &mut bank), Ok(27));
    assert!(bank.has_local());
    let mut sprites = art.bank.clone();
    sprites.begin_local();
    let (mut sprites, satsui) =
        evil_ryu_art::apply_evil_ryu_frames(&assets, Some(&sprites), &art.catalogues, EvilRyuPlaytest::UltraSf2)
            .expect("his Satsui drawings");
    let eyes = sf_engine::bonus_palette::add_eye_sheet(&assets.gfx3, &mut sprites);
    assert!(sprites.has_local());
    GameSession::new(assets, MatchConfig::default())
        .with_released_waves(1)
        .with_sprite_bank(&sprites)
        .with_evil_ryu_art(Some(satsui), eyes)
        .with_player_tables(&art.catalogues)
        .with_background_bank(bank)
}

#[test]
fn his_additions_leave_the_online_and_replay_hashes_as_they_were() {
    if assets().is_none() {
        return;
    }
    let (before, after) = (today(), with_evil_ryu());
    let (bank, art, data) = before.compatibility_hashes();
    assert_eq!(after.compatibility_hashes(), (bank, art, data), "bank_hash, art hash, replay data_hash");
    // His pages and tiles are there all the same.
    let (a, b) = (after.background_bank().unwrap(), before.background_bank().unwrap());
    assert!(a.pages() > b.pages() + 1, "their pages of VS screens");
    assert!(a.view(&vs_key("Evil Ryu", "Ken")).is_some() && b.view(&vs_key("Evil Ryu", "Ken")).is_none());
    assert!(a.view(&vs_key("M. Bison", "Evil Ryu")).is_some() && b.view(&vs_key("M. Bison", "Ken")).is_none());
    // The Local and Training bank holds both, the shared bank neither.
    let local = after.roster_bank().expect("the Local and Training bank");
    for challenger in [sf_engine::roster::BonusChallenger::EvilRyu, sf_engine::roster::BonusChallenger::Bison] {
        assert!(local.roster_table(challenger.into()).is_some(), "{challenger:?}");
        assert!(after.data_bank().unwrap().roster_table(challenger.into()).is_none(), "{challenger:?}");
    }
}

fn input(edit: impl FnOnce(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    edit(&mut i);
    i
}

fn tap(s: &mut GameSession, controls: FrameInputs) -> FrameOutput {
    let out = s.step(controls);
    s.step(FrameInputs::default());
    out
}

fn confirm_fighter(s: &mut GameSession, controls: FrameInputs) -> FrameOutput {
    let open = s.step(controls);
    if open.transition == Some(Transition::StyleOpened) {
        s.step(FrameInputs::default());
        return s.step(controls);
    }
    open
}

/// A Local match of Ryu and Ken played to its end; its saved replay and
/// the fight's checksum after every frame.
fn record(s: &mut GameSession) -> (sf_engine::replay::MatchReplay, Vec<u64>) {
    let stage = s.background_bank().and_then(|b| b.listed_stages().first().map(|l| l.index)).unwrap();
    s.set_stage(Some(StagePick::Bank(stage)));
    for _ in 0..200 {
        s.step(FrameInputs::default());
    }
    tap(s, input(|i| i.menu.start = true));
    tap(s, input(|i| i.p1.directions[2] = true));
    assert_eq!(tap(s, input(|i| i.menu.confirm = true)).transition, Some(Transition::Choose(MenuItem::MultiPlayer)));
    assert_eq!(tap(s, input(|i| i.menu.confirm = true)).transition, Some(Transition::Choose(MenuItem::Local)));
    confirm_fighter(s, input(|i| i.p1.buttons[0] = true));
    s.step(FrameInputs::default());
    confirm_fighter(s, input(|i| i.p2.buttons[0] = true));
    let mut f = 0;
    while s.fight().is_none_or(|fight| fight.driving()) {
        s.step(FrameInputs::default());
        f += 1;
        assert!(f < 2_000, "the fight (at {})", s.screen());
    }
    let mut trace = vec![s.fight().unwrap().state_checksum()];
    for frame in 0..8000 {
        let mut c = FrameInputs::default();
        if frame == 0 {
            c.p1.buttons[0] = true;
        } else if frame >= 60 {
            let phase = frame % 120;
            c.p1.directions[0] = phase < 45;
            c.p1.buttons[2] = phase >= 45 && phase % 18 < 3;
            c.p1.buttons[5] = phase >= 45 && (phase + 9) % 18 < 3;
        }
        let out = s.step(c);
        trace.push(s.fight().expect("the match").state_checksum());
        if out.transition == Some(Transition::MatchOver) {
            return (s.take_saved_replay().expect("the match saves its replay"), trace);
        }
    }
    panic!("the scripted match never finished");
}

#[test]
fn a_replay_recorded_by_todays_game_plays_back_in_the_game_with_his_additions() {
    if assets().is_none() {
        return;
    }
    let (replay, trace) = record(&mut today());
    let mut s = with_evil_ryu().with_replays(vec![replay]);
    for _ in 0..200 {
        s.step(FrameInputs::default());
    }
    tap(&mut s, input(|i| i.menu.start = true));
    for _ in 0..3 {
        if s.menu_item() == Some(MenuItem::Replays) {
            break;
        }
        tap(&mut s, input(|i| i.p1.directions[2] = true));
    }
    assert_eq!(s.menu_item(), Some(MenuItem::Replays));
    assert_eq!(tap(&mut s, input(|i| i.menu.confirm = true)).screen, "replays");
    let opened = s.step(input(|i| i.menu.confirm = true));
    assert_eq!(opened.transition, Some(Transition::WatchReplay(0)), "the replay opens, its game data accepted");
    let playback = s.replay_playback().expect("the replay plays");
    assert_eq!(playback.fight().state_checksum(), trace[0]);
    for (at, &checksum) in trace.iter().enumerate().take(601).skip(1) {
        s.step(FrameInputs::default());
        let playback = s.replay_playback().unwrap();
        assert_eq!(playback.frame_index(), at as u32);
        assert_eq!(playback.fight().state_checksum(), checksum, "frame {at}");
    }
}
