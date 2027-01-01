//! Each player's style (ADR-0065): the 1987 style or SF1+, as a direct
//! start names it, SF1+ unless it does. A style is seated while the
//! balanced roster is on, in a game: the read model names it then, and
//! names none in the 1987 game or the attract demo. A seated fighter's
//! health is kept in sub-HP, twenty to each quarter of a cell, out of 960.
//! The fights need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::direct::{Country, DirectStart, Driver, Entrant, Players, Seat, Side};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::TournamentFighter;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, ReadModel, FULL_SUB_HP};
use lifted_engine::style::{Family, Loadout, Revision, Style};
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
const ONE_PLAYER: DirectStart = DirectStart { players: Players::OnePlayer, country: Country::Usa, random: None };

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

/// Who is in the fight, and the style the read model names each in.
fn styles(read: &ReadModel) -> Vec<(PlayerId, Option<Style>)> {
    read.players.iter().flatten().map(|p| (p.who, p.style)).collect()
}

/// Who is in the fight, and the sub-HP each has left.
fn sub_hp(read: &ReadModel) -> Vec<(PlayerId, Option<u16>)> {
    read.players.iter().flatten().map(|p| (p.who, p.sub_hp)).collect()
}

fn versus(rom: &[u8], config: MatchConfig, styles: [Option<Style>; 2]) -> PowerOnMachine {
    PowerOnMachine::start_fight_styled(rom.to_vec(), Io::idle(), config, &VERSUS, [None, None], styles)
        .expect("the fight begins")
}

fn one_player(rom: &[u8], config: MatchConfig, style: Option<Style>) -> PowerOnMachine {
    PowerOnMachine::start_fight_styled(rom.to_vec(), Io::idle(), config, &ONE_PLAYER, [None, None], [style, None])
        .expect("the fight begins")
}

/// A fight of three (ADR-0043): P1's Ryu on the left, P2's Ken and the
/// CPU's Retsu on the right.
fn three(rom: &[u8], config: MatchConfig) -> PowerOnMachine {
    let entrants = [
        Entrant { seat: Seat::Fighter(TournamentFighter::Ryu), side: Side::Left, driver: Driver::Person },
        Entrant { seat: Seat::Fighter(TournamentFighter::Ken), side: Side::Right, driver: Driver::Person },
        Entrant { seat: Seat::Fighter(TournamentFighter::Retsu), side: Side::Right, driver: Driver::Cpu },
    ];
    PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), config, &VERSUS, entrants).expect("the fight begins")
}

use PlayerId::{Cpu, P1, P2};

#[test]
fn a_style_is_a_revision_and_a_loadout_of_a_family() {
    assert_eq!(Style::default(), Style::SF1_PLUS, "a seat takes SF1+ unless its style is named");
    let the_1987 = Style::ARCADE_1987;
    assert_eq!(
        (the_1987.revision(), the_1987.loadout(), the_1987.family()),
        (Revision::Arcade1987, Loadout::Standard, Family::Sf1987)
    );
    let sf1_plus = Style::SF1_PLUS;
    assert_eq!(
        (sf1_plus.revision(), sf1_plus.loadout(), sf1_plus.family()),
        (Revision::Sf1Plus, Loadout::Standard, Family::Sf1Plus)
    );
}

#[test]
fn without_the_balanced_roster_nobody_is_seated() {
    let Some(rom) = rom() else { return };
    let the_1987 = Some(Style::ARCADE_1987);
    let faithful = MatchConfig::faithful();
    let mut custom = MatchConfig::from_preset(Preset::Custom);
    custom.set_balanced_roster(false);
    for (what, m) in [
        ("Faithful 1987, versus", versus(&rom, faithful, [the_1987, None])),
        ("Faithful 1987, one player", one_player(&rom, faithful, the_1987)),
        ("Faithful 1987, a fight of three", three(&rom, faithful)),
        ("Classic Competitive", versus(&rom, MatchConfig::from_preset(Preset::ClassicCompetitive), [None, None])),
        ("Pure Footsies", versus(&rom, MatchConfig::from_preset(Preset::PureFootsies1987Plus), [None, None])),
        ("Custom without the balanced roster", versus(&rom, custom, [None, the_1987])),
    ] {
        let read = m.read();
        assert_eq!(read.place, Place::Fight, "{what}");
        assert!(!styles(&read).is_empty(), "{what}: the fighters are read");
        assert!(styles(&read).iter().all(|&(_, style)| style.is_none()), "{what}: {:?}", styles(&read));
        assert!(sub_hp(&read).iter().all(|&(_, left)| left.is_none()), "{what}: {:?}", sub_hp(&read));
    }
}

#[test]
fn under_the_balanced_roster_each_is_seated_in_sf1_plus_unless_named() {
    let Some(rom) = rom() else { return };
    let sf1_plus = Some(Style::SF1_PLUS);
    let definitive = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    let roster_alone = MatchConfig::faithful().with_balanced_roster(true);
    for (what, m, seated) in [
        ("versus", versus(&rom, definitive, [None, None]), vec![(P1, sf1_plus), (P2, sf1_plus)]),
        ("one player", one_player(&rom, definitive, None), vec![(P1, sf1_plus), (Cpu, sf1_plus)]),
        ("a fight of three", three(&rom, definitive), vec![(P1, sf1_plus), (P2, sf1_plus), (Cpu, sf1_plus)]),
        (
            "the balanced roster alone, over the 1987 game",
            versus(&rom, roster_alone, [None, None]),
            vec![(P1, sf1_plus), (P2, sf1_plus)],
        ),
    ] {
        let read = m.read();
        assert_eq!(styles(&read), seated, "{what}");
        let full: Vec<_> = seated.iter().map(|&(who, _)| (who, Some(960))).collect();
        assert_eq!(sub_hp(&read), full, "{what}: each begins with all his sub-HP");
    }
}

#[test]
fn a_direct_start_names_the_people_s_styles_and_the_cpu_takes_the_one_s_he_fights() {
    let Some(rom) = rom() else { return };
    let (the_1987, sf1_plus) = (Some(Style::ARCADE_1987), Some(Style::SF1_PLUS));
    let definitive = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    for (what, m, seated) in [
        ("P1 in 1987", versus(&rom, definitive, [the_1987, None]), vec![(P1, the_1987), (P2, sf1_plus)]),
        ("P2 in 1987", versus(&rom, definitive, [None, the_1987]), vec![(P1, sf1_plus), (P2, the_1987)]),
        ("both named", versus(&rom, definitive, [sf1_plus, the_1987]), vec![(P1, sf1_plus), (P2, the_1987)]),
        ("one player in 1987", one_player(&rom, definitive, the_1987), vec![(P1, the_1987), (Cpu, the_1987)]),
    ] {
        let read = m.read();
        assert_eq!(styles(&read), seated, "{what}");
        assert!(sub_hp(&read).iter().all(|&(_, left)| left == Some(FULL_SUB_HP)), "{what}: {:?}", sub_hp(&read));
    }
}

/// A versus fight under Definitive Overhaul, Ryu as P1 on the left and Ken
/// as P2 on the right, once both stand.
fn standing(rom: &[u8]) -> PowerOnMachine {
    let mut m = versus(rom, MatchConfig::from_preset(Preset::DefinitiveOverhaul), [None, None]);
    let stand = |m: &PowerOnMachine, who| m.read().player(who).is_some_and(|p| p.current_move.name == Some("stance"));
    for _ in 0..600 {
        if stand(&m, P1) && stand(&m, P2) {
            break;
        }
        m.step();
    }
    assert!(stand(&m, P1) && stand(&m, P2), "both stand");
    m
}

/// A player's health and sub-HP.
fn left(m: &PowerOnMachine, who: PlayerId) -> (u16, Option<u16>) {
    let reading = *m.read().player(who).expect("in the fight");
    (reading.health, reading.sub_hp)
}

/// `who` makes the Hadoken's command with the light punch toward the
/// other, who stands still or holds away to guard, over 200 frames: the
/// other's health and sub-HP on each frame.
fn hadoken_at(m: &mut PowerOnMachine, who: PlayerId, guarded: bool) -> Vec<(u16, Option<u16>)> {
    let other = if who == P1 { P2 } else { P1 };
    let mut seen = Vec::new();
    for frame in 0..200 {
        let (down, toward) = match frame {
            0..3 => (true, false),
            3..5 => (true, true),
            5..8 => (false, true),
            _ => (false, false),
        };
        let punch = [(6..8).contains(&frame), false, false, false, false, false];
        if who == P1 {
            m.set_p1_direction(toward, false, down, false);
            m.set_p1_buttons(punch);
            m.set_p2_direction(guarded, false, false, false);
            m.set_p2_buttons([false; 6]);
        } else {
            m.set_p2_direction(false, toward, down, false);
            m.set_p2_buttons(punch);
            m.set_p1_direction(false, guarded, false, false);
            m.set_p1_buttons([false; 6]);
        }
        m.step();
        seen.push(left(m, other));
    }
    seen
}

#[test]
fn a_seated_fighter_s_health_is_kept_in_sub_hp() {
    let Some(rom) = rom() else { return };
    // The fighter export's SF1+ Hadoken takes 180 of the 960: the
    // balanced roster's 9 quarters of a cell.
    let ken = hadoken_at(&mut standing(&rom), P1, false);
    assert_eq!(ken.first(), Some(&(48, Some(960))), "Ken is whole");
    assert_eq!(ken.last(), Some(&(39, Some(780))), "the Hadoken hits once: {ken:?}");
    for &(health, left) in &ken {
        assert_eq!(left, Some(health * 20), "twenty to each quarter");
    }
}

/// sf1-port's judge weighs a time over by sub-HP while both are seated:
/// Ken kept at one sub-point by a guarded Hadoken loses to Ryu at a whole
/// point, though each has one point of health. The next round is set up
/// with the kept sub-point forgotten.
#[test]
fn a_time_over_weighs_the_seated_by_their_sub_hp() {
    let Some(rom) = rom() else { return };
    let mut m = standing(&rom);
    // Five Hadokens hit, 9 points each, and each guarded one takes 1.
    for (who, other) in [(P1, P2), (P2, P1)] {
        for _ in 0..5 {
            hadoken_at(&mut m, who, false);
        }
        assert_eq!(left(&m, other), (3, Some(60)), "{other:?} after five hits");
        for _ in 0..2 {
            hadoken_at(&mut m, who, true);
        }
        assert_eq!(left(&m, other), (1, Some(20)), "{other:?} after two guarded");
        if other == P2 {
            hadoken_at(&mut m, who, true);
            assert_eq!(left(&m, other), (1, Some(1)), "Ken is kept at one sub-point");
        }
    }
    let idle = |m: &mut PowerOnMachine| {
        m.set_p1_direction(false, false, false, false);
        m.set_p1_buttons([false; 6]);
        m.set_p2_direction(false, false, false, false);
        m.set_p2_buttons([false; 6]);
        m.step();
    };
    let wins = |m: &PowerOnMachine| [P1, P2].map(|who| m.read().player(who).map_or(0, |p| p.wins));
    for _ in 0..8000 {
        if wins(&m) != [0, 0] || m.read().round_winner.is_some() {
            break;
        }
        idle(&mut m);
    }
    let read = m.read();
    assert_eq!((read.timer, read.round_winner, wins(&m)), (0, Some(P1), [1, 0]), "the time ran out, and Ryu won");
    let ken_kept = |m: &PowerOnMachine| m.rules().kept_at_one_sub_hp[P2 as usize];
    assert!(ken_kept(&m), "Ken is kept at the round's end");
    let whole = |m: &PowerOnMachine| {
        let read = m.read();
        read.round == 2 && [P1, P2].into_iter().all(|who| read.player(who).is_some_and(|p| p.health == 48))
    };
    for _ in 0..2000 {
        if whole(&m) {
            break;
        }
        idle(&mut m);
    }
    assert!(whole(&m), "the next round is set up");
    assert_eq!((ken_kept(&m), left(&m, P2)), (false, (48, Some(960))), "the kept sub-point is forgotten");
}

#[test]
#[should_panic(expected = "one player has no P2 style to name")]
fn one_player_has_no_p2_style_to_name() {
    let _ = PowerOnMachine::start_fight_styled(
        Vec::new(),
        Io::idle(),
        MatchConfig::from_preset(Preset::DefinitiveOverhaul),
        &ONE_PLAYER,
        [None, None],
        [None, Some(Style::ARCADE_1987)],
    );
}

#[test]
fn the_attract_demo_seats_nobody() {
    let Some(rom) = rom() else { return };
    let mut m = PowerOnMachine::with_io(rom, Io::idle())
        .with_match_config(MatchConfig::from_preset(Preset::DefinitiveOverhaul));
    for _ in 0..4000 {
        m.step();
        let read = m.read();
        if read.place == Place::Attract && !styles(&read).is_empty() {
            assert!(styles(&read).iter().all(|&(_, style)| style.is_none()), "{:?}", styles(&read));
            return;
        }
    }
    panic!("the demo's fighters are read");
}
