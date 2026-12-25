//! Drift (PS9, `#395`; spec `#386`, ADR-0035): within its play style, a
//! stronger Fair CPU leans toward what is working against this opponent,
//! and back when that stops working.
//!
//! **One way or the other.** Drift runs along one line, from going in to
//! holding him out. Each exchange it sees ([`Drift::exchange`]: a hit
//! reaction of his beginning, its hit landed, or of its own, his did) is
//! put down to one [`Approach`] by what the screen showed of the moments
//! before it ([`Drift::watch`]), on the frames its reaction delay shows it,
//! as everything else it decides from (ADR-0026): the gap each one's own
//! walk, dash or jump closed (an attack drawn on the ground or a hit's
//! knockback is no step), each a running sum that fades by a sixteenth a
//! frame, and the gap between their centres, a running average. The
//! exchange is weighed before the frame it shows is watched. The CPU
//! closing the distance ([`MOVED`] pixels more than he did) is
//! [`Approach::In`]; him closing it, or the CPU backing off, is
//! [`Approach::Out`]; neither, it is in up close (within
//! [`Tuning::drift_close`]) and out from farther. Nothing of his inputs or
//! memory is read, nor its own plans: what came of where it fought.
//!
//! **The evidence.** Its hit going in, or his when it held him out, is
//! evidence for going in; the other two for holding him out. A trade is
//! none.
//!
//! **Inertia.** The evidence one way, less the evidence the other, must
//! come to [`Tuning::drift_notice`] exchanges before it drifts a step
//! ([`Tuning::drift_step`] percent of the way); the higher levels notice
//! sooner. A step taken holds for [`Tuning::drift_hold`] frames, in which
//! no step is taken either way, and its evidence is spent: so no change of
//! direction comes without that many exchanges after it, nor within the
//! hold.
//!
//! **Reach.** The lean goes no farther than [`Tuning::drift_reach`]
//! percent of the way, by level: Easy partway, so it always reads as its
//! style; Very Difficult all the way. What it leans toward is a style's
//! numbers ([`Approach::pole`]): RUSHDOWN's going in, ZONING's holding him
//! out, or its own style's where that is already the way it leans
//! (RUSHDOWN and GRAPPLER go in, ZONING and TURTLE hold him out): a style
//! drifting the way it already plays stays itself. Each number of its
//! style moves toward the pole's by the lean ([`Drift::over`]); its focus
//! and its own game plans become the pole's only at full drift, so a
//! stuffed rushdown fighter at Very Difficult becomes a full zoner.
//!
//! **Span.** The drift lasts the match, across its rounds, and starts
//! fresh at the next, as the habit memory does: every level starts each
//! match in its style. Only the stronger play drifts, and only at a level
//! that does ([`super::Level::drifts`]); Superhuman, when it comes, has no
//! drift (ADR-0034). Drift draws no random numbers.
//!
//! **The order of authority.** The round posture ([`super::posture`]) is
//! taken over the drifted numbers: the round's state outranks the style
//! and its drift.

use super::style::{PlayStyle, StyleKnobName, StyleNumbers, STYLE_KNOBS};
use super::tuning::Tuning;
use super::Percept;
use crate::roster::TournamentFighter;

/// The way an exchange went: the CPU in on him, or holding him out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Approach {
    In,
    Out,
}

crate::canonical::canonical_enum!(Approach, "DriftApproach.v1";
    In => 0,
    Out => 1,
);

impl Approach {
    /// The style `style` drifts toward going this way: RUSHDOWN in and
    /// ZONING out, or `style` itself where it already goes this way.
    pub fn pole(self, style: PlayStyle) -> PlayStyle {
        match (self, style) {
            (Approach::In, PlayStyle::Rushdown | PlayStyle::Grappler) | (Approach::Out, PlayStyle::Zoning | PlayStyle::Turtle) => style,
            (Approach::In, _) => PlayStyle::Rushdown,
            (Approach::Out, _) => PlayStyle::Zoning,
        }
    }
}

/// The drift at full: the pole's focus and own plans take over.
const FULL: i8 = 100;

/// Pixels of fading ground one fighter must have covered toward the other
/// beyond what the other did for the exchange to be put down to who closed
/// the distance: a step of a walk or two.
pub const MOVED: i16 = 4;

/// Where its drift stands this match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drift {
    /// Percent of the way it leans: toward going in below 0, toward
    /// holding him out above, from -100 to 100.
    lean: i8,
    /// The evidence since its last hold ended: exchanges for holding him
    /// out less those for going in, kept within the level's notice.
    evidence: i8,
    /// The step before which no step is taken, either way: the hold of its
    /// last.
    held_until: u32,
    /// The ground its own fighter has covered toward him lately by its
    /// own walk, dash or jump, in pixels, fading by a sixteenth a frame.
    own_in: i16,
    /// The ground he has covered toward it lately by his own walk, dash
    /// or jump, in pixels, fading as `own_in` does.
    foe_in: i16,
    /// The gap between their centres lately, a running average (an
    /// eighth of the way a frame); 0 before it has watched a frame.
    gap: i16,
}

crate::canonical::canonical_struct!(Drift, "Drift.v1", { lean, evidence, held_until, own_in, foe_in, gap });

impl Drift {
    /// No drift: its style as it is.
    pub const NONE: Drift = Drift { lean: 0, evidence: 0, held_until: 0, own_in: 0, foe_in: 0, gap: 0 };

    /// Percent of the way it leans: toward going in below 0, toward
    /// holding him out above.
    pub fn lean(self) -> i8 {
        self.lean
    }

    /// The way it leans and how far, in percent; `None` with no lean.
    pub fn toward(self) -> Option<(Approach, u8)> {
        match self.lean {
            0 => None,
            lean if lean < 0 => Some((Approach::In, lean.unsigned_abs())),
            lean => Some((Approach::Out, lean.unsigned_abs())),
        }
    }

    /// The way an exchange seen now would be put down to, by `tune`'s
    /// close line.
    pub fn approach(self, tune: &Tuning) -> Approach {
        if self.own_in - self.foe_in >= MOVED {
            Approach::In
        } else if self.foe_in - self.own_in >= MOVED {
            Approach::Out
        } else if self.gap <= tune.drift_close {
            Approach::In
        } else {
            Approach::Out
        }
    }

    /// The evidence since its last step (for holding him out above 0).
    pub fn evidence(self) -> i8 {
        self.evidence
    }

    /// What `view`, the frame after `before`, shows of where they fight:
    /// the ground each fighter covered toward the other by walking,
    /// dashing or jumping, and the gap. An exchange on `view` is weighed
    /// before it is watched, so what the hit itself draws is not counted.
    pub(super) fn watch(&mut self, view: &Percept, before: &Percept) {
        if !(view.me.present && view.foe.present && before.me.present && before.foe.present) {
            return;
        }
        // How much each one's own move closed the gap, the other held where
        // he was: so a jump over him is ground covered going in up to his
        // place, and only its overshoot counts back.
        // Only walking, dashing and jumping move a fighter: a ground
        // attack's drawing or a hit reaction's knockback is no step.
        let moving = |now: &super::Body, was: &super::Body| {
            let moves = |b: &super::Body| !b.reacting() && (!b.attacking() || b.jumping());
            moves(now) && moves(was)
        };
        let was = (before.foe.x - before.me.x).abs();
        let own = if moving(&view.me, &before.me) { was - (before.foe.x - view.me.x).abs() } else { 0 };
        let his = if moving(&view.foe, &before.foe) { was - (view.foe.x - before.me.x).abs() } else { 0 };
        // A sixteenth of the sum, rounded away from 0, so it fades to 0.
        let fade = |sum: i16, moved: i16| (sum - (sum.abs() + 15) / 16 * sum.signum()).saturating_add(moved.clamp(-16, 16));
        self.own_in = fade(self.own_in, own);
        self.foe_in = fade(self.foe_in, his);
        let gap = (view.foe.x - view.me.x).abs();
        self.gap = if self.gap == 0 { gap } else { self.gap + (gap - self.gap) / 8 };
    }

    /// An exchange seen on `step`: its hit `landed` on him, his was
    /// `taken` (both, a trade). Weighed by `tune`'s drift numbers; true if
    /// it drifted a step.
    pub(super) fn exchange(&mut self, landed: bool, taken: bool, step: u32, tune: &Tuning) -> bool {
        let approach = self.approach(tune);
        // For holding him out: his hit after it went in, its own after it
        // held him out.
        let out = |hit_was_its: bool| match (approach, hit_was_its) {
            (Approach::In, true) | (Approach::Out, false) => -1i8,
            (Approach::In, false) | (Approach::Out, true) => 1,
        };
        let weight = if landed { out(true) } else { 0 } + if taken { out(false) } else { 0 };
        // Within the hold an exchange is no evidence: a step after it
        // needs the level's notice of fresh exchanges, so nothing saved up
        // during the hold turns it back on the first one after.
        if weight == 0 || step < self.held_until {
            return false;
        }
        // The tuning table keeps notice to 1..=20, reach to 0..=100 and
        // the step to 1..=100.
        let notice = tune.drift_notice as i8;
        self.evidence = (self.evidence + weight).clamp(-notice, notice);
        if self.evidence.abs() < notice {
            return false;
        }
        let reach = tune.drift_reach as i16;
        let toward = i16::from(self.evidence.signum()) * tune.drift_step as i16;
        let lean = (i16::from(self.lean) + toward).clamp(-reach, reach) as i8;
        self.evidence = 0;
        if lean == self.lean {
            return false;
        }
        self.lean = lean;
        self.held_until = step.saturating_add(tune.drift_hold);
        true
    }

    /// `numbers`, the numbers of `style` for `fighter` (`None`: no style,
    /// whose poles are RUSHDOWN in and ZONING out, as for any style that
    /// goes neither way), as this drift moves them, and the style whose own
    /// game plans it weighs: each number moves from the style's toward its
    /// pole's by the lean (kept in the number's range); at full drift the
    /// pole's focus and own plans replace the style's. No lean gives them
    /// back unchanged.
    pub fn over(
        self,
        style: Option<PlayStyle>,
        numbers: StyleNumbers,
        fighter: Option<TournamentFighter>,
    ) -> (StyleNumbers, Option<PlayStyle>) {
        let Some((way, percent)) = self.toward() else { return (numbers, style) };
        let pole = way.pole(style.unwrap_or(PlayStyle::Home));
        if Some(pole) == style {
            return (numbers, style);
        }
        let to = StyleNumbers::for_fighter(Some(pole), fighter);
        let p = i64::from(percent.min(100));
        let mut drifted = numbers;
        let kept = [StyleKnobName::Focus as usize, StyleKnobName::PlanSwing as usize];
        for (_, knob) in STYLE_KNOBS.iter().enumerate().filter(|(at, _)| !kept.contains(at)) {
            let (from, target) = ((knob.get)(&numbers), (knob.get)(&to));
            (knob.set)(&mut drifted, (from + (target - from) * p / 100).clamp(knob.min, knob.max));
        }
        if percent as i8 >= FULL {
            drifted.focus = to.focus;
            (drifted, Some(pole))
        } else {
            (drifted, style)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::Level;

    const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

    /// Sets `drift` to have seen the fight go `approach` lately: the CPU
    /// walking in on him, or him walking in on it.
    fn went(drift: &mut Drift, approach: Approach) {
        (drift.own_in, drift.foe_in, drift.gap) = match approach {
            Approach::In => (32, 0, 100),
            Approach::Out => (0, 32, 100),
        };
    }

    /// Feeds `drift` one exchange after each approach in `exchanges`, each
    /// `gap` steps after the last, from `step`: (approach, its hit landed).
    /// The lean after each.
    fn play(drift: &mut Drift, tune: &Tuning, step: &mut u32, gap: u32, exchanges: &[(Approach, bool)]) -> Vec<i8> {
        exchanges
            .iter()
            .map(|&(approach, landed)| {
                *step += gap;
                went(drift, approach);
                drift.exchange(landed, !landed, *step + 10, tune);
                drift.lean()
            })
            .collect()
    }

    /// Being stuffed going in moves it toward holding him out, a step at a
    /// time and only after the level's notice of exchanges; landing hits
    /// going in moves it the other way.
    #[test]
    fn evidence_against_an_approach_moves_it_away_after_several_exchanges() {
        for level in LEVELS {
            let t = Tuning::of(level);
            let mut drift = Drift::NONE;
            let mut step = 0;
            let notice = usize::from(t.drift_notice);
            let leans = play(&mut drift, &t, &mut step, 10, &vec![(Approach::In, false); notice]);
            assert!(leans[..notice - 1].iter().all(|&l| l == 0), "{level:?}: no step before the notice: {leans:?}");
            assert_eq!(leans[notice - 1], t.drift_step as i8, "{level:?}: a step toward holding him out");
            let mut other = Drift::NONE;
            let mut step = 0;
            let leans = play(&mut other, &t, &mut step, 10, &vec![(Approach::In, true); notice]);
            assert_eq!(leans[notice - 1], -(t.drift_step as i8), "{level:?}: what works going in leans in");
            // Holding him out that keeps landing leans out; that keeps
            // being hit leans in.
            let mut out = Drift::NONE;
            assert_eq!(*play(&mut out, &t, &mut 0, 10, &vec![(Approach::Out, true); notice]).last().unwrap(), t.drift_step as i8);
            let mut hit = Drift::NONE;
            assert_eq!(*play(&mut hit, &t, &mut 0, 10, &vec![(Approach::Out, false); notice]).last().unwrap(), -(t.drift_step as i8));
        }
    }

    /// The higher levels notice sooner.
    #[test]
    fn the_higher_levels_notice_sooner_and_reach_farther() {
        let t = LEVELS.map(Tuning::of);
        assert!(t.windows(2).all(|w| w[0].drift_notice > w[1].drift_notice), "{:?}", t.map(|t| t.drift_notice));
        assert!(t.windows(2).all(|w| w[0].drift_reach < w[1].drift_reach), "{:?}", t.map(|t| t.drift_reach));
        assert!(t[0].drift_reach < 50, "Easy leans only partway");
        assert_eq!(t[3].drift_reach, 100, "Very Difficult is unbounded");
    }

    /// However long the evidence runs one way, the lean stops at the
    /// level's reach, with each step held before the next: holding him
    /// out, and going in.
    #[test]
    fn the_lean_stops_at_the_levels_reach() {
        for level in LEVELS {
            let t = Tuning::of(level);
            let mut drift = Drift::NONE;
            let leans = play(&mut drift, &t, &mut 0, t.drift_hold, &vec![(Approach::In, false); 200]);
            assert_eq!(*leans.iter().max().unwrap(), t.drift_reach as i8, "{level:?}: {leans:?}");
            assert_eq!(drift.lean(), t.drift_reach as i8);
            let mut drift = Drift::NONE;
            let leans = play(&mut drift, &t, &mut 0, t.drift_hold, &vec![(Approach::In, true); 200]);
            assert_eq!(*leans.iter().min().unwrap(), -(t.drift_reach as i8), "{level:?} going in: {leans:?}");
            assert_eq!(drift.lean(), -(t.drift_reach as i8));
        }
    }

    /// Inertia: once it has drifted a step, nothing turns it back (or on)
    /// within the hold, however much evidence comes, and none of that
    /// evidence is kept: after the hold, it takes the level's notice of
    /// fresh exchanges to turn it back, so a reversal is never fired by
    /// what it saw while it held.
    #[test]
    fn a_step_holds_for_a_while_and_then_drifts_back_when_that_stops_working() {
        for level in LEVELS {
            let t = Tuning::of(level);
            let notice = usize::from(t.drift_notice);
            let mut drift = Drift::NONE;
            let mut step = 0;
            play(&mut drift, &t, &mut step, 10, &vec![(Approach::In, false); notice]);
            assert_eq!(drift.lean(), t.drift_step as i8);
            let stepped = step + 10;
            // Holding him out now fails, again and again, all within the
            // hold: no step back.
            let gap = (t.drift_hold / 40).max(1);
            let mut held = Vec::new();
            while step + gap + 10 < stepped + t.drift_hold {
                held.extend(play(&mut drift, &t, &mut step, gap, &[(Approach::Out, false)]));
            }
            assert!(held.len() >= notice && held.iter().all(|&l| l == t.drift_step as i8), "{level:?}: held through the hold: {held:?}");
            assert_eq!(drift.evidence(), 0, "{level:?}: nothing saved up in the hold");
            // After the hold, the level's notice of fresh exchanges turns
            // it back, and no fewer.
            step = stepped + t.drift_hold;
            let after = play(&mut drift, &t, &mut step, 10, &vec![(Approach::Out, false); notice]);
            assert!(after[..notice - 1].iter().all(|&l| l == t.drift_step as i8), "{level:?}: no reversal before the notice: {after:?}");
            assert_eq!(drift.lean(), 0, "{level:?}: back to its style when that stopped working");
        }
    }

    /// A trade is no evidence.
    #[test]
    fn a_trade_is_no_evidence() {
        let t = Tuning::of(Level::VeryHard);
        let mut drift = Drift::NONE;
        went(&mut drift, Approach::In);
        assert!(!drift.exchange(true, true, 110, &t));
        assert_eq!(drift.evidence(), 0);
        drift.exchange(false, true, 120, &t);
        assert_eq!(drift.evidence(), 1, "stuffed going in: for holding him out");
    }

    /// Who closed the distance lately, as the screen shows it, says which
    /// way an exchange went; neither, the gap does.
    #[test]
    fn an_exchange_goes_the_way_the_screen_showed_the_fight_go() {
        use crate::fair_cpu::{Body, Percept};
        let t = Tuning::of(Level::Hard);
        let frame = |me: i16, foe: i16| Percept {
            me: Body { present: true, x: me, ..Body::default() },
            foe: Body { present: true, x: foe, ..Body::default() },
            ..Percept::default()
        };
        // It walks in on him from the left, then from the right.
        for (start, foe, dir) in [(100, 260, 2), (260, 100, -2)] {
            let mut drift = Drift::NONE;
            for n in 0..20 {
                drift.watch(&frame(start + dir * (n + 1), foe), &frame(start + dir * n, foe));
            }
            assert_eq!(drift.approach(&t), Approach::In, "{start} -> {foe}");
            // He walks in on it.
            let mut drift = Drift::NONE;
            for n in 0..20 {
                drift.watch(&frame(start, foe - dir * (n + 1)), &frame(start, foe - dir * n));
            }
            assert_eq!(drift.approach(&t), Approach::Out, "he came to it");
            // It backs off.
            let mut drift = Drift::NONE;
            for n in 0..20 {
                drift.watch(&frame(start - dir * (n + 1), foe), &frame(start - dir * n, foe));
            }
            assert_eq!(drift.approach(&t), Approach::Out, "it backed off");
        }
        // Neither moves: up close is going in, far off holding him out;
        // and a walk long past has faded.
        for (gap, way) in [(t.drift_close - 10, Approach::In), (t.drift_close + 40, Approach::Out)] {
            let mut drift = Drift::NONE;
            for n in 0..10 {
                drift.watch(&frame(102 + n, 100 + gap), &frame(100 + n, 100 + gap));
            }
            for _ in 0..80 {
                drift.watch(&frame(120, 120 + gap), &frame(120, 120 + gap));
            }
            assert_eq!(drift.approach(&t), way, "standing {gap} apart: {drift:?}");
        }
    }

    /// No lean leaves a style's numbers as they are; a lean moves each
    /// number toward the pole by its share, with the focus and the plans
    /// its own short of full; at full they are the pole's.
    #[test]
    fn the_lean_moves_the_style_toward_its_pole() {
        let rush = StyleNumbers::of(PlayStyle::Rushdown);
        let zoning = StyleNumbers::of(PlayStyle::Zoning);
        // Every style, and no style (`None`, as HOME is never played as itself).
        let styles = || PlayStyle::ALL.into_iter().map(|s| (s != PlayStyle::Home).then_some(s));
        for style in styles() {
            let numbers = StyleNumbers::for_fighter(style, None);
            assert_eq!(Drift::NONE.over(style, numbers, None), (numbers, style));
        }
        let half = Drift { lean: 50, ..Drift::NONE };
        let (numbers, plans) = half.over(Some(PlayStyle::Rushdown), rush, None);
        assert_eq!(plans, Some(PlayStyle::Rushdown));
        assert_eq!(numbers.range, (rush.range + zoning.range) / 2);
        assert_eq!(numbers.aggression, (rush.aggression + zoning.aggression) / 2);
        assert_eq!(numbers.projectile, (rush.projectile + zoning.projectile) / 2);
        assert_eq!((numbers.focus, numbers.plan_swing), (rush.focus, rush.plan_swing));
        let full = Drift { lean: 100, ..Drift::NONE };
        assert_eq!(full.over(Some(PlayStyle::Rushdown), rush, None), (zoning, Some(PlayStyle::Zoning)), "a full zoner");
        // No style leans in toward RUSHDOWN.
        let neutral = StyleNumbers::NEUTRAL;
        let (numbers, plans) = Drift { lean: -25, ..Drift::NONE }.over(None, neutral, None);
        assert_eq!(plans, None);
        assert!(numbers.aggression > neutral.aggression && numbers.range < neutral.range && numbers.patience < neutral.patience);
        // A style drifting the way it already plays stays itself.
        for (style, lean) in [(PlayStyle::Rushdown, -100), (PlayStyle::Grappler, -100), (PlayStyle::Zoning, 100), (PlayStyle::Turtle, 100)] {
            let numbers = StyleNumbers::of(style);
            assert_eq!(Drift { lean, ..Drift::NONE }.over(Some(style), numbers, None), (numbers, Some(style)), "{style:?}");
        }
        // A fighter's own adjustment to the pole is the pole's.
        let birdie = Some(TournamentFighter::Birdie);
        let (numbers, _) = full.over(None, neutral, birdie);
        assert_eq!(numbers, StyleNumbers::for_fighter(Some(PlayStyle::Zoning), birdie));
        // Every drifted number stays in its range.
        for style in styles() {
            for lean in [-100, -75, -50, -25, 25, 50, 75, 100] {
                let numbers = StyleNumbers::for_fighter(style, None);
                assert_eq!(Drift { lean, ..Drift::NONE }.over(style, numbers, None).0.out_of_range(), Vec::<&str>::new());
            }
        }
    }

}
