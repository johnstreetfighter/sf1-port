//! Ticket #344 (BC4a): M. Bison's VS screens in the background bank's
//! local part, for Local Versus and Training.
//!
//! - Every one of the twelve and Evil Ryu has a page against him on either
//!   side, and he has a mirror page: 27 views, after the ROM pairs' and
//!   Evil Ryu's, which stay as they were.
//! - Each page is Sagat's page for the same pair (Ryu's against Sagat for
//!   Evil Ryu, both sides redrawn), with the bust block drawn as his
//!   approved bust and the name as his approved nameplate. His bust faces
//!   left, so it is drawn as held on the right and mirrored on the left.
//! - Every other cell, and every palette row but the portraits', is the
//!   source page's.
//!
//! Local ROMs only; each test skips without them.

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

use std::path::Path;

use sf_engine::roster::{BonusChallenger, TournamentFighter};
use sf_video::background_bank::{BackgroundBank, Cell, LayerView, MapLayer, MAP_ROWS, PAGE_COLS};
use sf_video::decode::decode_sprite_tile;
use sf_video::render::VISAREA_X;
use sf_video::romset::{load_assets, Assets};
use sf_video::vs_screens::{vs_key, SCREEN_COLUMNS};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const BISON: &str = BonusChallenger::Bison.name();
const EVIL_RYU: &str = BonusChallenger::EvilRyu.name();

const BLOCK_ROW: usize = 3;
const BLOCK: usize = 6;
const BLOCK_COL: [usize; 2] = [4, 14];
const NAME_ROWS: [usize; 2] = [10, 11];
/// The name tiles his plate takes, by side: the ROM name's four.
const NAME_COLS: [std::ops::RangeInclusive<usize>; 2] = [6..=9, 14..=17];
/// The columns Evil Ryu's plate may change: five tiles and the bracket.
const EVIL_NAME_COLS: [std::ops::RangeInclusive<usize>; 2] = [4..=9, 14..=19];

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn first_column(view: LayerView) -> usize {
    (usize::from(view.scroll) + VISAREA_X) / 16
}

fn cell(bank: &BackgroundBank, view: LayerView, col: usize, row: usize) -> Cell {
    bank.cell(view.page, MapLayer::Bg, first_column(view) + col, row)
}

fn in_block(side: usize, col: usize, row: usize) -> bool {
    (BLOCK_COL[side]..BLOCK_COL[side] + BLOCK).contains(&col) && (BLOCK_ROW..BLOCK_ROW + BLOCK).contains(&row)
}

/// The bank with the ROM pairs' screens and Evil Ryu's, then his.
fn bank(rom: &Assets) -> (BackgroundBank, BackgroundBank) {
    let mut stock = BackgroundBank::new();
    assert_eq!(stock.add_vs_screens(rom), Ok(143));
    assert_eq!(evil_ryu_vs::add_vs_screens(rom, &mut stock), Ok(25));
    let mut bank = stock.clone();
    assert_eq!(bison_vs::add_vs_screens(rom, &mut bank), Ok(27));
    (stock, bank)
}

/// Who stands on each side of a page.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    Bison,
    EvilRyu,
}

/// Every page of his, its source page, and who is redrawn on each side.
fn pages() -> Vec<(String, String, [Option<Who>; 2])> {
    let mut out = Vec::new();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        out.push((vs_key(BISON, x), vs_key("Sagat", x), [Some(Who::Bison), None]));
        out.push((vs_key(x, BISON), vs_key(x, "Sagat"), [None, Some(Who::Bison)]));
    }
    out.push((vs_key(BISON, EVIL_RYU), vs_key("Sagat", "Ryu"), [Some(Who::Bison), Some(Who::EvilRyu)]));
    out.push((vs_key(EVIL_RYU, BISON), vs_key("Ryu", "Sagat"), [Some(Who::EvilRyu), Some(Who::Bison)]));
    out.push((vs_key(BISON, BISON), vs_key("Sagat", "Sagat"), [Some(Who::Bison); 2]));
    out
}

#[test]
fn every_pair_with_him_has_a_page_on_either_side() {
    let Some(rom) = assets() else { return };
    let (stock, bank) = bank(&rom);
    assert_eq!(pages().len(), 27);
    for (key, _, _) in pages() {
        assert!(bank.view(&key).is_some(), "{key}");
        assert!(stock.view(&key).is_none(), "{key} is new");
    }
    // The ROM pairs' and Evil Ryu's views and pages are untouched.
    let names: Vec<&str> = TournamentFighter::ALL.map(TournamentFighter::name).into_iter().chain([EVIL_RYU]).collect();
    for x in &names {
        for y in &names {
            assert_eq!(bank.view(&vs_key(x, y)), stock.view(&vs_key(x, y)), "{x} vs {y}");
        }
    }
    for page in 1..=stock.pages() as u8 {
        for col in 0..PAGE_COLS {
            for row in 0..MAP_ROWS {
                assert_eq!(bank.cell(page, MapLayer::Bg, col, row), stock.cell(page, MapLayer::Bg, col, row));
            }
        }
    }
}

#[test]
fn the_rest_of_each_page_is_the_source_page() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    for (key, source, sides) in pages() {
        let (view, from) = (bank.view(&key).unwrap(), bank.view(&source).unwrap());
        let mut differ = [0; 2];
        for col in 0..SCREEN_COLUMNS {
            for row in 0..MAP_ROWS {
                let (ours, theirs) = (cell(&bank, view, col, row), cell(&bank, from, col, row));
                let side = (0..2).find(|&s| {
                    let names = match sides[s] {
                        Some(Who::Bison) => &NAME_COLS[s],
                        Some(Who::EvilRyu) => &EVIL_NAME_COLS[s],
                        None => return false,
                    };
                    in_block(s, col, row) || (names.contains(&col) && NAME_ROWS.contains(&row))
                });
                match side {
                    Some(side) => differ[side] += usize::from(ours != theirs),
                    None => assert_eq!(ours, theirs, "{key}: cell {col},{row} is {source}'s"),
                }
            }
        }
        for side in (0..2).filter(|&s| sides[s].is_some()) {
            assert!(differ[side] >= BLOCK * BLOCK + 8, "{key}: side {side} redrawn ({} cells)", differ[side]);
        }
    }
}

#[test]
fn his_bust_is_the_approved_one_mirrored_on_the_left() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    let gfx = rom.with_background_bank(&bank);
    let bust = sf_video::busts::bust_from_png(bison_vs::BUST).unwrap();
    assert_eq!((bust.width, bust.height), (95, 96));
    for (key, source, sides) in pages() {
        let view = bank.view(&key).unwrap();
        let palette = bank.palette(view.palette).unwrap();
        let source_palette = bank.palette(bank.view(&source).unwrap().palette).unwrap();
        let mut rows = Vec::new();
        for side in 0..2 {
            let mut side_rows = Vec::new();
            for k in 0..BLOCK {
                for r in 0..BLOCK {
                    let c = cell(&bank, view, BLOCK_COL[side] + k, BLOCK_ROW + r);
                    side_rows.push(usize::from(c.colour & 0x0f));
                    if sides[side] != Some(Who::Bison) {
                        continue;
                    }
                    // Held on the right, mirrored on the left.
                    assert_eq!(c.attr & 3, if side == 0 { 1 } else { 0 }, "{key}: flip of {k},{r}");
                    let row = usize::from(c.colour & 0x0f);
                    let tile = decode_sprite_tile(&gfx.gfx1, usize::from(c.code));
                    let k_art = if side == 1 { k } else { BLOCK - 1 - k };
                    for y in 0..16 {
                        for x in 0..16 {
                            let (bx, by) = (k_art * 16 + x, r * 16 + y);
                            let want = if bx < bust.width { bust.argb[by * bust.width + bx] & 0xf0f0f0 } else { 0x101010 };
                            let pen = usize::from(tile[y][x]);
                            let got = u16::from_be_bytes([palette[row * 32 + 2 * pen], palette[row * 32 + 2 * pen + 1]]);
                            let got = u32::from(got >> 8 & 0xf) << 20 | u32::from(got >> 4 & 0xf) << 12 | u32::from(got & 0xf) << 4;
                            assert_eq!(got, want, "{key}: side {side} tile {k},{r} pixel {x},{y}");
                        }
                    }
                }
            }
            side_rows.dedup();
            if sides[side].is_some() {
                assert_eq!(side_rows.len(), 1, "{key}: one colour row for side {side}'s portrait");
                rows.push(side_rows[0]);
            }
        }
        if sides[0].is_some() && sides[1].is_some() {
            assert_eq!(rows[0] == rows[1], sides[0] == sides[1], "{key}: each portrait in its own row, a mirror's in one");
        }
        for other in (0..16).filter(|r| !rows.contains(r)) {
            assert_eq!(palette[other * 32..other * 32 + 32], source_palette[other * 32..other * 32 + 32], "{key}: row {other}");
        }
    }
}

/// The plate's pens on `view` at `cols`, rows 10 and 11, as one 32-pixel
/// high strip.
fn plate(bank: &BackgroundBank, gfx: &Assets, view: LayerView, cols: std::ops::RangeInclusive<usize>) -> Vec<Vec<u8>> {
    let mut out = vec![Vec::new(); 32];
    for col in cols {
        for (i, row) in NAME_ROWS.into_iter().enumerate() {
            let c = cell(bank, view, col, row);
            let tile = decode_sprite_tile(&gfx.gfx1, usize::from(c.code));
            for y in 0..16 {
                for x in 0..16 {
                    let sx = if c.attr & 1 == 0 { x } else { 15 - x };
                    out[i * 16 + y].push(tile[y][sx]);
                }
            }
        }
    }
    out
}

#[test]
fn the_nameplate_is_the_approved_one_on_either_side_in_the_rom_letters() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    let gfx = rom.with_background_bank(&bank);
    let left = bank.view(&vs_key(BISON, "Sagat")).unwrap();
    let right = bank.view(&vs_key("Sagat", BISON)).unwrap();
    let ours = plate(&bank, &gfx, left, 6..=9);
    assert_eq!(ours, plate(&bank, &gfx, right, 14..=17), "the same on either side");
    for (view, cols) in [(left, 6..=9), (right, 14..=17)] {
        for col in cols {
            for row in NAME_ROWS {
                assert_eq!(cell(&bank, view, col, row).attr & 3, 0);
            }
        }
    }
    // The approved file, pixel for pixel, in the ROM name colours.
    let file = bison_vs::plate_tiles(bison_vs::NAMEPLATE).unwrap();
    for (k, tile) in file.iter().enumerate() {
        let (row, col) = (k / 4, k % 4);
        for y in 0..16 {
            assert_eq!(ours[row * 16 + y][col * 16..col * 16 + 16], tile[y], "tile {k} line {y}");
        }
    }
    // Its rails and bands are the ROM name's, and its B is BIRDIE's, its
    // first column included (the shading of the letter's own left edge, not
    // a stray column from a neighbour).
    let birdie = plate(&bank, &gfx, bank.view(&vs_key("Birdie", "Sagat")).unwrap(), 6..=9);
    for y in (0..8).chain(24..32) {
        assert_eq!(ours[y], birdie[y], "line {y}: the rails");
    }
    for y in 8..24 {
        assert_eq!(ours[y][..12], birdie[y][..12], "line {y}: BIRDIE's B");
    }
    // The brackets stay where the ROM has them.
    let stock = bank.view(&vs_key("Sagat", "Ryu")).unwrap();
    for row in NAME_ROWS {
        assert_eq!(cell(&bank, left, 5, row), cell(&bank, stock, 5, row));
        assert_eq!(cell(&bank, right, 18, row), cell(&bank, bank.view(&vs_key("Ryu", "Sagat")).unwrap(), 18, row));
    }
}
