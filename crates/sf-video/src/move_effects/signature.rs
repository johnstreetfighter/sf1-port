//! Original native-pixel effects for the Denjin, Tiger Cannon and Zan'ei preview.

use std::sync::LazyLock;

use super::accent::{accent_frame, AccentKind};
use super::power::{power_impact, power_projectile};
use super::{decode_sheet, SIZE};
use crate::compositor::IndexedSprite;

static DENJIN_HANDS: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("denjin-hands.png"), 4, (16, 8)));
static DENJIN_PROJECTILE: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("denjin-projectile.png"), 4, (16, 16)));
static DENJIN_IMPACT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("denjin-impact.png"), 6, (16, 16)));
static TIGER_CANNON: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("tiger-cannon.png"), 4, (28, 16)));
static TIGER_IMPACT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("tiger-impact.png"), 6, (24, 8)));
static ZANEI_IMPACT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("zanei-impact.png"), 5, (16, 16)));
static LIGHT_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("hit-light.png"), 3, (8, 8)));
static MEDIUM_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("hit-medium.png"), 4, (15, 15)));
static HEAVY_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("hit-heavy.png"), 6, (15, 15)));
static DRIVE_HIT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("drive-impact-hit.png"), 6, (28, 24)));
static DRIVE_GUARD: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("drive-impact-guard.png"), 5, (24, 23)));
static SLAM_DUST: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("slam-dust.png"), 7, (39, 24)));
static BISON_CAPE: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("bison-cape.png"), 2, (48, 40)));
/// M. Bison's SF1+ extras (BC4b, #345), each anchored on the effect's
/// centre: the Psycho Shot's ball, the Psycho Inferno's pillar (its middle,
/// 57 rows above its floor) and the Psycho Blast's short burst.
static BISON_PSYCHO_SHOT: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("bison-psycho-shot.png"), 2, (32, 32)));
static BISON_PSYCHO_INFERNO: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("bison-psycho-inferno.png"), 2, (24, 71)));
static BISON_PSYCHO_BLAST: LazyLock<Strip> =
    LazyLock::new(|| Strip::decode(include_bytes!("bison-psycho-blast.png"), 2, (24, 24)));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    Denjin,
    TigerCannon,
    GekiShuriken,
    Shinku,
    Metsu,
    Shakunetsu,
    /// M. Bison's Psycho Shot ball in flight (BC4b, #345).
    BisonShot,
    /// M. Bison's Psycho Blast burst and Psycho Inferno pillar, over the
    /// unseen effect that strikes in front of him (BC4b, #345).
    BisonBlast,
    BisonInferno,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactKind {
    Denjin,
    TigerCannon,
    Zanei,
    GekiShuriken,
    Shinku,
    Metsu,
    Shakunetsu,
    Satsui,
    LightHit,
    MediumHit,
    HeavyHit,
    DriveImpactHit,
    DriveImpactGuard,
    SlamDust,
    /// M. Bison's cape, thrown off at the end of his intro (BC9, #35): it
    /// leaves his raised hand and flies up and back off the screen.
    BisonCape,
}

impl ImpactKind {
    /// Length of the one-shot effect in 60 Hz game ticks.
    pub const fn lifetime(self) -> u8 {
        match self {
            Self::Denjin | Self::TigerCannon => 12,
            Self::Zanei => 5,
            Self::GekiShuriken | Self::Satsui => 8,
            Self::Shinku | Self::Metsu | Self::Shakunetsu => 10,
            Self::LightHit => 6,
            Self::MediumHit => 8,
            Self::HeavyHit | Self::DriveImpactHit => 12,
            Self::DriveImpactGuard => 10,
            Self::SlamDust => 14,
            Self::BisonCape => BISON_CAPE_TICKS,
        }
    }
}

/// Electrical arcs centered between Ryu's hands, repeating while charge shows.
pub fn denjin_hands(age: u8, x: i32, y: i32, flip: bool) -> Vec<IndexedSprite> {
    DENJIN_HANDS.place(usize::from(age / 2) % 4, x, y, flip)
}

/// Accent placed over the center of the moving native projectile.
pub fn signature_projectile(
    kind: ProjectileKind,
    age: u8,
    x: i32,
    y: i32,
    flip: bool,
) -> Vec<IndexedSprite> {
    let (strip, hold) = match kind {
        ProjectileKind::Denjin => (&*DENJIN_PROJECTILE, 2),
        ProjectileKind::TigerCannon => (&*TIGER_CANNON, 3),
        ProjectileKind::GekiShuriken => {
            return accent_frame(AccentKind::GekiShuriken, age, x, y, flip)
        }
        ProjectileKind::Shinku | ProjectileKind::Metsu | ProjectileKind::Shakunetsu => {
            return power_projectile(kind, age, x, y, flip);
        }
        // Two frames each, flickering every 4 ticks.
        ProjectileKind::BisonShot => return BISON_PSYCHO_SHOT.place(usize::from(age / 4) % 2, x, y, flip),
        ProjectileKind::BisonBlast => return BISON_PSYCHO_BLAST.place(usize::from(age / 4) % 2, x, y, flip),
        ProjectileKind::BisonInferno => return BISON_PSYCHO_INFERNO.place(usize::from(age / 4) % 2, x, y, flip),
    };
    strip.place(usize::from(age / hold) % 4, x, y, flip)
}

/// One-shot flash placed at a contact or the release of a charged palm burst.
pub fn signature_impact(
    kind: ImpactKind,
    age: u8,
    x: i32,
    y: i32,
    flip: bool,
) -> Vec<IndexedSprite> {
    if age >= kind.lifetime() {
        return Vec::new();
    }
    let (strip, hold) = match kind {
        ImpactKind::Denjin => (&*DENJIN_IMPACT, 2),
        ImpactKind::TigerCannon => (&*TIGER_IMPACT, 2),
        ImpactKind::Zanei => (&*ZANEI_IMPACT, 1),
        ImpactKind::GekiShuriken => {
            return accent_frame(AccentKind::GekiShurikenImpact, age, x, y, flip)
        }
        ImpactKind::Satsui => return accent_frame(AccentKind::SatsuiImpact, age, x, y, flip),
        ImpactKind::LightHit => (&*LIGHT_HIT, 2),
        ImpactKind::MediumHit => (&*MEDIUM_HIT, 2),
        ImpactKind::HeavyHit => (&*HEAVY_HIT, 2),
        ImpactKind::DriveImpactHit => (&*DRIVE_HIT, 2),
        ImpactKind::DriveImpactGuard => (&*DRIVE_GUARD, 2),
        ImpactKind::SlamDust => (&*SLAM_DUST, 2),
        ImpactKind::BisonCape => return bison_cape(age, x, y, flip),
        ImpactKind::Shinku | ImpactKind::Metsu | ImpactKind::Shakunetsu => {
            return power_impact(kind, age, x, y, flip);
        }
    };
    strip.place(usize::from(age / hold), x, y, flip)
}

/// How many ticks the thrown cape stays whole before it starts to fade.
const BISON_CAPE_SOLID: u8 = 6;
/// How many ticks it takes to fade out once it starts.
const BISON_CAPE_FADE: u8 = 16;
/// How long the thrown cape shows: it fades out quickly once thrown.
const BISON_CAPE_TICKS: u8 = BISON_CAPE_SOLID + BISON_CAPE_FADE;

/// A 4x4 ordered-dither matrix: a pixel is dropped once the fade's level
/// passes its entry, so the cape thins out evenly.
const DISSOLVE: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// The thrown cape `age` ticks after it leaves his hand at `(x, y)`: hanging
/// from the throw for its first 10 ticks, then folded in the air, rising 3
/// pixels a tick and drifting back (away from where he faces) 1.5. Effect
/// sprites have no translucency, so it fades by dissolving: after
/// [`BISON_CAPE_SOLID`] ticks one more pixel in every 16 drops each tick.
fn bison_cape(age: u8, x: i32, y: i32, flip: bool) -> Vec<IndexedSprite> {
    let gone = (age + 1).saturating_sub(BISON_CAPE_SOLID).min(16);
    let age = i32::from(age);
    let back = age * 3 / 2;
    let x = if flip { x + back } else { x - back };
    let mut sprites = BISON_CAPE.place(usize::from(age >= 10), x, y - 3 * age, flip);
    for sprite in &mut sprites {
        for (i, pen) in sprite.pixels.iter_mut().enumerate() {
            if DISSOLVE[(i / SIZE % 4) * 4 + i % 4] < gone {
                *pen = 0;
            }
        }
    }
    sprites.retain(|sprite| sprite.pixels.iter().any(|&pen| pen != 0));
    sprites
}

pub(super) struct Strip {
    /// Tile offsets are stored relative to the frame's animation anchor.
    frames: Vec<Vec<IndexedSprite>>,
}

impl Strip {
    pub(super) fn decode(bytes: &[u8], frame_count: usize, anchor: (i32, i32)) -> Self {
        let (tiles, width, height) = decode_sheet(bytes);
        let stride = width / SIZE;
        assert_eq!(stride % frame_count, 0);
        let frame_cols = stride / frame_count;
        let frames = (0..frame_count)
            .map(|frame| {
                let mut sprites = Vec::new();
                for ty in 0..height / SIZE {
                    for tx in 0..frame_cols {
                        let tile = &tiles[ty * stride + frame * frame_cols + tx];
                        if tile.pixels.iter().any(|&pen| pen != 0) {
                            sprites.push(IndexedSprite {
                                x: (tx * SIZE) as i32 - anchor.0,
                                y: (ty * SIZE) as i32 - anchor.1,
                                pixels: tile.pixels,
                                palette: tile.palette.map(|color| {
                                    u32::from_be_bytes([color.a, color.r, color.g, color.b])
                                }),
                            });
                        }
                    }
                }
                sprites
            })
            .collect();
        Self { frames }
    }

    /// [`Self::place`], turned upside down about the line half a pixel above
    /// the anchor's row: row `y + d` lands on `y - 1 - d`, as the sprite
    /// hardware turns over a drawing an even number of rows tall.
    pub(super) fn place_upside_down(&self, frame: usize, x: i32, y: i32, flip: bool) -> Vec<IndexedSprite> {
        let mut sprites = self.place(frame, x, 0, flip);
        for sprite in &mut sprites {
            sprite.y = -sprite.y - SIZE as i32 + y;
            let rows: Vec<[u8; SIZE]> = sprite.pixels.chunks_exact(SIZE).rev()
                .map(|row| std::array::from_fn(|i| row[i])).collect();
            for (row, pixels) in sprite.pixels.chunks_exact_mut(SIZE).zip(rows) {
                row.copy_from_slice(&pixels);
            }
        }
        sprites
    }

    pub(super) fn place(&self, frame: usize, x: i32, y: i32, flip: bool) -> Vec<IndexedSprite> {
        let mut sprites = self.frames[frame].clone();
        for sprite in &mut sprites {
            if flip {
                sprite.x = -sprite.x - (SIZE as i32 - 1);
                for row in sprite.pixels.chunks_exact_mut(SIZE) {
                    row.reverse();
                }
            }
            sprite.x += x;
            sprite.y += y;
        }
        sprites
    }
}
