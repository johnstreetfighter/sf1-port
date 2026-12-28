//! The one check of data against data (CT2, ADR-0046): Ryu and Ken in the
//! 1987 style pass it, their tables and their moves as played; the CPU's
//! ten pass it on their tables; and a frame changed on purpose fails it,
//! named by fighter, style, move, frame and field. Those need the ROM set,
//! and skip without it. The list's own tests need nothing.

use lifted_engine::fighter_data::TournamentFighter;
use sf_sameness::played;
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

/// The CPU's ten, whose 1987 style in the export is the old port's table of
/// each as a player's fighter: where it differs from theirs, the list says
/// why, and each slot it lists does differ.
#[test]
fn the_cpu_s_ten_pass_the_check_on_their_tables() {
    let Some(book) = sf_sameness::book() else { return };
    let mut failed = Vec::new();
    for &fighter in &TournamentFighter::ALL[2..] {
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
    let retsu = TournamentFighter::Retsu;
    assert!(list.covering(&difference(retsu, STYLE, 4, Field::Frames)).is_some(), "listed");
    assert!(list.covering(&difference(TournamentFighter::Ryu, STYLE, 4, Field::Frames)).is_none(), "another fighter");
    assert!(list.covering(&difference(retsu, "Sf1Plus / Standard", 4, Field::Frames)).is_none(), "another style");
    assert!(list.covering(&difference(retsu, STYLE, 12, Field::Frames)).is_none(), "another slot");
    assert!(list.covering(&difference(retsu, STYLE, 4, Field::Played)).is_none(), "another field");
    assert!(list.covering(&difference(retsu, STYLE, 12, Field::NoSuchMove)).is_none(), "below the slots it starts from");
    assert!(list.covering(&difference(retsu, STYLE, 30, Field::NoSuchMove)).is_some(), "from 13 on");
}

/// A listed difference that is not found is stale: Retsu's slots 4 to 8
/// are listed as differing, and with slot 4 found the same, the list names
/// it.
#[test]
fn a_listed_difference_not_found_is_named() {
    let list = Intended::load();
    let retsu = TournamentFighter::Retsu;
    let mut found: Vec<Difference> = (5..=8).map(|slot| difference(retsu, STYLE, slot, Field::Frames)).collect();
    found.extend((9..=11).map(|slot| difference(retsu, STYLE, slot, Field::End)));
    found.push(difference(retsu, STYLE, 13, Field::NoSuchMove));
    let unmet = list.unmet(retsu, STYLE, &Field::TABLE, &found);
    assert_eq!(unmet.len(), 1, "{unmet:?}");
    assert!(unmet[0].contains("Frames") && unmet[0].contains("[4]"), "{unmet:?}");
    found.push(difference(retsu, STYLE, 4, Field::Frames));
    assert!(list.unmet(retsu, STYLE, &Field::TABLE, &found).is_empty(), "with slot 4 found");
}
