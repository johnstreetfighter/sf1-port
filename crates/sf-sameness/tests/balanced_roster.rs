//! The balanced roster's tables, which the lifted engine gives each fighter
//! as his own typed data, are the translation's, data against data
//! (ADR-0061): every frame of each fighter's, his damage entries, his
//! attacks as the CPU's and his moves as they begin take the translation's
//! change of them, and nothing else is changed. The CPU's damage is checked
//! for the attacks the fighters have: the translation's is a function, with
//! no list of its own.

use std::collections::{BTreeMap, BTreeSet};

use lifted_engine::fighter_data::{build_player, Book, Entry, FighterData, Move, Place, TournamentFighter as Lifted};
use sf_engine::balanced_roster as old;

/// The frame whose hold a jump's time in the air takes: Ken's forward jump
/// kick's, which the translation names in its jump's length.
const IN_AIR: u32 = 0x03b30;

fn book() -> Option<(Vec<u8>, Book)> {
    let rom = sf_sameness::rom()?;
    let book = Book::from_rom(&rom);
    Some((rom, book))
}

/// Every frame of the fighter's, by his place for it.
fn frames(data: &FighterData) -> impl Iterator<Item = Place> + '_ {
    data.streams.iter().enumerate().flat_map(|(s, stream)| {
        (stream.entries.iter().enumerate())
            .filter(|(_, entry)| matches!(entry, Entry::Frame(_)))
            .map(move |(e, _)| Place { stream: s as u16, entry: e as u16 })
    })
}

#[test]
fn every_frame_takes_the_translation_s_change_of_it() {
    let Some((_, book)) = book() else { return };
    let mut patched = BTreeSet::new();
    let mut in_air = BTreeSet::new();
    for fighter in Lifted::ALL {
        let data = book.fighter(fighter).unwrap_or_else(|| panic!("{fighter:?} loads"));
        for frame in frames(data) {
            let at = book.rom_address(fighter, frame).expect("a frame the ROM has");
            let change = data.balanced.frames.iter().find(|c| c.frame == frame);
            let patch = old::frame_patch(at);
            let (hold, hittable) = (patch.and_then(|p| p.duration).or(old::ken_even_hold(at)), old::shoryuken_fall(at));
            let Some(change) = change else {
                assert!(patch.is_none() && hold.is_none() && !hittable, "{fighter:?} {at:#07x} is not changed");
                continue;
            };
            patched.insert(at);
            let boxes = (change.inner, change.outer, change.attack, change.body_front, change.adds_flags);
            let theirs = patch.map_or((None, None, None, None, 0), |p| (p.tight, p.loose, p.attack, p.body_front, p.flags_or));
            assert_eq!(boxes, theirs, "{fighter:?} {at:#07x}");
            assert_eq!((change.hold, change.hittable), (hold, hittable), "{fighter:?} {at:#07x}");
            if change.in_air {
                in_air.insert(at);
            }
        }
    }
    for p in old::FRAME_PATCHES {
        assert!(patched.contains(&p.frame), "{:#07x}, {}, is no fighter's", p.frame, p.reason);
    }
    assert!(patched.iter().any(|&at| old::ken_even_hold(at).is_some()), "Ken's holds are his");
    assert!(patched.iter().any(|&at| old::shoryuken_fall(at)), "the Shoryukens' falls are theirs");
    assert_eq!(in_air, BTreeSet::from([IN_AIR]));
}

#[test]
fn every_cpu_attack_s_damage_is_the_translation_s() {
    let Some((_, book)) = book() else { return };
    let mut hits = BTreeMap::new();
    let mut routines = BTreeSet::new();
    for fighter in Lifted::ALL {
        let data = book.fighter(fighter).expect("loaded");
        routines.extend(data.attacks.keys().map(|r| r.rom_address()));
        for hit in &data.balanced.cpu_hits {
            hits.insert(hit.routine.rom_address(), (hit.inner, hit.outer));
        }
    }
    assert!(!hits.is_empty(), "the CPU's attacks take the balanced roster's damage");
    for routine in routines {
        assert_eq!(hits.get(&routine).copied(), old::cpu_damage(routine), "{routine:#07x}");
    }
}

#[test]
fn ryu_s_ken_s_and_sagat_s_damage_entries_are_the_translation_s() {
    let Some((_, book)) = book() else { return };
    for fighter in Lifted::ALL {
        let data = book.fighter(fighter).expect("loaded");
        let entries: BTreeMap<u32, u8> = data
            .balanced
            .damage
            .iter()
            .map(|d| (book.damage_address(fighter, d.entry).expect("an entry the ROM has"), d.damage))
            .collect();
        for (&at, &damage) in &entries {
            let was = old::special_damage(at).or(old::shoto_entry_damage(at));
            assert_eq!(Some(damage), was, "{fighter:?} {at:#07x}");
        }
        // Ryu's and Ken's lights and specials, and Sagat's Tiger Shot.
        let wanted: Vec<u32> = match fighter {
            Lifted::Ryu | Lifted::Ken => vec![0x45b6e, 0x45b76, 0x45de0, 0x462e0, 0x462e8, 0x45eca, 0x4345e, 0x45f52, 0x46012],
            Lifted::Sagat => vec![0x436a8],
            _ => vec![],
        };
        for at in wanted {
            assert!(entries.contains_key(&at), "{fighter:?} has {at:#07x}");
        }
    }
}

#[test]
fn joe_s_second_strike_is_the_translation_s() {
    let Some((_, book)) = book() else { return };
    let joe = book.fighter(Lifted::Joe).expect("loaded");
    let strike = joe.balanced.second_strike.expect("Joe's kick into a straight");
    let after = book.rom_address(Lifted::Joe, strike.after.expect("on the ROM's stream")).expect("a ROM frame");
    let old_joe = sf_engine::roster::TournamentFighter::Joe;
    assert_eq!(old::second_hit_stun(Some(old_joe), strike.mv.0, after), None, "the first strike's last frame keeps its own");
    let stun = old::second_hit_stun(Some(old_joe), strike.mv.0, after + 0x20).expect("the second strike's");
    assert_eq!((strike.hit, strike.block), (stun.hit, stun.block));
    for fighter in Lifted::ALL.into_iter().filter(|&f| f != Lifted::Joe) {
        assert_eq!(book.fighter(fighter).expect("loaded").balanced.second_strike, None, "{fighter:?}");
    }
}

/// Ken's standing medium kick and Shoryuken begin with the translation's
/// hold and safety, as the ROM has his table, and no one else's move does.
#[test]
fn ken_s_moves_begin_as_the_translation_s() {
    let Some((_, book)) = book() else { return };
    for fighter in Lifted::ALL {
        let data = book.fighter(fighter).expect("loaded");
        for mv in (0..=u8::MAX).map(Move) {
            let changed = |&(hold, safe): &(Option<u8>, bool)| hold.is_some() || safe;
            let ours = data.balanced.starts.iter().find(|s| s.mv == mv).map(|s| (s.hold, s.safe)).filter(changed);
            let theirs = Some(old::ken_move_start(mv.0)).filter(|_| fighter == Lifted::Ken).filter(changed);
            assert_eq!(ours, theirs, "{fighter:?} {mv:?}");
        }
    }
    let ken = book.fighter(Lifted::Ken).expect("loaded");
    assert_eq!(ken.balanced.starts.len(), 2, "his standing medium kick and Shoryuken");
}

/// Joe's guard and Geki's walk forward take the translation's header boxes,
/// as the ROM has the two and as each is built for a player's side.
#[test]
fn joe_s_guard_and_geki_s_walk_begin_as_the_translation_s() {
    let Some((rom, book)) = book() else { return };
    let check = |what: &str, data: &lifted_engine::fighter_data::FighterData, fighter: Lifted| {
        let (mv, inner, outer) = match fighter {
            Lifted::Joe => (Move(0x04), old::JOE_STANDING_TIGHT, Some(old::JOE_STANDING_LOOSE)),
            _ => (Move(0x02), old::GEKI_WALK_TIGHT, None),
        };
        let start = data.balanced.starts.iter().find(|s| s.mv == mv).unwrap_or_else(|| panic!("{what} {fighter:?}"));
        assert_eq!((start.inner, start.outer), (Some(inner), outer), "{what} {fighter:?}");
    };
    for fighter in [Lifted::Joe, Lifted::Geki] {
        check("the ROM's", book.fighter(fighter).expect("loaded"), fighter);
    }
    let Some(art) = sf_sameness::art() else { return };
    // The built Sagat's Tiger Shot takes its damage, as the ROM's does, and
    // the light attacks he is built with from Ryu's entries take theirs, as
    // the translation's, which sets them by the entry, take them.
    let poses = sf_host::lifted::poses(&art, Lifted::Sagat).unwrap_or_else(|why| panic!("{why}"));
    let moves = sf_host::lifted::throw_moves(&art, Lifted::Sagat).unwrap_or_else(|why| panic!("{why}"));
    let sagat = build_player(&rom, Lifted::Sagat, &poses, &moves).unwrap_or_else(|why| panic!("Sagat: {why}"));
    let damage: Vec<u8> = sagat.balanced.damage.iter().map(|d| d.damage).collect();
    assert!(damage.contains(&old::special_damage(0x436a8).expect("the Tiger Shot's")), "{damage:?}");
    let lights: Vec<u8> = [0x45b6e, 0x45b76, 0x45de0, 0x462e0, 0x462e8, 0x45eca].into_iter().filter_map(old::shoto_entry_damage).collect();
    assert!(damage.iter().all(|d| *d == 10 || lights.contains(d)), "{damage:?}");
    for fighter in [Lifted::Joe, Lifted::Geki] {
        let poses = sf_host::lifted::poses(&art, fighter).unwrap_or_else(|why| panic!("{why}"));
        let moves = sf_host::lifted::throw_moves(&art, fighter).unwrap_or_else(|why| panic!("{why}"));
        let built = build_player(&rom, fighter, &poses, &moves).unwrap_or_else(|why| panic!("{fighter:?}: {why}"));
        check("the built", &built, fighter);
        if fighter == Lifted::Geki {
            continue;
        }
        if fighter == Lifted::Joe {
            // His kick into a straight runs the ROM's stream, as the
            // translation's bank Joe's: its first strike keeps its own stun.
            let strike = built.balanced.second_strike.expect("his second strike");
            assert!(strike.after.is_some(), "after his first strike, as the translation's bank Joe");
        }
    }
}
