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
//! The playtest changes only its own copy of the program ROM, as the
//! palette and eye edits in [`crate::evil_ryu_art`] do.

use std::collections::BTreeSet;

use sf_engine::box_audit::{fighter_moves, walk_stream, FrameRecord};
use sf_engine::roster::TournamentFighter;
use sf_video::art::{Grid, MAX_ENTRIES};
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

/// Lay Kage's pose on a grid centred where Ryu's is: the smallest even
/// widening on each axis that holds the drawing, in 16-pixel cells when that
/// stays within the sprite entries a pose may use, else 32-pixel cells.
/// Returns the grid (its code not yet set), the margin on each side, and
/// the pens.
fn lay_out(pose: &KagePose) -> (Grid, (usize, usize), Vec<[[u8; 16]; 16]>, Vec<(usize, usize)>) {
    let pens = decode_png(pose.png).expect("Kage's poses are indexed PNGs");
    let ryu = pose.ryu_grid();
    let (w, h) = (ryu.width() as i32, ryu.height() as i32);
    // The drawing's top-left in Ryu's grid.
    let (x, y) = (pose.anchor[0] as i32 + w / 2, pose.anchor[1] as i32 + h);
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
    let mut tiles = Vec::new();
    let mut offsets = Vec::new();
    for (_, tx, ty) in grid.tiles() {
        tiles.push(std::array::from_fn(|row| {
            std::array::from_fn(|col| {
                let (px, py) = ((tx + col) as i32 - ox, (ty + row) as i32 - oy);
                if px >= 0 && py >= 0 && (px as usize) < pens.width && (py as usize) < pens.height {
                    pens.at(px as usize, py as usize)
                } else {
                    TRANSPARENT
                }
            })
        }));
        offsets.push((tx, ty));
    }
    (grid, margin, tiles, offsets)
}

/// Put Kage's poses in `bank` above its own tiles, and point Ryu's frames in
/// `rom` at them.
pub(crate) fn apply(rom: &mut [u8], bank: &mut SpriteBank) -> Report {
    let mut report = Report::default();
    // Start on a whole 32-tile group past the bank's tiles: the renderer's
    // slot order mixes the two 16-tile rows of each group.
    let mut row = bank.tiles().div_ceil(32) * 2;
    for pose in &POSES {
        let (mut grid, margin, tiles, _) = lay_out(pose);
        let cell = if grid.large { 32 } else { 16 };
        grid.code = (ROM_SPRITE_TILES + row * 16) as u16;
        assert!(grid.width() <= 256, "Kage's {:#06x} fits the sheet's 16 tiles", pose.code);
        for ((code, _, _), tile) in grid.tiles().into_iter().zip(&tiles) {
            bank.put(code, tile);
        }
        row += (grid.rows as usize + 1) * cell / 16;
        report.placed.push(Placed { ryu: pose.ryu_grid(), kage: grid, margin });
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
    report
}
