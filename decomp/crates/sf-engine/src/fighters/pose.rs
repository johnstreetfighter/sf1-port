//! A fighter's pose: the grid of cells it is drawn with, small (16 pixels)
//! or big (32), its centre, its turning round, and the swap of the two
//! fighters' places in the object RAM.

use super::state::{Fighter, FighterSlot, CELLS};
use super::values::FrameFlags;
use crate::display::state::Sprite;
use crate::fighter::Bus;

/// Attributes from here on, signed, are of big cells.
const BIG: i16 = 0x400;
const FLIPPED: u16 = 0x100;
const UPSIDE_DOWN: u16 = 0x200;

/// Half the length of `last + 1` cells.
///
/// ROM: maincpu 0x43be8..0x43c18 (pass 2)
fn half_extent(last: u8, big: bool) -> u16 {
    let half_cell = if big { 16 } else { 8 };
    (u16::from(last) + 1) * half_cell
}

impl Fighter {
    fn is_big(&self) -> bool {
        self.cells[0].attribute as i16 >= BIG
    }

    /// Half the pose, across.
    pub(super) fn half_width(&self) -> u16 {
        half_extent(self.columns, self.is_big())
    }

    /// Half the pose, down.
    fn half_height(&self) -> u16 {
        half_extent(self.rows, self.is_big())
    }

    /// The middle of the pose, across.
    pub(crate) fn centre_x(&self) -> u16 {
        self.cells[0].x.wrapping_add(self.half_width())
    }

    /// The middle of the pose, down.
    ///
    /// ROM: maincpu 0x43bda..0x43be8 (pass 2)
    pub(crate) fn centre_y(&self) -> u16 {
        self.cells[0].y.wrapping_add(self.half_height())
    }

    /// Where the fighter's middle is, across, without the frame's own
    /// shift of its pose.
    pub(crate) fn middle(&self) -> u16 {
        self.centre_x().wrapping_sub(self.pose_x as u16)
    }

    /// How many cells the pose has. The ROM's have 24 at the most, but for
    /// a move that is never started.
    pub(super) fn pose_cells(&self) -> usize {
        let cells = (usize::from(self.rows) + 1) * (usize::from(self.columns) + 1);
        cells.min(CELLS)
    }

    /// The cells of the pose, by rows.
    fn pose_mut(&mut self) -> &mut [Sprite] {
        let cells = self.pose_cells();
        &mut self.cells[..cells]
    }

    /// The whole pose moved across.
    ///
    /// ROM: maincpu 0x43b56..0x43b6a (pass 2); maincpu 0x43d64..0x43d7c (pass 2)
    pub(crate) fn shift_x(&mut self, by: u16) {
        for cell in self.pose_mut() {
            cell.x = cell.x.wrapping_add(by);
        }
    }

    /// The whole pose moved down.
    ///
    /// ROM: maincpu 0x43c82..0x43c9a (pass 2)
    pub(crate) fn shift_y(&mut self, by: u16) {
        for cell in self.pose_mut() {
            cell.y = cell.y.wrapping_add(by);
        }
    }

    /// A new frame's place: its middle where the last one's was, which the
    /// first cell holds as its place, a step on. Down, the step moves only
    /// the drawing. Returns where the pose is drawn, across and down.
    ///
    /// ROM: maincpu 0x43b6a..0x43bda (pass 2)
    pub(super) fn place_frame(&mut self) -> (u16, u16) {
        let (half_width, half_height) = (self.half_width(), self.half_height());
        let (x_step, y_step) = (self.x_step as u16, self.y_step as u16);
        let place = &mut self.cells[0];
        place.x = place.x.wrapping_sub(half_width).wrapping_add(x_step);
        place.y = place.y.wrapping_sub(half_height);
        (
            place.x.wrapping_add(self.pose_x as u16),
            place.y.wrapping_add(y_step),
        )
    }

    /// Draw the pose of tiles from `code` at (`x`, `y`), and put the rest
    /// of the fighter's cells off the screen.
    ///
    /// ROM: maincpu 0x443c6..0x4445e (pass 2); maincpu 0x4445e..0x4451a (pass 2)
    pub(super) fn draw_pose(&mut self, code: u16, (x, y): (u16, u16), flipped: bool) {
        let attribute = self.cells[0].attribute;
        let pose = pose_grid_entries(code, attribute, self.rows, self.columns, x, y, flipped);
        let mut cells = self.cells.iter_mut();
        for ([code, attribute, y, x], cell) in pose.into_iter().zip(&mut cells) {
            *cell = Sprite {
                code,
                attribute,
                y,
                x,
            };
        }
        cells.for_each(Sprite::hide);
    }

    /// Turn the pose to the left. The original does not look whether it is
    /// turned already.
    ///
    /// ROM: maincpu 0x43fa8..0x4405a (pass 2)
    pub(crate) fn face_left(&mut self) {
        self.mirror(true);
    }

    /// Turn the pose to the right.
    ///
    /// ROM: maincpu 0x4405a..0x44114 (pass 2)
    pub(crate) fn face_right(&mut self) {
        self.mirror(false);
    }

    /// What is measured across, the other way.
    pub(super) fn mirror_measures(&mut self) {
        for across in [
            &mut self.x_step,
            &mut self.pose_x,
            &mut self.inner.x,
            &mut self.outer.x,
            &mut self.attack.x,
        ] {
            *across = across.wrapping_neg();
        }
    }

    /// The tiles of each row in the other order, drawn flipped or not, and
    /// what is measured across the other way.
    fn mirror(&mut self, to_left: bool) {
        self.mirror_measures();
        let columns = u16::from(self.columns);
        let tiles = if self.is_big() { 2 } else { 1 };
        for (k, cell) in self.pose_mut().iter_mut().enumerate() {
            let column = k as u16 % (columns + 1);
            // From a column's tile to the one as far from the other end.
            let across = (tiles * columns).wrapping_sub(2 * tiles * column);
            if to_left {
                cell.code = cell.code.wrapping_add(across);
                cell.attribute |= FLIPPED;
            } else {
                cell.code = cell.code.wrapping_sub(across);
                cell.attribute &= !FLIPPED;
            }
        }
    }
}

impl Bus<'_> {
    /// The frame may ask for the fighter to be drawn over the other: the
    /// two then trade places in the object RAM, if the fighter is in the
    /// place the frame names. Returns the fighter and the other after it.
    ///
    /// ROM: maincpu 0x3b828..0x3b852 (pass 2)
    pub(crate) fn swap_if_asked(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
    ) -> (FighterSlot, FighterSlot) {
        let flags = self.fighter(me).flags;
        let from = if flags.has(FrameFlags::SWAP_SECOND) {
            FighterSlot::Second
        } else if flags.has(FrameFlags::SWAP_FIRST) {
            FighterSlot::First
        } else {
            return (me, other);
        };
        if me != from {
            return (me, other);
        }
        self.swap_places(me, other);
        (other, me)
    }
}

/// A pose's cells, by rows, each its code, its attribute, y and x: `rows` +
/// 1 rows of `cols` + 1, the first at (`x`, `y`). `flipped`, each row has
/// its tiles in the other order. A pose with the attribute 0x200 is upside
/// down, its rows from the last up: the engine's own addition, which no
/// pose of the ROM uses.
pub fn pose_grid_entries(
    code: u16,
    attr: u16,
    rows: u8,
    cols: u8,
    x: u16,
    y: u16,
    flipped: bool,
) -> Vec<[u16; 4]> {
    let (rows, columns) = (u16::from(rows), u16::from(cols));
    let attribute = if flipped { attr | FLIPPED } else { attr };
    // A big cell is two tiles across and down, on a sheet of 16.
    let tiles = if attribute as i16 >= BIG { 2 } else { 1 };
    let mut cells = Vec::with_capacity(((rows + 1) * (columns + 1)) as usize);
    for row in 0..=rows {
        for column in 0..=columns {
            let from_row = if attribute & UPSIDE_DOWN != 0 {
                rows - row
            } else {
                row
            };
            let from_column = if flipped { columns - column } else { column };
            cells.push([
                code.wrapping_add(tiles * (0x10 * from_row + from_column)),
                attribute,
                y.wrapping_add(16 * tiles * row),
                x.wrapping_add(16 * tiles * column),
            ]);
        }
    }
    cells
}
