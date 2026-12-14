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
use sf_video::decode::decode_sprite_tile;
use sf_video::facing::{CopyBox, Drawing, Facing, FacingFile, Head, FACING_FILES};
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
    Head { drawing: Drawing { rom: None, pose: Some("x".into()) }, fix: Facing::Right, copies, pens, note: String::new() }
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
