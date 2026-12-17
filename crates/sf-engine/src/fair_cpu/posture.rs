//! The round posture (PS2, `#388`; spec `#386`, ADR-0035): the stance the
//! life lead, the time left and the round count set for a stronger Fair
//! CPU, above its play style.
//!
//! **What it reads**, all on screen and all from the frame its reaction
//! delay shows it (ADR-0026), the same frame as everything else it decides
//! from ([`RoundState::of`]): both life bars, the clock
//! ([`super::Percept::clock`]), and the round lamps (whether this round can
//! decide the match, [`super::Percept::round_decides_match`]). A clock or a
//! lamp that changed since that frame reaches it no sooner than a hit does.
//!
//! **What it sets:**
//! - **Protect**, well ahead late in a round: it holds off, walks in less
//!   and backs off more, guards before it sees anything and answers jumps
//!   more, and presses less ([`Tuning::protect_range`] and the rest).
//! - **Chase**, behind with time running out: it closes in, walks in, jumps
//!   in and presses ([`Tuning::chase_range`] and the rest).
//! - **Neither**, level or early: the style rules, untouched.
//!
//! **How strongly** ([`Posture::strength`], 0 to 100): the lead's share
//! (from [`Tuning::posture_lead`] to [`Tuning::posture_lead_full`] points)
//! times the time's share (as the clock runs down from
//! [`Tuning::posture_protect_clock`] to
//! [`Tuning::posture_protect_clock_full`]), and the same for a deficit with
//! its own numbers ([`Tuning::posture_behind`],
//! [`Tuning::posture_chase_clock`] and their fulls).
//!
//! **Match point** (a round that can decide the match): the strength is
//! taken to [`Tuning::posture_decider`] percent of that, and capped at 100
//! (the maintainer's ruling, 2026-12-16: on match point it acts harder).
//! The cap is the ruling too: at full strength the posture's numbers
//! replace the style's, and there is nothing past replacing them. So match
//! point raises a partial posture toward full; a posture already full
//! (a big lead at the very end, say) plays the same on match point as off
//! it.
//!
//! **How it outranks the style** ([`Posture::over`]): each number it sets
//! (range, aggression, risk, patience, pressure) moves from the style's
//! toward the posture's by its strength, so at full strength the posture's
//! number replaces the style's. The style's other numbers (projectiles,
//! throws, its focus) stay its own. Every number the style weights goes on
//! to weight the level's tuning, game plans and mixing as a style's does
//! ([`StyleNumbers::tune`]).
//!
//! The thresholds and targets are tunable data in the level's [`Tuning`]
//! (CA5, `#374`), the same at every level today, and modest: the tuner and
//! PS13 set how strongly it shows. A posture of strength 0 changes nothing,
//! so a round where no posture holds plays as before; only the stronger
//! play reads it, and Superhuman, when it comes, takes none
//! ([`super::Level::takes_posture`]).

use super::style::{StyleKnobName, StyleNumbers};
use super::tuning::Tuning;
use super::Percept;

/// The stance a round's state sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stance {
    /// Level, early, or nothing to read: the style rules.
    #[default]
    Neither,
    /// Well ahead late in a round.
    Protect,
    /// Behind with time running out.
    Chase,
}

crate::canonical::canonical_enum!(Stance, "Stance.v1";
    Neither => 0,
    Protect => 1,
    Chase => 2,
);

/// A round posture: its stance and how strongly it acts (0 to 100).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Posture {
    pub stance: Stance,
    pub strength: u8,
}

crate::canonical::canonical_struct!(Posture, "Posture.v1", { stance, strength });

/// What a round posture reads off one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundState {
    /// The CPU's life-bar points and the opponent's (of 48).
    pub own: u16,
    pub foe: u16,
    /// The seconds the clock shows (`None` where no round is counted).
    pub clock: Option<u16>,
    /// The round lamps: this round can decide the match.
    pub decides: bool,
}

impl RoundState {
    /// The round's state as `view` shows it.
    pub fn of(view: &Percept) -> RoundState {
        RoundState { own: view.me.health, foe: view.foe.health, clock: view.clock, decides: view.round_decides_match }
    }
}

/// Percent of the way `value` has risen from `from` to `full`: 0 before
/// `from`, 100 from `full` on.
fn rising(value: i32, from: i32, full: i32) -> u32 {
    if value < from {
        0
    } else if value >= full || full <= from {
        100
    } else {
        ((value - from) * 100 / (full - from)) as u32
    }
}

/// Percent of the way the clock has run down from `from` seconds to
/// `full`: 0 above `from`, 100 at `full` and below.
fn running_down(clock: i32, from: i32, full: i32) -> u32 {
    rising(-clock, -from, -full)
}

impl Posture {
    /// No posture: the style rules.
    pub const NEITHER: Posture = Posture { stance: Stance::Neither, strength: 0 };

    /// The posture `state` sets, by `tune`'s numbers.
    pub fn read(state: RoundState, tune: &Tuning) -> Posture {
        let Some(clock) = state.clock else { return Posture::NEITHER };
        let (clock, lead) = (i32::from(clock), i32::from(state.own) - i32::from(state.foe));
        let time = |from: u16, full: u16| running_down(clock, i32::from(from), i32::from(full));
        let (stance, strength) = if lead > 0 {
            let ahead = rising(lead, i32::from(tune.posture_lead), i32::from(tune.posture_lead_full));
            (Stance::Protect, ahead * time(tune.posture_protect_clock, tune.posture_protect_clock_full) / 100)
        } else if lead < 0 {
            let behind = rising(-lead, i32::from(tune.posture_behind), i32::from(tune.posture_behind_full));
            (Stance::Chase, behind * time(tune.posture_chase_clock, tune.posture_chase_clock_full) / 100)
        } else {
            (Stance::Neither, 0)
        };
        // Match point acts harder, up to full: full replaces the style's
        // numbers, and nothing goes past that (see the module docs).
        let strength = if state.decides { strength * u32::from(tune.posture_decider) / 100 } else { strength }.min(100);
        if strength == 0 {
            Posture::NEITHER
        } else {
            Posture { stance, strength: strength as u8 }
        }
    }

    /// It acts: a stance of some strength.
    pub fn acts(self) -> bool {
        self.strength > 0 && self.stance != Stance::Neither
    }

    /// `style`'s numbers with this posture over them, by `tune`'s targets:
    /// each number the posture sets moves from the style's toward the
    /// posture's by its strength, kept in the style number's own range
    /// ([`super::STYLE_KNOBS`]). No posture gives `style` back unchanged.
    pub fn over(self, style: StyleNumbers, tune: &Tuning) -> StyleNumbers {
        use StyleKnobName::{Aggression, Patience, Pressure, Range, Risk};
        let targets = match self.stance {
            Stance::Neither => return style,
            Stance::Protect => [
                (Range, i64::from(tune.protect_range)),
                (Aggression, i64::from(tune.protect_aggression)),
                (Risk, i64::from(tune.protect_risk)),
                (Patience, i64::from(tune.protect_patience)),
                (Pressure, i64::from(tune.protect_pressure)),
            ],
            Stance::Chase => [
                (Range, i64::from(tune.chase_range)),
                (Aggression, i64::from(tune.chase_aggression)),
                (Risk, i64::from(tune.chase_risk)),
                (Patience, i64::from(tune.chase_patience)),
                (Pressure, i64::from(tune.chase_pressure)),
            ],
        };
        let s = i64::from(self.strength.min(100));
        let mut numbers = style;
        for (name, to) in targets {
            let knob = name.knob();
            let from = (knob.get)(&style);
            (knob.set)(&mut numbers, (from + (to - from) * s / 100).clamp(knob.min, knob.max));
        }
        numbers
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::{Level, PlayStyle};

    const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

    fn state(own: u16, foe: u16, clock: Option<u16>, decides: bool) -> RoundState {
        RoundState { own, foe, clock, decides }
    }

    /// Level life, an early clock, or no clock: no posture, and the style's
    /// numbers come back as they were.
    #[test]
    fn level_early_or_uncounted_rounds_take_no_posture() {
        for level in LEVELS {
            let t = Tuning::of(level);
            for clock in [Some(99), Some(41), Some(20), Some(0), None] {
                assert_eq!(Posture::read(state(30, 30, clock, true), &t), Posture::NEITHER, "{level:?} level at {clock:?}");
            }
            for (own, foe) in [(48, 4), (4, 48), (30, 29)] {
                assert_eq!(Posture::read(state(own, foe, Some(41), true), &t), Posture::NEITHER, "{level:?} early");
                assert_eq!(Posture::read(state(own, foe, None, true), &t), Posture::NEITHER, "{level:?} no clock");
            }
            for style in PlayStyle::ALL {
                let numbers = StyleNumbers::of(style);
                assert_eq!(Posture::NEITHER.over(numbers, &t), numbers);
            }
        }
    }

    /// A lead late in a round protects, a deficit chases; each grows with
    /// the gap in life and as the clock runs down, and on a round that can
    /// decide the match.
    #[test]
    fn the_posture_grows_with_the_gap_and_the_clock() {
        let t = Tuning::of(Level::Hard);
        let protect = |own, foe, clock, decides| Posture::read(state(own, foe, Some(clock), decides), &t);
        assert_eq!(protect(48, 12, 25, false).stance, Stance::Protect);
        assert_eq!(protect(12, 48, 25, false).stance, Stance::Chase);
        let s = |p: Posture| p.strength;
        assert!(s(protect(48, 40, 25, false)) < s(protect(48, 30, 25, false)));
        assert!(s(protect(48, 30, 35, false)) < s(protect(48, 30, 20, false)));
        assert!(s(protect(48, 30, 25, false)) < s(protect(48, 30, 25, true)));
        assert!(s(protect(36, 48, 20, false)) < s(protect(36, 48, 20, true)), "match point chases harder too");
        assert_eq!(s(protect(48, 4, 5, false)), 100, "a big lead at the end protects in full");
        assert_eq!(s(protect(4, 48, 5, false)), 100, "a big deficit at the end chases in full");
        assert_eq!(s(protect(30, 26, 25, false)), 0, "a few points ahead is level");
        assert!(s(protect(28, 30, 20, false)) > 0, "a small deficit late chases a little");
    }

    /// The ruling's cap: match point raises a partial posture toward full
    /// and no further, so a posture already full plays the same on match
    /// point as off it (full already replaces the style's numbers).
    #[test]
    fn match_point_raises_a_partial_posture_up_to_full_only() {
        let t = Tuning::of(Level::Hard);
        for (own, foe) in [(48, 4), (4, 48)] {
            let off = Posture::read(state(own, foe, Some(5), false), &t);
            assert_eq!(off.strength, 100);
            assert_eq!(Posture::read(state(own, foe, Some(5), true), &t), off);
        }
        let partial = Posture::read(state(48, 36, Some(20), false), &t);
        let decider = Posture::read(state(48, 36, Some(20), true), &t);
        assert!(partial.strength < 100 && decider.strength > partial.strength && decider.strength <= 100, "{partial:?} {decider:?}");
    }

    /// The clock ramps run down: nothing above their start, in full at
    /// their end and below, part of the way between.
    #[test]
    fn the_clock_ramps_run_down() {
        assert_eq!(running_down(41, 40, 15), 0);
        assert_eq!(running_down(40, 40, 15), 0);
        assert_eq!(running_down(15, 40, 15), 100);
        assert_eq!(running_down(0, 40, 15), 100);
        assert_eq!(running_down(30, 40, 15), 40);
        assert_eq!((running_down(21, 20, 20), running_down(20, 20, 20)), (0, 100), "a ramp of no length: in full from its start");
    }

    /// At full strength the posture's numbers replace the style's; part of
    /// the way, they lie between; the numbers it does not set stay the
    /// style's.
    #[test]
    fn the_posture_outranks_the_style_by_its_strength() {
        let t = Tuning::of(Level::Normal);
        let rush = StyleNumbers { aggression: 160, pressure: 150, projectile: 70, ..StyleNumbers::of(PlayStyle::Rushdown) };
        let full = Posture { stance: Stance::Protect, strength: 100 }.over(rush, &t);
        assert_eq!((full.range, full.aggression, full.risk, full.patience, full.pressure),
            (t.protect_range, t.protect_aggression, t.protect_risk, t.protect_patience, t.protect_pressure));
        assert_eq!((full.projectile, full.throw, full.focus, full.plan_swing), (rush.projectile, rush.throw, rush.focus, rush.plan_swing));
        let half = Posture { stance: Stance::Protect, strength: 50 }.over(rush, &t);
        assert!(half.aggression < rush.aggression && half.aggression > full.aggression);
        let chase = Posture { stance: Stance::Chase, strength: 100 }.over(StyleNumbers::of(PlayStyle::Turtle), &t);
        assert_eq!((chase.aggression, chase.risk, chase.pressure), (t.chase_aggression, t.chase_risk, t.chase_pressure));
        // The posture's numbers stay in a style's ranges.
        for stance in [Stance::Protect, Stance::Chase] {
            for style in PlayStyle::ALL {
                assert_eq!(Posture { stance, strength: 100 }.over(StyleNumbers::of(style), &t).out_of_range(), Vec::<&str>::new());
            }
        }
        // A target a tuner set past a style number's range is kept in it.
        let past = Tuning { chase_range: i16::MAX, ..t };
        assert_eq!(Posture { stance: Stance::Chase, strength: 100 }.over(rush, &past).range, 60);
    }
}
