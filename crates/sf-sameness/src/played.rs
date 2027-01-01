//! The fighters' moves as played on the lifted engine, read through its
//! read model alone, against the export's play of them: Ryu's and Ken's
//! (SM2), and the ten's as the bank builds them (ADR-0064).
//!
//! The export played each press in each of the translation's styles, the
//! Arcade 1987 style and the SF1+ one among them, under Definitive
//! Overhaul, against a standing Ryu, from a far place. Here the same
//! presses are played in a versus fight, Ryu as P1 and Ken as P2
//! ([`versus`]), or one of the ten as P1 against Ken ([`seated`]), under the
//! rules the style was played under ([`arcade1987_style_rules`] for the
//! 1987 style, [`sf1plus_style_rules`] for the SF1+ one), each from the
//! export's far place. Each move is compared game frame by game frame:
//! the push box, the two hurtboxes, the attack box while it is live, and
//! invulnerability. The read model must name the move and count its
//! frames from 1 on every frame.
//!
//! The close place is not compared: there every move hits a Ryu here played
//! by Ken. Where the export's far move hit (Ryu's and Ken's fireballs,
//! hurricane kicks and forward jump kicks, of which the SF1+ style's hit
//! only where a motion enters them, and those of the ten's that reach as
//! far), the hit spends the attack at a frame that hangs on where the
//! defender stands, and `agree` allows that.

use crate::difference::{Difference, Field, Named};
use crate::export::Export;
use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::FighterData;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{BodyBox, Place, PlayerReading, TournamentFighter};
use lifted_engine::tasks::Io;
use serde_json::Value;
use sf_engine::combo_search;
use sf_engine::route_book::{self, Action, Pad, LEFT, RIGHT, UP};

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
pub struct Row {
    push: [i64; 4],
    tight: [i64; 4],
    loose: [i64; 4],
    attack: Option<[i64; 4]>,
    invulnerable: bool,
}

impl Row {
    /// The first of a row's boxes in which it and `other` differ, by name,
    /// with each one's.
    fn parting(&self, other: &Row) -> (&'static str, String, String) {
        let fields = [
            ("push", format!("{:?}", self.push), format!("{:?}", other.push)),
            ("tight", format!("{:?}", self.tight), format!("{:?}", other.tight)),
            ("loose", format!("{:?}", self.loose), format!("{:?}", other.loose)),
            ("attack", format!("{:?}", self.attack), format!("{:?}", other.attack)),
            ("invulnerable", self.invulnerable.to_string(), other.invulnerable.to_string()),
        ];
        let (name, ours, theirs) = fields.into_iter().find(|(_, a, b)| a != b).unwrap_or(("attack", String::new(), String::new()));
        (name, ours, theirs)
    }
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
    for f in frames.as_array().expect("frames") {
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
    /// Where and why the read model does not name `name` or count its
    /// frames from 1 on every frame, if it does not: the game frame, from 1.
    fn misread(&self, name: &str) -> Option<(usize, String)> {
        if self.frames.first() != Some(&Some(1)) || self.frames.contains(&None) {
            let at = if self.frames.first() != Some(&Some(1)) { 0 } else { self.frames.iter().position(Option::is_none).unwrap_or(0) };
            return Some((at + 1, format!("the read model counts its frames {:?}", self.frames)));
        }
        let at = self.names.iter().position(|&n| n != Some(name))?;
        Some((at + 1, format!("the read model names it {:?}", self.names[at])))
    }
}

/// Play `action` from `base` and read `who` each frame, keeping the first
/// move of `mv`'s slot and strength from its first frame to its last. Its
/// strength is read on its first frame as the export reads it, through the
/// 1987 game's levels (its `combo::level`), so a throw, for which nothing
/// sets one, is light; the move goes on while its slot and the strength it
/// began with do.
fn play(base: &PowerOnMachine, who: PlayerId, action: &Action, mv: &FarMove) -> Played {
    let mut m = base.clone();
    let pads = script(action);
    let mut played = Played { rows: Vec::new(), frames: Vec::new(), names: Vec::new(), struck: Vec::new() };
    let mut began_with = None;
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
        let begins = || now.slot >= FIRST_ACTION && sf_engine::combo::level(now.strength) == mv.strength;
        let goes_on = began_with.map_or_else(begins, |strength| now.strength == strength);
        if now.slot == mv.slot && goes_on {
            began_with.get_or_insert(now.strength);
            played.rows.push(row(p));
            played.frames.push(now.frame);
            played.names.push(now.name);
            // The defender, who is given no input, loses health or leaves
            // what it was doing only when it is struck.
            played.struck.push(defender(&m) != before);
        } else if began_with.is_some() {
            break;
        }
    }
    played
}

/// The rules the export's 1987 style was played under: the SF1+ style's
/// ([`sf1plus_style_rules`]) less what the translation's 1987 seat turns
/// off: true combos, cancels, throws and positive edge's attacks on the
/// press. That seat leaves positive edge's other half, the strengths
/// forgotten in recovery or stun, to the configuration; the lifted engine
/// has one switch for both, off here (either way passes, ADR-0064). Under
/// both rules the lifted engine seats each fighter in the SF1+ style, the
/// balanced roster being on, and a seat changes nothing the check compares
/// (ADR-0065).
pub fn arcade1987_style_rules() -> MatchConfig {
    let mut rules = sf1plus_style_rules();
    rules.set_positive_edge_attacks(false);
    rules.set_true_combos(false);
    rules.set_cancels(false);
    rules.set_throws(false);
    rules
}

/// The rules the export's SF1+ style was played under: Definitive
/// Overhaul's, each fix of it the lifted engine has, as the host passes
/// them. The SF1+ seat plays true combos, cancels, throws and positive edge
/// as configured, where the 1987 seat turns off the first three and
/// positive edge's attacks on the press ([`arcade1987_style_rules`]).
pub fn sf1plus_style_rules() -> MatchConfig {
    sf_host::lifted::rules_for(&sf_engine::config::MatchConfig::definitive())
}

/// A versus fight, Ryu as P1 and Ken as P2, under `rules`, as it stands a
/// second into the first round.
pub fn versus(rules: MatchConfig) -> Option<PowerOnMachine> {
    let mut m = PowerOnMachine::new(crate::rom()?).with_match_config(rules);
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

/// A versus fight begun directly, `data`'s fighter as P1 against the
/// ROM's Ken as P2, under `rules`, settled as [`versus`] settles it, if the
/// ROM set is here. Ken stands in for the export's Ryu, as he does for
/// Ryu's moves in [`versus`]: a seat starts where its table starts, and the
/// ROM's Ryu starts on P1's side.
pub fn seated(rules: MatchConfig, data: FighterData) -> Option<PowerOnMachine> {
    const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    let fighter = data.fighter;
    let seats = [Some(Seat::Given(Box::new(data))), None];
    let mut m = PowerOnMachine::start_fight_with(crate::rom()?, Io::idle(), rules, &VERSUS, seats).expect("the fight begins");
    for _ in 0..SETTLE {
        m.step();
    }
    let read = m.read();
    assert_eq!(read.player(PlayerId::P1).and_then(|p| p.fighter), fighter, "the fighter given is P1");
    assert_eq!(read.player(PlayerId::P2).and_then(|p| p.fighter), Some(TournamentFighter::Ken));
    Some(m)
}

/// The other of the two in the fight.
fn other(who: PlayerId) -> PlayerId {
    if who == PlayerId::P1 {
        PlayerId::P2
    } else {
        PlayerId::P1
    }
}

/// Which side plays `fighter`: Ken's, P2, where [`versus`] seats him, and
/// every other fighter's P1, there and in [`seated`].
pub fn side(fighter: TournamentFighter) -> PlayerId {
    match fighter {
        TournamentFighter::Ken => PlayerId::P2,
        _ => PlayerId::P1,
    }
}

/// From the attacker's middle to the near edge of the other's loose
/// hurtbox, as the export measures it.
fn gap(m: &PowerOnMachine, who: PlayerId) -> i16 {
    let read = m.read();
    let (me, foe) = (read.player(who).expect("the attacker"), read.player(other(who)).expect("the other"));
    let near = foe.on_screen(foe.boxes.loose);
    if who == PlayerId::P1 {
        near.left - me.x
    } else {
        me.x - near.right
    }
}

/// The export's far place for `fighter` (its `combo_search::opening` and
/// `route_book::from_opening` for a jump-in): walked in until the gap stops
/// closing, then stepped back until it is 70 pixels wider.
pub fn far(base: &PowerOnMachine, fighter: TournamentFighter) -> PowerOnMachine {
    let who = side(fighter);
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

/// The specials that leave the ground: Ryu's and Ken's Shoryuken and
/// Tatsumaki, and the ten's that the bank describes leaving it (Geki's
/// hop and throw, Joe's spring into a rising punch and his hop in place,
/// Mike's Iron Upper, Gen's Gekiro, Birdie's flying headbutt, Eagle's
/// leaping stick strike, Adon's Rising Jaguar and Jaguar Kick, Sagat's
/// leaping knee). Neither the export nor the read model says whether a
/// fighter is off the ground.
const AIRBORNE_SPECIALS: [&str; 12] = [
    "SHORYUKEN",
    "TATSUMAKI",
    "SHURIKEN",
    "DYNAMITE STRAIGHT",
    "ROLLING SOBAT",
    "IRON UPPER",
    "GEKIRO",
    "BULL HEAD",
    "ST. ANDREW'S GREEN",
    "RISING JAGUAR",
    "JAGUAR KICK",
    "TIGER KNEE",
];

/// A move of a fighter's style that the export played from its far place.
pub struct FarMove {
    /// The export's press, by name.
    pub press: String,
    /// The move's name, its slot in the fighter's table, and its strength.
    pub name: String,
    pub slot: u8,
    pub strength: u8,
    /// The name the read model gives the move: the plainest of the names
    /// the style's plays of its slot and strength carry. The export names
    /// a play the registry does not name by its plainest press, so a jump's
    /// attack that a motion enters is `fj.214+LK` where the move is the
    /// jump's `fj.LK`.
    read_as: String,
    /// It hit, or was guarded by, the export's defender.
    hit: bool,
    /// The export's rows, a row for each game frame.
    rows: Vec<Row>,
}

impl FarMove {
    /// A move in the air: a jump's attack, by the name the read model gives
    /// it (Adon's `[2]8+HK` is his jump's `j.HK`), or a special that
    /// leaves the ground, by its name (ADR-0064).
    fn airborne(&self) -> bool {
        ["j.", "fj.", "bj."].iter().any(|jump| self.read_as.starts_with(jump)) || AIRBORNE_SPECIALS.contains(&self.read_as.as_str())
    }
}

/// The moves of `fighter` in `style` the export played from its far
/// place.
pub fn far_moves(fighter: TournamentFighter, style: &str) -> Vec<FarMove> {
    let export = Export::of(fighter);
    let style = export.style(style).unwrap_or_else(|| panic!("{fighter:?}: the export has no style {style}"));
    let plays: Vec<&Value> = export.plays(style).collect();
    let mut out = Vec::new();
    for mv in &plays {
        let Some(far) = mv["inputs"].as_array().expect("inputs").iter().filter_map(Value::as_str).find_map(|i| i.strip_suffix(" (far)")) else {
            continue;
        };
        let read_as = plays
            .iter()
            .filter(|m| m["slot"] == mv["slot"] && m["strength"] == mv["strength"])
            .filter_map(|m| m["name"].as_str())
            .min_by_key(|name| plainness(name))
            .expect("the move's own name");
        out.push(FarMove {
            press: far.to_owned(),
            name: mv["name"].as_str().expect("name").to_owned(),
            slot: mv["slot"].as_u64().expect("slot") as u8,
            strength: mv["strength"].as_u64().expect("strength") as u8,
            read_as: read_as.to_owned(),
            hit: mv.get("on_hit").is_some() || mv.get("on_block").is_some(),
            rows: expected(export.frames(mv["frames"].as_str().expect("frames name"))),
        });
    }
    out
}

/// How plain a press is, plainest first, as the export ranks them (its
/// `plainness`): no charge, no one-frame motion, fewest keys.
fn plainness(press: &str) -> (bool, bool, usize, &str) {
    (press.contains('['), press.contains(" 1f"), press.len(), press)
}

/// Whether two frames agree. Where the export's move hit, the hit spent
/// its attack at a frame that hangs on where the defender stood, so there
/// an attack box may be gone on either side; where both have one, it must
/// be the same. ([`compare_rows`] holds the attack to coming out on the
/// same frame, or to striking the defender there.)
fn agree(a: &Row, b: &Row, hit: bool) -> bool {
    let spent = hit && (a.attack.is_none() || b.attack.is_none());
    Row { attack: None, ..a.clone() } == Row { attack: None, ..b.clone() } && (spent || a.attack == b.attack)
}

/// How `played` compares with the export's `mv`, if it differs.
fn compare_rows(played: &Played, mv: &FarMove, this: &Named) -> Option<Difference> {
    let (want, hit) = (&mv.rows[..], mv.hit);
    let got = &played.rows[..];
    // The attack comes out on the export's frame; or, where the export's
    // hit, it strikes the defender on that frame, which spends it before
    // the frame is read.
    let first_attack = |rows: &[Row]| rows.iter().position(|r| r.attack.is_some());
    let (here, there) = (first_attack(got), first_attack(want));
    let spent_at_once = hit && there.is_some_and(|w| here.is_none_or(|h| h > w) && played.struck.get(w) == Some(&true));
    if here != there && !spent_at_once {
        let at = |f: Option<usize>| f.map_or("never".to_owned(), |i| format!("game frame {}", i + 1));
        let first = here.into_iter().chain(there).min().map(|i| i + 1);
        return Some(this.differs(Field::Played, first, format!("attack out on {}", at(here)), format!("attack out on {}", at(there))));
    }
    let alike = |a: &[Row], b: &[Row]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| agree(x, y, hit));
    if alike(got, want) {
        return None;
    }
    if let Some((last, before)) = want.split_last() {
        if alike(got, before) && got.last().is_some_and(|g| agree(g, last, hit)) {
            let field = if mv.airborne() { Field::LandsSoonerInTheAir } else { Field::LandsSoonerOnTheGround };
            return Some(this.differs(field, Some(got.len() + 1), format!("{} game frames", got.len()), format!("{} game frames", want.len())));
        }
    }
    Some(match got.iter().zip(want).position(|(x, y)| !agree(x, y, hit)) {
        Some(i) => {
            let (name, ours, theirs) = got[i].parting(&want[i]);
            this.differs(Field::Played, Some(i + 1), format!("{name} {ours}"), format!("{name} {theirs}"))
        }
        None => {
            let first = got.len().min(want.len()) + 1;
            this.differs(Field::Played, Some(first), format!("{} game frames", got.len()), format!("{} game frames", want.len()))
        }
    })
}

/// A move played and compared: how it differs from the export's, if it
/// does. A misread and a box that differs are both kept.
pub struct Compared {
    pub differences: Vec<Difference>,
}

/// Play `mv` of `fighter` from `place` and compare it with the export's
/// play of it in `style`.
pub fn compare(place: &PowerOnMachine, fighter: TournamentFighter, style: &str, mv: &FarMove) -> Compared {
    let action = presses().into_iter().find(|a| a.name == mv.press).unwrap_or_else(|| panic!("the export's press {}", mv.press));
    let played = play(place, side(fighter), &action, mv);
    let name = if mv.press == mv.name { mv.name.clone() } else { format!("{}, pressed {}", mv.name, mv.press) };
    let this = Named { fighter, style: style.to_owned(), slot: mv.slot, name: Some(name) };
    if played.rows.is_empty() {
        let differences = vec![this.differs(Field::NeverCameOut, None, "no move".into(), "the move".into())];
        return Compared { differences };
    }
    let misread = played.misread(&mv.read_as).map(|(at, why)| this.differs(Field::Reading, Some(at), why, "the move named, from frame 1".into()));
    Compared { differences: misread.into_iter().chain(compare_rows(&played, mv, &this)).collect() }
}

/// Every far move of `fighter`'s the export played in `style`, played on
/// `base` from his far place and compared.
pub fn compare_far(base: &PowerOnMachine, fighter: TournamentFighter, style: &str) -> Vec<Compared> {
    let place = far(base, fighter);
    far_moves(fighter, style).iter().map(|mv| compare(&place, fighter, style, mv)).collect()
}
