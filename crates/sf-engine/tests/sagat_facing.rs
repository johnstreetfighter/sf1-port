//! Ticket #353: Sagat's eyepatch stays on his right eye whichever way he
//! faces, through the facing fix-ups (`art/facing/sagat.json`).
//!
//! - Every drawing his moves reach, and every pose of his catalogue, is
//!   either corrected for one facing or skipped with the reason.
//! - Facing right his fight frames are the ROM's drawing in every preset
//!   (the maintainer's review, 2026-12-14). Facing left an overhaul draws
//!   each with its new NB3 head, approved by the owner (2026-12-14), but
//!   0x2e84 (the plain mirror, the owner's choice) and 0x2e88 (no patch);
//!   Faithful 1987 draws the ROM's. The fix lives in the graphics alone
//!   (the sprite bank), never in game state. Facing left is checked in a
//!   real fight, Sagat as P2: the game places his flipped sprite entries.
//! - The P1 select bust, turned to face P2, is corrected; P2's is the ROM's.
//!
//! Local ROMs only; each test skips without them.

#[path = "support/select.rs"]
mod select;

use std::collections::BTreeSet;
use std::path::Path;

use sf_engine::box_audit::{fighter_moves, walk_stream, FrameRecord};
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::front::cabinet::flow_position;
use sf_engine::front::select::SelectScreen;
use sf_engine::front::{FrameInputs, GameSession};
use sf_engine::roster::TournamentFighter;
use sf_video::art::{load_art_from, Art, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::facing::{Drawing, FacingFile, FACING_FILES};
use sf_video::busts::{decode_select_busts, decode_select_busts_turned, Bust};
use sf_video::render::{render_frame, Frame, WIDTH};
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const SAGAT: &str = include_str!("../../../art/recipes/sagat.json");
const SAGAT_REVIEW: &str = include_str!("../../../art/review/sagat.json");
/// Every fighter's art, so each tile of the Local select is live.
const RECIPES: [&str; 11] = [
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/retsu.json"),
    include_str!("../../../art/recipes/geki.json"),
    include_str!("../../../art/recipes/joe.json"),
    include_str!("../../../art/recipes/mike.json"),
    include_str!("../../../art/recipes/lee.json"),
    include_str!("../../../art/recipes/gen.json"),
    include_str!("../../../art/recipes/birdie.json"),
    include_str!("../../../art/recipes/eagle.json"),
    include_str!("../../../art/recipes/adon.json"),
    include_str!("../../../art/recipes/sagat.json"),
];
const REVIEWS: [&str; 11] = [
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/retsu.json"),
    include_str!("../../../art/review/geki.json"),
    include_str!("../../../art/review/joe.json"),
    include_str!("../../../art/review/mike.json"),
    include_str!("../../../art/review/lee.json"),
    include_str!("../../../art/review/gen.json"),
    include_str!("../../../art/review/birdie.json"),
    include_str!("../../../art/review/eagle.json"),
    include_str!("../../../art/review/adon.json"),
    include_str!("../../../art/review/sagat.json"),
];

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

/// The whole cast's art, as the game loads it.
fn cast_art(a: &Assets) -> Art {
    let pack = ArtPack::open(Path::new(PACK));
    let pack = pack.as_ref().map_err(|_| "it is not present");
    load_art_from(a, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack }).unwrap()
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

/// Gen's drawing that Sagat's unused jump-back slot points at.
const GENS_DRAWING: u16 = 0x218c;

#[test]
fn gens_drawing_is_not_on_his_list() {
    let f = file();
    let gens = |d: &Drawing| d.rom.is_some_and(|g| g.code == GENS_DRAWING);
    assert!(!f.heads.iter().any(|h| gens(&h.drawing)), "a fix-up on Gen's drawing");
    assert!(!f.skips.iter().any(|s| gens(&s.drawing)), "a skip for Gen's drawing");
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
        // His unused jump-back slot points at Gen's drawing, not his (the
        // maintainer, #353): it is not on his list.
        if frame.code == GENS_DRAWING {
            continue;
        }
        grids.insert((frame.code, frame.big(), frame.rows, frame.cols));
    }
    assert!(grids.len() >= 20, "{} grids", grids.len());
    for &(code, large, rows, cols) in &grids {
        let d = Drawing { rom: Some(sf_video::art::Grid { code, large, rows, cols }), ..Drawing::default() };
        assert!(listed(&f, &d), "his ROM drawing {code:#06x} has no fix-up and no skip");
    }
    // His catalogue's own drawings: its ROM poses are among the grids above.
    let art = art(&a);
    if let Some(c) = art.catalogue("sagat") {
        for pose in c.poses.iter().filter(|p| p.source != sf_video::art::Source::Rom) {
            let d = Drawing { pose: Some(pose.name.clone()), ..Drawing::default() };
            assert!(listed(&f, &d), "his pose {} has no fix-up and no skip", pose.name);
        }
    }
    for s in &f.skips {
        assert!(!s.why.trim().is_empty(), "a skip says why");
    }
}

#[test]
fn every_fight_drawing_of_his_but_two_is_fixed_facing_left_alone() {
    let f = file();
    let fights: Vec<_> = f.heads.iter().filter(|h| !h.drawing.bust).collect();
    assert_eq!(fights.len(), 37);
    assert!(fights.iter().all(|h| h.fix == sf_video::facing::Facing::Left && h.composite.is_some()));
    let plain: Vec<u16> = f.skips.iter().filter_map(|s| s.drawing.rom.map(|g| g.code)).collect();
    assert_eq!(plain, [0x2e84, 0x2e88]);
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
const LEFT_DIR: usize = 1;
const DOWN_DIR: usize = 2;
const UP_DIR: usize = 3;

/// Move one player's select cursor from tile `from` to the tile showing
/// `to`, waiting out each step's motion.
fn walk_to(s: &mut GameSession, layout: &SelectScreen, p2: bool, from: usize, to: TournamentFighter) {
    let tiles = layout.tiles();
    let to = tiles.iter().position(|f| f.tournament() == Some(to)).expect("his tile");
    let at = |slot| layout.tile_rect(slot);
    let cols = (0..tiles.len()).take_while(|&k| at(k).1 == at(0).1).count();
    let (fr, fc, tr, tc) = (from / cols, from % cols, to / cols, to % cols);
    let vertical = std::iter::repeat_n(if tr > fr { DOWN_DIR } else { UP_DIR }, tr.abs_diff(fr));
    let across = std::iter::repeat_n(if tc > fc { RIGHT_DIR } else { LEFT_DIR }, tc.abs_diff(fc));
    for d in vertical.chain(across) {
        tap(s, with(|i| if p2 { i.p2.directions[d] = true } else { i.p1.directions[d] = true }));
        for _ in 0..4 {
            s.step(idle());
        }
    }
}

/// Main Menu, Multi Player, Local; P1 takes `p1`, P2 takes Ken, where his
/// cursor starts; Japan; a second into the fight loop.
fn local_vs_ken(preset: RulesetPreset, rom: Assets, p1: TournamentFighter) -> GameSession {
    local_match(preset, rom, p1, TournamentFighter::Ken)
}

/// Main Menu, Multi Player, Local; P1 takes `p1` and P2 `p2` (from Ken,
/// where his cursor starts); Japan; a second into the fight loop.
fn local_match(preset: RulesetPreset, rom: Assets, p1: TournamentFighter, p2: TournamentFighter) -> GameSession {
    let art = cast_art(&rom);
    let config = MatchConfig::from_preset(preset);
    let layout = SelectScreen::local(&config, &TournamentFighter::ALL);
    let mut s = GameSession::new(rom, config)
        .with_sprite_bank(&art.bank)
        .with_player_tables(&art.catalogues);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN_DIR] = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(tap(&mut s, with(|i| i.menu.confirm = true)), "select");
    walk_to(&mut s, &layout, false, 0, p1);
    if p2 != TournamentFighter::Ken {
        let ken = layout.tiles().iter().position(|f| f.tournament() == Some(TournamentFighter::Ken)).expect("Ken's tile");
        walk_to(&mut s, &layout, true, ken, p2);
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
    let roster = s.fight_machine().unwrap().match_config().roster;
    assert_eq!((roster.p1_tournament(), roster.p2_tournament()), (p1, p2));
    s
}

/// P1's sprite entries face right: none has the x-flip bit.
fn p1_faces_right(s: &GameSession) -> bool {
    let m = s.fight_machine().unwrap();
    let start = usize::from(m.diagnostic_telemetry().p1.entity_offset);
    let o = &m.state.objectram;
    (0..24).all(|e| u16::from_be_bytes([o[start + e * 0x40 + 2], o[start + e * 0x40 + 3]]) & 0x100 == 0)
}

/// The pixels a fighter draws in `frame`: where it differs from the same
/// scene drawn without his sprite entries. `p2` picks the fighter.
fn his_pixels(s: &GameSession, graphics: &Assets, p2: bool) -> (Vec<u32>, Vec<bool>) {
    let m = s.fight_machine().unwrap();
    let t = m.diagnostic_telemetry();
    let start = usize::from(if p2 { t.p2.entity_offset } else { t.p1.entity_offset });
    let scene = m.state.scene();
    let mut without = scene.clone();
    without.objectram[start..start + 24 * 0x40].fill(0);
    let (full, bare) = (render_frame(graphics, &scene).argb, render_frame(graphics, &without).argb);
    let mask = full.iter().zip(&bare).map(|(a, b)| a != b).collect();
    (full, mask)
}

/// The box around a mask's set pixels: x0, y0, x1, y1 (inclusive).
fn bounds(mask: &[bool]) -> [usize; 4] {
    let mut b = [usize::MAX, usize::MAX, 0, 0];
    for (i, _) in mask.iter().enumerate().filter(|(_, &on)| on) {
        let (x, y) = (i % WIDTH, i / WIDTH);
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    b
}

/// A mask cropped to its box, mirrored left to right when `mirror`.
fn shape(mask: &[bool], mirror: bool) -> Vec<Vec<bool>> {
    let [x0, y0, x1, y1] = bounds(mask);
    (y0..=y1)
        .map(|y| (x0..=x1).map(|x| mask[y * WIDTH + if mirror { x0 + x1 - x } else { x }]).collect())
        .collect()
}

#[test]
fn facing_right_every_preset_draws_him_as_the_rom_does() {
    let Some(a) = assets() else { return };
    // Faithful 1987's Local offers the arcade's two, so its fight is Ryu's;
    // the overhaul's puts Sagat on the left, facing right.
    let faithful = local_vs_ken(RulesetPreset::Faithful1987, a, TournamentFighter::Ryu);
    let overhaul = local_vs_ken(RulesetPreset::DefinitiveOverhaul, assets().unwrap(), TournamentFighter::Sagat);
    let rom = assets().unwrap();
    assert!(p1_faces_right(&overhaul), "Sagat on the left faces right");
    let scene = overhaul.fight_machine().unwrap().state.scene();

    // His right-facing frame through Faithful 1987's graphics is the ROM's.
    let graphics = faithful.fight_assets().unwrap();
    assert!(graphics.sprite_swaps.is_empty(), "Faithful 1987 has no swaps");
    assert_eq!(render_frame(graphics, &scene).argb, render_frame(&rom, &scene).argb, "Faithful 1987 is the ROM's frame");

    // Through the overhaul's too: facing right the ROM's drawing is right.
    let graphics = overhaul.fight_assets().unwrap();
    assert!(!graphics.sprite_swaps.is_empty());
    assert!(graphics.sprite_swaps.iter().all(|((_, flipped), _)| flipped), "every swap is for facing left");
    assert_eq!(render_frame(graphics, &scene).argb, render_frame(&rom, &scene).argb, "facing right: the ROM's frame");
}

#[test]
fn facing_left_in_a_real_fight_he_is_drawn_whole_with_his_new_head() {
    // Sagat on the right, as P2, faces left: the game places and flips his
    // sprite entries itself. Drawn without the swaps he is the exact mirror
    // of his right-facing self (P1, the same frame of his stance): every
    // pixel inside the mirrored box, none split off. With the swaps only
    // his head changes.
    let Some(a) = assets() else { return };
    let right = local_vs_ken(RulesetPreset::DefinitiveOverhaul, a, TournamentFighter::Sagat);
    let left = local_match(RulesetPreset::DefinitiveOverhaul, assets().unwrap(), TournamentFighter::Ryu, TournamentFighter::Sagat);
    let rom = assets().unwrap();
    let graphics = left.fight_assets().unwrap();
    let mut plain = rom.with_sprite_bank(&cast_art(&rom).bank);
    plain.sprite_swaps = Default::default();

    let (_, facing_right) = his_pixels(&right, right.fight_assets().unwrap(), false);
    let (mirror_px, mirror) = his_pixels(&left, &plain, true);
    let [x0, _, x1, _] = bounds(&facing_right);
    assert!(x1 - x0 < 80, "facing right he is one figure, {} wide", x1 - x0 + 1);
    assert_eq!(shape(&mirror, false), shape(&facing_right, true), "facing left, the plain mirror of his right-facing self");

    let (fixed_px, fixed) = his_pixels(&left, graphics, true);
    assert_eq!(bounds(&fixed), bounds(&mirror), "his new head keeps his outline's box");
    let [_, y0, _, _] = bounds(&mirror);
    let changed: Vec<usize> = (0..fixed_px.len()).filter(|&i| fixed_px[i] != mirror_px[i]).collect();
    assert!((20..400).contains(&changed.len()), "facing left only his head changes: {} pixels", changed.len());
    assert!(changed.iter().all(|&i| i / WIDTH < y0 + 32), "every change is in his head");
}

/// Whether `side`'s large frame shows `bust` whole, pixel for pixel,
/// centred inside the frame's two-pixel border (`front_end_select.rs`).
fn panel_shows(frame: &Frame, layout: &SelectScreen, side: usize, bust: &Bust) -> bool {
    let (x, y, w, h) = layout.panel_rect(side);
    let (ox, oy) = (x + 2 + (w - 4 - bust.width) / 2, y + 2 + (h - 4 - bust.height) / 2);
    bust.argb.iter().enumerate().all(|(i, &p)| frame.argb[(oy + i / bust.width) * WIDTH + ox + i % bust.width] == p)
}

#[test]
fn the_p1_select_bust_turned_to_face_p2_is_corrected_and_p2s_is_the_roms() {
    let Some(a) = assets() else { return };
    let turned = decode_select_busts_turned(&a)[11].take().expect("his bust has a fix-up");
    let plain = decode_select_busts(&a)[11].take().unwrap();
    let config = MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul);
    let layout = SelectScreen::local(&config, &TournamentFighter::ALL);
    let art = cast_art(&a);
    let mut s = GameSession::new(a, config).with_sprite_bank(&art.bank).with_player_tables(&art.catalogues);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN_DIR] = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(tap(&mut s, with(|i| i.menu.confirm = true)), "select");
    // P1 from Ryu and P2 from Ken onto Sagat.
    walk_to(&mut s, &layout, false, 0, TournamentFighter::Sagat);
    walk_to(&mut s, &layout, true, 1, TournamentFighter::Sagat);
    for _ in 0..30 {
        s.step(idle());
    }
    let frame = s.step(idle()).frame;
    assert!(panel_shows(&frame, &layout, 0, &turned.mirrored()), "P1: his bust turned to face right, corrected");
    assert!(!panel_shows(&frame, &layout, 0, &plain.mirrored()), "P1: not the ROM's mirrored");
    assert!(panel_shows(&frame, &layout, 1, &plain), "P2: the ROM's, facing left");
}
