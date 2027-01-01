//! Side by side (CT6, ADR-0051): the old engine (the translation) and the
//! lifted engine play the same scripted situation, and what happens is
//! compared by event, not frame by frame. Each side's sub-HP is the one
//! thing compared on every frame (below).
//!
//! A situation names its fighters, style, preset and fixes, and the presses each
//! side makes, by frame. Neither engine sets a fighter's place, so a
//! situation reaches its places by the presses it scripts from the round's
//! own start. Frames count from each engine's first frame of the fight with
//! P1 in his stance.
//!
//! Both engines are read the same way, from what each shows on every frame:
//! the fighters' health, and the sub-HP of each seated in a style, the move
//! each is in, whether he is knocked out, the sound commands written, and
//! whether the fight goes on. The events come from those alone, so neither
//! engine is read through anything the other lacks:
//! - damage: a fighter's health falls, by how much;
//! - a guard: the guard sound is written, given to the side in a guard move;
//! - a hit: a fighter goes into a hit reaction, and which one;
//! - a knockout: a fighter is knocked out (in 1987 every knockdown is one);
//! - the round's end: the fight stops, won by the side with more health,
//!   weighed in sub-HP while both are seated in a style, as both engines'
//!   judges weigh a time over. It is read as the fight stops, before either
//!   judge names the winner.
//!
//! Each side's sub-HP, where a style seated keeps his health in it
//! (ADR-0065), is compared on every frame besides: the two engines seat the
//! same and keep the same sub-HP, or the situation fails at the first frame
//! they do not. A sub-HP difference is not an event, and no line of the
//! list covers one.

use std::collections::BTreeMap;
use std::fmt;

use lifted_engine::config::{MatchConfig as LiftedConfig, Preset as LiftedPreset};

use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine as Lifted;
use lifted_engine::read::Place;
use serde::Deserialize;
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::data_bank::DataBank;
use sf_engine::fair_cpu::FIGHT_LOOP;
use sf_engine::front::cabinet::{flow_position, Players};
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::roster::PlayMode;
use sf_video::romset::Assets;

/// The one style a situation can name: the 1987 game's. Neither engine is
/// given a style to seat, and so both seat each fighter in the SF1+ style
/// under Definitive Overhaul, and under Custom with the balanced roster, and
/// none under the other presets (ADR-0063, ADR-0065).
pub const STYLE: &str = "Arcade1987 / Standard";
/// The guard sound's command (the 1987 hit code's, on a guarded contact).
const GUARD_SOUND: u8 = 0x08;
/// The guard moves, standing and crouching.
const GUARDS: [u8; 2] = [4, 8];
/// The hit reactions, live (`0x30..=0x3f`) and knocked out (`0x40..`).
const REACTION: u8 = 0x30;
/// The game flow's step on the frame of a knockout (`0x3eb28`), after the
/// fight loop: the fight's scene is still on, as the lifted read model
/// counts it.
const KO_START: u32 = 0x3eb28;
/// P1's stance, the move each engine's count of frames starts in.
const STANCE: u8 = 1;
/// Frames either engine may take to reach the fight with P1 in his stance.
const REACH: u32 = 3_000;

/// A side of the fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Side {
    P1,
    P2,
}

impl Side {
    fn index(self) -> usize {
        self as usize
    }
}

/// A stick direction, by the side's own facing at the round's start: P1
/// faces right, P2 left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stick {
    Forward,
    Back,
    Down,
    Up,
}

/// The six attack buttons, in the machines' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Button {
    LP,
    MP,
    HP,
    LK,
    MK,
    HK,
}

/// What a side holds from frame `from` up to, not including, frame `to`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Press {
    pub side: Side,
    pub from: u32,
    pub to: u32,
    #[serde(default)]
    pub stick: Vec<Stick>,
    #[serde(default)]
    pub buttons: Vec<Button>,
}

/// One scripted situation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Situation {
    pub name: String,
    /// P1's fighter, then P2's.
    pub fighters: [String; 2],
    pub style: String,
    /// The ruleset preset, by the key both engines read it by.
    pub preset: String,
    /// Fixes set over the preset, by name: each engine's setting of the
    /// same name.
    #[serde(default)]
    pub fixes: BTreeMap<String, String>,
    /// Frames played, at most: the run stops early when the round ends.
    pub frames: u32,
    pub presses: Vec<Press>,
    /// What the situation is written to show: every event both engines
    /// show, each on its frame, and no other.
    pub expect: Vec<Expected>,
}

/// An event a situation is written to show, as it reads, on its frame.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub frame: u32,
    pub event: String,
}

impl Situation {
    /// Both sides' sticks (right, left, down, up) and buttons at `frame`.
    fn inputs(&self, frame: u32) -> [PlayerInputs; 2] {
        let mut inputs = [PlayerInputs::default(); 2];
        for press in self.presses.iter().filter(|p| (p.from..p.to).contains(&frame)) {
            let held = &mut inputs[press.side.index()];
            let (ahead, behind) = if press.side == Side::P1 { (0, 1) } else { (1, 0) };
            for stick in &press.stick {
                let at = match stick {
                    Stick::Forward => ahead,
                    Stick::Back => behind,
                    Stick::Down => 2,
                    Stick::Up => 3,
                };
                held.directions[at] = true;
            }
            for &button in &press.buttons {
                held.buttons[button as usize] = true;
            }
        }
        inputs
    }

    /// Why both engines cannot play it, if they cannot: the lifted engine's
    /// versus start plays Ryu against Ken alone, and a situation can name no
    /// style but [`STYLE`].
    fn refusal(&self) -> Option<String> {
        if self.fighters != ["Ryu", "Ken"] {
            return Some(format!("{}: only Ryu against Ken plays on both engines, not {:?}", self.name, self.fighters));
        }
        if self.style != STYLE {
            return Some(format!("{}: only {STYLE} plays on both engines", self.name));
        }
        None
    }

    /// Each engine's match: its preset, with the fixes set over it.
    fn configs(&self) -> Result<(MatchConfig, LiftedConfig), String> {
        let named = |why: String| format!("{}: {why}", self.name);
        let mut old = MatchConfig::from_preset(RulesetPreset::from_str_name(&self.preset).map_err(named)?);
        let mut lifted = LiftedConfig::from_preset(LiftedPreset::from_name(&self.preset).map_err(named)?);
        for (fix, value) in &self.fixes {
            old.set_field_by_name(fix, value).map_err(|why| named(format!("the old engine: {why}")))?;
            lifted.set_field_by_name(fix, value).map_err(|why| named(format!("the lifted engine: {why}")))?;
        }
        Ok((old, lifted))
    }
}

/// What happened, on a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Damage { on: Side, amount: u16 },
    Guard { on: Option<Side> },
    Hit { on: Side, reaction: u8 },
    KnockedOut { on: Side },
    RoundOver { winner: Option<Side> },
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Damage { on, amount } => write!(f, "{on:?} takes {amount} damage"),
            Event::Guard { on: Some(on) } => write!(f, "{on:?} guards"),
            Event::Guard { on: None } => write!(f, "a guard, with no one side alone in a guard move"),
            Event::Hit { on, reaction } => write!(f, "{on:?} is hit (reaction {reaction:#04x})"),
            Event::KnockedOut { on } => write!(f, "{on:?} is knocked out"),
            Event::RoundOver { winner: Some(w) } => write!(f, "the round ends, won by {w:?}"),
            Event::RoundOver { winner: None } => write!(f, "the round ends in a draw"),
        }
    }
}

/// What an engine shows on a frame, read the same way from both.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Look {
    health: [u16; 2],
    /// Each side's sub-HP, if he is seated in a style.
    sub_hp: [Option<u16>; 2],
    slot: [u8; 2],
    knocked_out: [bool; 2],
    sounds: Vec<u8>,
    fighting: bool,
}

/// The events between one look and the next.
fn events(before: &Look, now: &Look) -> Vec<Event> {
    let mut out = Vec::new();
    for side in [Side::P1, Side::P2] {
        let i = side.index();
        if now.health[i] < before.health[i] {
            out.push(Event::Damage { on: side, amount: before.health[i] - now.health[i] });
        }
        if now.slot[i] >= REACTION && before.slot[i] < REACTION {
            out.push(Event::Hit { on: side, reaction: now.slot[i] });
        }
        if now.knocked_out[i] && !before.knocked_out[i] {
            out.push(Event::KnockedOut { on: side });
        }
    }
    if now.sounds.contains(&GUARD_SOUND) {
        let guarding: Vec<Side> = [Side::P1, Side::P2].into_iter().filter(|s| GUARDS.contains(&now.slot[s.index()])).collect();
        out.push(Event::Guard { on: (guarding.len() == 1).then(|| guarding[0]) });
    }
    if before.fighting && !now.fighting {
        let [a, b] = match now.sub_hp {
            [Some(a), Some(b)] => [a, b],
            _ => now.health,
        };
        out.push(Event::RoundOver { winner: (a != b).then_some(if a > b { Side::P1 } else { Side::P2 }) });
    }
    out
}

/// An engine playing a situation.
trait Plays {
    fn look(&self) -> Look;
    fn step(&mut self, inputs: [PlayerInputs; 2]);
}

/// The old engine: the translation's versus fight.
struct OldFight<'a> {
    fight: Fight,
    assets: &'a Assets,
}

impl<'a> OldFight<'a> {
    fn start(assets: &'a Assets, mut config: MatchConfig) -> Result<Self, String> {
        config.roster.mode = PlayMode::Versus;
        let setup = FightSetup { kind: FightKind::Local, players: Players::Two, config, dsw1: FightDips::DSW1, dsw2: FightDips::default().dsw2() };
        // Its throws are in its data bank: Ryu's and Ken's from their ROM
        // poses alone, as the lifted engine's ROM gives them (ADR-0059).
        let bank = config.toggles.throws.then(|| std::sync::Arc::new(DataBank::build(&assets.maincpu, &[])));
        let fight = Fight::start_banked(&assets.maincpu, setup, Some(0), None, bank).map_err(|e| format!("the old engine's fight did not start: {e:?}"))?;
        let mut old = OldFight { fight, assets };
        for _ in 0..REACH {
            if old.look().fighting && old.fight.fight_read().fighters[0].move_id == STANCE {
                return Ok(old);
            }
            old.step([PlayerInputs::default(); 2]);
        }
        Err("the old engine did not reach the fight".into())
    }
}

impl Plays for OldFight<'_> {
    fn look(&self) -> Look {
        let read = self.fight.fight_read();
        let [a, b] = &read.fighters;
        // A side is seated where his full sub-HP is set.
        let sub_hp = self.fight.machine().era_fighters().each_ref().map(|f| (f.max_sub_hp != 0).then_some(f.sub_hp));
        Look {
            health: [a.health, b.health],
            sub_hp,
            slot: [a.move_id, b.move_id],
            knocked_out: [a.knocked_out(), b.knocked_out()],
            sounds: self.fight.machine().latch_writes().iter().map(|w| w.value).collect(),
            fighting: [FIGHT_LOOP, KO_START].contains(&flow_position(self.fight.machine())),
        }
    }

    fn step(&mut self, [p1, p2]: [PlayerInputs; 2]) {
        self.fight.step(self.assets, p1, p2, false);
    }
}

/// The lifted engine's direct versus start.
struct LiftedFight(Lifted);

impl LiftedFight {
    fn start(rom: &[u8], config: LiftedConfig) -> Result<Self, String> {
        use lifted_engine::direct::{Country, DirectStart, Players};
        let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
        let machine = Lifted::start_fight(rom.to_vec(), lifted_engine::tasks::Io::idle(), config, &start)
            .ok_or("the lifted engine did not reach the fight")?;
        let mut lifted = LiftedFight(machine);
        for _ in 0..REACH {
            if lifted.look().fighting && lifted.0.read().player(PlayerId::P1).is_some_and(|p| p.current_move.slot == STANCE) {
                return Ok(lifted);
            }
            lifted.step([PlayerInputs::default(); 2]);
        }
        Err("the lifted engine did not reach P1's stance".into())
    }
}

impl Plays for LiftedFight {
    fn look(&self) -> Look {
        let read = self.0.read();
        let player = |who| read.player(who).expect("both are in the fight");
        let (a, b) = (player(PlayerId::P1), player(PlayerId::P2));
        Look {
            health: [a.health, b.health],
            sub_hp: [a.sub_hp, b.sub_hp],
            slot: [a.current_move.slot, b.current_move.slot],
            knocked_out: [a.knocked_out, b.knocked_out],
            sounds: self.0.latch_writes().iter().map(|w| w.value).collect(),
            fighting: read.place == Place::Fight,
        }
    }

    fn step(&mut self, [p1, p2]: [PlayerInputs; 2]) {
        let m = &mut self.0;
        let [r, l, d, u] = p1.directions;
        m.set_p1_direction(r, l, d, u);
        let [r, l, d, u] = p2.directions;
        m.set_p2_direction(r, l, d, u);
        m.set_p1_buttons(p1.buttons);
        m.set_p2_buttons(p2.buttons);
        m.step();
    }
}

/// One of the two engines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Old,
    Lifted,
}

/// An event one engine showed on a frame and the other did not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parting {
    pub situation: String,
    pub frame: u32,
    pub event: Event,
    pub only_on: Engine,
}

impl fmt::Display for Parting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (on, not) = match self.only_on {
            Engine::Old => ("the old engine", "the lifted engine"),
            Engine::Lifted => ("the lifted engine", "the old engine"),
        };
        write!(f, "{}, frame {}: on {on}, {}; not on {not}", self.situation, self.frame, self.event)
    }
}

/// The first frame of a situation on which the two engines' sub-HP differ,
/// and each one's, P1's and P2's, `None` for a side seated in no style. It
/// is not an event, and no line of the list covers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubHpDifference {
    pub frame: u32,
    pub old: [Option<u16>; 2],
    pub lifted: [Option<u16>; 2],
}

/// A situation as played on both engines.
#[derive(Debug)]
pub struct Played {
    /// Each frame's events, as both engines showed them.
    pub shared: Vec<(u32, Event)>,
    /// The events only one engine showed.
    pub partings: Vec<Parting>,
    /// Where the two engines' sub-HP first differ, if they do.
    pub sub_hp: Option<SubHpDifference>,
}

/// A change made to one engine's presses, for a negative control.
pub type Tamper = fn(Engine, u32, &mut [PlayerInputs; 2]);

/// Play `situation` on both engines and compare what happened by event.
pub fn play(situation: &Situation, assets: &Assets, tamper: Option<Tamper>) -> Result<Played, String> {
    if let Some(why) = situation.refusal() {
        return Err(why);
    }
    let (old_config, lifted_config) = situation.configs()?;
    let mut old = OldFight::start(assets, old_config)?;
    let mut lifted = LiftedFight::start(&assets.maincpu, lifted_config)?;
    let (mut old_look, mut lifted_look) = (old.look(), lifted.look());
    let mut played = Played { shared: Vec::new(), partings: Vec::new(), sub_hp: None };
    for frame in 0..situation.frames {
        let inputs = situation.inputs(frame);
        let (mut old_in, mut lifted_in) = (inputs, inputs);
        if let Some(tamper) = tamper {
            tamper(Engine::Old, frame, &mut old_in);
            tamper(Engine::Lifted, frame, &mut lifted_in);
        }
        old.step(old_in);
        lifted.step(lifted_in);
        let (old_now, lifted_now) = (old.look(), lifted.look());
        if played.sub_hp.is_none() && old_now.sub_hp != lifted_now.sub_hp {
            played.sub_hp = Some(SubHpDifference { frame, old: old_now.sub_hp, lifted: lifted_now.sub_hp });
        }
        let (mut on_old, mut on_lifted) = (events(&old_look, &old_now), events(&lifted_look, &lifted_now));
        on_old.sort();
        on_lifted.sort();
        for event in &on_old {
            if on_lifted.contains(event) {
                played.shared.push((frame, *event));
            } else {
                played.partings.push(Parting { situation: situation.name.clone(), frame, event: *event, only_on: Engine::Old });
            }
        }
        for event in on_lifted.iter().filter(|e| !on_old.contains(e)) {
            played.partings.push(Parting { situation: situation.name.clone(), frame, event: *event, only_on: Engine::Lifted });
        }
        let over = !old_now.fighting && !lifted_now.fighting;
        (old_look, lifted_look) = (old_now, lifted_now);
        if over {
            break;
        }
    }
    Ok(played)
}

/// The situations, and the written list of the events one engine is meant
/// to show and the other not, with each one's reason.
const SITUATIONS: &str = "docs/reference/side-by-side/situations.json";
const INTENDED: &str = "docs/reference/side-by-side/intended-differences.json";

/// A file of the repository, read as JSON.
fn load<T: serde::de::DeserializeOwned>(file: &str) -> T {
    let path = crate::root().join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every situation in the set.
pub fn situations() -> Vec<Situation> {
    load(SITUATIONS)
}

/// A listed parting: on `frame` of `situation`, `event` (as it reads) is on
/// `only_on` alone, for `reason`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listed {
    pub situation: String,
    pub frame: u32,
    pub event: String,
    pub only_on: Engine,
    pub reason: String,
}

impl Listed {
    fn covers(&self, p: &Parting) -> bool {
        self.situation == p.situation && self.frame == p.frame && self.only_on == p.only_on && self.event == p.event.to_string()
    }
}

/// The written list of intended partings.
pub fn intended() -> Vec<Listed> {
    load(INTENDED)
}

/// What a situation's partings fail on against `list`: each parting the
/// list does not cover, each of the situation's listed ones not found (a
/// stale line), and the first frame the two engines' sub-HP differ, which
/// no line covers, named.
pub fn failures(situation: &str, played: &Played, list: &[Listed]) -> Vec<String> {
    let mut out: Vec<String> = played.partings.iter().filter(|p| !list.iter().any(|l| l.covers(p))).map(ToString::to_string).collect();
    if let Some(SubHpDifference { frame, old, lifted }) = &played.sub_hp {
        out.push(format!("{situation}, frame {frame}: the sub-HP of P1 and P2 are {old:?} on the old engine and {lifted:?} on the lifted engine"));
    }
    for listed in list.iter().filter(|l| l.situation == situation) {
        if !played.partings.iter().any(|p| listed.covers(p)) {
            out.push(format!("{situation}, frame {}: the listed parting is not found ({}): {}", listed.frame, listed.event, listed.reason));
        }
    }
    out
}

/// Where what both engines showed is not what `situation` is written to
/// show: each written event they did not show together, and each event
/// they showed that it does not name, named.
pub fn off_script(situation: &Situation, played: &Played) -> Vec<String> {
    let shown = |e: &Expected| played.shared.iter().any(|(frame, event)| *frame == e.frame && event.to_string() == e.event);
    let written = |frame: u32, event: &Event| situation.expect.iter().any(|e| e.frame == frame && e.event == event.to_string());
    let missing = situation.expect.iter().filter(|e| !shown(e)).map(|e| format!("{}, frame {}: {} is not shown by both", situation.name, e.frame, e.event));
    let unwritten = played.shared.iter().filter(|(frame, event)| !written(*frame, event)).map(|(frame, event)| format!("{}, frame {frame}: {event}, which it is not written to show", situation.name));
    missing.chain(unwritten).collect()
}
