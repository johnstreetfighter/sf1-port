//! The word and the subtitle an edition's title stands behind and under the
//! ROM's STREET FIGHTER logo (ticket #337).
//!
//! 3.0, *Super Street Fighter: Rising*, draws a steel-blue SUPER behind the
//! logo, mostly hidden by it, and a quiet RISING between two thin lines
//! under it. 4.0 and 5.0 will draw their own pair (HYPER and BLOODLINES,
//! ULTRA and FINAL ROUND) the same way, so what differs per edition is one
//! [`Edition`] row: the two pieces' names in the art pack's `title/`
//! folder, the palette their pens index, where each stands from the logo's
//! top row, and where the Main Menu puts the logo and its rows so the stack
//! fits the frame.
//!
//! - The pieces are the project's own art. The logo stays the ROM's: a
//!   piece pixel shows only where no logo pixel is drawn within 1 pixel of
//!   it, diagonals too, so a black gap 1 pixel wide runs round the logo
//!   where it crosses SUPER. The gap is cut from the logo's own drawn
//!   pixels as the screen is drawn; nothing derived from its shape is kept.
//! - Both pieces are drawn before the logo, which is in front of them.
//! - An edition without both pieces in the pack, or with none of its own,
//!   draws as it always did.

use std::collections::BTreeMap;

use sf_video::art::{Pens, TRANSPARENT};
use sf_video::render::{HEIGHT, WIDTH};

use crate::version::edition_name;

/// One edition's title pieces and layout.
#[derive(Debug, PartialEq, Eq)]
struct Edition {
    /// The edition's name, taken from `version::edition_name` for a version of
    /// it so a rename of the edition cannot silently drop its art.
    name: &'static str,
    /// The word behind the logo and the subtitle under it: their names in
    /// the pack's `title/` folder.
    word: &'static str,
    subtitle: &'static str,
    /// What pens 0 to 4 are, as ARGB.
    colours: [u32; 5],
    /// Each piece's top-left: x on the screen, and y from the logo's top row
    /// of cells.
    word_at: (usize, usize),
    subtitle_at: (usize, usize),
    /// On the Main Menu: the logo's top row of cells, and the first
    /// option's top row (the options stay 11 rows apart).
    menu_logo_y: usize,
    menu_first_item_y: usize,
}

/// 3.0: SUPER behind the logo from the row under its top, RISING 5 pixels
/// under SUPER's bottom. On the Main Menu the logo is 4 pixels lower than
/// 2.x's and the six options 12 lower, so the whole stack fits inside the
/// frame with the last option 2 pixels above its bottom border.
const SUPER_RISING: Edition = Edition {
    name: edition_name("3.0.0"),
    word: "super",
    subtitle: "rising",
    colours: [0xff24_2949, 0xff40_5b79, 0xff7c_92a8, 0xffbb_c7d3, 0xffe6_eaee],
    word_at: (75, 1),
    subtitle_at: (75, 106),
    menu_logo_y: 20,
    menu_first_item_y: 144,
};

/// Every edition that has title pieces. 4.0 and 5.0 are added with their
/// art; until then they, and the editions before 3.0, draw what they drew.
const EDITIONS: [&Edition; 1] = [&SUPER_RISING];

/// An edition's title word and subtitle, with where they stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArt {
    edition: &'static Edition,
    word: Pens,
    subtitle: Pens,
}

impl TitleArt {
    /// The pieces of `edition` from the art pack's `title/` folder (by
    /// name). None when the edition has no title pieces, the pack lacks one
    /// of the two, or a piece uses a pen its palette does not have (a pen
    /// past the edition's colours that is not the clear one).
    pub fn from_pack(edition: &str, pieces: &BTreeMap<String, Pens>) -> Option<TitleArt> {
        let edition = EDITIONS.iter().copied().find(|e| e.name == edition)?;
        let take = |name: &str| {
            let pens = pieces.get(name)?;
            let fits = pens.width * pens.height == pens.pens.len()
                && pens.pens.iter().all(|&p| p == TRANSPARENT || (p as usize) < edition.colours.len());
            fits.then(|| pens.clone())
        };
        Some(TitleArt { edition, word: take(edition.word)?, subtitle: take(edition.subtitle)? })
    }

    /// On the Main Menu: the logo's top row of cells.
    pub fn menu_logo_y(&self) -> usize {
        self.edition.menu_logo_y
    }

    /// On the Main Menu: the first option's top row.
    pub fn menu_first_item_y(&self) -> usize {
        self.edition.menu_first_item_y
    }

    /// The two pieces with their top-left on the screen when the logo's top
    /// row of cells is at `logo_y`: (pens, x, y).
    fn placed(&self, logo_y: usize) -> [(&Pens, usize, usize); 2] {
        let e = self.edition;
        [(&self.word, e.word_at.0, logo_y + e.word_at.1), (&self.subtitle, e.subtitle_at.0, logo_y + e.subtitle_at.1)]
    }

    /// The subtitle's band when the logo's top row of cells is at `logo_y`:
    /// its top row and its height.
    pub(super) fn subtitle_band(&self, logo_y: usize) -> (usize, usize) {
        (logo_y + self.edition.subtitle_at.1, self.subtitle.height)
    }

    /// Draw the pieces into `argb` for a logo whose top row of cells is at
    /// `logo_y` and whose drawn pixels are `ink`: a piece pixel is left out
    /// wherever a logo pixel is within 1. Draw the logo after, and it stands
    /// in front. The subtitle is left out when `subtitle` is false (a notice
    /// stands in its place).
    pub(super) fn draw(&self, argb: &mut [u32], logo_y: usize, ink: &[bool], subtitle: bool) {
        for (i, (pens, x0, y0)) in self.placed(logo_y).into_iter().enumerate() {
            if i == 1 && !subtitle {
                continue;
            }
            for y in 0..pens.height {
                for x in 0..pens.width {
                    let pen = pens.pens[y * pens.width + x];
                    let (sx, sy) = (x0 + x, y0 + y);
                    if pen != TRANSPARENT && sx < WIDTH && sy < HEIGHT && !logo_within_one(ink, sx, sy) {
                        argb[sy * WIDTH + sx] = self.edition.colours[pen as usize];
                    }
                }
            }
        }
    }

    /// Whether every pixel `argb` has in the pieces' areas, outside the
    /// logo's `ink`, is black: nothing but the logo is behind them (the
    /// title screen's wall is not).
    pub(super) fn area_is_clear(&self, argb: &[u32], logo_y: usize, ink: &[bool]) -> bool {
        self.placed(logo_y).iter().all(|&(pens, x0, y0)| {
            (y0..(y0 + pens.height).min(HEIGHT)).all(|y| {
                (x0..(x0 + pens.width).min(WIDTH)).all(|x| ink[y * WIDTH + x] || argb[y * WIDTH + x] == 0xff00_0000)
            })
        })
    }
}

/// Whether a logo pixel is drawn at (`x`, `y`) or within 1 of it.
fn logo_within_one(ink: &[bool], x: usize, y: usize) -> bool {
    (y.saturating_sub(1)..=(y + 1).min(HEIGHT - 1))
        .any(|yy| (x.saturating_sub(1)..=(x + 1).min(WIDTH - 1)).any(|xx| ink[yy * WIDTH + xx]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(word: Vec<u8>) -> BTreeMap<String, Pens> {
        BTreeMap::from([
            ("super".to_owned(), Pens { width: word.len(), height: 1, pens: word }),
            ("rising".to_owned(), Pens { width: 1, height: 1, pens: vec![4] }),
        ])
    }

    #[test]
    fn only_the_editions_with_pieces_have_title_art() {
        let p = pieces(vec![0, 1, 15]);
        assert!(TitleArt::from_pack("Super Street Fighter: Rising", &p).is_some());
        assert!(TitleArt::from_pack("Hyper Street Fighter: Bloodlines", &p).is_none());
        assert!(TitleArt::from_pack("Street Fighter: The World Tournament — Anniversary Edition", &p).is_none());
        assert!(TitleArt::from_pack("Super Street Fighter: Rising", &pieces(vec![5])).is_none(), "pen 5 is not in the palette");
    }

    #[test]
    fn a_piece_pixel_gives_way_to_the_logo_within_one_pixel_and_not_beyond() {
        let art = TitleArt::from_pack("Super Street Fighter: Rising", &pieces(vec![1; 6])).unwrap();
        let mut ink = vec![false; WIDTH * HEIGHT];
        // A logo pixel under the word's second pixel (75 + 1, 20 + 1).
        ink[21 * WIDTH + 76] = true;
        let mut argb = vec![0xff00_0000; WIDTH * HEIGHT];
        art.draw(&mut argb, 20, &ink, true);
        let shown: Vec<usize> = (75..81).filter(|&x| argb[21 * WIDTH + x] != 0xff00_0000).collect();
        assert_eq!(shown, [78, 79, 80], "75, 76 and 77 are within 1 of the logo pixel");
    }
}
