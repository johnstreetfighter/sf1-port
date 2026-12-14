//! Ticket #353: a facing fix-up swaps a sprite tile for another only when
//! the sprite faces the way its rule names. The facing is the sprite's own
//! x-flip bit (0x100): a flipped screen turns the whole picture half a turn,
//! which keeps the fighter's handedness, so it changes nothing here. Built
//! on blank graphics, so it runs without the ROMs.

use sf_video::render::{capture_sprite_pose, render_frame, VISAREA_X, VISAREA_Y};
use sf_video::romset::Assets;
use sf_video::scene::SceneState;
use sf_video::sprite_bank::{SpriteBank, ROM_SPRITE_TILES};

fn blank_graphics() -> Assets {
    Assets {
        maincpu: Vec::new(),
        gfx1: vec![0; 128],
        gfx2: vec![0; 128],
        gfx3: vec![0xff; ROM_SPRITE_TILES * 128],
        gfx4: vec![0; 16],
        tilerom: vec![0; 0x20000],
        sprite_swaps: Default::default(),
    }
}

const PLAIN: u16 = 0x3800;
const FIXED: u16 = 0x3801;

/// A scene with one small sprite of `code` at the top-left of the visible
/// area, sprite palette 0 pen p a grey of level p.
fn scene(code: u16, attr: u16, flip_screen: bool) -> SceneState {
    let mut objectram = vec![0u8; 0x2000];
    for e in 0..128 {
        objectram[e * 0x40 + 4..e * 0x40 + 6].copy_from_slice(&0x0300u16.to_be_bytes());
    }
    let (x, y) = if flip_screen { (496 - VISAREA_X, 240 - VISAREA_Y) } else { (VISAREA_X, VISAREA_Y) };
    for (i, w) in [code, attr, y as u16, x as u16].iter().enumerate() {
        objectram[2 * i..2 * i + 2].copy_from_slice(&w.to_be_bytes());
    }
    let mut paletteram = vec![0u8; 2048];
    for p in 0..16u16 {
        let v = (p << 8) | (p << 4) | p;
        paletteram[2 * (512 + p as usize)..2 * (512 + p as usize) + 2].copy_from_slice(&v.to_be_bytes());
    }
    SceneState {
        videoram: vec![0; 0x1000],
        objectram,
        paletteram,
        bg_scroll: 0,
        fg_scroll: 0,
        active: 0x80,
        flip_screen,
        bg_page: 0,
        fg_page: 0,
    }
}

/// The plain tile draws pen 1 on its left half and pen 2 on its right; the
/// fixed one pen 3 everywhere.
fn graphics(fix_when_flipped: bool) -> Assets {
    let mut bank = SpriteBank::new();
    bank.put(PLAIN, &std::array::from_fn(|_| std::array::from_fn(|x| if x < 8 { 1 } else { 2 })));
    bank.put(FIXED, &[[3; 16]; 16]);
    bank.swap(PLAIN, fix_when_flipped, FIXED);
    blank_graphics().with_sprite_bank(&bank)
}

fn grey(level: u32) -> u32 {
    0xff00_0000 | ((level * 0x11) << 16) | ((level * 0x11) << 8) | (level * 0x11)
}

fn first_row(assets: &Assets, scene: &SceneState) -> Vec<u32> {
    render_frame(assets, scene).argb[..16].to_vec()
}

#[test]
fn a_swap_draws_its_tile_only_in_the_facing_it_names() {
    let unflipped = graphics(false);
    assert_eq!(first_row(&unflipped, &scene(PLAIN, 0, false)), vec![grey(3); 16], "facing right: fixed");
    let mut left = vec![grey(2); 8];
    left.extend([grey(1); 8]);
    assert_eq!(first_row(&unflipped, &scene(PLAIN, 0x100, false)), left, "facing left: as drawn");

    let flipped = graphics(true);
    let mut right = vec![grey(1); 8];
    right.extend([grey(2); 8]);
    assert_eq!(first_row(&flipped, &scene(PLAIN, 0, false)), right, "facing right: as drawn");
    assert_eq!(first_row(&flipped, &scene(PLAIN, 0x100, false)), vec![grey(3); 16], "facing left: fixed");
}

#[test]
fn a_flipped_screen_keeps_the_sprites_own_facing() {
    let assets = graphics(false);
    // The flipped screen moves the sprite back to the top-left corner.
    assert_eq!(first_row(&assets, &scene(PLAIN, 0, true)), vec![grey(3); 16], "unflipped sprite, flipped screen");
    let row = first_row(&assets, &scene(PLAIN, 0x100, true));
    assert!(row.iter().all(|&p| p == grey(1) || p == grey(2)), "flipped sprite, flipped screen: {row:x?}");
}

#[test]
fn trails_copy_the_swapped_tile_too() {
    let assets = graphics(false);
    let pose = capture_sprite_pose(&assets, &scene(PLAIN, 0, false), 0, 1);
    assert_eq!(pose.len(), 1);
    assert!(pose[0].pixels.iter().all(|&p| p == 4), "pen 3 as the trail's pen 4");
}

#[test]
fn graphics_without_a_bank_swap_nothing() {
    let mut bank = SpriteBank::new();
    bank.put(PLAIN, &[[1; 16]; 16]);
    let assets = blank_graphics().with_sprite_bank(&bank);
    assert!(assets.sprite_swaps.is_empty());
    assert_eq!(first_row(&assets, &scene(PLAIN, 0, false)), vec![grey(1); 16]);
}

