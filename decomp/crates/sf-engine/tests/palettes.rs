//! Each fighter is drawn in his own palette, and in a mirror match the
//! second player is drawn in the mirror palette the start gives him.
//!
//! - **His own.** Each of the twelve, seated on either side of a versus
//!   fight from his ROM table, stands in the sprite palette his frames
//!   name, the row the table's palette word gives; the read model names it,
//!   and the sprite palettes in palette RAM are the ROM's.
//! - **A mirror.** A versus start that gives a mirror draws the second
//!   player's body in its slot, which holds its pens and its source row's
//!   last pen. The first player, the effects and the other rows keep the
//!   ROM's. A snapshot carries the mirror, the hash tells it apart, and it
//!   ends with its match and with its game.
//!
//! The pens here are made up: the crates have no art. They need the ROM
//! set, and skip without it.

#[path = "support/versus.rs"]
mod versus;

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId::{P1, P2};
use lifted_engine::mirror::Mirror;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, TournamentFighter};
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart::new(Players::Versus, Country::Japan);
/// The sprite palettes' place in palette RAM, sixteen rows of sixteen pens.
const SPRITE_PALETTES: usize = 0x400;
const ROW: usize = 32;
/// Where the boot takes the sprite palettes from in the ROM.
const ROM_SPRITE_PALETTES: usize = 0x1ba68;

/// Each fighter's ROM move table and the sprite palette his frames name,
/// as the translation pins them (its `move_table` and `sprite_palette`).
const OWN: [(TournamentFighter, u32, u8); 12] = [
    (TournamentFighter::Ryu, 0x1605c, 0),
    (TournamentFighter::Ken, 0x1662c, 1),
    (TournamentFighter::Geki, 0x16bfc, 2),
    (TournamentFighter::Retsu, 0x16e6c, 3),
    (TournamentFighter::Mike, 0x170dc, 7),
    (TournamentFighter::Joe, 0x1734c, 5),
    (TournamentFighter::Lee, 0x175bc, 6),
    (TournamentFighter::Gen, 0x1782c, 8),
    (TournamentFighter::Birdie, 0x17a9c, 9),
    (TournamentFighter::Eagle, 0x17d0c, 10),
    (TournamentFighter::Adon, 0x17f7c, 11),
    (TournamentFighter::Sagat, 0x181ec, 12),
];

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn word(rom: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([rom[at], rom[at + 1]])
}

/// A versus fight of `p1` against `p2`, each from his ROM table, at both
/// players' first stance.
fn seated(rom: &[u8], start: &DirectStart, pair: [TournamentFighter; 2]) -> PowerOnMachine {
    seated_in(rom, MatchConfig::faithful(), start, pair)
}

/// The same under `config`.
fn seated_in(rom: &[u8], config: MatchConfig, start: &DirectStart, [p1, p2]: [TournamentFighter; 2]) -> PowerOnMachine {
    let seats = [Some(Seat::Fighter(p1)), Some(Seat::Fighter(p2))];
    let mut m = PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), config, start, seats)
        .expect("the fight begins");
    let stand = |m: &PowerOnMachine, who| m.read().player(who).is_some_and(|p| p.current_move.name == Some("stance"));
    for _ in 0..3000 {
        if m.read().place == Place::Fight && stand(&m, P1) && stand(&m, P2) {
            return m;
        }
        m.step();
    }
    panic!("{p1:?} against {p2:?}: both stand in the fight");
}

/// Each of the twelve, on either side, stands in his own palette: the one
/// pinned for him, and the row his ROM table's palette word names. The
/// read model names it, each drawn cell of his is in it, and the sprite
/// palettes are the ROM's.
#[test]
fn each_of_the_twelve_stands_in_his_own_palette_on_either_side() {
    let Some(rom) = rom() else { return };
    for (n, (fighter, table, row)) in OWN.into_iter().enumerate() {
        assert_eq!(word(&rom, table as usize + 0x32) & 0xf, u16::from(row), "{fighter:?}: his table's palette word");
        let partner = OWN[(n + 1) % OWN.len()].0;
        for (pair, who) in [([fighter, partner], P1), ([partner, fighter], P2)] {
            let m = seated(&rom, &VERSUS, pair);
            let reading = *m.read().player(who).expect("in the fight");
            let named = (reading.fighter, reading.palette);
            assert_eq!(named, (Some(fighter), row), "{fighter:?} as {who:?}: the read model");
            let scene = m.scene();
            let cells = scene.sprites.iter().filter(|s| s.code != 0 && s.attribute & 0xf == u16::from(row)).count();
            assert!(cells > 0, "{fighter:?} as {who:?}: drawn in row {row}");
            let sprites = &scene.paletteram[SPRITE_PALETTES..SPRITE_PALETTES + 16 * ROW];
            let roms = &rom[ROM_SPRITE_PALETTES..ROM_SPRITE_PALETTES + 16 * ROW];
            assert!(sprites == roms, "{fighter:?} as {who:?}: the ROM's sprite palettes");
        }
    }
}

/// The mirror slot the translation's palettes all take.
const SLOT: u8 = 14;

/// A mirror of the twelve's `row`, in made-up pens.
fn mirror_of(row: u8) -> Mirror {
    let pens = std::array::from_fn(|pen| 0x0111 * pen as u16 + u16::from(row));
    Mirror { from: row, slot: SLOT, pens }
}

/// The palette row `row` of a scene's sprite palettes.
fn row_of(paletteram: &[u8], row: u8) -> &[u8] {
    let at = SPRITE_PALETTES + usize::from(row) * ROW;
    &paletteram[at..at + ROW]
}

/// The palette row `row` as the boot takes it from the ROM.
fn rom_row(rom: &[u8], row: u8) -> &[u8] {
    let at = ROM_SPRITE_PALETTES + usize::from(row) * ROW;
    &rom[at..at + ROW]
}

/// Each of the twelve against himself, with a mirror of his row given: the
/// second player reads the slot and the first his own row; the slot holds
/// the mirror's pens and the last pen of his row, and the other rows are
/// the ROM's; each sprite that differs from the same frame with no mirror
/// is one of his row put in the slot, and both rows are drawn.
#[test]
fn the_second_player_is_drawn_in_the_mirror_for_each_of_the_twelve() {
    let Some(rom) = rom() else { return };
    for (fighter, _, row) in OWN {
        let mirror = mirror_of(row);
        let m = seated(&rom, &VERSUS.mirrored(mirror), [fighter, fighter]);
        let plain = seated(&rom, &VERSUS, [fighter, fighter]);
        let palette = |m: &PowerOnMachine, who| m.read().player(who).expect("in the fight").palette;
        assert_eq!((palette(&m, P1), palette(&m, P2)), (row, SLOT), "{fighter:?}: the two players' palettes");
        let (scene, before) = (m.scene(), plain.scene());
        let pens: Vec<u8> = mirror.pens.iter().flat_map(|pen| pen.to_be_bytes()).collect();
        let slot = row_of(&scene.paletteram, SLOT);
        assert_eq!(&slot[..30], &pens[..], "{fighter:?}: the mirror's pens");
        assert_eq!(&slot[30..], &rom_row(&rom, row)[30..], "{fighter:?}: his row's last pen");
        for other in (0..16).filter(|&r| r != SLOT) {
            assert_eq!(row_of(&scene.paletteram, other), row_of(&before.paletteram, other), "{fighter:?}: row {other}");
        }
        for (k, (now, was)) in scene.sprites.iter().zip(&before.sprites).enumerate() {
            let in_slot = (was.attribute & !0xf) | u16::from(SLOT);
            let moved = was.attribute & 0xf == u16::from(row) && now.attribute == in_slot;
            assert!(now == was || (moved && now.code == was.code), "{fighter:?}: object {k}, {was:x?} as {now:x?}");
        }
        assert!(drawn(&scene, row) > 0 && drawn(&scene, SLOT) > 0, "{fighter:?}: both rows drawn");
    }
}

/// The cells drawn in `row`, leaving out the objects no one uses.
fn drawn(scene: &sf_video::scene::SceneState, row: u8) -> usize {
    scene.sprites.iter().filter(|s| s.code != 0 && s.attribute & 0xf == u16::from(row)).count()
}

/// The mirror is the second player's alone, and all of his cells in its
/// row: given Ryu's row with Ken on P1 and Ryu on P2, nothing is left
/// drawn in it; with Ryu on P1 and Ken on P2, the cells drawn are as
/// without it (his cells no one draws are put in the slot too, as the
/// translation does).
#[test]
fn the_mirror_is_the_second_player_s_and_all_his_cells_in_its_row() {
    let Some(rom) = rom() else { return };
    let (ryu, ken) = (TournamentFighter::Ryu, TournamentFighter::Ken);
    let m = seated(&rom, &VERSUS.mirrored(mirror_of(0)), [ken, ryu]);
    let (ours, before) = (m.scene(), seated(&rom, &VERSUS, [ken, ryu]).scene());
    assert!(drawn(&before, 0) > 0, "Ryu drawn in his row");
    assert_eq!((drawn(&ours, 0), drawn(&ours, SLOT)), (0, drawn(&before, 0)), "all of P2's cells in the slot");
    let m = seated(&rom, &VERSUS.mirrored(mirror_of(0)), [ryu, ken]);
    let before = seated(&rom, &VERSUS, [ryu, ken]).scene();
    let shown = |s: &sf_video::scene::SceneState| s.sprites.iter().filter(|s| s.code != 0).copied().collect::<Vec<_>>();
    assert!(shown(&m.scene()) == shown(&before), "P1's cells as they were");
}

/// The second player's Hadoken keeps its palettes: thrown with a mirror of
/// a fireball row, it is drawn the same as with none (under
/// Definitive Overhaul, whose command is read as the test makes it).
#[test]
fn the_effects_keep_their_palettes() {
    let Some(rom) = rom() else { return };
    let ryu = TournamentFighter::Ryu;
    let config = || MatchConfig::from_preset(lifted_engine::config::Preset::DefinitiveOverhaul);
    let mut m = seated_in(&rom, config(), &VERSUS.mirrored(mirror_of(2)), [ryu, ryu]);
    let mut plain = seated_in(&rom, config(), &VERSUS, [ryu, ryu]);
    let mut fireball = 0;
    for frame in 0..60 {
        let (down, toward) = match frame {
            0..3 => (true, false),
            3..5 => (true, true),
            5..8 => (false, true),
            _ => (false, false),
        };
        let punch = [(6..8).contains(&frame), false, false, false, false, false];
        for m in [&mut m, &mut plain] {
            m.set_p2_direction(false, toward, down, false);
            m.set_p2_buttons(punch);
            m.step();
        }
        let (scene, before) = (m.scene(), plain.scene());
        for (now, was) in scene.sprites.iter().zip(&before.sprites) {
            if [2, 4].contains(&(was.attribute & 0xf)) {
                assert_eq!(now, was, "frame {frame}: a fireball cell");
                fireball += 1;
            }
        }
    }
    assert!(fireball > 0, "the Hadoken is drawn");
}

/// A snapshot carries the mirror, restored whole, and the hash tells a
/// mirror match from a plain one.
#[test]
fn a_snapshot_carries_the_mirror() {
    let Some(rom) = rom() else { return };
    let ken = TournamentFighter::Ken;
    let mirrored = seated(&rom, &VERSUS.mirrored(mirror_of(1)), [ken, ken]);
    let mut plain = seated(&rom, &VERSUS, [ken, ken]);
    assert_ne!(plain.gameplay_hash(), mirrored.gameplay_hash(), "the hash tells them apart");
    plain.restore_snapshot(&mirrored.save_snapshot());
    assert_eq!(plain.read().player(P2).map(|p| p.palette), Some(SLOT), "restored");
    assert_eq!(plain.gameplay_hash(), mirrored.gameplay_hash(), "restored whole");
}

/// A one-player start that gives a mirror is refused before the machine
/// powers on.
#[test]
#[should_panic(expected = "one player has no mirror")]
fn a_one_player_game_has_no_mirror() {
    let start = DirectStart::new(Players::OnePlayer, Country::Japan).mirrored(mirror_of(0));
    let _ = PowerOnMachine::start_fight(Vec::new(), Io::idle(), MatchConfig::faithful(), &start);
}

/// The mirror ends with its game: left idle to its game over and the
/// attract, then begun again with two coins and P2's start, the game's
/// slot row is the ROM's and nothing is drawn in it.
#[test]
fn a_later_game_begun_with_coins_has_no_mirror() {
    let Some(rom) = rom() else { return };
    let ryu = TournamentFighter::Ryu;
    let mut m = seated(&rom, &VERSUS.mirrored(mirror_of(0)), [ryu, ryu]);
    for _ in 0..12_000 {
        if m.read().place == Place::Attract {
            break;
        }
        m.step();
    }
    assert_eq!(m.read().place, Place::Attract, "the game ends");
    for f in 0..3000 {
        let coin = (10..16).contains(&f) || (30..36).contains(&f);
        m.set_cabinet_inputs(coin, false, false, (90..96).contains(&f), false);
        m.step();
        if m.read().place == Place::Fight {
            break;
        }
    }
    assert_eq!(m.read().place, Place::Fight, "a game begun with coins");
    let scene = m.scene();
    assert_eq!(row_of(&scene.paletteram, SLOT), rom_row(&rom, SLOT), "the ROM's slot row");
    assert_eq!(drawn(&scene, SLOT), 0, "nothing drawn in the slot");
}

/// The mirror ends with its match: Ryu against himself, won by P1, then a
/// challenger who joins the carry-on fights with the ROM's slot row and
/// nothing drawn in it.
#[test]
fn a_challenger_who_joins_after_a_mirror_match_has_no_mirror() {
    let Some(rom) = rom() else { return };
    let ryu = TournamentFighter::Ryu;
    let config = MatchConfig::from_preset(lifted_engine::config::Preset::DefinitiveOverhaul);
    let mut m = seated_in(&rom, config, &VERSUS.mirrored(mirror_of(0)), [ryu, ryu]);
    versus::won_by_p1(&mut m);
    versus::challenger_joins(&mut m);
    let scene = m.scene();
    assert_eq!(row_of(&scene.paletteram, SLOT), rom_row(&rom, SLOT), "the ROM's slot row");
    assert_eq!(drawn(&scene, SLOT), 0, "nothing drawn in the slot");
}
