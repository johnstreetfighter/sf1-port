//! BC4a (#344): M. Bison's colours from his roster slot, 13.
//!
//! His frame records name Sagat's sprite palette row, 12, which is never
//! changed: each fight borrows a row for him from fighters not in it
//! ([`bonus_rows`]), after Evil Ryu's, and points his sprites at it. These
//! fights start from the Local and Training bank with him in the roster,
//! as the session starts them once the select binds him:
//!
//! - **Sagat against him**, both ways: Sagat keeps row 12 and his pens,
//!   Bison draws in his own.
//! - **His cape intro**, before the fight bit: already in his own row.
//! - **Against himself**: the second side in his navy mirror pens.
//! - **Evil Ryu against him**, both ways: each in his own borrowed rows.
//! - A snapshot plays on exactly; his colours hold through a KO's slow
//!   motion and the win poses, and every borrowed row is the ROM's again
//!   once the match is over.
//!
//! Local ROMs and the local art pack only; each test skips without them.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::bonus_palette::{bonus_rows, BODY_PENS, MIRROR_PENS as EVIL_MIRROR_PENS};
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::{bison, DataBank};
use sf_engine::era::{Loadout, Revision, StylePick};
use sf_engine::fair_cpu::FIGHT_LOOP;
use sf_engine::fighter::{P1_STRUCT, P2_STRUCT};
use sf_engine::front::cabinet::{flow_position, Players};
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::{BonusChallenger, PlayMode, RosterFighter, TournamentFighter};
use sf_engine::run::PowerOnMachine;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 3] = [
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/sagat.json"),
    include_str!("../../../art/recipes/bison.json"),
];
const REVIEWS: [&str; 3] = [
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/sagat.json"),
    include_str!("../../../art/review/bison.json"),
];
const ROM_SPRITE_PALETTES: usize = 0x1ba68;
const WORK: u32 = 0xff8000;

const R: usize = 0;
const L: usize = 1;
const D: usize = 2;
const MP: usize = 1;
const HP: usize = 2;
const LK: usize = 3;
const MK: usize = 4;

struct Data {
    assets: Assets,
    roster: Arc<DataBank>,
}

fn data() -> Option<&'static Data> {
    static DATA: OnceLock<Option<Data>> = OnceLock::new();
    DATA.get_or_init(|| {
        if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
            eprintln!("skipping: local ROM set or art pack not present");
            return None;
        }
        let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
        let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
        let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) })
            .expect("the art loads");
        let roster = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
        assert!(roster.roster_table(bison_()).is_some(), "{:?}", roster.notes());
        assert!(roster.table(TournamentFighter::Sagat).is_some(), "Sagat plays his 1987 player table: {:?}", roster.notes());
        Some(Data { assets, roster })
    })
    .as_ref()
}

fn bison_() -> RosterFighter {
    BonusChallenger::Bison.into()
}

fn evil() -> RosterFighter {
    BonusChallenger::EvilRyu.into()
}

fn sagat() -> RosterFighter {
    TournamentFighter::Sagat.into()
}

fn ken() -> RosterFighter {
    TournamentFighter::Ken.into()
}

struct Run {
    fight: Fight,
}

/// A Versus fight of `p1` and `p2` under `preset`, both in the SF1 style
/// when the preset has the era engine, at control.
fn fight(preset: RulesetPreset, p1: RosterFighter, p2: RosterFighter) -> Run {
    let mut run = start(preset, p1, p2);
    let mut f = 0;
    while flow_position(run.m()) != FIGHT_LOOP {
        run.idle(1);
        f += 1;
        assert!(f < 3_000, "the fight loop");
    }
    run.idle(90);
    run
}

/// The same fight on its first frame, before the round's intro.
fn start(preset: RulesetPreset, p1: RosterFighter, p2: RosterFighter) -> Run {
    let d = data().unwrap();
    let mut config = MatchConfig::from_preset(preset);
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = p1;
    config.roster.p2 = p2;
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: config.difficulty, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&d.assets.maincpu, setup, Some(0), None, Some(d.roster.clone()))
        .expect("the fight starts");
    if preset == RulesetPreset::DefinitiveOverhaul {
        fight.set_selected_styles([Some(StylePick::for_revision(Revision::Arcade1987, Loadout::Standard)); 2]);
    }
    Run { fight }
}

fn sf1(p1: RosterFighter, p2: RosterFighter) -> Run {
    fight(RulesetPreset::DefinitiveOverhaul, p1, p2)
}

fn pad(dirs: &[usize], buttons: &[usize]) -> PlayerInputs {
    let mut p = PlayerInputs::default();
    dirs.iter().for_each(|&d| p.directions[d] = true);
    buttons.iter().for_each(|&b| p.buttons[b] = true);
    p
}

impl Run {
    fn m(&self) -> &PowerOnMachine {
        self.fight.machine()
    }

    fn step(&mut self, p1: PlayerInputs, p2: PlayerInputs) {
        let d = data().unwrap();
        self.fight.step(&d.assets, p1, p2, false);
        assert!(
            self.m().unrecovered().is_empty(),
            "engine stops {:x?}: {:?}",
            self.m().unrecovered(),
            self.fight.fight_read().fighters.iter().map(|f| (f.move_id, f.state)).collect::<Vec<_>>()
        );
    }

    fn idle(&mut self, frames: u32) {
        for _ in 0..frames {
            self.step(PlayerInputs::default(), PlayerInputs::default());
        }
    }

    fn table(&self, ps: u32) -> u32 {
        let at = (ps - WORK) as usize + 0x12;
        u32::from_be_bytes(self.m().work_ram()[at..at + 4].try_into().unwrap())
    }
}

fn word(ram: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([ram[at], ram[at + 1]])
}

fn rom_row(row: u8) -> &'static [u8] {
    let rom = &data().unwrap().assets.maincpu;
    &rom[ROM_SPRITE_PALETTES + usize::from(row) * 32..][..32]
}

/// The side's region, when its fighter is on screen.
fn region(m: &PowerOnMachine, ps: u32) -> Option<usize> {
    let e = word(m.work_ram(), (ps - WORK) as usize + 0x10) as usize;
    ([0x400, 0xa00].contains(&e) && m.state.objectram[e + 8] != 0).then_some(e)
}

fn drawn(o: &[u8], at: usize) -> bool {
    word(o, at + 4) != 0 || word(o, at + 6) != 0
}

/// What a side's drawn sprites may show.
#[derive(Clone, Copy)]
enum Side {
    /// A bonus challenger: never in the row his records name, `record`,
    /// and never in the other borrowed rows.
    Bonus { row: u8, record: u8 },
    /// A tournament fighter: never in a borrowed row.
    Tournament,
}

/// The fight's borrowed rows and the pens each holds (`None`: a flame row,
/// only its own pens 1-7 change).
struct Expect {
    rows: Vec<(u8, Option<[u16; 15]>)>,
}

/// Check one frame: each side's sprites against `sides`, the borrowed rows
/// hold their pens, and every other row is the ROM's. Returns the sprites
/// checked.
fn check_frame(m: &PowerOnMachine, sides: [(u32, Side); 2], expect: &Expect) -> u32 {
    let frame = m.state.frame;
    let o = &m.state.objectram;
    let borrowed: Vec<u8> = expect.rows.iter().map(|&(row, _)| row).collect();
    let mut seen = 0;
    for (ps, side) in sides {
        let Some(r) = region(m, ps) else { continue };
        for k in 0..24 {
            let at = r + k * 0x40;
            if !drawn(o, at) {
                continue;
            }
            seen += 1;
            let row = (word(o, at + 2) & 0xf) as u8;
            match side {
                Side::Bonus { row: his, record } => {
                    assert_ne!(row, record, "frame {frame}: {ps:#x}'s sprite {k} is in the row his records name");
                    assert!(row == his || !borrowed.contains(&row), "frame {frame}: {ps:#x}'s sprite {k} in another's row {row}");
                }
                Side::Tournament => {
                    assert!(!borrowed.contains(&row), "frame {frame}: {ps:#x}'s sprite {k} in borrowed row {row}")
                }
            }
        }
    }
    let ram = &m.state.paletteram[0x400..0x600];
    for row in 0..16u8 {
        let bytes = &ram[usize::from(row) * 32..][..32];
        match expect.rows.iter().find(|&&(r, _)| r == row) {
            Some((_, Some(pens))) => {
                for (pen, w) in pens.iter().enumerate() {
                    assert_eq!(word(bytes, 2 * pen), *w, "frame {frame}: row {row} pen {pen}");
                }
                assert_eq!(&bytes[30..], &rom_row(0)[30..], "row {row} pen 15");
            }
            Some((_, None)) => {}
            None => assert_eq!(bytes, rom_row(row), "frame {frame}: row {row} is the ROM's"),
        }
    }
    seen
}

/// A short scripted exchange: both walk in and press buttons.
fn exchange(i: u32) -> (PlayerInputs, PlayerInputs) {
    let p1 = match i % 50 {
        0..=19 => pad(&[R], &[]),
        20 => pad(&[], &[HP]),
        30 => pad(&[D], &[LK]),
        _ => PlayerInputs::default(),
    };
    let p2 = match (i + 25) % 50 {
        0..=19 => pad(&[L], &[]),
        20 => pad(&[], &[MP]),
        _ => PlayerInputs::default(),
    };
    (p1, p2)
}

/// The rows and sides of the fight of `p1` and `p2`.
fn expected(p1: RosterFighter, p2: RosterFighter) -> (Expect, [(u32, Side); 2]) {
    let rows = bonus_rows(p1, p2).expect("a bonus challenger's fight");
    let mut expect = Expect { rows: Vec::new() };
    let mut sides = [(P1_STRUCT, Side::Tournament), (P2_STRUCT, Side::Tournament)];
    for (side, fighter) in [p1, p2].into_iter().enumerate() {
        let Some(row) = rows.sides[side] else { continue };
        let second = side == 1 && p1 == p2;
        let (record, pens) = if fighter == bison_() {
            (bison::RECORD_ROW, if second { bison::MIRROR_PENS } else { bison::palette_words() })
        } else {
            (0, if second { EVIL_MIRROR_PENS } else { BODY_PENS })
        };
        expect.rows.push((row, Some(pens)));
        sides[side].1 = Side::Bonus { row, record };
    }
    if let Some(flame) = rows.flame {
        expect.rows.push((flame, None));
    }
    (expect, sides)
}

fn play_and_check(p1: RosterFighter, p2: RosterFighter, frames: u32) {
    let (expect, sides) = expected(p1, p2);
    let mut run = sf1(p1, p2);
    assert_eq!(
        [run.table(P1_STRUCT), run.table(P2_STRUCT)].contains(&bison::TABLE),
        true,
        "{p1:?} v {p2:?}: Bison on his own table"
    );
    let mut seen = 0;
    for i in 0..frames {
        let (a, b) = exchange(i);
        run.step(a, b);
        seen += check_frame(run.m(), sides, &expect);
    }
    assert!(seen > frames * 10, "{p1:?} v {p2:?}: {seen} sprites checked");
}

#[test]
fn sagat_against_him_both_ways_keeps_his_row_and_pens_and_bison_draws_in_his_own() {
    let Some(_) = data() else { return };
    for (p1, p2) in [(sagat(), bison_()), (bison_(), sagat())] {
        play_and_check(p1, p2, 400);
    }
}

#[test]
fn his_cape_intro_draws_in_his_own_row_before_the_fight_bit() {
    let Some(_) = data() else { return };
    for (p1, p2) in [(sagat(), bison_()), (bison_(), evil())] {
        let (expect, sides) = expected(p1, p2);
        let bison_side = if p1 == bison_() { 0 } else { 1 };
        let mut run = start(RulesetPreset::DefinitiveOverhaul, p1, p2);
        let (mut frames, mut f) = (0, 0);
        while flow_position(run.m()) != FIGHT_LOOP {
            run.idle(1);
            f += 1;
            assert!(f < 3_000, "the fight loop");
            if region(run.m(), sides[bison_side].0).is_some() {
                check_frame(run.m(), sides, &expect);
                frames += 1;
            }
        }
        assert!(frames > 60, "{p1:?} v {p2:?}: {frames} intro frames with him drawn");
    }
}

#[test]
fn against_himself_the_second_side_wears_his_mirror_pens_in_its_own_row() {
    let Some(_) = data() else { return };
    let rows = bonus_rows(bison_(), bison_()).unwrap();
    assert_ne!(rows.sides[0], rows.sides[1]);
    play_and_check(bison_(), bison_(), 300);
}

#[test]
fn evil_ryu_against_him_both_ways_each_draws_in_his_own_rows() {
    let Some(_) = data() else { return };
    for (p1, p2) in [(evil(), bison_()), (bison_(), evil())] {
        let rows = bonus_rows(p1, p2).unwrap();
        let mut all = vec![rows.sides[0].unwrap(), rows.sides[1].unwrap(), rows.flame.unwrap()];
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 3, "three different rows");
        play_and_check(p1, p2, 400);
    }
}

#[test]
fn a_snapshot_mid_fight_plays_on_exactly_and_keeps_the_borrowed_rows() {
    let Some(_) = data() else { return };
    let mut played = sf1(bison_(), evil());
    let inputs: Vec<_> = (0..400).map(exchange).collect();
    for &(a, b) in &inputs[..150] {
        played.step(a, b);
    }
    let snapshot = played.fight.save_netplay_snapshot(0);
    let mut restored = sf1(bison_(), evil());
    restored.fight.restore_netplay_snapshot(&snapshot);
    assert!(restored.m().state == played.m().state, "the restored frame is the saved one");
    for &(a, b) in &inputs[150..] {
        played.step(a, b);
        restored.step(a, b);
        assert!(restored.m().state == played.m().state, "frame {}", played.m().state.frame);
        assert_eq!(restored.m().toggle_state(), played.m().toggle_state());
    }
}

/// The game's slow motion: set on every KO, held from the KO to the result.
fn slow_motion(m: &PowerOnMachine) -> bool {
    m.work_ram()[(sf_engine::fighter::SCENE_MODE - WORK) as usize] & 0x20 != 0
}

#[test]
fn his_colours_hold_through_a_ko_and_his_win_pose_and_every_row_is_given_back() {
    let Some(_) = data() else { return };
    for preset in [RulesetPreset::ClassicCompetitive, RulesetPreset::DefinitiveOverhaul] {
        let (expect, sides) = expected(bison_(), ken());
        let mut run = fight(preset, bison_(), ken());
        // Ken left standing still; Bison sweeps him until the match ends.
        let (mut slow, mut posing, mut f) = (0, 0, 0);
        while !run.m().match_over() {
            check_frame(run.m(), sides, &expect);
            let p1 = match f % 40 {
                0..=11 => pad(&[R], &[]),
                12 => pad(&[D], &[MK]),
                _ => PlayerInputs::default(),
            };
            run.step(p1, PlayerInputs::default());
            slow += u32::from(slow_motion(run.m()));
            let scene = run.m().work_ram()[(sf_engine::fighter::SCENE_MODE - WORK) as usize];
            posing += u32::from(scene == 0 && region(run.m(), P1_STRUCT).is_some());
            f += 1;
            assert!(f < 30_000, "{preset:?}: the match never ended");
        }
        assert!(slow > 60, "{preset:?}: the KO's slow motion ({slow} frames)");
        assert!(posing > 60, "{preset:?}: his win poses ({posing} frames)");
        for _ in 0..2 {
            let ram = &run.m().state.paletteram[0x400..0x600];
            for row in 0..16u8 {
                let at = usize::from(row) * 32;
                assert_eq!(&ram[at..at + 32], rom_row(row), "{preset:?}: row {row} is the ROM's after the match");
            }
            run.idle(60);
        }
    }
}

/// BC4b (#345): his SF1+ extras stay out of the SF1 style, where he keeps
/// his SF1 kit: `236`, `214`, `623` and `421` with a punch, a kick, three
/// punches or three kicks start none of them; under SF1+ the same `236` +
/// a punch is his Psycho Shot.
#[test]
fn in_the_sf1_style_his_sf1_plus_extras_do_not_come_out() {
    if data().is_none() {
        return;
    }
    let extras = [bison::extras::SHOT, bison::extras::BLAST, bison::extras::INFERNO, bison::extras::WARP_FORWARD, bison::extras::WARP_BACK];
    let motions: [[&[usize]; 3]; 4] = [[&[D], &[D, R], &[R]], [&[D], &[D, L], &[L]], [&[R], &[D], &[D, R]], [&[L], &[D], &[D, L]]];
    let buttons: [&[usize]; 4] = [&[0], &[LK], &[0, MP, HP], &[LK, MK, 5]];
    let sf1_fight = sf1(bison_(), ken());
    for dirs in motions {
        for b in buttons {
            let mut run = Run { fight: sf1_fight.fight.clone() };
            let inputs = [pad(dirs[0], &[]), pad(dirs[1], &[]), pad(dirs[2], b), pad(dirs[2], b)];
            for n in 0..40 {
                run.step(inputs.get(n).copied().unwrap_or_default(), PlayerInputs::default());
                let id = run.fight.fight_read().fighters[0].move_id;
                assert!(!extras.contains(&id), "SF1 style, {dirs:?} + {b:?}: {id:#04x}");
            }
        }
    }
    let mut run = start(RulesetPreset::DefinitiveOverhaul, bison_(), ken());
    run.fight.set_selected_styles([Some(StylePick::for_revision(Revision::Sf1Plus, Loadout::Standard)); 2]);
    while flow_position(run.m()) != FIGHT_LOOP {
        run.idle(1);
    }
    run.idle(90);
    let mut ids = Vec::new();
    for p1 in [pad(&[D], &[]), pad(&[D, R], &[]), pad(&[R], &[0]), pad(&[R], &[0])].into_iter().chain([PlayerInputs::default(); 8]) {
        run.step(p1, PlayerInputs::default());
        ids.push(run.fight.fight_read().fighters[0].move_id);
    }
    assert!(ids.contains(&bison::extras::SHOT), "SF1+ style: {ids:x?}");
}
