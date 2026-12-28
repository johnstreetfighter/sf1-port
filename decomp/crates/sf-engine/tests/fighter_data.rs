//! Ryu and Ken as typed data (SM7, ADR-0041): the ROM loads them, and
//! their data holds no address of the original's. They need the ROM set,
//! and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use std::collections::BTreeSet;

use lifted_engine::fighter_data::{
    Body, Book, Entry, FighterData, Header, Place, StreamName, StreamRoutine, TournamentFighter,
};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;
use serde_json::{json, Value};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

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

#[test]
fn ryu_and_ken_load_with_every_move() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        let data = book.fighter(fighter).expect("the 1987 ROM gives him");
        assert_eq!(data.moves.len(), 31, "{fighter:?}");
        let named = |name| data.streams.iter().any(|stream| stream.name == name);
        for header in &data.moves {
            if let Some(place) = header.stream {
                assert_eq!(place.entry, 0, "{fighter:?}: a move begins its stream");
            }
        }
        // A jump's attack that no move begins has a stream of its own.
        assert!(
            named(StreamName::JumpAttack {
                jump: 0,
                button: 0,
                strength: 1
            }),
            "{fighter:?}"
        );
        for attack in data.jump_attacks.iter().flatten() {
            for place in attack.streams {
                assert!(
                    matches!(data.entry(place), Entry::Frame(_)),
                    "{fighter:?}: an attack begins with a frame"
                );
            }
        }
        assert!(
            !data.reactions.is_empty() && !data.knock_outs.is_empty(),
            "{fighter:?}"
        );
        assert!(!data.damage.is_empty(), "{fighter:?}");
        let frames = data
            .streams
            .iter()
            .flat_map(|s| &s.entries)
            .filter(|e| matches!(e, Entry::Frame(_)));
        assert!(frames.count() > 100, "{fighter:?}");
    }
}

/// As the fighter export checks its files (DF8): no number in the data is
/// as large as an address of the ROM's tables or code.
#[test]
fn no_number_in_the_data_is_an_address() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        let text = format!("{:?}", book.fighter(fighter).expect("loaded"));
        let largest = text
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|number| number.parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        assert!(
            largest < 0x10000,
            "{fighter:?} has {largest}, as large as an address"
        );
    }
}

/// What a player does on a frame of a 240-frame round of moves: walk in,
/// a Hadoken, a Shoryuken, a Tatsumaki, a jump forward with a punch and a
/// kick at its top, normals while walking in, and low kicks. `forward` is
/// the way to the other at the start; P2 runs it half a round behind.
fn script(f: u32) -> ([bool; 4], [bool; 6]) {
    let t = f % 240;
    // A button's attack starts as it is let go, so the stick stays on a
    // command's last direction past the press.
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
    let buttons = [
        press(44) || press(64),
        normal,
        press(115),
        press(84),
        normal || low,
        press(125),
    ];
    ([fwd, back, down, up], buttons)
}

/// Both players play the script, each towards the other.
fn play(m: &mut PowerOnMachine, f: u32) {
    let ([fwd, back, down, up], buttons) = script(f);
    m.set_p1_direction(fwd, back, down, up);
    m.set_p1_buttons(buttons);
    let ([fwd, back, down, up], buttons) = script(f + 120);
    m.set_p2_direction(back, fwd, down, up);
    m.set_p2_buttons(buttons);
}

/// The fight reads Ryu and Ken from their typed data alone: with every
/// byte of the ROM's they were loaded from cleared at the fight's first
/// frame, a fight plays as it does with them, frame by frame. Cleared
/// with no typed data to read in their place, it does not.
#[test]
fn a_fight_reads_ryu_and_ken_from_their_typed_data() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let fight = || {
        PowerOnMachine::start_fight(rom.clone(), Io::idle(), MatchConfig::faithful(), &start)
            .expect("the fight begins")
    };
    let sources = Book::from_rom(&rom).sources();
    let bytes: u32 = sources.iter().map(|range| range.end - range.start).sum();
    assert!(bytes > 4000, "the typed data comes from {bytes} bytes");
    let mut plain = fight();
    let mut cleared = fight();
    cleared.clear_rom(&sources);
    let mut unread = fight();
    unread.clear_rom(&sources);
    unread.set_book(Book::default());
    let mut parted = None;
    let mut moves = [
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    ];
    let mut hit = [false; 2];
    for f in 0..3000 {
        for (k, player) in plain.read().players.into_iter().enumerate() {
            if let Some(player) = player {
                moves[k].insert(player.current_move.slot);
                hit[k] |= player.health < lifted_engine::read::FULL_HEALTH;
            }
        }
        for m in [&mut plain, &mut cleared, &mut unread] {
            play(m, f);
            m.step();
        }
        assert_eq!(
            plain.gameplay_hash(),
            cleared.gameplay_hash(),
            "{f} frames on"
        );
        if parted.is_none() && plain.gameplay_hash() != unread.gameplay_hash() {
            parted = Some(f);
        }
    }
    assert!(plain.unrecovered().is_empty() && cleared.unrecovered().is_empty());
    assert!(
        parted.is_some(),
        "the cleared bytes are what the ROM's fight reads"
    );
    // Each was hit, and each ran a special and a jump's attack.
    assert_eq!(hit, [true, true]);
    for moves in moves {
        assert!(
            moves.iter().any(|&slot| (0x19..=0x1b).contains(&slot)),
            "a special in {moves:?}"
        );
        assert!(
            moves.iter().any(|&slot| (0x20..=0x26).contains(&slot)),
            "a jump's attack in {moves:?}"
        );
    }
}

/// A frame as the fighter export writes it (DF8): its ticks, its push box
/// as the ROM orders it, its two hurt boxes and its live attack box as
/// `[dx, dy, hw, hh]`, and whether it is invulnerable.
fn exported(ticks: u32, body: &Body, flags: u8) -> Value {
    let rect = |b: [i8; 4]| json!([b[2], b[0], b[3] as u8, b[1] as u8]);
    let mut frame = json!({
        "ticks": ticks,
        "push": body.reach,
        "tight": rect(body.inner),
        "loose": rect(body.outer),
    });
    if flags & 0x80 != 0 {
        frame["attack"] = rect(body.attack);
    }
    if flags & 0x08 != 0 {
        frame["invulnerable"] = json!(true);
    }
    frame
}

/// A move's frames along its stream's primary path, as the export's table
/// walk takes them: the header's first, the stream's jumps followed until
/// one goes back to a frame passed, a spin's turns made, and a frame that
/// shows the boxes of the one before merged with it.
fn primary_path(data: &FighterData, header: &Header) -> (Vec<Value>, &'static str) {
    // The ROM's 1987 streams have no calls that hold a pose or choose
    // another stream (the export's "routine" end), and no frame that
    // cannot be one.
    let ticks = |repeats: u8, hold: u8| (u32::from(repeats) + 1) * (u32::from(hold) + 1);
    let mut frames = vec![exported(
        ticks(header.repeats, header.hold),
        &header.body,
        header.flags,
    )];
    let mut end = "end";
    if let Some(mut at) = header.stream {
        let (mut visited, mut spin) = (BTreeSet::new(), (0u8, at));
        let mut steps = 0;
        end = loop {
            // The export's walk stops here, as no stream comes near it.
            steps += 1;
            if steps > 400 {
                break "cap";
            }
            let next = Place {
                entry: at.entry + 1,
                ..at
            };
            match *data.entry(at) {
                Entry::End => break "end",
                Entry::GoTo(target) if visited.contains(&target) => break "loop",
                Entry::GoTo(target) => at = target,
                Entry::Call {
                    routine: StreamRoutine::CpuFollowUp,
                    ..
                } => break "CPU follow-up",
                Entry::Call {
                    routine: StreamRoutine::RyuSpin | StreamRoutine::KenSpin,
                    parameter,
                } => {
                    spin = (parameter, next);
                    at = next;
                }
                Entry::Call {
                    routine: StreamRoutine::RyuSpinAgain | StreamRoutine::KenSpinAgain,
                    ..
                } if spin.0 != 0 => {
                    spin.0 -= 1;
                    at = spin.1;
                }
                Entry::Call { .. } => at = next,
                Entry::Frame(frame) => {
                    visited.insert(at);
                    frames.push(exported(frame.ticks(), &frame.body, frame.flags));
                    at = next;
                }
            }
        };
    }
    (merge(frames), end)
}

/// Frames that show the boxes of the one before merged with it.
fn merge(frames: Vec<Value>) -> Vec<Value> {
    let mut merged: Vec<Value> = Vec::new();
    for frame in frames {
        let shape = |f: &Value| {
            let mut f = f.clone();
            f.as_object_mut().unwrap().remove("ticks");
            f
        };
        match merged.last_mut() {
            Some(last) if shape(last) == shape(&frame) => {
                let sum = last["ticks"].as_u64().unwrap() + frame["ticks"].as_u64().unwrap();
                last["ticks"] = json!(sum);
            }
            _ => merged.push(frame),
        }
    }
    merged
}

/// Ryu's and Ken's typed data agrees with the fighter export (DF8) of the
/// 1987 style, whose table walk read their ROM tables: each move's frames,
/// their boxes and ticks, and how its path ends.
#[test]
fn ryu_and_ken_agree_with_the_fighter_export() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for (fighter, file) in [
        (TournamentFighter::Ryu, "ryu"),
        (TournamentFighter::Ken, "ken"),
    ] {
        let path = format!("../../../docs/reference/fighter-export/{file}.json");
        let export: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the export")).unwrap();
        let style = &export["styles"][0];
        assert_eq!(
            style["revision"], "Arcade1987",
            "{file}: the 1987 style comes first"
        );
        let data = book.fighter(fighter).expect("loaded");
        let table = style["table"].as_array().unwrap();
        assert!(table.len() >= 24, "{file}: {} moves", table.len());
        for exported in table {
            assert_eq!(exported["from"], "ROM table");
            let slot = exported["slot"].as_u64().unwrap() as usize;
            let (ours, end) = primary_path(data, &data.moves[slot]);
            match (
                exported["frames"].as_str(),
                exported["same_as_played"].as_str(),
            ) {
                (Some(frames), _) => {
                    assert_eq!(
                        json!(ours),
                        export["frames"][frames]["frames"],
                        "{file}: slot {slot}'s frames"
                    );
                }
                // A table move the export found played names the move and
                // strength that showed it, one of whose runs of frames is
                // the table's: the same boxes and ticks, the last shown a
                // tick longer.
                (None, Some(played)) => {
                    let shown = |run: &str| {
                        let mut theirs = export["frames"][run]["frames"]
                            .as_array()
                            .expect("a run")
                            .clone();
                        for frame in &mut theirs {
                            let frame = frame.as_object_mut().unwrap();
                            frame.remove("cancel");
                            frame.remove("projectiles");
                        }
                        let mut theirs = merge(theirs);
                        let last = theirs.last_mut().unwrap();
                        last["ticks"] = json!(last["ticks"].as_u64().unwrap() - 1);
                        theirs == ours
                    };
                    let plays = export["moves"].as_object().unwrap().values().filter(|m| {
                        format!("{} s{}", m["name"].as_str().unwrap(), m["strength"]) == played
                    });
                    let runs: Vec<&str> = plays.map(|m| m["frames"].as_str().unwrap()).collect();
                    assert!(
                        runs.iter().any(|run| shown(run)),
                        "{file}: slot {slot}'s frames, as {played} played in one of {runs:?}"
                    );
                }
                _ => panic!("{file}: slot {slot} has no frames"),
            }
            assert_eq!(exported["ends"], end, "{file}: slot {slot}'s end");
        }
    }
}
