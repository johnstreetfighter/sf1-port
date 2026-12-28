//! The twelve fighters of 1987 as typed data (SM7 and SM8, ADR-0041): the
//! ROM loads them, their data holds no address of the original's, and the
//! fight reads them from it. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use std::collections::BTreeSet;

use lifted_engine::fighter_data::{
    Book, Entry, StreamName, StreamRoutine, TournamentFighter,
};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;
use sf_scenario::run::FromScenario;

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
