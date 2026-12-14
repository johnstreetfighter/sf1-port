//! Ticket #353: Sagat's eyepatch stays on his right eye whichever way he
//! faces, through the facing fix-ups (`art/facing/sagat.json`).
//!
//! - Every drawing his moves reach, and every pose of his catalogue, is
//!   either corrected for one facing or skipped with the reason.
//! - Faithful 1987 draws him exactly as the ROM does; an overhaul preset
//!   draws his head corrected. The fix is drawn only: both fights step the
//!   same.
//!
//! Local ROMs only; each test skips without them.

#[path = "support/select.rs"]
mod select;

use std::collections::BTreeSet;
use std::path::Path;

use sf_engine::box_audit::{fighter_moves, walk_stream, FrameRecord};
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::front::cabinet::flow_position;
use sf_engine::front::{FrameInputs, GameSession};
use sf_engine::roster::TournamentFighter;
use sf_video::art::{load_art_from, Art, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::facing::{Drawing, FacingFile, FACING_FILES};
use sf_video::render::render_frame;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const SAGAT: &str = include_str!("../../../art/recipes/sagat.json");
const SAGAT_REVIEW: &str = include_str!("../../../art/review/sagat.json");

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn art(a: &Assets) -> Art {
    let pack = ArtPack::open(Path::new(PACK));
    let pack = pack.as_ref().map_err(|_| "it is not present");
    load_art_from(a, &ArtSources { recipes: &[SAGAT], reviews: Some(&[SAGAT_REVIEW]), pack }).unwrap()
}

fn file() -> FacingFile {
    FacingFile::parse(FACING_FILES[0]).unwrap()
}

fn listed(f: &FacingFile, d: &Drawing) -> bool {
    f.heads.iter().any(|h| &h.drawing == d) || f.skips.iter().any(|s| &s.drawing == d)
}

/// Every frame record and move header his moves reach: his move table, his
/// CPU's attacks and reactions, hit reactions and knock-outs.
fn sagat_frames(rom: &[u8]) -> Vec<FrameRecord> {
    let mut out = Vec::new();
    for entry in fighter_moves(rom, TournamentFighter::Sagat) {
        let header = entry.header.and_then(|h| FrameRecord::from_header(rom, h));
        if entry.stream == 0 {
            out.extend(header);
        } else {
            out.extend(walk_stream(rom, header, entry.stream).frames);
        }
    }
    out
}

#[test]
fn every_drawing_of_his_is_corrected_or_skipped_with_a_reason() {
    let Some(a) = assets() else { return };
    let f = file();
    assert_eq!(f.fighter, "sagat");
    let mut grids = BTreeSet::new();
    for frame in sagat_frames(&a.maincpu) {
        // His table's empty slots (crouch and jump: the 1987 CPU boss never
        // uses them) point at tile 0, which is not a drawing of anyone.
        if frame.code == 0 {
            continue;
        }
        grids.insert((frame.code, frame.big(), frame.rows, frame.cols));
    }
    assert!(grids.len() >= 20, "{} grids", grids.len());
    for &(code, large, rows, cols) in &grids {
        let d = Drawing { rom: Some(sf_video::art::Grid { code, large, rows, cols }), pose: None };
        assert!(listed(&f, &d), "his ROM drawing {code:#06x} has no fix-up and no skip");
    }
    // His catalogue's own drawings: its ROM poses are among the grids above.
    let art = art(&a);
    if let Some(c) = art.catalogue("sagat") {
        for pose in c.poses.iter().filter(|p| p.source != sf_video::art::Source::Rom) {
            let d = Drawing { rom: None, pose: Some(pose.name.clone()) };
            assert!(listed(&f, &d), "his pose {} has no fix-up and no skip", pose.name);
        }
    }
    for s in &f.skips {
        assert!(!s.why.trim().is_empty(), "a skip says why");
    }
}

#[test]
fn the_back_turned_throw_shows_no_eye_and_is_skipped() {
    let f = file();
    let skip = f.skips.iter().find(|s| s.drawing.rom.is_some_and(|g| g.code == 0x2d00)).expect("0x2d00 is skipped");
    assert!(skip.why.contains("no eye"), "{}", skip.why);
    assert!(!f.heads.iter().any(|h| h.drawing.rom.is_some_and(|g| g.code == 0x2d00)));
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn tap(s: &mut GameSession, input: FrameInputs) -> &'static str {
    let out = s.step(input);
    s.step(idle());
    out.screen
}

const RIGHT_DIR: usize = 0;
const DOWN_DIR: usize = 2;

/// Main Menu, Multi Player, Local; P1 takes Sagat (the 6x2 select grid's
/// last: from Ryu's place, down and five right), P2 takes Ken, where his
/// cursor starts; Japan; a second into the fight loop.
fn sagat_vs_ken(preset: RulesetPreset, rom: Assets) -> GameSession {
    let art = art(&rom);
    let mut s = GameSession::new(rom, MatchConfig::from_preset(preset))
        .with_sprite_bank(&art.bank)
        .with_player_tables(&art.catalogues);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN_DIR] = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(tap(&mut s, with(|i| i.menu.confirm = true)), "select");
    tap(&mut s, with(|i| i.p1.directions[DOWN_DIR] = true));
    for _ in 0..5 {
        tap(&mut s, with(|i| i.p1.directions[RIGHT_DIR] = true));
    }
    select::confirm_fighter(&mut s, with(|i| i.p1.buttons[0] = true), tap);
    select::confirm_fighter(&mut s, with(|i| i.p2.buttons[0] = true), tap);
    let mut f = 0;
    while s.screen() != "country select" {
        s.step(idle());
        f += 1;
        assert!(f < 600, "the country select (at {})", s.screen());
    }
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    let mut f = 0;
    while s.fight_machine().map(flow_position) != Some(0x3eafa) {
        s.step(idle());
        f += 1;
        assert!(f < 3_000, "the fight loop (at {})", s.screen());
    }
    for _ in 0..60 {
        s.step(idle());
    }
    s
}

/// P1's sprite entries face right: none has the x-flip bit.
fn p1_faces_right(s: &GameSession) -> bool {
    let m = s.fight_machine().unwrap();
    let start = usize::from(m.diagnostic_telemetry().p1.entity_offset);
    let o = &m.state.objectram;
    (0..24).all(|e| u16::from_be_bytes([o[start + e * 0x40 + 2], o[start + e * 0x40 + 3]]) & 0x100 == 0)
}

#[test]
fn faithful_1987_draws_a_right_facing_sagat_as_the_rom_does_and_an_overhaul_corrects_him() {
    let Some(a) = assets() else { return };
    let faithful = sagat_vs_ken(RulesetPreset::Faithful1987, a);
    let overhaul = sagat_vs_ken(RulesetPreset::DefinitiveOverhaul, assets().unwrap());
    let rom = assets().unwrap();
    for s in [&faithful, &overhaul] {
        assert!(p1_faces_right(s), "Sagat on the left faces right");
    }
    let scene = faithful.fight_machine().unwrap().state.scene();
    let graphics = faithful.fight_assets().unwrap();
    assert!(graphics.sprite_swaps.is_empty(), "Faithful 1987 has no swaps");
    assert_eq!(render_frame(graphics, &scene).argb, render_frame(&rom, &scene).argb, "Faithful 1987 is the ROM's frame");

    let scene = overhaul.fight_machine().unwrap().state.scene();
    let graphics = overhaul.fight_assets().unwrap();
    assert!(!graphics.sprite_swaps.is_empty());
    let (fixed, plain) = (render_frame(graphics, &scene).argb, render_frame(&rom, &scene).argb);
    let changed = fixed.iter().zip(&plain).filter(|(a, b)| a != b).count();
    assert!((10..200).contains(&changed), "only his eye area changes: {changed} pixels");
}
