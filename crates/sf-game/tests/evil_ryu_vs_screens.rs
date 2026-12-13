//! Ticket #339: Evil Ryu's VS screens in the shared background bank, for
//! Local Versus and Training.
//!
//! - Every one of the twelve has a page against Evil Ryu on either side,
//!   and Evil Ryu has a mirror page: 25 views, on pages opened after the
//!   ROM pairs', which stay as they were.
//! - Each page is Ryu's page for the same pair (Ken's own mirror page for
//!   Evil Ryu against Ken, as the ROM has no built Ryu vs Ken), with Ryu's
//!   bust block drawn as Evil Ryu's approved portrait (BC8, #34) and Ryu's
//!   nameplate as EVIL RYU. On the right the portrait is mirrored as the
//!   ROM mirrors a bust: x-flipped cells, columns reversed.
//! - Every other cell, and every palette row but the portrait's, is the
//!   source page's.
//!
//! Local ROMs only; each test skips without them.

#![allow(dead_code)]

#[path = "../src/evil_ryu_art.rs"]
mod evil_ryu_art;
#[path = "../src/evil_ryu_vs.rs"]
mod evil_ryu_vs;
#[path = "../src/evil_ryu_vs_name.rs"]
mod evil_ryu_vs_name;
#[path = "../src/kage_frames.rs"]
mod kage_frames;

use std::path::Path;

use sf_engine::config::EvilRyuPlaytest;
use sf_engine::roster::{BonusChallenger, TournamentFighter};
use sf_video::background_bank::{BackgroundBank, Cell, LayerView, MapLayer, MAP_ROWS};
use sf_video::decode::decode_sprite_tile;
use sf_video::render::VISAREA_X;
use sf_video::romset::{load_assets, Assets};
use sf_video::vs_screens::{vs_key, SCREEN_COLUMNS};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const EVIL_RYU: &str = BonusChallenger::EvilRyu.name();

const BLOCK_ROW: usize = 3;
const BLOCK: usize = 6;
const BLOCK_COL: [usize; 2] = [4, 14];
const NAME_ROWS: [usize; 2] = [10, 11];
/// The nameplate columns a side's EVIL RYU may change: the five name tiles
/// and the bracket moved out one column.
const NAME_COLS: [std::ops::RangeInclusive<usize>; 2] = [4..=9, 14..=19];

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

fn in_name(side: usize, col: usize, row: usize) -> bool {
    NAME_COLS[side].contains(&col) && NAME_ROWS.contains(&row)
}

/// The bank with the ROM pairs' screens, then Evil Ryu's.
fn bank(rom: &Assets) -> (BackgroundBank, BackgroundBank) {
    let mut stock = BackgroundBank::new();
    assert_eq!(stock.add_vs_screens(rom), Ok(143));
    let mut bank = stock.clone();
    assert_eq!(evil_ryu_vs::add_vs_screens(rom, &mut bank), Ok(25));
    (stock, bank)
}

/// Every Evil Ryu page, its source page, and the sides Evil Ryu stands on.
fn pages() -> Vec<(String, String, Vec<usize>)> {
    let mut out = Vec::new();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        let source = if x == "Ken" { vs_key("Ken", "Ken") } else { vs_key("Ryu", x) };
        out.push((vs_key(EVIL_RYU, x), source, vec![0]));
        out.push((vs_key(x, EVIL_RYU), vs_key(x, "Ryu"), vec![1]));
    }
    out.push((vs_key(EVIL_RYU, EVIL_RYU), vs_key("Ryu", "Ryu"), vec![0, 1]));
    out
}

#[test]
fn every_pair_with_evil_ryu_has_a_page_on_either_side() {
    let Some(rom) = assets() else { return };
    let (stock, bank) = bank(&rom);
    for (key, _, _) in pages() {
        assert!(bank.view(&key).is_some(), "{key}");
        assert!(stock.view(&key).is_none(), "{key} is new");
    }
    assert_eq!(pages().len(), 25);
    assert_eq!(bank.pages(), stock.pages() + 1, "the 25 screens share one new page");
    // The ROM pairs' views and pages are untouched.
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        for y in TournamentFighter::ALL.map(TournamentFighter::name) {
            assert_eq!(bank.view(&vs_key(x, y)), stock.view(&vs_key(x, y)), "{x} vs {y}");
        }
    }
    for page in 1..=stock.pages() as u8 {
        for col in 0..sf_video::background_bank::PAGE_COLS {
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
                match sides.iter().find(|&&s| in_block(s, col, row) || in_name(s, col, row)) {
                    Some(&side) => differ[side] += usize::from(ours != theirs),
                    None => assert_eq!(ours, theirs, "{key}: cell {col},{row} is {source}'s"),
                }
            }
        }
        for &side in &sides {
            assert!(differ[side] >= BLOCK * BLOCK + 10, "{key}: side {side} redrawn ({} cells)", differ[side]);
        }
    }
}

#[test]
fn the_bust_is_the_approved_portrait_mirrored_on_the_right() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    let gfx = rom.with_background_bank(&bank);
    let profile = EvilRyuPlaytest::UltraSf2;
    let pens = evil_ryu_art::bust_pens(profile);
    let colours = evil_ryu_art::bust_colours(profile);
    for (key, source, sides) in pages() {
        let view = bank.view(&key).unwrap();
        let palette = bank.palette(view.palette).unwrap();
        let source_palette = bank.palette(bank.view(&source).unwrap().palette).unwrap();
        let mut bust_rows = Vec::new();
        for &side in &sides {
            for k in 0..BLOCK {
                for r in 0..BLOCK {
                    let c = cell(&bank, view, BLOCK_COL[side] + k, BLOCK_ROW + r);
                    assert_eq!(c.attr & 3, if side == 0 { 0 } else { 1 }, "{key}: flip of {k},{r}");
                    let tile = decode_sprite_tile(&gfx.gfx1, usize::from(c.code));
                    // The tile the portrait shows at this block column.
                    let k_art = if side == 0 { k } else { BLOCK - 1 - k };
                    for y in 0..16 {
                        for x in 0..16 {
                            let want = pens[(r * 16 + y) * BLOCK * 16 + k_art * 16 + x];
                            assert_eq!(tile[y][x], want, "{key}: side {side} tile {k},{r} pixel {x},{y}");
                        }
                    }
                    bust_rows.push(usize::from(c.colour & 0x0f));
                }
            }
        }
        bust_rows.dedup();
        assert_eq!(bust_rows.len(), 1, "{key}: one colour row for the portrait");
        let row = bust_rows[0];
        for (pen, word) in colours.iter().enumerate() {
            assert_eq!(&palette[row * 32 + 2 * pen..row * 32 + 2 * pen + 2], &word.to_be_bytes(), "{key}: pen {pen}");
        }
        for other in (0..16).filter(|&r| r != row) {
            assert_eq!(palette[other * 32..other * 32 + 32], source_palette[other * 32..other * 32 + 32], "{key}: row {other}");
        }
    }
}

#[test]
fn the_nameplate_reads_evil_ryu_on_either_side() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    let gfx = rom.with_background_bank(&bank);
    let plate = |view: LayerView, cols: std::ops::RangeInclusive<usize>| -> Vec<[[u8; 16]; 16]> {
        cols.flat_map(|col| NAME_ROWS.map(|row| decode_sprite_tile(&gfx.gfx1, usize::from(cell(&bank, view, col, row).code))))
            .collect()
    };
    let left = bank.view(&vs_key(EVIL_RYU, "Sagat")).unwrap();
    let right = bank.view(&vs_key("Sagat", EVIL_RYU)).unwrap();
    // Five name tiles, the same pixels on either side, unflipped.
    assert_eq!(plate(left, 5..=9), plate(right, 14..=18));
    for (view, cols) in [(left, 5..=9), (right, 14..=18)] {
        for col in cols {
            for row in NAME_ROWS {
                assert_eq!(cell(&bank, view, col, row).attr & 3, 0);
            }
        }
    }
    // The playtest's own EVIL RYU plate is the same lettering.
    let mut playtest = BackgroundBank::new();
    playtest.add_vs_screens(&rom).unwrap();
    evil_ryu_vs::install(&rom, &mut playtest, EvilRyuPlaytest::UltraSf2).unwrap();
    let spike = playtest.view(&vs_key(EVIL_RYU, "Sagat")).unwrap();
    let spike_gfx = rom.with_background_bank(&playtest);
    let spike_plate: Vec<_> = (5..=9)
        .flat_map(|col| NAME_ROWS.map(|row| {
            let c = playtest.cell(spike.page, MapLayer::Bg, first_column(spike) + col, row);
            decode_sprite_tile(&spike_gfx.gfx1, usize::from(c.code))
        }))
        .collect();
    assert_eq!(plate(left, 5..=9), spike_plate);
    // The brackets moved out one column.
    let stock = bank.view(&vs_key("Ryu", "Sagat")).unwrap();
    for row in NAME_ROWS {
        assert_eq!(cell(&bank, left, 4, row), cell(&bank, stock, 5, row));
        assert_eq!(cell(&bank, right, 19, row), cell(&bank, bank.view(&vs_key("Sagat", "Ryu")).unwrap(), 18, row));
    }
}
