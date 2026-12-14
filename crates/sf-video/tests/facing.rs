//! Ticket #353: facing fix-ups. A fighter's facing file corrects each of his
//! drawings that shows a one-sided detail (Sagat's eyepatch) in the facing
//! where it is on the wrong side. The art build puts each corrected
//! drawing's changed tiles in the bank and swaps them in for that facing
//! only. Sagat's fight frames are the ROM's facing right; facing left each
//! draws its new NB3 head, approved by the owner (2026-12-14), but 0x2e84
//! (the plain mirror, the owner's choice) and 0x2e88 (no patch). His bust
//! keeps its fix wherever it is turned to face right.
//!
//! The ROM checks need the local ROMs and skip without them.

use std::path::Path;

use sf_video::art::{load_art, load_art_from, rom_only, ArtSources, Pens, TRANSPARENT};
use sf_video::art_pack::ArtPack;
use sf_video::background_bank::{BackgroundBank, MapLayer, ROM_BG_TILES};
use sf_video::busts::{bust_block, decode_busts_placed, decode_select_busts, decode_select_busts_turned, FIGHTERS};
use sf_video::ending_screens::ending_key;
use sf_video::render::{VISAREA_X, VISAREA_Y};
use sf_video::vs_screens::vs_key;
use sf_video::decode::decode_sprite_tile;
use sf_video::facing::{bust_head, Composite, CopyBox, Drawing, Facing, FacingFile, Head, FACING_FILES};
use sf_video::romset::{load_assets, Assets};
use sf_video::sprite_bank::sprite_slot;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const SAGAT: &str = include_str!("../../../art/recipes/sagat.json");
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
    Head {
        drawing: Drawing { pose: Some("x".into()), ..Drawing::default() },
        fix: Facing::Right,
        copies,
        composite: None,
        pens,
        note: String::new(),
    }
}

fn composite(at: [usize; 2], rows: &[&str]) -> Option<Composite> {
    Some(Composite { at, rows: rows.iter().map(|r| r.to_string()).collect() })
}

#[test]
fn a_composite_puts_its_pens_over_the_copies_and_dots_keep_the_stored_pen() {
    // Each pixel's pen is its x. The copy puts x 0-1 at 6-7; the composite
    // then puts pens in a 3x2 box at (5, 0), a dot keeping what is there;
    // the hand-placed pens go last.
    let stored = pens(8, 2, |x, _| x as u8);
    let mut h = head(vec![CopyBox { from: [0, 0, 2, 1], to: [6, 0], mirror: false }], vec![[7, 1, 9]]);
    h.composite = composite([5, 0], &["a.f", ".3."]);
    let fixed = h.corrected(&stored).unwrap();
    assert_eq!(&fixed.pens[..8], &[0, 1, 2, 3, 4, 10, 0, TRANSPARENT]);
    assert_eq!(&fixed.pens[8..], &[0, 1, 2, 3, 4, 5, 3, 9]);
}

#[test]
fn a_bad_composite_is_an_error_not_a_panic() {
    let stored = pens(8, 2, |_, _| 1);
    let with = |at, rows: &[&str]| {
        let mut h = head(vec![], vec![]);
        h.composite = composite(at, rows);
        h.corrected(&stored)
    };
    assert!(with([0, 0], &["12", "1"]).is_err(), "rows of two widths");
    assert!(with([0, 0], &["1g"]).is_err(), "not a pen");
    assert!(with([0, 0], &["1A"]).is_err(), "pens are lower case");
    assert!(with([7, 0], &["12"]).is_err(), "past the right edge");
    assert!(with([0, 1], &["1", "1"]).is_err(), "past the bottom");
    assert!(with([7, 1], &["."]).is_ok(), "a dot puts nothing");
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

/// A drawing's name: its ROM code or its pose.
fn name(d: &Drawing) -> String {
    match (&d.rom, &d.pose) {
        (Some(g), _) => format!("{:#06x}", g.code),
        (None, Some(p)) => p.clone(),
        _ => "bust".into(),
    }
}

// The maintainer's second review (#353, 2026-12-14): facing right the ROM
// draws the patch on his right eye on every fight frame, so it stands.
// Facing left every fight frame takes a new NB3 head, composited over the
// plain mirror; the owner approved each in review (2026-12-14) and kept
// 0x2e84 as the plain mirror. 0x2e88 shows no patch. His bust keeps its
// fix (below).

/// The fight drawings left as the plain mirror, and why.
const PLAIN: [(&str, &str); 2] = [("0x2e84", "owner's choice"), ("0x2e88", "no change in either facing")];

#[test]
fn every_fight_drawing_of_his_but_two_draws_a_new_head_facing_left() {
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    let fights: Vec<&Head> = file.heads.iter().filter(|h| !h.drawing.bust).collect();
    assert_eq!(fights.len(), 37, "his new left-facing heads");
    for h in &fights {
        let n = name(&h.drawing);
        assert_eq!(h.fix, Facing::Left, "{n}: facing right the ROM drawing stands");
        assert!(h.copies.is_empty() && h.pens.is_empty(), "{n}: the head is its composite alone");
        let c = h.composite.as_ref().unwrap_or_else(|| panic!("{n}: no composite"));
        assert!(c.pens().unwrap().len() >= 20, "{n}: a head, not a pen or two");
        assert!(h.note.contains("approved by the owner"), "{n}: {}", h.note);
    }
    let skipped: Vec<String> = file.skips.iter().map(|s| name(&s.drawing)).collect();
    assert_eq!(skipped, PLAIN.map(|(n, _)| n.to_owned()), "the plain-mirror drawings");
    for (s, (_, why)) in file.skips.iter().zip(PLAIN) {
        assert!(s.why.contains(why), "{}", s.why);
    }
}

/// A drawing's 16x16 tile at (`ox`, `oy`), transparent past its edges.
fn tile_of(p: &Pens, ox: usize, oy: usize) -> [[u8; 16]; 16] {
    std::array::from_fn(|y| {
        std::array::from_fn(|x| if ox + x < p.width && oy + y < p.height { p.at(ox + x, oy + y) } else { TRANSPARENT })
    })
}

#[test]
fn facing_right_is_the_rom_and_facing_left_draws_each_new_head() {
    // Facing right the renderer reads the stored tile. Facing left it reads
    // the corrected tile where the head changes it, and mirrors it; every
    // other tile, and every tile of a plain-mirror drawing, is the stored one.
    let Some(a) = rom() else { return };
    let art = load_art(&a, &[&rom_only(SAGAT).unwrap()]).unwrap();
    assert!(art.bank.swaps().iter().all(|((_, flipped), _)| flipped), "every swap is for facing left");
    let banked = a.with_sprite_bank(&art.bank);
    let file = FacingFile::parse(FACING_FILES[0]).unwrap();
    let (mut drawings, mut changed) = (0, 0);
    for h in file.heads.iter().filter(|h| h.drawing.rom.is_some()) {
        let grid = h.drawing.rom.unwrap();
        let stored = Pens::from_grid(&a.gfx3, &grid);
        let fixed = h.corrected(&stored).unwrap();
        assert_ne!(fixed, stored, "{:#06x}: its head changes it", grid.code);
        for (code, ox, oy) in grid.tiles() {
            let rom_tile = decode_sprite_tile(&a.gfx3, sprite_slot(code));
            assert_eq!(drawn(&banked, code, false), rom_tile, "{:#06x} tile {code:#06x} facing right", grid.code);
            assert_eq!(drawn(&banked, code, true), tile_of(&fixed, ox, oy), "{:#06x} tile {code:#06x} facing left", grid.code);
            changed += usize::from(tile_of(&fixed, ox, oy) != rom_tile);
        }
        drawings += 1;
    }
    assert!(drawings == 18 && changed >= drawings, "{drawings} ROM drawings, {changed} tiles changed");
    for grid in file.skips.iter().filter_map(|s| s.drawing.rom) {
        for (code, _, _) in grid.tiles() {
            let stored = decode_sprite_tile(&a.gfx3, sprite_slot(code));
            assert_eq!(drawn(&banked, code, false), stored, "{:#06x} facing right", grid.code);
            assert_eq!(drawn(&banked, code, true), stored, "{:#06x} facing left: the plain mirror", grid.code);
        }
    }
    let Ok(pack) = ArtPack::open(Path::new(PACK)) else {
        eprintln!("skipping the pack's poses: the art pack is not present");
        return;
    };
    let art = load_art_from(&a, &ArtSources { recipes: &[SAGAT], reviews: Some(&[SAGAT_REVIEW]), pack: Ok(&pack) }).unwrap();
    assert!(art.kept.is_empty(), "{:?}", art.kept);
    let banked = a.with_sprite_bank(&art.bank);
    let catalogue = art.catalogue("sagat").expect("his catalogue loads");
    let mut poses = 0;
    for h in file.heads.iter().filter(|h| h.drawing.pose.is_some()) {
        let name = h.drawing.pose.as_deref().unwrap();
        let pose = catalogue.pose(name).unwrap_or_else(|| panic!("no pose {name}"));
        let (_, _, built) = art.built.iter().find(|(f, p, _)| f == "sagat" && p == name).expect("in the bank");
        let fixed = h.corrected(built).unwrap();
        for (code, ox, oy) in pose.grid.tiles() {
            assert_eq!(drawn(&banked, code, false), tile_of(built, ox, oy), "{name} tile {code:#06x} facing right");
            assert_eq!(drawn(&banked, code, true), tile_of(&fixed, ox, oy), "{name} tile {code:#06x} facing left");
        }
        poses += 1;
    }
    assert!(poses >= 15, "{poses} poses");
}

/// The tile the renderer reads for `code` with the x-flip bit `flipped`.
fn drawn(a: &Assets, code: u16, flipped: bool) -> [[u8; 16]; 16] {
    decode_sprite_tile(&a.gfx3, a.sprite_swaps.slot(sprite_slot(code), flipped))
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
