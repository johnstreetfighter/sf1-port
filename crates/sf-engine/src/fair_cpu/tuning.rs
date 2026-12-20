//! The Fair CPU's tunable numbers as data (CA5, `#374`; spec `#369`,
//! ADR-0034): every choice the CPU makes by a number (an odds, a
//! threshold, a score, a band) rather than by a fact of the game, one row
//! per knob with its value at each level and the range a tuner may search.
//!
//! The tables are compiled in, so both sides of an online match and every
//! replay play the same numbers; the determinism and online hash tests
//! cover them. A tuner (CA6) builds a [`Tuning`] from candidate values
//! through [`KNOBS`] or serde, plays it through the rating ladder, and the
//! winning values are written back into [`table!`]'s rows as a reviewable
//! diff. The game never reads tuning from disk.
//!
//! **Not tunable yet**, left in code on purpose:
//! - the reaction delays ([`Level::reaction`], [`Level::unfocused_reaction`],
//!   [`Level::special_cost`]): `#368` retunes them separately;
//! - the timing couplings that come from the reaction model: the throw
//!   threat's range (`46 + reaction + 8`, [`Level::throw_engage`], and the
//!   guard's `48 + reaction + 8`), and the anti-air's fixed 32-frame budget
//!   in `react`; `#368` reworks them first;
//! - facts about the game: frame data, reaches, start-ups, walk speeds,
//!   wall places and the like;
//! - the per-fighter, per-style game-plan tables in `game.rs` (each plan's
//!   score, corner bonus and gap band): a candidate for CA6, the
//!   maintainer, 2026-12-14.
//!
//! No knob differs by era style today, so there is one row per level.

use super::Level;
use crate::era::STOCK_AT;
use serde::{Deserialize, Serialize};

/// A knob's value as the tuner sees it: a whole number.
pub trait KnobValue: Copy {
    fn to_knob(self) -> i64;
    fn from_knob(value: i64) -> Self;
}

macro_rules! knob_value {
    ($($ty:ty),*) => {$(
        impl KnobValue for $ty {
            fn to_knob(self) -> i64 {
                i64::from(self)
            }
            fn from_knob(value: i64) -> Self {
                value.clamp(i64::from(<$ty>::MIN), i64::from(<$ty>::MAX)) as $ty
            }
        }
    )*};
}
knob_value!(u8, u16, u32, i16, i32);

impl KnobValue for bool {
    fn to_knob(self) -> i64 {
        i64::from(self)
    }
    fn from_knob(value: i64) -> Self {
        value != 0
    }
}

/// One tunable number: its name, the range a tuner may search (inclusive),
/// and how to read and write it in a [`Tuning`].
#[derive(Clone, Copy)]
pub struct Knob {
    pub name: &'static str,
    pub min: i64,
    pub max: i64,
    pub get: fn(&Tuning) -> i64,
    pub set: fn(&mut Tuning, i64),
}

impl std::fmt::Debug for Knob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} in {}..={}", self.name, self.min, self.max)
    }
}

macro_rules! table {
    ($(
        $(#[doc = $doc:literal])*
        $field:ident: $ty:ty = [$easy:expr, $normal:expr, $hard:expr, $very:expr] in $min:literal ..= $max:expr;
    )*) => {
        /// The Fair CPU's tunable numbers at one level ([`Tuning::of`]).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Tuning {
            $( $(#[doc = $doc])* pub $field: $ty, )*
        }

        impl Tuning {
            /// The shipped numbers at `level`.
            pub const fn of(level: Level) -> Tuning {
                match level {
                    Level::Easy => Tuning { $( $field: $easy, )* },
                    Level::Normal => Tuning { $( $field: $normal, )* },
                    Level::Hard => Tuning { $( $field: $hard, )* },
                    Level::VeryHard => Tuning { $( $field: $very, )* },
                }
            }
        }

        /// Every tunable number, in the table's order, with its range.
        pub const KNOBS: &[Knob] = &[$(
            Knob {
                name: stringify!($field),
                min: $min,
                max: $max as i64,
                get: |t| KnobValue::to_knob(t.$field),
                set: |t, v| t.$field = KnobValue::from_knob(v),
            },
        )*];
    };
}

const MAX_DRIVE: u16 = u16::MAX;

table! {
    // ---- Answers to what it sees (risk) ----
    /// Percent chance a threat it sees start (an attack, a jump, a
    /// projectile, a walk into throw range) is answered at all.
    guard: u32 = [35, 60, 80, 92] in 0..=100;
    /// Percent of `guard` with which a later era style's costly answers
    /// (an air guard's Guard Cancel, an FADC, a Drive Reversal, a rush
    /// answer) are taken.
    era_answer_share: u32 = [50, 50, 50, 50] in 0..=100;
    /// Percent chance it takes the best-scored option (decision quality);
    /// otherwise one of the next best.
    quality: u32 = [45, 65, 80, 90] in 0..=100;
    /// Percent of `quality` with which an era style's stance change is
    /// taken in neutral.
    stance_share: u32 = [25, 25, 25, 25] in 0..=100;
    /// Noise added to each option's score before the pick (0 to n - 1), so
    /// equal options take turns.
    pick_noise: u32 = [12, 12, 12, 12] in 1..=40;
    /// How many of the next-best options a pick that misses the best one
    /// chooses from.
    pick_spread: u32 = [4, 4, 4, 4] in 1..=8;

    // ---- Execution ----
    /// Percent chance a special's motion is entered cleanly.
    execution: u32 = [70, 85, 93, 97] in 0..=100;
    /// Under pressure (lower on health, or the opponent close) a motion
    /// slips this percent of its miss chance more often.
    pressure_slip: u32 = [50, 50, 50, 50] in 0..=100;

    // ---- Meter use ----
    /// The stronger play spends meter on its own routes and plans.
    spends_meter: bool = [false, true, true, true] in 0..=1;
    /// It answers with a Super where an era style has one.
    answers_with_super: bool = [false, true, true, true] in 0..=1;
    /// SF6: it keeps a cancel rush's gauge rather than spend it.
    keeps_cancel_rush: bool = [true, false, false, false] in 0..=1;
    /// The SF6 Drive gauge its own-initiative spending keeps.
    drive_kept: u16 = [MAX_DRIVE, STOCK_AT as u16 * 3 / 2, STOCK_AT as u16 / 2, 0] in 0..=MAX_DRIVE;
    /// The Drive gauge its answers (a parry, a Drive Reversal, an Impact in
    /// answer) keep.
    drive_reserve: u16 = [STOCK_AT as u16 * 3 / 2, STOCK_AT as u16 * 3 / 2, 0, 0] in 0..=MAX_DRIVE;

    // ---- Routes, resets and pressure ----
    /// The most hits a route the stronger play takes may have (255: any).
    route_hits: u8 = [3, 4, 7, u8::MAX] in 0..=255;
    /// Pressure plans in a row before it backs off (255: no limit).
    pressure_plans: u8 = [1, 2, 3, u8::MAX] in 0..=255;
    /// Percent chance a route that cannot win the round is cut into a
    /// combo reset, before the habit memory shifts it.
    reset_chance: u32 = [0, 8, 14, 20] in 0..=100;
    /// The weights of what a reset goes into: a throw, a low, a bait.
    reset_throw: i32 = [40, 40, 40, 40] in 0..=100;
    reset_low: i32 = [30, 30, 30, 30] in 0..=100;
    reset_bait: i32 = [30, 30, 30, 30] in 0..=100;
    /// The farthest gap a bait reset is held from.
    bait_near: i16 = [80, 80, 80, 80] in 0..=160;
    /// Pixels inside its crouching short's reach a low reset walks in to,
    /// and presses within. The near edge of his hurtbox stands up to 10 px
    /// nearer in a hit reaction than when he stands (Ryu SF6: 2 px from his
    /// centre standing, 4 to 12 in his reactions), so the gap it sees as he
    /// comes out of one runs that much short of the one its kick meets
    /// (#373): at 4, 17 of 20 low resets after a hit met him; at 10, 26 of
    /// 26.
    low_reset_margin: i16 = [10, 10, 10, 10] in 0..=20;
    /// A low reset's aim at his slide in a hit reaction: the fewest frames
    /// the slide is paced over (it slides in steps), and the most it looks
    /// back for the slide's start (its view holds 40 frames).
    slide_seen: u32 = [8, 8, 8, 8] in 1..=30;
    slide_back: u32 = [30, 30, 30, 30] in 1..=39;
    /// It repeats a game plan that keeps working; else it puts variety
    /// first.
    leans_on_what_works: bool = [false, false, true, true] in 0..=1;
    /// Score per time in a row a plan worked, when it leans on what works.
    worked: i32 = [8, 8, 8, 8] in 0..=40;
    /// Score taken from the plan taken last, when it puts variety first.
    variety: i32 = [12, 12, 12, 12] in 0..=40;

    // ---- Mixing at guessing points (PS1, `#387`; [`super::mix`]) ----
    /// Score points below the best within which an option is a strong one
    /// it mixes among.
    mix_band: i32 = [4, 10, 14, 18] in 0..=40;
    /// Percent weight the weakest strong option keeps against the best's
    /// 100 (100: every strong option alike).
    mix_even: u32 = [10, 40, 60, 80] in 0..=100;
    /// How many of its own last choices at a kind of guessing point it
    /// remembers ([`super::mix::MIX_KEPT`] at most).
    mix_memory: u8 = [1, 2, 3, 4] in 0..=4;
    /// Score points taken from an option for each of those choices that
    /// was of its kind, before the strong options are found: it leans away
    /// from repeating itself, against what has worked. Below 0 it adds them:
    /// it leans toward repeating itself. By the maintainer's ruling, "Easy
    /// repeats, Very Hard near chance": Easy has habits a player can learn
    /// to punish, each level up fewer, and Very Hard leans away only as far
    /// as keeps it near chance (more would make it predictably alternate).
    mix_avoid: i32 = [-8, -5, -4, 3] in -40..=40;
    /// [`Tuning::mix_avoid`] at the Blocked guessing point (its own attack
    /// just guarded). Easy, Normal and Hard keep their `mix_avoid`; Very Hard
    /// has its own, since leaning away as hard there as at the other points
    /// makes it alternate predictably after a blocked attack, and it must
    /// sit near chance.
    mix_avoid_blocked: i32 = [-8, -5, -4, 1] in -40..=40;
    /// Percent of strike-or-throw choices up close that are throws (the
    /// maintainer's ruling: strikes lead, throws about a quarter): a strong
    /// throw (within `mix_band` of the best strike) weighs as a strike
    /// scored alike, times this share, and each leans
    /// away from its repeats beyond its share. 0 weighs them as they score:
    /// Easy keeps its readable pattern.
    mix_close_throw: u32 = [0, 35, 30, 25] in 0..=99;
    /// The same share where his habits say he keeps losing to throws up
    /// close (he never techs), however the throw scores: the habit memory
    /// pushes throws up, and
    /// strikes still lead his routes.
    mix_close_exploit: u32 = [0, 40, 35, 30] in 0..=99;

    // ---- Round posture (PS2, `#388`; [`super::posture`]) ----
    /// Life-bar points (of 48) ahead at which protecting a lead begins,
    /// and at which the lead counts in full.
    posture_lead: u16 = [6, 6, 6, 6] in 1..=48;
    posture_lead_full: u16 = [20, 20, 20, 20] in 1..=48;
    /// The protect clock: the seconds shown at which protecting a lead
    /// begins, and at which the time counts in full.
    posture_protect_clock: u16 = [40, 40, 40, 40] in 0..=99;
    posture_protect_clock_full: u16 = [15, 15, 15, 15] in 0..=99;
    /// Life-bar points behind at which chasing begins, and at which the
    /// deficit counts in full.
    posture_behind: u16 = [1, 1, 1, 1] in 1..=48;
    posture_behind_full: u16 = [16, 16, 16, 16] in 1..=48;
    /// The chase clock: the seconds shown at which chasing begins, and at
    /// which the time counts in full.
    posture_chase_clock: u16 = [40, 40, 40, 40] in 0..=99;
    posture_chase_clock_full: u16 = [10, 10, 10, 10] in 0..=99;
    /// Percent the posture's strength is taken to on a round that can
    /// decide the match (either side has a round won, or it is the third),
    /// up to full: full replaces the style's numbers, so match point
    /// raises a partial posture toward full and leaves a full one as it is.
    posture_decider: u16 = [150, 150, 150, 150] in 100..=300;
    /// What protecting a lead plays at full strength, in a style's numbers
    /// ([`super::StyleNumbers`]): pixels held off, and percents of
    /// aggression, risk, patience and pressure.
    protect_range: i16 = [40, 40, 40, 40] in -60..=60;
    protect_aggression: u16 = [20, 20, 20, 20] in 0..=200;
    protect_risk: u16 = [20, 20, 20, 20] in 0..=200;
    protect_patience: u16 = [180, 180, 180, 180] in 0..=200;
    protect_pressure: u16 = [30, 30, 30, 30] in 0..=200;
    /// What chasing a deficit plays at full strength.
    chase_range: i16 = [-40, -40, -40, -40] in -60..=60;
    chase_aggression: u16 = [180, 180, 180, 180] in 0..=200;
    chase_risk: u16 = [160, 160, 160, 160] in 0..=200;
    chase_patience: u16 = [40, 40, 40, 40] in 0..=200;
    chase_pressure: u16 = [180, 180, 180, 180] in 0..=200;

    // ---- Drift (PS9, `#395`; [`super::drift`]) ----
    /// Percent of the way toward a pole style its drift may lean: Easy
    /// only partway, so it always reads as its style; Very Difficult all
    /// the way.
    drift_reach: u16 = [25, 50, 75, 100] in 0..=100;
    /// Exchanges of evidence one way, less those the other, before it
    /// drifts a step: the higher levels notice sooner.
    drift_notice: u8 = [6, 5, 4, 3] in 1..=20;
    /// Percent of the way one step of drift goes.
    drift_step: u16 = [25, 25, 25, 25] in 1..=100;
    /// Frames a step of drift holds, in which it takes no other step
    /// either way.
    drift_hold: u32 = [600, 600, 600, 600] in 0..=3600;
    /// Pixels between their centres within which an exchange neither
    /// fighter walked into is one fought going in; farther, holding him
    /// out.
    drift_close: i16 = [100, 100, 100, 100] in 0..=200;

    // ---- Habit memory ----
    /// Percent of the habit memory it leans on (0: notes but never uses).
    habit_uses: u16 = [0, 50, 75, 100] in 0..=100;
    /// Sightings weight a spot needs before it is leaned on.
    habit_sure: u16 = [100, 100, 100, 100] in 0..=1000;
    /// Share of a spot's sightings, in percent, that one answer needs at
    /// full use to be expected (less use asks more).
    habit_most: u16 = [60, 60, 60, 60] in 0..=100;
    /// Anti-air score added against a jump it expects, at full use.
    habit_anti_air: i32 = [30, 30, 30, 30] in 0..=80;

    // ---- Neutral: waiting, walking, guarding ----
    /// Score for standing still a moment.
    wait: i32 = [34, 20, 12, 8] in 0..=100;
    /// Frames of a wait, and the spread added (0 to n - 1).
    wait_frames: u32 = [6, 6, 6, 6] in 1..=24;
    wait_spread: u32 = [3, 3, 3, 3] in 1..=24;
    /// Walk-in scores: against an attack coming, out of reach, in reach.
    approach_threatened: i32 = [4, 4, 4, 4] in 0..=100;
    approach_far: i32 = [40, 40, 40, 40] in 0..=100;
    approach_near: i32 = [6, 6, 6, 6] in 0..=100;
    /// Out of reach starts this far inside its longest normal; past it,
    /// half the extra gap (up to this cap) adds to the walk in.
    approach_slack: i16 = [8, 8, 8, 8] in 0..=40;
    approach_cap: i16 = [80, 80, 80, 80] in 0..=160;
    /// Frames of a walk in and its spread.
    approach_frames: u32 = [8, 8, 8, 8] in 1..=24;
    approach_spread: u32 = [12, 12, 12, 12] in 1..=24;
    /// Walk-back scores: close in, and otherwise; the gap that is close.
    retreat_close: i32 = [26, 26, 26, 26] in 0..=100;
    retreat: i32 = [8, 8, 8, 8] in 0..=100;
    retreat_close_gap: i16 = [24, 24, 24, 24] in 0..=100;
    /// Frames of a walk back and its spread.
    retreat_frames: u32 = [8, 8, 8, 8] in 1..=24;
    retreat_spread: u32 = [10, 10, 10, 10] in 1..=24;
    /// Score for guarding in range before anything is seen
    /// (anticipation); the gap it is in range at; what an attack coming
    /// adds.
    anticipate: i32 = [6, 24, 38, 50] in 0..=100;
    guard_gap: i16 = [100, 100, 100, 100] in 0..=200;
    guard_threatened: i32 = [30, 30, 30, 30] in 0..=100;
    /// Frames of a guard and its spread.
    guard_frames: u16 = [10, 10, 10, 10] in 1..=40;
    guard_spread: u32 = [14, 14, 14, 14] in 1..=40;

    // ---- Neutral: pokes ----
    /// Score of a normal that reaches, and what each button adds (light
    /// and medium start sooner); the crouching heavy kick's knockdown adds
    /// `sweep`.
    poke: i32 = [44, 44, 44, 44] in 0..=100;
    poke_lp: i32 = [8, 8, 8, 8] in 0..=40;
    poke_mp: i32 = [4, 4, 4, 4] in 0..=40;
    poke_hp: i32 = [0, 0, 0, 0] in 0..=40;
    poke_lk: i32 = [6, 6, 6, 6] in 0..=40;
    poke_mk: i32 = [2, 2, 2, 2] in 0..=40;
    poke_hk: i32 = [0, 0, 0, 0] in 0..=40;
    sweep: i32 = [6, 6, 6, 6] in 0..=40;
    /// Link strings (true combos): the gap they start inside, the closer
    /// gap that scores more, and the two scores.
    combo_gap: i16 = [46, 46, 46, 46] in 0..=100;
    combo_close_gap: i16 = [28, 28, 28, 28] in 0..=100;
    combo_close: i32 = [58, 58, 58, 58] in 0..=100;
    combo: i32 = [52, 52, 52, 52] in 0..=100;
    /// Normal-to-special cancels: the base score, what the crouching
    /// short, standing jab and standing strong add, and how far past the
    /// normal's reach one starts (it walks in).
    cancel: i32 = [44, 44, 44, 44] in 0..=100;
    cancel_lk: i32 = [14, 14, 14, 14] in 0..=40;
    cancel_lp: i32 = [12, 12, 12, 12] in 0..=40;
    cancel_mp: i32 = [10, 10, 10, 10] in 0..=40;
    cancel_slack: i16 = [6, 6, 6, 6] in 0..=40;

    // ---- Neutral: throws ----
    /// The distance a throw is tried from, the closer one that scores
    /// more, the score, and what close and a guarding opponent add.
    throw_range: i16 = [72, 72, 72, 72] in 0..=120;
    throw_close_range: i16 = [48, 48, 48, 48] in 0..=120;
    throw: i32 = [44, 44, 44, 44] in 0..=100;
    throw_close: i32 = [16, 16, 16, 16] in 0..=60;
    throw_vs_guard: i32 = [14, 14, 14, 14] in 0..=60;
    /// Percent chance a throw goes forward (else back), and is the heavy
    /// punch (else the heavy kick).
    throw_forward: u32 = [70, 70, 70, 70] in 0..=100;
    throw_punch: u32 = [50, 50, 50, 50] in 0..=100;
    /// Frames of the crouching guard that meets a walk into throw range
    /// (and delays its tech).
    tech_guard: u16 = [16, 16, 16, 16] in 1..=40;

    // ---- Neutral: specials ----
    /// Percent of a special's score kept.
    specials: i32 = [35, 100, 100, 100] in 0..=100;
    /// A fighter with two projectiles: the gap it throws from, its score,
    /// and the farther gap that adds `shot_alt_far`.
    shot_alt_gap: i16 = [56, 56, 56, 56] in 0..=200;
    shot_alt: i32 = [48, 48, 48, 48] in 0..=100;
    shot_alt_far_gap: i16 = [120, 120, 120, 120] in 0..=300;
    shot_alt_far: i32 = [14, 14, 14, 14] in 0..=60;
    /// A short projectile: its score, thrown this far inside its range.
    shot_short: i32 = [48, 48, 48, 48] in 0..=100;
    shot_short_slack: i16 = [8, 8, 8, 8] in 0..=40;
    /// A long projectile: the gap it throws from, its score, and the
    /// farther gap that adds `shot_very_far`.
    shot_far_gap: i16 = [90, 90, 90, 90] in 0..=300;
    shot_far: i32 = [40, 40, 40, 40] in 0..=100;
    shot_very_far_gap: i16 = [150, 150, 150, 150] in 0..=300;
    shot_very_far: i32 = [18, 18, 18, 18] in 0..=60;
    /// The advancing special's band (from, up to but not including) and
    /// its score, with a second one and without.
    advance_from: i16 = [40, 40, 40, 40] in 0..=200;
    advance_to: i16 = [110, 110, 110, 110] in 0..=300;
    advance_alt: i32 = [44, 44, 44, 44] in 0..=100;
    advance: i32 = [24, 24, 24, 24] in 0..=100;
    /// A fighter with an anti-air and no projectile: the gap inside which
    /// he pokes with it, and its score.
    anti_air_poke_gap: i16 = [40, 40, 40, 40] in 0..=100;
    anti_air_poke: i32 = [18, 18, 18, 18] in 0..=100;

    // ---- Neutral: jumps ----
    /// The jump-in's band (from, up to but not including) and score.
    jump_in_from: i16 = [70, 70, 70, 70] in 0..=200;
    jump_in_to: i16 = [150, 150, 150, 150] in 0..=300;
    jump_in: i32 = [30, 30, 30, 30] in 0..=100;
    /// The frame of the jump its attack starts on, and its spread.
    jump_attack_at: u32 = [19, 19, 19, 19] in 3..=32;
    jump_attack_spread: u32 = [7, 7, 7, 7] in 1..=10;
    /// The gap inside which it may jump back, and the score.
    jump_back_gap: i16 = [60, 60, 60, 60] in 0..=200;
    jump_back: i32 = [6, 6, 6, 6] in 0..=100;

    // ---- Answers: a jump at it (anti-air commitment) ----
    /// The distance a jump is answered from, the scores of guarding,
    /// walking back and its anti-air special, the distance its crouching
    /// heavy punch is tried from, and that normal's score.
    jump_watch: i16 = [200, 200, 200, 200] in 0..=400;
    jump_guard: i32 = [55, 55, 55, 55] in 0..=100;
    jump_retreat: i32 = [12, 12, 12, 12] in 0..=100;
    jump_anti_air: i32 = [62, 62, 62, 62] in 0..=100;
    jump_normal_range: i16 = [130, 130, 130, 130] in 0..=300;
    jump_normal: i32 = [38, 38, 38, 38] in 0..=100;

    // ---- Answers: a projectile ----
    /// The guard's score; the band it jumps the shot from and that score;
    /// the distance beyond which it answers with its own, and that score.
    shot_guard: i32 = [45, 45, 45, 45] in 0..=100;
    shot_jump_from: i16 = [48, 48, 48, 48] in 0..=300;
    shot_jump_to: i16 = [170, 170, 170, 170] in 0..=300;
    shot_jump: i32 = [40, 40, 40, 40] in 0..=100;
    shot_answer_from: i16 = [80, 80, 80, 80] in 0..=300;
    shot_answer: i32 = [36, 36, 36, 36] in 0..=100;

    // ---- Answers: a ground attack, and punishes ----
    /// The gap inside which a ground attack is guarded.
    attack_watch: i16 = [150, 150, 150, 150] in 0..=300;
    /// Percent chance a standing attack is guarded low under standard
    /// blocking.
    guard_low: u32 = [50, 50, 50, 50] in 0..=100;
    /// How far past its heavy normals' reach a whiff is punished, and
    /// past its crouching jab's a guarded attack is.
    whiff_slack: i16 = [6, 6, 6, 6] in 0..=40;
    jab_slack: i16 = [6, 6, 6, 6] in 0..=40;
    /// A whiff punish: the gap a link string goes from and its chance; the
    /// gap its anti-air goes from; the chance of the heavy kick over the
    /// heavy punch where both reach.
    punish_combo_gap: i16 = [32, 32, 32, 32] in 0..=100;
    punish_combo: u32 = [60, 60, 60, 60] in 0..=100;
    punish_anti_air_gap: i16 = [36, 36, 36, 36] in 0..=100;
    punish_kick: u32 = [50, 50, 50, 50] in 0..=100;

    // ---- The shimmy (SF2 era, SC15) ----
    /// How far inside a timed attack's reach a walk in counts as there,
    /// how far past it a walk stopped against his body still does, the
    /// frames it must have stood still to count as stopped, and the
    /// frames of each walk back out.
    shimmy: i16 = [10, 10, 10, 10] in 0..=40;
    shimmy_body: i16 = [12, 12, 12, 12] in 0..=40;
    shimmy_stuck: u32 = [4, 4, 4, 4] in 1..=20;
    shimmy_out: u8 = [6, 6, 6, 6] in 1..=24;
}

impl From<Level> for Tuning {
    fn from(level: Level) -> Tuning {
        Tuning::of(level)
    }
}

impl Tuning {
    /// Percent chance a motion, a link or a route's next step goes in
    /// cleanly: `execution`, and under pressure `pressure_slip` percent of
    /// its miss chance less.
    pub const fn clean(&self, pressure: bool) -> u32 {
        let execution = self.execution;
        if pressure { execution.saturating_sub((100 - execution) * self.pressure_slip / 100) } else { execution }
    }

    /// The knob called `name`.
    pub fn knob(name: &str) -> Option<&'static Knob> {
        KNOBS.iter().find(|knob| knob.name == name)
    }

    /// The knobs that lie outside their ranges, by name.
    pub fn out_of_range(&self) -> Vec<&'static str> {
        KNOBS.iter().filter(|k| !(k.min..=k.max).contains(&(k.get)(self))).map(|k| k.name).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

    #[test]
    fn every_knob_has_a_name_of_its_own_and_a_range_holding_every_level() {
        let mut names: Vec<_> = KNOBS.iter().map(|k| k.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), KNOBS.len(), "knob names are unique");
        for knob in KNOBS {
            assert!(knob.min <= knob.max, "{knob:?}");
        }
        for level in LEVELS {
            assert_eq!(Tuning::of(level).out_of_range(), Vec::<&str>::new(), "{level:?}");
        }
    }

    #[test]
    fn a_knob_reads_back_what_is_written_and_touches_nothing_else() {
        for knob in KNOBS {
            let shipped = Tuning::of(Level::Normal);
            let mut t = shipped;
            let other = if (knob.get)(&t) == knob.min { knob.max } else { knob.min };
            (knob.set)(&mut t, other);
            assert_eq!((knob.get)(&t), other, "{knob:?}");
            for rest in KNOBS.iter().filter(|k| k.name != knob.name) {
                assert_eq!((rest.get)(&t), (rest.get)(&shipped), "{} moved {}", knob.name, rest.name);
            }
        }
    }

    #[test]
    fn a_tuning_round_trips_through_json_and_refuses_an_unknown_knob() {
        for level in LEVELS {
            let t = Tuning::of(level);
            let json = serde_json::to_string(&t).unwrap();
            assert_eq!(serde_json::from_str::<Tuning>(&json).unwrap(), t);
        }
        let mut value = serde_json::to_value(Tuning::of(Level::Hard)).unwrap();
        value.as_object_mut().unwrap().insert("no_such_knob".into(), 1.into());
        assert!(serde_json::from_value::<Tuning>(value).is_err());
    }

    /// The numbers the Fair CPU played before they became data (CA5): the
    /// level tables that differ by level, as `Level`'s methods and
    /// `habit::uses` gave them.
    #[test]
    fn the_shipped_rows_keep_the_numbers_from_before_ca5() {
        let stock = u16::from(STOCK_AT);
        let rows: [(&str, [i64; 4]); 14] = [
            ("guard", [35, 60, 80, 92]),
            ("quality", [45, 65, 80, 90]),
            ("reset_chance", [0, 8, 14, 20]),
            ("execution", [70, 85, 93, 97]),
            ("spends_meter", [0, 1, 1, 1]),
            ("answers_with_super", [0, 1, 1, 1]),
            ("keeps_cancel_rush", [1, 0, 0, 0]),
            ("route_hits", [3, 4, 7, 255]),
            ("pressure_plans", [1, 2, 3, 255]),
            ("drive_kept", [65535, i64::from(stock * 3 / 2), i64::from(stock / 2), 0]),
            ("drive_reserve", [i64::from(stock * 3 / 2), i64::from(stock * 3 / 2), 0, 0]),
            ("anticipate", [6, 24, 38, 50]),
            ("wait", [34, 20, 12, 8]),
            ("specials", [35, 100, 100, 100]),
        ];
        for (name, values) in rows {
            let knob = Tuning::knob(name).unwrap_or_else(|| panic!("{name}"));
            let shipped = LEVELS.map(|level| (knob.get)(&Tuning::of(level)));
            assert_eq!(shipped, values, "{name}");
        }
        assert_eq!(LEVELS.map(|l| Tuning::of(l).habit_uses), [0, 50, 75, 100]);
        assert_eq!(LEVELS.map(|l| Tuning::of(l).leans_on_what_works), [false, false, true, true]);
    }

    #[test]
    fn clean_slips_half_again_from_sure_under_pressure_as_before() {
        for level in LEVELS {
            let t = Tuning::of(level);
            let execution = t.execution;
            assert_eq!(t.clean(false), execution);
            assert_eq!(t.clean(true), execution.saturating_sub((100 - execution) / 2), "{level:?}");
        }
    }
}
