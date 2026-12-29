//! Frame rendering: compose the background, foreground, sprite, and text
//! layers into a 384x224 frame, exactly as screen_update in the pinned
//! MAME source orders them.
//!
//! - bg tilemap (gfx1): 2048x16 column-major 16px tiles, opaque.
//! - fg tilemap (gfx2): same geometry from tilerom base 0x20000, pen 15
//!   transparent.
//! - sprites (gfx3): object-RAM list, pen 15 transparent, code inverted
//!   per the driver's `invert()`.
//! - tx tilemap (gfx4): 64x32 row-major 8px tiles from video RAM, pen 3
//!   transparent.

use crate::decode::{decode_char_tile, decode_sprite_tile};
use crate::palette::Palette;
use crate::romset::Assets;
use crate::scene::{SceneState, Sprite};

pub const WIDTH: usize = 384;
pub const HEIGHT: usize = 224;

/// Visible-area origin within the 512x256 screen bitmap
/// (`screen.set_visarea(8*8, (64-8)*8-1, 2*8, 30*8-1)` @ mame0289):
/// the bitmap pixel at (64, 16) is screen pixel (0, 0).
pub const VISAREA_X: usize = 64;
pub const VISAREA_Y: usize = 16;

/// A rendered frame at game resolution, before display scaling.
#[derive(Clone)]
pub struct Frame {
    pub argb: Vec<u32>,
}

/// Palette index base of each gfx region's color codes (GFXDECODE_START).
const GFX1_PALETTE_BASE: usize = 0;
const GFX2_PALETTE_BASE: usize = 256;
const GFX3_PALETTE_BASE: usize = 512;
const GFX4_PALETTE_BASE: usize = 768;

const BG_FG_COLS: usize = 2048;
const BG_FG_ROWS: usize = 16;
const BG_FG_TILE: usize = 16;
const TX_COLS: usize = 64;
const TX_ROWS: usize = 32;

pub fn render_frame(assets: &Assets, scene: &SceneState) -> Frame {
    let pens = compose_pens(assets, scene);
    frame_from_pens(scene, &pens)
}

fn compose_pens(assets: &Assets, scene: &SceneState) -> Vec<u16> {
    let mut pens = vec![0u16; WIDTH * HEIGHT];

    if scene.active & 0x20 != 0 {
        draw_tile_layer(&mut pens, assets, scene, Layer::Bg);
    }
    if scene.active & 0x40 != 0 {
        draw_tile_layer(&mut pens, assets, scene, Layer::Fg);
    }
    if scene.active & 0x80 != 0 {
        draw_sprites(&mut pens, assets, scene);
    }
    if scene.active & 0x08 != 0 {
        draw_text_layer(&mut pens, assets, scene);
    }
    pens
}

fn frame_from_pens(scene: &SceneState, pens: &[u16]) -> Frame {
    let palette = Palette::from_ram(&scene.paletteram);
    let mut argb = vec![0u32; WIDTH * HEIGHT];
    for (px, pen) in argb.iter_mut().zip(pens.iter()) {
        *px = palette.argb(*pen as usize);
    }
    Frame { argb }
}

enum Layer {
    Bg,
    Fg,
}

fn draw_tile_layer(pens: &mut [u16], assets: &Assets, scene: &SceneState, layer: Layer) {
    let (tiles, palette_base, transparent_pen, scroll, tilerom_base) = match layer {
        Layer::Bg => (
            &assets.gfx1,
            GFX1_PALETTE_BASE,
            None,
            scene.bg_scroll,
            0usize,
        ),
        Layer::Fg => (
            &assets.gfx2,
            GFX2_PALETTE_BASE,
            Some(15u8),
            scene.fg_scroll,
            0x20000usize,
        ),
    };
    // Tile codes beyond the region wrap, as MAME's gfx element data access
    // reduces the code modulo the element count. A sprite_layout tile
    // spans 64 bytes in each of the two plane halves: 128 bytes per tile.
    let tile_count = tiles.len() / 128;
    // Decode each tile code once per frame; tilemaps reuse codes heavily.
    let mut cache: std::collections::HashMap<usize, [[u8; 16]; 16]> =
        std::collections::HashMap::new();
    let map_width_px = BG_FG_COLS * BG_FG_TILE;
    // tilemap.cpp:1010-1012: xextent = visarea.right() + visarea.left() + 1 = 512,
    // yextent = visarea.bottom() + visarea.top() + 1 = 256 (equal to BG/FG m_height).
    // tilemap.cpp:27-46 (effective_rowscroll) & 55-74 (effective_colscroll):
    // With m_dx = m_dx_flipped = m_dy = m_dy_flipped = 0 and m_colscroll[0] = 0:
    // - Unflipped: value = -(scroll as i32); clamped to 0..map_width_px.
    // - Flipped (TILEMAP_FLIPX | TILEMAP_FLIPY): value = xextent - map_width_px + scroll;
    //   effective_colscroll = (yextent - m_height) mod m_height = 0.
    let xextent = (2 * VISAREA_X + WIDTH) as i32;
    let scroll_value = if scene.flip_screen {
        xextent - map_width_px as i32 + scroll as i32
    } else {
        -(scroll as i32)
    };
    let scrollx = scroll_value.rem_euclid(map_width_px as i32) as usize;
    for sy in 0..HEIGHT {
        for sx in 0..WIDTH {
            // draw_instance (tilemap.cpp:1289-1292): convert bitmap coordinates
            // (bx, by) = (sx + VISAREA_X, sy + VISAREA_Y) to pixmap coordinates.
            let px_x = (sx + VISAREA_X + map_width_px - scrollx) % map_width_px;
            let px_y = sy + VISAREA_Y;
            let (pcol, prow) = (px_x / BG_FG_TILE, px_y / BG_FG_TILE);
            // mappings_update (tilemap.cpp:728-737): flip logical tile (col, row)
            // under TILEMAP_FLIPX | TILEMAP_FLIPY.
            let (col, row) = if scene.flip_screen {
                (BG_FG_COLS - 1 - pcol, BG_FG_ROWS - 1 - prow)
            } else {
                (pcol, prow)
            };
            // TILEMAP_SCAN_COLS: column-major tile indices.
            let tile_index = col * BG_FG_ROWS + row;
            let base = tilerom_base + 2 * tile_index;
            let color = assets.tilerom[base] as usize & 0x0f;
            let code = ((assets.tilerom[base + 0x10000 + 1] as usize) << 8)
                | assets.tilerom[base + 1] as usize;
            let attr = assets.tilerom[base + 0x10000];
            // tile_update (tilemap.cpp:806): flags = m_tileinfo.flags ^ (m_attributes & 0x03).
            let (flipx, flipy) = (
                (attr & 1 != 0) ^ scene.flip_screen,
                (attr & 2 != 0) ^ scene.flip_screen,
            );
            let tile = cache
                .entry(code)
                .or_insert_with(|| decode_sprite_tile(tiles, code % tile_count));
            let (tx, ty) = (px_x % BG_FG_TILE, px_y % BG_FG_TILE);
            let (tx, ty) = (
                if flipx { BG_FG_TILE - 1 - tx } else { tx },
                if flipy { BG_FG_TILE - 1 - ty } else { ty },
            );
            let pen = tile[ty][tx];
            if Some(pen) == transparent_pen {
                continue;
            }
            pens[sy * WIDTH + sx] = (palette_base + color * 16 + pen as usize) as u16;
        }
    }
}

fn draw_text_layer(pens: &mut [u16], assets: &Assets, scene: &SceneState) {
    // For the 64x32 8x8 text tilemap, m_width = 512 = xextent, m_height = 256 = yextent,
    // and scroll is 0, so effective_rowscroll and effective_colscroll (tilemap.cpp:27-74)
    // are 0 in both orientations. mappings_update (tilemap.cpp:728-737) maps logical
    // (tx, ty) to pixmap (TX_COLS - 1 - tx, TX_ROWS - 1 - ty) when flipped, and
    // tile_update (tilemap.cpp:806) XORs TILE_FLIPX | TILE_FLIPY into each tile's flip flags.
    for ty in 0..TX_ROWS {
        for tx in 0..TX_COLS {
            // TILEMAP_SCAN_ROWS: row-major indices over big-endian u16 words.
            let idx = ty * TX_COLS + tx;
            let word = u16::from_be_bytes([scene.videoram[2 * idx], scene.videoram[2 * idx + 1]]);
            let code = (word & 0x3ff) as usize;
            let color = (word >> 12) as usize;
            let (flipx, flipy) = (
                (word & 0x400 != 0) ^ scene.flip_screen,
                (word & 0x800 != 0) ^ scene.flip_screen,
            );
            let (ptx, pty) = if scene.flip_screen {
                (TX_COLS - 1 - tx, TX_ROWS - 1 - ty)
            } else {
                (tx, ty)
            };
            let tile = decode_char_tile(&assets.gfx4, code);
            for py in 0..8 {
                for px in 0..8 {
                    let (cx, cy) = (
                        if flipx { 7 - px } else { px },
                        if flipy { 7 - py } else { py },
                    );
                    let pen = tile[cy][cx];
                    if pen == 3 {
                        continue; // text layer transparent pen
                    }
                    // Tilemap pixel to screen pixel via the visible area.
                    let sx = (ptx * 8 + px) as i32 - VISAREA_X as i32;
                    let sy = (pty * 8 + py) as i32 - VISAREA_Y as i32;
                    if (0..WIDTH as i32).contains(&sx) && (0..HEIGHT as i32).contains(&sy) {
                        // GFXDECODE color granularity follows the bit depth:
                        // the 2bpp text layer strides the palette by 4 pens
                        // per color, the 4bpp layers by 16.
                        pens[sy as usize * WIDTH + sx as usize] =
                            (GFX4_PALETTE_BASE + color * 4 + pen as usize) as u16;
                    }
                }
            }
        }
    }
}

/// The driver's `invert()`: bit-twiddle applied to every sprite tile code.
fn invert(code: u16) -> u16 {
    const DELTA: [u16; 4] = [0x00, 0x18, 0x18, 0x00];
    code ^ DELTA[((code >> 3) & 3) as usize]
}

fn draw_sprites(pens: &mut [u16], assets: &Assets, scene: &SceneState) {
    // From the end of the list to its start: the first is drawn on top.
    for sprite in scene.sprites.iter().rev() {
        let palette_base = GFX3_PALETTE_BASE + usize::from(sprite.attribute & 0x000f) * 16;
        let at = (sprite.x as i32, sprite.y as i32);
        let flipped = sprite.attribute & Sprite::FLIP_X != 0;
        sprite_tiles(sprite.code, sprite.attribute, at, scene.flip_screen, |code, flip, pos| {
            let slot = assets.sprite_swaps.slot(usize::from(code), flipped);
            draw_sprite_tile(pens, assets, slot, palette_base, flip, pos);
        });
    }
}

fn sprite_tiles(
    code: u16, attr: u16, pos: (i32, i32), flip_screen: bool,
    mut tile: impl FnMut(u16, (bool, bool), (i32, i32)),
) {
    let (mut sx, mut sy) = pos;
    let mut flipx = attr & Sprite::FLIP_X != 0;
    let mut flipy = attr & Sprite::FLIP_Y != 0;
    let large = attr & Sprite::LARGE != 0;
    if flip_screen {
        sx = if large { 480 } else { 496 } - sx;
        sy = if large { 224 } else { 240 } - sy;
        flipx = !flipx;
        flipy = !flipy;
    }
    if large {
        let mut quad = [code, code + 1, code + 16, code + 17];
        if flipx {
            quad.swap(0, 1);
            quad.swap(2, 3);
        }
        if flipy {
            quad.swap(0, 2);
            quad.swap(1, 3);
        }
        for (i, code) in quad.into_iter().enumerate() {
            tile(invert(code), (flipx, flipy), (sx + (i % 2) as i32 * 16, sy + (i / 2) as i32 * 16));
        }
    } else {
        tile(invert(code), (flipx, flipy), (sx, sy));
    }
}

fn draw_sprite_tile(
    pens: &mut [u16],
    assets: &Assets,
    slot: usize,
    palette_base: usize,
    flip: (bool, bool),
    pos: (i32, i32),
) {
    let (flipx, flipy) = flip;
    let (sx, sy) = pos;
    // A sprite_layout tile spans 64 bytes in each of the region's two
    // plane halves: 128 bytes per tile. A code past the region draws nothing.
    if slot >= assets.gfx3.len() / 128 {
        return;
    }
    let tile = decode_sprite_tile(&assets.gfx3, slot);
    for py in 0..16 {
        for px in 0..16 {
            let (cx, cy) = (
                if flipx { 15 - px } else { px },
                if flipy { 15 - py } else { py },
            );
            let pen = tile[cy][cx];
            if pen == 15 {
                continue; // sprite transparent pen
            }
            // Sprite coordinates are bitmap coordinates; the screen's
            // visible area starts at (VISAREA_X, VISAREA_Y).
            let (x, y) = (
                sx + px as i32 - VISAREA_X as i32,
                sy + py as i32 - VISAREA_Y as i32,
            );
            if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
                pens[y as usize * WIDTH + x as usize] =
                    (palette_base + usize::from(pen)) as u16;
            }
        }
    }
}
