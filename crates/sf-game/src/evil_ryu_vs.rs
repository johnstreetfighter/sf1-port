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
pub(crate) const NAME_COL: [usize; 2] = [6, 14];
/// The bracket's ROM column by side, and where it moves for the wider plate.
const BRACKET_FROM: [usize; 2] = [5, 18];
const BRACKET_TO: [usize; 2] = [4, 19];
/// Where a page's built screens start, as `add_vs_screens` places them.
const FIRST_COLUMN: usize = PAGE_COLS - SCREENS_PER_PAGE * SCREEN_COLUMNS;

/// A bonus challenger's VS portrait and nameplate, as the screens built by
/// [`build_screens`] draw them.
pub(crate) struct Portrait {
    /// The bust block's 96 by 96 pens, row-major; pen 15 the backdrop.
    pub bust: Vec<u8>,
    /// Each pen's xRGB444 colour, pen 15 the VS backdrop (`0x111`).
    pub colours: [u16; 16],
    /// Whether the bust faces right as held (Evil Ryu's): drawn as held on
    /// the left and mirrored on the right, as the ROM mirrors a bust; a
    /// bust facing left (M. Bison's) the other way round.
    pub faces_right: bool,
    /// The nameplate's tiles, top row then bottom, left to right.
    pub plate: Vec<[[u8; 16]; 16]>,
    /// The plate's first column by side.
    pub plate_col: [usize; 2],
    /// Whether the ROM bracket moves out one column for a plate wider than
    /// the ROM name ([`BRACKET_FROM`] to [`BRACKET_TO`]).
    pub moves_bracket: bool,
}

/// Evil Ryu's portrait and EVIL RYU plate.
pub(crate) fn evil_ryu_portrait(rom: &Assets, bank: &BackgroundBank) -> Result<Portrait, String> {
    let plate = crate::evil_ryu_vs_name::evil_ryu_plate(rom, bank)?;
    Ok(Portrait {
        bust: crate::evil_ryu_art::bust_pens(PORTRAIT),
        colours: crate::evil_ryu_art::bust_colours(PORTRAIT),
        faces_right: true,
        plate: crate::evil_ryu_vs_name::plate_tiles(&plate).to_vec(),
        plate_col: PLATE_COL,
        moves_bracket: true,
    })
}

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
    let portraits = [evil_ryu_portrait(rom, bank)?];
    let his = Some(0);
    let mut screens = Vec::new();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        let source = if x == "Ken" { vs_key("Ken", "Ken") } else { vs_key("Ryu", x) };
        screens.push((vs_key(evil_ryu, x), source, [his, None]));
        screens.push((vs_key(x, evil_ryu), vs_key(x, "Ryu"), [None, his]));
    }
    screens.push((vs_key(evil_ryu, evil_ryu), vs_key("Ryu", "Ryu"), [his, his]));
    build_screens(bank, &portraits, &screens)
}

/// Build `screens`, each `(key, source, the index in `portraits` of each
/// side's portrait)`: the source
/// view's cells and palette, each side with a portrait redrawn with his
/// bust in a colour row nothing else on the screen draws with, and his
/// nameplate in the ROM name's colour row. The screens fill pages opened
/// after the bank's others, [`SCREENS_PER_PAGE`] to a page; each
/// portrait's tiles are added once. Returns the screens built; on an error
/// the bank is as it was.
pub(crate) fn build_screens(
    bank: &mut BackgroundBank,
    portraits: &[Portrait],
    screens: &[(String, String, [Option<usize>; 2])],
) -> Result<usize, String> {
    let sources = screens
        .iter()
        .map(|(_, source, _)| {
            let view = bank.view(source).ok_or(format!("the bank has no {source} view"))?;
            let palette = bank.palette(view.palette).ok_or(format!("the {source} view has no palette"))?.to_vec();
            Ok((view, palette))
        })
        .collect::<Result<Vec<_>, String>>()?;

    // Each screen's cells and palette, with each portrait in a colour row
    // nothing it keeps draws with.
    let redrawn = |sides: [Option<usize>; 2], col: usize, row: usize| {
        (0..2).any(|side| {
            sides[side].is_some()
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
        let mut free = (1u8..16).filter(|&row| !used[usize::from(row)]);
        let mut palette = palette.clone();
        let mut bust_rows = [0u8; 2];
        for side in 0..2 {
            let Some(portrait) = sides[side].map(|k| &portraits[k]) else { continue };
            // A mirror match draws both busts in one row.
            if side == 1 && sides[0] == sides[1] {
                bust_rows[1] = bust_rows[0];
                continue;
            }
            let row = free.next().ok_or(format!("{source} leaves no colour row for a portrait"))?;
            for (pen, word) in portrait.colours.iter().enumerate() {
                let at = usize::from(row) * 32 + pen * 2;
                palette[at..at + 2].copy_from_slice(&word.to_be_bytes());
            }
            bust_rows[side] = row;
        }
        built.push((cells, palette, bust_rows));
    }

    // Nothing below fails: the bank changes from here. Each portrait's
    // tiles: its bust's, by column then row, and its plate's.
    let codes: Vec<(Vec<Vec<u16>>, Vec<u16>)> = portraits
        .iter()
        .map(|portrait| {
            let bust_codes = (0..BLOCK_TILES)
                .map(|tile_col| {
                    (0..BLOCK_TILES)
                        .map(|tile_row| {
                            let pens = std::array::from_fn(|y| {
                                std::array::from_fn(|x| portrait.bust[(tile_row * 16 + y) * BLOCK_TILES * 16 + tile_col * 16 + x])
                            });
                            bank.add_tile(MapLayer::Bg, &pens)
                        })
                        .collect()
                })
                .collect();
            let plate_codes = portrait.plate.iter().map(|tile| bank.add_tile(MapLayer::Bg, tile)).collect();
            (bust_codes, plate_codes)
        })
        .collect();

    let mut page = 0;
    for (k, ((key, _, sides), (mut cells, palette, bust_rows))) in screens.iter().zip(built).enumerate() {
        for side in 0..2 {
            let Some(index) = sides[side] else { continue };
            let (portrait, (bust_codes, plate_codes)) = (&portraits[index], &codes[index]);
            // As held on the side it faces in from; mirrored on the other,
            // its columns backwards, each tile x-flipped.
            let held = portrait.faces_right == (side == 0);
            for k in 0..BLOCK_TILES {
                let (tile_col, flip) = if held { (k, 0) } else { (BLOCK_TILES - 1 - k, 1) };
                for tile_row in 0..BLOCK_TILES {
                    let cell = &mut cells[BLOCK_COL[side] + k][BLOCK_ROW + tile_row];
                    cell.code = bust_codes[tile_col][tile_row];
                    cell.attr = cell.attr & !3 | flip;
                    cell.colour = cell.colour & 0xf0 | bust_rows[side];
                }
            }
            // The plate keeps the ROM name's colour row.
            let colour = cells[NAME_COL[side]][NAME_ROWS[0]].colour;
            let width = plate_codes.len() / NAME_ROWS.len();
            for (i, row) in NAME_ROWS.into_iter().enumerate() {
                if portrait.moves_bracket {
                    cells[BRACKET_TO[side]][row] = cells[BRACKET_FROM[side]][row];
                }
                for col in 0..width {
                    let code = plate_codes[i * width + col];
                    cells[portrait.plate_col[side] + col][row] = Cell { code, colour, attr: 0 };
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
