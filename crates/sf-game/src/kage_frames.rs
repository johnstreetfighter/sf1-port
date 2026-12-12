//! Kage's own drawings in the Kage playtest's fights (BC8, #34).
//!
//! Each of Kage's 71 approved ROM-edit poses (`art/pending-kage/kage.json`)
//! redraws one of Ryu's ROM frames, placed on Ryu's grid where that frame
//! sits. Many reach a few pixels past Ryu's grid, so they cannot overwrite
//! his tiles. Instead each goes in the extended sprite bank on a grid with
//! the same centre as Ryu's, widened evenly on both sides, and every frame
//! record and move header Ryu's moves reach is pointed at it. The 1987
//! engine keeps a pose's grid centre from frame to frame and places boxes
//! and the x-offset about that centre, so steps, boxes, x-offsets and
//! timing all stay Ryu's: only the drawing changes. A header places its
//! grid's top absolutely, so its top moves up by the added margin.
//!
//! His own moves (Senha Kassatsu, Ashura Senku, Kurekijin, Sekieiken,
//! Misogi, Ryusokyaku, Zugaihasatsu, Tenmakujinkyaku, and Kage II's Raging
//! Demon) are built in the extended data bank from Ryu's 1987 frames, some
//! of them shared with Ryu's other moves, so those frames cannot be
//! re-pointed. His own-move drawings go in the bank the same way, each
//! centred on the 1987 frame it stands in for
//! ([`sf_engine::data_bank::KAGE_ART`]), and reach the data bank as the
//! `kage` catalogue, which his move builders read.
//!
//! The playtest changes only its own copy of the program ROM, as the
//! palette and eye edits in [`crate::evil_ryu_art`] do.

use std::collections::BTreeSet;

use sf_engine::box_audit::{fighter_moves, walk_stream, FrameRecord};
use sf_engine::data_bank::{art_frame_pose, ArtFrame, KAGE_ART, KAGE_CATALOGUE};
use sf_engine::roster::TournamentFighter;
use sf_video::art::{Catalogue, Grid, Pens, Pose, Source, MAX_ENTRIES};
use sf_video::art_pack::decode_png;
use sf_video::sprite_bank::{SpriteBank, ROM_SPRITE_TILES};

/// One of Kage's poses: Ryu's ROM grid it redraws, where its drawing's
/// top-left sits from his centre on the ground line (facing right), and
/// the drawing in Kage's 15 pens (`art/bonus/kage.json`).
pub(crate) struct KagePose {
    pub code: u16,
    pub large: bool,
    pub rows: u8,
    pub cols: u8,
    pub anchor: [i16; 2],
    pub png: &'static [u8],
}

impl KagePose {
    fn ryu_grid(&self) -> Grid {
        Grid { code: self.code, large: self.large, rows: self.rows, cols: self.cols }
    }
}

/// Kage's 15 pens as palette words, pen 0 to 14 (`art/bonus/kage.json`).
pub(crate) const KAGE_ART_PENS: [u16; 15] = [
    0x112, 0x321, 0x234, 0x802, 0x533, 0x246, 0x644, 0xc11, 0x536, 0x267, 0x755, 0x966, 0xa87, 0xa6b, 0xcbb,
];

const TRANSPARENT: u8 = 15;

/// His own-move drawings that play (`art/pending-kage/kage.json`): each
/// one's name, its top-left from his centre on the ground line (facing
/// right), and the drawing.
pub(crate) const OWN_MOVES: [(&str, [i16; 2], &[u8]); 21] = [
    (
        "senha-1",
        [-33, -72],
        include_bytes!("../../../assets/sf1-port-art/kage/senha-1.png"),
    ),
    (
        "senha-2",
        [-42, -76],
        include_bytes!("../../../assets/sf1-port-art/kage/senha-2.png"),
    ),
    (
        "ashura-senku",
        [-26, -111],
        include_bytes!("../../../assets/sf1-port-art/kage/ashura-senku.png"),
    ),
    (
        "kurekijin-1",
        [-23, -87],
        include_bytes!("../../../assets/sf1-port-art/kage/kurekijin-1.png"),
    ),
    (
        "kurekijin-2",
        [-35, -74],
        include_bytes!("../../../assets/sf1-port-art/kage/kurekijin-2.png"),
    ),
    (
        "kurekijin-3",
        [-35, -74],
        include_bytes!("../../../assets/sf1-port-art/kage/kurekijin-3.png"),
    ),
    (
        "sekieiken-1",
        [-25, -63],
        include_bytes!("../../../assets/sf1-port-art/kage/sekieiken-1.png"),
    ),
    (
        "sekieiken-2",
        [-25, -123],
        include_bytes!("../../../assets/sf1-port-art/kage/sekieiken-2.png"),
    ),
    (
        "sekieiken-3",
        [-27, -111],
        include_bytes!("../../../assets/sf1-port-art/kage/sekieiken-3.png"),
    ),
    (
        "sekieiken-4",
        [-26, -65],
        include_bytes!("../../../assets/sf1-port-art/kage/sekieiken-4.png"),
    ),
    (
        "misogi-1",
        [-40, -86],
        include_bytes!("../../../assets/sf1-port-art/kage/misogi-1.png"),
    ),
    (
        "misogi-2",
        [-36, -61],
        include_bytes!("../../../assets/sf1-port-art/kage/misogi-2.png"),
    ),
    (
        "misogi-3",
        [-32, -103],
        include_bytes!("../../../assets/sf1-port-art/kage/misogi-3.png"),
    ),
    (
        "ryusokyaku-1",
        [-29, -104],
        include_bytes!("../../../assets/sf1-port-art/kage/ryusokyaku-1.png"),
    ),
    (
        "ryusokyaku-2",
        [-41, -78],
        include_bytes!("../../../assets/sf1-port-art/kage/ryusokyaku-2.png"),
    ),
    (
        "sgs-grab",
        [-44, -89],
        include_bytes!("../../../assets/sf1-port-art/kage/sgs-grab.png"),
    ),
    (
        "sgs-finish",
        [-25, -97],
        include_bytes!("../../../assets/sf1-port-art/kage/sgs-finish.png"),
    ),
    (
        "zugaihasatsu-1",
        [-33, -96],
        include_bytes!("../../../assets/sf1-port-art/kage/zugaihasatsu-1.png"),
    ),
    (
        "zugaihasatsu-2",
        [-38, -79],
        include_bytes!("../../../assets/sf1-port-art/kage/zugaihasatsu-2.png"),
    ),
    (
        "tenmakujinkyaku-1",
        [-26, -84],
        include_bytes!("../../../assets/sf1-port-art/kage/tenmakujinkyaku-1.png"),
    ),
    (
        "tenmakujinkyaku-2",
        [-30, -95],
        include_bytes!("../../../assets/sf1-port-art/kage/tenmakujinkyaku-2.png"),
    ),
];

pub(crate) const POSES: [KagePose; 71] = [
    KagePose { code: 0x0000, large: false, rows: 5, cols: 2, anchor: [-22, -94], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0000.png") },
    KagePose { code: 0x0003, large: false, rows: 5, cols: 2, anchor: [-24, -95], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0003.png") },
    KagePose { code: 0x0006, large: false, rows: 5, cols: 2, anchor: [-25, -93], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0006.png") },
    KagePose { code: 0x0009, large: false, rows: 5, cols: 2, anchor: [-21, -95], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0009.png") },
    KagePose { code: 0x000c, large: false, rows: 5, cols: 2, anchor: [-24, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-000c.png") },
    KagePose { code: 0x0060, large: false, rows: 5, cols: 2, anchor: [-25, -90], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0060.png") },
    KagePose { code: 0x0063, large: true, rows: 2, cols: 1, anchor: [-30, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0063.png") },
    KagePose { code: 0x00c0, large: true, rows: 2, cols: 1, anchor: [-32, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-00c0.png") },
    KagePose { code: 0x00c4, large: true, rows: 2, cols: 1, anchor: [-24, -89], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-00c4.png") },
    KagePose { code: 0x00c8, large: false, rows: 5, cols: 2, anchor: [-23, -88], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-00c8.png") },
    KagePose { code: 0x00cb, large: true, rows: 2, cols: 0, anchor: [-23, -95], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-00cb.png") },
    KagePose { code: 0x00cd, large: false, rows: 3, cols: 2, anchor: [-14, -65], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-00cd.png") },
    KagePose { code: 0x010d, large: false, rows: 4, cols: 2, anchor: [-21, -81], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-010d.png") },
    KagePose { code: 0x0120, large: false, rows: 3, cols: 2, anchor: [-23, -64], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0120.png") },
    KagePose { code: 0x0123, large: false, rows: 3, cols: 2, anchor: [-27, -64], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0123.png") },
    KagePose { code: 0x0126, large: false, rows: 3, cols: 2, anchor: [-24, -60], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0126.png") },
    KagePose { code: 0x0129, large: false, rows: 2, cols: 2, anchor: [-24, -48], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0129.png") },
    KagePose { code: 0x0159, large: false, rows: 2, cols: 2, anchor: [-24, -48], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0159.png") },
    KagePose { code: 0x015c, large: false, rows: 2, cols: 2, anchor: [-27, -48], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-015c.png") },
    KagePose { code: 0x0160, large: false, rows: 3, cols: 2, anchor: [-22, -67], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0160.png") },
    KagePose { code: 0x0163, large: false, rows: 3, cols: 2, anchor: [-24, -62], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0163.png") },
    KagePose { code: 0x0166, large: false, rows: 3, cols: 2, anchor: [-24, -60], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0166.png") },
    KagePose { code: 0x018a, large: true, rows: 2, cols: 2, anchor: [-39, -88], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-018a.png") },
    KagePose { code: 0x01a0, large: false, rows: 3, cols: 2, anchor: [-21, -66], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-01a0.png") },
    KagePose { code: 0x01a3, large: false, rows: 3, cols: 2, anchor: [-23, -64], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-01a3.png") },
    KagePose { code: 0x01a6, large: true, rows: 1, cols: 1, anchor: [-32, -63], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-01a6.png") },
    KagePose { code: 0x01eb, large: false, rows: 3, cols: 4, anchor: [-40, -59], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-01eb.png") },
    KagePose { code: 0x0220, large: true, rows: 2, cols: 1, anchor: [-30, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0220.png") },
    KagePose { code: 0x0224, large: true, rows: 2, cols: 2, anchor: [-45, -94], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0224.png") },
    KagePose { code: 0x022a, large: true, rows: 2, cols: 2, anchor: [-43, -90], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-022a.png") },
    KagePose { code: 0x0280, large: true, rows: 2, cols: 1, anchor: [-23, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0280.png") },
    KagePose { code: 0x0284, large: true, rows: 2, cols: 1, anchor: [-22, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0284.png") },
    KagePose { code: 0x0288, large: true, rows: 2, cols: 1, anchor: [-25, -93], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0288.png") },
    KagePose { code: 0x028c, large: false, rows: 5, cols: 2, anchor: [-27, -94], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-028c.png") },
    KagePose { code: 0x02e0, large: true, rows: 2, cols: 2, anchor: [-48, -85], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-02e0.png") },
    KagePose { code: 0x02e6, large: true, rows: 2, cols: 2, anchor: [-53, -84], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-02e6.png") },
    KagePose { code: 0x02ec, large: true, rows: 2, cols: 1, anchor: [-22, -96], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-02ec.png") },
    KagePose { code: 0x0340, large: true, rows: 2, cols: 1, anchor: [-25, -96], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0340.png") },
    KagePose { code: 0x0344, large: true, rows: 2, cols: 1, anchor: [-32, -91], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0344.png") },
    KagePose { code: 0x0348, large: true, rows: 2, cols: 1, anchor: [-24, -91], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0348.png") },
    KagePose { code: 0x034c, large: true, rows: 2, cols: 1, anchor: [-31, -84], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-034c.png") },
    KagePose { code: 0x03a0, large: true, rows: 1, cols: 2, anchor: [-47, -62], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03a0.png") },
    KagePose { code: 0x03a6, large: false, rows: 3, cols: 2, anchor: [-24, -62], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03a6.png") },
    KagePose { code: 0x03a9, large: false, rows: 3, cols: 4, anchor: [-40, -57], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03a9.png") },
    KagePose { code: 0x03e0, large: false, rows: 3, cols: 4, anchor: [-39, -66], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03e0.png") },
    KagePose { code: 0x03e5, large: false, rows: 3, cols: 4, anchor: [-38, -66], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03e5.png") },
    KagePose { code: 0x03ea, large: false, rows: 3, cols: 4, anchor: [-35, -67], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-03ea.png") },
    KagePose { code: 0x0420, large: true, rows: 2, cols: 1, anchor: [-34, -89], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0420.png") },
    KagePose { code: 0x0426, large: true, rows: 2, cols: 1, anchor: [-30, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0426.png") },
    KagePose { code: 0x042a, large: true, rows: 2, cols: 2, anchor: [-43, -89], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-042a.png") },
    KagePose { code: 0x0480, large: true, rows: 1, cols: 1, anchor: [-36, -64], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0480.png") },
    KagePose { code: 0x0484, large: true, rows: 0, cols: 3, anchor: [-63, -29], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0484.png") },
    KagePose { code: 0x048c, large: true, rows: 3, cols: 1, anchor: [-33, -118], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-048c.png") },
    KagePose { code: 0x04a4, large: true, rows: 2, cols: 1, anchor: [-31, -89], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-04a4.png") },
    KagePose { code: 0x04a8, large: true, rows: 2, cols: 1, anchor: [-27, -89], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-04a8.png") },
    KagePose { code: 0x04c0, large: true, rows: 3, cols: 1, anchor: [-30, -116], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-04c0.png") },
    KagePose { code: 0x0504, large: true, rows: 2, cols: 1, anchor: [-32, -82], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0504.png") },
    KagePose { code: 0x0508, large: true, rows: 1, cols: 1, anchor: [-30, -63], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0508.png") },
    KagePose { code: 0x050c, large: true, rows: 1, cols: 1, anchor: [-31, -57], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-050c.png") },
    KagePose { code: 0x0540, large: true, rows: 2, cols: 1, anchor: [-25, -85], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0540.png") },
    KagePose { code: 0x0548, large: false, rows: 3, cols: 2, anchor: [-33, -62], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0548.png") },
    KagePose { code: 0x054b, large: false, rows: 3, cols: 4, anchor: [-42, -60], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-054b.png") },
    KagePose { code: 0x058a, large: true, rows: 2, cols: 2, anchor: [-38, -88], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-058a.png") },
    KagePose { code: 0x05a0, large: true, rows: 2, cols: 2, anchor: [-38, -98], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-05a0.png") },
    KagePose { code: 0x05a6, large: true, rows: 2, cols: 1, anchor: [-24, -96], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-05a6.png") },
    KagePose { code: 0x0600, large: true, rows: 2, cols: 1, anchor: [-32, -97], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0600.png") },
    KagePose { code: 0x0604, large: true, rows: 2, cols: 1, anchor: [-29, -97], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0604.png") },
    KagePose { code: 0x0608, large: true, rows: 2, cols: 1, anchor: [-29, -95], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0608.png") },
    KagePose { code: 0x060c, large: true, rows: 2, cols: 1, anchor: [-32, -95], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-060c.png") },
    KagePose { code: 0x0660, large: true, rows: 2, cols: 1, anchor: [-30, -92], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0660.png") },
    KagePose { code: 0x0664, large: false, rows: 7, cols: 2, anchor: [-22, -112], png: include_bytes!("../../../assets/sf1-port-art/kage/rom-0664.png") },
];

/// A Kage pose placed in the bank: its grid, and how much wider and taller
/// it is than Ryu's on each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub ryu: Grid,
    pub kage: Grid,
    pub margin: (usize, usize),
}

/// What [`apply`] changed.
#[derive(Debug, Default)]
pub(crate) struct Report {
    pub placed: Vec<Placed>,
    /// Frame records and move headers now drawing Kage.
    pub records: usize,
    pub headers: usize,
    /// Ryu's grids his moves reach with no Kage drawing, which stay Ryu's.
    pub kept: BTreeSet<(u16, bool, u8, u8)>,
    /// His own-move drawings, for the data bank.
    pub catalogue: Option<Catalogue>,
}

/// Every frame record and move header Ryu's moves reach in `rom`: his move
/// table, jump attacks, blocked-kick recoils, hit and knock-out reactions.
pub(crate) fn ryu_frames(rom: &[u8]) -> Vec<FrameRecord> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for entry in fighter_moves(rom, TournamentFighter::Ryu) {
        let header = entry.header.and_then(|h| FrameRecord::from_header(rom, h));
        let frames = if entry.stream == 0 {
            header.into_iter().collect()
        } else {
            walk_stream(rom, header, entry.stream).frames
        };
        for frame in frames {
            if seen.insert((frame.addr, frame.header)) {
                out.push(frame);
            }
        }
    }
    out
}

fn grid_of(frame: &FrameRecord) -> Grid {
    Grid { code: frame.code, large: frame.big(), rows: frame.rows, cols: frame.cols }
}

/// Lay a drawing on a grid centred where `base` (a 1987 grid's width and
/// height) is, its top-left at `at` in that grid: the smallest even widening
/// on each axis that holds the drawing, in 16-pixel cells when that stays
/// within the sprite entries a pose may use, else 32-pixel cells. Returns
/// the grid (its code not yet set), the margin on each side, and its tiles.
fn lay_out(
    pens: &Pens,
    (x, y): (i32, i32),
    (w, h): (i32, i32),
) -> (Grid, (usize, usize), Vec<[[u8; 16]; 16]>) {
    let over_x = 0.max(-x).max(x + pens.width as i32 - w);
    let over_y = 0.max(-y).max(y + pens.height as i32 - h);
    let fit = |cell: i32| {
        let round = |n: i32| (n + cell - 1) / cell * cell;
        (round(w + 2 * over_x), round(h + 2 * over_y))
    };
    let (small_w, small_h) = fit(16);
    let large = (small_w / 16 * (small_h / 16)) as usize > MAX_ENTRIES;
    let cell = if large { 32 } else { 16 };
    let (kw, kh) = fit(cell);
    let margin = (((kw - w) / 2) as usize, ((kh - h) / 2) as usize);
    let grid = Grid { code: 0, large, rows: (kh / cell - 1) as u8, cols: (kw / cell - 1) as u8 };
    let (ox, oy) = (x + margin.0 as i32, y + margin.1 as i32);
    let tiles = grid
        .tiles()
        .into_iter()
        .map(|(_, tx, ty)| {
            std::array::from_fn(|row| {
                std::array::from_fn(|col| {
                    let (px, py) = ((tx + col) as i32 - ox, (ty + row) as i32 - oy);
                    let inside = px >= 0
                        && py >= 0
                        && (px as usize) < pens.width
                        && (py as usize) < pens.height;
                    if inside {
                        pens.at(px as usize, py as usize)
                    } else {
                        TRANSPARENT
                    }
                })
            })
        })
        .collect();
    (grid, margin, tiles)
}

/// Kage's ROM-edit pose on Ryu's grid.
fn lay_out_rom_edit(pose: &KagePose) -> (Grid, (usize, usize), Vec<[[u8; 16]; 16]>) {
    let pens = decode_png(pose.png).expect("Kage's poses are indexed PNGs");
    let ryu = pose.ryu_grid();
    let (w, h) = (ryu.width() as i32, ryu.height() as i32);
    lay_out(&pens, (pose.anchor[0] as i32 + w / 2, pose.anchor[1] as i32 + h), (w, h))
}

/// Tiles go in the bank row by row from `row`; returns the grid with its
/// code.
fn put_grid(
    bank: &mut SpriteBank,
    row: &mut usize,
    mut grid: Grid,
    tiles: &[[[u8; 16]; 16]],
) -> Grid {
    let cell = if grid.large { 32 } else { 16 };
    grid.code = (ROM_SPRITE_TILES + *row * 16) as u16;
    assert!(grid.width() <= 256, "a pose fits the sheet's 16 tiles");
    for ((code, _, _), tile) in grid.tiles().into_iter().zip(tiles) {
        bank.put(code, tile);
    }
    *row += (grid.rows as usize + 1) * cell / 16;
    grid
}

/// A Bonus Challenger's drawings, by name, with each one's top-left from
/// his centre on the ground line (facing right).
pub(crate) type Drawings<'a> = &'a [(&'a str, [i16; 2], &'a [u8])];

/// The catalogue `fighter`, of `drawings` placed in `bank` from `row` as
/// `art` names them, each centred on the 1987 frame it stands in for in
/// `rom` (Ryu's throw grab from his catalogue among `catalogues`).
pub(crate) fn drawn_catalogue(
    rom: &[u8],
    catalogues: &[Catalogue],
    bank: &mut SpriteBank,
    row: &mut usize,
    fighter: &str,
    art: &[(&str, &str, ArtFrame)],
    drawings: Drawings,
) -> Catalogue {
    let mut poses = Vec::new();
    for &(name, drawing, at) in art {
        let &(_, anchor, png) = drawings
            .iter()
            .find(|(n, _, _)| *n == drawing)
            .expect("every drawing the art table names");
        let pens = decode_png(png).expect("the drawings are indexed PNGs");
        let base = art_frame_pose(rom, catalogues, at);
        let (w, h) = (base.width(), base.height());
        let at = (i32::from(anchor[0] - base.anchor[0]), i32::from(anchor[1] - base.anchor[1]));
        let (grid, margin, tiles) = lay_out(&pens, at, (w, h));
        let grid = put_grid(bank, row, grid, &tiles);
        poses.push(Pose {
            name: name.to_owned(),
            source: Source::Pack,
            grid,
            anchor: [base.anchor[0] - margin.0 as i16, base.anchor[1] - margin.1 as i16],
            pack: None,
            note: format!("{drawing}, centred on the 1987 frame it stands in for"),
        });
    }
    Catalogue { fighter: fighter.to_owned(), poses, moves: Vec::new() }
}

/// Put Kage's poses in `bank` above its own tiles, and point Ryu's frames in
/// `rom` at them.
/// `catalogues` gives Ryu's throw grab, which Kage II's demon grab replaces.
pub(crate) fn apply(rom: &mut [u8], bank: &mut SpriteBank, catalogues: &[Catalogue]) -> Report {
    let mut report = Report::default();
    // Start on a whole 32-tile group past the bank's tiles: the renderer's
    // slot order mixes the two 16-tile rows of each group.
    let mut row = bank.tiles().div_ceil(32) * 2;
    for pose in &POSES {
        let (grid, margin, tiles) = lay_out_rom_edit(pose);
        let kage = put_grid(bank, &mut row, grid, &tiles);
        report.placed.push(Placed { ryu: pose.ryu_grid(), kage, margin });
    }
    for frame in ryu_frames(rom) {
        let Some(placed) = report.placed.iter().find(|p| p.ryu == grid_of(&frame)) else {
            report.kept.insert((frame.code, frame.big(), frame.rows, frame.cols));
            continue;
        };
        let k = placed.kage;
        let attr = frame.attr & !0x0400 | if k.large { 0x0400 } else { 0 };
        let a = frame.addr as usize;
        if frame.header {
            rom[a..a + 2].copy_from_slice(&k.code.to_be_bytes());
            rom[a + 2..a + 4].copy_from_slice(&attr.to_be_bytes());
            let top = u16::from_be_bytes([rom[a + 4], rom[a + 5]]).wrapping_sub(placed.margin.1 as u16);
            rom[a + 4..a + 6].copy_from_slice(&top.to_be_bytes());
            rom[a + 0xc] = k.rows;
            rom[a + 0xd] = k.cols;
            report.headers += 1;
        } else {
            rom[a + 2..a + 4].copy_from_slice(&k.code.to_be_bytes());
            rom[a + 4..a + 6].copy_from_slice(&attr.to_be_bytes());
            rom[a + 8] = k.rows;
            rom[a + 9] = k.cols;
            report.records += 1;
        }
    }
    report.catalogue =
        Some(drawn_catalogue(rom, catalogues, bank, &mut row, KAGE_CATALOGUE, &KAGE_ART, &OWN_MOVES));
    report
}
