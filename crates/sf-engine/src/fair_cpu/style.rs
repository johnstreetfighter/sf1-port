//! Play styles (PS3, `#389`; spec `#386`, ADR-0035): the lasting intent a
//! stronger Fair CPU plays with, as a few readable numbers that weight the
//! numbers it already plays ([`super::Tuning`]) and the game plans it
//! already has.
//!
//! **The numbers.** One row per number, one column per style, in the
//! tuning table's pattern ([`super::tuning`]): a maintainer reads and
//! adjusts them here, and a tuner reaches them through [`STYLE_KNOBS`] or
//! serde. Percents are against the level's own play: 100 changes nothing.
//! - **range:** pixels it holds off from where its level fights (negative:
//!   closer in), and guards before it sees anything from;
//! - **aggression:** walking in, against walking back and holding ground;
//!   below 100, a game plan that starts by walking in or attacking goes by
//!   as often as it falls short, outside a guessing point (PS2, `#388`);
//! - **risk:** jump-ins and advancing specials, against guarding before it
//!   sees anything;
//! - **projectile:** its projectiles, in neutral and in answer;
//! - **throw:** its throws, and throws as a combo reset;
//! - **patience:** waiting, and its anti-air answers to a jump;
//! - **pressure:** how many pressure plans it takes in a row, and how much
//!   a pressure plan scores;
//! - **focus:** the event it watches for at its fast delay when no game
//!   plan step names one ([`super::focus`]); `None` keeps the situation's;
//! - **plan_swing:** how many percent above 100 a number is for each point
//!   it adds to a game plan's score (below): 4 in every style.
//!
//! **How they enter.** [`StyleNumbers::tune`] scales the level's numbers:
//! each knob a style touches is multiplied by its percent (or by 200 minus
//! it, for the knobs that pull the other way) and divided by 100, so 100 is
//! exactly the number it was. [`StyleNumbers::plan_bonus`] adds to a game
//! plan's score a point for every `plan_swing` percent a number is above
//! 100 (and takes one away below), for each kind of thing the plan does.
//!
//! **HOME** is each fighter's home style (PS8, `#394`): the one the cast
//! table (`home-styles.json`, PS4) gives him, or his exception for the era
//! style he plays in ([`home_style`], [`PlayStyle::played_by`]). It has no
//! numbers of its own. **No style** ([`StyleNumbers::NEUTRAL`], the NONE
//! column) is every number at 100, range 0 and no focus of its own: the
//! stronger play's choices, and the random numbers it draws, are those it
//! made before styles, which HOME played until PS8. A level that plays no
//! style, and a CPU whose fighter is unknown, play it.
//!
//! **RUSHDOWN and GRAPPLER** (PS5, `#391`) have their own numbers, picked
//! by PS5 from measured spars, a start until the tuner (CA6, `#375`) sets
//! them:
//! RUSHDOWN fights 30 pixels closer, walks in more, waits half as much and
//! takes twice the pressure; GRAPPLER fights as close, walks in a little
//! more, risks and fires a little less, throws 70% more and presses 60%
//! more. Where those weights over the shared game plans cannot make a style
//! show, it weighs a few plans of its own beside them
//! ([`super::game::STYLE_PLANS`]): RUSHDOWN's pressure that keeps going
//! after a guard, GRAPPLER's walk-up, tick and meaty throws. A style's own
//! plan that walks in or attacks is weighed by its aggression too
//! ([`StyleNumbers::own_plan_bonus`]). HOME weighs none of them.
//!
//! **ZONING and TURTLE** (PS6, `#392`), picked the same way: ZONING holds
//! off 40 pixels, walks in, risks and throws less, fires 70% more, waits and
//! answers jumps half again as much and presses less; its own plans throw
//! a projectile and wait behind it, walk back out to throwing range, and
//! hold its ground for a long poke at the tip of its longest normal
//! ([`super::game::Act::LongPoke`]), which is how Birdie, with no
//! projectile, zones. TURTLE walks in well under half as much, risks half
//! as much, waits 60% more and presses half as much, and its own plans
//! guard until it sees his ground attack whiff or be guarded, then punish
//! its recovery ([`super::game::Act::WaitToPunish`], the PS6 review's).
//!
//! **FOOTSIES** (PS7, `#393`), picked the same way: it fires 40% fewer
//! projectiles and risks less, and its own plans hold the edge of his reach
//! in a crouching guard, punish what he whiffs there and poke him as he
//! walks into the tip of its longest normal
//! ([`super::game::Act::Footsie`]); from afar it plays its fighter's plans
//! until it is near enough to walk to that edge.
//!
//! **A fighter's own adjustments** to a style sit in [`ADJUSTMENTS`], one
//! row per knob changed, for where tuning needs one: Birdie's zoning holds
//! off farther and walks in less (PS6).
//!
//! Only the stronger play reads a style: with its switch off the play is
//! unchanged. Arcade, Ranked and online CPU matches play HOME, each
//! fighter's home style ([`crate::config::MatchConfig::cpu_style`]); a
//! level that plays no style ([`super::Level::plays_styles`]) plays none.

use super::focus::Focus;
use super::game::{Act, GamePlan};
use super::mix::{GuessPoint, MixKind};
use super::tuning::{KnobValue, Tuning, KNOBS};
use super::{Choice, Role};
use crate::era::EraFamily;
use crate::roster::{RosterFighter, TournamentFighter};
use serde::{Deserialize, Serialize};

/// The six play styles: HOME (the fighter's own) and the five a player may
/// pick for a CPU in Local and Training.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayStyle {
    #[default]
    Home,
    Rushdown,
    Zoning,
    Footsies,
    Turtle,
    Grappler,
}

impl PlayStyle {
    /// Every style, in the menu's order.
    pub const ALL: [PlayStyle; 6] =
        [PlayStyle::Home, PlayStyle::Rushdown, PlayStyle::Zoning, PlayStyle::Footsies, PlayStyle::Turtle, PlayStyle::Grappler];

    /// Its name as the menu draws it.
    pub const fn label(self) -> &'static str {
        match self {
            PlayStyle::Home => "HOME",
            PlayStyle::Rushdown => "RUSHDOWN",
            PlayStyle::Zoning => "ZONING",
            PlayStyle::Footsies => "FOOTSIES",
            PlayStyle::Turtle => "TURTLE",
            PlayStyle::Grappler => "GRAPPLER",
        }
    }

    /// Its name in the match-config file.
    pub const fn slug(self) -> &'static str {
        match self {
            PlayStyle::Home => "home",
            PlayStyle::Rushdown => "rushdown",
            PlayStyle::Zoning => "zoning",
            PlayStyle::Footsies => "footsies",
            PlayStyle::Turtle => "turtle",
            PlayStyle::Grappler => "grappler",
        }
    }

    pub fn from_slug(slug: &str) -> Option<PlayStyle> {
        PlayStyle::ALL.into_iter().find(|style| style.slug() == slug)
    }
}

crate::canonical::canonical_enum!(PlayStyle, "PlayStyle.v1";
    Home => 0,
    Rushdown => 1,
    Zoning => 2,
    Footsies => 3,
    Turtle => 4,
    Grappler => 5,
);

/// A default focus as a knob: 0 the situation's, else one of
/// [`Focus::ALL`] counted from 1.
impl KnobValue for Option<Focus> {
    fn to_knob(self) -> i64 {
        self.and_then(|focus| Focus::ALL.iter().position(|&f| f == focus)).map_or(0, |at| at as i64 + 1)
    }
    fn from_knob(value: i64) -> Self {
        usize::try_from(value).ok().and_then(|at| at.checked_sub(1)).and_then(|at| Focus::ALL.get(at).copied())
    }
}

/// One style number: its name, the range a tuner may search (inclusive),
/// and how to read and write it in a [`StyleNumbers`].
#[derive(Clone, Copy)]
pub struct StyleKnob {
    pub name: &'static str,
    pub min: i64,
    pub max: i64,
    pub get: fn(&StyleNumbers) -> i64,
    pub set: fn(&mut StyleNumbers, i64),
}

impl std::fmt::Debug for StyleKnob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} in {}..={}", self.name, self.min, self.max)
    }
}

macro_rules! styles {
    ($(
        $(#[doc = $doc:literal])*
        $field:ident ($name:ident): $ty:ty = [$none:expr, $rushdown:expr, $zoning:expr, $footsies:expr, $turtle:expr, $grappler:expr] in $min:literal ..= $max:literal;
    )*) => {
        /// A play style's numbers ([`StyleNumbers::of`]).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct StyleNumbers {
            $( $(#[doc = $doc])* pub $field: $ty, )*
        }

        impl StyleNumbers {
            /// No style's numbers (the table's NONE column): every number at
            /// 100, range 0 and no focus of its own, so the stronger play
            /// makes the choices, and draws the random numbers, it made
            /// before styles. They are what the five styles weigh against,
            /// and what a CPU plays when it plays no style: at a level that
            /// plays none, or for a fighter the cast table does not know.
            /// Until PS8 (`#394`) HOME played these.
            pub const NEUTRAL: StyleNumbers = StyleNumbers { $( $field: $none, )* };

            /// The shared numbers of `style`, before any fighter's own
            /// adjustment ([`StyleNumbers::for_fighter`]). HOME has none of
            /// its own: a CPU playing HOME plays its fighter's home style
            /// ([`PlayStyle::played_by`]), so asked for HOME's, this gives
            /// [`StyleNumbers::NEUTRAL`].
            pub const fn of(style: PlayStyle) -> StyleNumbers {
                match style {
                    PlayStyle::Home => Self::NEUTRAL,
                    PlayStyle::Rushdown => StyleNumbers { $( $field: $rushdown, )* },
                    PlayStyle::Zoning => StyleNumbers { $( $field: $zoning, )* },
                    PlayStyle::Footsies => StyleNumbers { $( $field: $footsies, )* },
                    PlayStyle::Turtle => StyleNumbers { $( $field: $turtle, )* },
                    PlayStyle::Grappler => StyleNumbers { $( $field: $grappler, )* },
                }
            }
        }

        /// A style number by name, as a fighter's own adjustment names it:
        /// one per row of the table, in its order.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum StyleKnobName {
            $( $name, )*
        }

        /// Every style number, in the table's order, with its range.
        pub const STYLE_KNOBS: &[StyleKnob] = &[$(
            StyleKnob {
                name: stringify!($field),
                min: $min,
                max: $max,
                get: |s| KnobValue::to_knob(s.$field),
                set: |s, v| s.$field = KnobValue::from_knob(v),
            },
        )*];
    };
}

const JUMP: Option<Focus> = Some(Focus::Jump);
const ATTACK: Option<Focus> = Some(Focus::Attack);
const WHIFF: Option<Focus> = Some(Focus::Whiff);
const WALK_IN: Option<Focus> = Some(Focus::WalkIn);

styles! {
    //                                  NONE  RUSH  ZONE  FOOT  TURT  GRAP
    /// Pixels it holds off from where its level fights (negative: closer).
    range (Range): i16 =              [   0,  -30,   40,    0,    0,  -30] in -60..=60;
    /// Percent: walking in, against walking back and holding ground.
    aggression (Aggression): u16 =    [ 100,  150,   90,  100,   40,  130] in 0..=200;
    /// Percent: jump-ins and advancing specials, against guarding before
    /// it sees anything.
    risk (Risk): u16 =                [ 100,  100,   70,   70,   50,   80] in 0..=200;
    /// Percent: its projectiles.
    projectile (Projectile): u16 =    [ 100,  100,  170,   60,  100,   90] in 0..=200;
    /// Percent: its throws.
    throw (Throw): u16 =              [ 100,  100,   80,  100,  100,  170] in 0..=200;
    /// Percent: waiting, and its anti-air answers.
    patience (Patience): u16 =        [ 100,   50,  150,  100,  160,  100] in 0..=200;
    /// Percent: staying on him after a guarded attack.
    pressure (Pressure): u16 =        [ 100,  200,   70,  100,   50,  160] in 0..=200;
    /// What it watches for when no game plan step names a focus.
    focus (Focus): Option<Focus> =    [None, ATTACK, JUMP, WHIFF, JUMP, WALK_IN] in 0..=6;
    /// Percent of a style number above 100 that adds one point to a game
    /// plan's score, for each kind of thing the plan does.
    plan_swing (PlanSwing): u16 =     [   4,    4,    4,    4,    4,    4] in 1..=50;
}

/// How many style numbers there are: the rows of [`STYLE_KNOBS`].
pub const STYLE_KNOB_COUNT: usize = STYLE_KNOBS.len();

/// A fighter's own adjustment to one number of one style: where tuning
/// needs it, `knob` takes `value` for `fighter` playing `style`, in every
/// era style.
#[derive(Clone, Copy, Debug)]
pub struct Adjustment {
    pub fighter: TournamentFighter,
    pub style: PlayStyle,
    pub knob: StyleKnobName,
    pub value: i64,
}

impl StyleKnobName {
    /// Its row of [`STYLE_KNOBS`].
    pub fn knob(self) -> &'static StyleKnob {
        &STYLE_KNOBS[self as usize]
    }
}

/// Every fighter's own adjustments: PS7 and the tuner (CA6, `#375`) add
/// more.
pub const ADJUSTMENTS: &[Adjustment] = &[
    // Zoning Birdie (PS6, `#392`) has no projectile to hold him out with:
    // he holds off as far as a style may, and walks in less.
    Adjustment { fighter: TournamentFighter::Birdie, style: PlayStyle::Zoning, knob: StyleKnobName::Range, value: 60 },
    Adjustment { fighter: TournamentFighter::Birdie, style: PlayStyle::Zoning, knob: StyleKnobName::Aggression, value: 70 },
];

/// The cast table (PS4, `#390`), as the maintainer approved it: each roster
/// fighter's home style, and the era styles where his kit calls for another.
pub const CAST_TABLE: &str = include_str!("home-styles.json");

/// Every era style, in the order the cast table's lookup keeps them.
const FAMILIES: [EraFamily; 9] = [
    EraFamily::Sf1987,
    EraFamily::Sf1Plus,
    EraFamily::Sf2,
    EraFamily::SfZ,
    EraFamily::Sf3,
    EraFamily::Sf4,
    EraFamily::Sf5,
    EraFamily::Sf6,
    EraFamily::Kessen,
];

/// An era style's place in [`FAMILIES`] (the match names every one, so a
/// new era style cannot be left out of the lookup).
const fn family_at(family: EraFamily) -> usize {
    match family {
        EraFamily::Sf1987 => 0,
        EraFamily::Sf1Plus => 1,
        EraFamily::Sf2 => 2,
        EraFamily::SfZ => 3,
        EraFamily::Sf3 => 4,
        EraFamily::Sf4 => 5,
        EraFamily::Sf5 => 6,
        EraFamily::Sf6 => 7,
        EraFamily::Kessen => 8,
    }
}

/// The name the cast table gives `fighter`: his roster name, but for the
/// two whose entries carry their full names.
fn cast_name(fighter: RosterFighter) -> &'static str {
    use crate::roster::BonusChallenger;
    match fighter {
        RosterFighter::Bonus(BonusChallenger::Nash) => "Charlie Nash",
        RosterFighter::Bonus(BonusChallenger::Haggar) => "Mike Haggar",
        _ => fighter.name(),
    }
}

/// Each roster fighter's home style by era style, and with no era style
/// in force (the last column), read once from [`CAST_TABLE`].
type HomeStyles = [[PlayStyle; FAMILIES.len() + 1]; RosterFighter::ALL.len()];

fn home_styles() -> &'static HomeStyles {
    static TABLE: std::sync::OnceLock<HomeStyles> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        #[derive(Deserialize)]
        struct Entry {
            home: String,
            exceptions: std::collections::BTreeMap<String, String>,
        }
        #[derive(Deserialize)]
        struct File {
            fighters: std::collections::BTreeMap<String, Entry>,
        }
        let file: File = serde_json::from_str(CAST_TABLE).expect("the cast table parses");
        let style = |label: &str| {
            PlayStyle::ALL
                .into_iter()
                .find(|s| *s != PlayStyle::Home && s.label() == label)
                .unwrap_or_else(|| panic!("the cast table names a style: {label}"))
        };
        RosterFighter::ALL.map(|fighter| {
            let entry = file.fighters.get(cast_name(fighter)).unwrap_or_else(|| panic!("the cast table names {}", fighter.name()));
            let home = style(&entry.home);
            let mut row = [home; FAMILIES.len() + 1];
            for (family, at) in FAMILIES.iter().zip(0..) {
                if let Some(other) = entry.exceptions.get(&format!("{family:?}")) {
                    row[at] = style(other);
                }
            }
            row
        })
    })
}

/// `fighter`'s home style (PS8, `#394`) in era style `family` (`None`: no
/// era style in force), from the cast table: his own style, or his
/// exception for that era style. Never HOME.
pub fn home_style(fighter: RosterFighter, family: Option<EraFamily>) -> PlayStyle {
    let row = &home_styles()[usize::from(fighter.slot())];
    row[family.map_or(FAMILIES.len(), family_at)]
}

impl PlayStyle {
    /// The style a CPU picked to play `self` plays (PS8, `#394`): a picked
    /// style itself, for any fighter; HOME, its fighter's home style in
    /// its era style ([`home_style`]), and no style (`None`) when it does
    /// not know who its fighter is. Never HOME.
    pub fn played_by(self, fighter: Option<RosterFighter>, family: Option<EraFamily>) -> Option<PlayStyle> {
        match self {
            PlayStyle::Home => fighter.map(|fighter| home_style(fighter, family)),
            style => Some(style),
        }
    }
}

impl StyleNumbers {
    /// The numbers of `style` (`None`: no style, [`StyleNumbers::NEUTRAL`])
    /// for `fighter`, with his own adjustments.
    pub fn for_fighter(style: Option<PlayStyle>, fighter: Option<TournamentFighter>) -> StyleNumbers {
        let Some(style) = style else { return StyleNumbers::NEUTRAL };
        let mut numbers = StyleNumbers::of(style);
        for adjustment in ADJUSTMENTS.iter().filter(|a| Some(a.fighter) == fighter && a.style == style) {
            (adjustment.knob.knob().set)(&mut numbers, adjustment.value);
        }
        numbers
    }

    /// The knob called `name`.
    pub fn knob(name: &str) -> Option<&'static StyleKnob> {
        STYLE_KNOBS.iter().find(|knob| knob.name == name)
    }

    /// The knobs that lie outside their ranges, by name.
    pub fn out_of_range(&self) -> Vec<&'static str> {
        STYLE_KNOBS.iter().filter(|k| !(k.min..=k.max).contains(&(k.get)(self))).map(|k| k.name).collect()
    }

    /// The level's numbers `tune` as this style plays them. At 100 percent
    /// and range 0 every number is the one given.
    pub fn tune(&self, tune: Tuning) -> Tuning {
        let mut t = tune;
        let more = |value: i32, percent: u16| value * i32::from(percent) / 100;
        let less = |value: i32, percent: u16| value * (200 - i32::from(percent.min(200))) / 100;
        // Aggression: walking in, against walking back and waiting.
        t.approach_far = more(t.approach_far, self.aggression);
        t.approach_near = more(t.approach_near, self.aggression);
        t.approach_threatened = more(t.approach_threatened, self.aggression);
        t.retreat = less(t.retreat, self.aggression);
        t.retreat_close = less(t.retreat_close, self.aggression);
        // Risk: committing in neutral, against guarding on spec.
        t.jump_in = more(t.jump_in, self.risk);
        t.advance = more(t.advance, self.risk);
        t.advance_alt = more(t.advance_alt, self.risk);
        t.anticipate = less(t.anticipate, self.risk);
        // Projectiles, in neutral and in answer to his.
        t.shot_alt = more(t.shot_alt, self.projectile);
        t.shot_alt_far = more(t.shot_alt_far, self.projectile);
        t.shot_short = more(t.shot_short, self.projectile);
        t.shot_far = more(t.shot_far, self.projectile);
        t.shot_very_far = more(t.shot_very_far, self.projectile);
        t.shot_answer = more(t.shot_answer, self.projectile);
        // Throws, and throws as a combo reset.
        t.throw = more(t.throw, self.throw);
        t.throw_close = more(t.throw_close, self.throw);
        t.throw_vs_guard = more(t.throw_vs_guard, self.throw);
        t.reset_throw = more(t.reset_throw, self.throw);
        // Patience: waiting, and the answers to a jump.
        t.wait = more(t.wait, self.patience);
        t.jump_anti_air = more(t.jump_anti_air, self.patience);
        t.jump_normal = more(t.jump_normal, self.patience);
        // Pressure plans in a row (no limit stays none).
        if t.pressure_plans != u8::MAX {
            t.pressure_plans = (u32::from(t.pressure_plans) * u32::from(self.pressure) / 100).min(254) as u8;
        }
        // Range: out of reach starts nearer its longest normal, and close
        // in reaches farther, the more it holds off.
        let clamp = |value: i16, name: &str| {
            let knob = KNOBS.iter().find(|k| k.name == name).expect("a tuning knob");
            i64::from(value).clamp(knob.min, knob.max) as i16
        };
        if self.range != 0 {
            t.approach_slack = clamp(t.approach_slack.saturating_sub(self.range), "approach_slack");
            t.retreat_close_gap = clamp(t.retreat_close_gap.saturating_add(self.range), "retreat_close_gap");
            // It guards before it sees anything from as far as it holds.
            t.guard_gap = clamp(t.guard_gap.saturating_add(self.range), "guard_gap");
        }
        t
    }

    /// What this style adds to `plan`'s score: for a plan that presses
    /// (after a guarded attack, on a knocked-down or cornered opponent),
    /// throws (a throw or a command throw, [`super::mix::throws`]), fires a projectile or jumps in, a point for each
    /// `plan_swing` percent its number for that is above 100.
    pub(super) fn plan_bonus(&self, plan: &GamePlan) -> i32 {
        let lean = |percent: u16| self.lean(percent);
        let does = |f: fn(Act) -> bool| plan.steps.iter().any(|step| f(step.act));
        let mut bonus = 0;
        if plan.pressure() {
            bonus += lean(self.pressure);
        }
        if does(super::mix::throws) {
            bonus += lean(self.throw);
        }
        if does(|act| matches!(act, Act::Shot | Act::Do(Choice::Special(Role::Projectile)))) {
            bonus += lean(self.projectile);
        }
        if does(|act| matches!(act, Act::JumpIn { .. } | Act::Do(Choice::JumpIn))) {
            bonus += lean(self.risk);
        }
        bonus
    }

    /// The points a style number of `percent` adds to a plan's score: one
    /// for each `plan_swing` percent above 100, one taken away for each
    /// below.
    fn lean(&self, percent: u16) -> i32 {
        (i32::from(percent) - 100) / i32::from(self.plan_swing.max(1))
    }

    /// What this style adds to one of its own game plans' score (PS5,
    /// `#391`; [`super::game::STYLE_PLANS`]), beside [`Self::plan_bonus`]:
    /// for a plan that starts by walking in or attacking, a point for each
    /// `plan_swing` percent its aggression is above 100 (and one taken
    /// away below), so a round posture that protects a lead calls its
    /// rush off. The shared plans never take this: HOME, which has no
    /// plans of its own, plays as before.
    pub(super) fn own_plan_bonus(&self, plan: &GamePlan) -> i32 {
        if plan.steps.first().is_some_and(|step| step.act.commits()) {
            self.lean(self.aggression)
        } else {
            0
        }
    }

    /// The percent its mixing at a guessing point tilts an option of
    /// `kind` by (PS1, `#387`; [`super::mix`]): its throw number for a
    /// throw, its patience for holding back, and for a strike its pressure
    /// (on his wake-up and after a guarded attack) or its aggression (at
    /// close range). 100, HOME's, tilts nothing.
    pub fn mix_tilt(&self, point: GuessPoint, kind: MixKind) -> u16 {
        match (kind, point) {
            (MixKind::Throw, _) => self.throw,
            (MixKind::Hold, _) => self.patience,
            (MixKind::Strike, GuessPoint::Close) => self.aggression,
            (MixKind::Strike, GuessPoint::Wakeup | GuessPoint::Blocked) => self.pressure,
        }
    }

    /// The focus it watches for when no game plan step names one: its own,
    /// or `situation`'s.
    pub(super) fn default_focus(&self, situation: Focus) -> Focus {
        self.focus.unwrap_or(situation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::Level;

    const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

    #[test]
    fn every_style_knob_has_a_name_of_its_own_and_a_range_holding_every_style() {
        let mut names: Vec<_> = STYLE_KNOBS.iter().map(|k| k.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), STYLE_KNOBS.len());
        for style in PlayStyle::ALL {
            assert_eq!(StyleNumbers::of(style).out_of_range(), Vec::<&str>::new(), "{style:?}");
        }
        for adjustment in ADJUSTMENTS {
            assert_eq!(StyleNumbers::for_fighter(Some(adjustment.style), Some(adjustment.fighter)).out_of_range(), Vec::<&str>::new());
        }
    }

    /// A fighter's adjustment names its number by type: each name is the
    /// row of its own number.
    #[test]
    fn each_style_knob_name_is_its_own_row() {
        let names = [StyleKnobName::Range, StyleKnobName::Aggression, StyleKnobName::Risk, StyleKnobName::Projectile,
            StyleKnobName::Throw, StyleKnobName::Patience, StyleKnobName::Pressure, StyleKnobName::Focus, StyleKnobName::PlanSwing];
        assert_eq!(names.len(), STYLE_KNOBS.len());
        for name in names {
            let snake: String = format!("{name:?}").chars().enumerate()
                .flat_map(|(at, c)| if c.is_ascii_uppercase() && at > 0 { vec!['_', c.to_ascii_lowercase()] } else { vec![c.to_ascii_lowercase()] })
                .collect();
            assert_eq!(name.knob().name, snake, "{name:?}");
        }
    }

    #[test]
    fn a_style_knob_reads_back_what_is_written_and_touches_nothing_else() {
        for knob in STYLE_KNOBS {
            let shipped = StyleNumbers::of(PlayStyle::Zoning);
            let mut s = shipped;
            let other = if (knob.get)(&s) == knob.min { knob.max } else { knob.min };
            (knob.set)(&mut s, other);
            assert_eq!((knob.get)(&s), other, "{knob:?}");
            for rest in STYLE_KNOBS.iter().filter(|k| k.name != knob.name) {
                assert_eq!((rest.get)(&s), (rest.get)(&shipped), "{} moved {}", knob.name, rest.name);
            }
        }
    }

    #[test]
    fn style_numbers_round_trip_through_json() {
        for style in PlayStyle::ALL {
            let numbers = StyleNumbers::of(style);
            let json = serde_json::to_string(&numbers).unwrap();
            assert_eq!(serde_json::from_str::<StyleNumbers>(&json).unwrap(), numbers);
        }
    }

    #[test]
    fn a_style_names_itself_by_its_slug_and_label() {
        for style in PlayStyle::ALL {
            assert_eq!(PlayStyle::from_slug(style.slug()), Some(style));
            assert_eq!(style.label(), style.slug().to_ascii_uppercase());
        }
        assert_eq!(PlayStyle::default(), PlayStyle::Home);
        assert_eq!(PlayStyle::from_slug("brawler"), None);
    }

    /// No style is the identity: every level's numbers, and any numbers a
    /// tuner gives, come back as they were; no game plan scores
    /// differently; and the focus is the situation's. (Before PS8 these
    /// were HOME's numbers.)
    #[test]
    fn no_style_leaves_every_number_plan_score_and_focus_as_it_was() {
        let home = StyleNumbers::NEUTRAL;
        assert_eq!(StyleNumbers::for_fighter(None, Some(TournamentFighter::Birdie)), home);
        for level in LEVELS {
            assert_eq!(home.tune(Tuning::of(level)), Tuning::of(level), "{level:?}");
            // Each knob at each end of its range, too.
            for knob in KNOBS {
                for value in [knob.min, knob.max] {
                    let mut t = Tuning::of(level);
                    (knob.set)(&mut t, value);
                    assert_eq!(home.tune(t), t, "{level:?} {knob:?} = {value}");
                }
            }
        }
        use crate::era::EraFamily;
        let families = [None, Some(EraFamily::Sf1987), Some(EraFamily::Sf1Plus), Some(EraFamily::Sf2), Some(EraFamily::SfZ),
            Some(EraFamily::Sf3), Some(EraFamily::Sf4), Some(EraFamily::Sf5), Some(EraFamily::Sf6), Some(EraFamily::Kessen)];
        for fighter in TournamentFighter::ALL {
            assert_eq!(StyleNumbers::for_fighter(None, Some(fighter)), home);
            for family in families {
                for plan in super::super::game::plans(Some(fighter), family) {
                    assert_eq!(home.plan_bonus(plan), 0);
                }
            }
        }
        for focus in Focus::ALL {
            assert_eq!(home.default_focus(focus), focus);
        }
    }

    /// PS8 (`#394`): the cast table (`home-styles.json`, PS4) names each of
    /// the forty roster fighters once and only them, and gives each one of
    /// the five styles in every era style: never HOME, never none.
    #[test]
    fn every_roster_fighter_has_a_home_style_in_every_era_style() {
        use crate::roster::RosterFighter;
        let file: serde_json::Value = serde_json::from_str(CAST_TABLE).expect("the cast table parses");
        let entries = file["fighters"].as_object().expect("a fighters object");
        assert_eq!(entries.len(), RosterFighter::ALL.len(), "one entry a roster fighter");
        for name in entries.keys() {
            assert!(RosterFighter::ALL.iter().any(|&f| cast_name(f) == name.as_str()), "{name} is a roster fighter");
        }
        for fighter in RosterFighter::ALL {
            for family in FAMILIES.map(Some).into_iter().chain([None]) {
                let style = home_style(fighter, family);
                assert_ne!(style, PlayStyle::Home, "{fighter:?} {family:?}");
                assert_eq!(PlayStyle::Home.played_by(Some(fighter), family), Some(style), "{fighter:?} {family:?}");
            }
        }
    }

    /// PS8 (`#394`): each fighter's home style is the one the maintainer
    /// approved, read from the file itself, with his era-style exceptions:
    /// Birdie is GRAPPLER except in the 1987 style, where he is RUSHDOWN.
    #[test]
    fn a_home_style_is_the_approved_one_with_its_era_style_exceptions() {
        use crate::era::EraFamily;
        use crate::roster::{BonusChallenger, RosterFighter};
        let file: serde_json::Value = serde_json::from_str(CAST_TABLE).unwrap();
        for fighter in RosterFighter::ALL {
            let entry = &file["fighters"][cast_name(fighter)];
            for family in FAMILIES {
                let wanted = entry["exceptions"][format!("{family:?}")].as_str().or(entry["home"].as_str()).unwrap();
                assert_eq!(home_style(fighter, Some(family)).label(), wanted, "{fighter:?} {family:?}");
            }
            assert_eq!(home_style(fighter, None).label(), entry["home"].as_str().unwrap(), "{fighter:?} with no era style");
        }
        let tournament = |f: TournamentFighter| RosterFighter::Tournament(f);
        assert_eq!(home_style(tournament(TournamentFighter::Ken), Some(EraFamily::Sf6)), PlayStyle::Rushdown);
        assert_eq!(home_style(tournament(TournamentFighter::Ryu), Some(EraFamily::Sf6)), PlayStyle::Footsies);
        assert_eq!(home_style(tournament(TournamentFighter::Geki), Some(EraFamily::Sf4)), PlayStyle::Zoning);
        assert_eq!(home_style(tournament(TournamentFighter::Retsu), Some(EraFamily::Sf2)), PlayStyle::Turtle);
        assert_eq!(home_style(tournament(TournamentFighter::Birdie), Some(EraFamily::Sf1987)), PlayStyle::Rushdown);
        for family in FAMILIES.into_iter().filter(|&f| f != EraFamily::Sf1987) {
            assert_eq!(home_style(tournament(TournamentFighter::Birdie), Some(family)), PlayStyle::Grappler, "{family:?}");
        }
        assert_eq!(home_style(RosterFighter::Bonus(BonusChallenger::EvilRyu), Some(EraFamily::Sf5)), PlayStyle::Rushdown);
        assert_eq!(home_style(RosterFighter::Bonus(BonusChallenger::Nash), None), PlayStyle::Zoning);
        assert_eq!(home_style(RosterFighter::Bonus(BonusChallenger::Haggar), None), PlayStyle::Grappler);
    }

    /// PS8 (`#394`): a picked style plays itself for any fighter; HOME
    /// plays its fighter's home style, and no style for a CPU whose fighter
    /// it does not know.
    #[test]
    fn home_plays_its_fighters_home_style_and_a_picked_style_plays_itself() {
        use crate::era::EraFamily;
        use crate::roster::RosterFighter;
        let ken = Some(RosterFighter::Tournament(TournamentFighter::Ken));
        assert_eq!(PlayStyle::Home.played_by(ken, Some(EraFamily::Sf6)), Some(PlayStyle::Rushdown));
        for style in PlayStyle::ALL.into_iter().filter(|&s| s != PlayStyle::Home) {
            assert_eq!(style.played_by(ken, Some(EraFamily::Sf6)), Some(style));
            assert_eq!(style.played_by(None, None), Some(style));
        }
        assert_eq!(PlayStyle::Home.played_by(None, Some(EraFamily::Sf6)), None);
    }

    /// The five other styles watch for the event the spec gives them when
    /// no game plan step names one.
    #[test]
    fn each_style_watches_for_its_own_event_by_default() {
        let focus = |style| StyleNumbers::of(style).default_focus(Focus::Reversal);
        assert_eq!(focus(PlayStyle::Rushdown), Focus::Attack);
        assert_eq!(focus(PlayStyle::Zoning), Focus::Jump);
        assert_eq!(focus(PlayStyle::Footsies), Focus::Whiff);
        assert_eq!(focus(PlayStyle::Turtle), Focus::Jump);
        assert_eq!(focus(PlayStyle::Grappler), Focus::WalkIn);
    }

    /// The weights reach the numbers and the plans they name, so PS5 to
    /// PS7 have only to set them.
    #[test]
    fn a_style_number_above_100_weights_its_knobs_and_plans() {
        let mut rush = StyleNumbers::NEUTRAL;
        rush.aggression = 150;
        rush.pressure = 140;
        rush.range = -10;
        let base = Tuning::of(Level::Hard);
        let t = rush.tune(base);
        assert!(t.approach_far > base.approach_far && t.retreat < base.retreat);
        assert!(t.pressure_plans > base.pressure_plans);
        assert!(t.approach_slack > base.approach_slack && t.retreat_close_gap < base.retreat_close_gap);
        assert_eq!(t.throw, base.throw, "a number left at 100 leaves its knobs");
        let plans = super::super::game::plans(Some(TournamentFighter::Ryu), Some(crate::era::EraFamily::Sf6));
        let pressing = plans.iter().find(|p| p.pressure()).expect("a pressure plan");
        assert_eq!(rush.plan_bonus(pressing), 40 / i32::from(rush.plan_swing));
        let mut zoning = StyleNumbers::NEUTRAL;
        zoning.projectile = 60;
        let shooting = plans.iter().find(|p| p.steps.iter().any(|s| matches!(s.act, Act::Shot))).expect("a projectile plan");
        assert!(zoning.plan_bonus(shooting) < 0);
    }
}
