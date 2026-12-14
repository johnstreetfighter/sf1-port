//! Ticket #354: Sagat played by a human on his ROM CPU table (`0x181ec`,
//! thirteen moves) stopped the engine at the untranslated `0x44506`. Found
//! during BC4a (#344). With no bank, or a bank built without his catalogue
//! (no art pack), the engine binds his ROM table; the human handler then
//! asked it for Ryu and Ken's move numbers, and his far standing MP (`0x0f`)
//! read a header past the table's end whose 9x9 grid overran his 24-entry
//! sprite region into the park loop's wrapping clear.
//!
//! The menus cannot reach this setup: without his player table (no art
//! pack) Sagat's tile is greyed on every select and no cursor lands on him
//! (ADR-0014; `front_end_select.rs`,
//! `a_boss_without_his_player_table_is_greyed_and_skipped_on_every_select`).
//! This test drives the engine directly, past the select, to prove the
//! safety net behind it: a human on a boss's ROM CPU table no longer starts
//! a move past its end. Ken against Sagat in Local Versus, both human, Classic Competitive, with
//! Sagat on P2 and on P1, with no bank, the shared bank and the Local and
//! Training bank, each for 3,000 frames of scripted exchanges. Local ROMs
//! only; skips without them.

use std::path::Path;
use std::sync::Arc;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::{in_bank, DataBank};
use sf_engine::fighter::{BOSS_ROM_MOVES, P1_STRUCT, P2_STRUCT, WORK_BASE};
use sf_engine::front::cabinet::Players;
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::{PlayMode, TournamentFighter};
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// Sagat's ROM CPU table.
const SAGAT_ROM_TABLE: u32 = 0x181ec;
const HEADER: u32 = 0x30;

fn pad(dirs: &[usize], buttons: &[usize]) -> PlayerInputs {
    let mut p = PlayerInputs::default();
    dirs.iter().for_each(|&d| p.directions[d] = true);
    buttons.iter().for_each(|&b| p.buttons[b] = true);
    p
}

/// The ticket's exchange: both walk in and press buttons (right 0, left 1,
/// down 2; MP 1, HP 2, LK 3). P2's MP lands on frame 545.
fn exchange(i: u32) -> (PlayerInputs, PlayerInputs) {
    let p1 = match i % 50 {
        0..=19 => pad(&[0], &[]),
        20 => pad(&[], &[2]),
        30 => pad(&[2], &[3]),
        _ => PlayerInputs::default(),
    };
    let p2 = match (i + 25) % 50 {
        0..=19 => pad(&[1], &[]),
        20 => pad(&[], &[1]),
        _ => PlayerInputs::default(),
    };
    (p1, p2)
}

/// Both walk in and press every button in turn, standing and crouching, at
/// every range the walk-ins give.
fn every_button(i: u32) -> (PlayerInputs, PlayerInputs) {
    let side = |t: u32, toward: usize| {
        let button = (t / 50 % 6) as usize;
        match t % 50 {
            0..=19 => pad(&[toward], &[]),
            20 => pad(&[], &[button]),
            35 => pad(&[2], &[button]),
            _ => PlayerInputs::default(),
        }
    };
    (side(i, 0), side(i + 25, 1))
}

#[derive(Clone, Copy, Debug)]
enum Bank {
    None,
    Shared,
    Local,
}

fn play(
    assets: &Assets,
    sagat_p1: bool,
    bank: Bank,
    data: Option<Arc<DataBank>>,
    script: fn(u32) -> (PlayerInputs, PlayerInputs),
) {
    let mut config = MatchConfig::from_preset(RulesetPreset::ClassicCompetitive);
    config.roster.mode = PlayMode::Versus;
    let (p1, p2) = if sagat_p1 {
        (TournamentFighter::Sagat, TournamentFighter::Ken)
    } else {
        (TournamentFighter::Ken, TournamentFighter::Sagat)
    };
    config.roster.p1 = p1.into();
    config.roster.p2 = p2.into();
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: config.difficulty, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&assets.maincpu, setup, Some(0), None, data).expect("the fight starts");
    let ps = if sagat_p1 { P1_STRUCT } else { P2_STRUCT };
    let label = format!("Sagat on {}, {bank:?} bank", if sagat_p1 { "P1" } else { "P2" });
    let mut on_his_table = 0;
    for i in 0..3_000 {
        let (a, b) = script(i);
        fight.step(assets, a, b, false);
        let m = fight.machine();
        assert!(m.unrecovered().is_empty(), "{label}, frame {i}: engine stops at {:x?}", m.unrecovered());
        let work = m.work_ram();
        let long = |a: u32| {
            let at = (a - WORK_BASE) as usize;
            u32::from_be_bytes([work[at], work[at + 1], work[at + 2], work[at + 3]])
        };
        let table = long(ps + 0x12);
        assert!(!in_bank(table), "{label}: a bank without his catalogue holds no table of his");
        if table != SAGAT_ROM_TABLE {
            // Before the fight binds him, the struct keeps the 1987 table.
            continue;
        }
        on_his_table += 1;
        // A header read past his table (his far MP, 0x0f) gave a 9x9 grid;
        // every frame of his own moves fits his 24-entry sprite region.
        // (The engine's unit test `a_human_does_not_start_a_move_past_a_boss_rom_table`
        // checks that no move past the table is started at all.)
        let obj = m.object_ram();
        let e = (long(ps + 0xe) & 0xffff) as usize;
        let (rows, cols) = (obj[e + 0xc] as usize, obj[e + 0xd] as usize);
        assert!((rows + 1) * (cols + 1) <= 24, "{label}, frame {i}: a {rows}x{cols} grid overruns his sprite region");
    }
    assert!(on_his_table > 2_500, "{label}: he plays his ROM table ({on_his_table} frames)");
}

/// His table's thirteen headers end where the data after it begins.
#[test]
fn his_rom_table_ends_at_thirteen_moves() {
    assert_eq!(BOSS_ROM_MOVES, 13);
    assert_eq!(SAGAT_ROM_TABLE + u32::from(BOSS_ROM_MOVES) * HEADER, 0x1845c);
}

#[test]
fn sagat_on_his_rom_table_as_a_human_plays_on() {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    // Both banks built without his catalogue (no art pack), as the ticket's.
    let shared = Arc::new(DataBank::build(&assets.maincpu, &[]));
    let local = Arc::new(DataBank::build_local(&assets.maincpu, &[]));
    for (bank, data) in [(Bank::None, None), (Bank::Shared, Some(shared)), (Bank::Local, Some(local))] {
        for sagat_p1 in [false, true] {
            for script in [exchange as fn(u32) -> _, every_button] {
                play(&assets, sagat_p1, bank, data.clone(), script);
            }
        }
    }
}
