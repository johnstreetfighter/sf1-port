//! The twelve fighters of 1987 as typed data (SM7 and SM8, ADR-0041): the
//! ROM loads them, their data holds no address of the original's, and the
//! fight reads them from it. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use std::collections::BTreeSet;

use lifted_engine::fighter_data::{
    Body, Book, Entry, FighterData, Header, Place, StreamName, StreamRoutine, TournamentFighter,
};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;
use sf_scenario::run::FromScenario;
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

/// Every fighter of 1987 loads, each move of his table with him: a
/// player's fighter his 31 and the attacks at his jumps' tops, a CPU
/// fighter the 13 of the CPU's tables.
#[test]
fn the_twelve_load_with_every_move() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in TournamentFighter::ALL {
        let data = book.fighter(fighter).expect("the 1987 ROM gives him");
        let players = matches!(fighter, TournamentFighter::Ryu | TournamentFighter::Ken);
        assert_eq!(data.moves.len(), if players { 31 } else { 13 }, "{fighter:?}");
        let named = |name| data.streams.iter().any(|stream| stream.name == name);
        for header in &data.moves {
            if let Some(place) = header.stream {
                assert_eq!(place.entry, 0, "{fighter:?}: a move begins its stream");
            }
        }
        if fighter == TournamentFighter::Joe {
            // His crouch, which nothing starts, has its header but not the
            // bytes its stream would read out of line.
            assert_eq!(data.moves[5].stream, None);
        }
        assert_eq!(data.jump_attacks.is_some(), players, "{fighter:?}");
        let tops = data.streams.iter().flat_map(|s| &s.entries).any(|entry| {
            matches!(entry, Entry::Call { routine: StreamRoutine::RyuJumpTop | StreamRoutine::KenJumpTop, .. })
        });
        assert_eq!(tops, players, "{fighter:?}: only a player's fighter calls a jump's top");
        if players {
            // A jump's attack that no move begins has a stream of its own.
            let first = StreamName::JumpAttack { jump: 0, button: 0, strength: 1 };
            assert!(named(first), "{fighter:?}");
        }
        for attack in data.jump_attacks.iter().flatten().flatten() {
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
        assert!(frames.count() > if players { 100 } else { 50 }, "{fighter:?}");
    }
}

/// As the fighter export checks its files (DF8): no number in the data is
/// as large as an address of the ROM's tables or code.
#[test]
fn no_number_in_the_data_is_an_address() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in TournamentFighter::ALL {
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
                // A call the stream does not go on past chooses in code.
                Entry::Call { .. } if usize::from(next.entry) >= data.streams[usize::from(at.stream)].entries.len() => break "routine",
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

/// The fight reads every fighter from his typed data alone: the recorded
/// one-player game (`sf-full-1p-01`), in which Ryu beats all ten of the
/// CPU's, plays from power-on through Sagat's fall the same, frame by
/// frame, with every byte of the ROM's the twelve were loaded from
/// cleared. Cleared with no typed data to read in their place, it does
/// not.
#[test]
fn a_one_player_game_reads_the_twelve_from_their_typed_data() {
    const SCENARIO: &str = "../../tools/reference/scenarios/sf_full_1p_01.json";
    // Sagat falls by then.
    const LAST: u32 = 39_775;
    let Some(rom) = rom() else { return };
    let scenario = Path::new(SCENARIO);
    let sources = Book::from_rom(&rom).sources();
    let machine = || PowerOnMachine::from_scenario(rom.clone(), scenario).expect("the scenario");
    let play = |m: PowerOnMachine, met: &mut BTreeSet<String>| {
        let mut hashes = Vec::new();
        let (frame, unrecovered) =
            sf_scenario::run::observe_power_on_scenario_with(m, scenario, LAST, |m| {
                hashes.push(m.gameplay_hash());
                if let Some(cpu) = m.read().players[1] {
                    met.extend(cpu.fighter.map(|f| format!("{f:?}")));
                }
            })
            .expect("the scenario's inputs");
        (frame, unrecovered, hashes)
    };
    let mut met = BTreeSet::new();
    let (frame, unrecovered, plain) = play(machine(), &mut met);
    assert_eq!((frame, unrecovered), (LAST, vec![]), "the game plays through");
    let fighters: Vec<String> = TournamentFighter::ALL.iter().map(|f| format!("{f:?}")).collect();
    let cpu: BTreeSet<String> = fighters[2..].iter().cloned().collect();
    assert!(cpu.is_subset(&met), "the CPU's ten: {met:?}");

    let mut cleared = machine();
    cleared.clear_rom(&sources);
    let (frame, unrecovered, hashes) = play(cleared, &mut BTreeSet::new());
    assert_eq!((frame, unrecovered), (LAST, vec![]), "cleared, the game plays through");
    if let Some(f) = plain.iter().zip(&hashes).position(|(a, b)| a != b) {
        panic!("cleared, the game parts {f} frames on");
    }

    let mut unread = machine();
    unread.clear_rom(&sources);
    unread.set_book(Book::default());
    let (_, _, hashes) = play(unread, &mut BTreeSet::new());
    assert_ne!(plain, hashes, "the cleared bytes are what the ROM's game reads");
}


/// The CPU's ten agree with the fighter export (DF8) where it shows their
/// 1987 data. Its 1987 style for them is the old port's table of each as a
/// player's fighter, in its data bank, whose first 13 slots are the CPU's
/// with these differences, intended there:
///
/// - Slots 4 to 8 are the bank's own moves for a player (its crouch and
///   guards), not the CPU's; for Sagat 4 to 11, his own set.
/// - The bank copies a ROM stream up to the CPU's follow-up, which it
///   makes the stream's end: slots 9 to 11 show the same frames and end
///   there.
/// - Geki's slot 12 goes on past his teleport in the export's walk, where
///   the typed stream ends at the call that picks the place he comes out.
///
/// Slots from 13 on are the bank's alone.
#[test]
fn the_cpu_s_ten_agree_with_the_fighter_export() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for &fighter in &TournamentFighter::ALL[2..] {
        let file = format!("{fighter:?}").to_lowercase();
        let path = format!("../../../docs/reference/fighter-export/{file}.json");
        let export: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the export")).unwrap();
        let style = &export["styles"][0];
        assert_eq!(style["revision"], "Arcade1987", "{file}: the 1987 style comes first");
        let data = book.fighter(fighter).expect("loaded");
        let (mut frames_differ, mut ends_differ) = (Vec::new(), Vec::new());
        for (slot, header) in data.moves.iter().enumerate() {
            let exported = style["table"].as_array().unwrap().iter().find(|e| e["slot"] == slot).expect("the slot");
            assert_eq!(exported["from"], "player table");
            let (ours, end) = primary_path(data, header);
            let theirs = &export["frames"][exported["frames"].as_str().expect("a run")]["frames"];
            if json!(ours) != *theirs {
                frames_differ.push(slot);
            } else if exported["ends"] != end {
                ends_differ.push((slot, end));
            }
        }
        let (bank, follow_ups): (Vec<usize>, Vec<usize>) = match fighter {
            TournamentFighter::Sagat => ((4..=11).collect(), vec![]),
            TournamentFighter::Geki => ((4..=8).chain([12]).collect(), (9..=11).collect()),
            _ => ((4..=8).collect(), (9..=11).collect()),
        };
        assert_eq!(frames_differ, bank, "{file}: the slots whose frames differ");
        let follow_ups: Vec<_> = follow_ups.into_iter().map(|slot| (slot, "CPU follow-up")).collect();
        assert_eq!(ends_differ, follow_ups, "{file}: the slots whose frames agree and whose ends differ");
    }
}
