//! The CPU's ten as the bank builds them for a player's side (ADR-0050),
//! from a copy of their poses in `tests/fighters/`: the shipped art's,
//! which sf-sameness keeps the same. They need the ROM set, and skip
//! without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{build_player, Poses, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::FULL_HEALTH;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };

/// The most frames he walks in for, and how near he walks: inside the
/// blast's reach, about 110 pixels from his centre.
const WALK_IN: u32 = 300;
const IN_REACH: i16 = 80;

/// The Kiai Shot's damage on a hit, as the bank builds it.
const KIAI_DAMAGE: u16 = 14;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn retsu_s_poses() -> Poses {
    serde_json::from_str(include_str!("fighters/retsu-poses.json")).expect("his poses read")
}

/// Retsu, built, on a person's side against the ROM's Ken: his Kiai Shot,
/// on the Hadoken's command, flies from his palm and lands its own damage.
#[test]
fn retsu_on_a_person_s_side_lands_the_kiai_shot() {
    let Some(rom) = rom() else { return };
    let retsu = build_player(&rom, TournamentFighter::Retsu, &retsu_s_poses()).expect("Retsu builds");
    let seats = [Some(Seat::Given(Box::new(retsu))), None];
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins");
    // He first walks in to the blast's reach, which is short.
    let gap = |m: &PowerOnMachine| {
        let read = m.read();
        let x = |who| read.player(who).expect("in the fight").x;
        x(PlayerId::P2) - x(PlayerId::P1)
    };
    for _ in 0..WALK_IN {
        if gap(&m) <= IN_REACH {
            break;
        }
        m.set_p1_direction(true, false, false, false);
        m.step();
    }
    let gap = gap(&m);
    assert!(gap <= IN_REACH, "he walks in: {gap} pixels apart");
    let (mut first_hit, mut flew) = (None, false);
    for f in 0..600 {
        // Down, down-forward, forward with a punch as forward comes, every
        // two seconds.
        let t = f % 120;
        let (down, forward, punch) = (t < 4, (2..16).contains(&t), (4..6).contains(&t));
        m.set_p1_direction(forward, false, down, false);
        m.set_p1_buttons([punch, false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        let read = m.read();
        flew |= read.projectiles().any(|p| p.owner == PlayerId::P1);
        let ken = read.player(PlayerId::P2).expect("Ken").health;
        if first_hit.is_none() && ken < FULL_HEALTH {
            first_hit = Some(ken);
        }
    }
    assert!(flew, "his blast flies");
    assert_eq!(first_hit, Some(FULL_HEALTH - KIAI_DAMAGE), "the Kiai Shot's own damage, {gap} pixels apart");
}

/// His jump punch and jump kick as the bank builds them.
const JUMP_PUNCH: u8 = 0x20;
const JUMP_KICK: u8 = 0x23;

/// Retsu, built, on a person's side: the top of his jump straight up
/// starts his own jump punch, and his own jump kick, with the button
/// pressed on the way up (its strength counts once it is let go).
#[test]
fn retsu_s_jump_tops_start_his_own_jump_attacks() {
    let Some(rom) = rom() else { return };
    let retsu = build_player(&rom, TournamentFighter::Retsu, &retsu_s_poses()).expect("Retsu builds");
    for (button, attack) in [(0, JUMP_PUNCH), (3, JUMP_KICK)] {
        let seats = [Some(Seat::Given(Box::new(retsu.clone()))), None];
        let mut m = PowerOnMachine::start_fight_with(rom.clone(), Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins");
        let mut slots = Vec::new();
        for f in 0..90 {
            let mut buttons = [false; 6];
            buttons[button] = (6..10).contains(&f);
            m.set_p1_direction(false, false, false, f < 4);
            m.set_p1_buttons(buttons);
            m.step();
            assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
            let slot = m.read().player(PlayerId::P1).expect("Retsu").current_move.slot;
            if slots.last() != Some(&slot) {
                slots.push(slot);
            }
        }
        assert!(slots.contains(&attack), "his jump starts {attack:#04x}: {slots:x?}");
    }
}
