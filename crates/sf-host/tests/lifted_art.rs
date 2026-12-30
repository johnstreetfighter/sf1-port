//! The lifted game draws the new poses of a fighter built as the bank built
//! him (ADR-0050), from the shipped art. Retsu, on either side of a fight on
//! the lifted engine, crouches and punches in his art's pose, and the frame
//! is the one the translation's renderer draws from the same sprites and
//! graphics. The pose shows his art's own pens, in his palette, mirrored on
//! the second side. A fight with no built fighter draws as it does without
//! the art, and a fighter the art has no poses for is refused by name. They
//! need the ROM set and the art pack, and skip without them.

use std::path::Path;

use lifted_engine::config::MatchConfig;

use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{Pose, TournamentFighter};
use lifted_video::scene::Sprite;
use sf_engine::front::FrameInputs;
use sf_host::lifted::direct::{Country, DirectStart, Players};
use sf_host::lifted::{self, LiftedGame};
use sf_video::art::{Art, TRANSPARENT};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const PACK: &str = "../../assets/sf1-port-art";
const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
const RETSU: TournamentFighter = TournamentFighter::Retsu;

/// The shipped art, as the host loads it, and the ROM's graphics.
fn art_from(recipes: &[&str]) -> Option<(sf_video::romset::Assets, Art)> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let pack = sf_video::art_pack::ArtPack::open(Path::new(PACK));
    if pack.is_err() {
        eprintln!("skipping: the art pack is not present");
        return None;
    }
    let rom = sf_video::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads");
    let mut log = sf_host::log::Log::create(&std::env::temp_dir().join("sf1-port-lifted-art.log"));
    let art = sf_host::art::load_from(&rom, recipes, &sf_host::art::REVIEWS, pack, &mut log).expect("the art loads");
    Some((rom, art))
}

fn art() -> Option<(sf_video::romset::Assets, Art)> {
    art_from(&sf_host::art::RECIPES)
}

/// Down held on `side`, with a light punch pressed and let go.
fn crouching_punch(side: PlayerId, t: u32) -> FrameInputs {
    let mut inputs = FrameInputs::default();
    let player = if side == PlayerId::P1 { &mut inputs.p1 } else { &mut inputs.p2 };
    player.directions = [false, false, true, false];
    player.buttons[0] = (4..6).contains(&t);
    inputs
}

/// The lifted frame's scene as the translation's renderer takes it: the
/// sprite list in object RAM, the unused objects below the screen.
fn translation_scene(scene: &lifted_video::scene::SceneState) -> sf_video::scene::SceneState {
    let mut objectram = vec![0u8; 0x2000];
    for e in 0..Sprite::COUNT {
        let sprite = scene.sprites.get(e).copied().unwrap_or(Sprite { y: 0x300, ..Sprite::default() });
        objectram[e * 0x40..e * 0x40 + 8].copy_from_slice(&sprite.to_bytes());
    }
    sf_video::scene::SceneState {
        videoram: scene.videoram.clone(),
        objectram,
        paletteram: scene.paletteram.clone(),
        bg_scroll: scene.bg_scroll,
        fg_scroll: scene.fg_scroll,
        active: scene.active,
        flip_screen: scene.flip_screen,
        bg_page: 0,
        fg_page: 0,
    }
}

/// The sprites drawing `pose`: its cells, in rows of sixteen tiles.
fn in_pose(game: &LiftedGame, pose: &Pose) -> Vec<Sprite> {
    let step = if pose.large { 2 } else { 1 };
    let cells: Vec<u16> = (0..u16::from(pose.rows))
        .flat_map(|r| (0..u16::from(pose.cols)).map(move |c| pose.code + (r * 16 + c) * step))
        .collect();
    game.machine().scene().sprites.into_iter().filter(|s| cells.contains(&s.code)).collect()
}

/// The Kiai Shot's command, with forward held on past the punch.
fn kiai_shot(side: PlayerId, t: u32) -> FrameInputs {
    let mut inputs = FrameInputs::default();
    let player = if side == PlayerId::P1 { &mut inputs.p1 } else { &mut inputs.p2 };
    let forward = (2..24).contains(&t);
    let (right, left) = if side == PlayerId::P1 { (forward, false) } else { (false, forward) };
    player.directions = [right, left, t < 4, false];
    player.buttons[0] = (4..6).contains(&t);
    inputs
}

/// Retsu on `side` of a fight the host seats, stepped on `motion` until
/// one of `names` shows; then its frame is checked: the translation's
/// renderer draws the same from the same sprites and graphics, and the
/// pose shows the art's own pens, in its sprites' palette (his stance's
/// when `his`), facing his foe. The name shown.
fn check_drawn(art: &Art, drawn: &sf_video::romset::Assets, side: PlayerId, motion: fn(PlayerId, u32) -> FrameInputs, names: &[&str], his: bool) -> String {
    let poses = lifted::poses(art, RETSU).expect("his poses");
    let seats = if side == PlayerId::P1 { [Some(RETSU), None] } else { [None, Some(RETSU)] };
    let (mut game, _) = lifted::load_fight_seated(Path::new(ROMS), &VERSUS, seats, art, MatchConfig::faithful()).expect("the fight begins");
    let stance_palette = in_pose(&game, &poses["stance"]).first().expect("he stands in his stance").attribute & 0xf;
    let mut shown = None;
    for t in 0..120 {
        game.step(&motion(side, t));
        shown = names.iter().find_map(|name| {
            let sprites = in_pose(&game, &poses[*name]);
            (!sprites.is_empty()).then_some((*name, sprites))
        });
        if shown.is_some() {
            break;
        }
    }
    let (name, sprites) = shown.unwrap_or_else(|| panic!("{side:?}: none of {names:?} shows"));
    let pose = &poses[name];
    assert!(pose.code as usize >= sf_video::sprite_bank::ROM_SPRITE_TILES, "{name}: a pose of the art's, not the ROM's");

    // The translation's renderer, from the same sprites and graphics.
    let scene = game.machine().scene();
    let picture = game.picture();
    let theirs = sf_video::render::render_frame(drawn, &translation_scene(&scene));
    let differ = picture.argb.iter().zip(&theirs.argb).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "{side:?} {name}: pixels that differ from the translation's picture");

    // The art's own pens, in the sprites' palette, mirrored on the second side.
    let flipped = side == PlayerId::P2;
    assert!(sprites.iter().all(|s| (s.attribute & Sprite::FLIP_X != 0) == flipped), "{side:?} {name}: facing his foe");
    let palette_of = sprites[0].attribute & 0xf;
    assert!(sprites.iter().all(|s| s.attribute & 0xf == palette_of), "{side:?} {name}: in one palette");
    if his {
        assert_eq!(palette_of, stance_palette, "{side:?} {name}: in his own palette");
    }
    let pens = &art.built.iter().find(|(f, p, _)| f == "retsu" && p == name).expect("the pose's pens").2;
    let palette = lifted_video::palette::Palette::from_ram(&scene.paletteram);
    let left = sprites.iter().map(|s| usize::from(s.x)).min().unwrap() - lifted_video::render::VISAREA_X;
    let top = sprites.iter().map(|s| usize::from(s.y)).min().unwrap() - lifted_video::render::VISAREA_Y;
    let want = if flipped { pens.mirrored() } else { pens.clone() };
    // Mirrored, the grid's cells turn about the grid's width, wider than
    // the pose's own; a cell is as wide as its sprites draw it (the blast's
    // one 32-pixel sprite draws a frame its pose keeps as small tiles).
    let cell = if sprites[0].attribute & Sprite::LARGE != 0 { 32 } else { 16 };
    let grid_width = usize::from(pose.cols) * cell;
    let left = if flipped { left + grid_width - want.width } else { left };
    let mut lit = 0;
    for y in 0..want.height {
        for x in 0..want.width {
            let pen = want.at(x, y);
            if pen == TRANSPARENT {
                continue;
            }
            let expect = palette.argb(512 + usize::from(palette_of) * 16 + usize::from(pen));
            assert_eq!(picture.argb[(top + y) * lifted_video::render::WIDTH + left + x], expect, "{side:?} {name} at ({x}, {y})");
            lit += 1;
        }
    }
    assert!(lit >= 16, "{side:?} {name}: the pose shows ({lit} pixels)");
    name.to_owned()
}

#[test]
fn retsu_s_crouching_punch_draws_as_the_translation_draws_it_on_both_sides() {
    let Some((rom, art)) = art() else { return };
    let drawn = rom.with_sprite_bank(&art.bank);
    for side in [PlayerId::P1, PlayerId::P2] {
        check_drawn(&art, &drawn, side, crouching_punch, &["crouching_punch_1"], true);
    }
}

#[test]
fn the_kiai_shot_s_blast_draws_as_the_translation_draws_it_on_both_sides() {
    let Some((rom, art)) = art() else { return };
    let drawn = rom.with_sprite_bank(&art.bank);
    let blasts: Vec<String> = (1..=6).map(|n| format!("kiai_blast_{n}")).collect();
    let blasts: Vec<&str> = blasts.iter().map(String::as_str).collect();
    for side in [PlayerId::P1, PlayerId::P2] {
        check_drawn(&art, &drawn, side, kiai_shot, &blasts, false);
    }
}

/// Seated by no one, the fighters are the ROM's: the art's tiles are there
/// and change nothing drawn.
#[test]
fn with_no_built_fighter_the_art_changes_no_picture() {
    let Some((_, art)) = art() else { return };
    let (mut plain, _) = lifted::load_fight(Path::new(ROMS), &VERSUS, MatchConfig::faithful()).expect("the fight begins");
    let (mut with_art, _) = lifted::load_fight_seated(Path::new(ROMS), &VERSUS, [None, None], &art, MatchConfig::faithful()).expect("the fight begins");
    for t in 0..240 {
        let mut inputs = crouching_punch(PlayerId::P1, t % 60);
        inputs.p2.directions = [t % 90 < 45, false, false, false];
        plain.step(&inputs);
        with_art.step(&inputs);
        assert!(plain.picture().argb == with_art.picture().argb, "frame {t} differs");
    }
}

/// A fighter whose recipe is missing has no poses in the art, and is not
/// seated: the error names him.
#[test]
fn a_fighter_the_art_has_no_poses_for_is_refused_by_name() {
    let recipes: Vec<&str> = sf_host::art::RECIPES.iter().copied().filter(|r| !r.contains("\"fighter\": \"retsu\"")).collect();
    let Some((_, art)) = art_from(&recipes) else { return };
    let why = lifted::load_fight_seated(Path::new(ROMS), &VERSUS, [Some(RETSU), None], &art, MatchConfig::faithful()).err().expect("he is refused");
    assert!(why.contains("Retsu"), "{why}");
}

/// Forward held on P1 to walk into P2, a heavy punch pressed on frame 60.
fn walk_in_and_throw(t: u32) -> FrameInputs {
    let mut inputs = FrameInputs::default();
    inputs.p1.directions = [t < 66, false, false, false];
    inputs.p1.buttons[2] = (60..62).contains(&t);
    inputs
}

/// Under throws, Ryu throws Ken with his art's throw: its own poses show,
/// where the throw of the ROM's poses alone shows none of them.
#[test]
fn ryu_throws_with_his_art_s_throw() {
    let Some((_, art)) = art() else { return };
    let throws = MatchConfig::faithful().with_throws(true);
    let poses = lifted::poses(&art, TournamentFighter::Ryu).expect("his poses");
    let moves = lifted::throw_moves(&art, TournamentFighter::Ryu).expect("his throw");
    // The poses of his throw that are the art's own, not the ROM's.
    let names: Vec<&str> = moves.throw.iter().map(|(name, _)| name.as_str())
        .filter(|name| poses[*name].code as usize >= sf_video::sprite_bank::ROM_SPRITE_TILES).collect();
    assert!(!names.is_empty(), "his throw has poses of the art's own");
    let shows = |game: &mut LiftedGame| {
        (0..160).any(|t| {
            game.step(&walk_in_and_throw(t));
            names.iter().any(|name| !in_pose(game, &poses[*name]).is_empty())
        })
    };
    let (mut drawn, _) = lifted::load_fight_seated(Path::new(ROMS), &VERSUS, [None, None], &art, throws).expect("the fight begins");
    assert!(shows(&mut drawn), "one of {names:?} shows");
    let (mut plain, _) = lifted::load_fight(Path::new(ROMS), &VERSUS, throws).expect("the fight begins");
    assert!(!shows(&mut plain), "the ROM's throw shows none of the art's poses");
}
