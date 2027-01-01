//! A fight started directly (sf1-port's SM3, ADR-0039) is the one coins and
//! a start button begin. Given the random state the coin path's select
//! left, its first fight frame has the coin path's read model and the same
//! gameplay state but for what the skipped screens leave behind
//! (`direct::proof::without_leftovers`), and the two play 2,400 frames of
//! the same inputs alike, in the 1987 game and under Definitive Overhaul,
//! which seats each in SF1+ (ADR-0065). The read model also names every
//! route's opponents. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::direct::proof::{differences, gameplay, route_opponents, without_leftovers};
use lifted_engine::direct::{Country, DirectStart, Players, RandomState};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, TournamentFighter::*};
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// The lifted engine shows the title by this frame.
const TITLE: u32 = 1700;
/// The switch that, cleared, gives the select four countries.
const FOUR_COUNTRIES: u16 = 0x0400;
/// The frames both games play on from the first fight frame.
const PLAY_ON: u32 = 2400;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn four_countries() -> Io {
    Io { dsw2: Io::idle().dsw2 & !FOUR_COUNTRIES, ..Io::idle() }
}

/// The stick P1 holds from the select's opening, ten frames each.
type Stick = &'static [(bool, bool, bool, bool)];

const NONE: Stick = &[];
const RIGHT: Stick = &[(true, false, false, false)];
const DOWN: Stick = &[(false, false, true, false)];
/// The four-country map's corners are Japan and the USA above, England
/// and China below.
const DOWN_RIGHT: Stick = &[(false, false, true, false), (false, false, false, false), (true, false, false, false)];

/// The game reached by coins and a start button under `config`, P1's
/// stick moving the select to the country and its five seconds taking it,
/// at its first fight frame; and the random state as the select left it.
fn coin_path_with(
    rom: Vec<u8>,
    io: Io,
    players: Players,
    stick: Stick,
    config: MatchConfig,
) -> (PowerOnMachine, RandomState) {
    let mut m = PowerOnMachine::with_io(rom, io).with_match_config(config);
    let select = TITLE + 140;
    let mut random = None;
    for f in 1..TITLE + 3000 {
        let coin = (TITLE..TITLE + 6).contains(&f)
            || (players == Players::Versus && (TITLE + 20..TITLE + 26).contains(&f));
        let start = (TITLE + 80..TITLE + 86).contains(&f);
        let (s1, s2) = match players {
            Players::OnePlayer => (start, false),
            Players::Versus => (false, start),
        };
        m.set_cabinet_inputs(coin, false, s1, s2, false);
        let held = f.checked_sub(select).map(|i| (i / 10) as usize);
        let (r, l, d, u) = held.and_then(|i| stick.get(i).copied()).unwrap_or_default();
        m.set_p1_direction(r, l, d, u);
        let was = m.read().place;
        m.step();
        let now = m.read().place;
        if was == Place::Select && now != Place::Select {
            random = Some(m.random_state());
        }
        if now == Place::Fight {
            m.set_p1_direction(false, false, false, false);
            return (m, random.expect("the select was left"));
        }
    }
    panic!("no fight began");
}

/// The same in the 1987 game.
fn coin_path(rom: Vec<u8>, io: Io, players: Players, stick: Stick) -> (PowerOnMachine, RandomState) {
    coin_path_with(rom, io, players, stick, MatchConfig::faithful())
}

/// The same frame's inputs for both: P1, and P2 in versus, walk, jump and
/// press buttons.
fn play(m: &mut PowerOnMachine, f: u32, versus: bool) {
    let walk = f % 120 < 50;
    let jump = f % 200 == 90;
    let press = |b: u32| f % 37 == b;
    m.set_p1_direction(walk, !walk && f % 120 < 70, false, jump);
    m.set_p1_buttons([press(3), press(11), press(19), press(23), press(29), press(31)]);
    if versus {
        m.set_p2_direction(!walk, walk, f % 90 < 10, false);
        m.set_p2_buttons([press(5), press(13), false, press(17), false, press(7)]);
    }
}

/// The direct start of `start`, given the coin path's random state and
/// its configuration, is the coin path's game at the first fight frame and
/// for [`PLAY_ON`] frames.
fn same_fight((coin, random): (PowerOnMachine, RandomState), start: DirectStart, io: Io) {
    let rom = coin.program_rom().to_vec();
    let start = DirectStart { random: Some(random), ..start };
    let config = *coin.match_config();
    let direct = PowerOnMachine::start_fight(rom, io, config, &start).expect("the fight begins");
    let read = direct.read();
    assert_eq!(read.place, Place::Fight);
    let fighters = read.players.map(|p| p.and_then(|p| p.fighter));
    let [one, other] = start.fighters().map(Some);
    assert_eq!(fighters, [one, other, None], "{start:?}: the fighters it names");
    assert_eq!(coin.read(), read, "{start:?}: the read model at the first fight frame");
    let first = [direct.save_snapshot(), coin.save_snapshot()];
    let compare = |coin: &PowerOnMachine, direct: &PowerOnMachine, when: &str| {
        let coin = coin.save_snapshot();
        let direct = without_leftovers(direct.save_snapshot(), &coin, [&first[0], &first[1]]);
        let differ = differences(&coin, &direct);
        assert!(gameplay(&coin) == gameplay(&direct), "{start:?}: the state {when}: {differ:#?}");
    };
    compare(&coin, &direct, "at the first fight frame");
    let (mut coin, mut direct) = (coin, direct);
    let versus = start.players == Players::Versus;
    for f in 0..PLAY_ON {
        play(&mut coin, f, versus);
        play(&mut direct, f, versus);
        coin.step();
        direct.step();
        assert_eq!(coin.read(), direct.read(), "{start:?}: the read model {f} frames on");
    }
    compare(&coin, &direct, "after the play");
}

#[test]
fn a_one_player_game_started_directly_is_the_one_coins_and_start_begin_in_each_country() {
    let Some(rom) = rom() else { return };
    for (country, io, stick) in [
        (Country::Japan, Io::idle(), NONE),
        (Country::Usa, Io::idle(), RIGHT),
        (Country::China, four_countries(), DOWN_RIGHT),
        (Country::England, four_countries(), DOWN),
    ] {
        let coin = coin_path(rom.clone(), io, Players::OnePlayer, stick);
        same_fight(coin, DirectStart { players: Players::OnePlayer, country, random: None }, io);
    }
}

#[test]
fn a_versus_game_started_directly_is_the_one_coins_and_start_begin() {
    let Some(rom) = rom() else { return };
    for (country, stick) in [(Country::Japan, NONE), (Country::Usa, RIGHT)] {
        let coin = coin_path(rom.clone(), Io::idle(), Players::Versus, stick);
        same_fight(coin, DirectStart { players: Players::Versus, country, random: None }, Io::idle());
    }
}

#[test]
fn under_definitive_overhaul_a_game_started_directly_is_the_one_coins_and_start_begin() {
    let Some(rom) = rom() else { return };
    let definitive = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    for players in [Players::OnePlayer, Players::Versus] {
        let coin = coin_path_with(rom.clone(), Io::idle(), players, NONE, definitive);
        let seated = coin.0.read().players.iter().flatten().all(|p| p.style.is_some() && p.sub_hp == Some(960));
        assert!(seated, "{players:?}: the coin path seats each in a style, with all his sub-HP");
        same_fight(coin, DirectStart { players, country: Country::Japan, random: None }, Io::idle());
    }
}

/// The service mode's switch keeps the cabinet out of the attract mode, so
/// no fight can start there.
#[test]
fn no_fight_starts_directly_in_the_service_mode() {
    let Some(rom) = rom() else { return };
    let io = Io { dsw1: Io::idle().dsw1 & !0x8000, ..Io::idle() };
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    assert!(PowerOnMachine::start_fight(rom, io, MatchConfig::faithful(), &start).is_none());
}

/// The read model names every opponent on each country's route, in the
/// route's order: two in each country, Thailand last. A one-player direct
/// start's opponent is the route's first.
#[test]
fn each_route_s_opponents_are_named_in_the_route_s_order() {
    let Some(rom) = rom() else { return };
    let japan = [Retsu, Geki];
    let (china, usa, england, thailand) = ([Lee, Gen], [Joe, Mike], [Birdie, Eagle], [Adon, Sagat]);
    for (country, order) in [
        (Country::Japan, [japan, usa, china, england, thailand]),
        (Country::China, [china, england, japan, usa, thailand]),
        (Country::Usa, [usa, japan, england, china, thailand]),
        (Country::England, [england, china, usa, japan, thailand]),
    ] {
        let want: Vec<_> = order.concat().into_iter().map(Some).collect();
        assert_eq!(route_opponents(&rom, country), want, "{country:?}'s route");
        let start = DirectStart { players: Players::OnePlayer, country, random: None };
        assert_eq!(start.fighters(), [Ryu, order[0][0]], "{country:?}'s first opponent");
    }
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    assert_eq!(start.fighters(), [Ryu, Ken]);
}
