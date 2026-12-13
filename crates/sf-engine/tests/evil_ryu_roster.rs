//! BC3b (#339): Evil Ryu from his roster slot, 12, in Versus and Training.
//!
//! The Local and Training bank ([`DataBank::build_local`]) holds his
//! own table at `0x1c_0000`; the shared bank, online play and replays keep
//! the twelve. Fights here start from that bank with him in the roster, as
//! the session starts them once the select binds him:
//!
//! - **His table.** Either side plays it, in Versus and Training.
//! - **His kit.** The Hadoken, the Shakunetsu in its own flame row, the
//!   Metsu Shoryuken (two hits light, three heavy), the dark Tatsumaki (each
//!   spin further than Ryu's), the Ashura Senku, his throw, and in SF1+ the
//!   Zugaihasatsu (an overhead) and the Senpukyaku.
//! - **His life.** 960 Sub-HP taking 1.10 times the damage in the SF1
//!   style, 864 in SF1+; under the 48-point life bar, 1.10 times with the
//!   tenths carried.
//! - **His colours.** Rows borrowed from fighters not in the fight, Ryu's
//!   own row and tiles untouched, both rows given back when the match ends,
//!   and a snapshot plays on exactly.
//!
//! Local ROMs and the local art pack only; each test skips without them.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::{evil_ryu_slot, DataBank};
use sf_engine::era::{Loadout, Revision, StylePick};
use sf_engine::bonus_palette::{rows_for, EvilRyuRows, BODY_PENS, MIRROR_PENS, RYU_TILES, SHAKUNETSU_PENS};
use sf_engine::fair_cpu::{perceive_fighters, Percept, FIGHT_LOOP};
use sf_engine::fighter::{P1_STRUCT, P2_STRUCT};
use sf_engine::moves::{ButtonClass, Dir, MoveInput, Strength};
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
const RECIPES: [&str; 1] = [include_str!("../../../art/recipes/ryu.json")];
const REVIEWS: [&str; 1] = [include_str!("../../../art/review/ryu.json")];
const ROM_SPRITE_PALETTES: usize = 0x1ba68;
const WORK: u32 = 0xff8000;
/// A made-up first code for his red-eyed sheet: the machine only remaps
/// codes, it draws nothing.
const EYES: u16 = 0x8000;

const R: usize = 0;
const L: usize = 1;
const D: usize = 2;
const MP: usize = 1;
const HP: usize = 2;
const LK: usize = 3;
const MK: usize = 4;

struct Data {
    assets: Assets,
    shared: Arc<DataBank>,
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
        let shared = Arc::new(DataBank::build(&assets.maincpu, &art.catalogues));
        let roster =
            Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues).with_evil_ryu_eyes(Some(EYES)));
        Some(Data { assets, shared, roster })
    })
    .as_ref()
}

fn evil() -> RosterFighter {
    BonusChallenger::EvilRyu.into()
}

fn ryu() -> RosterFighter {
    TournamentFighter::Ryu.into()
}

fn ken() -> RosterFighter {
    TournamentFighter::Ken.into()
}

// ---- the fight ---------------------------------------------------------------

struct Run {
    fight: Fight,
}

/// A fight of `p1` and `p2` under `preset`, in `revision`'s style when the
/// preset has the era engine, at control.
fn fight(preset: RulesetPreset, mode: PlayMode, p1: RosterFighter, p2: RosterFighter, revision: Option<Revision>) -> Run {
    let mut run = start(preset, mode, p1, p2, revision);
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
fn start(preset: RulesetPreset, mode: PlayMode, p1: RosterFighter, p2: RosterFighter, revision: Option<Revision>) -> Run {
    let d = data().unwrap();
    let mut config = MatchConfig::from_preset(preset);
    config.roster.mode = mode;
    config.roster.p1 = p1;
    config.roster.p2 = p2;
    let kind = if mode == PlayMode::Training { FightKind::TrainingDummy } else { FightKind::Local };
    let setup = FightSetup {
        kind,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: config.difficulty, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&d.assets.maincpu, setup, Some(0), None, Some(d.roster.clone()))
        .expect("the fight starts");
    if let Some(revision) = revision {
        fight.set_selected_styles([Some(StylePick::for_revision(revision, Loadout::Standard)); 2]);
    }
    Run { fight }
}

fn sf1(p1: RosterFighter, p2: RosterFighter) -> Run {
    fight(RulesetPreset::DefinitiveOverhaul, PlayMode::Versus, p1, p2, Some(Revision::Arcade1987))
}

fn sf1_plus(p1: RosterFighter, p2: RosterFighter) -> Run {
    fight(RulesetPreset::DefinitiveOverhaul, PlayMode::Versus, p1, p2, Some(Revision::Sf1Plus))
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
        assert!(self.m().unrecovered().is_empty(), "engine stops {:x?}", self.m().unrecovered());
    }

    fn idle(&mut self, frames: u32) {
        for _ in 0..frames {
            self.step(PlayerInputs::default(), PlayerInputs::default());
        }
    }

    /// P1's view: him and the opponent.
    fn seen(&self) -> Percept {
        let m = self.m();
        perceive_fighters(m.state.frame, true, m.work_ram(), &m.state.objectram, P1_STRUCT, P2_STRUCT)
    }

    fn table(&self, ps: u32) -> u32 {
        long(self.m().work_ram(), (ps - WORK) as usize + 0x12)
    }

    fn p1_move(&self) -> u8 {
        self.fight.fight_read().fighters[0].move_id
    }

    fn sub_hp(&self, side: usize) -> u16 {
        self.m().toggle_state().era.fighters[side].sub_hp
    }

    /// The 48-point bar's points of `ps`.
    fn points(&self, ps: u32) -> u16 {
        let w = self.m().work_ram();
        let at = (ps - WORK) as usize;
        u16::from(w[at + 7]) * 4 + u16::from(w[at + 6])
    }

    /// P1 walks to within `gap` pixels of P2.
    fn close_in(&mut self, gap: i16) {
        for _ in 0..300 {
            let v = self.seen();
            if (v.me.x - v.foe.x).abs() <= gap {
                self.idle(2);
                return;
            }
            let toward = if v.foe.x > v.me.x { R } else { L };
            self.step(pad(&[toward], &[]), PlayerInputs::default());
        }
        panic!("P1 never came within {gap} pixels");
    }

    /// P1's motion, as the move list's inputs press it, toward P2.
    /// Returns the hits P2's Sub-HP took meanwhile.
    fn motion(&mut self, motion: &'static [Dir], button: ButtonClass, strength: Strength) -> u32 {
        let v = self.seen();
        let mut hp = self.sub_hp(1);
        let mut hits = 0;
        for p1 in (MoveInput { motion, button }).frames(v.foe.x > v.me.x, strength) {
            self.step(p1, PlayerInputs::default());
            hits += u32::from(self.sub_hp(1) < hp);
            hp = self.sub_hp(1);
        }
        hits
    }

    /// Step `frames` idle frames, collecting P1's move ids.
    fn moves(&mut self, frames: u32) -> Vec<u8> {
        (0..frames)
            .map(|_| {
                self.idle(1);
                self.p1_move()
            })
            .collect()
    }

    /// Step `frames` idle frames, counting the hits P2's Sub-HP takes.
    fn hits_on_p2(&mut self, frames: u32, p2: PlayerInputs) -> u32 {
        let mut hp = self.sub_hp(1);
        let mut hits = 0;
        for _ in 0..frames {
            self.step(PlayerInputs::default(), p2);
            let now = self.sub_hp(1);
            if now < hp {
                hits += 1;
            }
            hp = now;
        }
        hits
    }
}

fn long(ram: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(ram[at..at + 4].try_into().unwrap())
}

fn word(ram: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([ram[at], ram[at + 1]])
}

const QCF: &[Dir] = &[Dir::Down, Dir::DownForward, Dir::Forward];
const QCB: &[Dir] = &[Dir::Down, Dir::DownBack, Dir::Back];
const DP: &[Dir] = &[Dir::Forward, Dir::Down, Dir::DownForward];
const ASHURA: &[Dir] = &[Dir::Forward, Dir::Down, Dir::DownForward];

// ---- the banks -------------------------------------------------------------------

#[test]
fn the_shared_bank_keeps_the_twelve_and_the_local_and_training_bank_adds_his_table() {
    let Some(d) = data() else { return };
    assert_eq!(d.shared.roster_table(evil()), None, "online play and replays never see him");
    assert_eq!(d.roster.roster_table(evil()), Some(evil_ryu_slot::TABLE));
    for f in TournamentFighter::ALL {
        assert_eq!(d.roster.roster_table(f.into()), d.shared.roster_table(f.into()), "{f:?}");
    }
    assert_eq!(d.shared.evil_ryu_eyes(), None);
}

#[test]
fn either_side_plays_his_table_in_versus_and_training() {
    let Some(_) = data() else { return };
    for mode in [PlayMode::Versus, PlayMode::Training] {
        let run = fight(RulesetPreset::DefinitiveOverhaul, mode, evil(), ken(), Some(Revision::Arcade1987));
        assert_eq!(run.table(P1_STRUCT), evil_ryu_slot::TABLE, "{mode:?}");
        assert_eq!(run.table(P2_STRUCT), TournamentFighter::Ken.move_table());
        let run = fight(RulesetPreset::DefinitiveOverhaul, mode, ryu(), evil(), Some(Revision::Sf1Plus));
        assert_eq!(run.table(P1_STRUCT), TournamentFighter::Ryu.move_table(), "{mode:?}");
        assert_eq!(run.table(P2_STRUCT), evil_ryu_slot::TABLE);
    }
    let run = fight(RulesetPreset::ClassicCompetitive, PlayMode::Versus, evil(), ken(), None);
    assert_eq!(run.table(P1_STRUCT), evil_ryu_slot::TABLE, "and under the 48-point bar");
}

// ---- his kit -----------------------------------------------------------------------

#[test]
fn his_hadoken_and_his_shakunetsu_in_its_own_flame_row() {
    let Some(_) = data() else { return };
    let rows = rows_for(evil(), ken()).unwrap();
    let mut run = sf1(evil(), ken());
    run.motion(QCF, ButtonClass::Punch, Strength::Light);
    assert!(run.moves(30).contains(&0x1a), "the Hadoken");
    run.idle(90);
    run.motion(QCF, ButtonClass::Punch, Strength::Heavy);
    let mut flame = 0;
    for _ in 0..60 {
        run.idle(1);
        let o = &run.m().state.objectram;
        for at in (0..12).map(|k| 0x100 + k * 0x40) {
            if o[at + 8] != 0 && long(o, at + 0x20) == P1_STRUCT && word(o, at + 2) & 0xf == u16::from(rows.flame) {
                flame += 1;
            }
        }
    }
    assert!(flame > 0, "the Shakunetsu is drawn in row {}", rows.flame);
    let row = &run.m().state.paletteram[0x400 + usize::from(rows.flame) * 32..][..32];
    for (pen, w) in SHAKUNETSU_PENS.iter().enumerate() {
        assert_eq!(word(row, 2 + 2 * pen), *w, "flame pen {}", pen + 1);
    }
}

#[test]
fn his_metsu_shoryuken_hits_twice_light_and_three_times_heavy() {
    let Some(_) = data() else { return };
    for (style, strength, hits) in [
        (sf1 as fn(RosterFighter, RosterFighter) -> Run, Strength::Light, 2),
        (sf1, Strength::Heavy, 3),
        (sf1_plus, Strength::Light, 2),
        (sf1_plus, Strength::Heavy, 3),
    ] {
        let mut run = style(evil(), ken());
        run.close_in(36);
        let landed = run.motion(DP, ButtonClass::Punch, strength) + run.hits_on_p2(60, PlayerInputs::default());
        assert_eq!(landed, hits, "{strength:?}");
    }
}

#[test]
fn his_dark_tatsumaki_carries_him_further_than_ryus() {
    let Some(_) = data() else { return };
    let travel = |p1: RosterFighter| {
        let mut run = sf1(p1, ken());
        // Back off first, so the spin never reaches Ken.
        for _ in 0..40 {
            let v = run.seen();
            let away = if v.foe.x > v.me.x { L } else { R };
            run.step(pad(&[away], &[]), PlayerInputs::default());
        }
        run.idle(10);
        let start = run.seen().me.x;
        run.motion(QCB, ButtonClass::Kick, Strength::Light);
        let moves = run.moves(70);
        assert!(moves.contains(&0x1b), "{p1:?}'s Tatsumaki");
        (run.seen().me.x - start).abs()
    };
    let (his, ryus) = (travel(evil()), travel(ryu()));
    assert!(his > ryus, "his spin goes {his} pixels, Ryu's {ryus}");
}

#[test]
fn his_ashura_senku_glides_forward() {
    let Some(_) = data() else { return };
    let mut run = sf1(evil(), ken());
    let start = run.seen().me.x;
    run.motion(ASHURA, ButtonClass::Kick, Strength::Light);
    let moves = run.moves(40);
    assert!(moves.contains(&0x2d), "the forward Ashura: {moves:x?}");
    assert!((run.seen().me.x - start).abs() > 30, "he glided");
}

#[test]
fn his_throw_throws() {
    let Some(_) = data() else { return };
    // SF1 has no throws; SF1+ gives every fighter his close throw.
    let mut run = sf1_plus(evil(), ken());
    run.close_in(32);
    let before = run.sub_hp(1);
    let v = run.seen();
    let fwd = if v.foe.x > v.me.x { R } else { L };
    run.step(pad(&[fwd], &[]), PlayerInputs::default());
    run.step(pad(&[fwd], &[HP]), PlayerInputs::default());
    let moves = run.moves(90);
    assert!(moves.contains(&sf_engine::combo::throw::THROW_MOVE), "the throw: {moves:x?}");
    assert!(run.sub_hp(1) < before);
}

#[test]
fn his_sf1_plus_command_normals_are_the_zugaihasatsu_overhead_and_the_senpukyaku() {
    let Some(_) = data() else { return };
    // The Zugaihasatsu hits Ken crouching to guard: an overhead.
    let mut run = sf1_plus(evil(), ken());
    run.close_in(40);
    let v = run.seen();
    let (fwd, ken_back) = if v.foe.x > v.me.x { (R, R) } else { (L, L) };
    let crouch_guard = pad(&[D, ken_back], &[]);
    let mut hp = run.sub_hp(1);
    run.step(pad(&[fwd], &[]), crouch_guard);
    run.step(pad(&[fwd], &[MP]), crouch_guard);
    let mut moves = vec![run.p1_move()];
    let mut hits = u32::from(run.sub_hp(1) < hp);
    hp = run.sub_hp(1);
    for _ in 0..50 {
        run.step(PlayerInputs::default(), crouch_guard);
        moves.push(run.p1_move());
        if run.sub_hp(1) < hp {
            hits += 1;
        }
        hp = run.sub_hp(1);
    }
    assert!(moves.contains(&evil_ryu_slot::ZUGAIHASATSU), "{moves:x?}");
    assert_eq!(hits, 2, "both hits land through a crouching guard");

    let mut run = sf1_plus(evil(), ken());
    run.close_in(48);
    run.motion(&[Dir::Forward], ButtonClass::Kick, Strength::Medium);
    let moves = run.moves(40);
    assert!(moves.contains(&evil_ryu_slot::SENPUKYAKU), "{moves:x?}");

    // In SF1 forward + MP is his standing MP.
    let mut run = sf1(evil(), ken());
    run.close_in(40);
    run.motion(&[Dir::Forward], ButtonClass::Punch, Strength::Medium);
    let moves = run.moves(30);
    assert!(!moves.contains(&evil_ryu_slot::ZUGAIHASATSU), "{moves:x?}");
}

// ---- his life ------------------------------------------------------------------------

/// The Sub-HP P1 loses to Ken's standing heavy punch.
fn takes_from_ken(p1: RosterFighter, revision: Revision) -> (u16, u16) {
    let mut run = fight(RulesetPreset::DefinitiveOverhaul, PlayMode::Versus, p1, ken(), Some(revision));
    let max = run.m().toggle_state().era.fighters[0].max_sub_hp;
    for _ in 0..300 {
        let v = run.seen();
        if (v.me.x - v.foe.x).abs() <= 40 {
            break;
        }
        let toward = if v.me.x > v.foe.x { R } else { L };
        run.step(PlayerInputs::default(), pad(&[toward], &[]));
    }
    run.idle(2);
    let before = run.sub_hp(0);
    run.step(PlayerInputs::default(), pad(&[], &[HP]));
    run.idle(40);
    (max, before - run.sub_hp(0))
}

#[test]
fn he_has_960_sub_hp_taking_a_tenth_more_in_sf1_and_864_in_sf1_plus() {
    let Some(_) = data() else { return };
    let (his_max, his) = takes_from_ken(evil(), Revision::Arcade1987);
    let (ryus_max, ryus) = takes_from_ken(ryu(), Revision::Arcade1987);
    assert_eq!((his_max, ryus_max), (960, 960));
    assert!(ryus > 0);
    assert_eq!(u32::from(his), (u32::from(ryus) * 11 + 5) / 10, "1.10x of Ryu's {ryus}");
    let (his_max, his) = takes_from_ken(evil(), Revision::Sf1Plus);
    let (_, ryus) = takes_from_ken(ryu(), Revision::Sf1Plus);
    assert_eq!(his_max, 864);
    assert_eq!(his, ryus, "no multiplier in SF1+");
}

/// The points P1 loses to `hits` of Ken's standing heavy punch under the
/// 48-point bar.
fn points_lost_to_ken(p1: RosterFighter, hits: u32) -> u16 {
    let mut run = fight(RulesetPreset::ClassicCompetitive, PlayMode::Versus, p1, ken(), None);
    let start = run.points(P1_STRUCT);
    let mut landed = 0;
    for _ in 0..hits {
        for _ in 0..300 {
            let v = run.seen();
            if (v.me.x - v.foe.x).abs() <= 40 {
                break;
            }
            let toward = if v.me.x > v.foe.x { R } else { L };
            run.step(PlayerInputs::default(), pad(&[toward], &[]));
        }
        let before = run.points(P1_STRUCT);
        run.step(PlayerInputs::default(), pad(&[], &[HP]));
        run.idle(60);
        if run.points(P1_STRUCT) < before {
            landed += 1;
        }
    }
    assert_eq!(landed, hits, "{p1:?}: every punch lands");
    start - run.points(P1_STRUCT)
}

#[test]
fn under_the_48_point_bar_each_hit_costs_him_a_tenth_more_with_the_tenths_carried() {
    let Some(_) = data() else { return };
    let (his, ryus) = (points_lost_to_ken(evil(), 3), points_lost_to_ken(ryu(), 3));
    assert!(ryus > 0);
    assert_eq!(u32::from(his), u32::from(ryus) * 11 / 10, "1.10x of Ryu's {ryus}, the tenths carried");
}

// ---- his colours -------------------------------------------------------------------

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

/// Check one frame: his side's drawn sprites in `body`, with his own tiles;
/// `ryu_side`'s, if Ryu, in row 0 with Ryu's; the borrowed rows hold his
/// pens and every other row is the ROM's.
fn check_frame(m: &PowerOnMachine, sides: [(u32, Option<u8>); 2], rows: EvilRyuRows) -> u32 {
    let o = &m.state.objectram;
    let mut seen = 0;
    for (ps, body) in sides {
        let Some(r) = region(m, ps) else { continue };
        for k in 0..24 {
            let at = r + k * 0x40;
            if !drawn(o, at) {
                continue;
            }
            seen += 1;
            let (code, row) = (word(o, at), word(o, at + 2) & 0xf);
            match body {
                Some(body) => {
                    assert!(row != 0, "frame {}: his sprite {k} is in Ryu's row", m.state.frame);
                    if row == u16::from(body) {
                        assert!(code >= RYU_TILES, "frame {}: his sprite {k} draws Ryu's tile {code:#x}", m.state.frame);
                    }
                }
                None => assert!(code < EYES, "frame {}: Ryu's sprite {k} draws {code:#x}", m.state.frame),
            }
        }
    }
    let ram = &m.state.paletteram[0x400..0x600];
    for row in 0..16u8 {
        let bytes = &ram[usize::from(row) * 32..][..32];
        let pens: Option<&[u16]> = if row == rows.body {
            Some(&BODY_PENS)
        } else if Some(row) == rows.mirror {
            Some(&MIRROR_PENS)
        } else if row == rows.flame {
            None
        } else {
            assert_eq!(bytes, rom_row(row), "frame {}: row {row} is the ROM's", m.state.frame);
            continue;
        };
        if let Some(pens) = pens {
            for (pen, w) in pens.iter().enumerate() {
                assert_eq!(word(bytes, 2 * pen), *w, "row {row} pen {pen}");
            }
            assert_eq!(&bytes[30..], &rom_row(0)[30..], "row {row} pen 15");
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

#[test]
fn ryu_against_him_both_ways_keeps_ryus_row_and_tiles_and_he_draws_in_his_own() {
    let Some(_) = data() else { return };
    for (p1, p2) in [(ryu(), evil()), (evil(), ryu())] {
        let rows = rows_for(p1, p2).unwrap();
        let sides = [
            (P1_STRUCT, (p1 == evil()).then_some(rows.body)),
            (P2_STRUCT, (p2 == evil()).then_some(rows.body)),
        ];
        let mut run = sf1(p1, p2);
        let mut seen = 0;
        for i in 0..400 {
            let (a, b) = exchange(i);
            run.step(a, b);
            seen += check_frame(run.m(), sides, rows);
        }
        assert!(seen > 400 * 10, "{p1:?} v {p2:?}: {seen} sprites checked");
    }
}

#[test]
fn against_himself_the_second_side_is_in_the_mirror_row() {
    let Some(_) = data() else { return };
    let rows = rows_for(evil(), evil()).unwrap();
    let mirror = rows.mirror.unwrap();
    let mut run = sf1(evil(), evil());
    let mut seen = 0;
    for i in 0..300 {
        let (a, b) = exchange(i);
        run.step(a, b);
        seen += check_frame(run.m(), [(P1_STRUCT, Some(rows.body)), (P2_STRUCT, Some(mirror))], rows);
        let o = &run.m().state.objectram;
        if let Some(r) = region(run.m(), P2_STRUCT) {
            for k in (0..24).filter(|k| drawn(o, r + k * 0x40)) {
                assert_ne!(word(o, r + k * 0x40 + 2) & 0xf, u16::from(rows.body), "the second side is never in the first's row");
            }
        }
    }
    assert!(seen > 300 * 10);
}

#[test]
fn a_snapshot_mid_fight_plays_on_exactly_and_keeps_the_borrowed_rows() {
    let Some(_) = data() else { return };
    let mut played = sf1(evil(), ken());
    let inputs: Vec<_> = (0..400).map(exchange).collect();
    for &(a, b) in &inputs[..150] {
        played.step(a, b);
    }
    let snapshot = played.fight.save_netplay_snapshot(0);
    // A fresh fight of his to restore into, as rollback does.
    let mut restored = sf1(evil(), ken());
    restored.fight.restore_netplay_snapshot(&snapshot);
    assert!(restored.m().state == played.m().state, "the restored frame is the saved one");
    for &(a, b) in &inputs[150..] {
        played.step(a, b);
        restored.step(a, b);
        assert!(restored.m().state == played.m().state, "frame {}", played.m().state.frame);
        assert_eq!(restored.m().toggle_state(), played.m().toggle_state());
    }
}

#[test]
fn his_walk_in_draws_in_his_own_rows_before_the_fight_bit_and_gives_them_back() {
    let Some(_) = data() else { return };
    let rows = rows_for(evil(), ken()).unwrap();
    let mut run = start(RulesetPreset::ClassicCompetitive, PlayMode::Versus, evil(), ken(), None);
    let (mut frames, mut f) = (0, 0);
    while flow_position(run.m()) != FIGHT_LOOP {
        run.idle(1);
        f += 1;
        assert!(f < 3_000, "the fight loop");
        if region(run.m(), P1_STRUCT).is_some() {
            check_frame(run.m(), [(P1_STRUCT, Some(rows.body)), (P2_STRUCT, None)], rows);
            frames += 1;
        }
    }
    assert!(frames > 60, "{frames} intro frames with him drawn");
    // Ken left standing still; P1 sweeps him until the match ends.
    let mut f = 0;
    while !run.fight.is_over() {
        let p1 = match f % 40 {
            0..=11 => pad(&[R], &[]),
            12 => pad(&[D], &[MK]),
            _ => PlayerInputs::default(),
        };
        run.step(p1, PlayerInputs::default());
        f += 1;
        assert!(f < 20_000, "the match never ended");
    }
    run.idle(5);
    let ram = &run.m().state.paletteram[0x400..0x600];
    let rom = &data().unwrap().assets.maincpu[ROM_SPRITE_PALETTES..ROM_SPRITE_PALETTES + 0x200];
    assert_eq!(ram, rom, "every row is the ROM's once the match is over");
}

#[test]
fn every_borrowed_row_is_the_roms_again_once_the_match_is_over() {
    let Some(_) = data() else { return };
    let mut run = fight(RulesetPreset::ClassicCompetitive, PlayMode::Versus, evil(), ken(), None);
    let rows = rows_for(evil(), ken()).unwrap();
    let body = &run.m().state.paletteram[0x400 + usize::from(rows.body) * 32..][..2];
    assert_eq!(word(body, 0), BODY_PENS[0]);
    // Ken left standing still; P1 sweeps him until the match ends.
    let mut f = 0;
    while !run.fight.is_over() {
        let p1 = match f % 40 {
            0..=11 => pad(&[R], &[]),
            12 => pad(&[D], &[MK]),
            _ => PlayerInputs::default(),
        };
        run.step(p1, PlayerInputs::default());
        f += 1;
        assert!(f < 20_000, "the match never ended");
    }
    run.idle(5);
    let ram = &run.m().state.paletteram[0x400..0x600];
    let rom = &data().unwrap().assets.maincpu[ROM_SPRITE_PALETTES..ROM_SPRITE_PALETTES + 0x200];
    for row in [rows.body, rows.flame] {
        let at = usize::from(row) * 32;
        assert_eq!(&ram[at..at + 32], &rom[at..at + 32], "row {row} is given back");
    }
}

// ---- his colours in slow motion ---------------------------------------------------

/// The game's slow motion: set on a fireball hit (when the preset keeps the
/// slowdown) and on every KO, held from the KO to the result.
fn slow_motion(m: &PowerOnMachine) -> bool {
    m.work_ram()[(sf_engine::fighter::SCENE_MODE - WORK) as usize] & 0x20 != 0
}

/// His body row holds his pens, his flame row his red, and every sprite
/// of his drawn is in neither Ryu's row nor Ryu's tiles.
fn his_colours(m: &PowerOnMachine, ps: u32, rows: EvilRyuRows) {
    let frame = m.state.frame;
    let ram = &m.state.paletteram[0x400..0x600];
    let body = &ram[usize::from(rows.body) * 32..][..32];
    for (pen, w) in BODY_PENS.iter().enumerate() {
        assert_eq!(word(body, 2 * pen), *w, "frame {frame}: body row {} pen {pen}", rows.body);
    }
    let flame = &ram[usize::from(rows.flame) * 32..][..32];
    for (pen, w) in SHAKUNETSU_PENS.iter().enumerate() {
        assert_eq!(word(flame, 2 + 2 * pen), *w, "frame {frame}: flame row {} pen {}", rows.flame, pen + 1);
    }
    let o = &m.state.objectram;
    if let Some(r) = region(m, ps) {
        for at in (0..24).map(|k| r + k * 0x40).filter(|&at| drawn(o, at)) {
            let (code, row) = (word(o, at), word(o, at + 2) & 0xf);
            assert!(row != 0, "frame {frame}: his sprite at {at:#x} is in Ryu's row");
            if row == u16::from(rows.body) {
                assert!(code >= RYU_TILES, "frame {frame}: his sprite at {at:#x} draws Ryu's tile {code:#x}");
            }
        }
    }
}

/// P1 throws `strength` fireballs at Ken, who stands still, until the
/// match is over, checking his colours on every frame; then the rows are
/// the ROM's again. Returns the frames of slow motion seen, and the frames
/// after a KO (the scene byte 0) with him still drawn: his win poses.
fn fireballs_to_the_end(mut run: Run, strength: Strength) -> (u32, u32) {
    let rows = rows_for(evil(), ken()).unwrap();
    let (mut slow, mut posing) = (0, 0);
    let mut f = 0;
    while !run.m().match_over() {
        his_colours(run.m(), P1_STRUCT, rows);
        if f % 90 == 0 && !slow_motion(run.m()) {
            run.motion(QCF, ButtonClass::Punch, strength);
        } else {
            run.idle(1);
        }
        slow += u32::from(slow_motion(run.m()));
        let scene = run.m().work_ram()[(sf_engine::fighter::SCENE_MODE - WORK) as usize];
        posing += u32::from(scene == 0 && region(run.m(), P1_STRUCT).is_some());
        f += 1;
        assert!(f < 30_000, "the match never ended");
    }
    for _ in 0..2 {
        let ram = &run.m().state.paletteram[0x400..0x600];
        for row in [rows.body, rows.flame] {
            let at = usize::from(row) * 32;
            assert_eq!(&ram[at..at + 32], rom_row(row), "row {row} is given back after the match");
        }
        run.idle(60);
    }
    (slow, posing)
}

#[test]
fn his_colours_hold_from_a_hadoken_ko_through_the_win_pose() {
    let Some(_) = data() else { return };
    let (slow, posing) = fireballs_to_the_end(sf1(evil(), ken()), Strength::Light);
    assert!(slow > 60, "the KO's slow motion ({slow} frames)");
    assert!(posing > 60, "his win poses ({posing} frames)");
}

#[test]
fn his_colours_hold_from_a_shakunetsu_ko_through_the_win_pose() {
    let Some(_) = data() else { return };
    let (slow, posing) = fireballs_to_the_end(sf1(evil(), ken()), Strength::Heavy);
    assert!(slow > 60, "the KO's slow motion ({slow} frames)");
    assert!(posing > 60, "his win poses ({posing} frames)");
}

#[test]
fn his_colours_hold_through_the_fireball_hit_slowdown() {
    let Some(_) = data() else { return };
    let preset = MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul).with_disable_fireball_slowdown(false).preset;
    assert_eq!(preset, RulesetPreset::Custom);
    let d = data().unwrap();
    let mut config = MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul).with_disable_fireball_slowdown(false);
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = evil();
    config.roster.p2 = ken();
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: config.difficulty, round_time: 100 }.dsw2(),
    };
    let fight = Fight::start_banked(&d.assets.maincpu, setup, Some(0), None, Some(d.roster.clone())).expect("the fight starts");
    let mut run = Run { fight };
    while flow_position(run.m()) != FIGHT_LOOP {
        run.idle(1);
    }
    run.idle(90);
    let rows = rows_for(evil(), ken()).unwrap();
    let mut slow = 0;
    for f in 0..600 {
        if f % 90 == 0 && !slow_motion(run.m()) {
            run.motion(QCF, ButtonClass::Punch, Strength::Light);
        } else {
            run.idle(1);
        }
        slow += u32::from(slow_motion(run.m()));
        his_colours(run.m(), P1_STRUCT, rows);
    }
    assert!(slow > 0, "a fireball hit slows the game");
}
