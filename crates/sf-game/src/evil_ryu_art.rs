//! ROM-derived appearances for Evil Ryu and the private Kage fights.

use sf_engine::config::EvilRyuPlaytest;
use sf_engine::data_bank::{EVIL_RYU_ART, EVIL_RYU_CATALOGUE};
use sf_video::art::Catalogue;
use sf_video::background_bank::{BackgroundBank, LayerView, MapLayer, MAP_ROWS};
use sf_video::busts::BLOCK_TILES;
use sf_video::decode::decode_sprite_tile;
use sf_video::render::{SpriteArt, VISAREA_X};
use sf_video::romset::Assets;
use sf_video::sprite_bank::{encode_sprite_tile, sprite_slot, SpriteBank};

use crate::kage_frames::KAGE_ART_PENS;
use sf_video::vs_screens::SCREEN_COLUMNS;

const RYU_PALETTE: usize = 0x1ba68;
const PALETTE_BYTES: usize = 32;
const HADOKEN_PALETTE: usize = RYU_PALETTE + 4 * PALETTE_BYTES;
// The spike's Shakunetsu effect uses sprite colour row 14.
const SHAKUNETSU_PALETTE: usize = RYU_PALETTE + 14 * PALETTE_BYTES;
const EYE_PEN: u8 = 6;

// xRGB444. Deeper skin tones (1–5), a red eye (6), crimson accents (8–10),
// and near-black violet cloth (7, 11–14). Pen 15 is the ROM's transparent pen.
const PENS: [u16; 15] = [
    0x000, 0x430, 0x643, 0x865, 0xa76, 0xc98, 0xf43, 0x657, 0x300, 0x601, 0xa12, 0x112, 0x213,
    0x324, 0x546,
];

// Hadoken flight shades (pens 1–6) and the impact highlight (pen 7).
const SHAKUNETSU_PENS: [u16; 7] = [0x500, 0x900, 0xd11, 0xf21, 0xf53, 0xfcc, 0xfa8];

// The VS portrait has two more skin pens than the body sprite.
const VS_PENS: [u16; 15] = [
    PENS[0], PENS[1], PENS[2], 0x754, PENS[3], PENS[4], PENS[5], 0xcb9, PENS[8], PENS[9], PENS[10],
    PENS[11], PENS[12], PENS[13], PENS[14],
];

// Evil Ryu's and Kage's own VS portraits (BC8, #34): 96x96 pens in the ROM
// bust's framing, pen 15 the VS backdrop. Evil Ryu's pen 11 marks his
// glowing eyes in the fight's red.
const EVIL_RYU_BUST: &[u8] = include_bytes!("../../../assets/sf1-port-art/evil-ryu/vs-bust.png");
const KAGE_BUST: &[u8] = include_bytes!("../../../assets/sf1-port-art/kage/vs-bust.png");
const BUST_EYE_PEN: u8 = 11;
// Kage's portrait colours: outline, grey skin (1-5), violet hair (6-8), red
// headband (9-10), glowing eyes (11), horns (12), violet cracks (13).
const KAGE_BUST_COLOURS: [u16; 16] = [
    0x112, 0x433, 0x544, 0x765, 0x987, 0xdb9, 0x323, 0x535, 0x959, 0x701, 0xb00, 0xe01, 0xfec, 0xc8d,
    0x000, 0x111,
];
const BUST_PIXELS: usize = BLOCK_TILES * 16;

// Visible eyes in the ROM's movement, guard, attack, and hit poses. A pair
// of points crossing a tile boundary is listed on its two respective tiles.
const EYE_PIXELS: &[(u16, &[(usize, usize)])] = &[
    (0x0001, &[(8, 11), (9, 11)]),
    (0x0004, &[(8, 12), (9, 12)]),
    (0x0007, &[(8, 13), (9, 13)]),
    (0x000a, &[(8, 11), (9, 11)]),
    (0x000d, &[(8, 12), (9, 12)]),
    (0x0061, &[(8, 13), (9, 13)]),
    (0x0064, &[(15, 14)]),
    (0x0065, &[(0, 14)]),
    (0x00c6, &[(7, 15), (8, 15)]),
    (0x00cc, &[(5, 11), (6, 11)]),
    (0x00cf, &[(6, 10), (7, 10)]),
    (0x00d1, &[(14, 0), (15, 0)]),
    (0x00da, &[(1, 3), (2, 3)]),
    (0x010f, &[(4, 10), (5, 10)]),
    (0x0121, &[(11, 11), (12, 11)]),
    (0x0124, &[(5, 11), (6, 11)]),
    (0x0128, &[(1, 14), (2, 14)]),
    (0x0161, &[(14, 10), (15, 10)]),
    (0x0168, &[(1, 14), (2, 14)]),
    (0x01a2, &[(2, 10), (3, 10)]),
    (0x01a4, &[(13, 10), (14, 10)]),
    (0x01a7, &[(11, 12), (12, 12)]),
    (0x0222, &[(0, 14), (1, 14)]),
    (0x0226, &[(1, 14), (2, 14)]),
    (0x0282, &[(4, 14), (5, 14)]),
    (0x0286, &[(10, 14), (11, 14)]),
    (0x028a, &[(0, 14), (1, 14)]),
    (0x028d, &[(7, 13), (8, 13)]),
    (0x02ef, &[(3, 11), (4, 11)]),
    (0x02f1, &[(8, 6), (9, 6)]),
    (0x0359, &[(3, 0), (4, 0)]),
    (0x03a1, &[(11, 13), (12, 13)]),
    (0x03a7, &[(13, 13), (14, 13)]),
    (0x03e1, &[(11, 10), (12, 10)]),
    (0x0427, &[(15, 14)]),
    (0x0428, &[(0, 14)]),
    (0x043d, &[(2, 1), (3, 1)]),
    (0x04b5, &[(15, 1)]),
    (0x04b6, &[(0, 1)]),
    (0x04ba, &[(8, 1), (9, 1)]),
    (0x04e1, &[(6, 9), (7, 9)]),
    (0x0516, &[(1, 10), (2, 10)]),
    (0x05a8, &[(4, 10), (5, 10)]),
    (0x0606, &[(2, 11), (3, 11)]),
    (0x060a, &[(0, 11), (1, 11)]),
    (0x060e, &[(2, 12), (3, 12)]),
    (0x0661, &[(15, 14)]),
    (0x0662, &[(0, 14)]),
];

/// Prepare sparse art for the Arcade awakening without changing the ROM.
pub(crate) fn satsui_art(assets: &Assets) -> (SpriteArt, SpriteArt) {
    let mut body = [0; 16];
    body[..PENS.len()].copy_from_slice(&PENS);
    let mut fire = std::array::from_fn(|pen| {
        let at = HADOKEN_PALETTE + pen * 2;
        u16::from_be_bytes([assets.maincpu[at], assets.maincpu[at + 1]])
    });
    fire[1..1 + SHAKUNETSU_PENS.len()].copy_from_slice(&SHAKUNETSU_PENS);
    let eyes = EYE_PIXELS.iter().map(|&(code, pixels)| eye_tile(assets, code, pixels));
    (SpriteArt::new(body, eyes), SpriteArt::new(fire, []))
}

fn eye_tile(assets: &Assets, code: u16, pixels: &[(usize, usize)]) -> (usize, [[u8; 16]; 16]) {
    let slot = sprite_slot(code);
    let mut pens = decode_sprite_tile(&assets.gfx3, slot);
    for &(x, y) in pixels {
        pens[y][x] = EYE_PEN;
    }
    (slot, pens)
}

/// Change only the spike's loaded assets. Ryu is the only fighter in the
/// demo who uses this body palette and these tiles. Kage's body row holds
/// the pens of his own drawings, which [`apply_kage_frames`] puts in place
/// of Ryu's.
pub(crate) fn apply(assets: &mut Assets, profile: EvilRyuPlaytest) {
    let pens = if profile.is_kage() { KAGE_ART_PENS } else { PENS };
    for (pen, word) in pens.iter().enumerate() {
        let at = RYU_PALETTE + pen * 2;
        assets.maincpu[at..at + 2].copy_from_slice(&word.to_be_bytes());
    }
    assets.maincpu.copy_within(
        HADOKEN_PALETTE..HADOKEN_PALETTE + PALETTE_BYTES,
        SHAKUNETSU_PALETTE,
    );
    for (pen, word) in SHAKUNETSU_PENS.iter().enumerate() {
        let at = SHAKUNETSU_PALETTE + (pen + 1) * 2;
        assets.maincpu[at..at + 2].copy_from_slice(&word.to_be_bytes());
    }

    let plane_size = assets.gfx3.len() / 2;
    for &(code, pixels) in EYE_PIXELS {
        let (slot, pens) = eye_tile(assets, code, pixels);
        let [first, second] = encode_sprite_tile(&pens);
        let at = slot * first.len();
        assets.gfx3[at..at + first.len()].copy_from_slice(&first);
        let at = at + plane_size;
        assets.gfx3[at..at + second.len()].copy_from_slice(&second);
    }
}

/// Kage's own drawings for every frame Ryu's moves reach (BC8, #34), in a
/// copy of `bank` (the art pack's poses, when it loaded), with the
/// playtest's program ROM pointing at them. Evil Ryu's profiles change
/// nothing and keep `bank`.
/// Evil Ryu's Satsui drawings (`art/pending-evil-ryu/evil-ryu.json`), in
/// his pens: each one's name, its top-left from his centre on the ground
/// line (facing right), and the drawing.
pub(crate) const SATSUI_FRAMES: [(&str, [i16; 2], &[u8]); 7] = [
    (
        "zugaihasatsu-1",
        [-33, -96],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/zugaihasatsu-1.png"),
    ),
    (
        "zugaihasatsu-2",
        [-38, -78],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/zugaihasatsu-2.png"),
    ),
    (
        "ryusokyaku-1",
        [-28, -104],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/ryusokyaku-1.png"),
    ),
    (
        "ryusokyaku-2",
        [-41, -77],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/ryusokyaku-2.png"),
    ),
    (
        "ashura-senku",
        [-26, -109],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/ashura-senku.png"),
    ),
    (
        "sgs-grab",
        [-44, -87],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/sgs-grab.png"),
    ),
    (
        "sgs-finish",
        [-25, -96],
        include_bytes!("../../../assets/sf1-port-art/evil-ryu/sgs-finish.png"),
    ),
];

/// Evil Ryu's Satsui drawings in his moves (BC8, #34), for his playtests
/// other than Kage's: placed in a copy of `bank`, and the `evil-ryu`
/// catalogue the data bank reads ([`sf_engine::data_bank::EVIL_RYU_ART`]).
/// `catalogues` gives Ryu's throw grab, which his demon's grab replaces.
pub(crate) fn apply_evil_ryu_frames(
    assets: &Assets,
    bank: Option<&SpriteBank>,
    catalogues: &[Catalogue],
    profile: EvilRyuPlaytest,
) -> Option<(SpriteBank, Catalogue)> {
    if profile.is_kage() {
        return None;
    }
    let mut bank = bank.cloned().unwrap_or_default();
    // Start on a whole 32-tile group past the bank's tiles.
    let mut row = bank.tiles().div_ceil(32) * 2;
    let catalogue = crate::kage_frames::drawn_catalogue(
        &assets.maincpu,
        catalogues,
        &mut bank,
        &mut row,
        EVIL_RYU_CATALOGUE,
        &EVIL_RYU_ART,
        &SATSUI_FRAMES,
    );
    Some((bank, catalogue))
}

pub(crate) fn apply_kage_frames(
    assets: &mut Assets,
    bank: Option<&SpriteBank>,
    catalogues: &[Catalogue],
    profile: EvilRyuPlaytest,
) -> Option<(SpriteBank, crate::kage_frames::Report)> {
    if !profile.is_kage() {
        return None;
    }
    let mut bank = bank.cloned().unwrap_or_default();
    let report = crate::kage_frames::apply(&mut assets.maincpu, &mut bank, catalogues);
    Some((bank, report))
}

/// Draw the profile's own portrait (BC8, #34) over Ryu's bust block in the
/// spike's copy of the VS page. The nameplates keep the ROM's colour rows.
pub(crate) fn apply_vs_bust(bank: &mut BackgroundBank, view: LayerView, profile: EvilRyuPlaytest) -> LayerView {
    let first = (usize::from(view.scroll) + VISAREA_X) / 16;
    let left = first + 4;
    let top = 3;
    let mut used = [false; 16];
    for col in first..first + SCREEN_COLUMNS {
        for row in 0..MAP_ROWS {
            let cell = bank.cell(view.page, MapLayer::Bg, col, row);
            used[usize::from(cell.colour & 0x0f)] = true;
        }
    }
    let mut free = (1u8..16).filter(|&row| !used[usize::from(row)]);
    let bust_row = free.next().expect("a free VS portrait colour row");

    let mut palette = bank.palette(view.palette).expect("the VS palette").to_vec();
    let colours = bust_colours(profile);
    for (pen, word) in colours.iter().enumerate() {
        let at = usize::from(bust_row) * 32 + pen * 2;
        palette[at..at + 2].copy_from_slice(&word.to_be_bytes());
    }

    let bust = bust_pens(profile);
    for tile_col in 0..BLOCK_TILES {
        for tile_row in 0..BLOCK_TILES {
            let mut pens = [[0u8; 16]; 16];
            for (y, line) in pens.iter_mut().enumerate() {
                for (x, pen) in line.iter_mut().enumerate() {
                    *pen = bust[(tile_row * 16 + y) * BUST_PIXELS + tile_col * 16 + x];
                }
            }
            let (col, row) = (left + tile_col, top + tile_row);
            let mut cell = bank.cell(view.page, MapLayer::Bg, col, row);
            cell.code = bank.add_tile(MapLayer::Bg, &pens);
            cell.attr &= !3;
            cell.colour = cell.colour & 0xf0 | bust_row;
            bank.set_cell(view.page, MapLayer::Bg, col, row, cell);
        }
    }

    LayerView {
        palette: bank.add_palette(&palette),
        ..view
    }
}

/// The pens of the profile's VS portrait, row-major, 96x96.
pub(crate) fn bust_pens(profile: EvilRyuPlaytest) -> Vec<u8> {
    let png = if profile.is_kage() { KAGE_BUST } else { EVIL_RYU_BUST };
    let bust = sf_video::art_pack::decode_png(png).expect("the VS bust is an indexed PNG");
    assert_eq!((bust.width, bust.height), (BUST_PIXELS, BUST_PIXELS), "the VS bust fills the bust block");
    bust.pens
}

/// The xRGB444 colour each portrait pen shows on the VS screen, pen 15 the
/// VS backdrop (`0x111`). Evil Ryu's portrait uses the playtest's VS pens
/// with the fight's red eye for pen 11; Kage's has its own colours.
pub(crate) fn bust_colours(profile: EvilRyuPlaytest) -> [u16; 16] {
    if profile.is_kage() {
        return KAGE_BUST_COLOURS;
    }
    let mut colours = [0x111; 16];
    colours[..15].copy_from_slice(&VS_PENS);
    colours[usize::from(BUST_EYE_PEN)] = PENS[usize::from(EYE_PEN)];
    colours
}
