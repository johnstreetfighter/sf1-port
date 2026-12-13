//! M. Bison's VS screens (BC4a, #344): against each of the twelve and Evil
//! Ryu, on either side, and his mirror match, from his approved bust and
//! nameplate in the art pack.

use sf_engine::roster::{BonusChallenger, TournamentFighter};
use sf_video::background_bank::BackgroundBank;
use sf_video::busts::{bust_from_png, BLOCK_TILES};
use sf_video::romset::Assets;
use sf_video::vs_screens::vs_key;

use crate::evil_ryu_vs::{build_screens, evil_ryu_portrait, Portrait, NAME_COL};

/// His approved VS bust (95 by 96, facing left) and nameplate (four name
/// tiles by two, in the ROM name's colours).
pub(crate) const BUST: &[u8] = include_bytes!("../../../assets/sf1-port-art/bison/vs-bust.png");
pub(crate) const NAMEPLATE: &[u8] = include_bytes!("../../../assets/sf1-port-art/bison/vs-nameplate.png");

/// The VS backdrop every bust's pen 15 shows.
const BACKDROP: u16 = 0x111;
/// The ROM names' colour row's pens (row 2 of every VS palette): the
/// nameplate's six colours are among them.
const NAME_PENS: [u16; 16] =
    [0x000, 0x731, 0x953, 0xb74, 0xd96, 0xea7, 0xfc9, 0xdca, 0x600, 0x800, 0xb00, 0x444, 0x666, 0x888, 0xaaa, 0x111];

fn xrgb444(argb: u32) -> u16 {
    let nibble = |shift: u32| ((argb >> shift) & 0xf0) as u16 >> 4;
    nibble(16) << 8 | nibble(8) << 4 | nibble(0)
}

/// His portrait: the bust padded to the 96-pixel block with backdrop at
/// its back (the right edge, as it faces left), its colours as pens 0 to
/// 14 in the order they first appear, and the plate in the names' pens.
pub(crate) fn portrait() -> Result<Portrait, String> {
    let bust = bust_from_png(BUST)?;
    let side = BLOCK_TILES * 16;
    if bust.width > side || bust.height != side {
        return Err(format!("his VS bust is {}x{}, not {side} high and at most {side} wide", bust.width, bust.height));
    }
    let mut colours = [BACKDROP; 16];
    let mut count = 0;
    let mut pens = vec![15u8; side * side];
    for y in 0..side {
        for x in 0..bust.width {
            let colour = xrgb444(bust.argb[y * bust.width + x]);
            if bust.argb[y * bust.width + x] == 0xff11_1111 {
                continue;
            }
            let pen = match colours[..count].iter().position(|&c| c == colour) {
                Some(pen) => pen,
                None if count < 15 => {
                    colours[count] = colour;
                    count += 1;
                    count - 1
                }
                None => return Err("his VS bust has more than 15 colours".to_owned()),
            };
            pens[y * side + x] = pen as u8;
        }
    }
    Ok(Portrait {
        bust: pens,
        colours,
        faces_right: false,
        plate: plate_tiles(NAMEPLATE)?,
        plate_col: NAME_COL,
        moves_bracket: false,
    })
}

/// A nameplate PNG's tiles in the names' pens, top row then bottom.
pub(crate) fn plate_tiles(png: &[u8]) -> Result<Vec<[[u8; 16]; 16]>, String> {
    let plate = bust_from_png(png)?;
    if plate.width % 16 != 0 || plate.height != 32 {
        return Err(format!("the nameplate is {}x{}, not whole tiles two high", plate.width, plate.height));
    }
    let pen = |x: usize, y: usize| -> Result<u8, String> {
        let colour = xrgb444(plate.argb[y * plate.width + x]);
        NAME_PENS.iter().position(|&c| c == colour).map(|p| p as u8).ok_or(format!("{colour:#05x} at {x},{y} is not a name colour"))
    };
    let mut tiles = Vec::new();
    for row in 0..2 {
        for col in 0..plate.width / 16 {
            let mut tile = [[0u8; 16]; 16];
            for (y, line) in tile.iter_mut().enumerate() {
                for (x, p) in line.iter_mut().enumerate() {
                    *p = pen(col * 16 + x, row * 16 + y)?;
                }
            }
            tiles.push(tile);
        }
    }
    Ok(tiles)
}

/// His screens for Local Versus and Training: against each of the twelve
/// on either side (Sagat's screen for the pair, with Sagat's bust and name
/// redrawn as his), against Evil Ryu either way (Ryu's screen against
/// Sagat, both sides redrawn), and his mirror match (Sagat's). Needs the
/// ROM pairs' screens in the bank. Returns the screens built; on an error
/// the bank is as it was.
pub(crate) fn add_vs_screens(rom: &Assets, bank: &mut BackgroundBank) -> Result<usize, String> {
    let (bison, evil_ryu) = (BonusChallenger::Bison.name(), BonusChallenger::EvilRyu.name());
    let portraits = [portrait()?, evil_ryu_portrait(rom, bank)?];
    let (his, evil) = (Some(0), Some(1));
    let mut screens = Vec::new();
    for x in TournamentFighter::ALL.map(TournamentFighter::name) {
        screens.push((vs_key(bison, x), vs_key("Sagat", x), [his, None]));
        screens.push((vs_key(x, bison), vs_key(x, "Sagat"), [None, his]));
    }
    screens.push((vs_key(bison, evil_ryu), vs_key("Sagat", "Ryu"), [his, evil]));
    screens.push((vs_key(evil_ryu, bison), vs_key("Ryu", "Sagat"), [evil, his]));
    screens.push((vs_key(bison, bison), vs_key("Sagat", "Sagat"), [his, his]));
    build_screens(bank, &portraits, &screens)
}
