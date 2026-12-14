//! Ticket BC2a (#349): the select's tiles are windows onto each fighter's
//! stance pose (ADR-0031). The twelve's stances are drawn from their ROM
//! stance grids in their ROM sprite palettes, trimmed and turned to face
//! left like the busts. The grid table is checked against the recipes
//! without ROMs; the pictures need the local ROM set and skip without it.

use std::path::Path;

use sf_video::art::{Pens, TRANSPARENT};
use sf_video::busts::FIGHTERS;
use sf_video::romset::{load_assets, Assets};
use sf_video::stances::{decode_select_stances, rom_sprite_colours, stance_pens, Stance, STANCE_GRIDS, STANCE_PALETTES};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

const RECIPES: [&str; 12] = [
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/ken.json"),
    include_str!("../../../art/recipes/retsu.json"),
    include_str!("../../../art/recipes/geki.json"),
    include_str!("../../../art/recipes/joe.json"),
    include_str!("../../../art/recipes/mike.json"),
    include_str!("../../../art/recipes/lee.json"),
    include_str!("../../../art/recipes/gen.json"),
    include_str!("../../../art/recipes/birdie.json"),
    include_str!("../../../art/recipes/eagle.json"),
    include_str!("../../../art/recipes/adon.json"),
    include_str!("../../../art/recipes/sagat.json"),
];

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROMs not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).unwrap())
}

#[test]
fn the_stance_grids_are_the_recipes_rom_stances_in_select_order() {
    for (i, text) in RECIPES.iter().enumerate() {
        let recipe: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(recipe["fighter"].as_str().unwrap(), FIGHTERS[i].to_ascii_lowercase());
        let stance = recipe["poses"].as_array().unwrap().iter().find(|p| p["name"] == "stance").unwrap();
        let rom = &stance["rom"];
        let grid = STANCE_GRIDS[i];
        let code = u16::from_str_radix(rom["code"].as_str().unwrap().trim_start_matches("0x"), 16).unwrap();
        assert_eq!(
            (grid.code, grid.large, grid.rows as u64, grid.cols as u64),
            (code, rom["large"].as_bool().unwrap(), rom["rows"].as_u64().unwrap(), rom["cols"].as_u64().unwrap()),
            "{}",
            FIGHTERS[i]
        );
    }
}

/// `pens` in `colours`, trimmed to what they draw, as the stance would hold it.
fn drawn(pens: &Pens, colours: &[u32; 16]) -> (Vec<u32>, usize, usize) {
    let opaque = |x: usize, y: usize| pens.at(x, y) != TRANSPARENT;
    let xs: Vec<usize> = (0..pens.width).filter(|&x| (0..pens.height).any(|y| opaque(x, y))).collect();
    let ys: Vec<usize> = (0..pens.height).filter(|&y| (0..pens.width).any(|x| opaque(x, y))).collect();
    let (x0, x1, y0, y1) = (xs[0], *xs.last().unwrap(), ys[0], *ys.last().unwrap());
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut argb = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            argb.push(if opaque(x, y) { colours[pens.at(x, y) as usize] } else { 0 });
        }
    }
    (argb, w, h)
}

#[test]
fn the_twelve_stances_decode_trimmed_in_their_rom_palettes_facing_left() {
    let Some(a) = assets() else { return };
    let stances = decode_select_stances(&a);
    for i in 0..12 {
        let s = stances[i].as_ref().unwrap_or_else(|| panic!("{} has a stance", FIGHTERS[i]));
        let colours = rom_sprite_colours(&a, STANCE_PALETTES[i]);
        assert!(colours.iter().all(|c| c >> 24 == 0xff), "opaque colours");
        // Facing left: the grid's pens, facing right, mirrored.
        let (argb, w, h) = drawn(&stance_pens(&a, i).mirrored(), &colours);
        assert_eq!((s.width, s.height), (w, h), "{}", FIGHTERS[i]);
        assert_eq!(s.argb, argb, "{}", FIGHTERS[i]);
        // A standing figure: taller than wide, and at least 80 pixels tall.
        assert!(s.height >= 80 && s.height > s.width, "{}: {}x{}", FIGHTERS[i], s.width, s.height);
        // The head is found within the picture.
        assert!(s.head_x() > 4 && s.head_x() < s.width - 4, "{}: head at {}", FIGHTERS[i], s.head_x());
    }
}

#[test]
fn a_zeroed_sprite_region_draws_no_stances() {
    let Some(mut a) = assets() else { return };
    a.gfx3.iter_mut().for_each(|b| *b = 0);
    assert!(decode_select_stances(&a).iter().all(Option::is_none));
}

#[test]
fn an_empty_sprite_region_draws_no_stances_and_no_pose() {
    // No ROMs needed: a sprite region with no tiles at all (a test's or a
    // damaged set's) draws nothing, so the select's tiles show names.
    let assets = Assets {
        maincpu: vec![0; 0x60000],
        gfx1: Vec::new(),
        gfx2: Vec::new(),
        gfx3: Vec::new(),
        gfx4: Vec::new(),
        tilerom: Vec::new(),
        sprite_swaps: Default::default(),
    };
    let pens = Pens::from_grid(&assets.gfx3, &STANCE_GRIDS[0]);
    assert_eq!((pens.width, pens.height), (STANCE_GRIDS[0].width(), STANCE_GRIDS[0].height()));
    assert!(pens.pens.iter().all(|&p| p == TRANSPARENT));
    assert!(stance_pens(&assets, 3).pens.iter().all(|&p| p == TRANSPARENT));
    assert!(decode_select_stances(&assets).iter().all(Option::is_none));
}

#[test]
fn a_stance_from_pens_is_trimmed_mirrored_and_recoloured() {
    // A 4x3 grid of pens: a 2x2 figure with an empty row and column round it.
    let t = TRANSPARENT;
    let pens = Pens { width: 4, height: 3, pens: vec![t, t, t, t, t, 1, 2, t, t, 3, 3, t] };
    let mut colours = [0xff00_0000; 16];
    colours[1] = 0xff11_1111;
    colours[2] = 0xff22_2222;
    colours[3] = 0xff33_3333;
    let s = Stance::from_pens(&pens, &colours).unwrap();
    assert_eq!((s.width, s.height), (2, 2));
    assert_eq!(s.argb, vec![0xff11_1111, 0xff22_2222, 0xff33_3333, 0xff33_3333]);
    assert_eq!(s.mirrored().argb, vec![0xff22_2222, 0xff11_1111, 0xff33_3333, 0xff33_3333]);
    // One colour, or nothing drawn: no picture.
    let flat = Pens { width: 2, height: 1, pens: vec![1, 1] };
    assert!(Stance::from_pens(&flat, &colours).is_none());
    let empty = Pens { width: 2, height: 1, pens: vec![t, t] };
    assert!(Stance::from_pens(&empty, &colours).is_none());
}

#[test]
fn the_head_is_the_middle_of_the_top_rows() {
    // Head two pixels wide at x 6..8 over a wide body: the head's middle is 7.
    let t = TRANSPARENT;
    let (w, h) = (12, 30);
    let mut pens = vec![t; w * h];
    for y in 0..h {
        for x in 0..w {
            let head = y < 18 && (6..8).contains(&x);
            let body = y >= 18;
            if head || body {
                pens[y * w + x] = 1 + (x % 2) as u8;
            }
        }
    }
    let mut colours = [0xff00_0000; 16];
    colours[1] = 0xff11_1111;
    colours[2] = 0xff22_2222;
    let s = Stance::from_pens(&Pens { width: w, height: h, pens }, &colours).unwrap();
    assert_eq!(s.head_x(), 6);
}
