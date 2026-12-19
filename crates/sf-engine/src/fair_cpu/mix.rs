//! Mixing at guessing points (PS1, `#387`; spec `#386`, ADR-0035): where
//! the opponent has to guess what the stronger play does next, it chooses
//! among its strong options on purpose, instead of taking the best score
//! plus a little noise, and leans away from what it chose there before.
//!
//! **The guessing points** ([`GuessPoint`]): the opponent's wake-up (he is
//! knocked down or rising), its own attack just guarded, and strike or
//! throw at close range (in throw range in close neutral).
//!
//! **What it chooses between** ([`MixKind`]): a strike, a throw, or
//! holding back (a guard, a wait, a walk). A game plan is the kind of the
//! first step that strikes, throws or guards over his rise
//! ([`plan_kind`]).
//!
//! **The choice** ([`pick`]) is the opponent's guess, then the move: it
//! chooses a kind first, then one of that kind's options.
//! - First each option loses [`Tuning::mix_avoid`] score points for each
//!   of its own last [`Tuning::mix_memory`] choices at that kind of
//!   guessing point that was of its kind: what has worked still scores up
//!   (the stronger play's `leans_on_what_works`), and repeating itself
//!   scores down, in the same points. A level whose number is below 0
//!   gains them instead: it leans toward what it just did, a habit.
//! - **Exploit until he adapts** (the maintainer's ruling): an option of a
//!   kind its habit memory says he keeps losing to there
//!   ([`super::habit::Habits::beaten_by`]: a throw on one who never techs)
//!   loses nothing for its repeats. Once his answers change, the faded
//!   memory stops saying so, and it leans away from them again.
//! - Holding back is a kind it mixes in only where it is strong: its best
//!   option before any leaning away, or one he keeps losing to. Leaning
//!   away from its repeated attacks never turns them into waits, so the
//!   top level keeps its pressure. Elsewhere it holds back only as often
//!   as before mixing: when its best hold beats the best of the rest, each
//!   with the level's [`Tuning::pick_noise`].
//! - A kind scores as its best option. The strong kinds are those within
//!   [`Tuning::mix_band`] of the best kind. The best weighs 100 and one at
//!   the band's edge [`Tuning::mix_even`]; those between, in proportion.
//!   The play style tilts each ([`StyleNumbers::mix_tilt`]: 100, HOME's
//!   everywhere, tilts nothing). One is drawn by weight ([`kind_weights`]).
//! - **Strikes lead up close** (the maintainer's ruling): at close range,
//!   with a strike and a strong throw to choose between (scored within
//!   [`Tuning::mix_band`] of the best strike), a throw weighs as a
//!   strike scored alike times [`Tuning::mix_close_throw`] percent against
//!   the strike's rest (about a quarter at the top level), and each leans
//!   away from its repeats there beyond its share, or toward it when short
//!   ([`share_lean`]), so it mixes at its share and not at even odds. Where
//!   his habits say he keeps losing to throws, the share is
//!   [`Tuning::mix_close_exploit`]'s, whatever the throw scores (his habits
//!   make it strong), and throws are not leaned away from. A weak throw
//!   has no share: it is an option like any other, weighed as it scores.
//!   A style's throw number tilts it after. Easy's share of 0 weighs them
//!   as they score.
//! - Within the kind drawn he has already had to guess, so it takes the
//!   option on merit, as before mixing: its best with the level's
//!   [`Tuning::pick_noise`]. Spread evenly, a poke took the place of the
//!   route its fighter scores above it. At its own plans' guessing points
//!   the plain throw is an option only where it has no throw plan of its
//!   own there (a command throw), as its plans came before its single
//!   choices before mixing.
//!
//! **By level**, in the tuning table, by the maintainer's ruling "Easy
//! repeats, Very Hard near chance": Easy's band is narrow, its weights
//! steep, and it remembers only its last choice and leans toward it, so it
//! has habits a player can learn and punish. Each level up mixes among
//! more, more evenly, and leans less toward its repeats; Very Hard leans a
//! little away from them, only as far as keeps its last choice telling a
//! reader next to nothing of its next: leaning harder against its own
//! history would make it predictably alternate. A level that does not mix on
//! purpose ([`super::Level::mixes`]: Superhuman, when it comes) takes its
//! best option as before.
//!
//! **The memory** ([`OwnChoices`]) is this match's: it starts empty with
//! every match, like the habit memory of the opponent. Only the stronger
//! play keeps or reads it; with the switch off the play is unchanged.

use super::cast::Tool;
use super::game::{Act, GamePlan, Situation};
use super::style::StyleNumbers;
use super::tuning::Tuning;
use super::{Choice, Rng};

/// A kind of guessing point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuessPoint {
    /// The opponent is knocked down or rising.
    Wakeup,
    /// Its own attack was just guarded.
    Blocked,
    /// Strike or throw, in throw range in close neutral.
    Close,
}

impl GuessPoint {
    pub const ALL: [GuessPoint; 3] = [GuessPoint::Wakeup, GuessPoint::Blocked, GuessPoint::Close];

    /// The guessing point the judged `situation` is, if any; `close` says
    /// a throw reaches him there, open to it (`FairCpu::throw_open`, the
    /// one definition its plans and its single choices share).
    pub(super) fn of(situation: Situation, close: bool) -> Option<GuessPoint> {
        match situation {
            Situation::OpponentKnockedDown => Some(GuessPoint::Wakeup),
            Situation::ItWasBlocked => Some(GuessPoint::Blocked),
            Situation::NeutralClose if close => Some(GuessPoint::Close),
            _ => None,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// What it does at a guessing point, as the opponent has to guess it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MixKind {
    /// An attack: a normal, a special, a route, a meaty, a jump in.
    Strike,
    /// A throw, or a command throw.
    Throw,
    /// Holding back: a guard (over his rise, too), a wait or a walk.
    Hold,
}

impl MixKind {
    pub const ALL: [MixKind; 3] = [MixKind::Strike, MixKind::Throw, MixKind::Hold];

    fn code(self) -> u8 {
        self as u8 + 1
    }

    fn from_code(code: u8) -> Option<MixKind> {
        MixKind::ALL.get(usize::from(code).checked_sub(1)?).copied()
    }
}

/// The kind of one of its single choices.
pub(super) fn choice_kind(choice: Choice) -> MixKind {
    match choice {
        Choice::Throw => MixKind::Throw,
        Choice::Wait | Choice::Guard | Choice::Retreat | Choice::Approach | Choice::JumpBack => MixKind::Hold,
        Choice::Normal { .. } | Choice::Combo | Choice::Cancel { .. } | Choice::Special(_) | Choice::JumpIn => MixKind::Strike,
    }
}

/// A game plan's step that throws: a throw, or a command throw. Its mixing
/// and its play style's throw number read throws alike.
pub(super) fn throws(act: Act) -> bool {
    matches!(act, Act::Do(Choice::Throw) | Act::Tool(Tool::CommandThrow) | Act::MeatyThrow)
}

/// The kind of a game plan: that of its first step that strikes, throws
/// or guards over his rise. Walks and waits before it are its set-up; a
/// plan of nothing else holds back.
pub(super) fn plan_kind(plan: &GamePlan) -> MixKind {
    for step in plan.steps {
        if throws(step.act) {
            return MixKind::Throw;
        }
        match step.act {
            Act::GuardRise | Act::WaitToPunish => return MixKind::Hold,
            Act::Do(choice) => {
                let kind = choice_kind(choice);
                if kind != MixKind::Hold {
                    return kind;
                }
            }
            Act::Reach { .. }
            | Act::JumpIn { .. }
            | Act::Route(_)
            | Act::Meaty { .. }
            | Act::Shot
            | Act::LongPoke
            | Act::Footsie
            | Act::Tool(_)
            | Act::Era(_) => return MixKind::Strike,
            // A meaty throw is one of the throws taken above.
            Act::MeatyThrow | Act::Edge | Act::Step { .. } | Act::Space(_) | Act::Rush => {}
        }
    }
    MixKind::Hold
}

/// The most of its own last choices it can remember at each kind of
/// guessing point ([`Tuning::mix_memory`]'s ceiling).
pub const MIX_KEPT: usize = 4;

/// Its own choices at each kind of guessing point this match: the last
/// [`MIX_KEPT`], newest first, whether each was of a kind his habits said
/// he keeps losing to there (exempt from leaning away, the maintainer's
/// ruling "exploit until he adapts"), and how many it has made.
///
/// Holding back (a wait, a walk, a guard) is a choice where a moment at a
/// guessing point passes with no strike or throw: it is noted once, and
/// stays open while the moment lasts (`held`), so a strike or throw it then
/// commits to there takes its place; a moment it holds through keeps the
/// hold. Once it has committed in a moment (`committed`), a hold there is
/// no new choice. Each strike or throw is one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnChoices {
    recent: [[u8; MIX_KEPT]; 3],
    /// Bit `i` at `point`: `recent[point][i]` was of a kind
    /// [`super::habit::Habits::beaten_by`] named there when it chose it.
    exempt: [u8; 3],
    made: [u16; 3],
    /// Bit `point`: its newest choice there is a hold in the moment still
    /// going on.
    held: u8,
    /// Bit `point`: it has struck or thrown in the moment still going on.
    committed: u8,
}

crate::canonical::canonical_struct!(OwnChoices, "FairCpuOwnChoices.v3", { recent, exempt, made, held, committed });

impl OwnChoices {
    /// Nothing chosen yet this match.
    pub fn is_empty(&self) -> bool {
        self.made == [0; 3]
    }

    /// How many choices it has made at `point` this match (to `u16::MAX`).
    pub fn made(&self, point: GuessPoint) -> u16 {
        self.made[point.index()]
    }

    /// Its last choice at `point`.
    pub fn last(&self, point: GuessPoint) -> Option<MixKind> {
        MixKind::from_code(self.recent[point.index()][0])
    }

    /// Whether its last choice at `point` was of a kind he keeps losing to
    /// there, exempt from leaning away (the maintainer's ruling, "exploit
    /// until he adapts"): a repeat it made for that, not a free choice.
    pub fn last_exempt(&self, point: GuessPoint) -> bool {
        self.exempt[point.index()] & 1 != 0
    }

    /// Note a choice of `kind` at `point`, `exempt` if his habits said he
    /// keeps losing to that kind there: a hold once per moment with no
    /// strike or throw in it, a strike or throw in place of that hold, or
    /// as a new choice.
    pub(super) fn record(&mut self, point: GuessPoint, kind: MixKind, exempt: bool) {
        let bit = 1 << point.index();
        // His wake-up and its own blocked attack are one guess each: what
        // it first commits to there. Up close each strike or throw is one.
        let once = point != GuessPoint::Close && self.committed & bit != 0;
        if once || (kind == MixKind::Hold && (self.held | self.committed) & bit != 0) {
            return;
        }
        let recent = &mut self.recent[point.index()];
        let marks = &mut self.exempt[point.index()];
        if self.held & bit == 0 {
            recent.copy_within(..MIX_KEPT - 1, 1);
            *marks = (*marks << 1) & ((1 << MIX_KEPT) - 1);
            self.made[point.index()] = self.made[point.index()].saturating_add(1);
        }
        recent[0] = kind.code();
        *marks = (*marks & !1) | u8::from(exempt);
        if kind == MixKind::Hold {
            self.held |= bit;
        } else {
            self.held &= !bit;
            self.committed |= bit;
        }
    }

    /// The moment at each guessing point but `now` (the one it is at, if
    /// any) is over: a hold noted there stays its choice.
    pub(super) fn moment(&mut self, now: Option<GuessPoint>) {
        let keep = now.map_or(0, |point| 1 << point.index());
        self.held &= keep;
        self.committed &= keep;
    }

    /// How many of its last `memory` choices at `point` were of `kind`.
    fn remembered(&self, point: GuessPoint, kind: MixKind, memory: u8) -> usize {
        let memory = usize::from(memory).min(MIX_KEPT);
        self.recent[point.index()][..memory].iter().filter(|&&code| code == kind.code()).count()
    }
}

/// Each option's score less what it leans away from: [`Tuning::mix_avoid`]
/// ([`Tuning::mix_avoid_blocked`] at the Blocked point) for each of its own last [`Tuning::mix_memory`] choices at `point` of
/// the option's kind (a number below 0 adds, a habit). An option scored at
/// nothing or below stays out, and
/// one of a kind `beaten` says he keeps losing to keeps its score.
fn avoided(options: &[(MixKind, i32)], point: GuessPoint, tune: &Tuning, own: &OwnChoices, beaten: [bool; 3]) -> Vec<i32> {
    options
        .iter()
        .map(|&(kind, score)| {
            if score <= 0 || beaten[kind as usize] {
                return score;
            }
            let repeats = own.remembered(point, kind, tune.mix_memory) as i32;
            let avoid = if point == GuessPoint::Blocked { tune.mix_avoid_blocked } else { tune.mix_avoid };
            (score - avoid * repeats).max(1)
        })
        .collect()
}

/// The weight of a score `score` against the best `top`: 100 times 100 for
/// the best, [`Tuning::mix_even`] times 100 at the band's edge, nothing
/// outside it.
fn weight(score: i32, top: i32, tune: &Tuning) -> u64 {
    let band = tune.mix_band.max(0);
    if score <= 0 || score < top - band {
        return 0;
    }
    let even = u64::from(tune.mix_even.min(100));
    let (above, span) = if band == 0 { (1, 1) } else { (u64::try_from(score - (top - band)).unwrap_or(0), band as u64) };
    even * 100 + (100 - even) * 100 * above / span
}

/// The best of `scores` among `options` of each kind ([`MixKind::ALL`]'s
/// order), 0 for a kind with none.
fn best_of_kinds(options: &[(MixKind, i32)], scores: &[i32]) -> [i32; 3] {
    MixKind::ALL.map(|kind| options.iter().zip(scores).filter(|(o, _)| o.0 == kind).map(|(_, &score)| score).max().unwrap_or(0))
}

/// The best score of each kind among `options` before any leaning away.
fn raw_best(options: &[(MixKind, i32)]) -> [i32; 3] {
    let raw: Vec<i32> = options.iter().map(|o| o.1).collect();
    best_of_kinds(options, &raw)
}

/// Holding back is a choice it mixes in only where it is strong: its best
/// option before any leaning away, or what he keeps losing to (`beaten`).
/// Its repeats of an attack do not turn it into a wait.
fn hold_strong(options: &[(MixKind, i32)], beaten: [bool; 3]) -> bool {
    let raw = raw_best(options);
    beaten[MixKind::Hold as usize] || raw[MixKind::Hold as usize] >= raw[MixKind::Strike as usize].max(raw[MixKind::Throw as usize])
}

/// The weight of each kind ([`MixKind::ALL`]'s order) among `options`
/// (its kind and score) at `point`: 0 for a kind with no option, or none
/// strong. `beaten` are the kinds his habits say he keeps losing to there
/// ([`super::habit::Habits::beaten_by`]). See the module docs.
pub(super) fn kind_weights(options: &[(MixKind, i32)], point: GuessPoint, tune: &Tuning, style: &StyleNumbers, own: &OwnChoices, beaten: [bool; 3]) -> [u64; 3] {
    let hold_strong = hold_strong(options, beaten);
    let hold = MixKind::Hold as usize;
    let scores = avoided(options, point, tune, own, beaten);
    let mut best = best_of_kinds(options, &scores);
    if !hold_strong {
        best[hold] = 0;
    }
    let share = close_share(options, point, tune, beaten);
    if let Some(share) = share {
        let (strike, throw) = (MixKind::Strike as usize, MixKind::Throw as usize);
        let base = raw_best(options)[strike];
        best[strike] = base - share_lean(own, point, MixKind::Strike, 100 - share, tune, false);
        best[throw] = base - share_lean(own, point, MixKind::Throw, share, tune, beaten[throw]);
    }
    let top = best.iter().copied().max().unwrap_or(0);
    std::array::from_fn(|at| {
        let mut weight = weight(best[at], top, tune);
        if let Some(share) = share.filter(|_| MixKind::ALL[at] == MixKind::Throw) {
            weight = weight * u64::from(share) / u64::from(100 - share);
        }
        weight * u64::from(style.mix_tilt(point, MixKind::ALL[at])) / 100
    })
}

/// The share of strike-or-throw choices throws take up close (the
/// maintainer's ruling, strikes lead): [`Tuning::mix_close_throw`] where
/// the throw is a strong option, scored within [`Tuning::mix_band`] of the
/// best strike, or [`Tuning::mix_close_exploit`] where his habits say he
/// keeps losing to throws (which makes it strong, whatever it scores).
/// `None` elsewhere, at a level that weighs them as they score (a share of
/// 0), without both a strike and a throw to choose between, or with only a
/// weak throw, which weighs as it scores.
fn close_share(options: &[(MixKind, i32)], point: GuessPoint, tune: &Tuning, beaten: [bool; 3]) -> Option<u32> {
    let exploit = beaten[MixKind::Throw as usize];
    let share = if exploit { tune.mix_close_exploit } else { tune.mix_close_throw };
    let raw = raw_best(options);
    let (strike, throw) = (raw[MixKind::Strike as usize], raw[MixKind::Throw as usize]);
    let strong = exploit || throw >= strike - tune.mix_band.max(0);
    (point == GuessPoint::Close && share > 0 && strike > 0 && throw > 0 && strong).then_some(share.min(99))
}

/// Up close, what a kind of `share` percent leans away from: its repeats
/// among its remembered choices there beyond its share of them, or toward
/// it, as many short ([`Tuning::mix_avoid`] points each; a number below 0
/// leans the other way, toward the kind it has been choosing). A kind he
/// keeps losing to (`beaten`) is never leaned away from.
fn share_lean(own: &OwnChoices, point: GuessPoint, kind: MixKind, share: u32, tune: &Tuning, beaten: bool) -> i32 {
    let memory = usize::from(tune.mix_memory).min(MIX_KEPT).min(usize::from(own.made(point)));
    let over = own.remembered(point, kind, memory as u8) as i32 * 100 - memory as i32 * share as i32;
    let lean = tune.mix_avoid * over / 100;
    if beaten { lean.min(0) } else { lean }
}

/// Draw one of `weights` by weight: its place, or `None` when all are
/// nothing.
fn draw(rng: &mut Rng, weights: &[u64]) -> Option<usize> {
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let mut roll = u64::from(rng.below(u32::try_from(total).unwrap_or(u32::MAX)));
    for (at, &weight) in weights.iter().enumerate() {
        if roll < weight {
            return Some(at);
        }
        roll -= weight;
    }
    weights.iter().rposition(|&weight| weight > 0)
}

/// Which of `options` (its kind and score) it takes at `point`: a kind
/// by [`kind_weights`], then one of its options. With none scored above
/// nothing, the first best.
pub(super) fn pick(rng: &mut Rng, options: &[(MixKind, i32)], point: GuessPoint, tune: &Tuning, style: &StyleNumbers, own: &OwnChoices, beaten: [bool; 3]) -> usize {
    let first_best = || options.iter().enumerate().max_by_key(|&(at, o)| (o.1, std::cmp::Reverse(at))).map_or(0, |(at, _)| at);
    // Where holding back is not strong it is not mixed in, but keeps the
    // chance it had before mixing: its best option against the best of the
    // rest, each with the level's noise.
    let raw = raw_best(options);
    if raw[MixKind::Hold as usize] > 0 && !hold_strong(options, beaten) {
        let noise = tune.pick_noise.max(1);
        let rest = raw[MixKind::Strike as usize].max(raw[MixKind::Throw as usize]);
        if raw[MixKind::Hold as usize] + rng.below(noise) as i32 > rest + rng.below(noise) as i32 {
            let hold = options.iter().enumerate().filter(|(_, o)| o.0 == MixKind::Hold).max_by_key(|&(at, o)| (o.1, std::cmp::Reverse(at)));
            if let Some((at, _)) = hold {
                return at;
            }
        }
    }
    let Some(kind) = draw(rng, &kind_weights(options, point, tune, style, own, beaten)).map(|at| MixKind::ALL[at]) else {
        return first_best();
    };
    // Within the kind drawn he has already had to guess: it takes the
    // option on merit, as before mixing, its best with the level's noise.
    let noise = tune.pick_noise.max(1);
    let mut chosen: Option<(usize, i32)> = None;
    for (at, option) in options.iter().enumerate() {
        if option.0 != kind || option.1 <= 0 {
            continue;
        }
        let score = option.1 + rng.below(noise) as i32;
        if chosen.is_none_or(|(_, top)| score > top) {
            chosen = Some((at, score));
        }
    }
    chosen.map_or_else(first_best, |(at, _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::{Level, PlayStyle};

    #[test]
    fn a_kind_reads_back_from_its_code_and_none_from_zero() {
        for kind in MixKind::ALL {
            assert_eq!(MixKind::from_code(kind.code()), Some(kind));
        }
        assert_eq!(MixKind::from_code(0), None);
    }

    /// A hold is the moment's choice until it commits there: a strike after
    /// it in the same moment takes its place, and holds in a row are one;
    /// up close each strike or throw is one, on his wake-up only the first.
    #[test]
    fn a_hold_is_one_choice_per_moment_and_a_commitment_after_it_takes_its_place() {
        let mut own = OwnChoices::default();
        own.record(GuessPoint::Close, MixKind::Hold, false);
        own.record(GuessPoint::Close, MixKind::Hold, false);
        assert_eq!((own.made(GuessPoint::Close), own.last(GuessPoint::Close)), (1, Some(MixKind::Hold)));
        own.record(GuessPoint::Close, MixKind::Strike, false);
        assert_eq!((own.made(GuessPoint::Close), own.last(GuessPoint::Close)), (1, Some(MixKind::Strike)));
        own.record(GuessPoint::Close, MixKind::Strike, false);
        assert_eq!(own.made(GuessPoint::Close), 2, "a strike is a choice of its own");
        own.record(GuessPoint::Close, MixKind::Hold, false);
        own.moment(Some(GuessPoint::Close));
        own.record(GuessPoint::Close, MixKind::Hold, false);
        assert_eq!((own.made(GuessPoint::Close), own.last(GuessPoint::Close)), (2, Some(MixKind::Strike)), "it has committed in this moment");
        own.moment(None);
        own.record(GuessPoint::Close, MixKind::Hold, false);
        own.moment(None);
        own.record(GuessPoint::Close, MixKind::Hold, false);
        assert_eq!(own.made(GuessPoint::Close), 4, "a new moment, a new choice");
        assert_eq!(own.remembered(GuessPoint::Close, MixKind::Hold, 2), 2);
        // His wake-up is one guess: what it first commits to there.
        own.record(GuessPoint::Wakeup, MixKind::Hold, false);
        own.record(GuessPoint::Wakeup, MixKind::Strike, false);
        own.record(GuessPoint::Wakeup, MixKind::Throw, false);
        own.record(GuessPoint::Wakeup, MixKind::Hold, false);
        assert_eq!((own.made(GuessPoint::Wakeup), own.last(GuessPoint::Wakeup)), (1, Some(MixKind::Strike)));
        own.moment(None);
        own.record(GuessPoint::Wakeup, MixKind::Strike, false);
        assert_eq!(own.made(GuessPoint::Wakeup), 2);
    }

    #[test]
    fn the_memory_keeps_its_last_choices_newest_first_per_point() {
        let mut own = OwnChoices::default();
        assert!(own.is_empty());
        own.record(GuessPoint::Close, MixKind::Throw, false);
        own.record(GuessPoint::Close, MixKind::Strike, false);
        own.record(GuessPoint::Wakeup, MixKind::Hold, false);
        assert_eq!(own.last(GuessPoint::Close), Some(MixKind::Strike));
        assert_eq!(own.last(GuessPoint::Blocked), None);
        assert_eq!((own.made(GuessPoint::Close), own.made(GuessPoint::Wakeup)), (2, 1));
        assert_eq!(own.remembered(GuessPoint::Close, MixKind::Throw, 1), 0);
        assert_eq!(own.remembered(GuessPoint::Close, MixKind::Throw, 2), 1);
        for _ in 0..10 {
            own.record(GuessPoint::Close, MixKind::Hold, false);
            own.moment(None);
        }
        assert_eq!(own.remembered(GuessPoint::Close, MixKind::Hold, 4), MIX_KEPT);
        assert!(!own.is_empty());
    }

    /// Each choice keeps whether it was exempt (the exploit's), and a
    /// strike after a hold in the same moment takes the hold's mark with
    /// its place.
    #[test]
    fn each_choice_keeps_whether_the_exploit_made_it() {
        let mut own = OwnChoices::default();
        own.record(GuessPoint::Blocked, MixKind::Throw, true);
        assert!(own.last_exempt(GuessPoint::Blocked));
        assert!(!own.last_exempt(GuessPoint::Close));
        own.moment(None);
        own.record(GuessPoint::Blocked, MixKind::Hold, true);
        own.record(GuessPoint::Blocked, MixKind::Strike, false);
        assert_eq!((own.made(GuessPoint::Blocked), own.last(GuessPoint::Blocked)), (2, Some(MixKind::Strike)));
        assert!(!own.last_exempt(GuessPoint::Blocked), "the strike in the hold's place is free");
        assert_eq!(own.exempt[GuessPoint::Blocked.index()], 0b10, "the throw before it keeps its mark");
        for _ in 0..MIX_KEPT {
            own.moment(None);
            own.record(GuessPoint::Blocked, MixKind::Strike, false);
        }
        assert_eq!(own.exempt[GuessPoint::Blocked.index()], 0, "marks past the memory are forgotten");
    }

    /// HOME tilts nothing: its weights are the level's own.
    #[test]
    fn homes_tilt_is_neutral_at_every_point_and_kind() {
        let home = StyleNumbers::of(PlayStyle::Home);
        for point in GuessPoint::ALL {
            for kind in MixKind::ALL {
                assert_eq!(home.mix_tilt(point, kind), 100, "{point:?} {kind:?}");
            }
        }
    }

    /// The maintainer's ruling, "exploit until he adapts": a kind he keeps
    /// losing to keeps its score however often it repeated; the others
    /// still lean away from their repeats.
    #[test]
    fn a_kind_he_keeps_losing_to_is_not_avoided_for_repeating() {
        let tune = Tuning::of(Level::VeryHard);
        let options = [(MixKind::Strike, 60), (MixKind::Throw, 60)];
        let mut own = OwnChoices::default();
        for _ in 0..MIX_KEPT {
            own.record(GuessPoint::Close, MixKind::Throw, false);
            own.record(GuessPoint::Close, MixKind::Strike, false);
        }
        let lean = avoided(&options, GuessPoint::Close, &tune, &own, [false; 3]);
        assert!(lean[0] < 60 && lean[1] < 60, "{lean:?}");
        let throws_win = avoided(&options, GuessPoint::Close, &tune, &own, [false, true, false]);
        assert!(throws_win[0] < 60 && throws_win[1] == 60, "{throws_win:?}");
    }

    /// The maintainer's ruling, "Easy repeats, Very Hard near chance":
    /// Easy leans toward the kind it chose last (a habit to learn and
    /// punish), each level up less, and Very Hard a little away from its
    /// repeats.
    #[test]
    fn easy_leans_toward_its_last_choice_and_very_hard_away() {
        let home = StyleNumbers::of(PlayStyle::Home);
        let options = [(MixKind::Strike, 60), (MixKind::Throw, 60)];
        let mut own = OwnChoices::default();
        own.record(GuessPoint::Wakeup, MixKind::Throw, false);
        let easy = kind_weights(&options, GuessPoint::Wakeup, &Tuning::of(Level::Easy), &home, &own, [false; 3]);
        assert!(easy[1] > easy[0], "Easy throws again: {easy:?}");
        let very = kind_weights(&options, GuessPoint::Wakeup, &Tuning::of(Level::VeryHard), &home, &own, [false; 3]);
        assert!(very[0] > very[1], "Very Hard leans away: {very:?}");
        let avoid = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard].map(|level| Tuning::of(level).mix_avoid);
        assert!(avoid[0] < 0 && avoid.windows(2).all(|w| w[0] <= w[1]), "{avoid:?}");
    }

    /// Holding back is mixed in only where it is its best option anyway, or
    /// he keeps losing to it: repeated attacks do not turn into waits.
    #[test]
    fn holding_back_is_mixed_in_only_where_it_is_strong() {
        let tune = Tuning::of(Level::VeryHard);
        let home = StyleNumbers::of(PlayStyle::Home);
        let options = [(MixKind::Strike, 60), (MixKind::Hold, 58)];
        let mut own = OwnChoices::default();
        for _ in 0..MIX_KEPT {
            own.record(GuessPoint::Blocked, MixKind::Strike, false);
        }
        let weights = kind_weights(&options, GuessPoint::Blocked, &tune, &home, &own, [false; 3]);
        assert!(weights[0] > 0 && weights[2] == 0, "{weights:?}");
        let baited = kind_weights(&options, GuessPoint::Blocked, &tune, &home, &own, [false, false, true]);
        assert!(baited[2] > 0, "{baited:?}");
        let best = kind_weights(&[(MixKind::Strike, 50), (MixKind::Hold, 58)], GuessPoint::Blocked, &tune, &home, &own, [false; 3]);
        assert!(best[2] > 0, "{best:?}");
    }

    /// The maintainer's ruling, strikes lead up close: a strong throw
    /// (within the level's band of the best strike) weighs its level's share
    /// against a strike, however far above it scores, and its exploit share
    /// where he keeps losing to throws, however it scores; a weak throw
    /// weighs as it scores, outside the band nothing. Easy and the other
    /// guessing points weigh them as they score.
    #[test]
    fn up_close_a_strong_throw_takes_the_levels_share_and_its_exploit_share_where_he_keeps_losing_to_them() {
        let home = StyleNumbers::of(PlayStyle::Home);
        let own = OwnChoices::default();
        let share = |w: [u64; 3]| w[1] * 1000 / (w[0] + w[1]);
        for level in [Level::Normal, Level::Hard, Level::VeryHard] {
            let tune = Tuning::of(level);
            let edge = 60 - tune.mix_band;
            for throw in [60, 90, edge, edge - 1, 30] {
                let options = [(MixKind::Strike, 60), (MixKind::Throw, throw)];
                let w = kind_weights(&options, GuessPoint::Close, &tune, &home, &own, [false; 3]);
                if throw >= edge {
                    assert!(share(w).abs_diff(u64::from(tune.mix_close_throw) * 10) <= 1, "{level:?} {options:?} {w:?}");
                } else {
                    assert_eq!(w[1], 0, "a weak throw weighs as it scores, outside the band: {level:?} {options:?} {w:?}");
                }
                let beaten = kind_weights(&options, GuessPoint::Close, &tune, &home, &own, [false, true, false]);
                assert!(share(beaten).abs_diff(u64::from(tune.mix_close_exploit) * 10) <= 1, "{level:?} {options:?} {beaten:?}");
                assert!(tune.mix_close_exploit > tune.mix_close_throw);
            }
        }
        let options = [(MixKind::Strike, 60), (MixKind::Throw, 60)];
        let easy = kind_weights(&options, GuessPoint::Close, &Tuning::of(Level::Easy), &home, &own, [false; 3]);
        assert_eq!(easy[0], easy[1]);
        let wakeup = kind_weights(&options, GuessPoint::Wakeup, &Tuning::of(Level::VeryHard), &home, &own, [false; 3]);
        assert_eq!(wakeup[0], wakeup[1]);
        assert!((20..=30).contains(&Tuning::of(Level::VeryHard).mix_close_throw));
    }

    /// Up close each kind leans away from its repeats beyond its share:
    /// strikes as often as their share lean nothing, a run of strikes
    /// leans toward the throw.
    #[test]
    fn up_close_each_kind_leans_away_only_from_repeats_beyond_its_share() {
        let tune = Tuning::of(Level::VeryHard);
        let mut own = OwnChoices::default();
        for kind in [MixKind::Strike, MixKind::Throw, MixKind::Strike, MixKind::Strike] {
            own.record(GuessPoint::Close, kind, false);
        }
        assert_eq!(share_lean(&own, GuessPoint::Close, MixKind::Strike, 75, &tune, false), 0);
        assert_eq!(share_lean(&own, GuessPoint::Close, MixKind::Throw, 25, &tune, false), 0);
        own.record(GuessPoint::Close, MixKind::Strike, false);
        own.record(GuessPoint::Close, MixKind::Strike, false);
        assert!(tune.mix_avoid > 0);
        assert_eq!(share_lean(&own, GuessPoint::Close, MixKind::Strike, 75, &tune, false), tune.mix_avoid);
        assert_eq!(share_lean(&own, GuessPoint::Close, MixKind::Throw, 25, &tune, false), -tune.mix_avoid);
        for _ in 0..MIX_KEPT {
            own.record(GuessPoint::Close, MixKind::Throw, false);
        }
        assert!(share_lean(&own, GuessPoint::Close, MixKind::Throw, 25, &tune, false) > 0);
        assert_eq!(share_lean(&own, GuessPoint::Close, MixKind::Throw, 25, &tune, true), 0);
    }

    /// A style's throw number tilts the throws at a guessing point, its
    /// patience the holding back (PS5 to PS7 set them).
    #[test]
    fn a_style_number_tilts_its_kind_at_a_guessing_point() {
        let tune = Tuning::of(Level::VeryHard);
        let options = [(MixKind::Strike, 60), (MixKind::Throw, 60), (MixKind::Hold, 60)];
        let own = OwnChoices::default();
        let home = kind_weights(&options, GuessPoint::Close, &tune, &StyleNumbers::of(PlayStyle::Home), &own, [false; 3]);
        // Strikes lead up close: a throw weighs a third of a strike scored
        // alike at Very Hard (a quarter of the two).
        assert!(home[0].abs_diff(3 * home[1]) <= 3, "{home:?}");
        let mut grappler = StyleNumbers::of(PlayStyle::Home);
        grappler.throw = 150;
        let tilted = kind_weights(&options, GuessPoint::Close, &tune, &grappler, &own, [false; 3]);
        assert!(tilted[1] > home[1] && tilted[0] == home[0]);
        let mut turtle = StyleNumbers::of(PlayStyle::Home);
        turtle.patience = 150;
        let tilted = kind_weights(&options, GuessPoint::Wakeup, &tune, &turtle, &own, [false; 3]);
        assert!(tilted[2] > home[2]);
    }
}
