//! The lifted game draws each fighter in his own palette, and a mirror
//! match's second player in his mirror palette, as the old engine does
//! (ADR-0067). Each of the twelve is seated from his ROM table on both
//! engines, under Classic Competitive, whose full cast lets the old engine
//! seat him, and the two are compared at both players' first stance: the
//! sprite palettes in palette RAM, and the rows the fighters' drawn cells
//! are in. A fighter seated on the side his table does not start from
//! stands elsewhere on the two engines, so the pictures are not compared
//! whole. The gate needs nothing; the rest needs the ROM set, and skips
//! without it.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use lifted_engine::fighter::PlayerId::{P1, P2};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::Place;
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::fair_cpu::FIGHT_LOOP;
use sf_engine::front::cabinet::{flow_position, Players};
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::{PlayMode, TournamentFighter as Old};
use sf_host::lifted::direct::{Country, DirectStart, Players as Sides, Seat};
use lifted_engine::fighter_data::TournamentFighter;
use sf_host::lifted;
use sf_video::romset::Assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart::new(Sides::Versus, Country::Japan);
/// The stance's move.
const STANCE: u8 = 1;
/// The frames the two engines are given to reach it.
const REACH: u32 = 3000;
/// The sprite palettes in palette RAM.
const SPRITE_PALETTES: std::ops::Range<usize> = 0x400..0x600;
/// The free row the mirror palettes take.
const SLOT: u8 = 14;

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_video::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads"))
}

/// Classic Competitive, in versus.
fn classic() -> MatchConfig {
    let mut config = MatchConfig::from_preset(RulesetPreset::ClassicCompetitive);
    config.roster.mode = PlayMode::Versus;
    config
}

/// The old engine's fighter of the same name.
fn old(f: TournamentFighter) -> Old {
    Old::ALL.into_iter().find(|o| format!("{o:?}") == format!("{f:?}")).expect("the twelve are named alike")
}

/// The rows of the sprites drawn, leaving out the objects no one uses.
fn rows(sprites: impl Iterator<Item = (u16, u16)>) -> BTreeSet<u16> {
    sprites.filter(|&(code, _)| code != 0).map(|(_, attribute)| attribute & 0xf).collect()
}

/// What the two engines are compared by: the sprite palettes, and the
/// rows the drawn sprites are in.
type Drawn = (Vec<u8>, BTreeSet<u16>);

/// The lifted game's versus fight of `pair`, each from his ROM table, at
/// both players' first stance, under `config`.
fn lifted_drawn(a: &Assets, config: &MatchConfig, pair: [TournamentFighter; 2]) -> Drawn {
    let seats = [0, 1].map(|side| Some(pair[side]));
    let start = lifted::mirror_for(config, &VERSUS, seats).map_or(VERSUS, |mirror| VERSUS.mirrored(mirror));
    let seated = pair.map(|f| Some(Seat::Fighter(f)));
    let rules = lifted::rules_for(config);
    let mut m = PowerOnMachine::start_fight_with(a.maincpu.clone(), lifted_engine::tasks::Io::idle(), rules, &start, seated)
        .expect("the fight begins");
    let stand = |m: &PowerOnMachine, who| m.read().player(who).is_some_and(|p| p.current_move.slot == STANCE);
    for _ in 0..REACH {
        if m.read().place == Place::Fight && stand(&m, P1) && stand(&m, P2) {
            let read = m.read();
            let [p1, p2] = [P1, P2].map(|who| read.player(who).expect("in the fight").fighter);
            assert_eq!([p1, p2], pair.map(Some), "the lifted game seats {pair:?}");
            let scene = m.scene();
            let drawn = rows(scene.sprites.iter().map(|s| (s.code, s.attribute)));
            return (scene.paletteram[SPRITE_PALETTES].to_vec(), drawn);
        }
        m.step();
    }
    panic!("{pair:?}: the lifted game reaches both stances");
}

/// The old engine's versus fight of `pair`, each seated from his ROM table,
/// at both players' first stance, under `config`.
fn old_drawn(a: &Assets, mut config: MatchConfig, pair: [TournamentFighter; 2]) -> Drawn {
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = old(pair[0]).into();
    config.roster.p2 = old(pair[1]).into();
    let setup = FightSetup { kind: FightKind::Local, players: Players::Two, config, dsw1: FightDips::DSW1, dsw2: FightDips::default().dsw2() };
    let bank = Arc::new(sf_engine::data_bank::DataBank::build(&a.maincpu, &[]));
    let mut fight = Fight::start_banked(&a.maincpu, setup, Some(0), None, Some(bank)).expect("the old engine's fight starts");
    for _ in 0..REACH {
        let [one, two] = &fight.fight_read().fighters;
        if flow_position(fight.machine()) == FIGHT_LOOP && one.move_id == STANCE && two.move_id == STANCE {
            let ram = fight.machine().work_ram();
            let table = |at: u32| {
                let at = (at - 0xff8000) as usize + 0x12;
                u32::from_be_bytes([ram[at], ram[at + 1], ram[at + 2], ram[at + 3]])
            };
            let tables = [sf_engine::fighter::P1_STRUCT, sf_engine::fighter::P2_STRUCT].map(table);
            assert_eq!(tables, pair.map(|f| old(f).move_table()), "the old engine seats {pair:?} from their ROM tables");
            let scene = fight.machine().state.scene();
            let word = |at: usize| u16::from_be_bytes([scene.objectram[at], scene.objectram[at + 1]]);
            let drawn = rows((0..scene.objectram.len() / 0x40).map(|e| (word(e * 0x40), word(e * 0x40 + 2))));
            return (scene.paletteram[SPRITE_PALETTES].to_vec(), drawn);
        }
        fight.step(a, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    panic!("{pair:?}: the old engine reaches both stances");
}

/// The gate is the translation's: a versus game of one fighter against
/// himself, under any preset but Faithful 1987, with the full cast on and
/// the versus mode chosen. Its mirror is the fighter's committed one: from
/// his own row, to the free row, in his file's pens.
#[test]
fn the_mirror_is_given_as_the_translation_gives_it() {
    let ryu = TournamentFighter::Ryu;
    for f in TournamentFighter::ALL {
        let mirror = lifted::mirror_for(&classic(), &VERSUS, [Some(f), Some(f)]).expect("a mirror match");
        assert_eq!((mirror.from, mirror.slot), (old(f).sprite_palette(), SLOT), "{f:?}");
        let file = sf_video::mirror_palette::for_fighter(old(f).name()).expect("his file");
        assert_eq!(mirror.pens, file.pens, "{f:?}: his file's pens");
    }
    let mut faithful = MatchConfig::from_preset(RulesetPreset::Faithful1987);
    faithful.roster.full_cast = true;
    assert!(lifted::mirror_for(&faithful, &VERSUS, [Some(ryu), Some(ryu)]).is_none(), "never in Faithful 1987");
    let mut few = classic();
    few.roster.full_cast = false;
    assert!(lifted::mirror_for(&few, &VERSUS, [Some(ryu), Some(ryu)]).is_none(), "not without the full cast");
    let mut arcade = classic();
    arcade.roster.mode = PlayMode::Arcade;
    assert!(lifted::mirror_for(&arcade, &VERSUS, [Some(ryu), Some(ryu)]).is_none(), "not outside the versus mode");
    assert!(lifted::mirror_for(&classic(), &VERSUS, [None, None]).is_none(), "Ryu against Ken");
    assert!(lifted::mirror_for(&classic(), &VERSUS, [None, Some(ryu)]).is_some(), "the start's Ryu against a seated one");
    let alone = DirectStart::new(Sides::OnePlayer, Country::Japan);
    assert!(lifted::mirror_for(&classic(), &alone, [Some(ryu), Some(ryu)]).is_none(), "not for one player");
}

/// Each of the twelve, on either side against another, is drawn in his
/// own palette as the old engine draws him: the same sprite palettes, and
/// the same rows drawn, none of them the free one.
#[test]
fn each_of_the_twelve_is_drawn_in_his_own_palette_as_the_old_engine_draws_him() {
    let Some(a) = assets() else { return };
    let all = TournamentFighter::ALL;
    for (n, f) in all.into_iter().enumerate() {
        let partner = all[(n + 1) % all.len()];
        for pair in [[f, partner], [partner, f]] {
            let ours = lifted_drawn(&a, &classic(), pair);
            let theirs = old_drawn(&a, classic(), pair);
            assert!(ours.0 == theirs.0, "{pair:?}: the sprite palettes");
            assert_eq!(ours.1, theirs.1, "{pair:?}: the rows drawn");
            assert!(ours.1.contains(&u16::from(old(f).sprite_palette())), "{pair:?}: {f:?} in his own row");
            assert!(!ours.1.contains(&u16::from(SLOT)), "{pair:?}: nothing in the free row");
        }
    }
}

/// Each of the twelve against himself is drawn as the old engine draws
/// the mirror match: the mirror's pens in the free row, and both his own
/// row and the free one drawn.
#[test]
fn each_mirror_match_is_drawn_as_the_old_engine_draws_it() {
    let Some(a) = assets() else { return };
    for f in TournamentFighter::ALL {
        let ours = lifted_drawn(&a, &classic(), [f, f]);
        let theirs = old_drawn(&a, classic(), [f, f]);
        assert!(ours.0 == theirs.0, "{f:?}: the sprite palettes, the free row's mirror pens among them");
        assert_eq!(ours.1, theirs.1, "{f:?}: the rows drawn");
        assert!(ours.1.contains(&u16::from(SLOT)), "{f:?}: the second player in the free row");
        assert!(ours.1.contains(&u16::from(old(f).sprite_palette())), "{f:?}: the first in his own");
    }
}
