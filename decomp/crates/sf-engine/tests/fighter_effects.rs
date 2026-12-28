//! Projectiles and effects as typed data (ADR-0047): each 1987
//! fighter's effects load by name, the fight reads them from their typed
//! data with the ROM's bytes of them cleared, a fighter from outside the
//! ROM throws one, and the check at load walks them. They need the ROM
//! set, and skip without it.

mod tester;

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{Book, EffectEntry, EffectName, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::FULL_HEALTH;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };

/// Each fighter of 1987 has the effects his streams start, and what those
/// become, by name, each with an animation that shows a frame.
#[test]
fn every_1987_fighter_s_effects_load_by_name() {
    use EffectName::*;
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    let has = |fighter: TournamentFighter| -> Vec<EffectName> {
        let data = book.fighter(fighter).expect("loaded");
        for (name, template) in &data.templates {
            let animation = &data.animations[usize::from(template.animation.animation)];
            assert!(
                animation.entries.iter().any(|e| matches!(e, EffectEntry::Frame(_))),
                "{fighter:?}'s {name:?} shows a frame"
            );
        }
        data.templates.keys().copied().collect()
    };
    assert_eq!(has(TournamentFighter::Ryu), [Hadoken, Explosion]);
    assert_eq!(has(TournamentFighter::Ken), [Hadoken, Explosion]);
    assert_eq!(has(TournamentFighter::Sagat), [TigerShot, Explosion]);
    assert_eq!(has(TournamentFighter::Geki), [Smoke, SteepShuriken, MiddleShuriken, FlatShuriken, SpentShuriken]);
    let thrown: Vec<(TournamentFighter, Vec<EffectName>)> = TournamentFighter::ALL
        .iter()
        .map(|&f| (f, has(f)))
        .filter(|(_, names)| !names.is_empty())
        .collect();
    // No other fighter's stream starts an effect; nor does any start the
    // silent one, whose template is the ROM's alone.
    let throwers: Vec<TournamentFighter> = thrown.iter().map(|&(f, _)| f).collect();
    assert_eq!(throwers, [TournamentFighter::Ryu, TournamentFighter::Ken, TournamentFighter::Geki, TournamentFighter::Sagat]);
    assert!(!thrown.iter().any(|(_, names)| names.contains(&SilentEffect)), "{thrown:?}");
    // The Hadoken's template and animation are among the bytes the data
    // came from.
    let sources = book.sources();
    assert!(sources.iter().any(|r| r.contains(&HADOKEN)), "the Hadoken's template");
}

/// The fight reads Ryu's and Ken's Hadokens from their typed data: with
/// every byte of the ROM's they came from cleared, a fight in which both
/// throw them plays the same, frame by frame, and the read model shows
/// each projectile, whose it is and where.
#[test]
fn a_hadoken_is_read_from_its_typed_data() {
    let Some(rom) = rom() else { return };
    let fight = || PowerOnMachine::start_fight(rom.clone(), Io::idle(), MatchConfig::faithful(), &VERSUS).expect("the fight begins");
    let sources = Book::from_rom(&rom).sources();
    let (mut plain, mut cleared) = (fight(), fight());
    cleared.clear_rom(&sources);
    let mut seen = [Vec::new(), Vec::new()];
    for f in 0..1200 {
        // Each throws a Hadoken every two seconds: down, down-forward,
        // forward with a punch as forward comes, as the other fight tests'
        // script does.
        let t = f % 120;
        let (down, forward, punch) = (t < 4, (2..16).contains(&t), (4..6).contains(&t));
        for m in [&mut plain, &mut cleared] {
            m.set_p1_direction(forward, false, down, false);
            m.set_p1_buttons([punch, false, false, false, false, false]);
            m.set_p2_direction(false, forward, down, false);
            m.set_p2_buttons([punch, false, false, false, false, false]);
            m.step();
        }
        assert_eq!(plain.gameplay_hash(), cleared.gameplay_hash(), "{f} frames on");
        for p in plain.read().projectiles() {
            let k = usize::from(p.owner == PlayerId::P2);
            seen[k].push(p.x);
        }
    }
    assert!(plain.unrecovered().is_empty() && cleared.unrecovered().is_empty());
    for (k, xs) in seen.iter().enumerate() {
        assert!(xs.len() > 10, "player {k}'s projectile is read: {xs:?}");
        assert!(xs.windows(2).any(|w| w[0] != w[1]), "player {k}'s projectile travels");
    }
}

/// The test fighter throws a fireball of his own, from his typed data: it
/// travels to Ken, hits him, and is read through the read model as his.
#[test]
fn a_fighter_from_outside_the_rom_throws_a_projectile() {
    let Some(rom) = rom() else { return };
    let seats = [Some(Seat::Given(Box::new(tester::thrower()))), None];
    let mut m =
        PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins");
    let mut xs = Vec::new();
    let mut boxes = std::collections::BTreeSet::new();
    let mut hit = None;
    for f in 0..600u32 {
        m.set_p1_buttons([f % 120 < 4, false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        let read = m.read();
        for p in read.projectiles() {
            assert_eq!(p.owner, PlayerId::P1, "the fireball is his");
            xs.push(p.x);
            boxes.insert((p.half_width, p.half_height));
        }
        let ken = read.player(PlayerId::P2).expect("Ken");
        if hit.is_none() && ken.health < FULL_HEALTH {
            hit = Some(f);
        }
    }
    assert!(xs.len() > 10, "his fireball is read: {xs:?}");
    assert!(xs.windows(2).any(|w| w[1] > w[0]), "it travels towards Ken: {xs:?}");
    // It is his own: his box, and his step from frame to frame.
    assert_eq!(boxes, [(8, 8)].into(), "his fireball's box");
    let step = i16::from(tester::FIREBALL_STEP);
    assert!(xs.windows(2).filter(|w| w[1] > w[0]).all(|w| w[1] - w[0] == step), "his fireball's step: {xs:?}");
    assert!(hit.is_some(), "it hits Ken");
}

/// The Hadoken's template, and where it keeps what it does on the target.
const HADOKEN: u32 = 0x186dc;
const ON_TARGET: usize = 0x14;

/// The check at load walks the typed effects: a ROM whose Hadoken does on
/// the target what no routine does is refused, by its template.
#[test]
fn the_check_at_load_refuses_an_effect_it_does_not_know() {
    let Some(mut rom) = rom() else { return };
    lifted_engine::known::check(&rom).expect("the 1987 ROM is known");
    let at = HADOKEN as usize + ON_TARGET;
    rom[at..at + 4].copy_from_slice(&0x0007_fff0u32.to_be_bytes());
    let unknown = lifted_engine::known::check(&rom).expect_err("an unknown routine is refused");
    assert!(
        unknown.iter().any(|u| u.record == HADOKEN && u.address == 0x0007_fff0),
        "refused by its template: {unknown:?}"
    );
}
