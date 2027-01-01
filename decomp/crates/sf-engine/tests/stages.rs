//! The ten stages (sf1-port's ADR-0066). A versus game started directly is
//! fought on the stage its start chooses, or on its route's first. A chosen
//! stage is drawn from its own places, palettes and tune, as the ROM's
//! tables give them for the opponent whose home it is, in every round, and
//! the read model names it. The fights need the ROM set, and skip without
//! it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId::{P1, P2};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::Place;
use lifted_engine::stages::Stage;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

/// Each stage written out by hand, not read through the engine: its
/// foreground's place, its background's, its tune, and its country's
/// foreground and background palettes. They are sf1-port's pinned values
/// for the ten, from the ROM's tables as its reference documents dump
/// them; the two stages of a country share its palettes.
const PINNED: [(Stage, u16, u16, u8, u32, u32); 10] = [
    (Stage::Retsu, 0x1c80, 0x1800, 0x28, 0x1a468, 0x1b068),
    (Stage::Geki, 0x1f80, 0x2180, 0x29, 0x1a468, 0x1b068),
    (Stage::Joe, 0x2400, 0x2b00, 0x2a, 0x1a668, 0x1b268),
    (Stage::Mike, 0x2700, 0x3480, 0x2b, 0x1a668, 0x1b268),
    (Stage::Lee, 0x2b80, 0x3e00, 0x2e, 0x1a868, 0x1b468),
    (Stage::Gen, 0x2e80, 0x4780, 0x2f, 0x1a868, 0x1b468),
    (Stage::Birdie, 0x3300, 0x5100, 0x2c, 0x1aa68, 0x1b668),
    (Stage::Eagle, 0x3600, 0x5a80, 0x2d, 0x1aa68, 0x1b668),
    (Stage::Adon, 0x3a80, 0x6400, 0x30, 0x1ac68, 0x1b868),
    (Stage::Sagat, 0x3d80, 0x6d80, 0x31, 0x1ac68, 0x1b868),
];

/// Each country's first stage: its first opponent's home.
const FIRST: [(Country, Stage); 4] = [
    (Country::Japan, Stage::Retsu),
    (Country::China, Stage::Lee),
    (Country::Usa, Stage::Joe),
    (Country::England, Stage::Birdie),
];

/// The foreground's place at a round's start past the stage's: the camera's,
/// half way along.
const CAMERA_START: u16 = 0xc0;
/// How far the background drifts from its place before it goes back.
const DRIFT: u16 = 0x200;
/// The frames from a fight's first to the next round's, with room to
/// spare: a round's time runs out in about 1900.
const NEXT_ROUND_BY: u32 = 4000;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn start(rom: &[u8], start: DirectStart) -> PowerOnMachine {
    PowerOnMachine::start_fight(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &start).expect("the fight begins")
}

fn versus_on(rom: &[u8], stage: Stage) -> PowerOnMachine {
    start(rom, DirectStart::new(Players::Versus, Country::Japan).on(stage))
}

/// The fight stands on `stage`, as `PINNED` gives it: the read model names
/// it, both layers are at its places (the background where its drift has
/// taken it), and the palette RAM holds its country's two palettes.
fn on_stage(m: &PowerOnMachine, rom: &[u8], stage: Stage, when: &str) {
    let (_, fg, bg, _, fg_palette, bg_palette) = PINNED.into_iter().find(|p| p.0 == stage).expect("pinned");
    let read = m.read();
    assert_eq!((read.place, read.stage), (Place::Fight, Some(stage)), "{stage:?} {when}: the read model names it");
    let scene = m.scene();
    assert_eq!(scene.fg_scroll, fg + CAMERA_START, "{stage:?} {when}: the foreground's place");
    let drifted = scene.bg_scroll;
    assert!((bg..=bg + DRIFT).contains(&drifted), "{stage:?} {when}: the background's place, {drifted:#x}");
    let palette = |at: u32| &rom[at as usize..at as usize + 0x200];
    assert!(scene.paletteram[..0x200] == *palette(bg_palette), "{stage:?} {when}: the background's palette");
    assert!(scene.paletteram[0x200..0x400] == *palette(fg_palette), "{stage:?} {when}: the foreground's palette");
}

/// Each stage a versus game chooses is drawn from its own places and its
/// country's palettes from the fight's first frame, the read model naming
/// it, and again in the next round, whose set-up plays its own tune and no
/// other stage's.
#[test]
fn each_stage_chosen_is_drawn_from_its_places_palettes_and_tune_in_every_round() {
    let Some(rom) = rom() else { return };
    for (stage, _, _, tune, _, _) in PINNED {
        let mut m = versus_on(&rom, stage);
        on_stage(&m, &rom, stage, "in the first round");
        let begun = m.state.frame;
        let mut played = Vec::new();
        while !(m.read().round == 2 && m.read().place == Place::Fight) {
            assert!(m.state.frame < begun + NEXT_ROUND_BY, "{stage:?}: the next round begins");
            m.step();
            played.extend(m.latch_writes().iter().map(|w| w.value));
        }
        on_stage(&m, &rom, stage, "in the next round");
        assert!(played.contains(&tune), "{stage:?}: its tune");
        for (other, _, _, theirs, _, _) in PINNED.into_iter().filter(|p| p.0 != stage) {
            assert!(!played.contains(&theirs), "{stage:?}: {other:?}'s tune did not play");
        }
    }
}

/// With no stage chosen a game is fought on its route's first stage, the
/// read model naming it, versus or one player. A versus game that chooses
/// that stage draws its first fight frame the same.
#[test]
fn the_route_s_own_stage_chosen_draws_as_none_chosen() {
    let Some(rom) = rom() else { return };
    for (country, first) in FIRST {
        let none = start(&rom, DirectStart::new(Players::Versus, country));
        let chosen = start(&rom, DirectStart::new(Players::Versus, country).on(first));
        let alone = start(&rom, DirectStart::new(Players::OnePlayer, country));
        for (m, how) in [(&none, "versus"), (&chosen, "versus, chosen"), (&alone, "one player")] {
            assert_eq!(m.read().stage, Some(first), "{country:?} {how}: the route's first stage");
        }
        on_stage(&none, &rom, first, "with none chosen");
        let (a, b) = (none.scene(), chosen.scene());
        let registers = |s: &sf_video::scene::SceneState| (s.fg_scroll, s.bg_scroll, s.active, s.flip_screen);
        assert_eq!(registers(&a), registers(&b), "{country:?}: the registers");
        assert!(a.paletteram == b.paletteram, "{country:?}: the palettes");
        assert!(a.videoram == b.videoram, "{country:?}: the layers' tiles");
        assert_eq!(a.sprites, b.sprites, "{country:?}: the sprites");
    }
}

/// The frames a match or a game takes to its end, with room to spare:
/// three rounds of about 2600 each.
const GAME_BY: u32 = 12_000;

/// Run on, idle, until `done`; panic as `what` if it takes past `by`.
fn idle_until(m: &mut PowerOnMachine, by: u32, what: &str, done: impl Fn(&PowerOnMachine) -> bool) {
    let begun = m.state.frame;
    while !done(m) {
        assert!(m.state.frame < begun + by, "{what}");
        m.step();
    }
}

/// P1's Hadoken thrown at P2, who stands idle, and the frames it takes to
/// land.
fn p1_hadoken(m: &mut PowerOnMachine) {
    for frame in 0..200 {
        let (down, toward) = match frame {
            0..3 => (true, false),
            3..5 => (true, true),
            5..8 => (false, true),
            _ => (false, false),
        };
        m.set_p1_direction(toward, false, down, false);
        m.set_p1_buttons([(6..8).contains(&frame), false, false, false, false, false]);
        m.step();
    }
}

/// A versus match on Sagat's stage, won by P1, who lands a Hadoken in
/// each round and wins it on time (under Definitive Overhaul, whose
/// command is read as the test makes it), up to the carry-on's fight.
fn won_by_p1(rom: &[u8]) -> PowerOnMachine {
    let config = MatchConfig::from_preset(lifted_engine::config::Preset::DefinitiveOverhaul);
    let start = DirectStart::new(Players::Versus, Country::Japan).on(Stage::Sagat);
    let mut m = PowerOnMachine::start_fight(rom.to_vec(), Io::idle(), config, &start).expect("the fight begins");
    for round in 1..=2 {
        let stand = |m: &PowerOnMachine, who| m.read().player(who).is_some_and(|p| p.current_move.name == Some("stance"));
        let begun = |m: &PowerOnMachine| m.read().round == round && m.read().place == Place::Fight && stand(m, P1) && stand(m, P2);
        idle_until(&mut m, GAME_BY, "the round begins", begun);
        p1_hadoken(&mut m);
        assert!(m.read().player(P2).is_some_and(|p| p.health < 48), "round {round}: the Hadoken lands");
        let won = |m: &PowerOnMachine| if round == 1 { m.read().round_winner == Some(P1) } else { m.read().match_winner == Some(P1) };
        idle_until(&mut m, GAME_BY, "P1 wins", won);
    }
    idle_until(&mut m, GAME_BY, "the carry-on's fight", |m| m.read().place == Place::Fight);
    m
}

/// The choice lasts its versus match. Once it is won the winner carries on
/// alone against the CPU up the route, on the route's stage, drawn in that
/// stage's own places and palettes.
#[test]
fn a_winner_who_carries_on_alone_goes_up_the_route() {
    let Some(rom) = rom() else { return };
    let m = won_by_p1(&rom);
    let stage = m.read().stage.expect("the carry-on names its stage");
    assert_ne!(stage, Stage::Sagat, "the choice ended with the match");
    on_stage(&m, &rom, stage, "in the carry-on");
}

/// A challenger who joins the winner's carry-on fights a new versus match
/// on the route's stage, drawn in its own places and palettes: the
/// choice ended with the match it was made for.
#[test]
fn a_challenger_who_joins_the_carry_on_fights_on_the_route_s_stage() {
    let Some(rom) = rom() else { return };
    let mut m = won_by_p1(&rom);
    let carried = m.read().stage.expect("the carry-on names its stage");
    let mut left = false;
    for f in 0..GAME_BY {
        m.set_cabinet_inputs((10..16).contains(&f), false, false, (40..46).contains(&f), false);
        m.step();
        left |= m.read().place != Place::Fight;
        if left && m.read().place == Place::Fight {
            break;
        }
    }
    let read = m.read();
    let humans = read.players.iter().flatten().filter(|p| p.who == P2).count();
    assert_eq!((read.place, humans), (Place::Fight, 1), "the challenger's fight");
    assert_eq!(read.stage, Some(carried), "the challenger fights on the carry-on's stage");
    on_stage(&m, &rom, carried, "for the challenger");
}

/// A game begun later with coins, once a directly started one has ended,
/// has no stage chosen: three drawn rounds end the versus game on Sagat's
/// stage, and two credits and P2's start begin another, on the route's
/// first.
#[test]
fn a_later_game_begun_with_coins_has_no_stage_chosen() {
    let Some(rom) = rom() else { return };
    let mut m = versus_on(&rom, Stage::Sagat);
    idle_until(&mut m, GAME_BY, "the game ends in the attract", |m| m.read().place == Place::Attract);
    let attract = m.state.frame;
    let mut fought = false;
    for f in 0..3000 {
        let coin = (10..16).contains(&f) || (30..36).contains(&f);
        m.set_cabinet_inputs(coin, false, false, (90..96).contains(&f), false);
        m.step();
        if m.read().place == Place::Fight {
            fought = true;
            break;
        }
    }
    assert!(fought, "a game begun with coins from frame {attract} reaches its fight");
    assert_eq!(m.read().stage, Some(Stage::Retsu), "the route's first stage");
    on_stage(&m, &rom, Stage::Retsu, "in the game begun with coins");
}

/// A snapshot carries the chosen stage, and the hash tells two stages
/// apart.
#[test]
fn a_snapshot_carries_the_chosen_stage() {
    let Some(rom) = rom() else { return };
    let sagat = versus_on(&rom, Stage::Sagat);
    let mut retsu = versus_on(&rom, Stage::Retsu);
    assert_ne!(sagat.gameplay_hash(), retsu.gameplay_hash(), "the stages are told apart");
    retsu.restore_snapshot(&sagat.save_snapshot());
    assert_eq!(retsu.read().stage, Some(Stage::Sagat), "restored");
    assert_eq!(retsu.gameplay_hash(), sagat.gameplay_hash(), "restored whole");
}

/// A one-player game goes up its route's stages: it has none to choose,
/// and a start that chooses one is refused before the machine powers on.
#[test]
#[should_panic(expected = "one player has no stage to choose")]
fn a_one_player_game_has_no_stage_to_choose() {
    let start = DirectStart::new(Players::OnePlayer, Country::Japan).on(Stage::Sagat);
    let _ = PowerOnMachine::start_fight(Vec::new(), Io::idle(), MatchConfig::faithful(), &start);
}

/// The ten, each the home of one opponent, in the order the ROM's first
/// route meets them; Ryu and Ken have none.
#[test]
fn each_of_the_ten_opponents_has_a_stage() {
    use lifted_engine::fighter_data::TournamentFighter::*;
    let opponents = [Retsu, Geki, Joe, Mike, Lee, Gen, Birdie, Eagle, Adon, Sagat];
    assert_eq!(Stage::ALL.map(Stage::owner), opponents);
    assert_eq!(Stage::ALL, PINNED.map(|p| p.0));
    for fighter in [Ryu, Ken].into_iter().chain(opponents) {
        let home = Stage::of(fighter);
        assert_eq!(home.map(Stage::owner), opponents.contains(&fighter).then_some(fighter), "{fighter:?}");
    }
}
