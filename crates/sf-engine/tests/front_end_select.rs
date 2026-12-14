//! Ticket #155 (`FE5`): the portrait select finished.
//!
//! Pixel-asserting tests of the select through the headless game session,
//! no window: the twelve VS-screen busts decoded from the ROM, drawn 1:1
//! (and the fighters' names where a damaged tile set leaves no bust),
//! Local's VS layout with both players' busts and two flashing cursors,
//! Arcade's one cursor, the greyed tiles of Arcade, the Classic Competitive
//! ban list and Faithful 1987, the mirror rule, and Faithful 1987's Local reaching the
//! two-country screen as Ryu against Ken. Local ROMs only; each test skips
//! without them.

#[path = "support/select.rs"]
mod select;

use std::path::Path;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::fighter::{P1_STRUCT, P2_STRUCT};
use sf_engine::front::cabinet::flow_position;
use sf_engine::front::select::{bonus_colours, SelectArt, SelectScreen};
use sf_engine::front::{FrameInputs, FrameOutput, GameSession, Transition};
use sf_engine::roster::{BonusChallenger, RosterFighter, TournamentFighter};
use sf_video::art::{load_art_from, Art, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::busts::{decode_busts, decode_select_busts, Bust};
use sf_video::compositor::{ink, small_glyph, RomFont};
use sf_video::decode::decode_char_tile;
use sf_video::render::{Frame, WIDTH};
use sf_video::romset::{load_assets, Assets};
use sf_video::stances::{decode_select_stances, Stance};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 11] = [
    include_str!("../../../art/recipes/ryu.json"),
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
const REVIEWS: [&str; 11] = [
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/retsu.json"),
    include_str!("../../../art/review/geki.json"),
    include_str!("../../../art/review/joe.json"),
    include_str!("../../../art/review/mike.json"),
    include_str!("../../../art/review/lee.json"),
    include_str!("../../../art/review/gen.json"),
    include_str!("../../../art/review/birdie.json"),
    include_str!("../../../art/review/eagle.json"),
    include_str!("../../../art/review/adon.json"),
    include_str!("../../../art/review/sagat.json"),
];

fn art(a: &Assets) -> Option<Art> {
    let pack = ArtPack::open(Path::new(PACK)).ok()?;
    load_art_from(a, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) }).ok()
}

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn tap(s: &mut GameSession, input: FrameInputs) -> FrameOutput {
    let out = s.step(input);
    s.step(idle());
    out
}

const RIGHT: usize = 0;
const LEFT: usize = 1;
const DOWN: usize = 2;
const UP: usize = 3;

fn p1(dir: usize) -> FrameInputs {
    with(|i| i.p1.directions[dir] = true)
}

fn p2(dir: usize) -> FrameInputs {
    with(|i| i.p2.directions[dir] = true)
}

fn p1_lp() -> FrameInputs {
    with(|i| i.p1.buttons[0] = true)
}

fn p2_lp() -> FrameInputs {
    with(|i| i.p2.buttons[0] = true)
}

fn p1_lk() -> FrameInputs {
    with(|i| i.p1.buttons[3] = true)
}

/// The two layouts' geometry.
fn local_layout() -> SelectScreen {
    SelectScreen::local(&MatchConfig::default(), &TournamentFighter::ALL)
}

fn arcade_layout() -> SelectScreen {
    SelectScreen::arcade(&MatchConfig::default(), &TournamentFighter::ALL)
}

/// Power-on, 200 attract frames, Start, then Multi Player, Local (`local`)
/// or Single Player, Arcade.
fn to_select(a: Assets, config: MatchConfig, local: bool) -> (GameSession, Frame) {
    let loaded_art = art(&a);
    let mut s = GameSession::new(a, config);
    if let Some(art) = &loaded_art {
        s = s.with_sprite_bank(&art.bank).with_player_tables(&art.catalogues);
    }
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    if local {
        tap(&mut s, p1(DOWN));
    }
    tap(&mut s, with(|i| i.menu.confirm = true));
    let out = tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(out.screen, "select");
    (s, out.frame)
}

fn px(frame: &Frame, x: usize, y: usize) -> u32 {
    frame.argb[y * WIDTH + x]
}

/// The tiles' normal and greyed borders and the Faithful 1987 cursors.
struct Colors {
    gold: u32,
    faithful_p1: u32,
    faithful_p2: u32,
    grey: u32,
}

fn colors(a: &Assets) -> Colors {
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    Colors {
        gold: font.pen(ink::GOLD_A, 2),
        faithful_p1: font.pen(ink::YELLOW, 0),
        faithful_p2: font.pen(ink::P2_BLUE, 2),
        grey: font.pen(ink::DIM, 2),
    }
}

/// The colour of tile `slot`'s outer border (top edge, a third along).
fn border(frame: &Frame, layout: &SelectScreen, slot: usize) -> u32 {
    let (x, y, _, _) = layout.tile_rect(slot);
    px(frame, x + 15, y)
}

const BRIGHT_BRACKETS: [u32; 2] = [0xff5a_81ff, 0xffff_634f];
const DIM_BRACKETS: [u32; 2] = [0xff34_4d94, 0xff94_3b3e];
const ARRIVAL_BRACKETS: [u32; 2] = [0xffeb_f3ff, 0xffff_f0e8];
const LABEL_INK: [u32; 2] = [0xff24_48db, 0xffd9_2d25];
const LABEL_OUTLINE: [u32; 2] = [0xffb7_cbff, 0xffff_c4af];

fn assert_label(frame: &Frame, layout: &SelectScreen, slot: usize, side: usize, shared: bool) {
    let (x, y, w, _) = layout.tile_rect(slot);
    let center = x + if shared { [11, 35][side] } else { w / 2 };
    let digit = center - [5, 7][side];
    let letter = center + 1;
    for glyph in [digit, letter] {
        assert_eq!(px(frame, glyph, y - 1), LABEL_INK[side]);
        assert_eq!(px(frame, glyph, y - 2), LABEL_OUTLINE[side]);
    }
}

fn assert_cursor(
    out: &FrameOutput,
    layout: &SelectScreen,
    slot: usize,
    side: usize,
    shared: bool,
    locked: bool,
) {
    let (x, y, w, h) = layout.tile_rect(slot);
    let bright = locked || out.sound_frame % 30 < 15;
    let color = if bright { BRIGHT_BRACKETS[side] } else { DIM_BRACKETS[side] };
    for (corner, visible) in [(x + 2, !shared || side == 0), (x + w - 3, !shared || side == 1)] {
        if visible {
            assert_eq!(
                px(&out.frame, corner, y + h - 3),
                color,
                "player {}, frame {}",
                side + 1,
                out.sound_frame
            );
        }
    }
    assert_label(&out.frame, layout, slot, side, shared);
}

fn assert_moving_cursor(out: &FrameOutput, layout: &SelectScreen, slot: usize, side: usize, shared: bool) {
    let (x, y, w, h) = layout.tile_rect(slot);
    for (corner, visible) in [(x + 4, !shared || side == 0), (x + w - 5, !shared || side == 1)] {
        if visible {
            assert_eq!(px(&out.frame, corner, y + h - 3), ARRIVAL_BRACKETS[side]);
        }
    }
    assert_label(&out.frame, layout, slot, side, shared);
}

/// Whether `text` is drawn from pixel (`x`, `y`) in the ROM's 8x8 font in
/// text colour `color` (glyph pixels only).
fn text_at(frame: &Frame, a: &Assets, x: usize, y: usize, text: &str, color: u8) -> bool {
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    text.chars().enumerate().all(|(i, ch)| {
        let Some(code) = small_glyph(ch) else { return true };
        let tile = decode_char_tile(&a.gfx4, code as usize);
        (0..8).all(|ty| {
            (0..8).all(|tx| tile[ty][tx] == 3 || px(frame, x + 8 * i + tx, y + ty) == font.pen(color, tile[ty][tx]))
        })
    })
}

/// The number of colours inside tile `slot`.
fn tile_colours(frame: &Frame, layout: &SelectScreen, slot: usize) -> usize {
    let (x, y, w, h) = layout.tile_rect(slot);
    let set: std::collections::BTreeSet<u32> = (y + 2..y + h - 2)
        .flat_map(|yy| (x + 2..x + w - 2).map(move |xx| (xx, yy)))
        .map(|(xx, yy)| px(frame, xx, yy))
        .collect();
    set.len()
}

/// Whether `side`'s large frame shows `bust` whole, pixel for pixel,
/// centred inside the frame's two-pixel border.
fn panel_shows(frame: &Frame, layout: &SelectScreen, side: usize, bust: &Bust) -> bool {
    let (x, y, w, h) = layout.panel_rect(side);
    let (ox, oy) = (x + 2 + (w - 4 - bust.width) / 2, y + 2 + (h - 4 - bust.height) / 2);
    bust.argb
        .iter()
        .enumerate()
        .all(|(i, &p)| px(frame, ox + i % bust.width, oy + i / bust.width) == p)
}

#[test]
fn the_busts_and_stances_decode_from_the_rom_face_one_way_and_a_damaged_set_shows_names() {
    let Some(a) = assets() else { return };
    // All twelve decode; Ryu, drawn on the VS screen's left facing right,
    // is mirrored to face left like the other eleven.
    let select = decode_select_busts(&a);
    let as_drawn = decode_busts(&a);
    for i in 0..12 {
        let (s, d) = (select[i].as_ref().unwrap(), as_drawn[i].as_ref().unwrap());
        let expect = if i == 0 { d.mirrored().argb } else { d.argb.clone() };
        assert_eq!(s.argb, expect, "{:?}", TournamentFighter::ALL[i]);
    }
    // Arcade: every tile a picture; the large frame shows Ryu whole, 1:1.
    let (arcade, local) = (arcade_layout(), local_layout());
    let (_, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::default(), false);
    for slot in 0..12 {
        assert!(tile_colours(&frame, &arcade, slot) > 8, "tile {slot} shows its bust");
    }
    assert!(panel_shows(&frame, &arcade, 0, select[0].as_ref().unwrap()));
    // Local: both players' busts, whole and 1:1, P1's mirrored to face P2;
    // the tiles are windows onto the stances (ADR-0031), not the busts.
    let (_, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::default(), true);
    let stances = decode_select_stances(&a);
    for slot in 0..12 {
        assert!(tile_shows_stance(&frame, &local, slot, stances[slot].as_ref().unwrap()), "tile {slot} shows the stance");
    }
    assert!(panel_shows(&frame, &local, 0, &select[0].as_ref().unwrap().mirrored()), "P1 Ryu");
    assert!(panel_shows(&frame, &local, 1, select[1].as_ref().unwrap()), "P2 Ken");

    // A damaged tile set: the background tiles zeroed, so every bust draws
    // nothing and fails to decode; the large frames name the fighters.
    let mut damaged = load_assets(ROMS, MANIFEST).unwrap();
    damaged.gfx1.iter_mut().for_each(|b| *b = 0);
    assert!(decode_select_busts(&damaged).iter().all(Option::is_none));
    let (_, frame) = to_select(damaged, MatchConfig::default(), true);
    for (side, name) in ["RYU", "KEN"].into_iter().enumerate() {
        let (x, y, w, h) = local.panel_rect(side);
        assert!(text_at(&frame, &a, x + (w - 8 * name.len()) / 2, y + h / 2 - 4, name, ink::BLUE), "frame {side} shows {name}");
    }
    // A damaged sprite set: every stance draws nothing; each Local tile
    // shows its fighter's name (as much of it as the tile holds).
    let mut damaged = load_assets(ROMS, MANIFEST).unwrap();
    damaged.gfx3.iter_mut().for_each(|b| *b = 0);
    assert!(decode_select_stances(&damaged).iter().all(Option::is_none));
    let (_, frame) = to_select(damaged, MatchConfig::default(), true);
    for slot in 0..12 {
        let name: String = TournamentFighter::ALL[slot].name().to_ascii_uppercase().chars().take(5).collect();
        let (x, y) = local.name_origin(slot);
        assert!(text_at(&frame, &a, x, y, &name, ink::BLUE), "tile {slot} shows {name}");
    }
}

/// Whether tile `slot` is a window onto `stance` (ADR-0031): centred across
/// on the head, the stance's top two pixels below the tile's inside edge;
/// where the stance draws nothing, black.
fn tile_shows_stance(frame: &Frame, layout: &SelectScreen, slot: usize, stance: &Stance) -> bool {
    let (x, y, w, h) = layout.tile_rect(slot);
    let (iw, ih) = (w - 2, h - 2);
    let sx = stance.head_x() as isize - iw as isize / 2;
    // The cursors' brackets cover the corners and their labels the top:
    // check the middle half across, below the labels.
    (12..ih * 3 / 4).all(|dy| {
        (iw / 4..iw * 3 / 4).all(|dx| {
            let (at_x, at_y) = (sx + dx as isize, dy as isize - 2);
            let inside = at_x >= 0 && at_y >= 0 && (at_x as usize) < stance.width && (at_y as usize) < stance.height;
            let want = if inside { stance.argb[at_y as usize * stance.width + at_x as usize] } else { 0 };
            let want = if want >> 24 == 0 { 0xff00_0000 } else { want };
            px(frame, x + 1 + dx, y + 1 + dy) == want
        })
    })
}


#[test]
fn local_shows_both_busts_and_two_cursors_that_move_at_once_share_tiles_lock_and_unlock() {
    let Some(a) = assets() else { return };
    let c = colors(&a);
    let busts = decode_select_busts(&a);
    let bust = |f: TournamentFighter| busts[TournamentFighter::ALL.iter().position(|&g| g == f).unwrap()].as_ref().unwrap();
    let l = local_layout();
    let (mut s, frame) = to_select(a, MatchConfig::default(), true);
    // P1 starts on Ryu (blue), P2 on Ken (red).
    assert_label(&frame, &l, 0, 0, false);
    assert_label(&frame, &l, 1, 1, false);
    // Both move on one frame: P1 right onto Ken, P2 down onto Gen; each
    // side's frame shows its own fighter.
    let out = tap(&mut s, with(|i| {
        i.p1.directions[RIGHT] = true;
        i.p2.directions[DOWN] = true;
    }));
    assert_eq!(out.transition, Some(Transition::CursorMoved));
    assert_moving_cursor(&out, &l, 1, 0, false);
    assert_moving_cursor(&out, &l, 7, 1, false);
    assert!(!panel_shows(&out.frame, &l, 0, &bust(TournamentFighter::Ken).mirrored()));
    assert!(!panel_shows(&out.frame, &l, 1, bust(TournamentFighter::Gen)));
    for _ in 0..3 { s.step(idle()); }
    let out = s.step(idle());
    assert_cursor(&out, &l, 1, 0, false, false);
    assert_cursor(&out, &l, 7, 1, false, false);
    assert_eq!(border(&out.frame, &l, 0), c.gold);
    assert!(panel_shows(&out.frame, &l, 0, &bust(TournamentFighter::Ken).mirrored()));
    assert!(panel_shows(&out.frame, &l, 1, bust(TournamentFighter::Gen)));
    // Both on Gen: the blue left and red right keep their own labels.
    let out = tap(&mut s, p1(DOWN));
    assert_moving_cursor(&out, &l, 7, 0, true);
    assert_cursor(&out, &l, 7, 1, true, false);
    assert!(panel_shows(&out.frame, &l, 1, bust(TournamentFighter::Gen)));
    let (x, y, w, h) = l.tile_rect(7);
    let rails = (
        px(&out.frame, x + w / 2 - 1, y + h - 1),
        px(&out.frame, x + w / 2, y + h - 1),
    );
    assert_eq!(rails, (0xff13_1d46, 0xff45_1c21));
    for _ in 0..3 { s.step(idle()); }
    assert!(panel_shows(&s.step(idle()).frame, &l, 0, &bust(TournamentFighter::Gen).mirrored()));
    for _ in 0..30 {
        let out = s.step(idle());
        assert_cursor(&out, &l, 7, 0, true, false);
        assert_cursor(&out, &l, 7, 1, true, false);
    }

    // Locking just 1P leaves its own brackets bright through 2P's dim phase.
    let locked = select::confirm_fighter(&mut s, p1_lp(), tap);
    assert_eq!(locked.transition, Some(Transition::Picked(TournamentFighter::Gen.into())));
    let (panel_x, panel_y, panel_w, _) = l.panel_rect(0);
    for y in panel_y + 2..panel_y + 7 {
        for x in [panel_x, panel_x + 1, panel_x + panel_w - 2, panel_x + panel_w - 1] {
            assert_eq!(px(&locked.frame, x, y), 0xffca_d8ff);
        }
    }
    for _ in 0..30 {
        let out = s.step(idle());
        assert_cursor(&out, &l, 7, 0, true, true);
        assert_cursor(&out, &l, 7, 1, true, false);
    }
    let unlocked = tap(&mut s, p1_lk());
    assert_eq!(unlocked.transition, Some(Transition::Unpicked));
    assert_cursor(&unlocked, &l, 7, 0, true, false);
    tap(&mut s, p1(LEFT)); // P1 to Lee
    // P1 locks Lee: P1's stick no longer moves; back unlocks it.
    assert_eq!(select::confirm_fighter(&mut s, p1_lp(), tap).transition, Some(Transition::Picked(TournamentFighter::Lee.into())));
    assert_eq!(tap(&mut s, p1(RIGHT)).transition, None);
    assert_cursor(&s.step(idle()), &l, 6, 0, false, true);
    assert_eq!(tap(&mut s, p1_lk()).transition, Some(Transition::Unpicked));
    assert_eq!(tap(&mut s, p1(UP)).transition, Some(Transition::CursorMoved)); // to Ryu
    // P2 locks Gen, then P1 locks Ryu: the screen moves on at once.
    assert_eq!(select::confirm_fighter(&mut s, p2_lp(), tap).transition, Some(Transition::Picked(TournamentFighter::Gen.into())));
    let out = select::confirm_fighter(&mut s, p1_lp(), GameSession::step);
    assert_eq!(out.transition, Some(Transition::Fighters(TournamentFighter::Ryu.into(), TournamentFighter::Gen.into())));
    assert_eq!(out.screen, "drive");
}

#[test]
fn arcade_has_one_cursor() {
    let Some(a) = assets() else { return };
    let l = arcade_layout();
    let (mut s, _) = to_select(a, MatchConfig::default(), false);
    // Either stick drives the one blue 1P cursor.
    let out = tap(&mut s, p2(RIGHT));
    assert_eq!(out.transition, Some(Transition::CursorMoved));
    assert_moving_cursor(&out, &l, 1, 0, false);
    for slot in 0..12 {
        let (x, y, w, h) = l.tile_rect(slot);
        let corner = px(&out.frame, x + w - 3, y + h - 3);
        assert!(![BRIGHT_BRACKETS[1], DIM_BRACKETS[1]].contains(&corner), "red cursor at slot {slot}");
    }
}

#[test]
fn greyed_tiles_for_arcade_the_ban_list_and_faithful_1987_are_skipped() {
    let Some(a) = assets() else { return };
    let c = colors(&a);
    let caption = |frame: &Frame, l: &SelectScreen, slot: usize| {
        let (x, y, w, h) = l.tile_rect(slot);
        text_at(frame, &a, x + w - 2 - 32, y + h - 10, "SF1", ink::YELLOW)
    };
    // Arcade with the art pack: all twelve tiles open, none greyed.
    let arcade = arcade_layout();
    let (_, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::default(), false);
    for slot in 0..12 {
        assert_ne!(border(&frame, &arcade, slot), c.grey, "arcade tile {slot} open");
        assert!(!caption(&frame, &arcade, slot), "no SF1+ caption on open tile {slot}");
    }
    // Arcade without the art pack: the ten bosses greyed with the yellow
    // caption SF1+.
    let arcade_no_art = SelectScreen::arcade(&MatchConfig::default(), &[]);
    for slot in 0..2 {
        assert!(!arcade_no_art.greyed(slot));
    }
    for slot in 2..12 {
        assert!(arcade_no_art.greyed(slot), "boss tile {slot}");
    }
    // Arcade under Faithful 1987: only Ryu open; Ken and the ten bosses
    // greyed with no caption.
    let faithful = MatchConfig::from_preset(RulesetPreset::Faithful1987);
    let (_, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), faithful, false);
    assert_ne!(border(&frame, &arcade, 0), c.grey, "Ryu open in Faithful 1987 Arcade");
    for slot in 1..12 {
        assert_eq!(border(&frame, &arcade, slot), c.grey, "tile {slot} greyed in Faithful 1987 Arcade");
        assert!(!caption(&frame, &arcade, slot));
    }

    // Classic Competitive with the Standard Tournament format chosen (it has
    // no ban list by default) and Balanced roster on, so Ryu's own rule
    // (banned for P1 while it is off) does not apply: Sagat banned for both
    // sides, greyed with no caption; the cursors skip him.
    let local = local_layout();
    let mut competitive = MatchConfig::from_preset(RulesetPreset::ClassicCompetitive).with_balanced_roster(true);
    competitive.roster.ban = sf_engine::roster::BanFormat::StandardTournament;
    let (mut s, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), competitive, true);
    assert_eq!(border(&frame, &local, 11), c.grey);
    assert!(!caption(&frame, &local, 11), "no caption on a banned tile");
    for slot in 0..11 {
        assert_ne!(border(&frame, &local, slot), c.grey);
    }
    for d in [DOWN, RIGHT, RIGHT, RIGHT, RIGHT] {
        tap(&mut s, p1(d)); // to Adon, beside Sagat
    }
    assert_eq!(tap(&mut s, p1(RIGHT)).transition, None, "Sagat skipped");

    // Faithful 1987: only Ryu and Ken; P1 is Ryu and P2 Ken, as the 1987
    // game binds them; the bosses greyed with no caption.
    let faithful = MatchConfig::from_preset(RulesetPreset::Faithful1987);
    let (mut s, frame) = to_select(load_assets(ROMS, MANIFEST).unwrap(), faithful, true);
    assert_eq!(border(&frame, &local, 0), c.faithful_p1);
    assert_eq!(border(&frame, &local, 1), c.faithful_p2);
    for _ in 0..30 {
        let out = s.step(idle());
        assert_eq!(border(&out.frame, &local, 0), c.faithful_p1);
        assert_eq!(border(&out.frame, &local, 1), c.faithful_p2);
    }
    for slot in 2..12 {
        assert_eq!(border(&frame, &local, slot), c.grey);
        assert!(!caption(&frame, &local, slot));
    }
    assert_eq!(tap(&mut s, p1(RIGHT)).transition, None, "P1 is Ryu");
    assert_eq!(tap(&mut s, p2(LEFT)).transition, None, "P2 is Ken");
}

#[test]
fn a_mirror_match_is_offered_only_where_the_ladder_report_found_it_clean() {
    let Some(a) = assets() else { return };
    let l = local_layout();
    let (mut s, _) = to_select(a, MatchConfig::default(), true);
    // With Joe on his 1987 player table (SP4 + SP13), his mirror ban is
    // gone: P1 locks Joe, P2 lands on Joe (sharing his tile) and locks Joe
    // too, and the fight runs clean.
    for _ in 0..4 {
        tap(&mut s, p1(RIGHT));
    }
    assert_eq!(select::confirm_fighter(&mut s, p1_lp(), tap).transition, Some(Transition::Picked(TournamentFighter::Joe.into())));
    tap(&mut s, p2(RIGHT)); // Retsu
    tap(&mut s, p2(RIGHT)); // Geki
    let out = tap(&mut s, p2(RIGHT)); // onto Joe
    assert_eq!(out.transition, Some(Transition::CursorMoved));
    assert_cursor(&out, &l, 4, 0, true, true);
    assert_moving_cursor(&out, &l, 4, 1, true);
    let out = select::confirm_fighter(&mut s, p2_lp(), GameSession::step);
    assert_eq!(out.transition, Some(Transition::Fighters(TournamentFighter::Joe.into(), TournamentFighter::Joe.into())));
    // Ryu's mirror is clean too: both may lock Ryu.
    let (mut s, _) = to_select(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::default(), true);
    select::confirm_fighter(&mut s, p1_lp(), tap);
    tap(&mut s, p2(LEFT));
    let out = select::confirm_fighter(&mut s, p2_lp(), GameSession::step);
    assert_eq!(out.transition, Some(Transition::Fighters(TournamentFighter::Ryu.into(), TournamentFighter::Ryu.into())));
}

#[test]
fn without_the_art_pack_the_ten_bosses_are_greyed_out_on_every_select_with_a_log_note_and_ryu_and_ken_still_play() {
    let Some(a) = assets() else { return };
    let c = colors(&a);
    let local = local_layout();
    // Local without `with_player_tables`: all ten bosses greyed out and
    // skipped by both cursors, the log explains why, and Ryu vs Ken still
    // plays a clean fight.
    let mut s = GameSession::new(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::default());
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, p1(DOWN));
    tap(&mut s, with(|i| i.menu.confirm = true));
    let out = tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(out.screen, "select");
    for slot in 0..2 {
        assert_ne!(border(&out.frame, &local, slot), c.grey);
    }
    for slot in 2..12 {
        assert_eq!(border(&out.frame, &local, slot), c.grey, "boss tile {slot} greyed without art pack");
    }
    let log = s.take_log();
    assert!(
        log.iter().any(|l| l.contains("Retsu") && l.contains("Sagat") && l.contains("greyed out")),
        "log explains why the bosses are greyed out: {log:?}"
    );
    assert_eq!(tap(&mut s, p1(DOWN)).transition, None, "second row skipped");
    select::confirm_fighter(&mut s, p1_lp(), tap); // P1 Ryu
    let out = select::confirm_fighter(&mut s, p2_lp(), GameSession::step); // P2 Ken
    assert_eq!(out.transition, Some(Transition::Fighters(TournamentFighter::Ryu.into(), TournamentFighter::Ken.into())));
    while s.screen() != "country select" {
        s.step(idle());
    }
    tap(&mut s, p1_lp());
    while s.fight_machine().map(flow_position) != Some(0x3eafa) {
        s.step(idle());
    }
    for _ in 0..120 {
        s.step(idle());
    }
    assert!(s.fight_machine().unwrap().unrecovered().is_empty());

    // Training CPU and Training Dummy without the art pack also grey out all
    // ten bosses and allow only Ryu and Ken.
    for cpu in [true, false] {
        let screen = SelectScreen::training(&MatchConfig::default(), cpu, &[]);
        for slot in 0..2 {
            assert!(!screen.greyed(slot));
        }
        for slot in 2..12 {
            assert!(screen.greyed(slot), "cpu={cpu} slot={slot}");
        }
    }
}

/// #354: a boss with no 1987 player table (Sagat without his catalogue,
/// the others with theirs) cannot be picked by a human in Local (either
/// side), Arcade, or Training (P1, and P2 against the CPU under an
/// overhaul preset): his tile is greyed, Arcade and Training caption it
/// `SF1+` (Local greys it with no caption), and no cursor ever lands on
/// him. This is what keeps a human off his 13-move ROM CPU table.
#[test]
fn a_boss_without_his_player_table_is_greyed_and_skipped_on_every_select() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let art = SelectArt::from_rom(&a);
    let tables: Vec<_> = TournamentFighter::ALL.into_iter().filter(|&f| f != TournamentFighter::Sagat).collect();
    let config = MatchConfig::default();
    assert_ne!(config.preset, RulesetPreset::Faithful1987);
    let sagat = |select: &SelectScreen| {
        select.tiles().iter().position(|&f| f == RosterFighter::from(TournamentFighter::Sagat)).expect("his tile")
    };
    let sf1_plus = |select: &SelectScreen, slot: usize| {
        let frame = select.render(&font, &art);
        let (x, y, w, h) = select.tile_rect(slot);
        text_at(&frame, &a, x + w - 2 - 32, y + h - 10, "SF1", ink::YELLOW)
    };
    // A long walk in every direction: the cursor reaches all eleven others
    // and never rests on him.
    let sweep = |select: &mut SelectScreen, side: usize, merged: bool, label: &str| {
        use sf_engine::roster::MenuInput::{Down, Left, Right, Up};
        let mut seen = std::collections::BTreeSet::new();
        let mut rng = 0x354u32;
        for _ in 0..600 {
            rng = rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let input = [Right, Left, Down, Up][(rng >> 16) as usize % 4];
            if merged {
                select.apply(input);
            } else {
                select.apply_side(side, input);
            }
            let at = select.fighter(side);
            assert_ne!(at, TournamentFighter::Sagat, "{label}: side {side} landed on Sagat after {input:?}");
            seen.insert(at.name());
        }
        assert_eq!(seen.len(), 11, "{label}: side {side} reached every other fighter: {seen:?}");
    };

    let mut local = SelectScreen::local(&config, &tables);
    let slot = sagat(&local);
    assert!(local.greyed(slot), "Local");
    assert!(!sf1_plus(&local, slot), "Local greys with no caption");
    for side in 0..2 {
        sweep(&mut local, side, false, "Local");
    }

    let mut arcade = SelectScreen::arcade(&config, &tables);
    let slot = sagat(&arcade);
    assert!(arcade.greyed(slot), "Arcade");
    assert!(sf1_plus(&arcade, slot), "Arcade captions SF1+");
    sweep(&mut arcade, 0, true, "Arcade");

    let mut training = SelectScreen::training(&config, true, &tables);
    let slot = sagat(&training);
    assert!(training.greyed(slot), "Training, P1");
    sweep(&mut training, 0, true, "Training");
    // P1 locks (through his style card when the preset has one).
    if config.era_select_enabled() {
        assert_eq!(training.apply(sf_engine::roster::MenuInput::Confirm), Some(Transition::StyleOpened));
    }
    let locked = training.apply(sf_engine::roster::MenuInput::Confirm);
    assert!(matches!(locked, Some(Transition::Picked(_))), "P1 locks: {locked:?}");
    assert!(training.greyed(slot), "Training, P2 against the CPU");
    assert!(sf1_plus(&training, slot), "Training captions SF1+ for the CPU's side");
    sweep(&mut training, 1, true, "Training");
}

#[test]
fn faithful_1987_local_is_ryu_against_ken_on_the_two_country_screen() {
    let Some(a) = assets() else { return };
    let faithful = MatchConfig::from_preset(RulesetPreset::Faithful1987);
    let (mut s, _) = to_select(a, faithful, true);
    tap(&mut s, p1_lp());
    let out = s.step(p2_lp());
    assert_eq!(out.transition, Some(Transition::Fighters(TournamentFighter::Ryu.into(), TournamentFighter::Ken.into())));
    let mut f = 0;
    while s.screen() != "country select" {
        s.step(idle());
        f += 1;
        assert!(f < 40);
    }
    let m = s.fight_machine().unwrap();
    assert!(
        [0x3e110, 0x3e13a].contains(&flow_position(m)),
        "the two-country screen, at {:05x}",
        flow_position(m)
    );
    tap(&mut s, p1_lp());
    while flow_position(s.fight_machine().unwrap()) != 0x3eafa {
        s.step(idle());
        f += 1;
        assert!(f < 3_000, "the fight loop");
    }
    let m = s.fight_machine().unwrap();
    let table = |ps: u32| {
        let a = (ps + 0x12 - 0xff8000) as usize;
        u32::from_be_bytes(m.work_ram()[a..a + 4].try_into().unwrap())
    };
    assert_eq!(table(P1_STRUCT), TournamentFighter::Ryu.move_table());
    assert_eq!(table(P2_STRUCT), TournamentFighter::Ken.move_table());
    assert!(m.unrecovered().is_empty());
}

/// Whether the full-width frame's left edge (cell column 1) is drawn.
fn wide_frame(frame: &Frame) -> bool {
    (96..104).any(|y| (8..16).any(|x| px(frame, x, y) != 0xff00_0000))
}

#[test]
fn a_released_wave_shows_fourteen_stance_tiles_with_evil_ryu_in_his_pens_and_bison_from_the_pack() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let mut art = SelectArt::from_rom(&a);
    let pack = ArtPack::open(Path::new(PACK)).ok();
    let bison_pens = pack.as_ref().and_then(|p| p.pose("bison", "stance")).map(|pose| pose.pens.clone());
    if let Some(pens) = &bison_pens {
        art = art.with_bonus_stance_pens(BonusChallenger::Bison, pens);
    } else {
        eprintln!("no art pack: Bison's tile shows his name");
    }
    let wave = BonusChallenger::WAVE_1;
    let select = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &wave);
    let frame = select.render(&font, &art);
    assert!(wide_frame(&frame), "the full-width frame");
    assert_eq!(select.tiles().len(), 14);
    let stances = decode_select_stances(&a);
    for slot in 0..12 {
        assert!(tile_shows_stance(&frame, &select, slot, stances[slot].as_ref().unwrap()), "tile {slot}");
    }
    // Evil Ryu: Ryu's ROM stance, pen for pen, in his own colours.
    let evil = art.stance(BonusChallenger::EvilRyu.into()).expect("Evil Ryu's stance");
    let ryu = stances[0].as_ref().unwrap();
    assert_eq!((evil.width, evil.height), (ryu.width, ryu.height));
    let evil_colours = bonus_colours(BonusChallenger::EvilRyu).unwrap();
    let ryu_colours = sf_video::stances::rom_sprite_colours(&a, 0);
    for (e, r) in evil.argb.iter().zip(&ryu.argb) {
        assert_eq!(*e >> 24 == 0, *r >> 24 == 0, "the same shape");
        if *r >> 24 != 0 {
            let pen = ryu_colours[..15].iter().position(|c| c == r).unwrap();
            assert_eq!(*e, evil_colours[pen] | 0xff00_0000);
        }
    }
    assert!(tile_shows_stance(&frame, &select, 12, evil), "Evil Ryu's tile");
    match art.stance(BonusChallenger::Bison.into()) {
        Some(bison) => assert!(tile_shows_stance(&frame, &select, 13, bison), "Bison's tile"),
        None => {
            let (x, y) = select.name_origin(13);
            assert!(text_at(&frame, &a, x, y, "M. BI", ink::BLUE), "Bison named");
        }
    }
    // The twelve's screen keeps today's frame.
    let twelve = SelectScreen::local(&MatchConfig::default(), &TournamentFighter::ALL).render(&font, &art);
    assert!(!wide_frame(&twelve));
}

#[test]
fn a_released_wave_offers_evil_ryu_whose_slot_is_built_and_his_pick_plays_his_table() {
    let Some(a) = assets() else { return };
    // BC3b (#339): the Local and Training bank holds Evil Ryu's table at
    // roster slot 12, so a released wave offers him (and M. Bison from
    // slot 13, BC4a: `tests/bison_player.rs`). The shared bank stays the
    // twelve's.
    let Some(loaded_art) = art(&a) else {
        eprintln!("skipping: no art pack, so no player tables");
        return;
    };
    let mut s = GameSession::new(a, MatchConfig::default())
        .with_released_waves(1)
        .with_sprite_bank(&loaded_art.bank)
        .with_player_tables(&loaded_art.catalogues);
    assert!(s.data_bank().is_some_and(|bank| bank.roster_fighters().all(|f: RosterFighter| f.tournament().is_some())));
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, p1(DOWN));
    tap(&mut s, with(|i| i.menu.confirm = true));
    let out = tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(out.screen, "select");
    assert!(wide_frame(&out.frame), "the released roster's frame");
    // P1 from Ryu's tile: down a row and five right is Evil Ryu's.
    tap(&mut s, p1(DOWN));
    for _ in 0..5 {
        tap(&mut s, p1(RIGHT));
    }
    assert_eq!(tap(&mut s, with(|i| i.menu.confirm = true)).transition, Some(Transition::StyleOpened));
    // His card opens on SF1+; Right turns it to SF1.
    tap(&mut s, p1(RIGHT));
    let evil = RosterFighter::from(BonusChallenger::EvilRyu);
    assert_eq!(tap(&mut s, with(|i| i.menu.confirm = true)).transition, Some(Transition::Picked(evil)));
    let mut out = s.step(p2_lp());
    if out.transition == Some(Transition::StyleOpened) {
        s.step(idle());
        out = s.step(p2_lp());
    }
    assert_eq!(out.transition, Some(Transition::Fighters(evil, TournamentFighter::Ken.into())));
    let mut f = 0;
    while s.screen() != "country select" {
        s.step(idle());
        f += 1;
        assert!(f < 60, "the country select");
    }
    tap(&mut s, p1_lp());
    while s.fight_machine().map(flow_position) != Some(0x3eafa) {
        s.step(idle());
        f += 1;
        assert!(f < 3_000, "the fight loop");
    }
    let fight = s.fight().unwrap();
    assert_eq!(fight.setup().config.roster.p1, evil);
    let m = s.fight_machine().unwrap();
    let table = |ps: u32| {
        let a = (ps + 0x12 - 0xff8000) as usize;
        u32::from_be_bytes(m.work_ram()[a..a + 4].try_into().unwrap())
    };
    assert_eq!(table(P1_STRUCT), sf_engine::data_bank::evil_ryu_slot::TABLE, "his own table");
    assert_eq!(table(P2_STRUCT), TournamentFighter::Ken.move_table());
    let style = fight.fighter_style(0).expect("his chosen style");
    assert_eq!(style.family, sf_engine::era::EraFamily::Sf1987);
    assert_eq!(m.toggle_state().era.fighters[0].max_sub_hp, 960);
    assert!(m.unrecovered().is_empty());
}

/// A pack VS bust, transparent pixels on the VS backdrop.
fn pack_bust(challenger: &str) -> Option<Bust> {
    let bytes = std::fs::read(Path::new(PACK).join(challenger).join("vs-bust.png")).ok()?;
    Some(sf_video::busts::bust_from_png(&bytes).expect("the pack's VS bust decodes"))
}

/// `bust` in grey, 48 by 48, zero mean and unit spread.
fn grey48(bust: &Bust) -> Vec<f64> {
    let mut g: Vec<f64> = (0..48 * 48)
        .map(|i| {
            let p = bust.argb[(i / 48) * bust.height / 48 * bust.width + (i % 48) * bust.width / 48];
            f64::from((p >> 16 & 0xff) * 3 + (p >> 8 & 0xff) * 6 + (p & 0xff)) / 10.0
        })
        .collect();
    let mean = g.iter().sum::<f64>() / g.len() as f64;
    g.iter_mut().for_each(|v| *v -= mean);
    let spread = (g.iter().map(|v| v * v).sum::<f64>() / g.len() as f64).sqrt();
    g.iter_mut().for_each(|v| *v /= spread);
    g
}

/// How alike `a` and `b` look: their greys' correlation.
fn alike(a: &Bust, b: &Bust) -> f64 {
    grey48(a).iter().zip(grey48(b)).map(|(x, y)| x * y).sum::<f64>() / (48.0 * 48.0)
}

#[test]
fn each_pack_bust_is_held_facing_the_way_of_the_rom_busts_it_was_drawn_from() {
    let Some(a) = assets() else { return };
    let (Some(evil), Some(bison)) = (pack_bust("evil-ryu"), pack_bust("bison")) else {
        eprintln!("skipping: no art pack");
        return;
    };
    // The select's ROM busts all face left. Evil Ryu's was redrawn from
    // Ryu's VS bust as the VS screen shows it on the left, facing right.
    let rom = decode_select_busts(&a);
    let ryu = rom[0].as_ref().unwrap();
    assert!(alike(&evil, &ryu.mirrored()) > alike(&evil, ryu) + 0.3, "Evil Ryu's bust faces right");
    // Bison's was drawn facing left after Sagat's, Retsu's and Mike's.
    let refs = [11, 2, 5].map(|i| rom[i].as_ref().unwrap());
    let held: f64 = refs.iter().map(|r| alike(&bison, r)).sum();
    let turned: f64 = refs.iter().map(|r| alike(&bison, &r.mirrored())).sum();
    assert!(held > turned + 0.1, "Bison's bust faces left: {held:.3} against {turned:.3}");
    assert!(!sf_engine::front::select::pack_bust_faces_right(BonusChallenger::Bison));
    assert!(sf_engine::front::select::pack_bust_faces_right(BonusChallenger::EvilRyu));
}

#[test]
fn every_vs_bust_faces_right_on_p1_and_left_on_p2_the_twelve_and_both_challengers() {
    use sf_engine::roster::MenuInput::{Down, Left, Right};
    let Some(a) = assets() else { return };
    let (Some(evil), Some(bison)) = (pack_bust("evil-ryu"), pack_bust("bison")) else {
        eprintln!("skipping: no art pack");
        return;
    };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let art = SelectArt::from_rom(&a)
        .with_pack_bust(BonusChallenger::EvilRyu, sf_video::busts::bust_from_png(&std::fs::read(Path::new(PACK).join("evil-ryu/vs-bust.png")).unwrap()).unwrap())
        .with_pack_bust(BonusChallenger::Bison, sf_video::busts::bust_from_png(&std::fs::read(Path::new(PACK).join("bison/vs-bust.png")).unwrap()).unwrap());
    let wave = BonusChallenger::WAVE_1;
    let to = |select: &mut SelectScreen, side: usize, who: RosterFighter| {
        if who.tournament().is_none() {
            select.apply_side(side, Down);
        }
        for step in [Right, Left] {
            for _ in 0..7 {
                if select.roster_fighter(side) == who {
                    return;
                }
                select.apply_side(side, step);
            }
        }
        assert_eq!(select.roster_fighter(side), who);
    };
    // Facing right as held: Evil Ryu's file. Facing left: Bison's file and
    // the select's ROM busts.
    let ryu_left = decode_select_busts(&a)[0].take().unwrap();
    let ryu_right = ryu_left.mirrored();
    let (evil_right, evil_left) = (evil.mirrored().mirrored(), evil.mirrored());
    let (bison_right, bison_left) = (bison.mirrored(), bison.mirrored().mirrored());
    let ryu: RosterFighter = TournamentFighter::Ryu.into();
    let cases: [(RosterFighter, RosterFighter, &Bust, &Bust); 4] = [
        (BonusChallenger::EvilRyu.into(), BonusChallenger::Bison.into(), &evil_right, &bison_left),
        (BonusChallenger::Bison.into(), BonusChallenger::EvilRyu.into(), &bison_right, &evil_left),
        (ryu, BonusChallenger::Bison.into(), &ryu_right, &bison_left),
        (BonusChallenger::Bison.into(), ryu, &bison_right, &ryu_left),
    ];
    for (p1, p2, p1_bust, p2_bust) in cases {
        let mut select = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &wave);
        to(&mut select, 0, p1);
        to(&mut select, 1, p2);
        let frame = select.render(&font, &art);
        assert!(panel_shows(&frame, &select, 0, p1_bust), "{p1:?} on P1 faces right");
        assert!(panel_shows(&frame, &select, 1, p2_bust), "{p2:?} on P2 faces left");
    }
}

#[test]
fn the_filters_hint_sits_under_the_grid_only_when_the_filter_is_bound_and_available() {
    use sf_engine::roster::MenuInput;
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let art = SelectArt::from_rom(&a);
    let wave = BonusChallenger::WAVE_1;
    let foot = |frame: &Frame, text: &str| {
        let col = (48 - text.len()) / 2;
        text_at(frame, &a, col * 8, 25 * 8, text, ink::DIM)
    };
    let foot_blank = |frame: &Frame| (200..208).all(|y| (16..368).all(|x| px(frame, x, y) == 0xff00_0000));
    let mut select = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &wave)
        .with_filter_hint(Some("TAB OR TRIANGLE".into()));
    assert!(foot(&select.render(&font, &art), "TAB OR TRIANGLE: SHOW THE TWELVE"));
    select.apply_side(0, MenuInput::Filter);
    assert!(foot(&select.render(&font, &art), "TAB OR TRIANGLE: SHOW EVERYONE"));
    // Unbound: no hint.
    let unbound = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &wave).with_filter_hint(None);
    assert!(foot_blank(&unbound.render(&font, &art)));
    // Unavailable (the twelve only): no hint.
    let twelve = SelectScreen::local(&MatchConfig::default(), &TournamentFighter::ALL).with_filter_hint(Some("TAB".into()));
    let frame = twelve.render(&font, &art);
    assert!((200..208).all(|y| (48..336).all(|x| px(&frame, x, y) == 0xff00_0000)), "the twelve's foot stays empty");
}
