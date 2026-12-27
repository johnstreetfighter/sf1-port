//! Ryu's and Ken's 1987 moves, played on the lifted engine and read through
//! its read model alone, against the fighter export (SM2, #456).
//!
//! The export (DF8, `docs/reference/fighter-export/`) played each press in
//! the translation's Arcade 1987 style, under Definitive Overhaul, against a
//! standing Ryu. Here the same presses are played in a versus fight, Ryu as
//! P1 and Ken as P2, each from the export's far place, and each move is
//! compared game frame by game frame: the push box, the two hurtboxes, the
//! attack box while it is live, and invulnerability. The read model must
//! name the move and count its frames from 1 on every frame.
//!
//! - Under Definitive Overhaul's fixes, as many as the lifted engine
//!   carries, every move is the export's, but for one listed difference
//!   ([`Outcome::LandsSooner`]).
//! - In the 1987 game itself, every fix off, as `--lifted` plays it, a move
//!   is the export's, or the fixes [`changed_by`] names make it so.
//!
//! The close place is not compared: there every move hits a Ryu here played
//! by Ken. Where the export's far move hit (the fireballs, the hurricane
//! kicks and the forward jump kicks), the hit spends the attack at a frame
//! that hangs on where the defender stands, and [`agree`] allows that. They
//! need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{BodyBox, Place, PlayerReading, TournamentFighter};
use serde_json::Value;
use sf_engine::combo_search;
use sf_engine::route_book::{self, Action, Pad, LEFT, RIGHT, UP};
use sf_host::lifted;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const EXPORT: &str = "../../docs/reference/fighter-export";

/// The lifted engine reaches the title by this frame.
const TITLE: u32 = 1700;
/// Frames after the fight begins before a press is taken: the round's
/// FIGHT is over and the fighters stand free.
const SETTLE: u32 = 60;
/// As the export follows a press (its `FOLLOW` and `CHARGE_HOLD`).
const FOLLOW: usize = 240;
const CHARGE_HOLD: usize = 60;
/// The first move that is an action, not stance, a walk, a crouch, a guard
/// or a jump (the export's `FIRST_ACTION`).
const FIRST_ACTION: u8 = 0x0c;

/// One game frame of a move, as both sides give it. The push box is in the
/// ROM's byte order: up, down, then the reach ahead and the reach behind
/// (the export calls the last two back and front; the engine, which pushes
/// the fighters apart by them, shows which is which).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    push: [i64; 4],
    tight: [i64; 4],
    loose: [i64; 4],
    attack: Option<[i64; 4]>,
    invulnerable: bool,
}

fn body(b: BodyBox) -> [i64; 4] {
    [b.front.into(), b.up.into(), b.half_width.into(), b.half_height.into()]
}

fn row(p: &PlayerReading) -> Row {
    let b = &p.boxes;
    Row {
        push: [b.push.up, b.push.down, b.push.front, b.push.back].map(i64::from),
        tight: body(b.tight),
        loose: body(b.loose),
        attack: b.attack.map(body),
        invulnerable: b.invulnerable,
    }
}

fn four(v: &Value) -> [i64; 4] {
    let a = v.as_array().expect("four numbers");
    [0, 1, 2, 3].map(|i| a[i].as_i64().expect("a number"))
}

/// The export's frames, a row for each game frame.
fn expected(frames: &Value) -> Vec<Row> {
    let mut out = Vec::new();
    for f in frames["frames"].as_array().expect("frames") {
        let r = Row {
            push: four(&f["push"]),
            tight: four(&f["tight"]),
            loose: four(&f["loose"]),
            attack: f.get("attack").map(four),
            invulnerable: f.get("invulnerable").and_then(Value::as_bool).unwrap_or(false),
        };
        let ticks = f["ticks"].as_u64().expect("ticks");
        out.extend(std::iter::repeat_n(r, ticks as usize));
    }
    out
}

/// The presses the export enters, by name (its `presses`).
fn presses() -> Vec<Action> {
    let mut out = combo_search::actions();
    const BUTTONS: [&str; 6] = ["LP", "MP", "HP", "LK", "MK", "HK"];
    for (name, stick) in [("j.", UP), ("fj.", UP | RIGHT), ("bj.", UP | LEFT)] {
        for (i, button) in BUTTONS.iter().enumerate() {
            let mut pads = vec![(stick, 0); 3];
            pads.extend(std::iter::repeat_n((0, 0), 10));
            pads.extend([(0, 1 << i), (0, 1 << i), (0, 0)]);
            out.push(Action { name: format!("{name}{button}"), pads, hold: 0 });
        }
    }
    let motions: Vec<Action> = route_book::ground_actions()
        .into_iter()
        .filter(|a| a.hold == 0 && a.name.contains('+') && a.name.starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    for motion in motions {
        let mut pads = vec![(UP | RIGHT, 0); 3];
        pads.extend(std::iter::repeat_n((0, 0), 6));
        pads.extend(motion.pads);
        out.push(Action { name: format!("fj.{}", motion.name), pads, hold: 0 });
    }
    out
}

/// An action's pads, a charge's hold first (the export's `script`).
fn script(action: &Action) -> Vec<Pad> {
    let lead = std::iter::repeat_n((action.hold, 0), if action.hold != 0 { CHARGE_HOLD } else { 0 });
    lead.chain(action.pads.iter().copied()).collect()
}

/// Hold `pad` for `who` for a frame. The pads are written for a fighter
/// facing right; P2 starts on the right, facing left, so forward is left.
fn tick(m: &mut PowerOnMachine, who: PlayerId, (stick, buttons): Pad) {
    let bit = |b: u8| stick & b != 0;
    let (forward, back) = (bit(RIGHT), bit(LEFT));
    let (down, up) = (bit(route_book::DOWN), bit(UP));
    let pressed: [bool; 6] = [0, 1, 2, 3, 4, 5].map(|i| buttons & (1 << i) != 0);
    match who {
        PlayerId::P2 => {
            m.set_p2_direction(back, forward, down, up);
            m.set_p2_buttons(pressed);
        }
        _ => {
            m.set_p1_direction(forward, back, down, up);
            m.set_p1_buttons(pressed);
        }
    }
    m.step();
}

/// A move as the lifted engine played it, read through the read model:
/// its rows, a row for each game frame, and on each the frame of the move
/// the read model counts, the name it gives, and whether the defender was
/// struck on it.
struct Played {
    rows: Vec<Row>,
    frames: Vec<Option<u8>>,
    names: Vec<Option<&'static str>>,
    struck: Vec<bool>,
}

impl Played {
    /// Why the read model does not name `name` or count its frames from 1
    /// on every frame, if it does not.
    fn misread(&self, name: &str) -> Option<String> {
        if self.frames.first() != Some(&Some(1)) || self.frames.contains(&None) {
            return Some(format!("the read model counts its frames {:?}", self.frames));
        }
        // The export names a jump's attack that a motion enters by the
        // press, `fj.214+LK`; the move is the jump's `fj.LK`.
        let name = match name.split_once('+') {
            Some((press, button)) if press.ends_with(|c: char| c.is_ascii_digit()) => {
                format!("{}{button}", press.trim_end_matches(|c: char| c.is_ascii_digit()))
            }
            _ => name.to_owned(),
        };
        let other = self.names.iter().find(|&&n| n != Some(name.as_str()))?;
        Some(format!("the read model names it {other:?}"))
    }
}

/// Play `action` from `base` and read `who` each frame, keeping the first
/// move of `mv`'s slot and strength from its first frame to its last.
fn play(base: &PowerOnMachine, who: PlayerId, action: &Action, mv: &FarMove) -> Played {
    let mut m = base.clone();
    let pads = script(action);
    let mut played = Played { rows: Vec::new(), frames: Vec::new(), names: Vec::new(), struck: Vec::new() };
    let defender = |m: &PowerOnMachine| {
        let read = m.read();
        let d = read.player(other(who)).expect("the defender is in the fight");
        (d.health, d.current_move.slot)
    };
    for i in 0..pads.len() + FOLLOW {
        let before = defender(&m);
        tick(&mut m, who, pads.get(i).copied().unwrap_or((0, 0)));
        let read = m.read();
        let p = read.player(who).expect("the attacker is in the fight");
        let now = &p.current_move;
        let started = !played.rows.is_empty();
        if now.slot == mv.slot && now.strength == mv.strength && (started || now.slot >= FIRST_ACTION) {
            played.rows.push(row(p));
            played.frames.push(now.frame);
            played.names.push(now.name);
            // The defender, who is given no input, loses health or leaves
            // what it was doing only when it is struck.
            played.struck.push(defender(&m) != before);
        } else if started {
            break;
        }
    }
    played
}

/// The fixes the export's fights were played under: Definitive Overhaul's,
/// as many of them as the lifted engine carries. Its true combos, cancels
/// and throws are the translation's own and have no fix here.
fn export_rules() -> MatchConfig {
    let t = sf_engine::config::CoreToggles::definitive();
    let mut rules = MatchConfig::faithful();
    let f = &mut rules.fixes;
    f.positive_edge_attacks = t.positive_edge_attacks;
    f.negative_edge_specials = t.negative_edge_specials;
    f.recovery_input_buffer = t.recovery_input_buffer;
    f.recovery_buffer_window = t.recovery_buffer_window;
    f.lenient_command_trackers = t.lenient_command_trackers;
    f.command_tracker_window = t.command_tracker_window;
    f.command_release_grace = t.command_release_grace;
    f.interruptible_walk_cycle = t.interruptible_walk_cycle;
    f.anytime_jump_attacks = t.anytime_jump_attacks;
    f.fast_prejump_crouch = t.fast_prejump_crouch;
    f.standard_high_low_block = t.standard_high_low_block;
    f.balanced_roster = t.balanced_roster;
    f.chip_death = t.chip_death;
    f.disable_fireball_slowdown = t.disable_fireball_slowdown;
    f.real_second_timer_and_draws = t.real_second_timer_and_draws;
    f.fair_cpu_and_sagat_scaling = t.fair_cpu_and_sagat_scaling;
    f.cpu_reaction_delay = t.cpu_reaction_delay;
    rules
}

/// A versus fight, Ryu as P1 and Ken as P2, under `rules`, as it stands a
/// second into the first round.
fn versus(rules: MatchConfig) -> Option<PowerOnMachine> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let (game, _) = lifted::load(Path::new(ROMS)).expect("the local ROM set loads");
    let mut m = PowerOnMachine::new(game.assets().maincpu.clone()).with_match_config(rules);
    let mut fought = None;
    for f in 1..TITLE + 3000 {
        let coin = (TITLE..TITLE + 6).contains(&f) || (TITLE + 20..TITLE + 26).contains(&f);
        m.set_cabinet_inputs(coin, false, false, (TITLE + 80..TITLE + 86).contains(&f), false);
        m.step();
        let read = m.read();
        if read.place == Place::Fight && fought.is_none() {
            fought = Some(f);
        }
        if fought.is_some_and(|at| f >= at + SETTLE) {
            assert_eq!(read.player(PlayerId::P1).and_then(|p| p.fighter), Some(TournamentFighter::Ryu));
            assert_eq!(read.player(PlayerId::P2).and_then(|p| p.fighter), Some(TournamentFighter::Ken));
            return Some(m);
        }
    }
    panic!("no versus fight began");
}

/// The other of the two in the fight.
fn other(who: PlayerId) -> PlayerId {
    if who == PlayerId::P1 { PlayerId::P2 } else { PlayerId::P1 }
}

/// From the attacker's middle to the near edge of the other's loose
/// hurtbox, as the export measures it.
fn gap(m: &PowerOnMachine, who: PlayerId) -> i16 {
    let read = m.read();
    let (me, foe) = (read.player(who).expect("the attacker"), read.player(other(who)).expect("the other"));
    let near = foe.on_screen(foe.boxes.loose);
    if who == PlayerId::P1 { near.left - me.x } else { me.x - near.right }
}

/// The export's far place for `who` (its `combo_search::opening` and
/// `route_book::from_opening` for a jump-in): walked in until the gap stops
/// closing, then stepped back until it is 70 pixels wider.
fn far(base: &PowerOnMachine, who: PlayerId) -> PowerOnMachine {
    let mut m = base.clone();
    let (mut last, mut still) = (gap(&m, who), 0);
    for _ in 0..400 {
        tick(&mut m, who, (RIGHT, 0));
        let now = gap(&m, who);
        still = if now == last { still + 1 } else { 0 };
        last = now;
        if still >= 40 {
            break;
        }
    }
    for _ in 0..21 {
        tick(&mut m, who, (0, 0));
    }
    let near = gap(&m, who);
    for _ in 0..60 {
        if gap(&m, who) >= near + 70 {
            break;
        }
        tick(&mut m, who, (LEFT, 0));
    }
    assert!(gap(&m, who) >= near + 40, "{who:?} stepped back for a jump-in");
    for _ in 0..12 {
        tick(&mut m, who, (0, 0));
    }
    m
}

/// A move of a fighter's 1987 style that the export played from its far
/// place.
struct FarMove {
    /// The export's press, by name.
    press: String,
    /// The move's name, its slot in the fighter's table, and its strength.
    name: String,
    slot: u8,
    strength: u8,
    /// It hit, or was guarded by, the export's defender.
    hit: bool,
    /// The export's rows, a row for each game frame.
    rows: Vec<Row>,
}

impl FarMove {
    /// A move in the air: a jump's attack, or a special that leaves the
    /// ground.
    fn airborne(&self) -> bool {
        ["j.", "fj.", "bj."].iter().any(|jump| self.name.starts_with(jump)) || ["SHORYUKEN", "TATSUMAKI"].contains(&self.name.as_str())
    }
}

/// Ryu, P1, and Ken, P2, with the file of each one's export.
const FIGHTERS: [(PlayerId, TournamentFighter, &str); 2] =
    [(PlayerId::P1, TournamentFighter::Ryu, "ryu.json"), (PlayerId::P2, TournamentFighter::Ken, "ken.json")];

/// The moves of a fighter's 1987 style the export played from its far
/// place.
fn far_moves(file: &str) -> Vec<FarMove> {
    let text = std::fs::read_to_string(Path::new(EXPORT).join(file)).expect("the export is checked in");
    let j: Value = serde_json::from_str(&text).expect("the export parses");
    let style = j["styles"]
        .as_array()
        .expect("styles")
        .iter()
        .find(|s| s["revision"] == "Arcade1987")
        .expect("the 1987 style");
    let mut out = Vec::new();
    for played in style["played"].as_array().expect("played") {
        let mv = &j["moves"][played.as_str().expect("a name")];
        let Some(far) = mv["inputs"].as_array().expect("inputs").iter().filter_map(Value::as_str).find_map(|i| i.strip_suffix(" (far)")) else {
            continue;
        };
        let frames = &j["frames"][mv["frames"].as_str().expect("frames name")];
        out.push(FarMove {
            press: far.to_owned(),
            name: mv["name"].as_str().expect("name").to_owned(),
            slot: mv["slot"].as_u64().expect("slot") as u8,
            strength: mv["strength"].as_u64().expect("strength") as u8,
            hit: mv.get("on_hit").is_some() || mv.get("on_block").is_some(),
            rows: expected(frames),
        });
    }
    out
}

/// Whether two frames agree. Where the export's move hit, the hit spent
/// its attack at a frame that hangs on where the defender stood, so there
/// an attack box may be gone on either side; where both have one, it must
/// be the same. ([`compare`] holds the attack to coming out on the same
/// frame, or to striking the defender there.)
fn agree(a: &Row, b: &Row, hit: bool) -> bool {
    let spent = hit && (a.attack.is_none() || b.attack.is_none());
    Row { attack: None, ..a.clone() } == Row { attack: None, ..b.clone() } && (spent || a.attack == b.attack)
}

/// How a move played here compares with the export.
#[derive(Debug, PartialEq)]
enum Outcome {
    Same,
    /// The one listed difference: a move in the air ends one game frame
    /// sooner, on the frame it lands, where the export shows its last
    /// frame once more. The lifted engine is the 1987 code, its fights
    /// proven frame for frame against the original; the translation, whose
    /// play the export records, holds a landing move's last frame a frame
    /// longer.
    LandsSooner,
}

/// How `played` compares with the export's `want`, if it agrees.
fn compare(played: &Played, want: &[Row], hit: bool) -> Result<Outcome, String> {
    let got = &played.rows[..];
    // The attack comes out on the export's frame; or, where the export's
    // hit, it strikes the defender on that frame, which spends it before
    // the frame is read.
    let first_attack = |rows: &[Row]| rows.iter().position(|r| r.attack.is_some());
    let (here, there) = (first_attack(got), first_attack(want));
    let spent_at_once = hit && there.is_some_and(|w| here.is_none_or(|h| h > w) && played.struck.get(w) == Some(&true));
    if here != there && !spent_at_once {
        return Err(format!("its attack comes out on game frame {:?}, the export's on {:?}", here.map(|i| i + 1), there.map(|i| i + 1)));
    }
    let alike = |a: &[Row], b: &[Row]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| agree(x, y, hit));
    if alike(got, want) {
        return Ok(Outcome::Same);
    }
    if let Some((last, before)) = want.split_last() {
        if alike(got, before) && got.last().is_some_and(|g| agree(g, last, hit)) {
            return Ok(Outcome::LandsSooner);
        }
    }
    Err(match got.iter().zip(want).position(|(x, y)| !agree(x, y, hit)) {
        Some(i) => format!("game frame {}: played {:?}, export {:?} ({} frames against {})", i + 1, got[i], want[i], got.len(), want.len()),
        None => format!("{} game frames against {}", got.len(), want.len()),
    })
}

#[test]
fn under_the_exports_fixes_ryus_and_kens_moves_read_through_the_lifted_engine_are_the_exports() {
    let Some(base) = versus(export_rules()) else { return };
    let presses = presses();
    let mut found: Vec<(String, String, String)> = Vec::new();
    let (mut same, mut sooner) = (0, 0);
    for (who, fighter, file) in FIGHTERS {
        let place = far(&base, who);
        for mv in far_moves(file) {
            let action = presses.iter().find(|a| a.name == mv.press).unwrap_or_else(|| panic!("the export's press {}", mv.press));
            let played = play(&place, who, action, &mv);
            let label = format!("{} ({})", mv.name, mv.press);
            let mut note = |why: String| found.push((format!("{fighter:?}"), label.clone(), why));
            if played.rows.is_empty() {
                note("the move never came out".into());
                continue;
            }
            if let Some(why) = played.misread(&mv.name) {
                note(why);
            }
            match compare(&played, &mv.rows, mv.hit) {
                Ok(Outcome::Same) => same += 1,
                Ok(Outcome::LandsSooner) if mv.airborne() => sooner += 1,
                Ok(Outcome::LandsSooner) => note("it ends a frame sooner, on the ground".into()),
                Err(why) => note(why),
            }
        }
    }
    for (fighter, label, why) in &found {
        eprintln!("{fighter} {label}: {why}");
    }
    assert!(found.is_empty(), "{} differences beyond the listed one", found.len());
    eprintln!("{same} moves the same, {sooner} landing a frame sooner");
    assert_eq!(same + sooner, 108, "every far move of the two is compared");
}

/// A fix of the lifted engine's that Definitive Overhaul turns on.
#[derive(Clone, Copy, Debug)]
enum Fix {
    PositiveEdgeAttacks,
    InterruptibleWalkCycle,
    AnytimeJumpAttacks,
    BalancedRoster,
    NoFireballSlowdown,
}

/// The 1987 game with `fixes` turned on.
fn faithful_with(fixes: &[Fix]) -> MatchConfig {
    let mut rules = MatchConfig::faithful();
    let f = &mut rules.fixes;
    for fix in fixes {
        match fix {
            Fix::PositiveEdgeAttacks => f.positive_edge_attacks = true,
            Fix::InterruptibleWalkCycle => f.interruptible_walk_cycle = true,
            Fix::AnytimeJumpAttacks => f.anytime_jump_attacks = true,
            Fix::BalancedRoster => f.balanced_roster = true,
            Fix::NoFireballSlowdown => f.disable_fireball_slowdown = true,
        }
    }
    rules
}

/// Why the 1987 game plays a move otherwise than the export: the fixes
/// that, turned on in it, make the move the export's.
fn changed_by(fighter: TournamentFighter, name: &str) -> &'static [Fix] {
    use Fix::*;
    let ken = fighter == TournamentFighter::Ken;
    let forward_jump = |button: char| name.strip_prefix("fj.").is_some_and(|b| b.ends_with(button));
    match name {
        // The roster's balance changes Ryu's and Ken's cr.HK, Shoryuken
        // and j.HK, and Ken's MK and forward jump kicks.
        "cr.HK" | "SHORYUKEN" | "j.HK" => &[BalancedRoster],
        "MK" if ken => &[BalancedRoster],
        _ if ken && forward_jump('K') => &[BalancedRoster],
        // Out of a forward jump the punch comes as the button is pressed.
        _ if forward_jump('P') => &[AnytimeJumpAttacks],
        // The export's press lets go of forward before the 1987 game takes
        // the button; its walk forward is the fix's, and its fireball is
        // not slowed. Ken's is the roster's balance's too.
        "HADOKEN" if ken => &[PositiveEdgeAttacks, InterruptibleWalkCycle, NoFireballSlowdown, BalancedRoster],
        "HADOKEN" => &[PositiveEdgeAttacks, InterruptibleWalkCycle, NoFireballSlowdown],
        "TATSUMAKI" => &[PositiveEdgeAttacks, BalancedRoster],
        _ => &[],
    }
}

#[test]
fn the_1987_game_plays_ryus_and_kens_moves_as_the_export_but_where_its_fixes_change_them() {
    let Some(faithful) = versus(MatchConfig::faithful()) else { return };
    let presses = presses();
    let mut wrong = Vec::new();
    let (mut alike, mut changed) = (0, 0);
    for (who, fighter, file) in FIGHTERS {
        let place = far(&faithful, who);
        let mut fixed = std::collections::HashMap::new();
        for mv in far_moves(file) {
            let action = presses.iter().find(|a| a.name == mv.press).expect("the export's press");
            let label = format!("{fighter:?} {} ({})", mv.name, mv.press);
            // Whether the move played from `place` is the export's, and if
            // not, why.
            let agrees = |place: &PowerOnMachine| -> Result<(), String> {
                let played = play(place, who, action, &mv);
                if played.rows.is_empty() {
                    return Err("the move never came out".into());
                }
                if let Some(why) = played.misread(&mv.name) {
                    return Err(why);
                }
                match compare(&played, &mv.rows, mv.hit)? {
                    Outcome::Same => Ok(()),
                    Outcome::LandsSooner if mv.airborne() => Ok(()),
                    Outcome::LandsSooner => Err("it ends a frame sooner, on the ground".into()),
                }
            };
            let fixes = changed_by(fighter, &mv.name);
            if fixes.is_empty() {
                match agrees(&place) {
                    Ok(()) => alike += 1,
                    Err(why) => wrong.push(format!("{label}: differs in the 1987 game, with no fix to say why: {why}")),
                }
                continue;
            }
            let with = fixed
                .entry(format!("{fixes:?}"))
                .or_insert_with(|| far(&versus(faithful_with(fixes)).expect("the ROM set"), who));
            match (agrees(&place), agrees(with)) {
                (Err(_), Ok(())) => changed += 1,
                (Ok(()), _) => wrong.push(format!("{label}: listed as changed by {fixes:?}, but the 1987 game plays it as the export")),
                (Err(_), Err(why)) => wrong.push(format!("{label}: {fixes:?} do not make it the export's: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    eprintln!("{alike} moves alike in the 1987 game, {changed} changed by the fixes");
    assert_eq!(alike + changed, 108, "every far move of the two is compared");
}

