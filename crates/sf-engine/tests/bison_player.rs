//! BC9 (#35) from his roster slot (BC4a, #344): M. Bison in real fights.
//!
//! [`GameSession::with_player_tables`] writes his 1987 player table, built
//! from his approved catalogue alone, at his own roster slot, 13, of the
//! Local and Training bank; the shared bank never holds it. Picking him in
//! Local's select (wave 1 released through the test seam) binds it, and
//! the fight draws him in his own pens in a row borrowed for the fight. At
//! the headless session's seam, driven by inputs in Local under Classic
//! Competitive with bonus challengers on: he is bound to that table, every
//! tile he shows is one of his own poses, he walks, crouches, blocks and
//! jumps, every normal comes out with the frames its data says, and the
//! boxes the bank writes hold his drawings. Local ROMs and the local art
//! pack only; each test skips without them.

#[path = "support/select.rs"]
mod select;

use std::collections::BTreeSet;
use std::path::Path;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::{bison, in_bank, DataBank, PoseGeom, APEX_POINTER};
use sf_engine::fight_reader::FighterRead;
use sf_engine::fighter::{P1_STRUCT, P2_STRUCT};
use sf_engine::front::cabinet::flow_position;
use sf_engine::front::{FrameInputs, FrameOutput, GameSession, Transition};
use sf_engine::bonus_palette;
use sf_engine::roster::{BonusChallenger, RosterFighter, TournamentFighter};
use sf_video::art::{load_art_from, Art, ArtSources, Pens, TRANSPARENT};
use sf_video::art_pack::ArtPack;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 2] = [
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/bison.json"),
];
const REVIEWS: [&str; 2] = [
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/bison.json"),
];

/// The game flow's fight loop (`0x3eafa`).
const FIGHT_LOOP: u32 = 0x3eafa;
const RIGHT: usize = 0;
const LEFT: usize = 1;
const DOWN: usize = 2;
const UP: usize = 3;
const CLASSIC: RulesetPreset = RulesetPreset::ClassicCompetitive;
/// His roster slot, 13, of the extended data bank: his table.
const TABLE: u32 = 0x1d_0000;

struct Local {
    a: Assets,
    art: Art,
}

fn local_roms() -> Option<Local> {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    let a = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(
        &a,
        &ArtSources {
            recipes: &RECIPES,
            reviews: Some(&REVIEWS),
            pack: Ok(&pack),
        },
    )
    .expect("the art loads");
    assert!(art.catalogue("bison").is_some(), "Bison's poses load: {:?}", art.kept);
    Some(Local { a, art })
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn hold(dirs: &[usize]) -> FrameInputs {
    with(|i| dirs.iter().for_each(|&d| i.p1.directions[d] = true))
}

fn press(dirs: &[usize], button: usize) -> FrameInputs {
    with(|i| {
        dirs.iter().for_each(|&d| i.p1.directions[d] = true);
        i.p1.buttons[button] = true;
    })
}

fn tap(s: &mut GameSession, input: FrameInputs) -> FrameOutput {
    let out = s.step(input);
    s.step(idle());
    out
}

fn until(s: &mut GameSession, name: &str, limit: u32) {
    for _ in 0..limit {
        if s.step(idle()).screen == name {
            return;
        }
    }
    panic!("never reached {name} in {limit} frames (at {})", s.screen());
}

/// Step until the fight loop, then `settle` frames more.
fn to_fight_loop(s: &mut GameSession, settle: u32) {
    let mut f = 0;
    while s.fight_machine().map(flow_position) != Some(FIGHT_LOOP) {
        s.step(idle());
        f += 1;
        assert!(f < 3_000, "the fight loop (at {})", s.screen());
    }
    for _ in 0..settle {
        s.step(idle());
    }
}

/// A session under `config` given the extended sprite bank and the
/// extended data banks, wave 1 released through the test seam.
fn session_with(l: &Local, config: MatchConfig) -> GameSession {
    let a = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    GameSession::new(a, config)
        .with_released_waves(1)
        .with_sprite_bank(&l.art.bank)
        .with_player_tables(&l.art.catalogues)
}

/// Classic Competitive with bonus challengers on.
fn session(l: &Local) -> GameSession {
    let mut config = MatchConfig::from_preset(CLASSIC);
    config.roster.bonus_challengers = true;
    session_with(l, config)
}

/// The Definitive Overhaul, in his default style.
fn definitive(l: &Local) -> GameSession {
    session_with(l, MatchConfig::definitive())
}

/// The bank his fights bind: the Local and Training bank.
fn his_bank(s: &GameSession) -> DataBank {
    s.roster_bank().expect("the Local and Training bank").clone()
}

/// Local: P1 on Bison's tile, P2 Ken, at the fight loop.
fn local_at_loop(s: GameSession, settle: u32) -> GameSession {
    let mut s = to_fight_screen(s);
    to_fight_loop(&mut s, settle);
    s
}

/// Local: P1 on Bison's tile, P2 Ken, on the fight screen.
fn to_fight_screen(mut s: GameSession) -> GameSession {
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, hold(&[DOWN]));
    tap(&mut s, with(|i| i.menu.confirm = true)); // Multi Player
    tap(&mut s, with(|i| i.menu.confirm = true)); // Local
    // The released roster's seven-by-two grid: Bison's tile is the last,
    // down a row and six right of Ryu's.
    tap(&mut s, hold(&[DOWN]));
    for _ in 0..6 {
        tap(&mut s, hold(&[RIGHT]));
    }
    let bison = RosterFighter::from(BonusChallenger::Bison);
    assert_eq!(
        select::confirm_fighter(&mut s, with(|i| i.menu.confirm = true), tap).transition,
        Some(Transition::Picked(bison))
    );
    let out = select::confirm_fighter(&mut s, with(|i| i.p2.buttons[0] = true), GameSession::step);
    assert_eq!(out.transition, Some(Transition::Fighters(bison, TournamentFighter::Ken.into())));
    s.step(idle());
    until(&mut s, "country select", 40);
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    until(&mut s, "fight", 40);
    s
}

/// Bison picked in Local against Ken, at control.
fn bison_local(l: &Local) -> GameSession {
    local_at_loop(session(l), 240)
}

/// Bison and Ken backed away from each other, so nothing connects.
fn apart(l: &Local) -> GameSession {
    let mut s = bison_local(l);
    for _ in 0..35 {
        s.step(with(|i| i.p2.directions[RIGHT] = true));
    }
    for _ in 0..30 {
        s.step(idle());
    }
    s
}

fn p1(s: &GameSession) -> FighterRead {
    s.fight().unwrap().fight_read().fighters[0]
}

fn rl(s: &GameSession, addr: u32) -> u32 {
    let w = s.fight_machine().unwrap().work_ram();
    let a = (addr - 0xff8000) as usize;
    u32::from_be_bytes(w[a..a + 4].try_into().unwrap())
}

fn entity(s: &GameSession, ps: u32) -> usize {
    let w = s.fight_machine().unwrap().work_ram();
    let a = (ps + 0x10 - 0xff8000) as usize;
    u16::from_be_bytes([w[a], w[a + 1]]) as usize
}

/// A fighter's grid left edge on screen.
fn grid_x(s: &GameSession, ps: u32) -> i32 {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, ps);
    u16::from_be_bytes([o[e + 6], o[e + 7]]) as i16 as i32
}

/// P1's grid: its top and left on screen.
fn p1_grid(s: &GameSession) -> (u16, u16) {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, P1_STRUCT);
    (
        u16::from_be_bytes([o[e + 4], o[e + 5]]),
        u16::from_be_bytes([o[e + 6], o[e + 7]]),
    )
}

/// P1's grid centre y: its top plus half its height.
fn p1_centre_y(s: &GameSession) -> i32 {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, P1_STRUCT);
    let cell = if u16::from_be_bytes([o[e + 2], o[e + 3]]) & 0x400 != 0 { 32 } else { 16 };
    p1_grid(s).0 as i16 as i32 + (o[e + 0xc] as i32 + 1) * cell / 2
}

/// All sprite codes P1's live object entries draw this frame.
fn p1_codes(s: &GameSession) -> Vec<u16> {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, P1_STRUCT);
    let n = (o[e + 0xc] as usize + 1) * (o[e + 0xd] as usize + 1);
    (0..n.min(24))
        .map(|k| u16::from_be_bytes([o[e + 0x40 * k], o[e + 0x40 * k + 1]]))
        .collect()
}

/// Every sprite code a grid of `(code, large, rows, cols)` draws.
fn grid_codes(code: u16, large: bool, rows: u8, cols: u8, out: &mut BTreeSet<u16>) {
    let (dc, dr) = if large { (2u16, 0x20u16) } else { (1, 0x10) };
    for r in 0..=rows as u16 {
        for c in 0..=cols as u16 {
            out.insert(code + r * dr + c * dc);
        }
    }
}

/// Every tile of every pose of his catalogue.
fn his_codes(l: &Local) -> BTreeSet<u16> {
    let mut his = BTreeSet::new();
    for p in &l.art.catalogue("bison").unwrap().poses {
        grid_codes(p.grid.code, p.grid.large, p.grid.rows, p.grid.cols, &mut his);
    }
    his
}

/// The pose of his catalogue whose grid starts at `code`.
fn pose_at(l: &Local, code: u16) -> Option<String> {
    l.art
        .catalogue("bison")
        .unwrap()
        .poses
        .iter()
        .find(|p| p.grid.code == code)
        .map(|p| p.name.clone())
}

fn unrecovered(s: &GameSession) -> Vec<u32> {
    s.fight_machine()
        .map(|m| m.unrecovered().to_vec())
        .unwrap_or_default()
}

/// Read the ROM and the extended data bank together, as the 68000 bus does.
struct Data<'a> {
    rom: &'a [u8],
    bank: &'a DataBank,
}

impl Data<'_> {
    fn b(&self, a: u32) -> u8 {
        if in_bank(a) {
            self.bank.rb(a)
        } else {
            self.rom.get(a as usize).copied().unwrap_or(0xff)
        }
    }

    fn w(&self, a: u32) -> u16 {
        u16::from_be_bytes([self.b(a), self.b(a + 1)])
    }

    fn l(&self, a: u32) -> u32 {
        (self.w(a) as u32) << 16 | self.w(a + 2) as u32
    }

    fn move_frames(&self, table: u32, id: u8) -> Vec<bool> {
        let h = sf_engine::data_bank::move_header(|address| self.l(address), table, id).expect("move header");
        assert_eq!(self.b(h + 8), 1, "move {id:#04x} present");
        self.header_frames(h)
    }

    /// Special `id`'s frames on button `b` (0 to 5, LP to HK): his Crusher
    /// and Knee Press keep a header for each light and medium button.
    fn special_frames(&self, id: u8, b: usize) -> Vec<bool> {
        use sf_engine::data_bank::command_normals::CommandNormal as C;
        let normal = match (id, b % 3) {
            (0x1a, 0) => Some(C::BisonLightCrusher),
            (0x1a, 1) => Some(C::BisonMediumCrusher),
            (0x1b, 0) => Some(C::BisonLightKneePress),
            (0x1b, 1) => Some(C::BisonMediumKneePress),
            _ => None,
        };
        match normal {
            Some(n) => self.header_frames(self.bank.command_normal_header(n).expect("his header")),
            None => self.move_frames(TABLE, id),
        }
    }

    fn header_frames(&self, h: u32) -> Vec<bool> {
        let mut out = Vec::new();
        let ticks = (self.b(h + 0xb) as usize + 1) * (self.b(h + 0xe) as usize + 1);
        out.extend(std::iter::repeat_n(self.b(h + 0xf) & 0x80 != 0, ticks));
        let stream = self.l(h + 0x2c);
        if stream != 0 {
            self.stream_frames(stream, &mut out);
        }
        out
    }

    fn stream_frames(&self, mut a: u32, out: &mut Vec<bool>) {
        loop {
            match self.b(a) {
                0xfd => break,
                0xfe => a = self.l(a + 2),
                0xff => {
                    if self.l(a + 2) == 0x45630 {
                        break;
                    }
                    a += 6;
                }
                hold => {
                    let dur = self.b(a + 1);
                    let active = self.b(a + 0x1a) & 0x80 != 0;
                    let ticks = (hold as usize + 1) * (dur as usize + 1);
                    out.extend(std::iter::repeat_n(active, ticks));
                    a += 0x20;
                }
            }
        }
    }

    fn jump_frames(&self, table: u32, jump: u8, kick: bool, level: u32) -> Vec<bool> {
        let rec = self.l(table + APEX_POINTER);
        let entry = rec + if kick { 0x1c } else { 4 } + (jump as u32 - 9) * 8;
        let stream = self.l(self.l(entry + 4) + (level - 1) * 4);
        let mut out = Vec::new();
        self.stream_frames(stream, &mut out);
        out
    }
}

/// Feed `inputs` then `after` and record `attack_active` on every frame P1
/// is in move `id` (with the busy bit set).
fn measure_then(s: &mut GameSession, inputs: &[FrameInputs], after: FrameInputs, id: u8) -> Vec<bool> {
    let mut out = Vec::new();
    let mut seen = false;
    for n in 0..200 {
        let i = inputs.get(n).copied().unwrap_or(after);
        s.step(i);
        let r = p1(s);
        if r.move_id == id && r.state & 0x80 != 0 {
            seen = true;
            out.push(r.attack_active);
        } else if seen {
            break;
        }
    }
    assert!(seen, "move {id:#04x} came out (now in {:#04x})", p1(s).move_id);
    out
}

/// Every normal: its name, inputs, what is held after, its move id and its
/// strength level.
fn normals() -> Vec<(String, Vec<FrameInputs>, FrameInputs, u8, u32)> {
    let mut out = Vec::new();
    let names = ["LP", "MP", "HP", "LK", "MK", "HK"];
    let level = |b: usize| (b % 3) as u32 + 1;
    for (b, &id) in [0x0d, 0x0f, 0x10, 0x14, 0x15, 0x16].iter().enumerate() {
        out.push((format!("standing {}", names[b]), vec![press(&[], b), press(&[], b)], idle(), id, level(b)));
    }
    for (b, &id) in [0x11, 0x1c, 0x1c, 0x17, 0x17, 0x18].iter().enumerate() {
        let mut inputs = vec![hold(&[DOWN]); 4];
        inputs.extend([press(&[DOWN], b), press(&[DOWN], b)]);
        out.push((format!("crouching {}", names[b]), inputs, hold(&[DOWN]), id, level(b)));
    }
    for (jump, dirs, ids) in [
        ("straight", vec![UP], [0x20, 0x20, 0x20, 0x23, 0x23, 0x26]),
        ("forward", vec![UP, RIGHT], [0x21, 0x21, 0x21, 0x24, 0x24, 0x24]),
        ("back", vec![UP, LEFT], [0x22, 0x22, 0x22, 0x25, 0x25, 0x25]),
    ] {
        for (b, &id) in ids.iter().enumerate() {
            let mut inputs = vec![hold(&dirs); 2];
            inputs.extend(vec![idle(); 10]);
            inputs.extend([press(&[], b), press(&[], b)]);
            out.push((format!("{jump} jump {}", names[b]), inputs, idle(), id, level(b)));
        }
    }
    out
}

// ---- the tests ---------------------------------------------------------------

#[test]
fn his_pens_are_the_bonus_files_kept_for_his_roster_slot() {
    let Some(l) = local_roms() else { return };
    let words = bison::palette_words();
    // Pen 0 of `art/bonus/bison.json` is #440011.
    assert_eq!(words[0], 0x401);
    // The Local and Training bank carries them for his slot, with the row
    // his records name; the shared bank has none.
    let s = session(&l);
    let recolour = his_bank(&s).recolour().expect("his pens");
    let bison = RosterFighter::from(BonusChallenger::Bison);
    assert_eq!((recolour.fighter, recolour.pens), (bison, words));
    assert_ne!(recolour.mirror, words, "his mirror match's second side differs");
    assert!(s.data_bank().is_none_or(|b| b.recolour().is_none()));
}

#[test]
fn he_plays_on_his_table_at_his_roster_slot_and_only_from_the_local_and_training_bank() {
    let Some(l) = local_roms() else { return };
    let mut s = bison_local(&l);
    assert_eq!(rl(&s, P1_STRUCT + 0x12), TABLE, "bound to his roster slot");
    assert_eq!(rl(&s, P2_STRUCT + 0x12), TournamentFighter::Ken.move_table());
    let bank = his_bank(&s);
    let bison = RosterFighter::from(BonusChallenger::Bison);
    assert_eq!(bank.roster_table(bison), Some(TABLE));
    assert_eq!(bison::TABLE, TABLE);
    let log = s.take_log();
    assert!(log.iter().any(|l| l.contains("M. Bison plays his own table at roster slot 13")), "{log:?}");
    // Every move his table holds draws his poses: each header's grid is one
    // of his catalogue's.
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x04, 0x05, 0x08, 0x09, 0x0c, 0x0d, 0x10, 0x16, 0x18] {
        let h = sf_engine::data_bank::move_header(|a| data.l(a), TABLE, id).expect("a header");
        let code = data.w(h);
        assert!(pose_at(&l, code).is_some(), "move {id:#04x} starts on {code:#06x}, a pose of his");
    }
    let stance = sf_engine::data_bank::move_header(|a| data.l(a), TABLE, 0x01).unwrap();
    assert_eq!(pose_at(&l, data.w(stance)).as_deref(), Some("stance"));

    // The shared bank (when the art built one) never holds his table, and
    // Sagat's slot in either bank is Sagat's (or empty without his poses):
    // never Bison's.
    let shared = s.data_bank();
    assert!(shared.is_none_or(|b| b.roster_table(bison).is_none() && !b.notes().join(" ").contains("M. Bison")));
    for bank in shared.into_iter().chain([&bank]) {
        if let Some(table) = bank.table(TournamentFighter::Sagat) {
            let data = Data { rom: &l.a.maincpu, bank };
            let h = sf_engine::data_bank::move_header(|a| data.l(a), table, 0x01).unwrap();
            assert!(pose_at(&l, data.w(h)).is_none());
        }
    }

    for _ in 0..90 {
        s.step(hold(&[DOWN]));
        assert_eq!((p1(&s).move_id, p1(&s).state), (0x05, 0x14));
    }
    assert!(unrecovered(&s).is_empty(), "{:05x?}", unrecovered(&s));
}

#[test]
fn his_intro_throws_off_the_cape_and_he_stands_in_his_stance() {
    let Some(l) = local_roms() else { return };
    let mut s = to_fight_screen(session(&l));
    let mut shown = Vec::new();
    for _ in 0..600 {
        if s.fight_machine().is_none() {
            s.step(idle());
            continue;
        }
        s.step(idle());
        if let Some(name) = pose_at(&l, p1_codes(&s)[0]) {
            if shown.last() != Some(&name) {
                shown.push(name);
            }
        }
    }
    println!("intro: {shown:?}");
    let at = |n: &str| shown.iter().position(|p| p == n);
    let (one, two, stance) = (at("intro-1"), at("intro-2"), at("stance"));
    assert!(two.is_some() && stance.is_some(), "{shown:?}");
    assert!(one.is_none_or(|one| one < two.unwrap()), "{shown:?}");
    assert!(two < stance, "the cape comes off before his stance: {shown:?}");
}

/// A fighter's grid centre x on screen.
fn centre_x(s: &GameSession, ps: u32) -> i32 {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, ps);
    let cell = if u16::from_be_bytes([o[e + 2], o[e + 3]]) & 0x400 != 0 { 32 } else { 16 };
    grid_x(s, ps) + (o[e + 0xd] as i32 + 1) * cell / 2
}

#[test]
fn he_warps_in_as_far_from_his_edge_as_ken_walks_in_from_his() {
    let Some(l) = local_roms() else { return };
    let mut s = to_fight_screen(session(&l));
    // From his first frame on the fight screen he stands where he fights
    // from: he appears there (a warp), throws off the cape and takes his
    // stance without stepping.
    let mut xs = BTreeSet::new();
    for _ in 0..900 {
        s.step(idle());
        if s.fight_machine().is_none() || grid_x(&s, P1_STRUCT) == 0 {
            continue;
        }
        if p1(&s).move_id == 0x01 {
            break;
        }
        xs.insert(centre_x(&s, P1_STRUCT));
    }
    assert_eq!(p1(&s).move_id, 0x01, "he reaches his stance");
    // As far in from the screen's left edge as Ken stops from its right.
    let left = centre_x(&s, P1_STRUCT) - sf_video::render::VISAREA_X as i32;
    let right = (sf_video::render::VISAREA_X + sf_video::render::WIDTH) as i32 - centre_x(&s, P2_STRUCT);
    assert!((left - right).abs() <= 12, "{left} in from the left, Ken {right} in from the right; intro x {xs:?}; grids {} {}; scroll {:?}", grid_x(&s, P1_STRUCT), grid_x(&s, P2_STRUCT), s.fight_machine().unwrap().state.scene().fg_scroll);
    assert!(xs.iter().all(|&x| (x - centre_x(&s, P1_STRUCT)).abs() <= 24), "he stays put: {xs:?}");
}

#[test]
fn he_walks_crouches_blocks_and_jumps() {
    let Some(l) = local_roms() else { return };
    let start = bison_local(&l);
    let mut s = start.clone();
    let (ground, x0) = p1_grid(&s);
    for _ in 0..30 {
        s.step(hold(&[RIGHT]));
        assert_eq!(p1(&s).move_id, 0x02);
    }
    let (_, x1) = p1_grid(&s);
    assert!(x1 > x0 + 20, "walked forward: {x0} -> {x1}");
    for _ in 0..30 {
        s.step(hold(&[LEFT]));
        assert_eq!(p1(&s).move_id, 0x03);
    }
    assert!(p1_grid(&s).1 + 10 < x1, "walked back");
    for (dirs, id) in [(vec![DOWN], 0x05), (vec![DOWN, RIGHT], 0x06), (vec![DOWN, LEFT], 0x07)] {
        for _ in 0..20 {
            s.step(hold(&dirs));
        }
        assert_eq!((p1(&s).move_id, p1(&s).state), (id, 0x14), "{dirs:?}");
    }
    assert!(unrecovered(&s).is_empty());
    for (dirs, id, way) in [(vec![UP], 0x09, 0i32), (vec![UP, RIGHT], 0x0a, 1), (vec![UP, LEFT], 0x0b, -1)] {
        let mut s = start.clone();
        // Out from the screen's edge, so a jump back has room.
        for _ in 0..40 {
            s.step(hold(&[RIGHT]));
        }
        for _ in 0..10 {
            s.step(idle());
        }
        let (_, x0) = p1_grid(&s);
        s.step(hold(&dirs));
        s.step(hold(&dirs));
        assert_eq!(p1(&s).move_id, id);
        let c0 = p1_centre_y(&s);
        let mut highest = c0;
        for _ in 0..90 {
            s.step(idle());
            highest = highest.min(p1_centre_y(&s));
            if p1(&s).move_id == 0x01 {
                break;
            }
        }
        assert_eq!(p1(&s).move_id, 0x01, "{dirs:?}: landed in his stance");
        let (top, x) = p1_grid(&s);
        assert_eq!(top, ground, "{dirs:?}: back on the ground");
        assert!(c0 - highest >= 60, "{dirs:?}: rose {} pixels", c0 - highest);
        let moved = x as i32 - x0 as i32;
        match way {
            0 => assert_eq!(moved, 0, "straight up"),
            _ => assert!(moved * way > 40, "{dirs:?}: moved {moved}"),
        }
        assert!(unrecovered(&s).is_empty());
    }
    // Holding back as Ken attacks blocks standing; down-back crouching.
    for (guard, id) in [(vec![LEFT], 0x04u8), (vec![DOWN, LEFT], 0x08)] {
        let mut s = start.clone();
        for _ in 0..150 {
            s.step(hold(&[RIGHT]));
        }
        let mut seen = BTreeSet::new();
        let health = p1(&s).health;
        for f in 0..60 {
            s.step(with(|i| {
                guard.iter().for_each(|&d| i.p1.directions[d] = true);
                if guard.contains(&DOWN) {
                    i.p2.directions[DOWN] = true;
                }
                i.p2.buttons[0] = f < 2;
            }));
            seen.insert(p1(&s).move_id);
        }
        assert!(seen.contains(&id), "{guard:?}: blocked with {id:#04x}, saw {seen:02x?}");
        assert_eq!(p1(&s).health, health, "{guard:?}: no damage through the block");
    }
}

#[test]
fn every_normal_comes_out_and_its_frames_match_its_data() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for (name, inputs, after, id, level) in normals() {
        let mut s = start.clone();
        let measured = measure_then(&mut s, &inputs, after, id);
        let expected = match id {
            0x20..=0x26 => {
                let jump = match id {
                    0x20 | 0x23 | 0x26 => 0x09,
                    0x21 | 0x24 => 0x0a,
                    _ => 0x0b,
                };
                data.jump_frames(TABLE, jump, id >= 0x23, level)
            }
            _ => data.move_frames(TABLE, id),
        };
        assert!(measured.iter().any(|&a| a), "{name}: an attack");
        assert_eq!(measured, expected, "{name}: the frames are the move's data");
        assert!(unrecovered(&s).is_empty(), "{name}");
    }
}

#[test]
fn only_his_own_poses_are_drawn() {
    let Some(l) = local_roms() else { return };
    let his = his_codes(&l);
    let start = apart(&l);
    let mut scripts: Vec<(Vec<FrameInputs>, FrameInputs)> =
        normals().into_iter().map(|(_, inputs, after, _, _)| (inputs, after)).collect();
    scripts.push((vec![hold(&[RIGHT]); 30], idle()));
    scripts.push((vec![hold(&[LEFT]); 30], idle()));
    scripts.push((vec![hold(&[DOWN]); 30], idle()));
    scripts.push((vec![hold(&[UP, RIGHT]); 2], idle()));
    for (inputs, after) in scripts {
        let mut s = start.clone();
        for n in 0..120 {
            s.step(inputs.get(n).copied().unwrap_or(after));
            for code in p1_codes(&s) {
                assert!(his.contains(&code), "a tile not his: {code:#06x} in move {:#04x}", p1(&s).move_id);
            }
        }
    }
}

fn drawn(p: &Pens, [x0, y0, x1, y1]: [i32; 4]) -> f64 {
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            if (x as usize) < p.width && (y as usize) < p.height && p.at(x as usize, y as usize) != TRANSPARENT {
                n += 1;
            }
        }
    }
    n as f64 / ((x1 - x0) * (y1 - y0)) as f64
}

fn inside([x0, y0, x1, y1]: [i32; 4], x: usize, y: usize) -> bool {
    (x0..x1).contains(&(x as i32)) && (y0..y1).contains(&(y as i32))
}

fn geom(l: &Local, name: &str) -> PoseGeom {
    let p = l.art.catalogue("bison").unwrap().pose(name).unwrap();
    PoseGeom {
        code: p.grid.code,
        attr: if p.grid.large { 0x40c } else { 0x0c },
        rows: p.grid.rows,
        cols: p.grid.cols,
        anchor: p.anchor,
    }
}

#[test]
fn every_box_matches_the_drawn_pose() {
    let Some(l) = local_roms() else { return };
    let mut failures = Vec::new();
    for (name, boxes) in bison::BOXES {
        let pens = &l
            .art
            .built
            .iter()
            .find(|(f, n, _)| f == "bison" && n == name)
            .unwrap_or_else(|| panic!("{name} drawn"))
            .2;
        // A pose whose top is not his head: a fist raised over it
        // (`crouch-fierce`, `psycho-shot`), his body flat in the air
        // (`fall`, `knee-press-1`) or upside down (`thrown-2`). The head box
        // is the top of him, as for his other poses.
        let least = match name {
            "crouch-fierce" | "psycho-shot" | "fall" | "knee-press-1" | "thrown-2" => 0.25,
            _ => 0.5,
        };
        let head = drawn(pens, boxes.head);
        if head < least {
            failures.push(format!("{name}: head {head:.2}"));
        }
        let (mut body, mut all) = (0, 0);
        for y in 0..pens.height {
            for x in 0..pens.width {
                if pens.at(x, y) == TRANSPARENT || boxes.attack.is_some_and(|a| inside(a, x, y)) {
                    continue;
                }
                all += 1;
                body += usize::from(inside(boxes.body, x, y));
            }
        }
        if (body as f64) < 0.8 * all as f64 {
            failures.push(format!("{name}: the body box holds {body} of {all} drawn pixels"));
        }
        if let Some(a) = boxes.attack {
            let d = drawn(pens, a);
            if d < 0.3 {
                failures.push(format!("{name}: attack {d:.2}"));
            }
        }
        let (hx, hy) = geom(&l, name).half();
        if !(boxes.push[0] <= hx && hx <= boxes.push[2] && boxes.push[1] <= hy && hy <= boxes.push[3]) {
            failures.push(format!("{name}: push box {:?} misses the centre ({hx}, {hy})", boxes.push));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn he_wins_without_the_cape() {
    let Some(l) = local_roms() else { return };
    let mut s = bison_local(&l);
    // Walk in and fierce Ken until the round ends.
    let mut won = false;
    for f in 0..6_000u32 {
        let near = (grid_x(&s, P2_STRUCT) - grid_x(&s, P1_STRUCT)).abs() < 70;
        s.step(with(|i| {
            i.p1.directions[RIGHT] = !near;
            i.p1.buttons[2] = near && f % 30 < 2;
        }));
        if p1(&s).move_id == 0x0c {
            won = true;
            break;
        }
        if s.fight().is_none() {
            break;
        }
    }
    assert!(won, "he won the round");
    let mut names = BTreeSet::new();
    for _ in 0..30 {
        s.step(idle());
        if let Some(n) = pose_at(&l, p1_codes(&s)[0]) {
            names.insert(n);
        }
    }
    assert!(names.contains(bison::WIN_POSE), "{names:?}");
    assert!(!names.contains("win"), "not the cape he threw off: {names:?}");
}

/// P1's grid bottom on screen.
fn p1_bottom(s: &GameSession) -> i32 {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, P1_STRUCT);
    let cell = if u16::from_be_bytes([o[e + 2], o[e + 3]]) & 0x400 != 0 { 32 } else { 16 };
    p1_grid(s).0 as i16 as i32 + (o[e + 0xc] as i32 + 1) * cell
}

#[test]
fn his_hit_reactions_are_his_poses_on_his_own_tables() {
    let Some(l) = local_roms() else { return };
    let his = his_codes(&l);
    let start = bison_local(&l);
    let bank = his_bank(&start);
    let (alive, ko) = bank.roster_reaction_tables(BonusChallenger::Bison.into()).expect("his own reaction tables");
    assert!(in_bank(alive) && in_bank(ko));
    // Every entry's stream is in his slot and starts on one of his poses.
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for (table, count) in [(alive, 13u32), (ko, 11)] {
        for k in 0..count {
            let stream = sf_engine::data_bank::reaction_stream(table, data.w(table + 4 * k), false);
            assert_eq!(stream & !0xffff, TABLE, "entry {k} of {table:#x}");
            let mut a = stream;
            while data.b(a) == 0xff {
                a += 6;
            }
            assert!(pose_at(&l, data.w(a + 2)).is_some(), "entry {k} of {table:#x} starts on {:#06x}", data.w(a + 2));
        }
    }
    // Ken attacks him standing, crouching and in the air: every tile he
    // shows is his, and he is hit.
    let mut reactions = BTreeSet::new();
    for (guard, jump) in [(vec![], false), (vec![DOWN], false), (vec![UP], true), (vec![UP, RIGHT], true)] {
        for button in [0usize, 2, 3, 5] {
            let mut s = start.clone();
            for _ in 0..150 {
                s.step(hold(&[RIGHT]));
            }
            for f in 0..150u32 {
                s.step(with(|i| {
                    if !jump || f < 2 {
                        guard.iter().for_each(|&d| i.p1.directions[d] = true);
                    }
                    let at = if jump { 14 } else { 0 };
                    i.p2.buttons[button] = (at..at + 2).contains(&f);
                    if guard.contains(&DOWN) {
                        i.p2.directions[DOWN] = true;
                    }
                }));
                let r = p1(&s);
                if (0x30..=0x3c).contains(&r.move_id) {
                    reactions.insert(r.move_id);
                }
                for code in p1_codes(&s) {
                    assert!(his.contains(&code), "a tile not his: {code:#06x} in move {:#04x}", r.move_id);
                }
            }
            assert!(unrecovered(&s).is_empty(), "{:05x?}", unrecovered(&s));
            // Back on his feet, on the ground.
            assert_eq!(p1(&s).move_id & 0xf0 != 0x30, true, "recovered: {:#04x}", p1(&s).move_id);
        }
    }
    println!("reactions seen: {reactions:02x?}");
    assert!(reactions.len() >= 3, "standing, crouching and airborne reactions: {reactions:02x?}");
}

#[test]
fn his_dizzy_frame_is_his_dizzy_pose_standing_from_his_stance() {
    let Some(l) = local_roms() else { return };
    let s = session(&l);
    let bank = his_bank(&s);
    let frame = bank.roster_dizzy_frame(BonusChallenger::Bison.into()).expect("his dizzy frame");
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    assert_eq!(pose_at(&l, data.w(frame + 2)).as_deref(), Some("dizzy"));
    // Loaded over his stance, the frame's step stands the pose on the ground.
    let (stance, dizzy) = (geom(&l, "stance"), geom(&l, "dizzy"));
    let top = stance.top_on_ground() + stance.half().1 - dizzy.half().1 + i32::from(data.b(frame + 6) as i8);
    assert_eq!(top, dizzy.top_on_ground());
    // No tournament fighter has one, in either bank.
    for bank in [s.data_bank(), Some(&bank)].into_iter().flatten() {
        assert!(TournamentFighter::ALL.iter().all(|&f| bank.dizzy_frame(f).is_none()));
    }
}

#[test]
fn knocked_out_he_falls_and_lies_on_the_ground_in_his_poses() {
    let Some(l) = local_roms() else { return };
    let his = his_codes(&l);
    let mut s = bison_local(&l);
    for _ in 0..150 {
        s.step(hold(&[RIGHT]));
    }
    let mut knocked_out = false;
    for f in 0..6_000u32 {
        let near = (grid_x(&s, P2_STRUCT) - grid_x(&s, P1_STRUCT)).abs() < 70;
        s.step(with(|i| {
            i.p2.directions[LEFT] = !near;
            i.p2.buttons[2] = near && f % 30 < 2;
        }));
        if s.fight().is_none() {
            break;
        }
        let r = p1(&s);
        for code in p1_codes(&s) {
            assert!(his.contains(&code), "a tile not his: {code:#06x} in move {:#04x}", r.move_id);
        }
        if (0x40..=0x4a).contains(&r.move_id) {
            knocked_out = true;
            for _ in 0..90 {
                s.step(idle());
                for code in p1_codes(&s) {
                    assert!(his.contains(&code), "a tile not his: {code:#06x} knocked out");
                }
            }
            break;
        }
    }
    assert!(knocked_out, "Ken knocked him out");
    let (top, _) = p1_grid(&s);
    let lying = l.art.catalogue("bison").unwrap().pose("lying").unwrap();
    assert_eq!(pose_at(&l, p1_codes(&s)[0]).as_deref(), Some("lying"));
    let expected = geom(&l, "lying").top_on_ground();
    assert_eq!(top as i16 as i32, expected, "lying on the ground (grid {} rows)", lying.grid.rows);
    let _ = p1_bottom(&s);
    assert!(unrecovered(&s).is_empty(), "{:05x?}", unrecovered(&s));
}

#[test]
fn under_definitive_overhaul_in_his_default_style_he_fights_in_his_own_poses() {
    let Some(l) = local_roms() else { return };
    let his = his_codes(&l);
    let s = definitive(&l);
    let mut s = local_at_loop(s, 240);
    assert_eq!(rl(&s, P1_STRUCT + 0x12), TABLE);
    let style = s.fight_machine().unwrap().era_fighters()[0].style;
    println!("his style: {style:?}");
    // Walk, crouch, jump and press every button while Ken attacks.
    for f in 0..1_200u32 {
        s.step(with(|i| {
            match (f / 60) % 5 {
                0 => i.p1.directions[RIGHT] = true,
                1 => i.p1.directions[DOWN] = true,
                2 => i.p1.directions[UP] = f % 60 < 2,
                3 => i.p1.directions[LEFT] = true,
                _ => {}
            }
            i.p1.buttons[(f / 13 % 6) as usize] = f % 13 == 0;
            i.p2.buttons[(f / 40 % 6) as usize] = f % 40 < 2;
            i.p2.directions[LEFT] = f % 120 < 30;
        }));
        if s.fight().is_none() {
            break;
        }
        for code in p1_codes(&s) {
            assert!(his.contains(&code), "frame {f}: a tile not his: {code:#06x} in move {:#04x}", p1(&s).move_id);
        }
        assert!(unrecovered(&s).is_empty(), "frame {f}: {:05x?}", unrecovered(&s));
    }
}

/// The palette RAM row his sprites draw in, as the fight shows it.
fn live_row(s: &GameSession, row: usize) -> Vec<u16> {
    let p = &s.fight_machine().unwrap().state.paletteram;
    (0..16).map(|pen| u16::from_be_bytes([p[0x400 + row * 32 + pen * 2], p[0x400 + row * 32 + pen * 2 + 1]])).collect()
}

#[test]
fn the_fight_draws_him_in_his_own_pens() {
    let Some(l) = local_roms() else { return };
    let words = bison::palette_words();
    // His records name Sagat's row, as the ROM's stance header names it.
    assert_eq!(bison::rom_palette_row(&l.a.maincpu, TournamentFighter::Sagat), u16::from(bison::RECORD_ROW));
    // Against Ken the fight borrows row 14 for him.
    let rows = bonus_palette::bonus_rows(BonusChallenger::Bison.into(), TournamentFighter::Ken.into()).unwrap();
    let row = usize::from(rows.sides[0].unwrap());
    assert_eq!(row, 14);
    // Every tile he shows names that row.
    let mut s = bison_local(&l);
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(&s, P1_STRUCT);
    assert_eq!(usize::from(u16::from_be_bytes([o[e + 2], o[e + 3]]) & 0xf), row);
    let sagat_row = live_row(&s, usize::from(bison::RECORD_ROW));
    assert_ne!(sagat_row[..15], words[..], "Sagat's row keeps Sagat's pens");
    for f in 0..300u32 {
        s.step(with(|i| {
            i.p1.directions[RIGHT] = f < 100;
            i.p2.buttons[(f / 40 % 6) as usize] = f % 40 < 2;
        }));
        let live = live_row(&s, row);
        assert_eq!(live[..15], words[..], "frame {f}: his pens in palette RAM row {row}");
    }
}

/// Whether the pose has a ground shadow painted under his feet: its lowest
/// drawn row runs on for more than 30 pixels (a foot's sole is under 25).
fn painted_shadow(l: &Local, name: &str) -> bool {
    let p = &l.art.built.iter().find(|(f, n, _)| f == "bison" && n == name).unwrap().2;
    let Some(y) = (0..p.height).rev().find(|&y| (0..p.width).any(|x| p.at(x, y) != TRANSPARENT)) else { return false };
    let (mut best, mut run) = (0, 0);
    for x in 0..p.width {
        run = if p.at(x, y) != TRANSPARENT { run + 1 } else { 0 };
        best = best.max(run);
    }
    best > 30
}

/// Each frame he stands, crouches or lies on the ground: the pose he shows
/// and how far its grid sits from where its anchor puts his feet on the
/// ground line (positive: sunk below it). A pose with a painted ground
/// shadow off the ground counts too: the shadow would hang under him.
fn ground_errors(l: &Local, s: &GameSession, out: &mut std::collections::BTreeMap<String, BTreeSet<i32>>) {
    let r = p1(s);
    if let Some(name) = pose_at(l, p1_codes(s)[0]) {
        let err = p1_grid(s).0 as i16 as i32 - geom(l, &name).top_on_ground();
        if err < 0 && painted_shadow(l, &name) {
            out.entry(format!("{name} with its painted shadow (move {:#04x})", r.move_id)).or_default().insert(err);
        }
    }
    let airborne = matches!(r.move_id, 0x09..=0x0b | 0x20..=0x26) || r.state & 0x03 != 0;
    if airborne {
        return;
    }
    let Some(name) = pose_at(l, p1_codes(s)[0]) else { return };
    if matches!(name.as_str(), "air-hit" | "fall" | "jump-up" | "jump-tuck") {
        return;
    }
    let top = p1_grid(s).0 as i16 as i32;
    let err = top - geom(l, &name).top_on_ground();
    if err != 0 {
        out.entry(format!("{name} (move {:#04x})", r.move_id)).or_default().insert(err);
    }
}

#[test]
fn every_grounded_pose_stands_on_the_ground_line_and_painted_shadows_stay_on_it() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let mut errors = std::collections::BTreeMap::new();
    let mut scripts: Vec<(Vec<FrameInputs>, FrameInputs)> =
        normals().into_iter().map(|(_, inputs, after, _, _)| (inputs, after)).collect();
    scripts.push((vec![hold(&[RIGHT]); 40], idle()));
    scripts.push((vec![hold(&[LEFT]); 40], idle()));
    scripts.push((vec![hold(&[DOWN]); 30], idle()));
    for (inputs, after) in scripts {
        let mut s = start.clone();
        for n in 0..120 {
            s.step(inputs.get(n).copied().unwrap_or(after));
            ground_errors(&l, &s, &mut errors);
        }
    }
    // Ken's hits on him standing, crouching and in the air, and a knockout.
    let close = {
        let mut s = bison_local(&l);
        for _ in 0..150 {
            s.step(hold(&[RIGHT]));
        }
        s
    };
    // Blocking too, standing and crouching: the block pushes him back.
    for (guard, jump) in [(vec![], false), (vec![DOWN], false), (vec![UP], true), (vec![LEFT], false), (vec![DOWN, LEFT], false)] {
        for button in [0usize, 2, 3, 5] {
            let mut s = close.clone();
            for f in 0..150u32 {
                s.step(with(|i| {
                    if !jump || f < 2 {
                        guard.iter().for_each(|&d| i.p1.directions[d] = true);
                    }
                    let at = if jump { 14 } else { 0 };
                    i.p2.buttons[button] = (at..at + 2).contains(&f);
                    if guard.contains(&DOWN) {
                        i.p2.directions[DOWN] = true;
                    }
                }));
                ground_errors(&l, &s, &mut errors);
            }
        }
    }
    // Ken jumping in on him standing and crouch-blocking: the jump-in
    // knocks him back through the air (0x35 tucks in Sagat's table).
    for guard in [vec![], vec![DOWN, LEFT]] {
        for button in [2usize, 5] {
            let mut s = close.clone();
            for _ in 0..40 {
                s.step(with(|i| i.p2.directions[RIGHT] = true));
            }
            for f in 0..150u32 {
                s.step(with(|i| {
                    guard.iter().for_each(|&d| i.p1.directions[d] = true);
                    if f < 2 {
                        i.p2.directions[UP] = true;
                        i.p2.directions[LEFT] = true;
                    }
                    i.p2.buttons[button] = (16..18).contains(&f);
                }));
                ground_errors(&l, &s, &mut errors);
            }
        }
    }
    let mut s = close.clone();
    for f in 0..3_000u32 {
        let near = (grid_x(&s, P2_STRUCT) - grid_x(&s, P1_STRUCT)).abs() < 70;
        s.step(with(|i| {
            i.p2.directions[LEFT] = !near;
            i.p2.buttons[2] = near && f % 30 < 2;
        }));
        if s.fight().is_none() {
            break;
        }
        ground_errors(&l, &s, &mut errors);
        if (0x40..=0x4a).contains(&p1(&s).move_id) {
            for _ in 0..90 {
                s.step(idle());
                ground_errors(&l, &s, &mut errors);
            }
            break;
        }
    }
    assert!(errors.is_empty(), "poses off the ground line (pixels, + = sunk): {errors:#?}");
}


#[test]
fn an_early_jump_attack_under_definitive_overhaul_arcs_through_the_air() {
    let Some(l) = local_roms() else { return };
    let s = definitive(&l);
    let mut start = local_at_loop(s, 240);
    for _ in 0..40 {
        start.step(hold(&[RIGHT]));
    }
    for _ in 0..10 {
        start.step(idle());
    }
    let ground = p1_centre_y(&start);
    // Pressed from the take-off on (any time jump attacks): the attack
    // comes out once he has left the ground and carries him up and down,
    // never sliding along the ground.
    for press_at in [2usize, 4, 6, 8] {
        for button in [2usize, 5] {
            let mut s = start.clone();
            let mut highest = ground;
            let mut attack_frames = 0;
            for n in 0..90 {
                let mut i = if n < 2 { hold(&[UP, RIGHT]) } else { idle() };
                i.p1.buttons[button] = n == press_at || n == press_at + 1;
                s.step(i);
                let r = p1(&s);
                if (0x20..=0x26).contains(&r.move_id) {
                    attack_frames += 1;
                    let c = p1_centre_y(&s);
                    highest = highest.min(c);
                    // His landing squat stands on the ground line; in the
                    // air he is above it.
                    let name = pose_at(&l, p1_codes(&s)[0]).unwrap_or_default();
                    if name == "crouch" || name == "stance" {
                        assert_eq!(p1_grid(&s).0 as i16 as i32, geom(&l, &name).top_on_ground(), "pressed {press_at}: landing");
                    } else {
                        assert!(c < ground, "pressed {press_at}: {name} on or below the ground at {c}");
                    }
                }
                if n > 10 && r.move_id == 0x01 {
                    break;
                }
            }
            assert!(attack_frames > 0, "pressed {press_at}, button {button}: an attack");
            assert!(ground - highest >= 60, "pressed {press_at}, button {button}: rose only {}", ground - highest);
            assert_eq!(p1(&s).move_id, 0x01, "pressed {press_at}: landed in his stance");
            assert_eq!(p1_grid(&s).0 as i16 as i32, geom(&l, "stance").top_on_ground(), "pressed {press_at}: back on the ground");
        }
    }
}



/// P1's move and the first code of the grid he shows, in a fight screen.
fn fight_p1(f: &sf_engine::front::fight::Fight) -> (u8, u16, i32) {
    let m = f.machine();
    let w = m.work_ram();
    let a = (P1_STRUCT + 0x10 - 0xff8000) as usize;
    let e = u16::from_be_bytes([w[a], w[a + 1]]) as usize;
    let o = &m.state.objectram;
    let x = u16::from_be_bytes([o[e + 6], o[e + 7]]) as i16 as i32;
    (o[e + 0xa], u16::from_be_bytes([o[e], o[e + 1]]), x)
}

#[test]
fn under_definitive_overhaul_his_intro_throws_the_cape_up_and_away() {
    let Some(l) = local_roms() else { return };
    let s = definitive(&l);
    let s = to_fight_screen(s);
    let assets = s.fight_assets().unwrap();
    let stance = geom(&l, "stance").code;
    let mut preview = s.fight().unwrap().clone();
    let mut stock = preview.clone();
    stock.set_stock_move_effects(true);
    assert!(preview.move_effects_on() && !stock.move_effects_on());
    let idle = sf_engine::front::PlayerInputs::default();
    // Where the effect's pixels differ from the stock frame, frame by frame
    // from the one his stance replaces the throw on.
    let mut thrown: Option<usize> = None;
    let mut spans = Vec::new();
    let mut his_x = 0;
    for n in 0..900 {
        let with = preview.step(assets, idle, idle, false);
        let without = stock.step(assets, idle, idle, false);
        assert_eq!(preview.state_checksum(), stock.state_checksum(), "the cape changes nothing in the game");
        let (move_id, code, x) = fight_p1(&preview);
        let diff: Vec<(usize, usize)> = with.frame.argb.iter().zip(&without.frame.argb).enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, _)| (i % sf_video::render::WIDTH, i / sf_video::render::WIDTH))
            .collect();
        if thrown.is_none() {
            if move_id == 0 && code == stance && x != 0 {
                thrown = Some(n);
                his_x = x;
            } else {
                assert!(diff.is_empty(), "frame {n}: effect pixels before the cape leaves his hand");
                continue;
            }
        }
        if diff.is_empty() {
            break;
        }
        let (xs, ys): (Vec<usize>, Vec<usize>) = diff.into_iter().unzip();
        spans.push((*xs.iter().min().unwrap() as i32, *ys.iter().min().unwrap() as i32, *ys.iter().max().unwrap() as i32, xs.len()));
    }
    assert!(thrown.is_some(), "his intro reaches his stance");
    // It fades out quickly once thrown: visible for a third of a second at
    // most, thinning as it goes.
    assert!((12..=24).contains(&spans.len()), "the cape shows for {} frames", spans.len());
    let (_, _, _, folded) = spans[10];
    let (_, _, _, late) = spans[16];
    assert!(late * 2 < folded, "fades: {folded} pixels, then {late}");
    let (_, _, bottom0, _) = spans[0];
    // Folded (from frame 10) it rises and drifts back.
    let (x0, top0, _, _) = spans[10];
    let (x1, top1, _, _) = spans[18];
    println!("cape: thrown at {his_x}, spans {spans:?}");
    // It starts at his raised hand, above his waist, and rises behind him
    // (he faces right).
    assert!(bottom0 < sf_video::render::HEIGHT as i32 - 60, "starts above his waist: {:?}", spans[0]);
    assert!(top1 < top0 - 20, "rises: {top0} then {top1}");
    assert!(x1 < x0, "drifts back: {x0} then {x1}");
}


/// Hold `dirs` for `frames` frames: a charge.
fn charge(s: &mut GameSession, dirs: &[usize], frames: u32) {
    for _ in 0..frames {
        s.step(hold(dirs));
    }
}

/// The gap between the two fighters' grid centres on screen.
fn gap(s: &GameSession) -> i32 {
    centre_x(s, P2_STRUCT) - centre_x(s, P1_STRUCT)
}

/// From `start`, charge `held` for 64 frames, then press `dirs` and
/// `button`: special `id` comes out and plays its move's data, less the
/// active frames a hit on Ken ends early. Returns how much nearer Ken it
/// took him, or `None` when it hit him.
fn charged_special(start: &GameSession, data: &Data, held: &[usize], dirs: &[usize], b: usize, id: u8) -> Option<i32> {
    let what = format!("{held:?} then {dirs:?} button {b}");
    let mut s = start.clone();
    charge(&mut s, held, 64);
    let gap0 = gap(&s);
    let ken = s.fight().unwrap().fight_read().fighters[1].health;
    let measured = measure_then(&mut s, &[press(dirs, b), press(dirs, b)], idle(), id);
    assert!(measured.iter().any(|&a| a), "{what}: an attack");
    let expected = data.special_frames(id, b);
    assert_eq!(measured.len(), expected.len(), "{what}: the move's length");
    for (f, (&m, &e)) in measured.iter().zip(&expected).enumerate() {
        assert!(!m || e, "{what}: frame {f} is active, the data's is not");
    }
    assert!(unrecovered(&s).is_empty(), "{what}");
    if measured == expected {
        return Some(gap0 - gap(&s));
    }
    assert!(s.fight().unwrap().fight_read().fighters[1].health < ken, "{what}: a hit cut it short");
    None
}

/// From `start`, charge `held` for `frames`, wait `wait`, then press
/// `dirs` and `b`: it is not special `id`.
fn no_special(start: &GameSession, held: &[usize], frames: u32, wait: u32, dirs: &[usize], b: usize, id: u8) {
    let mut s = start.clone();
    charge(&mut s, held, frames);
    for _ in 0..wait {
        s.step(idle());
    }
    for f in 0..30 {
        s.step(if f < 2 { press(dirs, b) } else { idle() });
        assert_ne!(p1(&s).move_id, id, "charged {held:?} {frames}, waited {wait}, then {dirs:?} button {b}");
    }
}

#[test]
fn back_charged_then_forward_and_a_punch_is_his_psycho_crusher() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    // Back or down-back charges, and any punch fires it.
    for (held, b) in [(vec![LEFT], 0), (vec![DOWN, LEFT], 1), (vec![LEFT], 2)] {
        if let Some(closed) = charged_special(&start, &data, &held, &[RIGHT], b, 0x1a) {
            assert!(closed > 80, "{held:?} button {b}: he flies at Ken, {closed} nearer");
        }
    }
    // Charged too briefly, or let go of too long before, it is no Crusher.
    no_special(&start, &[LEFT], 40, 0, &[RIGHT], 0, 0x1a);
    no_special(&start, &[LEFT], 64, 20, &[RIGHT], 0, 0x1a);
}

#[test]
fn back_charged_then_forward_and_a_kick_is_his_double_knee_press() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for (held, b) in [(vec![LEFT], 3), (vec![DOWN, LEFT], 4), (vec![LEFT], 5)] {
        charged_special(&start, &data, &held, &[RIGHT], b, 0x1b);
    }
    // Two knees, two chances: from push contact the first knee lands; from
    // Super Turbo's 190 pixels a light one lands only the second, as there.
    // One lands, as Lee's Double Kick: a 1987 hit reaction leaves the
    // opponent untouchable.
    let first = data.move_frames(TABLE, 0x1b).iter().position(|&a| a).unwrap();
    for (walk, knee, b) in [(80, 1, 5), (0, 2, 3)] {
        let mut s = bison_local(&l);
        for f in 0..120 {
            if (walk > 0 && f >= walk) || (walk == 0 && gap(&s) <= 190) {
                break;
            }
            s.step(hold(&[RIGHT]));
        }
        charge(&mut s, &[DOWN, LEFT], 64);
        let health = s.fight().unwrap().fight_read().fighters[1].health;
        let mut hit_at = None;
        for f in 0..60usize {
            s.step(if f < 2 { press(&[RIGHT], b) } else { idle() });
            if hit_at.is_none() && s.fight().unwrap().fight_read().fighters[1].health < health {
                hit_at = Some(f);
            }
        }
        let f = hit_at.unwrap_or_else(|| panic!("knee {knee}: a hit"));
        let landed = if f < first + usize::from(data_knee_first_frames(&data)) { 1 } else { 2 };
        assert_eq!(landed, knee, "the hit on frame {f}");
    }
    no_special(&start, &[LEFT], 40, 0, &[RIGHT], 3, 0x1b);
    // A punch on the same charge is the Crusher, not the Knee Press.
    no_special(&start, &[LEFT], 64, 0, &[RIGHT], 0, 0x1b);
}


#[test]
fn down_charged_then_up_and_a_kick_is_his_head_press() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for (held, dirs, b) in [(vec![DOWN], vec![UP], 3), (vec![DOWN, LEFT], vec![UP, RIGHT], 4), (vec![DOWN], vec![UP, LEFT], 5)] {
        if let Some(closed) = charged_special(&start, &data, &held, &dirs, b, 0x19) {
            assert!(closed > 60, "{held:?} then {dirs:?}: he leaps at Ken, {closed} nearer");
        }
    }
    // A short charge, or up with no button, jumps.
    no_special(&start, &[DOWN], 40, 0, &[UP], 3, 0x19);
    let mut s = start.clone();
    charge(&mut s, &[DOWN], 64);
    s.step(hold(&[UP]));
    s.step(hold(&[UP]));
    assert_eq!(p1(&s).move_id, 0x09, "a plain jump");
}

#[test]
fn down_charged_then_up_and_a_punch_is_his_devil_reverse() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    for (held, dirs, b) in [(vec![DOWN], vec![UP], 0), (vec![DOWN, LEFT], vec![UP, RIGHT], 1), (vec![DOWN], vec![UP, LEFT], 2)] {
        charged_special(&start, &data, &held, &dirs, b, 0x1f);
    }
    no_special(&start, &[DOWN], 40, 0, &[UP], 0, 0x1f);
    // A kick on the same charge is the Head Press.
    no_special(&start, &[DOWN], 64, 0, &[UP], 3, 0x1f);
}

#[test]
fn a_punch_in_his_head_press_bounce_follows_with_the_skull_diver() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    let diver = bank
        .command_normal_header(sf_engine::data_bank::command_normals::CommandNormal::BisonSkullDiver)
        .expect("his Skull Diver");
    let press_frames = data.move_frames(TABLE, 0x19).len();
    // A punch on each frame of the Head Press: only the bounce follows up.
    let mut followed = Vec::new();
    for at in 2..press_frames {
        let mut s = start.clone();
        charge(&mut s, &[DOWN], 64);
        s.step(press(&[UP], 3));
        s.step(press(&[UP], 3));
        for _ in 2..at {
            s.step(idle());
        }
        s.step(press(&[], 0));
        s.step(press(&[], 0));
        let codes = p1_codes(&s);
        let r = p1(&s);
        let diving = r.move_id == 0x19
            && (0..30).any(|_| {
                s.step(idle());
                pose_at(&l, p1_codes(&s)[0]).as_deref() == Some("skull-diver")
            });
        let _ = codes;
        if diving {
            followed.push(at);
            assert!(unrecovered(&s).is_empty());
            for _ in 0..90 {
                s.step(idle());
            }
            assert_eq!(p1(&s).move_id, 0x01, "back in his stance");
            let (top, _) = p1_grid(&s);
            assert_eq!(top as i16 as i32, geom(&l, "stance").top_on_ground(), "on the ground");
        }
    }
    assert!(!followed.is_empty(), "a punch in the bounce follows up");
    assert!(followed.len() <= 20, "only in the bounce: {followed:?}");
    assert!(followed.windows(2).all(|w| w[1] == w[0] + 1), "one window: {followed:?}");
    let stomp_end = data.move_frames(TABLE, 0x19).iter().rposition(|&a| a).unwrap();
    assert!(*followed.first().unwrap() > stomp_end, "not before the stomp ends: {followed:?}");
    assert!(!data.header_frames(diver).is_empty());
}

#[test]
fn forward_and_heavy_punch_is_his_psycho_axe() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    let axe = bank
        .command_normal_header(sf_engine::data_bank::command_normals::CommandNormal::BisonPsychoAxe)
        .expect("his Psycho Axe");
    let mut s = start.clone();
    let measured = measure_then(&mut s, &[press(&[RIGHT], 2), press(&[RIGHT], 2)], idle(), 0x10);
    assert_eq!(measured, data.header_frames(axe), "forward + HP is the Axe");
    assert!(unrecovered(&s).is_empty());
    // Standing, it stays his fierce punch.
    let mut s = start.clone();
    let measured = measure_then(&mut s, &[press(&[], 2), press(&[], 2)], idle(), 0x10);
    assert_eq!(measured, data.move_frames(TABLE, 0x10), "HP is his fierce punch");
    assert_ne!(data.header_frames(axe), data.move_frames(TABLE, 0x10));
    // The shared bank has none.
    if let Some(b) = start.data_bank() {
        assert!(b.command_normal_header(sf_engine::data_bank::command_normals::CommandNormal::BisonPsychoAxe).is_none());
    }
}

/// The frames of the Knee Press before its second knee: its start and the
/// first knee (the stream's first frame record).
fn data_knee_first_frames(data: &Data) -> u8 {
    let h = sf_engine::data_bank::move_header(|a| data.l(a), TABLE, 0x1b).unwrap();
    let mut a = data.l(h + 0x2c);
    while data.b(a) == 0xff {
        a += 6;
    }
    data.b(a) + 1
}



/// His moves keep Super Turbo's frames, as the MAME audit measured them
/// (`docs/research/bison-super-turbo-bonus-audit.md`): the first active
/// frame, the first frame after the active ones, and the move's length,
/// counted from the move's first frame (the audit's tick 0, its state
/// entry). Super Turbo has no Psycho Axe, so it keeps SFV's frames (18
/// startup, 3 active, 25 recovery on a whiff); the Head Press and Skull
/// Diver keep the hit path's frames without the hit freeze.
#[test]
fn his_moves_keep_super_turbo_frame_data() {
    use sf_engine::data_bank::command_normals::CommandNormal as C;
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data { rom: &l.a.maincpu, bank: &bank };
    let normal = |n: C| data.header_frames(bank.command_normal_header(n).expect("his header"));
    let table = |id: u8| data.move_frames(TABLE, id);
    let cases = [
        ("jab", table(0x0d), (4, 8, 12)),
        ("strong", table(0x0f), (7, 11, 19)),
        ("fierce", table(0x10), (9, 15, 34)),
        ("short", table(0x14), (5, 9, 12)),
        ("forward", table(0x15), (7, 12, 21)),
        ("roundhouse", table(0x16), (7, 13, 31)),
        ("crouching jab", table(0x11), (4, 8, 12)),
        ("crouching strong", table(0x12), (5, 9, 17)),
        ("crouching fierce", table(0x13), (9, 15, 34)),
        ("crouching short", table(0x17), (5, 9, 14)),
        ("slide", table(0x18), (7, 36, 53)),
        ("Psycho Axe", normal(C::BisonPsychoAxe), (17, 20, 45)),
        ("light Psycho Crusher", normal(C::BisonLightCrusher), (18, 58, 66)),
        ("medium Psycho Crusher", normal(C::BisonMediumCrusher), (15, 59, 67)),
        ("heavy Psycho Crusher", table(0x1a), (11, 55, 63)),
        ("light Double Knee Press", normal(C::BisonLightKneePress), (5, 26, 37)),
        ("medium Double Knee Press", normal(C::BisonMediumKneePress), (5, 26, 37)),
        ("heavy Double Knee Press", table(0x1b), (5, 26, 37)),
        ("Head Press", table(0x19), (30, 38, 81)),
        ("Skull Diver", normal(C::BisonSkullDiver), (6, 18, 28)),
        ("Devil Reverse", table(0x1f), (53, 65, 81)),
    ];
    let mut wrong = Vec::new();
    for (name, frames, want) in cases {
        let first = frames.iter().position(|&a| a).unwrap_or(0);
        let after = frames.iter().rposition(|&a| a).map_or(0, |i| i + 1);
        let got = (first, after, frames.len());
        if got != want {
            wrong.push(format!("{name}: {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// P1's grid shape and first entry: rows, columns, attribute word, top.
fn p1_shape(s: &GameSession) -> (u8, u8, u16, i32) {
    let o = &s.fight_machine().unwrap().state.objectram;
    let e = entity(s, P1_STRUCT);
    (o[e + 0xc], o[e + 0xd], u16::from_be_bytes([o[e + 2], o[e + 3]]), u16::from_be_bytes([o[e + 4], o[e + 5]]) as i16 as i32)
}

/// The torpedo spins: four frames as drawn, four upside down (the sprite
/// hardware's vertical flip, `0x200`), and so on, the flipped grid raised
/// so the drawing stays where it flies.
#[test]
fn his_psycho_crusher_torpedo_spins() {
    let Some(l) = local_roms() else { return };
    let torpedo = geom(&l, "crusher-torpedo");
    for b in 0..3 {
        let mut s = apart(&l);
        charge(&mut s, &[LEFT], 64);
        let mut phases: Vec<(bool, i32)> = Vec::new();
        for f in 0..80 {
            s.step(if f < 2 { press(&[RIGHT], b) } else { idle() });
            let (rows, cols, attr, top) = p1_shape(&s);
            if p1(&s).move_id == 0x1a && (rows, cols) == (torpedo.rows, torpedo.cols) {
                phases.push((attr & 0x200 != 0, top));
            }
        }
        assert!(phases.len() >= 40, "button {b}: the flight shows, {} frames", phases.len());
        let flips: Vec<bool> = phases.iter().map(|&(f, _)| f).collect();
        for (i, &flipped) in flips.iter().enumerate() {
            assert_eq!(flipped, (i / 4) % 2 == 1, "button {b}: frame {i} of the flight, {flips:?}");
        }
        let upright = phases.iter().find(|p| !p.0).unwrap().1;
        for &(flipped, top) in &phases {
            assert_eq!(top, if flipped { upright - 18 } else { upright }, "button {b}: the drawing stays level");
        }
    }
}

/// A Crusher lands once, as Super Turbo's does: Ken is not hit again as the
/// spin turns the torpedo over.
#[test]
fn his_psycho_crusher_lands_once() {
    let Some(l) = local_roms() else { return };
    for b in 0..3 {
        let mut s = bison_local(&l);
        for _ in 0..40 {
            s.step(hold(&[RIGHT]));
        }
        charge(&mut s, &[LEFT], 64);
        let mut health = s.fight().unwrap().fight_read().fighters[1].health;
        let mut hits = 0;
        for f in 0..90 {
            s.step(if f < 2 { press(&[RIGHT], b) } else { idle() });
            let now = s.fight().unwrap().fight_read().fighters[1].health;
            if now < health {
                hits += 1;
            }
            health = now;
        }
        assert_eq!(hits, 1, "button {b}");
    }
}

/// Under the Definitive Overhaul his Crusher burns in its light-blue flame
/// (the approved flame frames, recoloured) while the torpedo flies, and his
/// sprite flashes pale inside it. Nothing of it touches the game.
#[test]
fn under_definitive_overhaul_his_crusher_burns_and_flashes() {
    let Some(l) = local_roms() else { return };
    let s = definitive(&l);
    let s = to_fight_screen(s);
    let assets = s.fight_assets().unwrap();
    let torpedo = geom(&l, "crusher-torpedo");
    let mut preview = s.fight().unwrap().clone();
    let mut stock = preview.clone();
    stock.set_stock_move_effects(true);
    let idle = sf_engine::front::PlayerInputs::default();
    let pad = |dir: usize, button: Option<usize>| {
        let mut p = sf_engine::front::PlayerInputs::default();
        p.directions[dir] = true;
        if let Some(b) = button {
            p.buttons[b] = true;
        }
        p
    };
    const FLAME: [u32; 7] = [0xff1a5c94, 0xff2b86d4, 0xff3aa2ec, 0xff74c4f1, 0xffaae0ff, 0xffcbe8f4, 0xffe4f6ff];
    let mut flight = Vec::new();
    // Once he has stood in his stance for 30 frames (the round is on), a
    // charge and a heavy Crusher.
    let (mut standing, mut fired) = (0, None);
    for n in 0..1200 {
        let p1 = match fired.map(|at| n - at) {
            None => idle,
            Some(0..64) => pad(LEFT, None),
            Some(64..66) => pad(RIGHT, Some(2)),
            Some(_) => idle,
        };
        if fired.is_some_and(|at| n > at + 180) {
            break;
        }
        let with = preview.step(assets, p1, idle, false);
        let without = stock.step(assets, p1, idle, false);
        assert_eq!(preview.state_checksum(), stock.state_checksum(), "frame {n}: the flame changes nothing in the game");
        let m = preview.machine();
        let w = m.work_ram();
        let at = (P1_STRUCT + 0x10 - 0xff8000) as usize;
        let e = u16::from_be_bytes([w[at], w[at + 1]]) as usize;
        let o = &m.state.objectram;
        let flying = o[e + 0xa] == 0x1a && (o[e + 0xc], o[e + 0xd]) == (torpedo.rows, torpedo.cols);
        let diff: Vec<u32> = with.frame.argb.iter().zip(&without.frame.argb).filter(|(x, y)| x != y).map(|(x, _)| *x).collect();
        if fired.is_none() {
            standing = if o[e + 0xa] == 0x01 { standing + 1 } else { 0 };
            if standing == 30 {
                fired = Some(n + 1);
            }
            continue;
        }
        if flying {
            let flame = diff.iter().filter(|c| FLAME.contains(c)).count();
            flight.push((diff.len(), flame));
        } else {
            // Other effects (a hit's spark) may show; the flame does not.
            let flame = diff.iter().filter(|c| FLAME.contains(c)).count();
            assert_eq!(flame, 0, "frame {n}: flame outside the flight");
        }
    }
    assert!(flight.len() >= 40, "the flight shows: {} frames", flight.len());
    for (i, &(_, flame)) in flight.iter().enumerate() {
        assert!(flame > 400, "flight frame {i}: the flame burns, {flame} pixels");
    }
    // Two frames in four flash: more of the frame differs, his tinted body.
    let (flash, plain): (Vec<_>, Vec<_>) = flight.iter().enumerate().partition(|(i, _)| i % 4 < 2);
    let mean = |v: &[(usize, &(usize, usize))]| v.iter().map(|(_, d)| d.0 - d.1).sum::<usize>() / v.len();
    assert!(mean(&flash) > mean(&plain) + 500, "he flashes: {} tinted pixels, then {}", mean(&flash), mean(&plain));
}

// ---- BC4b (#345): his SF1+ extras ---------------------------------------------

use sf_engine::data_bank::bison::extras;
use sf_engine::data_bank::command_normals::CommandNormal;

/// The four motions, for him facing right (as he starts).
const QCF: [&[usize]; 3] = [&[DOWN], &[DOWN, RIGHT], &[RIGHT]];
const QCB: [&[usize]; 3] = [&[DOWN], &[DOWN, LEFT], &[LEFT]];
const DP: [&[usize]; 3] = [&[RIGHT], &[DOWN], &[DOWN, RIGHT]];
const RDP: [&[usize]; 3] = [&[LEFT], &[DOWN], &[DOWN, LEFT]];
const PPP: [usize; 3] = [0, 1, 2];
const KKK: [usize; 3] = [3, 4, 5];

/// `dirs` held with every button of `buttons`.
fn press_all(dirs: &[usize], buttons: &[usize]) -> FrameInputs {
    with(|i| {
        dirs.iter().for_each(|&d| i.p1.directions[d] = true);
        buttons.iter().for_each(|&b| i.p1.buttons[b] = true);
    })
}

/// A motion's three directions, then its last with `buttons` for two frames.
fn motion(dirs: [&[usize]; 3], buttons: &[usize]) -> Vec<FrameInputs> {
    vec![
        hold(dirs[0]),
        hold(dirs[1]),
        press_all(dirs[2], buttons),
        press_all(dirs[2], buttons),
    ]
}

/// The header his extra `id` starts from on button `b` (0 to 5), or on
/// three punches or three kicks (`all`).
fn extra_header(bank: &DataBank, id: u8, b: usize, all: bool) -> u32 {
    use CommandNormal as C;
    let area = match (id, b % 3, all) {
        (extras::SHOT, 0, false) => Some(C::BisonLightPsychoShot),
        (extras::SHOT, 1, false) => Some(C::BisonMediumPsychoShot),
        (extras::BLAST, 0, false) => Some(C::BisonLightPsychoBlast),
        (extras::BLAST, 1, false) => Some(C::BisonMediumPsychoBlast),
        (extras::INFERNO, 0, false) => Some(C::BisonLightPsychoInferno),
        (extras::INFERNO, 1, false) => Some(C::BisonMediumPsychoInferno),
        (extras::WARP_FORWARD, _, true) if b >= 3 => Some(C::BisonKickWarpForward),
        (extras::WARP_BACK, _, true) if b >= 3 => Some(C::BisonKickWarpBack),
        _ => None,
    };
    match area {
        Some(n) => bank.command_normal_header(n).expect("his header"),
        None => sf_engine::data_bank::move_header(|a| bank_l(bank, a), TABLE, id)
            .expect("his table's header"),
    }
}

fn bank_l(bank: &DataBank, a: u32) -> u32 {
    u32::from_be_bytes(std::array::from_fn(|i| bank.rb(a + i as u32)))
}

/// Every extra: its name, motion, buttons, move id, the button its header
/// goes by, and whether it takes three buttons.
fn extras_cases() -> Vec<(String, [&'static [usize]; 3], Vec<usize>, u8, usize, bool)> {
    let mut out = Vec::new();
    for b in 0..3 {
        out.push((
            format!("Psycho Shot {b}"),
            QCF,
            vec![b],
            extras::SHOT,
            b,
            false,
        ));
        out.push((
            format!("Psycho Blast {}", b + 3),
            QCF,
            vec![b + 3],
            extras::BLAST,
            b + 3,
            false,
        ));
        out.push((
            format!("Psycho Inferno {b}"),
            QCB,
            vec![b],
            extras::INFERNO,
            b,
            false,
        ));
    }
    out.push((
        "623 + PPP warp".into(),
        DP,
        PPP.to_vec(),
        extras::WARP_FORWARD,
        2,
        true,
    ));
    out.push((
        "623 + KKK warp".into(),
        DP,
        KKK.to_vec(),
        extras::WARP_FORWARD,
        5,
        true,
    ));
    out.push((
        "421 + PPP warp".into(),
        RDP,
        PPP.to_vec(),
        extras::WARP_BACK,
        2,
        true,
    ));
    out.push((
        "421 + KKK warp".into(),
        RDP,
        KKK.to_vec(),
        extras::WARP_BACK,
        5,
        true,
    ));
    out
}

/// P1's live effects: slot, tile, collision flags, x on screen.
fn p1_effects(s: &GameSession) -> Vec<(usize, u16, u8, i32)> {
    let o = &s.fight_machine().unwrap().state.objectram;
    (0..12)
        .map(|k| 0x100 + 0x40 * k)
        .filter(|&e| {
            o[e + 8] != 0
                && u32::from_be_bytes(o[e + 0x20..e + 0x24].try_into().unwrap()) == P1_STRUCT
        })
        .map(|e| {
            (
                e,
                u16::from_be_bytes([o[e], o[e + 1]]),
                o[e + 0xe],
                u16::from_be_bytes([o[e + 6], o[e + 7]]) as i16 as i32,
            )
        })
        .collect()
}

#[test]
fn in_sf1_plus_each_extra_comes_out_by_strength_and_plays_its_data() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let bank = his_bank(&start);
    let data = Data {
        rom: &l.a.maincpu,
        bank: &bank,
    };
    for (name, dirs, buttons, id, b, all) in extras_cases() {
        let mut s = start.clone();
        let measured = measure_then(&mut s, &motion(dirs, &buttons), idle(), id);
        let expected = data.header_frames(extra_header(&bank, id, b, all));
        assert_eq!(
            measured.len(),
            expected.len(),
            "{name}: its header's length"
        );
        assert!(
            unrecovered(&s).is_empty(),
            "{name}: {:05x?}",
            unrecovered(&s)
        );
    }
    // Each strength has its own header.
    for id in [extras::SHOT, extras::BLAST, extras::INFERNO] {
        let headers: BTreeSet<u32> = (0..3).map(|b| extra_header(&bank, id, b, false)).collect();
        assert_eq!(headers.len(), 3, "{id:#04x}");
    }
}

/// His extras keep their source games' frames at 60 Hz, one for one (the
/// Psycho Axe's precedent): the frame of the move (from 0) the first strike
/// is out on, how many frames a strike is out, and the move's length. The
/// Shot strikes on 12 (Alpha 2: startup 13); the Blast on 11, 14 and 18
/// for 10 (SFV: 12, 15, 19 startup, 10 active), the move 40, 42 and 42;
/// the Inferno on 13, 15 and 17 for 11, 13 and 15 in 3, 4 and 5 strikes
/// (SFV: 14, 16, 18 startup), the move 56, 58 and 63.
#[test]
fn his_extras_keep_their_source_frames() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    let cases: [(u8, [&[usize]; 3], usize, (usize, usize, usize, usize)); 9] = [
        (extras::SHOT, QCF, 0, (12, 0, 1, 57)),
        (extras::SHOT, QCF, 1, (12, 0, 1, 59)),
        (extras::SHOT, QCF, 2, (12, 0, 1, 61)),
        (extras::BLAST, QCF, 3, (11, 10, 1, 40)),
        (extras::BLAST, QCF, 4, (14, 10, 1, 42)),
        (extras::BLAST, QCF, 5, (18, 10, 1, 42)),
        (extras::INFERNO, QCB, 0, (13, 11, 3, 56)),
        (extras::INFERNO, QCB, 1, (15, 13, 4, 58)),
        (extras::INFERNO, QCB, 2, (17, 15, 5, 63)),
    ];
    let mut wrong = Vec::new();
    for (id, dirs, b, want) in cases {
        let mut s = start.clone();
        let inputs = motion(dirs, &[b]);
        let (mut frame, mut first, mut out, mut slots, mut seen) =
            (0usize, None, 0usize, BTreeSet::new(), false);
        for n in 0..120 {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
            let r = p1(&s);
            let busy = r.move_id == id && r.state & 0x80 != 0;
            if !busy && seen {
                break;
            }
            if !busy {
                continue;
            }
            seen = true;
            let fx = p1_effects(&s);
            if !fx.is_empty() && first.is_none() {
                first = Some(frame);
            }
            let strikes: Vec<_> = fx
                .iter()
                .filter(|f| {
                    matches!(f.1, extras::BLAST_TILE | extras::INFERNO_TILE) && f.2 & 0x80 != 0
                })
                .collect();
            out += usize::from(!strikes.is_empty());
            for f in &fx {
                slots.insert((f.0, f.1, frame - out.min(frame)));
            }
            frame += 1;
        }
        let spawns = if id == extras::SHOT {
            1
        } else {
            count_spawns(&start, &inputs, id)
        };
        let got = (first.unwrap_or(999), out, spawns, frame);
        if got != want {
            wrong.push(format!("{id:#04x} button {b}: {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// How many strikes his move `id` spawns: each a new effect of his.
fn count_spawns(start: &GameSession, inputs: &[FrameInputs], id: u8) -> usize {
    let mut s = start.clone();
    let (mut spawns, mut live) = (0, BTreeSet::new());
    for n in 0..120 {
        s.step(inputs.get(n).copied().unwrap_or(idle()));
        let now: BTreeSet<(usize, u16)> = p1_effects(&s).iter().map(|f| (f.0, f.1)).collect();
        spawns += now.iter().filter(|f| !live.contains(*f)).count();
        live = now;
        if n > 8 && p1(&s).move_id != id {
            break;
        }
    }
    spawns
}

/// His Psycho Shot flies at Alpha 2's speeds: 350, 400 and 450 pixels in
/// 100 frames.
#[test]
fn his_psycho_shot_flies_at_alpha_2_speeds() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    for (b, want) in [(0, 3.5), (1, 4.0), (2, 4.5)] {
        let mut s = start.clone();
        let inputs = motion(QCF, &[b]);
        let mut xs = Vec::new();
        for n in 0..60 {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
            if let Some(f) = p1_effects(&s).iter().find(|f| f.2 & 0x20 != 0) {
                xs.push(f.3);
            }
        }
        assert!(xs.len() >= 21, "button {b}: the ball flies, {xs:?}");
        let speed = f64::from(xs[20] - xs[0]) / 20.0;
        assert!(
            (speed - want).abs() < 0.11,
            "button {b}: {speed} pixels a frame, want {want}"
        );
    }
}

/// Walk P1 into Ken until the gap stops closing.
fn point_blank(l: &Local) -> GameSession {
    let mut s = bison_local(l);
    for _ in 0..90 {
        s.step(hold(&[RIGHT]));
    }
    for _ in 0..4 {
        s.step(idle());
    }
    s
}

/// Guarded point-blank, his Shot leaves him 16, 18 or 20 frames after Ken
/// is free (Alpha 2's -16, -18, -20 on block).
#[test]
fn a_psycho_shot_guarded_point_blank_leaves_him_alpha_2s_disadvantage() {
    let Some(l) = local_roms() else { return };
    let start = point_blank(&l);
    for (b, want) in [(0, -16), (1, -18), (2, -20)] {
        let mut s = start.clone();
        let inputs = motion(QCF, &[b]);
        let (mut began, mut contact, mut his, mut kens) = (None, None, None, None);
        let health = s.fight().unwrap().fight_read().fighters[1].health;
        for n in 0..150 {
            let mut i = inputs.get(n).copied().unwrap_or(idle());
            i.p2.directions[RIGHT] = true;
            s.step(i);
            let r = s.fight().unwrap().fight_read();
            if began.is_none() && r.fighters[0].move_id == extras::SHOT {
                began = Some(n);
            }
            if contact.is_none() && r.fighters[1].move_id == 0x30 {
                contact = Some(n);
            }
            if began.is_some() && his.is_none() && r.fighters[0].move_id != extras::SHOT {
                his = Some(n);
            }
            if contact.is_some() && kens.is_none() && r.fighters[1].move_id != 0x30 {
                kens = Some(n);
            }
        }
        let began = began.expect("the Shot");
        let contact = contact.expect("Ken guards it");
        assert_eq!(
            contact - began,
            12,
            "button {b}: it strikes point-blank on frame 12"
        );
        assert!(
            s.fight().unwrap().fight_read().fighters[1].health < health,
            "button {b}: chip"
        );
        let advantage = kens.unwrap() as i32 - his.unwrap() as i32;
        assert_eq!(advantage, want, "button {b}: on block");
    }
}

/// On a hit: the Shot's damage keeps Alpha 2's ratio to its Knee Press,
/// the Blast's and the Inferno's first strike SFV's to its Crusher. Under
/// Classic Competitive's 1987 hit rules a reacting fighter is untouchable,
/// so an Inferno that hits lands its first strike only (as his Knee
/// Press's second knee).
#[test]
fn his_extras_hit_for_their_scaled_damage() {
    let Some(l) = local_roms() else { return };
    let far = apart(&l);
    for (b, want) in [(0, 14), (1, 15), (2, 17)] {
        let mut s = far.clone();
        let before = s.fight().unwrap().fight_read().fighters[1].health;
        let inputs = motion(QCF, &[b]);
        for n in 0..150 {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
        }
        let after = s.fight().unwrap().fight_read().fighters[1].health;
        assert_eq!(before - after, want, "Shot button {b}");
    }
    let near = point_blank(&l);
    let cases = [
        (QCF, 3, 11),
        (QCF, 5, 11),
        (QCB, 0, 4),
        (QCB, 1, 4),
        (QCB, 2, 3),
    ];
    for (dirs, b, want) in cases {
        let mut s = near.clone();
        let before = s.fight().unwrap().fight_read().fighters[1].health;
        let inputs = motion(dirs, &[b]);
        for n in 0..100 {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
        }
        let after = s.fight().unwrap().fight_read().fighters[1].health;
        assert_eq!(before - after, want, "{dirs:?} button {b}");
    }
}

#[test]
fn his_extras_inputs_do_not_clash() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    // 236 + P is the Shot and never the Crusher.
    for b in 0..3 {
        let mut s = start.clone();
        let mut ids = BTreeSet::new();
        for (n, i) in motion(QCF, &[b])
            .into_iter()
            .chain(std::iter::repeat_n(idle(), 30))
            .enumerate()
        {
            s.step(i);
            ids.insert(p1(&s).move_id);
            let _ = n;
        }
        assert!(ids.contains(&extras::SHOT), "236 + button {b}: {ids:x?}");
        assert!(
            !ids.contains(&0x1a),
            "236 + button {b}: no Crusher, {ids:x?}"
        );
    }
    // A charged back, then forward and a punch, is still the Crusher.
    for b in 0..3 {
        let mut s = start.clone();
        charge(&mut s, &[LEFT], 64);
        let mut ids = BTreeSet::new();
        for f in 0..10 {
            s.step(if f < 2 { press(&[RIGHT], b) } else { idle() });
            ids.insert(p1(&s).move_id);
        }
        assert!(
            ids.contains(&0x1a) && !ids.contains(&extras::SHOT),
            "[4]6 + button {b}: {ids:x?}"
        );
    }
    // 623 or 421 with one punch or one kick is no warp.
    for (dirs, b) in [(DP, 0), (DP, 2), (DP, 3), (DP, 5), (RDP, 0), (RDP, 3)] {
        let mut s = start.clone();
        for i in motion(dirs, &[b])
            .into_iter()
            .chain(std::iter::repeat_n(idle(), 30))
        {
            s.step(i);
            let id = p1(&s).move_id;
            assert!(
                id != extras::WARP_FORWARD && id != extras::WARP_BACK,
                "{dirs:?} button {b}: {id:#04x}"
            );
        }
    }
    // 214 + P is the Inferno and nothing else of his.
    for b in 0..3 {
        let mut s = start.clone();
        let mut ids = BTreeSet::new();
        for i in motion(QCB, &[b])
            .into_iter()
            .chain(std::iter::repeat_n(idle(), 70))
        {
            s.step(i);
            ids.insert(p1(&s).move_id);
        }
        assert!(ids.contains(&extras::INFERNO), "214 + button {b}: {ids:x?}");
        let others = [
            0x19,
            0x1a,
            0x1b,
            0x1f,
            extras::SHOT,
            extras::BLAST,
            extras::WARP_FORWARD,
            extras::WARP_BACK,
        ];
        assert!(
            !others.iter().any(|id| ids.contains(id)),
            "214 + button {b}: {ids:x?}"
        );
    }
}

/// One Psycho Shot of his at a time: while his ball flies (Ken jumps over
/// it), 236 + P is no second Shot; once it is gone it is.
#[test]
fn one_psycho_shot_of_his_flies_at_a_time() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    // Find when Ken's forward jump carries him over a light Shot.
    let mut checked = false;
    for jump_at in 0..40 {
        let mut s = start.clone();
        let inputs = motion(QCF, &[0]);
        let health = s.fight().unwrap().fight_read().fighters[1].health;
        let mut free = None;
        for n in 0..120 {
            let mut i = inputs.get(n).copied().unwrap_or(idle());
            if (jump_at..jump_at + 2).contains(&n) {
                i.p2.directions[UP] = true;
                i.p2.directions[LEFT] = true;
            }
            s.step(i);
            if n > 8 && p1(&s).state & 0x80 == 0 && p1(&s).move_id == 0x01 {
                free = Some(n);
                break;
            }
        }
        let flying = p1_effects(&s).iter().any(|f| f.2 & 0x20 != 0);
        if free.is_none() || !flying || s.fight().unwrap().fight_read().fighters[1].health < health
        {
            continue;
        }
        // His ball is still out: 236 + P is not a second Shot.
        for i in motion(QCF, &[0])
            .into_iter()
            .chain(std::iter::repeat_n(idle(), 10))
        {
            s.step(i);
            assert_ne!(
                p1(&s).move_id,
                extras::SHOT,
                "Ken's jump on {jump_at}: a second Shot while his flies"
            );
        }
        // Once it has left the screen, it is.
        for _ in 0..150 {
            if !p1_effects(&s).iter().any(|f| f.2 & 0x20 != 0) {
                break;
            }
            s.step(idle());
        }
        for _ in 0..60 {
            s.step(idle());
        }
        if p1(&s).move_id != 0x01 {
            continue;
        }
        let mut ids = BTreeSet::new();
        for i in motion(QCF, &[0])
            .into_iter()
            .chain(std::iter::repeat_n(idle(), 4))
        {
            s.step(i);
            ids.insert(p1(&s).move_id);
        }
        assert!(
            ids.contains(&extras::SHOT),
            "after his ball has gone: {ids:x?}"
        );
        checked = true;
        break;
    }
    assert!(checked, "Ken never cleared the ball");
}

/// The warps, USF4's: he moves on frame 11 (its 12th), is invincible on
/// frames 0 to 28 and stands on 47. 623 + PPP puts him behind Ken, 623 +
/// KKK 72 pixels in front of him, 421 + PPP half a screen back, 421 + KKK
/// as far back as the wall lets him; he ends facing Ken.
#[test]
fn his_warps_move_him_as_usf4s_and_he_faces_ken() {
    let Some(l) = local_roms() else { return };
    let mut start = bison_local(&l);
    for _ in 0..30 {
        start.step(hold(&[RIGHT]));
    }
    for _ in 0..10 {
        start.step(idle());
    }
    let wall = {
        let mut s = start.clone();
        for _ in 0..200 {
            s.step(hold(&[LEFT]));
        }
        centre_x(&s, P1_STRUCT)
    };
    for (name, dirs, buttons, id) in [
        ("623 PPP", DP, PPP, extras::WARP_FORWARD),
        ("623 KKK", DP, KKK, extras::WARP_FORWARD),
        ("421 PPP", RDP, PPP, extras::WARP_BACK),
        ("421 KKK", RDP, KKK, extras::WARP_BACK),
    ] {
        let mut s = start.clone();
        let inputs = motion(dirs, &buttons);
        let (mut frame, mut xs, mut invincible) = (0usize, Vec::new(), Vec::new());
        let mut seen = false;
        for n in 0..120 {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
            let r = p1(&s);
            if r.move_id == id && r.state & 0x80 != 0 {
                seen = true;
                let o = &s.fight_machine().unwrap().state.objectram;
                invincible.push(o[entity(&s, P1_STRUCT) + 0xf] & 8 != 0);
                xs.push(centre_x(&s, P1_STRUCT));
                frame += 1;
            } else if seen {
                break;
            }
        }
        assert_eq!(frame, 47, "{name}: its length");
        assert!(
            invincible[..29].iter().all(|&i| i) && !invincible[29..].iter().any(|&i| i),
            "{name}: {invincible:?}"
        );
        assert_eq!(xs[10], xs[0], "{name}: still before frame 11");
        assert_ne!(xs[11], xs[10], "{name}: moves on frame 11");
        let (me, ken) = (centre_x(&s, P1_STRUCT), centre_x(&s, P2_STRUCT));
        let o = &s.fight_machine().unwrap().state.objectram;
        let facing_left = o[entity(&s, P1_STRUCT) + 0x37] & 4 != 0;
        assert_eq!(facing_left, ken < me, "{name}: faces Ken ({me} and {ken})");
        let before = xs[0];
        match name {
            "623 PPP" => assert!(me > ken, "{name}: behind Ken ({me} and {ken})"),
            "623 KKK" => assert!(
                ken - me > 40 && ken - me <= 80,
                "{name}: in front of Ken ({me} and {ken})"
            ),
            "421 PPP" => assert!(
                before - me > 100 && me > wall,
                "{name}: back from {before} to {me} (the wall at {wall})"
            ),
            // The wall clamp goes by the pose's body widths, his warp pose's
            // not his walk's: within a tile of where walking back stops him.
            _ => assert!(
                me >= wall && me - wall <= 16,
                "{name}: at the wall ({me}, the wall at {wall})"
            ),
        }
        assert!(unrecovered(&s).is_empty(), "{name}");
    }
}

/// Under the Definitive Overhaul his Shot, Blast and Inferno are drawn in
/// their approved purple move effects (`crates/sf-video/src/move_effects/
/// bison-psycho-*.png`), and drawing them changes nothing in the game.
#[test]
fn under_definitive_overhaul_his_psycho_strikes_burn_purple() {
    let Some(l) = local_roms() else { return };
    let s = to_fight_screen(definitive(&l));
    let assets = s.fight_assets().unwrap();
    const PURPLE: [u32; 6] = [
        0xffcc77ee, 0xff552299, 0xffaa33dd, 0xffeeccee, 0xff8833dd, 0xffddaaff,
    ];
    let pad = |dirs: &[usize], buttons: &[usize]| {
        let mut p = sf_engine::front::PlayerInputs::default();
        dirs.iter().for_each(|&d| p.directions[d] = true);
        buttons.iter().for_each(|&b| p.buttons[b] = true);
        p
    };
    let idle = sf_engine::front::PlayerInputs::default();
    // Stand him in his stance for 30 frames: the round is on.
    let mut ready = s.fight().unwrap().clone();
    let mut standing = 0;
    for _ in 0..1200 {
        ready.step(assets, idle, idle, false);
        standing = if ready.fight_read().fighters[0].move_id == 0x01 {
            standing + 1
        } else {
            0
        };
        if standing == 30 {
            break;
        }
    }
    assert_eq!(standing, 30, "the round starts");
    for (name, dirs, b, id) in [
        ("Shot", QCF, 2, extras::SHOT),
        ("Blast", QCF, 5, extras::BLAST),
        ("Inferno", QCB, 2, extras::INFERNO),
    ] {
        let mut preview = ready.clone();
        let mut stock = preview.clone();
        stock.set_stock_move_effects(true);
        let inputs = [
            pad(dirs[0], &[]),
            pad(dirs[1], &[]),
            pad(dirs[2], &[b]),
            pad(dirs[2], &[b]),
        ];
        let (mut purple, mut seen) = (0usize, false);
        for n in 0..90 {
            let p1 = inputs.get(n).copied().unwrap_or(idle);
            let with = preview.step(assets, p1, idle, false);
            let without = stock.step(assets, p1, idle, false);
            assert_eq!(
                preview.state_checksum(),
                stock.state_checksum(),
                "{name} frame {n}: the effect changes nothing in the game"
            );
            seen |= preview.fight_read().fighters[0].move_id == id;
            purple = purple.max(
                with.frame
                    .argb
                    .iter()
                    .zip(&without.frame.argb)
                    .filter(|(x, y)| x != y && PURPLE.contains(x))
                    .count(),
            );
        }
        assert!(seen, "{name} comes out");
        assert!(purple > 300, "{name}: {purple} purple pixels at the most");
    }
}

/// A full back charge then forward and a punch is his Psycho Crusher, even
/// when the forward ends a rolled `236` (`1`, `2`, `3`, `6`); `236` and a
/// punch is his Psycho Shot only without a full charge. The same for the
/// kicks: the Double Knee Press over the Psycho Blast.
#[test]
fn a_full_back_charge_rolled_through_236_is_still_his_charge_special() {
    let Some(l) = local_roms() else { return };
    let start = apart(&l);
    const DOWN_BACK: &[usize] = &[DOWN, LEFT];
    for (b, charged_id, motion_id) in [(0, 0x1a, extras::SHOT), (2, 0x1a, extras::SHOT), (3, 0x1b, extras::BLAST), (5, 0x1b, extras::BLAST)] {
        for (name, held, roll) in [
            ("[4] 1 2 3 6", &[LEFT][..], vec![hold(DOWN_BACK), hold(&[DOWN]), hold(&[DOWN, RIGHT]), press(&[RIGHT], b), press(&[RIGHT], b)]),
            ("[1] 2 3 6", DOWN_BACK, vec![hold(&[DOWN]), hold(&[DOWN, RIGHT]), press(&[RIGHT], b), press(&[RIGHT], b)]),
        ] {
            for (frames, want) in [(64, charged_id), (30, motion_id)] {
                let mut s = start.clone();
                charge(&mut s, held, frames);
                let mut ids = BTreeSet::new();
                for i in roll.iter().copied().chain(std::iter::repeat_n(idle(), 6)) {
                    s.step(i);
                    ids.insert(p1(&s).move_id);
                }
                let other = if want == charged_id { motion_id } else { charged_id };
                assert!(ids.contains(&want) && !ids.contains(&other), "{name} button {b}, charged {frames}: want {want:#04x}, {ids:x?}");
            }
        }
    }
}

/// Under the overhaul presets (combos on) every strike of his Inferno
/// lands, where Classic Competitive's 1987 rule lands only the first on a
/// reeling opponent.
#[test]
fn under_the_overhaul_every_inferno_strike_lands() {
    let Some(l) = local_roms() else { return };
    let definitive_near = {
        let mut s = local_at_loop(definitive(&l), 240);
        for _ in 0..90 {
            s.step(hold(&[RIGHT]));
        }
        for _ in 0..4 {
            s.step(idle());
        }
        s
    };
    for (name, start) in [("Classic", point_blank(&l)), ("Definitive", definitive_near)] {
        for (b, strikes) in [(0, 3), (1, 4), (2, 5)] {
            let mut s = start.clone();
            let inputs = motion(QCB, &[b]);
            let (mut drops, mut last) = (0, s.fight().unwrap().fight_read().fighters[1].health);
            for n in 0..90 {
                s.step(inputs.get(n).copied().unwrap_or(idle()));
                let h = s.fight().unwrap().fight_read().fighters[1].health;
                drops += usize::from(h < last);
                last = h;
            }
            let want = if name == "Classic" { 1 } else { strikes };
            assert_eq!(drops, want, "{name} button {b}: strikes that land");
        }
    }
}

/// His Blast's and Inferno's hits spark as his other hits do: under
/// Classic the ROM's heavy spark (his standing fierce's tiles and row);
/// under the Definitive Overhaul the overhaul's heavy hit spark drawn over
/// the burst or pillar, which plays its active frames as on a whiff, and
/// no ROM spark.
#[test]
fn his_blast_and_inferno_hits_spark_as_his_other_hits() {
    let Some(l) = local_roms() else { return };
    // Classic: the effect a hit leaves, by tile and palette row.
    let spark_of = |s: &GameSession| -> Option<(u16, u16)> {
        let o = &s.fight_machine().unwrap().state.objectram;
        (0..12).map(|k| 0x100 + 0x40 * k).find(|&e| o[e + 8] != 0 && o[e + 0xe] == 0).map(|e| (u16::from_be_bytes([o[e], o[e + 1]]), u16::from_be_bytes([o[e + 2], o[e + 3]]) & 0xf))
    };
    let near = point_blank(&l);
    let first_spark = |inputs: Vec<FrameInputs>| {
        let mut s = near.clone();
        (0..40).find_map(|n| {
            s.step(inputs.get(n).copied().unwrap_or(idle()));
            spark_of(&s)
        })
    };
    let fierce = first_spark(vec![press(&[], 2), press(&[], 2)]).expect("his fierce sparks");
    for (name, inputs) in [("Blast", motion(QCF, &[5])), ("Inferno", motion(QCB, &[2]))] {
        assert_eq!(first_spark(inputs), Some(fierce), "Classic {name}: his fierce's spark");
    }

    // Definitive.
    const PURPLE: [u32; 6] = [0xffcc77ee, 0xff552299, 0xffaa33dd, 0xffeeccee, 0xff8833dd, 0xffddaaff];
    const HEAVY: [u32; 4] = [0xffee8941, 0xffffd387, 0xfffff5cf, 0xff883a2a];
    const ROM_SPARK_GREEN: u32 = 0xffaaee00;
    let s = to_fight_screen(definitive(&l));
    let assets = s.fight_assets().unwrap();
    let pad = |dirs: &[usize], buttons: &[usize]| {
        let mut p = sf_engine::front::PlayerInputs::default();
        dirs.iter().for_each(|&d| p.directions[d] = true);
        buttons.iter().for_each(|&b| p.buttons[b] = true);
        p
    };
    let idle_pad = sf_engine::front::PlayerInputs::default();
    let mut far = s.fight().unwrap().clone();
    let mut standing = 0;
    for _ in 0..1200 {
        far.step(assets, idle_pad, idle_pad, false);
        standing = if far.fight_read().fighters[0].move_id == 0x01 { standing + 1 } else { 0 };
        if standing == 30 {
            break;
        }
    }
    let mut near = far.clone();
    for _ in 0..90 {
        near.step(assets, pad(&[RIGHT], &[]), idle_pad, false);
    }
    for _ in 0..4 {
        near.step(assets, idle_pad, idle_pad, false);
    }
    // (frames the purple shows, the most heavy-spark pixels, ROM-spark green pixels, Ken hit)
    let play = |start: &sf_engine::front::fight::Fight, dirs: [&[usize]; 3], b: usize| {
        let mut preview = start.clone();
        let mut stock = preview.clone();
        stock.set_stock_move_effects(true);
        let health = preview.fight_read().fighters[1].health;
        let inputs = [pad(dirs[0], &[]), pad(dirs[1], &[]), pad(dirs[2], &[b]), pad(dirs[2], &[b])];
        let (mut purple, mut heavy, mut green) = (0, 0, 0);
        for n in 0..60 {
            let p1 = inputs.get(n).copied().unwrap_or(idle_pad);
            let with = preview.step(assets, p1, idle_pad, false);
            let without = stock.step(assets, p1, idle_pad, false);
            let diff = || with.frame.argb.iter().zip(&without.frame.argb).filter(|(x, y)| x != y).map(|(x, _)| *x);
            purple += usize::from(diff().filter(|c| PURPLE.contains(c)).count() > 100);
            heavy = heavy.max(diff().filter(|c| HEAVY.contains(c)).count());
            green += with.frame.argb.iter().filter(|&&c| c == ROM_SPARK_GREEN).count();
        }
        (purple, heavy, green, preview.fight_read().fighters[1].health < health)
    };
    let (_, fierce_heavy, fierce_green, hit) = play(&near, [&[], &[], &[]], 2);
    assert!(hit && fierce_heavy > 20 && fierce_green == 0, "his fierce: {fierce_heavy} heavy, {fierce_green} green");
    let (whiff, ..) = play(&far, QCF, 5);
    assert_eq!(whiff, 10, "a whiffed Blast burns its 10 active frames");
    for (name, dirs, b) in [("Blast", QCF, 5), ("Inferno", QCB, 2)] {
        let (purple, heavy, green, hit) = play(&near, dirs, b);
        assert!(hit, "{name} hits");
        assert!(heavy > 20, "{name}: the heavy spark, {heavy} pixels");
        assert_eq!(green, 0, "{name}: no ROM spark");
        let want = if name == "Blast" { 10 } else { 15 };
        assert_eq!(purple, want, "{name}: its active frames burn on a hit");
    }
}
