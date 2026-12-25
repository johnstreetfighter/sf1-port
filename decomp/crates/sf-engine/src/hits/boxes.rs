//! The boxes: rectangles about a fighter or a projectile, by their centre
//! and half their size.

use crate::fighters::state::{Fighter, HitBox};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub(crate) x: u16,
    pub(crate) y: u16,
    pub(super) half_width: u8,
    pub(super) half_height: u8,
}

impl Area {
    /// Whether a fighter's attack touches this box of the other's; two
    /// edges on the same line do. The places are signed. Fighters 32,768
    /// or more apart would touch, kept deliberately: none ever are.
    pub(super) fn touches(&self, other: &Area) -> bool {
        let within =
            |a: u16, b: u16, reach: u16| (a as i16).abs_diff(b as i16) as i16 <= reach as i16;
        let (width, height) = self.reach(other);
        within(self.x, other.x, width) && within(self.y, other.y, height)
    }

    /// Whether a projectile's box overlaps a fighter's; two edges on the
    /// same line do not. The places are not signed.
    pub(super) fn overlaps(&self, other: &Area) -> bool {
        self.overlaps_by(other, self.reach(other))
    }

    /// The same for two projectiles. Their sizes are added as bytes, kept
    /// deliberately: two of 256 or more together lose that much.
    pub(super) fn overlaps_projectile(&self, other: &Area) -> bool {
        let (width, height) = self.reach(other);
        self.overlaps_by(other, (width & 0xff, height & 0xff))
    }

    fn overlaps_by(&self, other: &Area, (width, height): (u16, u16)) -> bool {
        self.x.abs_diff(other.x) < width && self.y.abs_diff(other.y) < height
    }

    fn reach(&self, other: &Area) -> (u16, u16) {
        (
            self.half_width as u16 + other.half_width as u16,
            self.half_height as u16 + other.half_height as u16,
        )
    }
}

impl Fighter {
    /// Where a box of the fighter's is.
    fn area(&self, of: HitBox) -> Area {
        Area {
            x: self.centre_x().wrapping_add(of.x as u16),
            y: self.centre_y().wrapping_sub(of.up as u16),
            half_width: of.half_width,
            half_height: of.half_height,
        }
    }

    /// Where the fighter can be hit, and the part of it where a hit is
    /// harder.
    pub(super) fn body(&self) -> Area {
        self.area(self.outer)
    }

    pub(super) fn inner_body(&self) -> Area {
        self.area(self.inner)
    }

    /// Where the fighter's attack hits.
    pub(crate) fn attack_area(&self) -> Area {
        self.area(self.attack)
    }
}
