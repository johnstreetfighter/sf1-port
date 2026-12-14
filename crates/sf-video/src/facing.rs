//! Facing fix-ups (#353): one-sided details a fighter's drawings put on the
//! wrong side in one facing, corrected for that facing only.
//!
//! Fighters are drawn once and flipped for the other facing, so a detail
//! on one side of the body (Sagat's eyepatch) changes sides when he turns.
//! A fighter's facing file (`art/facing/<fighter>.json`) lists, for each of
//! his drawings that shows the detail, the facing it is wrong in and how
//! to correct it there. The corrected drawing's changed tiles go in the
//! sprite bank, and the bank swaps them in for that facing only
//! ([`crate::sprite_bank::SpriteSwaps`]). Nothing else changes: the other
//! facing, other fighters, and game state.
//!
//! A correction is pixel work on the drawing as stored (facing right):
//! - **copies**, each a rectangle of the stored drawing put somewhere else,
//!   mirrored or not (an eye box moved to where the patch was);
//! - then a **composite**: a new head drawn for that facing (NB3, approved
//!   in review), given as its pens in a box of the stored drawing;
//! - then single **pens**, placed by hand (the strap, a pen to tidy).
//!
//! Every copy reads the drawing as stored, never another copy's result.
//! The file holds no ROM pixels: only places, the new heads' own pens and
//! the hand-placed pens.
//!
//! A drawing that shows no eye, or none that could be corrected, is a
//! **skip**, with the reason.

use serde::Deserialize;

use crate::art::{Grid, Pens, TRANSPARENT};

/// Which way a fighter faces when a drawing's detail is on the wrong side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    /// As stored: the sprite's x-flip bit clear.
    Right,
    /// Flipped.
    Left,
}

impl Facing {
    /// The sprite x-flip bit in this facing.
    pub fn flipped(self) -> bool {
        self == Facing::Left
    }
}

/// One rectangle of the stored drawing, put at `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyBox {
    /// x, y, width, height.
    pub from: [usize; 4],
    pub to: [usize; 2],
    #[serde(default)]
    pub mirror: bool,
}

/// A new head's pens over a box of the stored drawing, which faces right:
/// one string per row from `at`, one character per pixel. `.` keeps the
/// stored pen; `0`-`9` and `a`-`f` put that pen (`f` is transparent).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Composite {
    /// x, y of the box's top left corner.
    pub at: [usize; 2],
    pub rows: Vec<String>,
}

impl Composite {
    /// Each pen it puts: x, y, pen.
    pub fn pens(&self) -> Result<Vec<[usize; 3]>, String> {
        let [ax, ay] = self.at;
        let width = self.rows.first().map_or(0, |r| r.len());
        let mut out = Vec::new();
        for (y, row) in self.rows.iter().enumerate() {
            if row.len() != width {
                return Err(format!("a composite's row {y} is {} wide, not {width}", row.len()));
            }
            for (x, c) in row.chars().enumerate() {
                match c {
                    '.' => {}
                    _ => {
                        let pen = c.to_digit(16).filter(|_| !c.is_ascii_uppercase()).ok_or_else(|| {
                            format!("a composite's row {y} has {c:?}: give . or a pen 0-9, a-f")
                        })?;
                        out.push([ax + x, ay + y, pen as usize]);
                    }
                }
            }
        }
        Ok(out)
    }
}

/// One of the fighter's drawings: a ROM grid, a pose of his catalogue by
/// name (a generated or built pose), or his VS bust.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    #[serde(default)]
    pub rom: Option<Grid>,
    #[serde(default)]
    pub pose: Option<String>,
    /// His VS bust's 6x6-tile block as his ROM VS screen draws it
    /// ([`crate::busts::bust_block`]); "right" fixes it wherever it is
    /// turned to face right: the P1 select bust, the left side of a VS
    /// screen and the ending card.
    #[serde(default)]
    pub bust: bool,
}

/// A drawing corrected in one facing.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Head {
    #[serde(flatten)]
    pub drawing: Drawing,
    /// The facing the stored drawing is wrong in.
    pub fix: Facing,
    #[serde(default)]
    pub copies: Vec<CopyBox>,
    /// A new head for this facing, over the copies.
    #[serde(default)]
    pub composite: Option<Composite>,
    /// x, y, pen (15 is transparent).
    #[serde(default)]
    pub pens: Vec<[usize; 3]>,
    #[serde(default)]
    pub note: String,
}

/// A drawing left as it is, and why.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skip {
    #[serde(flatten)]
    pub drawing: Drawing,
    pub why: String,
}

/// One fighter's facing file.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FacingFile {
    pub fighter: String,
    #[serde(default)]
    pub note: String,
    pub heads: Vec<Head>,
    #[serde(default)]
    pub skips: Vec<Skip>,
}

/// The facing files the game loads: Sagat's alone so far.
pub const FACING_FILES: [&str; 1] = [include_str!("../../../art/facing/sagat.json")];

impl FacingFile {
    pub fn parse(text: &str) -> Result<FacingFile, String> {
        let file: FacingFile = serde_json::from_str(text).map_err(|e| format!("a facing file: {e}"))?;
        for (drawing, what) in file
            .heads
            .iter()
            .map(|h| (&h.drawing, "a head"))
            .chain(file.skips.iter().map(|s| (&s.drawing, "a skip")))
        {
            if usize::from(drawing.rom.is_some()) + usize::from(drawing.pose.is_some()) + usize::from(drawing.bust) != 1 {
                return Err(format!("{} {what}: give one of a ROM grid, a pose or the bust", file.fighter));
            }
        }
        Ok(file)
    }
}

/// The fix-up for `fighter`'s VS bust, if his facing file has one. The
/// name is matched without case ("Sagat" or "sagat").
pub fn bust_head(fighter: &str) -> Option<Head> {
    FACING_FILES
        .iter()
        .filter_map(|text| FacingFile::parse(text).ok())
        .filter(|file| file.fighter.eq_ignore_ascii_case(fighter))
        .flat_map(|file| file.heads)
        .find(|head| head.drawing.bust)
}

impl Head {
    /// The stored drawing `pens`, corrected.
    pub fn corrected(&self, pens: &Pens) -> Result<Pens, String> {
        let mut out = pens.clone();
        let inside = |x: usize, y: usize| x < pens.width && y < pens.height;
        for c in &self.copies {
            let [fx, fy, w, h] = c.from;
            let [tx, ty] = c.to;
            if w == 0 || h == 0 || !inside(fx + w - 1, fy + h - 1) || !inside(tx + w - 1, ty + h - 1) {
                return Err(format!("a copy {:?} falls outside a {}x{} drawing", c, pens.width, pens.height));
            }
            for y in 0..h {
                for x in 0..w {
                    let sx = if c.mirror { fx + w - 1 - x } else { fx + x };
                    out.pens[(ty + y) * pens.width + tx + x] = pens.at(sx, fy + y);
                }
            }
        }
        let composite = match &self.composite {
            Some(c) => c.pens()?,
            None => Vec::new(),
        };
        for &[x, y, pen] in composite.iter().chain(&self.pens) {
            if !inside(x, y) || pen > usize::from(TRANSPARENT) {
                return Err(format!("a pen {:?} falls outside a {}x{} drawing", [x, y, pen], pens.width, pens.height));
            }
            out.pens[y * pens.width + x] = pen as u8;
        }
        Ok(out)
    }
}
