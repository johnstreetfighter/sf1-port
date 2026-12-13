//! Evil Ryu's VS screens: the private matchup's, assembled from the native
//! Ryu–Sagat view, and the released roster's against each of the twelve
//! (#339), built from Ryu's.

use sf_engine::config::EvilRyuPlaytest;
use sf_engine::roster::{BonusChallenger, TournamentFighter};
use sf_video::background_bank::{BackgroundBank, Cell, LayerView, MapLayer, MAP_ROWS, PAGE_COLS};
use sf_video::busts::BLOCK_TILES;
use sf_video::render::VISAREA_X;
use sf_video::romset::Assets;
use sf_video::vs_screens::{vs_key, SCREENS_PER_PAGE, SCREEN_COLUMNS};

pub(crate) fn install(rom: &Assets, bank: &mut BackgroundBank, profile: EvilRyuPlaytest) -> Result<(), String> {
    let stock = bank.view(&vs_key("Ryu", "Sagat")).ok_or("the bank has no Ryu vs Sagat view")?;
    let page = bank.add_page();
    let first = (usize::from(stock.scroll) + VISAREA_X) / 16;
    for col in first..first + SCREEN_COLUMNS {
        for row in 0..MAP_ROWS {
            let cell = bank.cell(stock.page, MapLayer::Bg, col, row);
            bank.set_cell(page, MapLayer::Bg, col, row, cell);
        }
    }

    let view = crate::evil_ryu_art::apply_vs_bust(bank, LayerView { page, ..stock }, profile);
    if profile.is_kage() {
        crate::evil_ryu_vs_name::apply_kage_vs_name(rom, bank, view);
    } else {
        crate::evil_ryu_vs_name::apply_vs_name(rom, bank, view);
    }
    bank.set_view(&vs_key(profile.display_name(), "Sagat"), view);
    Ok(())
}

/// Every Evil Ryu profile shares one portrait (BC8, #34) and its colours.
const PORTRAIT: EvilRyuPlaytest = EvilRyuPlaytest::UltraSf2;

/// The VS screen layout (`sf_video::vs_screens`): the bust blocks' top row
/// and first columns by side, the nameplate rows, and each side's first
/// name column for the five-tile EVIL RYU plate and its bracket column.
const BLOCK_ROW: usize = 3;
const BLOCK_COL: [usize; 2] = [4, 14];
const NAME_ROWS: [usize; 2] = [10, 11];
const PLATE_COL: [usize; 2] = [5, 14];
/// The ROM name's first column by side.
const NAME_COL: [usize; 2] = [6, 14];
const PLATE_TILES: usize = 5;
/// The bracket's ROM column by side, and where it moves for the wider plate.
const BRACKET_FROM: [usize; 2] = [5, 18];
const BRACKET_TO: [usize; 2] = [4, 19];
/// Where a page's built screens start, as `add_vs_screens` places them.
const FIRST_COLUMN: usize = PAGE_COLS - SCREENS_PER_PAGE * SCREEN_COLUMNS;

/// Evil Ryu's screens for Local Versus and Training (#339): against each
/// of the twelve on either side, and his mirror match, kept as the views
/// [`vs_key`] names with his roster name. Each is Ryu's screen for the pair
/// with Ryu's bust block drawn as Evil Ryu's portrait and his nameplate as
/// EVIL RYU; on the right the portrait is mirrored as the ROM mirrors a
/// bust, with the x-flip bit and its columns reversed. The ROM has no built
/// Ryu vs Ken screen, so Evil Ryu against Ken is drawn over Ken's own
/// mirror screen. The screens share one page opened after the bank's
/// others; the portrait's 36 tiles and the plate's 10 are added once.
///
/// Needs the ROM pairs' screens (`BackgroundBank::add_vs_screens`) in the
/// bank. Returns the screens built; on an error the bank is as it was.
pub(crate) fn add_vs_screens(rom: &Assets, bank: &mut BackgroundBank) -> Result<usize, String> {
    let evil_ryu = BonusChallenger::EvilRyu.name();
    // (key, source page, Evil Ryu on the left, on the right)
    let mut screens = Vec::new();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        let source = if x == "Ken" { vs_key("Ken", "Ken") } else { vs_key("Ryu", x) };
        screens.push((vs_key(evil_ryu, x), source, [true, false]));
        screens.push((vs_key(x, evil_ryu), vs_key(x, "Ryu"), [false, true]));
    }
    screens.push((vs_key(evil_ryu, evil_ryu), vs_key("Ryu", "Ryu"), [true, true]));
    let sources = screens
        .iter()
        .map(|(_, source, _)| {
            let view = bank.view(source).ok_or(format!("the bank has no {source} view"))?;
            let palette = bank.palette(view.palette).ok_or(format!("the {source} view has no palette"))?.to_vec();
            Ok((view, palette))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let plate = crate::evil_ryu_vs_name::evil_ryu_plate(rom, bank)?;

    // Each screen's cells and palette, with the portrait in a colour row
    // nothing it keeps draws with.
    let bust = crate::evil_ryu_art::bust_pens(PORTRAIT);
    let colours = crate::evil_ryu_art::bust_colours(PORTRAIT);
    let redrawn = |sides: [bool; 2], col: usize, row: usize| {
        (0..2).any(|side| {
            sides[side]
                && (BLOCK_COL[side]..BLOCK_COL[side] + BLOCK_TILES).contains(&col)
                && (BLOCK_ROW..BLOCK_ROW + BLOCK_TILES).contains(&row)
        })
    };
    let mut built = Vec::with_capacity(screens.len());
    for ((_, source, sides), (view, palette)) in screens.iter().zip(&sources) {
        let first = (usize::from(view.scroll) + VISAREA_X) / 16;
        let cells: Vec<[Cell; MAP_ROWS]> = (0..SCREEN_COLUMNS)
            .map(|c| std::array::from_fn(|r| bank.cell(view.page, MapLayer::Bg, first + c, r)))
            .collect();
        let mut used = [false; 16];
        for (c, column) in cells.iter().enumerate() {
            for (r, cell) in column.iter().enumerate() {
                if !redrawn(*sides, c, r) {
                    used[usize::from(cell.colour & 0x0f)] = true;
                }
            }
        }
        let bust_row = (1u8..16)
            .find(|&row| !used[usize::from(row)])
            .ok_or(format!("{source} leaves no colour row for Evil Ryu's portrait"))?;
        let mut palette = palette.clone();
        for (pen, word) in colours.iter().enumerate() {
            let at = usize::from(bust_row) * 32 + pen * 2;
            palette[at..at + 2].copy_from_slice(&word.to_be_bytes());
        }
        built.push((cells, palette, bust_row));
    }

    // Nothing below fails: the bank changes from here.
    let bust_codes: Vec<Vec<u16>> = (0..BLOCK_TILES)
        .map(|tile_col| {
            (0..BLOCK_TILES)
                .map(|tile_row| {
                    let pens = std::array::from_fn(|y| {
                        std::array::from_fn(|x| bust[(tile_row * 16 + y) * BLOCK_TILES * 16 + tile_col * 16 + x])
                    });
                    bank.add_tile(MapLayer::Bg, &pens)
                })
                .collect()
        })
        .collect();
    let plate_codes =
        crate::evil_ryu_vs_name::plate_tiles(&plate).map(|tile| bank.add_tile(MapLayer::Bg, &tile));

    let mut page = 0;
    for (k, ((key, _, sides), (mut cells, palette, bust_row))) in screens.iter().zip(built).enumerate() {
        for side in (0..2).filter(|&side| sides[side]) {
            for k in 0..BLOCK_TILES {
                // On the right the portrait's columns run backwards, each
                // tile x-flipped.
                let (tile_col, flip) = if side == 0 { (k, 0) } else { (BLOCK_TILES - 1 - k, 1) };
                for tile_row in 0..BLOCK_TILES {
                    let cell = &mut cells[BLOCK_COL[side] + k][BLOCK_ROW + tile_row];
                    cell.code = bust_codes[tile_col][tile_row];
                    cell.attr = cell.attr & !3 | flip;
                    cell.colour = cell.colour & 0xf0 | bust_row;
                }
            }
            // The plate keeps the ROM name's colour row.
            let colour = cells[NAME_COL[side]][NAME_ROWS[0]].colour;
            for (i, row) in NAME_ROWS.into_iter().enumerate() {
                cells[BRACKET_TO[side]][row] = cells[BRACKET_FROM[side]][row];
                for col in 0..PLATE_TILES {
                    let code = plate_codes[i * PLATE_TILES + col];
                    cells[PLATE_COL[side] + col][row] = Cell { code, colour, attr: 0 };
                }
            }
        }

        let slot = k % SCREENS_PER_PAGE;
        if slot == 0 {
            page = bank.add_page();
        }
        let first = FIRST_COLUMN + slot * SCREEN_COLUMNS;
        for (c, column) in cells.iter().enumerate() {
            for (r, &cell) in column.iter().enumerate() {
                bank.set_cell(page, MapLayer::Bg, first + c, r, cell);
            }
        }
        let palette = bank.add_palette(&palette);
        let scroll = (first * 16 - VISAREA_X) as u16;
        bank.set_view(key, LayerView { page, scroll, palette });
    }
    Ok(screens.len())
}
