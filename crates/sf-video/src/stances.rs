//! The fighters' stance poses as the select's tiles show them (BC2a, #349;
//! ADR-0031): every tile is a window onto a stance, centred on the head.
//!
//! The twelve tournament fighters' stances are their ROM stance grids (the
//! `stance` pose of each fighter's recipe, `art/recipes/<fighter>.json`),
//! drawn from the sprite region in their ROM sprite palettes (the 16
//! palettes the boot uploads from `0x1ba68`). A bonus challenger's stance
//! comes from his pens and colours ([`Stance::from_pens`]). Every stance is
//! trimmed to what it draws and, like the busts, faces left.

use crate::art::{Grid, Pens, TRANSPARENT};
use crate::romset::Assets;

/// The ROM's 16 sprite palettes, as the boot's palette upload copies them.
const ROM_SPRITE_PALETTES: usize = 0x1ba68;
/// Rows from the picture's top that [`Stance::head_x`] reads.
const HEAD_ROWS: usize = 18;

/// The twelve's ROM stance grids, in select order
/// ([`crate::busts::FIGHTERS`]), as their recipes name them.
pub const STANCE_GRIDS: [Grid; 12] = [
    grid(0x0063, true, 2, 1),  // Ryu
    grid(0x0863, true, 2, 1),  // Ken
    grid(0x1000, true, 2, 1),  // Retsu
    grid(0x0e00, true, 2, 1),  // Geki
    grid(0x1700, true, 2, 1),  // Joe
    grid(0x1400, false, 6, 2), // Mike
    grid(0x1c00, true, 2, 2),  // Lee
    grid(0x2000, true, 2, 1),  // Gen
    grid(0x2400, true, 3, 1),  // Birdie
    grid(0x2920, true, 2, 1),  // Eagle
    grid(0x3060, true, 2, 1),  // Adon
    grid(0x2c00, true, 3, 1),  // Sagat
];

/// The ROM sprite palette each of the twelve is drawn in, in select order
/// (`TournamentFighter::sprite_palette`).
pub const STANCE_PALETTES: [u8; 12] = [0, 1, 3, 2, 5, 7, 6, 8, 9, 10, 11, 12];

const fn grid(code: u16, large: bool, rows: u8, cols: u8) -> Grid {
    Grid { code, large, rows, cols }
}

/// A stance picture: `0xAARRGGBB`, row-major, alpha 0 where nothing is
/// drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stance {
    pub argb: Vec<u32>,
    pub width: usize,
    pub height: usize,
}

impl Stance {
    /// `pens` in `colours` (pen 15 transparent), trimmed to what they draw,
    /// facing as the pens do. `None` when they draw nothing or one colour.
    pub fn from_pens(pens: &Pens, colours: &[u32; 16]) -> Option<Stance> {
        let opaque = |x: usize, y: usize| pens.at(x, y) != TRANSPARENT;
        let x0 = (0..pens.width).find(|&x| (0..pens.height).any(|y| opaque(x, y)))?;
        let x1 = (0..pens.width).rev().find(|&x| (0..pens.height).any(|y| opaque(x, y)))?;
        let y0 = (0..pens.height).find(|&y| (0..pens.width).any(|x| opaque(x, y)))?;
        let y1 = (0..pens.height).rev().find(|&y| (0..pens.width).any(|x| opaque(x, y)))?;
        let (width, height) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut argb = Vec::with_capacity(width * height);
        let mut seen = std::collections::BTreeSet::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                argb.push(if opaque(x, y) {
                    let colour = colours[pens.at(x, y) as usize] | 0xff00_0000;
                    seen.insert(colour);
                    colour
                } else {
                    0
                });
            }
        }
        (seen.len() >= 2).then_some(Stance { argb, width, height })
    }

    /// The picture flipped left to right.
    pub fn mirrored(&self) -> Stance {
        let mut argb = Vec::with_capacity(self.argb.len());
        for row in self.argb.chunks(self.width) {
            argb.extend(row.iter().rev());
        }
        Stance { argb, width: self.width, height: self.height }
    }

    /// The x of the head's middle: the mean x of what the top rows draw.
    pub fn head_x(&self) -> usize {
        let (mut sum, mut n) = (0, 0);
        for y in 0..self.height.min(HEAD_ROWS) {
            for x in 0..self.width {
                if self.argb[y * self.width + x] >> 24 != 0 {
                    sum += x;
                    n += 1;
                }
            }
        }
        if n == 0 {
            self.width / 2
        } else {
            sum / n
        }
    }
}

/// The 16 colours of ROM sprite palette `palette` (pen 15 included).
pub fn rom_sprite_colours(assets: &Assets, palette: u8) -> [u32; 16] {
    let at = ROM_SPRITE_PALETTES + palette as usize * 32;
    std::array::from_fn(|pen| {
        let word = assets
            .maincpu
            .get(at + 2 * pen..at + 2 * pen + 2)
            .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
        crate::palette::xrgb444(word)
    })
}

/// Fighter `i`'s (select order) stance pens from the sprite region, facing
/// right as the ROM draws P1.
pub fn stance_pens(assets: &Assets, i: usize) -> Pens {
    Pens::from_grid(&assets.gfx3, &STANCE_GRIDS[i])
}

/// The twelve's stances in select order, facing left. A stance whose
/// tiles draw nothing or one colour (a damaged sprite region) is `None`.
pub fn decode_select_stances(assets: &Assets) -> [Option<Stance>; 12] {
    std::array::from_fn(|i| {
        let colours = rom_sprite_colours(assets, STANCE_PALETTES[i]);
        Stance::from_pens(&stance_pens(assets, i), &colours).map(|s| s.mirrored())
    })
}
