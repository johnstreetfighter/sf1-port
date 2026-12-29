//! Frame rendering: layer composition, scroll, transparency, and sprites,
//! transcribed from sf.cpp @ mame0289 (video_start, draw_sprites,
//! screen_update, get_*_tile_info).

use lifted_video::render::{render_frame, HEIGHT, WIDTH};
use sf_scenario::romset::Assets;
use lifted_video::scene::SceneState;

/// Assets with every region zero-filled except where a test sets bytes.
fn empty_assets() -> Assets {
    Assets {
        maincpu: Vec::new(),
        gfx1: vec![0u8; 128], // 1 sprite-layout tile
        gfx2: vec![0u8; 128],
        gfx3: vec![0u8; 128],
        gfx4: vec![0u8; 16], // 1 char tile
        tilerom: vec![0u8; 0x40000],
        sprite_swaps: Default::default(),
    }
}

fn empty_scene() -> SceneState {
    SceneState {
        videoram: vec![0u8; 0x1000],
        sprites: Vec::new(),
        paletteram: vec![0u8; 0x800],
        bg_scroll: 0,
        fg_scroll: 0,
        active: 0,
        flip_screen: false,
    }
}

fn set_palette_entry(scene: &mut SceneState, index: usize, value: u16) {
    scene.paletteram[2 * index] = (value >> 8) as u8;
    scene.paletteram[2 * index + 1] = value as u8;
}

#[test]
fn disabled_layers_fall_back_to_palette_entry_zero() {
    let assets = empty_assets();
    let mut scene = empty_scene();
    scene.active = 0x00; // bg disabled -> fill pen 0
    set_palette_entry(&mut scene, 0, 0x0f00); // red at max
    let frame = render_frame(&assets, &scene);
    assert_eq!(frame.argb[0], 0xffff0000);
    assert_eq!(frame.argb[WIDTH * HEIGHT - 1], 0xffff0000);
}

/// Screen pixel (0,0) is bitmap (64,16) = text tile (8,2) = videoram word
/// index 2*64+8.
const ORIGIN_WORD: usize = 2 * 64 + 8;

#[test]
fn the_text_layer_draws_char_tiles_from_videoram() {
    let mut assets = empty_assets();
    let mut scene = empty_scene();
    scene.active = 0x08; // tx only
                         // Char tile 0: make pixel (0,0) pen 1 (bit0 at offset 0: byte 0, 0x80).
    assets.gfx4[0] = 0x80;
    // Origin word: code 0, color 2 -> palette index 768 + 2*4 + 1 (2bpp
    // strides the palette by 4 pens per color).
    scene.videoram[2 * ORIGIN_WORD] = 0x20; // word 0x2000 -> color 2, code 0
    scene.videoram[2 * ORIGIN_WORD + 1] = 0x00;
    set_palette_entry(&mut scene, 0, 0x0000);
    set_palette_entry(&mut scene, 768 + 9, 0x0abc);

    let frame = render_frame(&assets, &scene);
    assert_eq!(frame.argb[0], 0xffaabbcc, "tx tile pixel at screen (0,0)");
    // Pen 0 is drawn on the text layer (only pen 3 is transparent):
    // screen (1,0) is the same tile's pixel (1,0) -> color 2 pen 0, palette
    // index 768+8, zero-filled -> black.
    assert_eq!(frame.argb[1], 0xff000000);
    // Screen (8,0) is tile (9,2), word zeroed -> code 0 color 0 pen 0 ->
    // palette index 768, zero-filled -> black.
    assert_eq!(frame.argb[8], 0xff000000);
}

#[test]
fn tx_pen_3_is_transparent_but_other_pens_are_not() {
    let mut assets = empty_assets();
    let mut scene = empty_scene();
    scene.active = 0x08;
    // Char tile 0, pixel (0,0) pen 3 (both planes: byte 0 -> 0x88).
    assets.gfx4[0] = 0x88;
    // pixel (1,0) pen 2 (bit1 only): bit1 at offset 4+x=5 -> byte 0, 0x04.
    assets.gfx4[0] |= 0x04;
    // pixel (2,0) pen 1 (bit0 only): bit0 at offset x=2 -> byte 0, 0x20.
    assets.gfx4[0] |= 0x20;
    set_palette_entry(&mut scene, 0, 0x0111);
    set_palette_entry(&mut scene, 768 + 1, 0x0f0f);
    set_palette_entry(&mut scene, 768 + 2, 0x00f0);

    let frame = render_frame(&assets, &scene);
    assert_eq!(frame.argb[0], 0xff111111, "pen 3 shows the backdrop");
    assert_eq!(frame.argb[1], 0xff00ff00, "pen 2 drawn");
    assert_eq!(frame.argb[2], 0xffff00ff, "pen 1 drawn");
}

/// Two sprite tiles: slot 0 all pen 0, slot 1 all pen 12 (planes 0 and 1,
/// the first half's bytes), and a scene with only sprites on, pen 0 red and
/// pen 12 green in sprite palette 0.
fn two_tiles() -> (Assets, SceneState) {
    let mut assets = empty_assets();
    assets.gfx3 = vec![0u8; 256];
    assets.gfx3[64..128].fill(0xff);
    let mut scene = empty_scene();
    scene.active = 0x80;
    set_palette_entry(&mut scene, 512, 0x0f00);
    set_palette_entry(&mut scene, 512 + 12, 0x00f0);
    (assets, scene)
}

fn sprite_at(code: u16, attribute: u16) -> lifted_video::scene::Sprite {
    use lifted_video::render::{VISAREA_X, VISAREA_Y};
    lifted_video::scene::Sprite { code, attribute, y: (VISAREA_Y + 10) as u16, x: (VISAREA_X + 10) as u16 }
}

/// A facing fix-up draws its tile in place of the sprite's, in the facing
/// it is for only: the sprite's own x-flip bit.
#[test]
fn a_facing_fix_up_draws_its_tile_in_its_facing_only() {
    let (mut assets, mut scene) = two_tiles();
    assets.sprite_swaps = [((0, true), 1)].into_iter().collect();
    let palette = lifted_video::palette::Palette::from_ram(&scene.paletteram);
    let (zero, twelve) = (palette.argb(512), palette.argb(512 + 12));
    assert_ne!(zero, twelve);
    let at = 15 * WIDTH + 15;
    scene.sprites = vec![sprite_at(0, 0)];
    assert_eq!(render_frame(&assets, &scene).argb[at], zero, "facing right: his own tile");
    scene.sprites = vec![sprite_at(0, 0x100)];
    assert_eq!(render_frame(&assets, &scene).argb[at], twelve, "facing left: the fix-up's");
}

/// A sprite whose tile is past the graphics draws nothing.
#[test]
fn a_tile_past_the_graphics_draws_nothing() {
    let (assets, mut scene) = two_tiles();
    let empty = render_frame(&assets, &scene).argb;
    scene.sprites = vec![sprite_at(2, 0)];
    assert_eq!(render_frame(&assets, &scene).argb, empty);
}
