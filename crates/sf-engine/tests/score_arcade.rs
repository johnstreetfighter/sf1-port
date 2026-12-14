//! Ticket #358: the score and its end-of-round tally belong to the
//! one-player Arcade run alone.
//!
//! Outside Arcade (here local Versus, in the Faithful 1987 preset and the
//! overhaul default) a round's result runs no TIME / VITALITY tally, so the
//! next round starts sooner; no points are kept for hits or for the round,
//! and the score row is hidden. Arcade is unchanged: its tally still counts
//! and its score still grows. Local ROMs only; skips without them.

use std::path::Path;

use sf_engine::config::MatchConfig;
use sf_engine::fighter::{CPU_STRUCT, P1_STRUCT, P2_STRUCT, WORK_BASE};
use sf_engine::front::cabinet::flow_position;
use sf_engine::front::fight::Fight;
use sf_engine::front::{FrameInputs, GameSession, PlayerInputs};
use sf_video::render::{render_frame, Frame, WIDTH};
use sf_video::romset::{load_assets, Assets};

#[path = "support/select.rs"]
mod select;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const FIGHT_LOOP: u32 = 0x3eafa;
const ROUND_COUNTER: usize = 0xffc00a - 0xff8000;
const SCORE_ROW: usize = 3;
const SCORE_COLS: (usize, usize) = (10, 53);
const IDLE: PlayerInputs = PlayerInputs { directions: [false; 4], buttons: [false; 6] };

/// Frames from the KO to the next round's start (the fight loop, with the
/// round counter moved on), in a Versus fight, measured once with the tally
/// still running (before #358: 969 under Faithful 1987, 975 under the
/// overhaul default) and once without it (475 under both).
const VERSUS_BEFORE: u32 = 969;
const VERSUS_AFTER: u32 = 475;

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn tap(s: &mut GameSession, input: FrameInputs) {
    s.step(input);
    s.step(idle());
}

fn until(s: &mut GameSession, name: &str, limit: u32) {
    for _ in 0..limit {
        if s.step(idle()).screen == name {
            return;
        }
    }
    panic!("never reached {name} (at {})", s.screen());
}

fn to_fight_loop(s: &mut GameSession) {
    for _ in 0..3000 {
        if s.fight_machine().map(flow_position) == Some(FIGHT_LOOP) {
            for _ in 0..4 {
                s.step(idle());
            }
            return;
        }
        s.step(idle());
    }
    panic!("the fight loop did not open");
}

/// Power-on to a Versus fight, Ryu against Ken, at its first fight-loop frame.
fn versus_fight(a: Assets, config: MatchConfig) -> GameSession {
    let mut s = GameSession::new(a, config);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[2] = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(s.screen(), "select");
    select::confirm_fighter(&mut s, with(|i| i.menu.confirm = true), tap);
    select::confirm_fighter(&mut s, with(|i| i.p2.buttons[0] = true), tap);
    until(&mut s, "country select", 60);
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    until(&mut s, "fight", 60);
    to_fight_loop(&mut s);
    s
}

/// Power-on to the first Arcade fight as Ryu from Japan.
fn arcade_fight(a: Assets) -> GameSession {
    let mut s = GameSession::new(a, MatchConfig::default());
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(s.screen(), "select");
    select::confirm_fighter(&mut s, with(|i| i.menu.confirm = true), tap);
    until(&mut s, "country select", 60);
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    until(&mut s, "fight", 60);
    to_fight_loop(&mut s);
    s
}

fn score(fight: &Fight, player: u32) -> [u8; 7] {
    let at = (player + 0x22 - WORK_BASE) as usize;
    fight.machine().work_ram()[at..at + 7].try_into().unwrap()
}

/// P1 walks in and jabs; the loser is left one point of health, so the
/// first hit that lands is the KO. Counts the frames from the one where the
/// fight loop is left for the KO path to the next round's fight loop.
fn ko_to_next_round(fight: &mut Fight, assets: &Assets, loser: u32) -> u32 {
    let mut snapshot = fight.save_netplay_snapshot(0);
    let health = (loser + 6 - WORK_BASE) as usize;
    snapshot.machine.work[health] = 1;
    snapshot.machine.work[health + 1] = 0;
    snapshot.machine.toggle_state.era.fighters[1].sub_hp = 1;
    fight.restore_netplay_snapshot(&snapshot);
    let round = fight.machine().work_ram()[ROUND_COUNTER];
    // The fight loop's flow position is left only by the KO path (the
    // clock is long, and nothing else ends a round here).
    let ko = |fight: &Fight| flow_position(fight.machine()) != FIGHT_LOOP;
    let mut since_ko: Option<u32> = None;
    for f in 0..6000u32 {
        let jab = f % 200 >= 60 && f % 10 < 3;
        let p1 = PlayerInputs {
            directions: [f % 200 < 60, false, false, false],
            buttons: [jab, false, false, false, false, false],
        };
        fight.step(assets, if ko_seen(&since_ko) { IDLE } else { p1 }, IDLE, false);
        if since_ko.is_none() && ko(fight) {
            since_ko = Some(0);
        }
        if let Some(n) = since_ko.as_mut() {
            *n += 1;
            if fight.machine().work_ram()[ROUND_COUNTER] != round
                && flow_position(fight.machine()) == FIGHT_LOOP
            {
                return *n;
            }
        }
    }
    panic!("the round did not end in a KO and a next round (KO seen: {since_ko:?})");
}

fn ko_seen(since: &Option<u32>) -> bool {
    since.is_some()
}

/// How many pixels of the score row (text row 3, columns 10 to 53) the
/// presented frame changed from the plain hardware render of the same scene:
/// the hidden score row shows the playfield in its place.
fn score_row_changed(frame: &Frame, a: &Assets, fight: &Fight) -> usize {
    let plain = render_frame(a, &fight.machine().state.scene());
    let (x0, y0, w, h) = (8 * SCORE_COLS.0 - 64, 8 * SCORE_ROW - 16, 8 * (SCORE_COLS.1 + 1 - SCORE_COLS.0), 8);
    (0..plain.argb.len())
        .filter(|&i| (x0..x0 + w).contains(&(i % WIDTH)) && (y0..y0 + h).contains(&(i / WIDTH)))
        .filter(|&i| frame.argb[i] != plain.argb[i])
        .count()
}

#[test]
fn versus_round_result_runs_no_tally_in_every_preset() {
    let Some(a) = assets() else { return };
    let mut counts = Vec::new();
    for config in [MatchConfig::faithful(), MatchConfig::definitive()] {
        let preset = config.preset;
        let s = versus_fight(load_assets(ROMS, MANIFEST).unwrap(), config);
        let mut fight = s.fight().expect("versus fight").clone();
        let frames = ko_to_next_round(&mut fight, &a, P2_STRUCT);
        println!("{preset:?}: versus KO to next round start: {frames} frames");
        assert_eq!(score(&fight, P1_STRUCT), [0; 7], "{preset:?}: no points for the round");
        assert_eq!(score(&fight, P2_STRUCT), [0; 7]);
        counts.push(frames);
    }
    assert_eq!(counts[0], counts[1], "the tally's absence is the same in both presets");
    assert_eq!(counts[0], VERSUS_AFTER, "frames from the KO to the next round");
    assert!(VERSUS_AFTER < VERSUS_BEFORE, "the match is quicker than with the tally");
}

#[test]
fn versus_hits_score_no_points_and_show_no_score_row() {
    let Some(a) = assets() else { return };
    for config in [MatchConfig::faithful(), MatchConfig::definitive()] {
        let preset = config.preset;
        let s = versus_fight(load_assets(ROMS, MANIFEST).unwrap(), config);
        let mut fight = s.fight().expect("versus fight").clone();
        let mut hit = false;
        // P1 walks in and jabs until the CPU-less Ken has taken a hit.
        for f in 0..900u32 {
            let p1 = PlayerInputs {
                directions: [f % 200 < 60, false, false, false],
                buttons: [f % 200 >= 60 && f % 10 < 3, false, false, false, false, false],
            };
            let out = fight.step(&a, p1, IDLE, false);
            hit |= fight.fight_read().fighters[1].health < 48;
            assert!(
                score_row_changed(&out.frame, &a, &fight) > 50,
                "{preset:?} frame {f}: the score row is hidden",
            );
        }
        assert!(hit, "{preset:?}: a hit landed");
        assert_eq!(score(&fight, P1_STRUCT), [0; 7], "{preset:?}: a hit scores nothing");
    }
}

#[test]
fn arcade_still_runs_its_tally_and_keeps_score() {
    let Some(a) = assets() else { return };
    let s = arcade_fight(load_assets(ROMS, MANIFEST).unwrap());
    let mut fight = s.fight().expect("arcade fight").clone();
    assert_eq!(score(&fight, P1_STRUCT), [0; 7]);
    let out = fight.step(&a, IDLE, IDLE, false);
    assert_eq!(score_row_changed(&out.frame, &a, &fight), 0, "Arcade shows its score row");
    let frames = ko_to_next_round(&mut fight, &a, CPU_STRUCT);
    println!("arcade KO to next round start: {frames} frames");
    assert!(
        score(&fight, P1_STRUCT).iter().any(|&d| d != 0),
        "the Arcade tally added the round's bonus to the score"
    );
}

fn write_png_3x(path: &Path, frame: &Frame) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, 3 * WIDTH as u32, 3 * sf_video::render::HEIGHT as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut rgb = Vec::new();
    for y in 0..sf_video::render::HEIGHT {
        let row: Vec<u8> = (0..WIDTH)
            .flat_map(|x| {
                let p = frame.argb[y * WIDTH + x];
                let px = [(p >> 16) as u8, (p >> 8) as u8, p as u8];
                [px, px, px].concat()
            })
            .collect();
        for _ in 0..3 {
            rgb.extend_from_slice(&row);
        }
    }
    encoder.write_header().unwrap().write_image_data(&rgb).unwrap();
}

/// Captures for #358 at 3x, written to the directory in `SF_358_CAPTURES`:
/// a Versus (and so Online) round result without the tally, and an Arcade
/// round result with it. Run with `-- --ignored`.
#[test]
#[ignore]
fn captures_at_3x() {
    let Some(a) = assets() else { return };
    let Ok(dir) = std::env::var("SF_358_CAPTURES") else { return };
    let dir = Path::new(&dir);
    let strike = |fight: &mut Fight, loser: u32| {
        let mut snapshot = fight.save_netplay_snapshot(0);
        let health = (loser + 6 - WORK_BASE) as usize;
        snapshot.machine.work[health] = 1;
        snapshot.machine.work[health + 1] = 0;
        snapshot.machine.toggle_state.era.fighters[1].sub_hp = 1;
        fight.restore_netplay_snapshot(&snapshot);
    };
    let drive = |fight: &mut Fight, f: u32, ko: bool| {
        let p1 = if ko {
            IDLE
        } else {
            PlayerInputs {
                directions: [f % 200 < 60, false, false, false],
                buttons: [f % 200 >= 60 && f % 10 < 3, false, false, false, false, false],
            }
        };
        fight.step(&a, p1, IDLE, false)
    };
    // Versus: the result text, then the next round, with no bonus block.
    let s = versus_fight(load_assets(ROMS, MANIFEST).unwrap(), MatchConfig::definitive());
    let mut fight = s.fight().unwrap().clone();
    strike(&mut fight, P2_STRUCT);
    let (mut ko_at, mut shots) = (None, 0);
    for f in 0..3000u32 {
        let out = drive(&mut fight, f, ko_at.is_some());
        if ko_at.is_none() && flow_position(fight.machine()) != FIGHT_LOOP {
            ko_at = Some(f);
        }
        if let Some(k) = ko_at {
            if [60, 90, 120, 150, 180].contains(&(f - k)) {
                write_png_3x(&dir.join(format!("online-round-result-{}.png", f - k)), &out.frame);
                shots += 1;
            }
        }
        if shots == 5 {
            break;
        }
    }
    // Arcade: the tally's block, counting.
    let s = arcade_fight(load_assets(ROMS, MANIFEST).unwrap());
    let mut fight = s.fight().unwrap().clone();
    strike(&mut fight, CPU_STRUCT);
    let (mut ko_at, mut bonus_at) = (None, None);
    for f in 0..4000u32 {
        let out = drive(&mut fight, f, ko_at.is_some());
        if ko_at.is_none() && flow_position(fight.machine()) != FIGHT_LOOP {
            ko_at = Some(f);
        }
        let videoram = &fight.machine().state.videoram;
        let at = 2 * (9 * 64 + 26);
        if bonus_at.is_none() && u16::from_be_bytes([videoram[at], videoram[at + 1]]) & 0x3ff == 10 + u16::from(b'R' - b'A') {
            bonus_at = Some(f);
        }
        if let Some(b) = bonus_at {
            if [60, 120].contains(&(f - b)) {
                write_png_3x(&dir.join(format!("arcade-round-result-tally-{}.png", f - b)), &out.frame);
            }
            if f - b == 120 {
                break;
            }
        }
    }
    assert!(bonus_at.is_some(), "Arcade showed the bonus block");
}

const PACK: &str = "../../assets/sf1-port-art";
const FIGHTERS: [&str; 11] = [
    "ryu", "retsu", "geki", "joe", "mike", "lee", "gen", "birdie", "eagle", "adon", "sagat",
];

/// The art pack's recipes and reviews, in the order the loader takes them.
fn art_sources() -> (Vec<String>, Vec<String>) {
    let read = |dir: &str| {
        FIGHTERS
            .iter()
            .map(|f| std::fs::read_to_string(format!("../../art/{dir}/{f}.json")).expect("the art files read"))
            .collect::<Vec<_>>()
    };
    (read("recipes"), read("review"))
}

/// The points a damage entry's score byte adds (the score table at
/// `0x146d6`, shown with a trailing 0).
fn points(rom: &[u8], entry: u32) -> u32 {
    let idx = rom[entry as usize] as usize;
    rom[0x146d6 + idx..0x146d6 + idx + 7].iter().fold(0, |n, &d| n * 10 + u32::from(d)) * 10
}

/// Arcade as the boss `downs` rows below Ryu on the select (the art pack
/// opens all twelve), in Japan, stopped at the first fight-loop frame.
fn arcade_as_boss(a: Assets, downs: usize) -> Option<GameSession> {
    use sf_video::art::{load_art_from, ArtSources};
    use sf_video::art_pack::ArtPack;
    let pack = ArtPack::open(Path::new(PACK)).ok()?;
    let (recipes, reviews) = art_sources();
    let (recipes, reviews): (Vec<&str>, Vec<&str>) =
        (recipes.iter().map(String::as_str).collect(), reviews.iter().map(String::as_str).collect());
    let art = load_art_from(&a, &ArtSources { recipes: &recipes, reviews: Some(&reviews), pack: Ok(&pack) }).ok()?;
    let mut s = GameSession::new(a, MatchConfig::default())
        .with_sprite_bank(&art.bank)
        .with_player_tables(&art.catalogues);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    assert_eq!(s.screen(), "select");
    for _ in 0..downs {
        tap(&mut s, with(|i| i.p1.directions[2] = true));
    }
    select::confirm_fighter(&mut s, with(|i| i.menu.confirm = true), tap);
    until(&mut s, "country select", 60);
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    until(&mut s, "fight", 60);
    to_fight_loop(&mut s);
    Some(s)
}

/// In a one-player Arcade fight a boss's hits score by the 1987 table, as
/// Ryu's matching attacks do: a light punch scores Ryu's `0x45b6e` entry
/// (either depth). The Versus twins of these checks assert no points (#358).
#[test]
fn arcade_hits_by_a_boss_score_by_the_table() {
    let Some(a) = assets() else { return };
    let rom = a.maincpu.clone();
    let allowed = [points(&rom, 0x45b6e), points(&rom, 0x45b6e + 8)];
    for downs in [1usize, 2, 3] {
        let Some(s) = arcade_as_boss(load_assets(ROMS, MANIFEST).unwrap(), downs) else {
            eprintln!("skipping: local art pack not present");
            return;
        };
        let mut fight = s.fight().expect("arcade fight").clone();
        let table = u32::from_be_bytes(
            fight.machine().work_ram()[(P1_STRUCT + 0x12 - WORK_BASE) as usize..][..4].try_into().unwrap(),
        );
        assert!(sf_engine::data_bank::in_bank(table), "row {downs}: a boss on his bank table");
        let (mut scored, mut last, mut landed) = (Vec::new(), score(&fight, P1_STRUCT), 0);
        let mut health = fight.fight_read().fighters[1].health;
        for f in 0..2400u32 {
            let c = f % 40;
            let p1 = PlayerInputs {
                directions: [c < 15, false, false, false],
                buttons: [c == 20 || c == 21, false, false, false, false, false],
            };
            fight.step(&a, p1, IDLE, false);
            let now = score(&fight, P1_STRUCT);
            let digits = |d: [u8; 7]| d.iter().fold(0u32, |n, &x| n * 10 + u32::from(x)) * 10;
            if now != last {
                scored.push(digits(now) - digits(last));
                last = now;
            }
            let hp = fight.fight_read().fighters[1].health;
            if hp < health {
                landed += 1;
            }
            health = hp;
            if scored.len() >= 3 {
                break;
            }
        }
        assert!(landed > 0 && !scored.is_empty(), "row {downs}: a jab landed and scored ({landed}, {scored:?})");
        for points in &scored {
            assert!(allowed.contains(points), "row {downs}: scored {points}, as Ryu's {allowed:?}");
        }
    }
}
