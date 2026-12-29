//! The one check of data against data (CT2, ADR-0046): Ryu and Ken in the
//! 1987 style pass it, their tables and their moves as played; the CPU's
//! ten pass it on their tables; and a frame changed on purpose fails it,
//! named by fighter, style, move, frame and field. Those need the ROM set,
//! and skip without it. The list's own tests need nothing.

use lifted_engine::fighter_data::{build_player, TournamentFighter};
use sf_sameness::played;
use std::path::PathBuf;
use sf_sameness::{check, Difference, Export, Field, Intended, STYLE};

/// Where the export's table of `fighter` in the 1987 style came from.
fn table_from(fighter: TournamentFighter) -> Vec<String> {
    let export = Export::of(fighter);
    let style = export.style(STYLE).expect("the 1987 style");
    let mut from: Vec<String> =
        style["table"].as_array().expect("a table").iter().map(|e| e["from"].as_str().expect("from").to_owned()).collect();
    from.dedup();
    from
}

/// Ryu and Ken, their tables and the export's 54 far moves of each,
/// played under the fixes the export played them under.
#[test]
fn ryu_and_ken_in_1987_pass_the_check() {
    let Some(book) = sf_sameness::book() else { return };
    let Some(base) = played::versus(played::export_rules()) else { return };
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        assert_eq!(table_from(fighter), ["ROM table"], "{fighter:?}: the export read the ROM's table");
        let moves = played::compare_far(&base, fighter, STYLE);
        let report = check(fighter, STYLE, book.fighter(fighter).expect("loaded"), Some(&moves));
        for d in report.unlisted() {
            eprintln!("{d}");
        }
        assert_eq!(report.failure(), None, "{fighter:?}");
        assert_eq!(report.table, 31, "{fighter:?}: every table move is compared");
        assert_eq!(report.played, 54, "{fighter:?}: every far move is played");
    }
}

/// The ten the lifted engine builds as the old port's bank built them for
/// a player's side (ADR-0050).
const BUILT: [TournamentFighter; 7] = [
    TournamentFighter::Retsu,
    TournamentFighter::Geki,
    TournamentFighter::Joe,
    TournamentFighter::Mike,
    TournamentFighter::Lee,
    TournamentFighter::Gen,
    TournamentFighter::Birdie,
];

/// The recipe's name of one of the ten.
fn recipe(fighter: TournamentFighter) -> String {
    format!("{fighter:?}").to_lowercase()
}

/// Each of the ten the lifted engine builds as the bank built him, from
/// the shipped art's poses, passes the check on the export's whole table
/// of him; the moves of later eras the bank gives every fighter are not
/// his 1987 table's, and the list says so.
#[test]
fn the_ten_as_the_bank_builds_them_pass_the_check() {
    let Some(rom) = sf_sameness::rom() else { return };
    let list = Intended::load();
    let mut failed = Vec::new();
    for fighter in BUILT {
        let poses = sf_sameness::poses(&recipe(fighter)).expect("the ROM set is here");
        let data = build_player(&rom, fighter, &poses).unwrap_or_else(|why| panic!("{fighter:?}: {why}"));
        let report = check(fighter, STYLE, &data, None);
        for d in report.unlisted() {
            eprintln!("{d}");
        }
        for u in &report.unmet {
            eprintln!("{u}");
        }
        failed.extend(report.failure());
        // Every move of the export's table is compared but the later eras',
        // which the list names.
        let exported = Export::of(fighter).style(STYLE).expect("the 1987 style")["table"].as_array().expect("a table").clone();
        let later = exported
            .iter()
            .filter(|m| list.covering(&difference(fighter, STYLE, m["slot"].as_u64().expect("a slot") as u8, Field::NoSuchMove)).is_some())
            .count();
        // The Alpha counter, and the bank's Alpha layer for Gen and Birdie.
        let listed = match fighter {
            TournamentFighter::Gen => 12,
            TournamentFighter::Birdie => 5,
            _ => 1,
        };
        assert_eq!(later, listed, "{fighter:?}: the later eras' moves the list names");
        assert_eq!(report.table, exported.len() - later, "{fighter:?}: every move but the later eras' is compared");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// The lifted engine's own tests build the ten from a copy of their poses,
/// since its crates have no art. Each copy is the shipped art's; with
/// `UPDATE_FIGHTER_FILES` set it is written again.
#[test]
fn the_lifted_engine_s_copies_of_their_poses_are_the_art_s() {
    for fighter in BUILT {
        let Some(poses) = sf_sameness::poses(&recipe(fighter)) else { return };
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../decomp/crates/sf-engine/tests/fighters")
            .join(format!("{}-poses.json", recipe(fighter)));
        let text = serde_json::to_string_pretty(&poses).expect("poses write") + "\n";
        if std::env::var_os("UPDATE_FIGHTER_FILES").is_some() {
            std::fs::write(&path, &text).expect("the copy writes");
        }
        let copy = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(copy == text, "{fighter:?}: {} is not the art's poses (UPDATE_FIGHTER_FILES=1 writes it)", path.display());
    }
}

/// The CPU's ten, whose 1987 style in the export is the old port's table of
/// each as a player's fighter: where it differs from theirs, the list says
/// why, and each slot it lists does differ.
#[test]
fn the_cpu_s_ten_pass_the_check_on_their_tables() {
    let Some(book) = sf_sameness::book() else { return };
    let mut failed = Vec::new();
    for &fighter in TournamentFighter::ALL[2..].iter().filter(|f| !BUILT.contains(f)) {
        assert_eq!(table_from(fighter), ["player table"], "{fighter:?}: the export read the bank's table");
        let report = check(fighter, STYLE, book.fighter(fighter).expect("loaded"), None);
        for d in report.unlisted() {
            eprintln!("{d}");
        }
        for u in &report.unmet {
            eprintln!("{u}");
        }
        failed.extend(report.failure());
        assert_eq!(report.table, 13, "{fighter:?}: every one of his moves is compared");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// A negative control: Ryu's standing frame with its tight hurtbox moved a
/// pixel fails the check, which names where, never by address.
#[test]
fn a_changed_frame_fails_the_check_by_name() {
    let Some(book) = sf_sameness::book() else { return };
    let mut ryu = book.fighter(TournamentFighter::Ryu).expect("loaded").clone();
    ryu.moves[0].body.inner[2] += 1;
    let report = check(TournamentFighter::Ryu, STYLE, &ryu, None);
    let first = report.failure().expect("the changed frame fails the check");
    for named in ["Ryu", STYLE, "slot 0", "Frames", "frame 1", "tight"] {
        assert!(first.contains(named), "{first:?} names {named}");
    }
    assert!(!first.contains("0x"), "{first:?} names no address");
    assert_eq!(report.unlisted().len(), 1, "only the changed move differs");
}

/// A negative control for the moves as played: Ryu's, played in the 1987
/// game with every fix off, are not the export's, which was played under
/// Definitive Overhaul, and the check names the first that differs.
#[test]
fn moves_played_under_other_rules_fail_the_check() {
    let Some(book) = sf_sameness::book() else { return };
    let Some(base) = played::versus(lifted_engine::config::MatchConfig::faithful()) else { return };
    let ryu = TournamentFighter::Ryu;
    let moves = played::compare_far(&base, ryu, STYLE);
    let report = check(ryu, STYLE, book.fighter(ryu).expect("loaded"), Some(&moves));
    let first = report.failure().expect("the 1987 game's moves fail the check");
    assert!(first.starts_with(&format!("Ryu {STYLE}, slot")), "{first}");
    assert!(first.contains("game frame"), "{first:?} names the game frame");
    assert!(!first.contains("0x"), "{first:?} names no address");
    eprintln!("{} moves differ; the first: {first}", report.unlisted().len());
}

fn difference(fighter: TournamentFighter, style: &str, slot: u8, field: Field) -> Difference {
    Difference { fighter, style: style.into(), slot, name: None, field, frame: None, ours: String::new(), theirs: String::new() }
}

/// A listed difference covers only its own fighters, style, slots and
/// field.
#[test]
fn the_list_covers_only_what_it_names() {
    let list = Intended::load();
    let eagle = TournamentFighter::Eagle;
    assert!(list.covering(&difference(eagle, STYLE, 4, Field::Frames)).is_some(), "listed");
    assert!(list.covering(&difference(TournamentFighter::Ryu, STYLE, 4, Field::Frames)).is_none(), "another fighter");
    assert!(list.covering(&difference(eagle, "Sf1Plus / Standard", 4, Field::Frames)).is_none(), "another style");
    assert!(list.covering(&difference(eagle, STYLE, 12, Field::Frames)).is_none(), "another slot");
    assert!(list.covering(&difference(eagle, STYLE, 4, Field::Played)).is_none(), "another field");
    assert!(list.covering(&difference(eagle, STYLE, 12, Field::NoSuchMove)).is_none(), "below the slots it starts from");
    assert!(list.covering(&difference(eagle, STYLE, 30, Field::NoSuchMove)).is_some(), "from 13 on");
}

/// A listed difference that is not found is stale: Eagle's slots 4 to 8
/// are listed as differing, and with slot 4 found the same, the list names
/// it.
#[test]
fn a_listed_difference_not_found_is_named() {
    let list = Intended::load();
    let eagle = TournamentFighter::Eagle;
    let mut found: Vec<Difference> = (5..=8).map(|slot| difference(eagle, STYLE, slot, Field::Frames)).collect();
    found.extend((9..=11).map(|slot| difference(eagle, STYLE, slot, Field::End)));
    found.push(difference(eagle, STYLE, 13, Field::NoSuchMove));
    let unmet = list.unmet(eagle, STYLE, &Field::TABLE, &found);
    assert_eq!(unmet.len(), 1, "{unmet:?}");
    assert!(unmet[0].contains("Frames") && unmet[0].contains("[4]"), "{unmet:?}");
    found.push(difference(eagle, STYLE, 4, Field::Frames));
    assert!(list.unmet(eagle, STYLE, &Field::TABLE, &found).is_empty(), "with slot 4 found");
}
