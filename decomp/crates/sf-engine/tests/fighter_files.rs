//! Fighters from files (CT1, ADR-0045). A fighter's typed data is written
//! to a file and read back as the same data. Ryu's and Ken's files are
//! written from the ROM here and never kept; the test fighter's file is
//! ours and is kept beside these tests. A fight with Ryu and Ken read from
//! files plays as the ROM's does, read through the read model. The tests
//! that need the ROM set skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter_data::{
    MOST_COMMANDS, AirNormal, AnimationRoutine, Book, Button, EffectEntry, EffectName, EffectPlace, Entry, FighterData, GroundNormal,
    Header, Held, Move, Picks, Place, SharedBook, TournamentFighter, Way,
};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;

mod tester;
use tester::tester;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// The test fighter's file, which is ours and is kept.
const TESTER_FILE: &str = "tests/fighters/tester.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(
        sf_scenario::romset::load_assets(ROMS, MANIFEST)
            .expect("the local ROM set loads")
            .maincpu,
    )
}

fn from_rom(rom: &[u8], fighter: TournamentFighter) -> FighterData {
    Book::from_rom(rom)
        .fighter(fighter)
        .expect("the ROM has him")
        .clone()
}

/// Every one of the twelve, written to a file and read back, is the data
/// the ROM loader gave.
#[test]
fn the_twelve_read_back_from_their_files_as_the_rom_gave_them() {
    let Some(rom) = rom() else { return };
    for fighter in TournamentFighter::ALL {
        let data = from_rom(&rom, fighter);
        let file = data.to_file();
        let read = FighterData::from_file(&file).unwrap_or_else(|e| panic!("{fighter:?}: {e}"));
        assert_eq!(read, data, "{fighter:?}");
    }
}

/// The test fighter's kept file is the test fighter. Run with
/// `UPDATE_FIGHTER_FILES=1` to write it again from the Rust.
#[test]
fn the_test_fighter_s_kept_file_is_the_test_fighter() {
    if std::env::var_os("UPDATE_FIGHTER_FILES").is_some() {
        std::fs::create_dir_all("tests/fighters").unwrap();
        std::fs::write(TESTER_FILE, tester().to_file()).unwrap();
    }
    let file = std::fs::read_to_string(TESTER_FILE).expect("the test fighter's file is kept");
    assert_eq!(FighterData::from_file(&file).expect("it reads"), tester());
}

/// What the fight reads of a fighter is the same whether he came from a
/// file or from Rust: the book's digest, which the gameplay hash takes, is
/// equal.
#[test]
fn the_digest_is_the_data_s_however_it_was_loaded() {
    let file = std::fs::read_to_string(TESTER_FILE).expect("the test fighter's file is kept");
    let mut from_file = Book::default();
    from_file.give(FighterData::from_file(&file).expect("it reads"));
    let mut from_rust = Book::default();
    from_rust.give(tester());
    assert_eq!(
        SharedBook::new(from_file).digest(),
        SharedBook::new(from_rust).digest()
    );
}

/// A file that is not a fighter's, or names a stream, an entry or a
/// damage entry the fighter does not have, is refused with a message that
/// says which record.
#[test]
fn a_bad_file_is_refused_naming_the_record() {
    let refused = |file: &str| match FighterData::from_file(file) {
        Ok(_) => panic!("accepted:\n{file}"),
        Err(e) => e.to_string(),
    };
    assert!(refused("not json").contains("not a fighter file"));
    let shapeless = tester().to_file().replacen("\"damage\"", "\"harm\"", 1);
    let message = refused(&shapeless);
    assert!(message.contains("not a fighter file") && message.contains("line"), "{message}");
    let good = tester().to_file();
    let other = good.replacen("fighter.v1", "fighter.v0", 1);
    assert!(refused(&other).contains("fighter.v0"), "{}", refused(&other));

    let mut lost = tester();
    let streams = lost.streams.len() as u16;
    let stream = &mut lost.streams[0];
    let name = stream.name;
    stream.entries.push(Entry::GoTo(Place { stream: streams, entry: 0 }));
    let at = stream.entries.len() - 1;
    let message = refused(&lost.to_file());
    assert!(
        message.contains(&format!("{name:?}")) && message.contains(&format!("entry {at}")) && message.contains(&format!("stream {streams}")),
        "{message}"
    );

    let mut short = tester();
    let entries = short.streams[0].entries.len() as u16;
    short.moves[0].stream = Some(Place { stream: 0, entry: entries });
    let message = refused(&short.to_file());
    assert!(message.contains("move 0") && message.contains(&format!("entry {entries}")), "{message}");

    let mut unpaid = tester();
    let entries = unpaid.damage.len() as u16;
    unpaid.moves[0].damage = Some(entries);
    let message = refused(&unpaid.to_file());
    assert!(message.contains("move 0") && message.contains(&format!("damage {entries}")), "{message}");

    let mut unknown = tester();
    unknown.damage[0].reactions[0] = 250;
    let message = refused(&unknown.to_file());
    assert!(message.contains("damage 0: reaction 250"), "{message}");

    let mut wrong = tester();
    let routine = wrong
        .streams
        .iter()
        .flat_map(|s| &s.entries)
        .find_map(|e| match e {
            Entry::Frame(frame) => frame.attack,
            _ => None,
        })
        .expect("he has an attack");
    wrong.attacks.insert(routine, Picks { damage: vec![0, entries], streams: Vec::new() });
    let message = refused(&wrong.to_file());
    assert!(message.contains(&format!("{routine:?}'s pick 1")) && message.contains(&format!("damage {entries}")), "{message}");

    // His effects (ADR-0047): the thrower's file reads back, and a jump to
    // what is not a frame, a template that hits and does nothing, and a
    // lost animation are refused.
    let thrower = tester::thrower();
    assert_eq!(FighterData::from_file(&thrower.to_file()).expect("the thrower reads back"), thrower);
    let mut looped = tester::thrower();
    looped.animations[0].entries[2] = EffectEntry::GoTo(EffectPlace { animation: 0, entry: 2 });
    let message = refused(&looped.to_file());
    assert!(message.contains("animation 0, entry 2") && message.contains("not a frame"), "{message}");
    let mut idle = tester::thrower();
    idle.templates.get_mut(&EffectName::Hadoken).expect("his fireball").on_target = None;
    let message = refused(&idle.to_file());
    assert!(message.contains("Hadoken") && message.contains("does nothing"), "{message}");
    let mut unlooped = tester::thrower();
    unlooped.animations[0].entries.insert(0, EffectEntry::Call { routine: AnimationRoutine::LoopStart, parameter: 2 });
    unlooped.animations[0].entries.insert(1, EffectEntry::End);
    let message = refused(&unlooped.to_file());
    assert!(message.contains("animation 0, entry 0") && message.contains("loop"), "{message}");
    // His controls (ADR-0048): more commands than a player follows, and a
    // strength table a button can read past, are refused.
    let mut crowded = tester::tester();
    crowded.controls.commands = vec![tester::OWN_COMMAND; MOST_COMMANDS + 1];
    let message = refused(&crowded.to_file());
    assert!(message.contains(&format!("{} commands", MOST_COMMANDS + 1)), "{message}");
    let mut short = tester::tester();
    short.controls.strengths.low.kick.from[2] = 0xf8;
    let message = refused(&short.to_file());
    assert!(message.contains("the low kicks") && message.contains("past the third"), "{message}");
    let mut astray = tester::thrower();
    astray.templates.get_mut(&EffectName::Explosion).expect("his explosion").animation = EffectPlace { animation: 9, entry: 0 };
    let message = refused(&astray.to_file());
    assert!(message.contains("Explosion") && message.contains("animation 9"), "{message}");
    // His own calls and effects (ADR-0049): the blaster's file reads back,
    // and a call of an effect he does not have, a break-up he does not
    // have, and a hit past his damage are refused.
    let blaster = tester::blaster();
    assert_eq!(FighterData::from_file(&blaster.to_file()).expect("the blaster reads back"), blaster);
    assert!(blaster.to_file().contains("\"Own(0)\""), "an own effect is written by its name");
    let mut uncalled = tester::blaster();
    uncalled.templates.remove(&EffectName::Own(0));
    let message = refused(&uncalled.to_file());
    assert!(message.contains("effect Own(0)") && message.contains("entry 1"), "{message}");
    let mut lost = tester::blaster();
    lost.templates.remove(&EffectName::Own(1));
    let message = refused(&lost.to_file());
    assert!(message.contains("effect Own(1)"), "{message}");
    let mut overpaid = tester::blaster();
    overpaid.damage.truncate(2);
    let message = refused(&overpaid.to_file());
    assert!(message.contains("Own(0)") && message.contains("damage 2"), "{message}");
    // His command normals (ADR-0064): a ground one whose header's stream
    // or damage he does not have, and an air one whose stream for a jump
    // he does not have, are refused.
    let mut grounded = tester();
    let past = grounded.streams[0].entries.len() as u16;
    let header = Header { stream: Some(Place { stream: 0, entry: past }), ..grounded.moves[0] };
    grounded.command_normals.ground.push(GroundNormal { mv: Move(0), strength: 3, header });
    let message = refused(&grounded.to_file());
    assert!(message.contains("ground command normal 0") && message.contains(&format!("entry {past}")), "{message}");
    let mut unpaid = tester();
    let past = unpaid.damage.len() as u16;
    let header = Header { damage: Some(past), ..unpaid.moves[0] };
    unpaid.command_normals.ground.push(GroundNormal { mv: Move(0), strength: 3, header });
    let message = refused(&unpaid.to_file());
    assert!(message.contains("ground command normal 0") && message.contains(&format!("damage {past}")), "{message}");
    let mut aloft = tester();
    let past = aloft.streams.len() as u16;
    let held = Held { needs: vec![Way::Down], refuses: Vec::new() };
    let streams = [None, Some(Place { stream: past, entry: 0 }), None];
    aloft.command_normals.air.push(AirNormal { button: Button::Kick, strength: 2, held, streams });
    let message = refused(&aloft.to_file());
    assert!(message.contains("air command normal 0, jump 1") && message.contains(&format!("stream {past}")), "{message}");
}

/// What a player does on a frame: walk in, a Hadoken, a Shoryuken, a
/// Tatsumaki, a jump forward with a punch and a kick at its top, normals
/// while walking in, and low kicks (as `fighter_data.rs` scripts it).
fn script(f: u32) -> ([bool; 4], [bool; 6]) {
    let t = f % 240;
    let (fwd, back, down, up) = match t {
        40..42 | 62..64 | 80..82 | 200..240 => (false, false, true, false),
        42..44 | 64..76 => (true, false, true, false),
        82..84 => (false, true, true, false),
        84..96 => (false, true, false, false),
        44..56 | 60..62 | 0..40 | 150..200 => (true, false, false, false),
        100..106 => (true, false, false, true),
        _ => (false, false, false, false),
    };
    let press = |at: u32| (at..at + 2).contains(&t);
    let normal = (150..200).contains(&t) && t.is_multiple_of(9);
    let low = (200..240).contains(&t) && t.is_multiple_of(11);
    (
        [fwd, back, down, up],
        [press(44) || press(64), normal, press(115), press(84), normal || low, press(125)],
    )
}

fn play(m: &mut PowerOnMachine, f: u32) {
    let ([fwd, back, down, up], buttons) = script(f);
    m.set_p1_direction(fwd, back, down, up);
    m.set_p1_buttons(buttons);
    let ([fwd, back, down, up], buttons) = script(f + 120);
    m.set_p2_direction(back, fwd, down, up);
    m.set_p2_buttons(buttons);
}

/// Ryu and Ken read from files written from the ROM play a versus fight as
/// the ROM's Ryu and Ken do, frame by frame, as the read model shows it:
/// hits, specials and jumps' attacks included.
#[test]
fn ryu_and_ken_from_files_fight_as_the_rom_s_do() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let read = |fighter| {
        let file = from_rom(&rom, fighter).to_file();
        Seat::Given(Box::new(FighterData::from_file(&file).expect("it reads")))
    };
    let mut plain = PowerOnMachine::start_fight(rom.clone(), Io::idle(), MatchConfig::faithful(), &start)
        .expect("the fight begins");
    let mut filed = PowerOnMachine::start_fight_with(
        rom.clone(),
        Io::idle(),
        MatchConfig::faithful(),
        &start,
        [Some(read(TournamentFighter::Ryu)), Some(read(TournamentFighter::Ken))],
    )
    .expect("the fight begins");
    let mut moves = [std::collections::BTreeSet::new(), std::collections::BTreeSet::new()];
    let mut hit = [false; 2];
    for f in 0..3000 {
        let seen = plain.read();
        assert_eq!(filed.read(), seen, "{f} frames on");
        for (k, player) in seen.players.into_iter().take(2).enumerate() {
            if let Some(player) = player {
                moves[k].insert(player.current_move.slot);
                hit[k] |= player.health < lifted_engine::read::FULL_HEALTH;
            }
        }
        for m in [&mut plain, &mut filed] {
            play(m, f);
            m.step();
        }
    }
    assert!(plain.unrecovered().is_empty(), "{:?}", plain.unrecovered());
    assert!(filed.unrecovered().is_empty(), "{:?}", filed.unrecovered());
    assert_eq!(hit, [true, true]);
    for moves in moves {
        assert!(moves.iter().any(|&s| (0x19..=0x1b).contains(&s)), "a special in {moves:?}");
        assert!(moves.iter().any(|&s| (0x20..=0x26).contains(&s)), "a jump's attack in {moves:?}");
    }
}
