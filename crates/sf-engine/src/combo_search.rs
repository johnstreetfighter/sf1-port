//! The combo searcher (CA2, `#371`; spec `#369`, ADR-0034): from saved
//! moments where a hit can land, it tries every press the frame data
//! allows at every timing, runs each branch in the real engine from the
//! saved moment, and keeps the routes that hold the opponent in hitstun.
//! A developer tool (`crates/sf-host/examples/combo_search.rs`): nothing in
//! a fight runs it.
//!
//! **Any fighter, any style.** A [`Subject`] is a roster fighter (a bonus
//! challenger such as Evil Ryu or M. Bison as well as the twelve) in an era
//! style. Nothing here knows any fighter's moves: the presses are every
//! normal, motion, charge release and button set ([`route_book::ground_actions`]),
//! and a press counts only if the engine shows it doing something. The
//! defender is Ryu, in the attacker's style where he has it, otherwise in
//! SF6.
//!
//! **Moments** ([`Moment`]): midscreen or in the corner (the defender
//! walked back to the wall, on any stage); a ground hit with the fighters
//! walked in until they touch or placed [`APART`] (the attacker moved in
//! the saved state, as the combo trials' tests place him: a fighter who
//! walks in close may be too close for a light attack to reach), a jump-in
//! from a step back, or a punish of a guarded sweep (the route book's
//! positions, [`route_book::from_opening`]); against a standing or a
//! crouching defender; with both meters full once, or empty (skipped for a
//! style with no meter, which plays the same either way). Some routes
//! combo only in the corner, where the defender cannot be pushed away.
//!
//! **The search** ([`search`]) is breadth first, up to [`MAX_STEPS`]
//! presses, each at every wait from the end of the last press to well
//! after its hit. Before any engine run, a **frame-data pass** prunes the
//! waits that cannot continue the combo: one run with the pad left alone
//! shows, frame by frame, whether the attacker could act (free, or about
//! to be, within the recovery buffer), whether a cancel window is open,
//! and whether the defender is still in hitstun. A press whose button
//! falls where none of that holds is not run ([`Budget::prune`]; a test
//! shows the pruned search keeps every route the full one does). A branch
//! is kept while every hit carries the engine's own combo count on.
//!
//! **What a route records** ([`Found`]): its steps as pad scripts, with
//! each wait's window (the waits that still land every hit, one step at a
//! time); the moves its hits came from, with their strengths; hits,
//! damage, meters spent and gained, carry, knockdown; and its
//! [`Timings`] and [`Label`]: human-capable, or machine-only with what
//! makes it so, against a [`HumanModel`] kept as data
//! (`tools/combo_search/human-model.json`; the maintainer sets its numbers,
//! `#371`, 2026-12-15). Every route is kept whatever its label.
//!
//! **Scoring** ([`Found::rank`]): by payoff (damage, then a knockdown, then
//! carry, then less meter spent), and at equal payoff the easier route
//! first (fewer tight windows, then the simpler input: no motion, a slower
//! motion, fewer pad frames; then the widest tightest window).
//!
//! **Determinism.** Each moment is searched on its own thread in a fixed
//! order, and results are put back in moment order, so a search repeats
//! exactly.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::config::MatchConfig;
use crate::data_bank::DataBank;
use crate::era::{Loadout, Revision, StylePick};
use crate::fight_reader::FIGHTER_SLOTS;
use crate::fighter::{P1_STRUCT, P2_STRUCT, WORK_BASE};
use crate::front::cabinet::Players;
use crate::front::fight::{Fight, FightDips, FightKind, FightSetup};
use crate::roster::{PlayMode, RosterFighter, TournamentFighter};
use crate::route_book::{self, bodies, health, Action, Combo, Pad, Reach, Stance, RIGHT};
use crate::run::PowerOnMachine;

/// The distances a ground hit is searched from: touching, and the
/// fighters' centres this far apart, in pixels (36 is where the combo
/// trials are proven from, in the corner).
pub const APART: [Option<i32>; 5] = [None, Some(36), Some(48), Some(64), Some(80)];
/// The most presses in a searched route.
pub const MAX_STEPS: usize = 5;
/// Frames a buffered press may come before the attacker is free, with
/// slack: the recovery buffer's window is 4.
const BUFFER: usize = 8;
/// Frames either side of a press the frame-data pass looks at.
const SLACK: usize = 2;

/// A fighter in an era style.
#[derive(Clone)]
pub struct Subject<'a> {
    pub program_rom: &'a [u8],
    /// The local roster's data bank (`DataBank::build_local`, with the art
    /// pack's catalogues): it holds the bonus challengers.
    pub data: Arc<DataBank>,
    pub fighter: RosterFighter,
    pub style: (Revision, Loadout),
    /// Who is hit: Ryu by default ([`Subject::DEFENDER`]), in the attacker's
    /// style where he has it, otherwise in SF6.
    pub defender: TournamentFighter,
    /// A fault a test plants in the engine: run after every frame the
    /// searcher steps ([`plant_infinite`] is the infinite check's, CA4).
    /// `None` for any real search.
    pub plant: Option<Plant>,
}

impl Subject<'_> {
    /// The reference defender.
    pub const DEFENDER: TournamentFighter = TournamentFighter::Ryu;
}

/// A fault planted in the engine, run after each frame (see [`Subject::plant`]).
pub type Plant = fn(&mut PowerOnMachine);

thread_local! {
    /// The plant of the search running on this thread.
    static PLANT: std::cell::Cell<Option<Plant>> = const { std::cell::Cell::new(None) };
}

/// One frame with these pads, and any planted fault after it.
fn tick(m: &mut PowerOnMachine, me: Pad, foe: Pad) {
    route_book::tick(m, me, foe);
    if let Some(plant) = PLANT.get() {
        plant(m);
    }
}

/// The infinite check's planted fault (CA4's test): while the defender is
/// in hitstun, his hitstun never falls below 30 frames and the attacker is
/// held 36 px from him, so a jab repeated in the corner combos forever.
pub fn plant_infinite(m: &mut PowerOnMachine) {
    if m.toggle_state().combo.hitstun[1] == 0 {
        return;
    }
    let mut snapshot = m.save_snapshot();
    let stun = &mut snapshot.toggle_state.combo.hitstun[1];
    *stun = (*stun).max(30);
    m.restore_snapshot(&snapshot);
    let e = entity(m, P1_STRUCT);
    let delta = (centre(m, P2_STRUCT) - 36) - centre(m, P1_STRUCT);
    shift(m, e, delta);
}

/// The meters a moment starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Meter {
    Full,
    Empty,
}

/// Where a search starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub reach: Reach,
    /// For a ground hit, the fighters' centres this far apart, the attacker
    /// moved there in the saved state; `None`: walked in until touching.
    pub apart: Option<i32>,
    /// The defender backed against the wall.
    pub corner: bool,
    pub stance: Stance,
    pub meter: Meter,
}

impl Moment {
    /// Every moment the searcher makes.
    pub fn all() -> Vec<Moment> {
        let mut out = Vec::new();
        for corner in [false, true] {
            let ground = APART.iter().map(|&apart| (Reach::Ground, apart));
            for (reach, apart) in ground.chain([(Reach::JumpIn, None), (Reach::Punish, None)]) {
                for stance in [Stance::Standing, Stance::Crouching] {
                    for meter in [Meter::Full, Meter::Empty] {
                        out.push(Moment { reach, apart, corner, stance, meter });
                    }
                }
            }
        }
        out
    }

    pub fn name(&self) -> String {
        let apart = self.apart.map_or(String::new(), |px| format!(" {px}px"));
        let place = if self.corner { "corner" } else { "midscreen" };
        format!("{} {place}{apart} {} {}", self.reach.name(), self.stance.name(), if self.meter == Meter::Full { "meter" } else { "no-meter" })
    }
}

/// The two fighters walked in until they touch, the defender holding
/// `stance`: [`route_book::opening`] for any roster fighter, with the
/// meters full once or never filled.
pub fn opening(subject: &Subject, stance: Stance, meter: Meter) -> Result<PowerOnMachine, String> {
    let (revision, loadout) = subject.style;
    let pick = StylePick::for_revision(revision, loadout);
    if let RosterFighter::Tournament(fighter) = subject.fighter {
        if !pick.available_for(fighter, true) {
            return Err(format!("{fighter:?} has no {revision:?}/{loadout:?} style"));
        }
    }
    let defender = subject.defender;
    let defender_pick = if pick.available_for(defender, true) { pick } else { StylePick::for_revision(Revision::Sf6, Loadout::Standard) };
    let mut config = MatchConfig::definitive();
    config.roster.mode = PlayMode::Training;
    config.roster.p1 = subject.fighter;
    config.roster.p2 = defender.into();
    config.roster.what_if_styles = true;
    config.roster.bonus_challengers = true;
    config.fill_meters = meter == Meter::Full;
    let setup = FightSetup { kind: FightKind::TrainingDummy, players: Players::Two, config, dsw1: FightDips::DSW1, dsw2: FightDips::default().dsw2() };
    let mut fight = Fight::start_banked(subject.program_rom, setup, Some(0), None, Some(subject.data.clone()))
        .map_err(|event| format!("the fight did not start: {event:?}"))?;
    fight.set_selected_styles([Some(pick), Some(defender_pick)]);
    let mut m = fight.machine().clone();
    let foe = (stance.stick(), 0);
    let mut frames = 0;
    while !m.in_fight() {
        tick(&mut m, (0, 0), foe);
        frames += 1;
        if frames > 3_000 || !m.unrecovered().is_empty() {
            return Err("the fight loop was not reached".into());
        }
    }
    for _ in 0..60 {
        tick(&mut m, (0, 0), foe);
    }
    let gap = |m: &PowerOnMachine| {
        let [me, foe] = bodies(m);
        foe.hurt.0 - me.x
    };
    let (mut last, mut still) = (gap(&m), 0);
    for _ in 0..400 {
        tick(&mut m, (RIGHT, 0), foe);
        let now = gap(&m);
        still = if now == last { still + 1 } else { 0 };
        last = now;
        if still >= 40 {
            break;
        }
    }
    for _ in 0..20 {
        tick(&mut m, (0, 0), foe);
    }
    m.match_config_mut().fill_meters = false;
    tick(&mut m, (0, 0), foe);
    Ok(m)
}

/// The saved moment a search from `moment` starts at.
pub fn start(subject: &Subject, moment: Moment) -> Result<PowerOnMachine, String> {
    let mut m = opening(subject, moment.stance, moment.meter)?;
    let foe = (moment.stance.stick(), 0);
    if moment.corner {
        to_corner(&mut m, foe)?;
    }
    if let Some(apart) = moment.apart {
        place(&mut m, apart, foe)?;
    }
    route_book::from_opening(&m, moment.reach, moment.stance)
}

/// The defender walked back to the wall, the attacker following, then
/// back in `foe`'s stance: any stage's corner.
fn to_corner(m: &mut PowerOnMachine, foe: Pad) -> Result<(), String> {
    let (mut last, mut still) = (centre(m, P2_STRUCT), 0);
    for _ in 0..900 {
        tick(m, (RIGHT, 0), (RIGHT, 0));
        let now = centre(m, P2_STRUCT);
        still = if now == last { still + 1 } else { 0 };
        last = now;
        if still >= 30 {
            break;
        }
    }
    for _ in 0..30 {
        tick(m, (0, 0), foe);
    }
    // At the wall he can go no further back.
    let mut tried = m.clone();
    let at = centre(&tried, P2_STRUCT);
    for _ in 0..30 {
        tick(&mut tried, (0, 0), (RIGHT, 0));
    }
    if centre(&tried, P2_STRUCT) > at + 2 {
        return Err("the defender did not reach the wall".into());
    }
    Ok(())
}

/// The attacker moved in the saved state so the fighters' centres are
/// `apart` (the combo trials' tests place them so).
fn place(m: &mut PowerOnMachine, apart: i32, foe: Pad) -> Result<(), String> {
    let e = entity(m, P1_STRUCT);
    let delta = (centre(m, P2_STRUCT) - apart) - centre(m, P1_STRUCT);
    shift(m, e, delta);
    for _ in 0..8 {
        tick(m, (0, 0), foe);
    }
    let now = centre(m, P2_STRUCT) - centre(m, P1_STRUCT);
    if now != apart {
        return Err(format!("placed {apart} px apart, the fighters stood {now} apart"));
    }
    Ok(())
}

/// Every cell of the object at `e` moved `delta` px along x.
fn shift(m: &mut PowerOnMachine, e: usize, delta: i32) {
    let objects = &mut m.state.objectram;
    let cells = (usize::from(objects[e + 0xc]) + 1) * (usize::from(objects[e + 0xd]) + 1);
    for cell in 0..cells {
        let at = e + cell * 0x40 + 6;
        let raw = u16::from_be_bytes([objects[at], objects[at + 1]]);
        objects[at..at + 2].copy_from_slice(&raw.wrapping_add_signed(delta as i16).to_be_bytes());
    }
}

/// The object a fighter's structure at `fighter` draws.
fn entity(m: &PowerOnMachine, fighter: u32) -> usize {
    let index = (fighter + 0x10 - WORK_BASE) as usize;
    let ram = m.work_ram();
    usize::from(u16::from_be_bytes([ram[index], ram[index + 1]]))
}

/// The centre of a fighter's object, as the trials measure it.
fn centre(m: &PowerOnMachine, fighter: u32) -> i32 {
    let e = entity(m, fighter);
    let objects = &m.state.objectram;
    let x = i32::from(u16::from_be_bytes([objects[e + 6], objects[e + 7]]));
    let cell = if i16::from_be_bytes([objects[e + 2], objects[e + 3]]) >= 0x400 { 32 } else { 16 };
    x + (i32::from(objects[e + 0xd]) + 1) * cell / 2
}

/// One press of a route: `wait` frames holding `hold`, then `pads`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundStep {
    pub name: String,
    pub wait: u8,
    /// The waits that still land every hit, this step's alone varied.
    pub window: (u8, u8),
    pub hold: u8,
    pub pads: Vec<Pad>,
    /// The move the attacker was drawn in when this press's hit landed,
    /// and its strength (1-3) as a combo trial reads them.
    pub produced: (u8, u8),
}

impl FoundStep {
    /// The frames its window spans.
    pub fn window_frames(&self) -> u8 {
        self.window.1 - self.window.0 + 1
    }

    /// The pad index of its button press.
    fn press(&self) -> Option<usize> {
        self.pads.iter().position(|p| p.1 != 0)
    }

    /// A motion before its button: (frames from the first direction to
    /// the button, directions in it). `None` for a press with no motion,
    /// and for a charge release, whose charge is held while waiting.
    fn motion(&self) -> Option<(u8, u8)> {
        if self.hold != 0 {
            return None;
        }
        let press = self.press()?;
        let first = self.pads[..=press].iter().position(|p| p.0 != 0)?;
        let mut directions: Vec<u8> = self.pads[first..=press].iter().map(|p| p.0).collect();
        directions.dedup();
        (directions.len() >= 2).then(|| ((press - first) as u8, directions.len() as u8))
    }
}

/// The human input model routes are labelled against: its numbers are
/// data, set by the maintainer (`#371`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanModel {
    /// The narrowest window, in frames, a human can hit.
    pub min_window: u8,
    /// The fewest frames a human spends on each direction of a motion
    /// after the first, before the button.
    pub min_frames_per_direction: u8,
    /// The fewest frames between two presses of different buttons.
    pub min_press_gap: u8,
    /// The fewest frames between two presses of the same button.
    pub min_same_button_gap: u8,
    #[serde(default)]
    pub note: String,
}

impl HumanModel {
    /// The model as the maintainer set it on 2026-12-15 ("elite human":
    /// machine-only only at the physical floor), its motion speed read
    /// from the Fair CPU's human line (PS10, `#396`;
    /// [`crate::fair_cpu::human_line`]): the fewest frames Very
    /// Difficult's hands spend on a direction. The checked-in file is
    /// what the tools read, and a test keeps it equal to this.
    pub fn elite() -> HumanModel {
        let line = crate::fair_cpu::human_line();
        HumanModel { min_window: 1, min_frames_per_direction: line.step.0, min_press_gap: 0, min_same_button_gap: 2, note: String::new() }
    }
}

/// The timings a route's label comes from, so a new model can relabel it
/// without searching again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timings {
    /// The narrowest window of any step after the opener (a punish's
    /// opener too), in frames.
    pub tightest_window: Option<u8>,
    /// The fastest motion: frames from its first direction to the button,
    /// and its directions.
    pub fastest_motion: Option<(u8, u8)>,
    /// The fewest frames between two presses in a row.
    pub shortest_gap: Option<u8>,
    /// The fewest frames between two presses in a row of the same button.
    pub shortest_same_button_gap: Option<u8>,
}

/// Whether a human can play a route.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Label {
    HumanCapable,
    /// What makes it machine-only.
    MachineOnly(Vec<String>),
}

/// A route the search found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub moment: String,
    pub steps: Vec<FoundStep>,
    pub hits: u8,
    pub damage: u16,
    pub super_spent: u16,
    pub super_gained: u16,
    pub drive_spent: u16,
    pub drive_gained: u16,
    pub knockdown: bool,
    pub cancelled: bool,
    /// How far the defender was carried toward the attacker's front, in
    /// pixels, from the moment to the end of the combo.
    pub carry: i16,
    pub timings: Timings,
    pub label: Label,
}

impl Found {
    /// The steps' names, joined.
    pub fn name(&self) -> String {
        self.steps.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" > ")
    }

    /// The moves its hits came from, with their strengths.
    pub fn moves(&self) -> Vec<(u8, u8)> {
        self.steps.iter().map(|s| s.produced).collect()
    }

    /// Its place in a ranking: payoff first, then the easier route.
    pub fn rank(&self) -> impl Ord {
        let tight = self.steps.iter().skip(1).filter(|s| s.window_frames() <= 2).count();
        (
            std::cmp::Reverse(self.damage),
            std::cmp::Reverse(self.knockdown),
            std::cmp::Reverse(self.carry),
            self.super_spent + self.drive_spent,
            tight,
            // The simpler input: no motion at all is easiest, then the
            // slower motion, then the fewer pad frames.
            std::cmp::Reverse(self.timings.fastest_motion.map_or(u8::MAX, |(frames, _)| frames)),
            self.steps.iter().map(|s| s.pads.len()).sum::<usize>(),
            std::cmp::Reverse(self.timings.tightest_window),
        )
    }
}

/// The timings of `steps`, where `punish` says the opener's wait counts.
pub fn timings(steps: &[FoundStep], punish: bool) -> Timings {
    let tightest_window = steps.iter().enumerate().filter(|(i, _)| *i > 0 || punish).map(|(_, s)| s.window_frames()).min();
    let fastest_motion = steps.iter().filter_map(FoundStep::motion).min_by_key(|&(frames, directions)| (frames, std::cmp::Reverse(directions)));
    let mut presses = Vec::new();
    let mut at = 0usize;
    for step in steps {
        at += usize::from(step.wait);
        if let Some(press) = step.press() {
            presses.push((at + press, step.pads[press].1));
        }
        at += step.pads.len();
    }
    let gaps = presses.windows(2).map(|w| ((w[1].0 - w[0].0) as u8, w[0].1 & w[1].1 != 0));
    let shortest_gap = gaps.clone().map(|(g, _)| g).min();
    let shortest_same_button_gap = gaps.filter(|(_, same)| *same).map(|(g, _)| g).min();
    Timings { tightest_window, fastest_motion, shortest_gap, shortest_same_button_gap }
}

/// A route's label from its timings.
pub fn label(t: &Timings, model: &HumanModel) -> Label {
    let mut why = Vec::new();
    if let Some(w) = t.tightest_window.filter(|&w| w < model.min_window) {
        why.push(format!("a {w}-frame window (a human needs {})", model.min_window));
    }
    if let Some((frames, directions)) = t.fastest_motion {
        let needs = u16::from(directions - 1) * u16::from(model.min_frames_per_direction);
        if u16::from(frames) < needs {
            why.push(format!("a {directions}-direction motion in {frames} frames (a human needs {needs})"));
        }
    }
    if let Some(g) = t.shortest_gap.filter(|&g| g < model.min_press_gap) {
        why.push(format!("presses {g} frames apart (a human needs {})", model.min_press_gap));
    }
    if let Some(g) = t.shortest_same_button_gap.filter(|&g| g < model.min_same_button_gap) {
        why.push(format!("a button pressed again {g} frames on (a human needs {})", model.min_same_button_gap));
    }
    if why.is_empty() { Label::HumanCapable } else { Label::MachineOnly(why) }
}

/// One frame of the frame-data pass, the pad left alone.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// The attacker can start a move.
    free: bool,
    /// The attacker's cancel window is open.
    cancel: bool,
    /// The defender is in a combo-able hit reaction.
    stun: bool,
}

/// The frame-data pass from `m`: each of the next `frames` frames.
fn frame_data(m: &PowerOnMachine, frames: usize, foe: Pad) -> Vec<Frame> {
    let mut m = m.clone();
    let mut out = Vec::with_capacity(frames + 1);
    let read = |m: &PowerOnMachine| {
        let state = m.toggle_state();
        Frame { free: bodies(m)[0].free(), cancel: state.cancel.window[0] != 0, stun: state.combo.hitstun[1] != 0 }
    };
    out.push(read(&m));
    for _ in 0..frames {
        tick(&mut m, (0, 0), foe);
        out.push(read(&m));
    }
    out
}

/// Whether a button pressed `at` frames after the node can carry the
/// combo on, by the frame data: near it a cancel window is open, or the
/// attacker is free (or soon will be, inside the buffer) while the
/// defender is still in hitstun or the last hit has yet to land.
fn may_continue(data: &[Frame], at: usize, since: usize) -> bool {
    if at <= since + SLACK {
        return true;
    }
    let near = at.saturating_sub(SLACK)..=(at + SLACK).min(data.len() - 1);
    near.clone().any(|f| {
        let soon = f..=(f + BUFFER).min(data.len() - 1);
        data[f].cancel || (soon.clone().any(|g| data[g].free) && data[f].stun)
    })
}

/// What pressing `action` from `base` does, as far as the frames show in
/// the dozen after it: the moves the attacker is drawn in, with their
/// strengths, which meters it spent, and whether it is a one-frame motion (a
/// faster motion is another press: it can make a timing a slower one
/// cannot) ([`route_book::what_it_does`] does not tell
/// strengths apart: a trial does). `None` when it does nothing; two
/// presses that do the same are one press to the search.
fn what_it_does(base: &PowerOnMachine, action: &Action, stance: Stance) -> Option<(Vec<(u8, u8)>, [bool; 2], bool)> {
    let mut m = base.clone();
    let before = route_book::meters(&m);
    let lead = std::iter::repeat_n((action.hold, 0), if action.hold != 0 { 60 } else { 0 });
    let neutral = std::iter::repeat_n((0, 0), 12);
    let mut moves: Vec<(u8, u8)> = Vec::new();
    for pad in lead.chain(action.pads.iter().copied()).chain(neutral) {
        tick(&mut m, pad, (stance.stick(), 0));
        let now = produced(&m);
        if now.0 >= 0x0c && moves.last() != Some(&now) {
            moves.push(now);
        }
    }
    let after = route_book::meters(&m);
    let spent = [after[0] < before[0], after[1] < before[1]];
    (!moves.is_empty() || spent != [false; 2]).then_some((moves, spent, action.name.ends_with(" 1f")))
}

/// The camera's x in work RAM.
const CAMERA: u32 = 0xffc00c;

/// What makes two moments of a combo the same for the infinite check: each
/// fighter's move, state, place on screen (so the wall is as near), pose
/// (its boxes, relative to him) and facing; the defender's hitstun and
/// the contact freeze; the projectiles out. Health, the combo count, the
/// meters and the absolute position are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateKey {
    fighters: [Pose; 2],
    hitstun: u8,
    freeze: u8,
    projectiles: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pose {
    move_id: u8,
    state: u8,
    screen: (i32, i32),
    facing_left: bool,
    boxes: [(i32, i32, i32, i32); 4],
}

/// The state key of the frame `m` is at.
pub fn state_key(m: &PowerOnMachine) -> StateKey {
    let t = m.diagnostic_telemetry();
    let ram = m.work_ram();
    let at = (CAMERA - WORK_BASE) as usize;
    let camera = i32::from(u16::from_be_bytes([ram[at], ram[at + 1]]));
    let pose = |f: &crate::overlay::FighterTelemetry| {
        let rel = |b: &crate::overlay::BoundingBox| (b.left - f.center_x, b.top - f.center_y, b.right - f.center_x, b.bottom - f.center_y);
        let none = (0, 0, 0, 0);
        Pose {
            move_id: f.move_id,
            state: f.state_byte,
            screen: (f.center_x - camera, f.center_y),
            facing_left: f.facing_left,
            boxes: [rel(&f.pushbox), rel(&f.loose_hurtbox), rel(&f.tight_hurtbox), f.attack_hitbox.as_ref().map_or(none, rel)],
        }
    };
    let combo = &m.toggle_state().combo;
    StateKey { fighters: [pose(&t.p1), pose(&t.p2)], hitstun: combo.hitstun[1], freeze: combo.contact_freeze[1], projectiles: t.projectiles.len() }
}

/// A state of the search: the fight after some presses, at a hit.
#[derive(Clone)]
struct Node {
    after_pads: PowerOnMachine,
    /// Each step's [`StateKey`] and the attacker's meters, on the frame its
    /// hit landed.
    keys: Vec<(StateKey, [u16; 2])>,
    since: usize,
    steps: Vec<FoundStep>,
    hits: u8,
    ride: u8,
    health: u16,
    damage: u16,
    airborne: bool,
}

impl Node {
    fn names(&self) -> Vec<&str> {
        self.steps.iter().map(|s| s.name.as_str()).collect()
    }
}

fn ride_out(machine: &PowerOnMachine, foe: Pad) -> u8 {
    let mut m = machine.clone();
    let mut combo = Combo::at(&m);
    let mut quiet = 0;
    for _ in 0..300 {
        tick(&mut m, (0, 0), foe);
        if combo.follow(&m) {
            quiet = 0;
        } else {
            quiet += 1;
            if quiet > route_book::QUIET || combo.dropped {
                break;
            }
        }
    }
    combo.count
}

/// The attacker's move and its strength as a combo trial reads them.
fn produced(m: &PowerOnMachine) -> (u8, u8) {
    (bodies(m)[0].move_id, crate::combo::level(m.state.objectram[usize::from(FIGHTER_SLOTS[0]) + 0x34]))
}

/// Press `action` `wait` frames after `node`'s last pads ended: the node it
/// makes, if the press landed a further hit of the same combo.
fn expand(node: &Node, action: &Action, wait: usize, patience: usize, foe: Pad) -> Option<Node> {
    let mut m = node.after_pads.clone();
    let mut combo = Combo::at(&m);
    let mut pads = Vec::new();
    let mut made = None;
    let mut key = None;
    let script = std::iter::repeat_n((action.hold, 0), wait).map(|pad| (pad, false)).chain(action.pads.iter().map(|&pad| (pad, true)));
    for (pad, pressed) in script {
        tick(&mut m, pad, foe);
        if pressed {
            pads.push(pad);
        }
        combo.follow(&m);
        if combo.dropped {
            return None;
        }
        if combo.count > node.hits {
            if !pressed {
                return None;
            }
            made = Some(produced(&m));
            key = Some((state_key(&m), route_book::meters(&m)));
            break;
        }
    }
    if pads.is_empty() {
        return None;
    }
    let after_pads = m.clone();
    let mut since = 0;
    while combo.count <= node.hits {
        if since >= patience {
            return None;
        }
        tick(&mut m, (0, 0), foe);
        since += 1;
        combo.follow(&m);
        if combo.dropped {
            return None;
        }
        if combo.count > node.hits {
            made = Some(produced(&m));
            key = Some((state_key(&m), route_book::meters(&m)));
        }
    }
    if combo.count != node.hits + 1 {
        return None;
    }
    let wait = u8::try_from(wait).ok()?;
    let mut steps = node.steps.clone();
    steps.push(FoundStep { name: action.name.clone(), wait, window: (wait, wait), hold: action.hold, pads, produced: made? });
    let damage = node.health.saturating_sub(health(&m));
    let airborne = bodies(&m)[0].jumping();
    let ride = ride_out(&m, foe);
    let mut keys = node.keys.clone();
    keys.push(key?);
    Some(Node { after_pads, keys, since, steps, hits: combo.count, ride, health: node.health, damage, airborne })
}

/// How much searching to do.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// States gone on from after each press past the first, per moment.
    pub nodes: usize,
    /// Prune by the frame-data pass (off only to check the pass).
    pub prune: bool,
    /// Measure and keep the routes found (off: the infinite check, which
    /// needs only the loops).
    pub routes: bool,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget { nodes: 60, prune: true, routes: true }
    }
}

/// How many more times a loop's cycle must combo, repeated, to be an
/// infinite.
pub const LOOP_REPEATS: usize = 10;

/// An infinite: a route whose last steps (its cycle, from `from`) bring
/// the fight back to the [`StateKey`] it had before them, with no meter
/// spent, and which combo [`LOOP_REPEATS`] more times repeated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loop {
    /// The moment it is found from, by [`Moment::name`].
    pub moment: String,
    pub steps: Vec<FoundStep>,
    pub from: usize,
}

impl Loop {
    /// The moves its cycle's hits come from, with their strengths, cut to
    /// the shortest run that repeats to make it (a jab twice is a jab).
    pub fn cycle(&self) -> Vec<(u8, u8)> {
        let moves: Vec<(u8, u8)> = self.steps[self.from..].iter().map(|s| s.produced).collect();
        let period = (1..=moves.len()).find(|&p| moves.len() % p == 0 && moves.chunks(p).all(|c| c == &moves[..p])).unwrap_or(moves.len());
        moves[..period].to_vec()
    }

    /// Its presses, opener then cycle: `cr.LP, then repeat LP > LP (moment)`.
    pub fn name(&self) -> String {
        let names = |steps: &[FoundStep]| steps.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" > ");
        let (opener, cycle) = self.steps.split_at(self.from);
        let opener = if opener.is_empty() { String::new() } else { format!("{}, then ", names(opener)) };
        format!("{opener}repeat {} ({})", names(cycle), self.moment)
    }
}

/// The pads that play `steps` from the moment they start at.
fn script(steps: &[FoundStep]) -> Vec<Pad> {
    steps.iter().flat_map(|s| std::iter::repeat_n((s.hold, 0), usize::from(s.wait)).chain(s.pads.iter().copied())).collect()
}

/// Whether `steps`, played from `base` with their cycle (from `from`)
/// repeated [`LOOP_REPEATS`] more times, combos every hit.
fn loops_on(base: &PowerOnMachine, steps: &[FoundStep], from: usize, foe: Pad) -> bool {
    let mut pads = script(steps);
    for _ in 0..LOOP_REPEATS {
        pads.extend(script(&steps[from..]));
    }
    let want = steps.len() + LOOP_REPEATS * (steps.len() - from);
    let mut m = base.clone();
    let mut combo = Combo::at(&m);
    for pad in pads.into_iter().chain(std::iter::repeat_n((0, 0), 60)) {
        tick(&mut m, pad, foe);
        combo.follow(&m);
        if combo.dropped {
            return false;
        }
        if usize::from(combo.count) >= want {
            return usize::from(combo.count) == want;
        }
    }
    false
}

/// The infinite `node` ends, if its last hit came back to the state an
/// earlier hit of its route had, with no meter spent since.
fn infinite(base: &PowerOnMachine, moment: Moment, node: &Node, foe: Pad) -> Option<Loop> {
    let (last, meters) = *node.keys.last()?;
    let earlier = node.keys[..node.keys.len() - 1].iter().position(|(key, then)| *key == last && meters[0] >= then[0] && meters[1] >= then[1])?;
    let from = earlier + 1;
    loops_on(base, &node.steps, from, foe).then(|| Loop { moment: moment.name(), steps: node.steps.clone(), from })
}

/// What following up with one press did, over a whole search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tried {
    /// Branches the engine ran with it as a follow-up (not an opener).
    pub run: u32,
    /// Those that carried the combo on.
    pub carried: u32,
}

/// One moment's search.
pub struct MomentSearch {
    pub moment: Moment,
    /// Why it could not be searched, if so.
    pub skipped: Option<String>,
    pub found: Vec<Found>,
    /// Follow-up presses by name.
    pub tried: BTreeMap<String, Tried>,
    /// Each press the search used, by name, with the moves it draws from
    /// the moment (and their strengths): what it does.
    pub draws: BTreeMap<String, Vec<(u8, u8)>>,
    /// The infinites found (one per cycle of moves).
    pub loops: Vec<Loop>,
    /// Waits the frame-data pass pruned, and branches the engine ran.
    pub pruned: u64,
    pub run: u64,
}

/// The moves the attacker is drawn in, with their strengths, while
/// `script` is played from `base` and for a second after: what a pad
/// script made come out, combo or not.
pub fn moves_drawn(base: &PowerOnMachine, script: &[Pad], stance: Stance) -> Vec<(u8, u8)> {
    let mut m = base.clone();
    let mut out: Vec<(u8, u8)> = Vec::new();
    for &pad in script.iter().chain(std::iter::repeat_n(&(0, 0), 60)) {
        tick(&mut m, pad, (stance.stick(), 0));
        let now = produced(&m);
        if now.0 >= 0x0c && out.last() != Some(&now) {
            out.push(now);
        }
    }
    out
}

/// The pad frames a node's presses take to enter.
fn pads(node: &Node) -> usize {
    node.steps.iter().map(|s| s.pads.len()).sum()
}

/// Clears this thread's plant when a search ends.
struct Unplant;

impl Drop for Unplant {
    fn drop(&mut self) {
        PLANT.set(None);
    }
}

/// Search one moment.
pub fn search_moment(subject: &Subject, moment: Moment, actions: &[Action], budget: Budget, model: &HumanModel) -> MomentSearch {
    let mut out = MomentSearch { moment, skipped: None, found: Vec::new(), tried: BTreeMap::new(), draws: BTreeMap::new(), loops: Vec::new(), pruned: 0, run: 0 };
    PLANT.set(subject.plant);
    let _unplant = Unplant;
    // Without meter a style with none plays as it does with: the
    // full-meter moment covers it.
    if moment.meter == Meter::Empty {
        if let Ok(full) = opening(subject, moment.stance, Meter::Full) {
            if route_book::meters(&full) == [0, 0] {
                out.skipped = Some("the style has no meter: the full-meter moment covers it".into());
                return out;
            }
        }
    }
    let base = match start(subject, moment) {
        Ok(base) => base,
        Err(why) => {
            out.skipped = Some(why);
            return out;
        }
    };
    let stance = moment.stance;
    let foe = (stance.stick(), 0);
    let reach = moment.reach;
    let root = Node { after_pads: base.clone(), keys: Vec::new(), since: 0, steps: Vec::new(), hits: 0, ride: 0, health: health(&base), damage: 0, airborne: false };
    let mut kinds = Vec::new();
    let live: Vec<&Action> = actions
        .iter()
        .filter(|action| match what_it_does(&base, action, stance) {
            Some(kind) if !kinds.contains(&kind) => {
                out.draws.insert(action.name.clone(), kind.0.clone());
                kinds.push(kind);
                true
            }
            _ => false,
        })
        .collect();
    let mut frontier: Vec<Node> = Vec::new();
    match reach {
        Reach::JumpIn => frontier.extend(route_book::jump_in_actions().iter().filter_map(|a| expand(&root, a, 0, 60, foe))),
        _ => {
            let delays: &[usize] = if reach == Reach::Punish { &[0, 2, 4, 6, 8, 10, 12] } else { &[0] };
            for action in &live {
                for &delay in delays {
                    let lead = if action.hold != 0 { 60 } else { 0 };
                    frontier.extend(expand(&root, action, delay + lead, 60, foe));
                }
            }
        }
    }
    let mut seen = Vec::new();
    frontier.retain(|n| {
        let sig = (bodies(&n.after_pads)[0].move_id, n.since, n.damage, n.ride);
        let new = reach == Reach::JumpIn || (!n.airborne && !seen.contains(&sig));
        seen.push(sig);
        new
    });
    let mut found: Vec<Node> = Vec::new();
    for depth in 1..=MAX_STEPS {
        frontier.sort_by_key(|n| (std::cmp::Reverse(n.damage), n.since));
        // Every route reached is kept, before the budget cuts which states
        // are gone on from: one per sequence of moves, the most damaging,
        // and of equals the one with the fewest pad frames to enter (a
        // plain normal before a motion that ends in it).
        for node in frontier.iter().filter(|n| n.ride >= 2) {
            let moves: Vec<(u8, u8)> = node.steps.iter().map(|s| s.produced).collect();
            match found.iter_mut().find(|f| f.steps.iter().map(|s| s.produced).eq(moves.iter().copied())) {
                Some(same) if (same.damage, std::cmp::Reverse(pads(same))) >= (node.damage, std::cmp::Reverse(pads(node))) => {}
                Some(same) => *same = node.clone(),
                None => found.push(node.clone()),
            }
        }
        if depth > 1 {
            frontier.truncate(budget.nodes);
        }
        let mut next: Vec<Node> = Vec::new();
        for node in &frontier {
            if node.ride > node.hits || depth == MAX_STEPS {
                continue;
            }
            let last = node.since + if reach == Reach::JumpIn { 40 } else { 22 };
            let longest = live.iter().map(|a| a.pads.len()).max().unwrap_or(0);
            let data = frame_data(&node.after_pads, last + longest + BUFFER + SLACK, foe);
            for action in &live {
                let press = action.pads.iter().position(|p| p.1 != 0).unwrap_or(0);
                for wait in 0..=last {
                    if budget.prune && !may_continue(&data, wait + press, node.since) {
                        out.pruned += 1;
                        continue;
                    }
                    out.run += 1;
                    let tried = out.tried.entry(action.name.clone()).or_default();
                    tried.run += 1;
                    let Some(child) = expand(node, action, wait, 45, foe) else { continue };
                    tried.carried += 1;
                    if let Some(found) = infinite(&base, moment, &child, foe) {
                        if !out.loops.iter().any(|l| l.cycle() == found.cycle()) {
                            out.loops.push(found);
                        }
                    }
                    match next.iter_mut().find(|n| n.names() == child.names() && n.hits == child.hits) {
                        Some(same) if same.damage >= child.damage => {}
                        Some(same) => *same = child,
                        None => next.push(child),
                    }
                }
            }
        }
        frontier = next;
    }
    if !budget.routes {
        return out;
    }
    // One route per sequence of moves (the inputs that give the same moves
    // are one route to a player): the best ranked.
    for node in found {
        let Some(route) = measure(moment, &base, node.steps, model) else { continue };
        match out.found.iter_mut().find(|r| r.moves() == route.moves()) {
            Some(same) if same.rank() <= route.rank() => {}
            Some(same) => *same = route,
            None => out.found.push(route),
        }
    }
    out.found.sort_by_key(Found::rank);
    out
}

/// Play `steps` from `base` and record the route, its windows, timings
/// and label. `None` if it lands fewer than two hits.
fn measure(moment: Moment, base: &PowerOnMachine, steps: Vec<FoundStep>, model: &HumanModel) -> Option<Found> {
    let stance = moment.stance;
    let mut route = route_book::Route {
        reach: moment.reach,
        steps: steps
            .iter()
            .map(|s| route_book::Step { name: s.name.clone(), wait: s.wait, window: s.window, hold: s.hold, pads: s.pads.clone() })
            .collect(),
        hits: 0,
        damage: 0,
        true_combos: false,
        cancels: false,
        super_spent: 0,
        super_gained: 0,
        drive_spent: 0,
        drive_gained: 0,
        knockdown: false,
        corner: false,
        stances: vec![stance],
        confirm: 0,
        gap: 0,
        fails_on: Vec::new(),
        cuts: Vec::new(),
    };
    let script = route.script(None);
    let played = route_book::replay(base, &script, stance);
    if played.hits < 2 || (moment.reach == Reach::Punish && !played.punished) {
        return None;
    }
    route.hits = played.hits;
    route.damage = played.damage;
    route.super_spent = played.super_spent;
    route.drive_spent = played.drive_spent;
    windows(base, &mut route, stance);
    let steps: Vec<FoundStep> = steps.into_iter().zip(&route.steps).map(|(s, r)| FoundStep { window: r.window, ..s }).collect();
    let timings = timings(&steps, moment.reach == Reach::Punish);
    Some(Found {
        moment: moment.name(),
        label: label(&timings, model),
        timings,
        hits: played.hits,
        damage: played.damage,
        super_spent: played.super_spent,
        super_gained: played.super_gained,
        drive_spent: played.drive_spent,
        drive_gained: played.drive_gained,
        knockdown: played.knockdown,
        cancelled: played.cancelled,
        carry: carry(base, &script, stance),
        steps,
    })
}

/// Each step's window: the waits that still land the same hits, damage
/// and meter spent, the other steps keeping theirs ([`route_book::set_windows`],
/// in the moment's own stance).
fn windows(base: &PowerOnMachine, route: &mut route_book::Route, stance: Stance) {
    let recorded = (route.hits, route.damage, route.super_spent, route.drive_spent);
    let punish = route.reach == Reach::Punish;
    let waits: Vec<u8> = route.steps.iter().map(|s| s.wait).collect();
    let mut out = Vec::new();
    for (i, &wait) in waits.iter().enumerate() {
        let holds = |at: u8| {
            let mut tried = waits.clone();
            tried[i] = at;
            let played = route_book::replay(base, &route.script(Some(&tried)), stance);
            (played.hits, played.damage, played.super_spent, played.drive_spent) == recorded && (!punish || played.punished)
        };
        let (mut low, mut high) = (wait, wait);
        if i > 0 || punish {
            while low > 0 && wait - low < 30 && holds(low - 1) {
                low -= 1;
            }
            while high - wait < 30 && high < u8::MAX && holds(high + 1) {
                high += 1;
            }
        }
        out.push((low, high));
    }
    for (step, window) in route.steps.iter_mut().zip(out) {
        step.window = window;
    }
}

/// How far `script` carries the defender toward the attacker's front.
fn carry(base: &PowerOnMachine, script: &[Pad], stance: Stance) -> i16 {
    let mut m = base.clone();
    let from = bodies(&m)[1].x;
    let ahead = if bodies(&m)[0].facing_left { -1 } else { 1 };
    let foe = (stance.stick(), 0);
    for &pad in script.iter().chain(std::iter::repeat_n(&(0, 0), 90)) {
        tick(&mut m, pad, foe);
    }
    (bodies(&m)[1].x - from) * ahead
}

/// A whole search: every moment, each on a thread of its own.
pub fn search(subject: &Subject, actions: &[Action], budget: Budget, model: &HumanModel, threads: usize) -> Vec<MomentSearch> {
    let moments = Moment::all();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<MomentSearch>>> = moments.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, moments.len()) {
            // A whole fight is deep in the translated program's calls.
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, || loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&moment) = moments.get(i) else { break };
                    *results[i].lock().unwrap() = Some(search_moment(subject, moment, actions, budget, model));
                })
                .expect("a search thread starts");
        }
    });
    results.into_iter().map(|r| r.into_inner().unwrap().expect("every moment is searched")).collect()
}

/// Every fighter who can fight, in every style he can be picked in (the
/// what-if styles too): the pairs the infinite check covers.
pub fn styles() -> Vec<(RosterFighter, (Revision, Loadout))> {
    let mut out = Vec::new();
    for fighter in RosterFighter::ALL.into_iter().filter(|f| f.fight_host().is_some()) {
        for family in crate::era::roster_listed_families(fighter, true) {
            for revision in crate::era::roster_listed_revisions(fighter, family, true) {
                for loadout in crate::era::loadouts(revision) {
                    let fits = match fighter {
                        RosterFighter::Tournament(t) => StylePick::for_revision(revision, loadout).available_for(t, true),
                        RosterFighter::Bonus(_) => true,
                    };
                    if fits && !out.contains(&(fighter, (revision, loadout))) {
                        out.push((fighter, (revision, loadout)));
                    }
                }
            }
        }
    }
    out
}

/// A fighter as the intended-loops list names him: `Ryu`, `EvilRyu`.
pub fn fighter_name(fighter: RosterFighter) -> String {
    match fighter {
        RosterFighter::Tournament(t) => format!("{t:?}"),
        RosterFighter::Bonus(b) => format!("{b:?}"),
    }
}

/// A style as the intended-loops list names it: `Sf1Plus/Standard`.
pub fn style_name((revision, loadout): (Revision, Loadout)) -> String {
    format!("{revision:?}/{loadout:?}")
}

/// The loops the maintainer marks as intended
/// (`tools/combo_search/intended-loops.json`): they pass the infinite
/// check.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntendedLoops {
    pub note: String,
    pub loops: Vec<IntendedLoop>,
}

/// One intended loop: a fighter ([`fighter_name`]), a style ([`style_name`]), and
/// the moves of its cycle with their strengths ([`Loop::cycle`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntendedLoop {
    pub fighter: String,
    pub style: String,
    pub cycle: Vec<(u8, u8)>,
    /// Why it is intended, in the maintainer's words.
    pub why: String,
}

/// Each loop found that the list does not mark as intended, named by
/// fighter, style and route: the infinite check fails on any.
pub fn unintended(found: &[(RosterFighter, (Revision, Loadout), Vec<Loop>)], intended: &IntendedLoops) -> Vec<String> {
    let mut out = Vec::new();
    for (fighter, style, loops) in found {
        let mut named = Vec::new();
        for l in loops {
            // One failure per cycle for a fighter and style, from the first
            // moment it was found in.
            if named.contains(&l.cycle()) {
                continue;
            }
            named.push(l.cycle());
            let listed = intended.loops.iter().any(|i| i.fighter == fighter_name(*fighter) && i.style == style_name(*style) && i.cycle == l.cycle());
            if !listed {
                out.push(format!("{} in {}: {} loops on moves {:02x?}", fighter_name(*fighter), style_name(*style), l.name(), l.cycle()));
            }
        }
    }
    out
}

/// The loops found for each fighter and style, from each of `moments`,
/// `threads` searches at a time; in the pairs' order, so a check repeats
/// exactly. A search the engine panics in, or where no press draws a move
/// (so nothing was searched), is named in the second list: the infinite
/// check fails on those too. `plant` is [`Subject::plant`].
#[allow(clippy::type_complexity)]
pub fn find_loops(
    rom: &[u8],
    data: &Arc<DataBank>,
    pairs: &[(RosterFighter, (Revision, Loadout))],
    moments: &[Moment],
    budget: Budget,
    threads: usize,
    plant: Option<Plant>,
) -> (Vec<(RosterFighter, (Revision, Loadout), Vec<Loop>)>, Vec<String>) {
    let work: Vec<(usize, Moment)> = (0..pairs.len()).flat_map(|p| moments.iter().map(move |&m| (p, m))).collect();
    let next = std::sync::Mutex::new(0usize);
    let results: Vec<std::sync::Mutex<Result<Vec<Loop>, String>>> = work.iter().map(|_| std::sync::Mutex::new(Ok(Vec::new()))).collect();
    let actions = actions();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, work.len().max(1)) {
            // A whole fight is deep in the translated program's calls.
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, || loop {
                    let i = {
                        let mut next = next.lock().unwrap();
                        *next += 1;
                        *next - 1
                    };
                    let Some(&(p, moment)) = work.get(i) else { break };
                    let (fighter, style) = pairs[p];
                    let subject = Subject { program_rom: rom, data: data.clone(), fighter, style, defender: Subject::DEFENDER, plant };
                    let searched =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| search_moment(&subject, moment, &actions, budget, &HumanModel::elite())));
                    let at = format!("{} in {} ({})", fighter_name(fighter), style_name(style), moment.name());
                    *results[i].lock().unwrap() = match searched {
                        // A fighter who draws no move was not searched at all.
                        Ok(s) if s.draws.is_empty() => Err(format!("{at}: no press draws a move ({})", s.skipped.unwrap_or_default())),
                        Ok(s) => Ok(s.loops),
                        Err(e) => {
                            let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                            Err(format!("{at}: the engine panicked: {why}"))
                        }
                    };
                })
                .expect("a search thread starts");
        }
    });
    let mut out: Vec<_> = pairs.iter().map(|&(f, s)| (f, s, Vec::new())).collect();
    let mut problems = Vec::new();
    for ((p, _), loops) in work.iter().zip(results) {
        match loops.into_inner().unwrap() {
            Ok(loops) => out[*p].2.extend(loops),
            Err(why) => problems.push(why),
        }
    }
    (out, problems)
}

/// The presses the searcher tries: every ground press of the route books
/// ([`route_book::ground_actions`]: two frames on each direction of a
/// motion), and each motion again at one frame a direction, the fastest
/// the human model allows (named with ` 1f`).
pub fn actions() -> Vec<Action> {
    let mut out = route_book::ground_actions();
    let fast: Vec<Action> = out
        .iter()
        .filter_map(|a| {
            let press = a.pads.iter().position(|p| p.1 != 0)?;
            let mut lead = a.pads[..press].to_vec();
            lead.dedup();
            (a.hold == 0 && lead.len() < press && lead.iter().any(|p| p.0 != 0)).then(|| {
                lead.extend_from_slice(&a.pads[press..]);
                Action { name: format!("{} 1f", a.name), pads: lead, hold: 0 }
            })
        })
        .collect();
    out.extend(fast);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(name: &str, wait: u8, window: (u8, u8), hold: u8, pads: Vec<Pad>) -> FoundStep {
        FoundStep { name: name.into(), wait, window, hold, pads, produced: (0, 0) }
    }

    #[test]
    fn timings_read_windows_motions_and_press_gaps() {
        let (d, r) = (route_book::DOWN, RIGHT);
        let steps = vec![
            step("cr.LP", 0, (0, 0), 0, vec![(d, 1), (d, 1), (d, 0)]),
            step("236+HP", 1, (0, 3), 0, vec![(d, 0), (d, 0), (d | r, 0), (d | r, 0), (r, 4), (r, 4), (r, 4), (r, 0)]),
            step("LP", 0, (0, 0), 0, vec![(0, 1), (0, 1), (0, 0)]),
        ];
        let t = timings(&steps, false);
        assert_eq!(t.tightest_window, Some(1), "the last step's 1 frame; the opener's does not count");
        assert_eq!(t.fastest_motion, Some((4, 3)), "down to forward+HP: 4 frames, 3 directions");
        assert_eq!(t.shortest_gap, Some(4), "LP at 0, HP at 3 + 1 + 4 = 8, LP at 8 + 4 = 12");
    }

    #[test]
    fn the_checked_in_model_is_the_elite_model_on_the_fair_cpus_human_line() {
        // PS10 (`#396`): the motion speed is Very Difficult's fastest step.
        let file: HumanModel = serde_json::from_str(include_str!("../../../tools/combo_search/human-model.json")).expect("the model parses");
        assert_eq!(HumanModel { note: String::new(), ..file }, HumanModel::elite());
        assert_eq!(HumanModel::elite().min_frames_per_direction, crate::fair_cpu::human_line().step.0);
        assert_eq!(crate::fair_cpu::human_line(), crate::fair_cpu::Hands::of(crate::fair_cpu::Level::VeryHard));
    }

    #[test]
    fn a_route_is_machine_only_only_past_the_models_numbers() {
        let t = Timings { tightest_window: Some(1), fastest_motion: Some((1, 3)), shortest_gap: Some(0), shortest_same_button_gap: Some(1) };
        let elite = HumanModel::elite();
        let Label::MachineOnly(why) = label(&t, &elite) else { panic!("a 3-direction motion in 1 frame is a machine's") };
        assert_eq!(why.len(), 2, "{why:?}");
        assert!(why[0].contains("motion") && why[1].contains("pressed again"));
        let human = Timings { fastest_motion: Some((4, 3)), shortest_same_button_gap: Some(3), ..t };
        assert_eq!(label(&human, &elite), Label::HumanCapable, "1-frame windows count as human in the elite model");
        let strict = HumanModel { min_window: 2, ..elite };
        assert!(matches!(label(&human, &strict), Label::MachineOnly(w) if w[0].contains("1-frame window")));
    }

    #[test]
    fn the_frame_data_pass_keeps_cancels_links_and_presses_before_the_hit() {
        let f = |free, cancel, stun| Frame { free, cancel, stun };
        // Hit pending to frame 3, then stun to 20; free from 15; a cancel
        // window on 4..8.
        let data: Vec<Frame> = (0..60).map(|t| f(t >= 15, (4..8).contains(&t), (4..20).contains(&t))).collect();
        assert!(may_continue(&data, 2, 3), "before the hit lands");
        assert!(may_continue(&data, 6, 3), "in the cancel window");
        assert!(may_continue(&data, 12, 3), "buffered before he is free, still in stun");
        assert!(may_continue(&data, 18, 3), "a link: free and still in stun");
        assert!(!may_continue(&data, 30, 3), "the stun is over");
        let none: Vec<Frame> = (0..60).map(|t| f(false, false, (4..20).contains(&t))).collect();
        assert!(!may_continue(&none, 12, 3), "never free and no window: nothing continues");
    }
}
