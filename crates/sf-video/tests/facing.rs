//! Ticket #353: facing fix-ups. A fighter's facing file corrects each of his
//! drawings that shows a one-sided detail (Sagat's eyepatch) in the facing
//! where it is on the wrong side. The art build puts each corrected
//! drawing's changed tiles in the bank and swaps them in for that facing
//! only, so:
//! - in the facing a head names, his drawing is the corrected one;
//! - in the other facing it is exactly as stored;
//! - other fighters get no swaps.
//!
//! The ROM checks need the local ROMs and skip without them.

use std::path::Path;

use sf_video::art::{load_art, load_art_from, rom_only, ArtSources, Grid, Pens, Source, TRANSPARENT};
use sf_video::art_pack::ArtPack;
use sf_video::background_bank::{BackgroundBank, MapLayer, ROM_BG_TILES};
use sf_video::busts::{bust_block, decode_busts_placed, decode_select_busts, decode_select_busts_turned, FIGHTERS};
use sf_video::ending_screens::ending_key;
use sf_video::render::{VISAREA_X, VISAREA_Y};
use sf_video::vs_screens::vs_key;
use sf_video::decode::decode_sprite_tile;
use sf_video::facing::{bust_head, CopyBox, Drawing, Facing, FacingFile, Head, FACING_FILES};
use sf_video::romset::{load_assets, Assets};
use sf_video::sprite_bank::sprite_slot;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const SAGAT: &str = include_str!("../../../art/recipes/sagat.json");
const RYU: &str = include_str!("../../../art/recipes/ryu.json");
const SAGAT_REVIEW: &str = include_str!("../../../art/review/sagat.json");
const PACK: &str = "../../assets/sf1-port-art";

fn rom() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).unwrap())
}

fn pens(width: usize, height: usize, f: impl Fn(usize, usize) -> u8) -> Pens {
    Pens { width, height, pens: (0..width * height).map(|i| f(i % width, i / width)).collect() }
}

fn head(copies: Vec<CopyBox>, pens: Vec<[usize; 3]>) -> Head {
    Head { drawing: Drawing { pose: Some("x".into()), ..Drawing::default() }, fix: Facing::Right, copies, pens, note: String::new() }
}

#[test]
fn a_correction_copies_from_the_stored_drawing_then_places_its_pens() {
    // Each pixel's pen is its x: a swap of two mirrored boxes reads both
    // from the stored drawing, not from the other copy's result.
    let stored = pens(8, 2, |x, _| x as u8);
    let swap = head(
        vec![
            CopyBox { from: [0, 0, 3, 2], to: [5, 0], mirror: true },
            CopyBox { from: [5, 0, 3, 2], to: [0, 0], mirror: true },
        ],
        vec![[3, 1, 14], [4, 1, usize::from(TRANSPARENT)]],
    );
    let fixed = swap.corrected(&stored).unwrap();
    assert_eq!(&fixed.pens[..8], &[7, 6, 5, 3, 4, 2, 1, 0]);
    assert_eq!(&fixed.pens[8..], &[7, 6, 5, 14, TRANSPARENT, 2, 1, 0]);

    let plain = head(vec![CopyBox { from: [0, 0, 2, 1], to: [6, 1], mirror: false }], vec![]);
    assert_eq!(&plain.corrected(&stored).unwrap().pens[14..], &[0, 1]);
}

#[test]
fn a_correction_past_the_drawing_is_an_error_not_a_panic() {
    let stored = pens(8, 2, |_, _| 1);
    assert!(head(vec![CopyBox { from: [6, 0, 3, 1], to: [0, 0], mirror: false }], vec![]).corrected(&stored).is_err());
    assert!(head(vec![CopyBox { from: [0, 0, 3, 1], to: [6, 1], mirror: true }], vec![]).corrected(&stored).is_err());
    assert!(head(vec![], vec![[8, 0, 1]]).corrected(&stored).is_err());
    assert!(head(vec![], vec![[0, 0, 16]]).corrected(&stored).is_err());
}

#[test]
fn a_head_or_skip_names_a_rom_grid_or_a_pose_not_both() {
    let file = |drawing: &str| format!(r#"{{"fighter": "x", "heads": [{{{drawing}, "fix": "left"}}]}}"#);
    let grid = r#""rom": {"code": "0x2c00", "large": true, "rows": 3, "cols": 1}"#;
    assert!(FacingFile::parse(&file(grid)).is_ok());
    assert!(FacingFile::parse(&file(r#""pose": "crouch""#)).is_ok());
    assert!(FacingFile::parse(&file(&format!(r#"{grid}, "pose": "crouch""#))).is_err());
    assert!(FacingFile::parse(&file(r#""bust": true"#)).is_ok());
    assert!(FacingFile::parse(&file(r#""pose": "crouch", "bust": true"#)).is_err());
    assert!(FacingFile::parse(&file(r#""note": "nothing""#)).is_err());
    assert!(FacingFile::parse(r#"{"fighter": "x", "heads": [], "skips": [{"why": "no drawing"}]}"#).is_err());
}

#[test]
fn sagats_file_is_the_only_one_and_fixes_each_drawing_once() {
    assert_eq!(FACING_FILES.len(), 1);
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    assert_eq!(file.fighter, "sagat");
    let mut named: Vec<&Drawing> = file.heads.iter().map(|h| &h.drawing).chain(file.skips.iter().map(|s| &s.drawing)).collect();
    let all = named.len();
    named.sort_by_key(|d| format!("{d:?}"));
    named.dedup();
    assert_eq!(named.len(), all, "a drawing is listed twice");
}

/// A drawing's name in the review: its ROM code or its pose.
fn name(d: &Drawing) -> String {
    match (&d.rom, &d.pose) {
        (Some(g), _) => format!("{:#06x}", g.code),
        (None, Some(p)) => p.clone(),
        _ => "bust".into(),
    }
}

/// The maintainer's frame-by-frame review (#353, 2026-12-14): facing right
/// the ROM draws the patch on his right eye on every frame, so no fight
/// drawing is fixed facing right. Facing left:
/// - the "wrong eye" frames a tile swap can fix move the patch;
/// - thrown 1, thrown 2 and 0x2e84 keep the fix they had;
/// - grabbed 0x2e00, 0x2e80 and 0x2e0c need new art and keep their fix
///   until it comes (the 3.1 rework, #280).
const FIXED_FACING_LEFT: [&str; 28] = [
    // Wrong eye, by tile swap.
    "0x2c00", "crouch", "crouching_hit", "crouching_punch", "crouching_kick_chamber", "crouching_kick_2",
    "0x2f06", "0x2d0a", "0x2d80", "0x2c8c", "jump_punch", "jump_kick", "tiger_knee_high_kick",
    "0x2c04", "0x2c0a", "0x2c80", "0x2d8c", "0x2c86", "0x2d06", "0x2d84", "0x2f00", "0x2e06",
    // The fixed head is right.
    "thrown_1", "thrown_2", "0x2e84",
    // Needs new art; the least wrong today.
    "0x2e00", "0x2e80", "0x2e0c",
];

/// "Wrong eye" frames no tile swap can fix: near profile (one eye shows),
/// his back turned (only the strap), lying face up. New art, #280.
const NEW_ART_FACING_LEFT: [&str; 10] = [
    "sweep_1", "sweep_2", "sweep_3", "jump_punch_down", "jump_kick_high", "jump_kick_down",
    "low_tiger_shot_1", "low_tiger_shot_2", "0x2d00", "lying",
];

#[test]
fn facing_right_no_fight_drawing_of_his_is_fixed() {
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    for h in file.heads.iter().filter(|h| !h.drawing.bust) {
        assert_eq!(h.fix, Facing::Left, "{} is fixed facing right", name(&h.drawing));
    }
}

#[test]
fn facing_left_the_reviewed_frames_are_fixed_and_the_rest_wait_for_new_art() {
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    let mut fixed: Vec<String> = file.heads.iter().filter(|h| !h.drawing.bust).map(|h| name(&h.drawing)).collect();
    fixed.sort();
    let mut want: Vec<String> = FIXED_FACING_LEFT.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(fixed, want);
    let mut skipped: Vec<String> = file.skips.iter().map(|s| name(&s.drawing)).collect();
    skipped.sort();
    let mut want: Vec<String> = NEW_ART_FACING_LEFT.iter().map(|s| s.to_string()).chain(["0x2e88".to_string()]).collect();
    want.sort();
    assert_eq!(skipped, want, "the new-art frames and 0x2e88");
    for s in &file.skips {
        let n = name(&s.drawing);
        if n == "0x2e88" {
            assert!(s.why.contains("no change in either facing"), "{}", s.why);
        } else {
            assert!(s.why.contains("#280"), "{n}: {}", s.why);
        }
    }
}

#[test]
fn every_swap_of_his_fight_drawings_is_for_facing_left() {
    let Some(a) = rom() else { return };
    let art = load_art(&a, &[&rom_only(SAGAT).unwrap()]).unwrap();
    assert!(!art.bank.swaps().is_empty());
    assert!(art.bank.swaps().iter().all(|((_, flipped), _)| flipped), "a swap facing right");
    let Ok(pack) = ArtPack::open(Path::new(PACK)) else {
        eprintln!("skipping the pack's poses: the art pack is not present");
        return;
    };
    let art = load_art_from(&a, &ArtSources { recipes: &[SAGAT], reviews: Some(&[SAGAT_REVIEW]), pack: Ok(&pack) }).unwrap();
    assert!(art.bank.swaps().iter().all(|((_, flipped), _)| flipped), "a swap facing right");
}

/// The tile the renderer reads for `code` with the x-flip bit `flipped`.
fn drawn(a: &Assets, code: u16, flipped: bool) -> [[u8; 16]; 16] {
    decode_sprite_tile(&a.gfx3, a.sprite_swaps.slot(sprite_slot(code), flipped))
}

fn tile_of(p: &Pens, ox: usize, oy: usize) -> [[u8; 16]; 16] {
    std::array::from_fn(|y| std::array::from_fn(|x| p.pens[(oy + y) * p.width + ox + x]))
}

#[test]
fn each_rom_head_draws_corrected_in_its_facing_and_as_stored_in_the_other() {
    let Some(a) = rom() else { return };
    let art = load_art(&a, &[&rom_only(SAGAT).unwrap()]).unwrap();
    let banked = a.with_sprite_bank(&art.bank);
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    let mut checked = 0;
    for h in file.heads.iter().filter(|h| h.drawing.rom.is_some()) {
        let grid: Grid = h.drawing.rom.unwrap();
        let stored = Pens::from_grid(&a.gfx3, &grid);
        let fixed = h.corrected(&stored).unwrap();
        assert_ne!(fixed, stored, "{:#06x} changes", grid.code);
        let wrong = h.fix.flipped();
        for (code, ox, oy) in grid.tiles() {
            assert_eq!(drawn(&banked, code, wrong), tile_of(&fixed, ox, oy), "{:#06x} tile {code:#06x}", grid.code);
            assert_eq!(drawn(&banked, code, !wrong), tile_of(&stored, ox, oy), "{:#06x} tile {code:#06x}", grid.code);
        }
        checked += 1;
    }
    assert!(checked >= 18, "{checked} ROM heads");
    // The ROM's own graphics swap nothing.
    assert!(a.sprite_swaps.is_empty());
}

#[test]
fn other_fighters_get_no_swaps() {
    let Some(a) = rom() else { return };
    let ryu = load_art(&a, &[&rom_only(RYU).unwrap()]).unwrap();
    assert!(ryu.bank.swaps().is_empty(), "Sagat's fix-ups load with his recipe only");
    let both = load_art(&a, &[&rom_only(RYU).unwrap(), &rom_only(SAGAT).unwrap()]).unwrap();
    let ryu_codes: Vec<u16> = both
        .catalogue("ryu")
        .unwrap()
        .poses
        .iter()
        .flat_map(|p| p.grid.tiles())
        .map(|(code, _, _)| code)
        .collect();
    for ((slot, _), _) in both.bank.swaps().iter() {
        assert!(!ryu_codes.iter().any(|&c| sprite_slot(c) == slot), "a swap on Ryu's tile slot {slot:#06x}");
    }
}

#[test]
fn each_pose_head_draws_corrected_in_its_facing_and_as_stored_in_the_other() {
    let Some(a) = rom() else { return };
    let Ok(pack) = ArtPack::open(Path::new(PACK)) else {
        eprintln!("skipping: the art pack is not present");
        return;
    };
    let art = load_art_from(&a, &ArtSources { recipes: &[SAGAT], reviews: Some(&[SAGAT_REVIEW]), pack: Ok(&pack) }).unwrap();
    assert!(art.kept.is_empty(), "{:?}", art.kept);
    let banked = a.with_sprite_bank(&art.bank);
    let sagat = art.catalogue("sagat").unwrap();
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    let mut checked = 0;
    for h in &file.heads {
        let Some(name) = &h.drawing.pose else { continue };
        let pose = sagat.pose(name).unwrap_or_else(|| panic!("no pose {name}"));
        assert_ne!(pose.source, Source::Rom, "{name}");
        let stored = Pens::from_grid(&banked.gfx3, &pose.grid);
        let built = &art.built.iter().find(|(_, p, _)| p == name).unwrap().2;
        // The built drawing, corrected, on its grid's padded canvas.
        let mut fixed = stored.clone();
        let c = h.corrected(built).unwrap();
        for y in 0..c.height {
            for x in 0..c.width {
                fixed.pens[y * fixed.width + x] = c.at(x, y);
            }
        }
        assert_ne!(fixed, stored, "{name} changes");
        let wrong = h.fix.flipped();
        for (code, ox, oy) in pose.grid.tiles() {
            assert_eq!(drawn(&banked, code, wrong), tile_of(&fixed, ox, oy), "{name} tile {code:#06x}");
            assert_eq!(drawn(&banked, code, !wrong), tile_of(&stored, ox, oy), "{name} tile {code:#06x}");
        }
        checked += 1;
    }
    assert!(checked >= 10, "{checked} pose heads");
}

// His VS bust: the ROM's faces left with the patch on his right eye, so
// it is corrected wherever it is turned to face right: the P1 select
// bust, the left side of a VS screen and the ending card.

const SAGAT_BUST: usize = 11;
/// The VS bust blocks' first screen column by side, and their top row.
const BLOCK_COL: [usize; 2] = [4, 14];
const BLOCK_ROW: usize = 3;

fn mirrored(p: &Pens) -> Pens {
    pens(p.width, p.height, |x, y| p.at(p.width - 1 - x, y))
}

fn his_bust(a: &Assets) -> (Pens, Pens) {
    let stored = bust_block(a, SAGAT_BUST).unwrap();
    let head = bust_head(FIGHTERS[SAGAT_BUST]).expect("Sagat's bust has a fix-up");
    assert_eq!(head.fix, Facing::Right, "wrong when turned to face right");
    let fixed = head.corrected(&stored).unwrap();
    assert_ne!(fixed, stored);
    (stored, fixed)
}

#[test]
fn only_sagats_bust_has_a_fix_up() {
    for (i, name) in FIGHTERS.iter().enumerate() {
        assert_eq!(bust_head(name).is_some(), i == SAGAT_BUST, "{name}");
    }
}

#[test]
fn his_select_bust_turned_to_face_right_is_corrected() {
    let Some(a) = rom() else { return };
    let (stored, fixed) = his_bust(&a);
    let turned = decode_select_busts_turned(&a);
    for (i, b) in turned.iter().enumerate() {
        assert_eq!(b.is_some(), i == SAGAT_BUST, "{}", FIGHTERS[i]);
    }
    let turned = turned[SAGAT_BUST].as_ref().unwrap();
    let plain = decode_select_busts(&a)[SAGAT_BUST].take().unwrap();
    assert_eq!((turned.width, turned.height), (plain.width, plain.height));
    // Both are held facing left, as the select holds every ROM bust; the
    // large frame mirrors them for P1. Where the correction leaves a pen
    // alone the two are the same pixel.
    let (_, at) = decode_busts_placed(&a)[SAGAT_BUST].take().unwrap();
    let (ox, oy) = (at.x as isize - (BLOCK_COL[1] * 16) as isize, at.y as isize - (BLOCK_ROW * 16 - VISAREA_Y) as isize);
    let mut changed = 0;
    for y in 0..plain.height {
        for x in 0..plain.width {
            let (bx, by) = (x as isize + ox, y as isize + oy);
            let (t, p) = (turned.argb[y * plain.width + x], plain.argb[y * plain.width + x]);
            let inside = (0..96).contains(&bx) && (0..96).contains(&by);
            if !inside || fixed.at(bx as usize, by as usize) == stored.at(bx as usize, by as usize) {
                assert_eq!(t, p, "({x}, {y})");
            } else if t != p {
                changed += 1;
            }
        }
    }
    assert!(changed > 100, "{changed} pixels change");
}

/// The bust block a bank view draws on `side`.
fn view_block(bank: &BackgroundBank, g: &Assets, key: &str, side: usize) -> (Pens, Vec<u16>) {
    let view = bank.view(key).unwrap_or_else(|| panic!("no {key}"));
    let first = (usize::from(view.scroll) + VISAREA_X) / 16;
    let mut codes = Vec::new();
    let mut out = pens(96, 96, |_, _| 0);
    for r in 0..6 {
        for k in 0..6 {
            let cell = bank.cell(view.page, MapLayer::Bg, first + BLOCK_COL[side] + k, BLOCK_ROW + r);
            codes.push(cell.code);
            let tile = decode_sprite_tile(&g.gfx1, usize::from(cell.code));
            for y in 0..16 {
                for x in 0..16 {
                    let tx = if cell.attr & 1 != 0 { 15 - x } else { x };
                    let ty = if cell.attr & 2 != 0 { 15 - y } else { y };
                    out.pens[(r * 16 + y) * 96 + k * 16 + x] = tile[ty][tx];
                }
            }
        }
    }
    (out, codes)
}

#[test]
fn the_vs_screens_and_his_ending_draw_his_left_bust_corrected_and_his_right_as_the_rom() {
    let Some(a) = rom() else { return };
    let (stored, fixed) = his_bust(&a);
    let mut bank = BackgroundBank::new();
    bank.add_vs_screens(&a).unwrap();
    bank.add_ending_screens(&a).unwrap();
    let g = a.with_background_bank(&bank);
    for other in FIGHTERS {
        if other != "Sagat" {
            assert_eq!(view_block(&bank, &g, &vs_key("Sagat", other), 0).0, mirrored(&fixed), "Sagat vs {other}");
        }
        assert_eq!(view_block(&bank, &g, &vs_key(other, "Sagat"), 1).0, stored, "{other} vs Sagat");
    }
    assert_eq!(view_block(&bank, &g, &vs_key("Sagat", "Sagat"), 0).0, mirrored(&fixed), "his mirror match");
    assert_eq!(view_block(&bank, &g, &ending_key("Sagat"), 0).0, mirrored(&fixed), "his ending");
    // Every other bust block is drawn with the ROM's own tiles.
    for l in FIGHTERS {
        for r in FIGHTERS {
            if (l, r) == ("Ryu", "Ken") {
                continue;
            }
            for (side, who) in [(0, l), (1, r)] {
                if (side, who) != (0, "Sagat") {
                    let (_, codes) = view_block(&bank, &g, &vs_key(l, r), side);
                    assert!(codes.iter().all(|&c| usize::from(c) < ROM_BG_TILES), "{l} vs {r}, {who}");
                }
            }
        }
    }
    for f in &FIGHTERS[2..11] {
        let (_, codes) = view_block(&bank, &g, &ending_key(f), 0);
        assert!(codes.iter().all(|&c| usize::from(c) < ROM_BG_TILES), "{f}'s ending");
    }
}
