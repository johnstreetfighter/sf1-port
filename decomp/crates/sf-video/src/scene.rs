//! Scene state for fixture reconstruction: the machine-visible state the
//! renderer consumes, with original addresses documented per field.

/// The state needed to reconstruct one frame.
///
/// Original addresses (sfus_map @ mame0289):
/// - `videoram`: 0x800000-0x800fff (text tilemap words, big-endian u16).
/// - `sprites`: 0xffe000-0xffffff (the sprite list: 128 objects of 0x40
///   bytes, each starting with a sprite).
/// - `paletteram`: 0xb00000-0xb007ff (1024 xRGB_444 entries).
/// - `fg_scroll`: write-only register 0xc00014; `bg_scroll`: 0xc00018;
///   `active`: low byte of the gfxctrl register 0xc0001a
///   (bit2 flip, bit3 tx, bit5 bg, bit6 fg, bit7 sprites). These three are
///   recovered from reference-run register taps, not from RAM dumps.
#[derive(Clone)]
pub struct SceneState {
    pub videoram: Vec<u8>,
    pub sprites: Vec<Sprite>,
    pub paletteram: Vec<u8>,
    pub bg_scroll: u16,
    pub fg_scroll: u16,
    pub active: u8,
    pub flip_screen: bool,
}

/// A sprite of the list: its tile code, its attribute (the colour in the low
/// four bits, the flips, the size), and its place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sprite {
    pub code: u16,
    pub attribute: u16,
    pub y: u16,
    pub x: u16,
}

impl Sprite {
    pub const FLIP_X: u16 = 0x100;
    pub const FLIP_Y: u16 = 0x200;
    /// Two tiles by two, not one.
    pub const LARGE: u16 = 0x400;
    /// The objects of the original's object RAM, and the bytes of each.
    pub const COUNT: usize = 128;
    const OBJECT_SIZE: usize = 0x40;

    /// The sprite an object's bytes start with.
    pub fn from_bytes(object: &[u8]) -> Self {
        let word = |at: usize| u16::from_be_bytes([object[at], object[at + 1]]);
        Sprite {
            code: word(0),
            attribute: word(2),
            y: word(4),
            x: word(6),
        }
    }

    pub fn to_bytes(self) -> [u8; 8] {
        let words = [self.code, self.attribute, self.y, self.x];
        std::array::from_fn(|i| words[i / 2].to_be_bytes()[i % 2])
    }

    /// The sprites in an image of the original's object RAM.
    pub fn list(objects: &[u8]) -> Vec<Sprite> {
        let objects = objects.chunks_exact(Self::OBJECT_SIZE);
        objects.map(Sprite::from_bytes).collect()
    }

    pub fn is_large(&self) -> bool {
        self.attribute & Self::LARGE != 0
    }

    /// Give it no place, as the original does with those it does not use.
    pub fn hide(&mut self) {
        (self.y, self.x) = (0, 0);
    }
}
