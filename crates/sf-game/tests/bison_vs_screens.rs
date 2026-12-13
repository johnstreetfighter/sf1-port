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

/// A side's 96-pixel bust block on `view` as greys, flips applied.
fn block_greys(bank: &BackgroundBank, gfx: &Assets, view: LayerView, side: usize) -> Vec<f64> {
    let palette = bank.palette(view.palette).unwrap();
    let mut out = vec![0.0; 96 * 96];
    for k in 0..BLOCK {
        for r in 0..BLOCK {
            let c = cell(bank, view, BLOCK_COL[side] + k, BLOCK_ROW + r);
            let tile = decode_sprite_tile(&gfx.gfx1, usize::from(c.code));
            let row = usize::from(c.colour & 0x0f);
            for y in 0..16 {
                for x in 0..16 {
                    let sx = if c.attr & 1 == 0 { x } else { 15 - x };
                    let pen = usize::from(tile[y][sx]);
                    let w = u16::from_be_bytes([palette[row * 32 + 2 * pen], palette[row * 32 + 2 * pen + 1]]);
                    let grey = f64::from((w >> 8 & 0xf) * 3 + (w >> 4 & 0xf) * 6 + (w & 0xf));
                    out[(r * 16 + y) * 96 + k * 16 + x] = grey;
                }
            }
        }
    }
    out
}

fn mirrored(g: &[f64]) -> Vec<f64> {
    (0..96 * 96).map(|i| g[i / 96 * 96 + 95 - i % 96]).collect()
}

/// How alike two blocks look: the correlation of their greys at 48 by 48.
fn alike(a: &[f64], b: &[f64]) -> f64 {
    let shrink = |g: &[f64]| -> Vec<f64> {
        let v: Vec<f64> = (0..48 * 48)
            .map(|i| {
                let (x, y) = (i % 48 * 2, i / 48 * 2);
                g[y * 96 + x] + g[y * 96 + x + 1] + g[(y + 1) * 96 + x] + g[(y + 1) * 96 + x + 1]
            })
            .collect();
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        let sd = (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / v.len() as f64).sqrt();
        v.iter().map(|x| (x - mean) / sd).collect()
    };
    shrink(a).iter().zip(shrink(b)).map(|(x, y)| x * y).sum::<f64>() / (48.0 * 48.0)
}

/// A ROM fighter's bust on `side`, from his page against Ryu (Retsu for Ryu).
fn rom_bust(bank: &BackgroundBank, gfx: &Assets, name: &str, side: usize) -> Vec<f64> {
    let other = if name == "Ryu" { "Retsu" } else { "Ryu" };
    let key = if side == 0 { vs_key(name, other) } else { vs_key(other, name) };
    block_greys(bank, gfx, bank.view(&key).unwrap(), side)
}

#[test]
fn each_challengers_bust_faces_the_centre_on_either_side_like_the_rom_busts() {
    let Some(rom) = assets() else { return };
    let (_, bank) = bank(&rom);
    let gfx = rom.with_background_bank(&bank);
    // The ROM busts each was drawn after, as the VS screen shows them on
    // that side, facing the centre: Evil Ryu after Ryu's; Bison after
    // Sagat's, Retsu's and Mike's (#349).
    let refs = |who: Who, side: usize| -> Vec<Vec<f64>> {
        let names: &[&str] = if who == Who::EvilRyu { &["Ryu"] } else { &["Sagat", "Retsu", "Mike"] };
        names.iter().map(|n| rom_bust(&bank, &gfx, n, side)).collect()
    };
    let mut all = pages();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        all.push((vs_key(EVIL_RYU, x), String::new(), [Some(Who::EvilRyu), None]));
        all.push((vs_key(x, EVIL_RYU), String::new(), [None, Some(Who::EvilRyu)]));
    }
    all.push((vs_key(EVIL_RYU, EVIL_RYU), String::new(), [Some(Who::EvilRyu); 2]));
    let mut checked = [0; 2];
    for (key, _, sides) in all {
        let view = bank.view(&key).unwrap_or_else(|| panic!("{key}"));
        for side in 0..2 {
            let Some(who) = sides[side] else { continue };
            let his = block_greys(&bank, &gfx, view, side);
            let rs = refs(who, side);
            let held: f64 = rs.iter().map(|r| alike(&his, r)).sum();
            let turned: f64 = rs.iter().map(|r| alike(&his, &mirrored(r))).sum();
            // Bison against three other men's busts measures 0.859 against
            // 0.805; Evil Ryu against Ryu's, 0.918 against 0.308.
            let margin = if who == Who::EvilRyu { 0.3 } else { 0.03 };
            assert!(held > turned + margin, "{key}: side {side} faces away from the centre ({held:.3} against {turned:.3})");
            checked[side] += 1;
        }
    }
    // Bison: 13 pages a side plus his mirror; Evil Ryu: 12 a side, his
    // mirror, and one against Bison a side.
    assert_eq!(checked, [28, 28]);
}


/// The letters' pens in the names' colour row: the three reds.
const LETTER_PENS: std::ops::RangeInclusive<u8> = 8..=10;

/// The runs of columns holding letter pens in a plate strip, as (first,
/// last) pixel columns.
fn letter_runs(strip: &[Vec<u8>]) -> Vec<(usize, usize)> {
    let lettered: Vec<bool> = (0..strip[0].len()).map(|x| strip.iter().any(|row| LETTER_PENS.contains(&row[x]))).collect();
    let mut runs = Vec::new();
    for (x, &on) in lettered.iter().enumerate() {
        match (on, runs.last_mut()) {
            (true, Some((_, last))) if *last + 1 == x => *last = x,
            (true, _) => runs.push((x, x)),
            _ => {}
        }
    }
    runs
}

#[test]
fn every_built_nameplate_has_each_letter_apart_and_every_rom_one_is_the_roms() {
    let Some(rom) = assets() else { return };
    let (stock, bank) = bank(&rom);
    let (gfx, stock_gfx) = (rom.with_background_bank(&bank), rom.with_background_bank(&stock));
    let mut all = pages();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        all.push((vs_key(EVIL_RYU, x), vs_key("Ryu", x), [Some(Who::EvilRyu), None]));
        all.push((vs_key(x, EVIL_RYU), vs_key(x, "Ryu"), [None, Some(Who::EvilRyu)]));
    }
    all.push((vs_key(EVIL_RYU, EVIL_RYU), vs_key("Ryu", "Ryu"), [Some(Who::EvilRyu); 2]));
    let mut caught = Vec::new();
    let mut plates = 0;
    for (key, source, sides) in &all {
        let view = bank.view(key).unwrap();
        for side in 0..2 {
            let strip = plate(&bank, &gfx, view, EVIL_NAME_COLS[side].clone());
            match sides[side] {
                // The plates built here: one run of letter columns per
                // letter, so no letter's edge holds a pixel of the next.
                Some(who) => {
                    let letters = if who == Who::Bison { "BISON" } else { "EVILRYU" };
                    let runs = letter_runs(&strip);
                    if runs.len() != letters.len() {
                        caught.push(format!("{key} side {side}: {} runs for {letters}: {runs:?}", runs.len()));
                    }
                }
                // A ROM fighter's plate: the ROM's own, pixel for pixel.
                None => {
                    // The fighter on this side, and any ROM page with him on it.
                    let name = TournamentFighter::ALL
                        .map(TournamentFighter::name)
                        .into_iter()
                        .find(|n| if side == 0 { key.starts_with(&vs_key(n, "")) } else { key.ends_with(&format!(":{n}")) })
                        .unwrap_or_else(|| panic!("{key} side {side}"));
                    let rom_view = TournamentFighter::ALL
                        .map(TournamentFighter::name)
                        .into_iter()
                        .find_map(|o| stock.view(&if side == 0 { vs_key(name, o) } else { vs_key(o, name) }))
                        .unwrap_or_else(|| panic!("a ROM page with {name} on side {side}"));
                    let _ = source;
                    let rom_strip = plate(&stock, &stock_gfx, rom_view, EVIL_NAME_COLS[side].clone());
                    if strip != rom_strip {
                        caught.push(format!("{key} side {side}: not the ROM's plate"));
                    }
                }
            }
            plates += 1;
        }
    }
    assert_eq!(plates, 104, "52 screens, both sides");
    // The measure sees a joining mark: the ROM's own KEN plate has one,
    // the red tick between the K's upper arm and the E, so its K and E
    // make one run. It is the ROM's art on every page with Ken, kept as
    // it is.
    let ken = plate(&stock, &stock_gfx, stock.view(&vs_key("Sagat", "Ken")).unwrap(), EVIL_NAME_COLS[1].clone());
    assert_eq!(letter_runs(&ken).len(), 2, "{:?}", letter_runs(&ken));
    assert!(caught.is_empty(), "{}", caught.join("
"));
}
