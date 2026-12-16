//! The round posture (PS2, `#388`; spec `#386`, ADR-0035): the stance the
//! life lead, the time left and the round count set for a stronger Fair
//! CPU, above its play style.
//!
//! **What it reads**, all on screen: both life bars (from the frame its
//! reaction delay shows it), the clock, and the round lamps (whether this
//! round can decide the match, [`super::Context::round_decides_match`]).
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
//! times the time's share (from the clock at [`Tuning::posture_late`] down
//! to [`Tuning::posture_late_full`]), and the same for a deficit with its
//! own numbers. On a round that can decide the match it is taken to
//! [`Tuning::posture_decider`] percent of that, up to full.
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
//! (CA5, `#374`), the same at every level today. A posture of strength 0
//! changes nothing, so a round where no posture holds plays as before; and
//! only the stronger play reads it.

use super::style::StyleNumbers;
use super::tuning::Tuning;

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

/// A round posture: its stance and how strongly it acts (0 to 100).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Posture {
    pub stance: Stance,
    pub strength: u8,
}

/// Percent of the way `value` has gone from `from` to `full` (rising),
/// 0 before `from`, 100 from `full` on.
fn share(value: i32, from: i32, full: i32) -> u32 {
    if value < from {
        0
    } else if value >= full || full <= from {
        100
    } else {
        ((value - from) * 100 / (full - from)) as u32
    }
}

impl Posture {
    /// No posture: the style rules.
    pub const NEITHER: Posture = Posture { stance: Stance::Neither, strength: 0 };

    /// The posture for a CPU on `own` life-bar points against `foe`'s,
    /// with `clock` seconds showing (`None` where none is being counted),
    /// on a round that can decide the match or not, by `tune`'s numbers.
    pub fn read(own: u16, foe: u16, clock: Option<u16>, decides: bool, tune: &Tuning) -> Posture {
        let Some(clock) = clock else { return Posture::NEITHER };
        let (clock, lead) = (i32::from(clock), i32::from(own) - i32::from(foe));
        let time = |from: u16, full: u16| share(-clock, -i32::from(from), -i32::from(full));
        let (stance, strength) = if lead > 0 {
            let ahead = share(lead, i32::from(tune.posture_lead), i32::from(tune.posture_lead_full));
            (Stance::Protect, ahead * time(tune.posture_late, tune.posture_late_full) / 100)
        } else if lead < 0 {
            let behind = share(-lead, i32::from(tune.posture_behind), i32::from(tune.posture_behind_full));
            (Stance::Chase, behind * time(tune.posture_chase, tune.posture_chase_full) / 100)
        } else {
            (Stance::Neither, 0)
        };
        let strength = if decides { strength * u32::from(tune.posture_decider) / 100 } else { strength }.min(100);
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
    /// posture's by its strength. No posture gives `style` back unchanged.
    pub fn over(self, style: StyleNumbers, tune: &Tuning) -> StyleNumbers {
        let (range, aggression, risk, patience, pressure) = match self.stance {
            Stance::Neither => return style,
            Stance::Protect => (tune.protect_range, tune.protect_aggression, tune.protect_risk, tune.protect_patience, tune.protect_pressure),
            Stance::Chase => (tune.chase_range, tune.chase_aggression, tune.chase_risk, tune.chase_patience, tune.chase_pressure),
        };
        let s = i32::from(self.strength.min(100));
        let toward = |from: i32, to: i32| from + (to - from) * s / 100;
        let percent = |from: u16, to: u16| toward(i32::from(from), i32::from(to)).clamp(0, 200) as u16;
        StyleNumbers {
            range: toward(i32::from(style.range), i32::from(range)).clamp(-60, 60) as i16,
            aggression: percent(style.aggression, aggression),
            risk: percent(style.risk, risk),
            patience: percent(style.patience, patience),
            pressure: percent(style.pressure, pressure),
            ..style
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::{Level, PlayStyle};

    const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

    /// Level life, an early clock, or no clock: no posture, and the style's
    /// numbers come back as they were.
    #[test]
    fn level_early_or_uncounted_rounds_take_no_posture() {
        for level in LEVELS {
            let t = Tuning::of(level);
            for clock in [Some(99), Some(41), Some(20), Some(0), None] {
                assert_eq!(Posture::read(30, 30, clock, true, &t), Posture::NEITHER, "{level:?} level at {clock:?}");
            }
            for (own, foe) in [(48, 4), (4, 48), (30, 29)] {
                assert_eq!(Posture::read(own, foe, Some(41), true, &t), Posture::NEITHER, "{level:?} early");
                assert_eq!(Posture::read(own, foe, None, true, &t), Posture::NEITHER, "{level:?} no clock");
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
        let protect = |own, foe, clock, decides| Posture::read(own, foe, Some(clock), decides, &t);
        assert_eq!(protect(48, 12, 25, false).stance, Stance::Protect);
        assert_eq!(protect(12, 48, 25, false).stance, Stance::Chase);
        let s = |p: Posture| p.strength;
        assert!(s(protect(48, 40, 25, false)) < s(protect(48, 30, 25, false)));
        assert!(s(protect(48, 30, 35, false)) < s(protect(48, 30, 20, false)));
        assert!(s(protect(48, 30, 25, false)) < s(protect(48, 30, 25, true)));
        assert_eq!(s(protect(48, 4, 5, false)), 100, "a big lead at the end protects in full");
        assert_eq!(s(protect(4, 48, 5, false)), 100, "a big deficit at the end chases in full");
        assert_eq!(s(protect(30, 26, 25, false)), 0, "a few points ahead is level");
        assert!(s(protect(28, 30, 20, false)) > 0, "a small deficit late chases a little");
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
    }
}
