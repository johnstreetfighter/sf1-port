//! The Fair CPU's hands by level (PS10, `#396`; spec `#386`, design
//! `docs/design/2026-12-15-cpu-play-styles-design.md`, "Input speed and
//! mistakes by difficulty"; ADR-0035): how fast the stronger play enters a
//! special's motion, how much that varies from one motion to the next,
//! how cleanly it comes out in each situation, and the kinds of slip.
//!
//! **The numbers are the maintainer's data, not tuner knobs.** They sit in
//! one table ([`HANDS`]) and PS11 (`#397`) sets them; every style's tuning
//! and the combo searcher's labels depend on them. The starting values are
//! the research's proposals where it gives one (about 2 frames a step at
//! the top, 4 to 8 at Easy: `docs/research/2026-12-15-input-speed-and-
//! play-styles-gemini.md`, section C) and Claude's interpolations where it
//! gives none (Normal's and Difficult's steps, the situations' slip
//! factors, the slip kinds' weights), to be set in PS11.
//!
//! The one number that stays the tuner's is the clean-entry rate in
//! neutral ([`super::Tuning::execution`], under pressure
//! [`super::Tuning::clean`]): the situations here scale its slips.
//!
//! **The human line** ([`human_line`]) is Very Difficult's row: the
//! combo searcher (CA2, `#371`) labels a route human-capable or
//! machine-only against it ([`crate::combo_search::HumanModel::elite`]).
//!
//! **Superhuman** (ADR-0034), when it comes, has no failed inputs and no
//! motion cost beyond the game's own: [`super::Level::human_hands`]
//! answers `false` for it and it plays [`MACHINE`], which has no slip
//! kinds.
//!
//! Only the stronger play has these hands. The old play (the switch off)
//! enters its motions as it always has, and Faithful 1987 plays Capcom's
//! CPU, so neither changes.

use super::{Level, Rng, BUTTONS, DOWN, LEFT, RIGHT, UP};
// Frames a step of the motion lasts in the pads the hands start from (the
// move list's Show): each such run is retimed.
use crate::moves::STEP_FRAMES;

/// Where a special is entered: a fireball in neutral comes out more
/// reliably than a reversal on wake-up, and that more reliably than a
/// special while the fighters switch sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntrySituation {
    Neutral,
    /// Its own fighter was knocked down a moment ago
    /// ([`WAKE_UP_FRAMES`]): a reversal on wake-up.
    WakeUp,
    /// Its own fighter turned round a moment ago ([`SWITCH_FRAMES`]), or
    /// the opponent is in the air right over him.
    SideSwitch,
}

impl EntrySituation {
    pub const ALL: [EntrySituation; 3] = [EntrySituation::Neutral, EntrySituation::WakeUp, EntrySituation::SideSwitch];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Frames after its own fighter was last knocked down within which a
/// special is a wake-up reversal.
pub const WAKE_UP_FRAMES: u32 = 20;
/// Frames after its own fighter last turned round within which a special
/// is entered in a side switch.
pub const SWITCH_FRAMES: u32 = 12;

/// How a motion slips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slip {
    /// A middle direction is skipped.
    Dropped,
    /// The button comes before the last direction.
    Early,
    /// A middle step held past the whole motion window of the input
    /// reader the move goes through (the 1987 trackers' window in the
    /// fight, an era style's tracker's), so the motion times out.
    SlowStep,
    /// The stick rolls on past the last direction into an up diagonal: a
    /// jump.
    OverTravel,
    /// A walk forward runs into the motion (forward, down, down-forward
    /// and the button): a quarter circle forward comes out as the other
    /// special a forward start makes, a dragon punch where he has one. The
    /// walk is as long as the motion window leaves room for (up to six
    /// frames), and a motion too slow to leave a frame of it
    /// cannot make this slip.
    WrongSpecial,
}

impl Slip {
    pub const ALL: [Slip; 5] = [Slip::Dropped, Slip::Early, Slip::SlowStep, Slip::OverTravel, Slip::WrongSpecial];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The most frames of the walk forward a [`Slip::WrongSpecial`] runs in
/// from.
const WALK_IN_FRAMES: usize = 6;
/// Frames the motion window keeps clear before it closes: the press of a
/// walked-in wrong special comes at least this early. Two were too few
/// under the 1987 trackers' strict 18 frames (a third of the walked-in
/// motions gave nothing in the PS10 review's spars); with four every one
/// read in full gave the dragon punch.
const WINDOW_MARGIN: usize = 4;

/// What a motion's slips are made against: its step, the stick's
/// forward, whether it is a quarter circle forward, and the frames the
/// input reader it goes through gives it from its first direction
/// ([`crate::moves::Recognizer::motion_window`]; `None` when it reads none).
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub step: usize,
    pub fwd: u16,
    pub quarter_forward: bool,
    pub window: Option<usize>,
}

/// Frames a slow step is held: one past the whole window, so the motion
/// times out whatever came before it.
pub const fn slow_step_frames(window: usize) -> usize {
    window + 1
}

/// A level's hands. See the module notes; every number is data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    /// The fewest and most frames on each direction of a motion before
    /// the last; one draw per motion, so the speed varies from one motion
    /// to the next. The button comes on the frame after the last
    /// direction, so a motion of `n` directions takes `(n - 1) * step + 1`
    /// frames from its first direction to the button.
    pub step: (u8, u8),
    /// While it watches a jump it has chosen to anti-air, it holds the
    /// anti-air's first direction early, and enters the rest when it goes.
    pub buffers_anti_air: bool,
    /// Frames of pause before a special given in answer to something seen
    /// (replacing the old play's [`Level::special_cost`] for the stronger
    /// play): the slower motion carries the cost.
    pub answer_cost: u8,
    /// A wake-up reversal's slips, and a side switch's, in percent of the
    /// neutral slip share: 200 slips twice as often.
    pub wake_up_slips: u32,
    pub side_switch_slips: u32,
    /// Each slip kind's weight, in [`Slip::ALL`]'s order; a kind a motion
    /// cannot make is left out of its draw.
    pub slip_kinds: [u32; 5],
}

/// The hands of each level up to Very Difficult. These are starting data
/// (the maintainer's ruling, 2026-12-18): PS11 (`#397`) sets the real
/// values. The answer pause is 0 at every level by the same ruling.
///
/// | level          | step (frames) | buffers | answer cost | wake-up slips | side-switch slips | dropped / early / slow / over-travel / wrong |
/// |----------------|---------------|---------|-------------|---------------|-------------------|---------------------------------------------|
/// | Easy           | 4 to 8        | no      | 0           | 150%          | 200%              | 20 / 20 / 30 / 15 / 15                      |
/// | Normal         | 3 to 6        | no      | 0           | 150%          | 200%              | 25 / 25 / 20 / 15 / 15                      |
/// | Difficult      | 2 to 4        | no      | 0           | 150%          | 200%              | 25 / 30 / 15 / 15 / 15                      |
/// | Very Difficult | 1 to 3        | yes     | 0           | 150%          | 200%              | 30 / 30 / 10 / 15 / 15                      |
pub const HANDS: [(Level, Hands); 4] = [
    (Level::Easy, Hands { step: (4, 8), buffers_anti_air: false, answer_cost: 0, wake_up_slips: 150, side_switch_slips: 200, slip_kinds: [20, 20, 30, 15, 15] }),
    (Level::Normal, Hands { step: (3, 6), buffers_anti_air: false, answer_cost: 0, wake_up_slips: 150, side_switch_slips: 200, slip_kinds: [25, 25, 20, 15, 15] }),
    (Level::Hard, Hands { step: (2, 4), buffers_anti_air: false, answer_cost: 0, wake_up_slips: 150, side_switch_slips: 200, slip_kinds: [25, 30, 15, 15, 15] }),
    (Level::VeryHard, Hands { step: (1, 3), buffers_anti_air: true, answer_cost: 0, wake_up_slips: 150, side_switch_slips: 200, slip_kinds: [30, 30, 10, 15, 15] }),
];

/// Machine hands: no failed inputs and no motion cost beyond the game's
/// own (each direction on one frame, the button on the next). Superhuman's
/// (ADR-0034), at a level whose [`Level::human_hands`] is `false`.
pub const MACHINE: Hands = Hands {
    step: (1, 1),
    buffers_anti_air: true,
    answer_cost: 0,
    wake_up_slips: 100,
    side_switch_slips: 100,
    slip_kinds: [0; 5],
};

/// The human line: the best human hands, Very Difficult's. The combo
/// searcher (CA2, `#371`) labels routes against it.
pub const fn human_line() -> Hands {
    Hands::of(Level::VeryHard)
}

impl Hands {
    /// `level`'s hands, from [`HANDS`]; [`MACHINE`] at a level without
    /// human hands.
    pub const fn of(level: Level) -> Hands {
        if !level.human_hands() {
            return MACHINE;
        }
        let mut i = 0;
        while i < HANDS.len() {
            if HANDS[i].0 as u8 == level as u8 {
                return HANDS[i].1;
            }
            i += 1;
        }
        MACHINE
    }

    /// Whether a motion can slip at all: some slip kind has weight.
    /// [`MACHINE`]'s cannot.
    pub const fn can_slip(&self) -> bool {
        let mut i = 0;
        while i < self.slip_kinds.len() {
            if self.slip_kinds[i] > 0 {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Percent chance a motion goes in cleanly in `situation`, from the
    /// tuner's clean rate in neutral (`neutral`): the situation scales its
    /// slips. Always 100 for hands that cannot slip.
    pub const fn clean(&self, neutral: u32, situation: EntrySituation) -> u32 {
        if !self.can_slip() {
            return 100;
        }
        let factor = match situation {
            EntrySituation::Neutral => 100,
            EntrySituation::WakeUp => self.wake_up_slips,
            EntrySituation::SideSwitch => self.side_switch_slips,
        };
        let slips = (100 - if neutral > 100 { 100 } else { neutral }) * factor / 100;
        100u32.saturating_sub(slips)
    }

    /// The mean frames a step lasts, in tenths.
    pub const fn mean_step_tenths(&self) -> u32 {
        (self.step.0 as u32 + self.step.1 as u32) * 5
    }

    /// The mean frames from the first of `directions` directions to the
    /// button, rounded: what an answer's timing reckons with.
    pub const fn motion_frames(&self, directions: u32) -> u32 {
        (directions.saturating_sub(1) * self.mean_step_tenths() + 5) / 10 + 1
    }

    /// One motion's step, drawn.
    pub(super) fn draw_step(&self, rng: &mut Rng) -> usize {
        let (low, high) = self.step;
        usize::from(low) + rng.below(u32::from(high.saturating_sub(low)) + 1) as usize
    }

    /// A slip kind among those `can` allows, drawn by weight; `None` when
    /// it allows none.
    pub(super) fn draw_slip(&self, rng: &mut Rng, can: impl Fn(Slip) -> bool) -> Option<Slip> {
        let weight = |slip: Slip| if can(slip) { self.slip_kinds[slip.index()] } else { 0 };
        let total: u32 = Slip::ALL.iter().map(|&s| weight(s)).sum();
        if total == 0 {
            return None;
        }
        let mut pick = rng.below(total);
        for slip in Slip::ALL {
            if pick < weight(slip) {
                return Some(slip);
            }
            pick -= weight(slip);
        }
        None
    }
}

/// What the hands did, counted over a CPU's life (PS10, `#396`): kept in
/// its state, so a test reads it from real spars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandsTally {
    /// Motions entered, and the sum of their steps' frames.
    pub motions: u32,
    pub step_frames: u32,
    /// The fewest and most frames a motion's step took (0 before any).
    pub fastest: u8,
    pub slowest: u8,
    /// Motions entered in each situation ([`EntrySituation::ALL`]'s
    /// order), and those that slipped.
    pub by_situation: [u32; 3],
    pub slipped_by_situation: [u32; 3],
    /// Slips of each kind ([`Slip::ALL`]'s order).
    pub slips: [u32; 5],
    /// Anti-airs entered from a first direction held while it watched.
    pub buffered: u32,
    /// The last motion (`None` before any): the move it was entering (the
    /// engine move it makes, [`crate::moves::MoveEntry::produces`]), its
    /// step, the motion window of the input reader it went through
    /// ([`Shape::window`]), its situation, the percent chance it had of
    /// going in cleanly, the slip kinds it could make ([`Slip::ALL`]'s
    /// order), its slip, and whether its first direction was held while it
    /// watched.
    pub last_move: u8,
    pub last_step: u8,
    pub last_window: Option<u8>,
    pub last_situation: Option<EntrySituation>,
    pub last_clean: u8,
    pub last_possible: [bool; 5],
    pub last_slip: Option<Slip>,
    pub last_buffered: bool,
}

crate::canonical::canonical_enum!(EntrySituation, "FairCpuEntrySituation.v1";
    Neutral => 0,
    WakeUp => 1,
    SideSwitch => 2,
);

crate::canonical::canonical_enum!(Slip, "FairCpuSlip.v1";
    Dropped => 0,
    Early => 1,
    SlowStep => 2,
    OverTravel => 3,
    WrongSpecial => 4,
);

crate::canonical::canonical_struct!(HandsTally, "FairCpuHandsTally.v3", {
    motions, step_frames, fastest, slowest, by_situation, slipped_by_situation, slips, buffered,
    last_move, last_step, last_window, last_situation, last_clean, last_possible, last_slip, last_buffered,
});

/// One motion as the hands entered it, for [`HandsTally::note`].
pub(super) struct Entered {
    pub produces: u8,
    pub step: usize,
    pub window: Option<usize>,
    pub situation: EntrySituation,
    pub clean: u32,
    pub possible: [bool; 5],
    pub slip: Option<Slip>,
    pub buffered: bool,
}

impl HandsTally {
    pub(super) fn note(&mut self, entered: Entered) {
        let Entered { produces, step, window, situation, clean, possible, slip, buffered } = entered;
        let step = step.min(usize::from(u8::MAX)) as u8;
        self.fastest = if self.motions == 0 { step } else { self.fastest.min(step) };
        self.slowest = self.slowest.max(step);
        self.motions += 1;
        self.step_frames += u32::from(step);
        self.by_situation[situation.index()] += 1;
        if let Some(slip) = slip {
            self.slipped_by_situation[situation.index()] += 1;
            self.slips[slip.index()] += 1;
        }
        self.buffered += u32::from(buffered);
        self.last_move = produces;
        self.last_step = step;
        self.last_window = window.map(|w| w.min(usize::from(u8::MAX)) as u8);
        self.last_situation = Some(situation);
        self.last_clean = clean.min(100) as u8;
        self.last_possible = possible;
        self.last_slip = slip;
        self.last_buffered = buffered;
    }
}

const DIRS: u16 = RIGHT | LEFT | DOWN | UP;

/// The first frame of `pads` with a button, or its length.
fn first_press(pads: &[u16]) -> usize {
    pads.iter().position(|&p| p & BUTTONS != 0).unwrap_or(pads.len())
}

/// The runs of one stick position before the first press: (start, length).
fn runs(pads: &[u16]) -> Vec<(usize, usize)> {
    let end = first_press(pads);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..end {
        match runs.last_mut() {
            Some((start, len)) if pads[*start] == pads[i] => *len += 1,
            _ => runs.push((i, 1)),
        }
    }
    runs
}

/// `pads` with each step of the motion before the press that lasts
/// [`STEP_FRAMES`] frames (not a charge, nor a jump's set-up) lasting `step`
/// instead.
pub(super) fn retime(pads: &[u16], step: usize) -> Vec<u16> {
    let runs = runs(pads);
    let end = first_press(pads);
    let mut out = Vec::with_capacity(pads.len());
    for &(start, len) in &runs {
        let len = if len == STEP_FRAMES { step } else { len };
        out.extend(std::iter::repeat_n(pads[start], len));
    }
    out.extend_from_slice(&pads[end..]);
    out
}

/// `pads` without their first run of a stick position, when it is `held`
/// (already given while it watched): the motion goes on from there.
pub(super) fn after_held(pads: &[u16], held: u16) -> Option<Vec<u16>> {
    let runs = runs(pads);
    match runs.first() {
        Some(&(0, len)) if runs.len() > 1 && pads[0] == held && held != 0 => Some(pads[len..].to_vec()),
        _ => None,
    }
}

/// Whether `slip` can be made of `pads` shaped as `shape` says.
pub(super) fn can_slip(pads: &[u16], slip: Slip, shape: &Shape) -> bool {
    let runs = runs(pads);
    let press = first_press(pads);
    let has_press = press < pads.len();
    let last_dir = pads.get(press).or(pads.last()).map_or(0, |&p| p & DIRS);
    match slip {
        Slip::Dropped => runs.len() >= 2 && motion_directions(pads) >= 3,
        Slip::Early => has_press && runs.len() >= 2,
        Slip::SlowStep => shape.window.is_some() && runs.len() >= 2 && runs[..runs.len() - 1].iter().any(|&(_, len)| len == shape.step),
        Slip::OverTravel => has_press && last_dir & (LEFT | RIGHT) != 0 && last_dir & UP == 0,
        Slip::WrongSpecial => has_press && shape.quarter_forward && walk_in(pads, shape).is_some(),
    }
}

/// The frames of walk a wrong special runs in from: as many as
/// [`WALK_IN_FRAMES`] the window leaves room for, the press still
/// [`WINDOW_MARGIN`] frames inside it; `None` for none.
fn walk_in(pads: &[u16], shape: &Shape) -> Option<usize> {
    let press = first_press(pads);
    let rest = pads[..press].iter().filter(|&&p| p != shape.fwd).count();
    let room = shape.window?.checked_sub(WINDOW_MARGIN + rest)?;
    let walk = WALK_IN_FRAMES.min(room);
    (walk >= 1).then_some(walk)
}

/// The distinct stick positions of the motion, up to and including the
/// one the press comes on.
fn motion_directions(pads: &[u16]) -> usize {
    let press = first_press(pads);
    let mut dirs: Vec<u16> = pads[..press.min(pads.len())].to_vec();
    if let Some(&p) = pads.get(press) {
        dirs.push(p & DIRS);
    }
    dirs.dedup();
    dirs.len()
}

/// `pads` slipped as `slip` makes them, shaped as `shape` says ([`can_slip`]
/// allowed it). The pad gives whatever that makes.
pub(super) fn slip(pads: &[u16], slip: Slip, shape: &Shape) -> Vec<u16> {
    let Shape { step, fwd, .. } = *shape;
    let runs = runs(pads);
    let press = first_press(pads);
    match slip {
        Slip::Dropped => {
            // The middle direction: the second run of three or more,
            // else the last run before the press.
            let (start, len) = if runs.len() >= 3 { runs[1] } else { runs[runs.len() - 1] };
            pads[..start].iter().chain(&pads[start + len..]).copied().collect()
        }
        Slip::Early => {
            // The buttons move earlier, to start on the run before the
            // press's direction.
            let press_dir = pads[press] & DIRS;
            let before = runs.iter().rev().find(|&&(start, _)| pads[start] & DIRS != press_dir).copied().unwrap_or(runs[0]);
            let to = (before.0 + before.1).saturating_sub(2);
            let shift = press - to;
            (0..pads.len())
                .map(|i| (pads[i] & DIRS) | pads.get(i + shift).map_or(0, |&p| p & BUTTONS))
                .collect()
        }
        Slip::SlowStep => {
            // The second-to-last step held past the window (the first if
            // that is all there is).
            let candidates: Vec<_> = runs[..runs.len() - 1].iter().filter(|&&(_, len)| len == step).collect();
            let &&(start, len) = candidates.last().expect("can_slip checked a step");
            let window = shape.window.expect("can_slip checked a window");
            let mut out = pads[..start].to_vec();
            out.extend(std::iter::repeat_n(pads[start], slow_step_frames(window).max(len)));
            out.extend_from_slice(&pads[start + len..]);
            out
        }
        Slip::OverTravel => {
            // Past the last direction to its up diagonal before the press,
            // held there.
            let last = pads[press] & DIRS;
            let up = UP | (last & (LEFT | RIGHT));
            let mut out = pads[..press].to_vec();
            out.extend([up, up]);
            out.extend(pads[press..].iter().map(|&p| up | (p & BUTTONS)));
            out
        }
        Slip::WrongSpecial => {
            // A walk forward first, and the press on down-forward: the
            // forward that ends the motion never comes on its own.
            let down_fwd = DOWN | fwd;
            let mut out = vec![fwd; walk_in(pads, shape).expect("can_slip checked the room")];
            out.extend(pads[..press].iter().filter(|&&p| p != fwd));
            out.extend(pads[press..].iter().map(|&p| if p & DIRS == fwd { down_fwd | (p & BUTTONS) } else { p }));
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: u16 = 0x10;
    /// A quarter circle forward facing right as the old play enters it:
    /// down 3, down-forward 3, forward 1, forward with the button 4, then
    /// forward.
    fn qcf() -> Vec<u16> {
        let mut pads = vec![DOWN; 3];
        pads.extend([DOWN | RIGHT; 3]);
        pads.push(RIGHT);
        pads.extend([RIGHT | B; 4]);
        pads.extend([RIGHT; 9]);
        pads
    }

    #[test]
    fn the_table_starts_from_the_research_at_both_ends_and_is_ordered() {
        assert_eq!(Hands::of(Level::VeryHard).step, (1, 3), "about 2 frames a step at the top");
        assert_eq!(Hands::of(Level::Easy).step, (4, 8), "4 to 8 at Easy");
        let order = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];
        for pair in order.windows(2) {
            let (low, high) = (Hands::of(pair[0]), Hands::of(pair[1]));
            assert!(low.mean_step_tenths() > high.mean_step_tenths(), "{pair:?}");
        }
        assert!(order.iter().all(|&l| l.human_hands() && Hands::of(l).can_slip()));
        assert!(!MACHINE.can_slip());
        assert_eq!(human_line(), Hands::of(Level::VeryHard));
    }

    #[test]
    fn a_neutral_fireball_is_cleaner_than_a_wake_up_reversal_than_a_side_switch() {
        for (level, hands) in HANDS {
            let neutral = super::super::Tuning::of(level).execution;
            let [n, w, s] = EntrySituation::ALL.map(|at| hands.clean(neutral, at));
            assert_eq!(n, neutral, "{level:?}");
            assert!(n > w && w > s, "{level:?}: {n} {w} {s}");
        }
        assert_eq!(MACHINE.clean(0, EntrySituation::SideSwitch), 100);
    }

    #[test]
    fn retiming_changes_only_the_motion_steps() {
        let pads = qcf();
        let one = retime(&pads, 1);
        assert_eq!(&one[..3], &[DOWN, DOWN | RIGHT, RIGHT]);
        assert_eq!(one[3], RIGHT | B, "the button on the frame after the last direction");
        assert_eq!(one.len(), pads.len() - 4);
        let eight = retime(&pads, 8);
        assert_eq!(runs(&eight), vec![(0, 8), (8, 8), (16, 1)]);
        // A charge is left alone.
        let mut charge = vec![LEFT; 40];
        charge.extend([RIGHT | B; 4]);
        assert_eq!(retime(&charge, 1), charge);
    }

    fn shape(step: usize, window: Option<usize>) -> Shape {
        Shape { step, fwd: RIGHT, quarter_forward: true, window }
    }

    #[test]
    fn each_slip_kind_makes_its_mistake() {
        let pads = retime(&qcf(), 2);
        let dirs = |p: &[u16]| {
            let mut d: Vec<u16> = p[..first_press(p)].to_vec();
            d.dedup();
            d
        };
        let s = shape(2, Some(28));
        for kind in Slip::ALL {
            assert!(can_slip(&pads, kind, &s), "{kind:?}");
        }
        assert_eq!(dirs(&slip(&pads, Slip::Dropped, &s)), vec![DOWN, RIGHT]);
        let early = slip(&pads, Slip::Early, &s);
        assert!(early[first_press(&early)] & DIRS != RIGHT, "the press comes before forward");
        let slow = slip(&pads, Slip::SlowStep, &s);
        assert!(runs(&slow).iter().any(|&(_, len)| len == slow_step_frames(28)));
        assert!(first_press(&slow) > 28 + 1, "the press comes after the window has closed");
        let over = slip(&pads, Slip::OverTravel, &s);
        assert_eq!(over[first_press(&over)] & DIRS, UP | RIGHT, "pressed on the jump's diagonal");
        let wrong = slip(&pads, Slip::WrongSpecial, &s);
        assert_eq!(dirs(&wrong), vec![RIGHT, DOWN, DOWN | RIGHT]);
        assert_eq!(wrong[first_press(&wrong)], DOWN | RIGHT | B);
        assert_eq!(runs(&wrong)[0], (0, WALK_IN_FRAMES));
        // A charge motion back then forward cannot be over-travelled into
        // anything but up-forward, nor walked into a dragon punch.
        assert!(!can_slip(&pads, Slip::WrongSpecial, &Shape { quarter_forward: false, ..s }));
        // Without a window to time out of or walk into, neither slip.
        assert!(!can_slip(&pads, Slip::SlowStep, &shape(2, None)));
        assert!(!can_slip(&pads, Slip::WrongSpecial, &shape(2, None)));
    }

    #[test]
    fn a_walked_in_wrong_special_is_pressed_inside_the_window() {
        // The 1987 trackers' own 18 frames: Easy's slowest steps leave no
        // room for a walk, a faster one a short walk.
        let slow = retime(&qcf(), 8);
        assert!(!can_slip(&slow, Slip::WrongSpecial, &shape(8, Some(18))));
        let seven = retime(&qcf(), 7);
        assert!(!can_slip(&seven, Slip::WrongSpecial, &shape(7, Some(18))));
        let six = retime(&qcf(), 6);
        let wrong = slip(&six, Slip::WrongSpecial, &shape(6, Some(18)));
        assert_eq!(runs(&wrong)[0], (0, 2), "two frames of walk");
        assert_eq!(first_press(&wrong), 18 - WINDOW_MARGIN);
        // Under the lenient 28 frames the whole walk fits.
        let wrong = slip(&slow, Slip::WrongSpecial, &shape(8, Some(28)));
        assert_eq!(runs(&wrong)[0], (0, WALK_IN_FRAMES));
        assert!(first_press(&wrong) <= 28 - WINDOW_MARGIN);
    }

    #[test]
    fn a_held_first_direction_is_not_entered_again() {
        let pads = retime(&qcf(), 2);
        assert_eq!(after_held(&pads, DOWN).unwrap()[0], DOWN | RIGHT);
        assert_eq!(after_held(&pads, RIGHT), None);
    }
}
