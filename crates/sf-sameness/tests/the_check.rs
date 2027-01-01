//! The one check of data against data (CT2, ADR-0046): Ryu and Ken in the
//! 1987 style and in the SF1+ style pass it, their tables and their moves
//! as played; the CPU's ten, built as the bank built them, pass it on their
//! tables in both styles and on their moves as played in the SF1+ style;
//! and a frame changed on purpose fails it, named by fighter, style, move,
//! frame and field. Those need the ROM set, and skip without it. The list's
//! own tests need nothing.

use lifted_engine::fighter_data::{build_player, FighterData, TournamentFighter};
use sf_sameness::played;
use std::path::PathBuf;
use sf_sameness::{check, Difference, Export, Field, Intended, Report, SF1PLUS, STYLE};

/// Where the export's table of `fighter` in the 1987 style came from.
fn table_from(fighter: TournamentFighter) -> Vec<String> {
    let export = Export::of(fighter);
    let style = export.style(STYLE).expect("the 1987 style");
    let mut from: Vec<String> =
        style["table"].as_array().expect("a table").iter().map(|e| e["from"].as_str().expect("from").to_owned()).collect();
    from.dedup();
    from
}

/// What a check found that fails it: each difference no intended one
/// covers, and each listed one it did not find.
fn show(report: &Report) {
    for d in report.unlisted() {
        eprintln!("{d}");
    }
    for u in &report.unmet {
        eprintln!("{u}");
    }
}

/// Ryu and Ken, their tables and the export's 54 far moves of each,
/// played under the rules the export played the 1987 style under.
#[test]
fn ryu_and_ken_in_1987_pass_the_check() {
    let Some(book) = sf_sameness::book() else { return };
    let Some(base) = played::versus(played::arcade1987_style_rules()) else { return };
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        assert_eq!(table_from(fighter), ["ROM table"], "{fighter:?}: the export read the ROM's table");
        let moves = played::compare_far(&base, fighter, STYLE);
        let report = check(fighter, STYLE, book.fighter(fighter).expect("loaded"), Some(&moves));
        show(&report);
        assert_eq!(report.failure(), None, "{fighter:?}");
        assert_eq!(report.table, 31, "{fighter:?}: every table move is compared");
        assert_eq!(report.played, 54, "{fighter:?}: every far move is played");
    }
}

/// Ryu and Ken in the SF1+ style, their tables and the export's 57 far
/// moves of each, played under the rules the export played that style
/// under: Definitive Overhaul's, whose true combos, cancels, throws and
/// positive edge the SF1+ style keeps.
#[test]
fn ryu_and_ken_in_sf1plus_pass_the_check() {
    let Some(book) = sf_sameness::book() else { return };
    let Some(base) = played::versus(played::sf1plus_style_rules()) else { return };
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        let moves = played::compare_far(&base, fighter, SF1PLUS);
        let report = check(fighter, SF1PLUS, book.fighter(fighter).expect("loaded"), Some(&moves));
        show(&report);
        assert_eq!(report.failure(), None, "{fighter:?}");
        assert_eq!(report.table, 31, "{fighter:?}: every table move is compared");
        assert_eq!(report.played, 57, "{fighter:?}: every far move is played");
    }
}

/// The ten the lifted engine builds as the old port's bank built them for
/// a player's side (ADR-0050).
const BUILT: [TournamentFighter; 10] = [
    TournamentFighter::Retsu,
    TournamentFighter::Geki,
    TournamentFighter::Joe,
    TournamentFighter::Mike,
    TournamentFighter::Lee,
    TournamentFighter::Gen,
    TournamentFighter::Birdie,
    TournamentFighter::Eagle,
    TournamentFighter::Adon,
    TournamentFighter::Sagat,
];

/// The recipe's name of one of the ten.
fn recipe(fighter: TournamentFighter) -> String {
    format!("{fighter:?}").to_lowercase()
}

/// One of the ten, built as the bank builds him from the shipped art's
/// poses and his throw's moves.
fn built(rom: &[u8], fighter: TournamentFighter) -> FighterData {
    let poses = sf_sameness::poses(&recipe(fighter)).expect("the ROM set is here");
    let throw = sf_sameness::throw_moves(&recipe(fighter)).expect("the ROM set is here");
    build_player(rom, fighter, &poses, &throw).unwrap_or_else(|why| panic!("{fighter:?}: {why}"))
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
        assert_eq!(table_from(fighter), ["player table"], "{fighter:?}: the export read the bank's table");
        let report = check(fighter, STYLE, &built(&rom, fighter), None);
        show(&report);
        failed.extend(report.failure());
        // Every move of the export's table is compared but the later eras',
        // which the list names.
        let exported = Export::of(fighter).style(STYLE).expect("the 1987 style")["table"].as_array().expect("a table").clone();
        let later = exported
            .iter()
            .filter(|m| list.covering(&difference(fighter, STYLE, m["slot"].as_u64().expect("a slot") as u8, Field::NoSuchMove)).is_some())
            .count();
        // The Alpha counter, and the bank's later layers for the others.
        let listed = match fighter {
            TournamentFighter::Gen => 12,
            TournamentFighter::Birdie => 5,
            TournamentFighter::Eagle => 7,
            TournamentFighter::Adon => 5,
            TournamentFighter::Sagat => 6,
            _ => 1,
        };
        assert_eq!(later, listed, "{fighter:?}: the later eras' moves the list names");
        assert_eq!(report.table, exported.len() - later, "{fighter:?}: every move but the later eras' is compared");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Each of the twelve passes the check on the export's table of him in
/// the SF1+ style, the style the translation seats with the balanced
/// roster: Ryu and Ken as the ROM has them, the ten as the bank builds
/// them. It is the table of his 1987 style, and the check compares as many
/// of its moves.
#[test]
fn the_twelve_in_sf1plus_pass_the_check_on_their_tables() {
    let Some(book) = sf_sameness::book() else { return };
    let Some(rom) = sf_sameness::rom() else { return };
    let mut failed = Vec::new();
    for fighter in TournamentFighter::ALL {
        let data = if BUILT.contains(&fighter) { built(&rom, fighter) } else { book.fighter(fighter).expect("loaded").clone() };
        let report = check(fighter, SF1PLUS, &data, None);
        show(&report);
        failed.extend(report.failure());
        assert_eq!(report.table, check(fighter, STYLE, &data, None).table, "{fighter:?}: as many moves as in the 1987 style");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Each of the ten, as the bank builds him, plays the export's far moves
/// of him in the SF1+ style against the ROM's Ken, under the rules the
/// export played that style under, and passes the check on them and on
/// his table. The list covers, of the moves as played, Lee's and Eagle's
/// command normals not built yet, and none of the other plays at their
/// slots: an entry names slots, not plays.
#[test]
fn the_ten_in_sf1plus_pass_the_check_as_played() {
    let Some(rom) = sf_sameness::rom() else { return };
    let mut failed = Vec::new();
    let mut listed = Vec::new();
    for fighter in BUILT {
        let data = built(&rom, fighter);
        let base = played::seated(played::sf1plus_style_rules(), data.clone()).expect("the ROM set is here");
        let moves = played::compare_far(&base, fighter, SF1PLUS);
        let report = check(fighter, SF1PLUS, &data, Some(&moves));
        show(&report);
        failed.extend(report.failure());
        listed.extend(
            report
                .found
                .iter()
                .filter(|f| f.reason.is_some() && Field::PLAYED.contains(&f.difference.field))
                .map(|f| (f.difference.fighter, f.difference.slot, f.difference.name.clone().unwrap_or_default())),
        );
        let far = match fighter {
            TournamentFighter::Retsu | TournamentFighter::Joe | TournamentFighter::Mike => 42,
            TournamentFighter::Geki => 54,
            TournamentFighter::Lee => 50,
            TournamentFighter::Gen => 45,
            TournamentFighter::Birdie | TournamentFighter::Sagat => 69,
            TournamentFighter::Eagle => 47,
            _ => 43,
        };
        assert_eq!(report.played, far, "{fighter:?}: every far move is played");
    }
    assert!(failed.is_empty(), "{failed:#?}");
    let (lee, eagle) = (TournamentFighter::Lee, TournamentFighter::Eagle);
    let unbuilt = [(lee, 36, "fj.421+MK"), (eagle, 29, "TWO STICK THRUST, pressed 623+HP"), (eagle, 33, "fj.421+HP")];
    assert_eq!(listed, unbuilt.map(|(fighter, slot, name)| (fighter, slot, name.to_owned())), "the moves as played the list covers");
}

/// The lifted engine's own tests build the ten from a copy of their poses
/// and their throws' moves, since its crates have no art. Each copy is the
/// shipped art's; with `UPDATE_FIGHTER_FILES` set it is written again.
#[test]
fn the_lifted_engine_s_copies_of_their_poses_are_the_art_s() {
    for fighter in BUILT {
        let Some(poses) = sf_sameness::poses(&recipe(fighter)) else { return };
        let throw = sf_sameness::throw_moves(&recipe(fighter)).expect("the ROM set is here");
        let copies = [
            ("poses", serde_json::to_string_pretty(&poses).expect("poses write")),
            ("throw", serde_json::to_string_pretty(&throw).expect("the throw writes")),
        ];
        for (kind, text) in copies {
            let text = text + "\n";
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../decomp/crates/sf-engine/tests/fighters")
                .join(format!("{}-{kind}.json", recipe(fighter)));
            if std::env::var_os("UPDATE_FIGHTER_FILES").is_some() {
                std::fs::write(&path, &text).expect("the copy writes");
            }
            let copy = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
            assert!(copy == text, "{fighter:?}: {} is not the art's {kind} (UPDATE_FIGHTER_FILES=1 writes it)", path.display());
        }
    }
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

/// A negative control for a table move the export found played: Ryu's jab
/// with its tight hurtbox moved a pixel shows none of the style's plays of
/// the jab, in either style, and the check names the play its
/// `same_as_played` names.
#[test]
fn a_changed_move_the_export_found_played_fails_the_check() {
    let Some(book) = sf_sameness::book() else { return };
    let mut ryu = book.fighter(TournamentFighter::Ryu).expect("loaded").clone();
    ryu.moves[13].body.inner[2] += 1;
    for (style, named) in [(STYLE, "as LP s1 played"), (SF1PLUS, "as LP s1 (3) played")] {
        let report = check(TournamentFighter::Ryu, style, &ryu, None);
        let unlisted = report.unlisted();
        assert_eq!(unlisted.len(), 1, "{style}: only the changed move differs: {unlisted:?}");
        let jab = unlisted[0];
        assert_eq!((jab.slot, &jab.field, jab.theirs.as_str()), (13, &Field::Frames, named), "{style}");
    }
}

/// A table move the export found played is matched in its own style's
/// plays alone. Ryu's jab in the Super Turbo style names a jab of that
/// style that shows other frames, so his jab as the ROM has it differs
/// there, though the 1987 style's jab shows it.
#[test]
fn a_move_the_export_found_played_is_matched_in_its_own_style_s_plays() {
    let Some(book) = sf_sameness::book() else { return };
    let report = check(TournamentFighter::Ryu, "St / Standard", book.fighter(TournamentFighter::Ryu).expect("loaded"), None);
    let jab = report.found.iter().map(|f| &f.difference).find(|d| d.slot == 13).expect("the jab differs in the Super Turbo style");
    assert_eq!((&jab.field, jab.theirs.as_str()), (&Field::Frames, "as LP s1 (10) played"));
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

/// A listed difference covers only its own fighters, styles, slots and
/// field.
#[test]
fn the_list_covers_only_what_it_names() {
    let list = Intended::load();
    let gen = TournamentFighter::Gen;
    assert!(list.covering(&difference(gen, STYLE, 31, Field::NoSuchMove)).is_some(), "listed");
    assert!(list.covering(&difference(TournamentFighter::Ryu, STYLE, 31, Field::NoSuchMove)).is_none(), "another fighter");
    assert!(list.covering(&difference(gen, SF1PLUS, 31, Field::NoSuchMove)).is_some(), "the other style it names");
    assert!(list.covering(&difference(gen, "Ww / Standard", 31, Field::NoSuchMove)).is_none(), "another style");
    assert!(list.covering(&difference(gen, STYLE, 32, Field::NoSuchMove)).is_none(), "another slot");
    assert!(list.covering(&difference(gen, STYLE, 31, Field::Frames)).is_none(), "another field");
}

/// A listed difference that is not found is stale: Gen's later eras'
/// slots are listed as having no move here, and with slot 31 found to have
/// one, the list names it.
#[test]
fn a_listed_difference_not_found_is_named() {
    let list = Intended::load();
    let gen = TournamentFighter::Gen;
    let mut found: Vec<Difference> = [37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47].map(|slot| difference(gen, STYLE, slot, Field::NoSuchMove)).to_vec();
    found.push(difference(gen, STYLE, 27, Field::NotInExport));
    let unmet = list.unmet(gen, STYLE, &Field::TABLE, &found);
    assert_eq!(unmet.len(), 1, "{unmet:?}");
    assert!(unmet[0].contains("NoSuchMove") && unmet[0].contains("[31]"), "{unmet:?}");
    found.push(difference(gen, STYLE, 31, Field::NoSuchMove));
    assert!(list.unmet(gen, STYLE, &Field::TABLE, &found).is_empty(), "with slot 31 found");
}

/// The list is read strictly: an entry names the styles it is about, one
/// or more, and one naming none is refused.
#[test]
fn an_entry_that_names_no_style_is_refused() {
    let list = |styles: &str| format!(r#"{{"differences": [{{"styles": {styles}, "field": "frames", "reason": "why"}}]}}"#);
    assert!(serde_json::from_str::<Intended>(&list(r#"["Sf1Plus / Standard"]"#)).is_ok(), "an entry naming a style");
    let refused = serde_json::from_str::<Intended>(&list("[]")).map(|_| ()).expect_err("an entry naming no style");
    assert!(refused.to_string().contains("no style"), "{refused}");
}
