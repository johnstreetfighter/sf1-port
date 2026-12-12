//! Original pixel accents for Geki and Evil Ryu, and M. Bison's Crusher
//! flame.

use std::sync::LazyLock;

use super::{accent::AccentKind, signature::Strip};
use crate::compositor::IndexedSprite;

static SHURIKEN: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("geki-shuriken.png"), 4, (23, 8)));
static SHURIKEN_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("geki-shuriken-hit.png"), 4, (16, 16)));
static VANISH: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("geki-vanish.png"), 4, (24, 24)));
static SATSUI_GLIDE: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("satsui-glide.png"), 4, (34, 20)));
/// His two approved flicker frames, recoloured light blue; anchored at his
/// torpedo grid's centre (the drawing's top-left sits at (36, 25)).
static BISON_CRUSHER: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("bison-crusher.png"), 2, (116, 57)));
static SATSUI_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("satsui-hit.png"), 4, (24, 16)));

pub(super) fn bonus_accent(
    kind: AccentKind,
    age: u8,
    x: i32,
    y: i32,
    flip: bool,
) -> Vec<IndexedSprite> {
    let frame = usize::from(age / 2);
    let (strip, frame) = match kind {
        AccentKind::GekiShuriken => (&*SHURIKEN, frame % 4),
        AccentKind::GekiVanish => (&*VANISH, usize::from(age / 3) % 4),
        AccentKind::SatsuiGlide => (&*SATSUI_GLIDE, frame % 4),
        AccentKind::BisonCrusher => (&*BISON_CRUSHER, usize::from(age / 3) % 2),
        AccentKind::BisonCrusherTurned => {
            return BISON_CRUSHER.place_upside_down(usize::from(age / 3) % 2, x, y, flip);
        }
        AccentKind::GekiShurikenImpact if frame < 4 => (&*SHURIKEN_HIT, frame),
        AccentKind::SatsuiImpact if frame < 4 => (&*SATSUI_HIT, frame),
        _ => return Vec::new(),
    };
    strip.place(frame, x, y, flip)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flame turned with his spinning torpedo is the upright flame
    /// mirrored top to bottom about half a pixel above its anchor, facing
    /// either way: his 46-row drawing turns over about a half-pixel line, so
    /// the flame must too or a pixel's gap shows (the owner, 2026-12-11).
    #[test]
    fn bison_crusher_flame_turns_upside_down_about_its_anchor() {
        for (age, flip) in [(0, false), (3, false), (0, true), (4, true)] {
            let upright = bonus_accent(AccentKind::BisonCrusher, age, 100, 80, flip);
            let turned = bonus_accent(AccentKind::BisonCrusherTurned, age, 100, 80, flip);
            assert!(!upright.is_empty());
            assert_eq!(upright.len(), turned.len());
            let ink = |sprites: &[IndexedSprite]| {
                let mut points = Vec::new();
                for s in sprites {
                    for (i, &pen) in s.pixels.iter().enumerate() {
                        if pen != 0 {
                            points.push((s.x + (i % 16) as i32, s.y + (i / 16) as i32, s.palette[usize::from(pen)]));
                        }
                    }
                }
                points.sort_unstable();
                points
            };
            let mut mirrored: Vec<_> = ink(&upright).into_iter().map(|(x, y, c)| (x, 159 - y, c)).collect();
            mirrored.sort_unstable();
            assert_eq!(ink(&turned), mirrored, "age {age}, flip {flip}");
        }
    }
}
