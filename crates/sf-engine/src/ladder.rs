//! The rating ladder (CA1, `#370`; spec `#369`, ADR-0034): Fair CPU
//! versions play each other headless through the measuring run
//! ([`crate::measure`]) and are rated, so a change to the CPU counts as
//! stronger only when the numbers say so.
//!
//! **Versions.** A [`Version`] is a level (1 Easy to 4 Very Difficult), its
//! reaction delays where they are not the level's ([`crate::fair_cpu::Delays`]),
//! the stronger or the old play, and the knobs it plays differently from
//! that level's shipped table ([`crate::fair_cpu::Tuning`], CA5). The
//! league is a folder of such versions as JSON files
//! (`tools/ladder/league`); a version freezes numbers, not code.
//!
//! **The standard pairing set** ([`standard_pairings`]; the maintainer,
//! 2026-12-15): in SF1+, all 12 fighters against all 11 others, each
//! ordered pair once, so a fighter is met from either side of the screen.
//! Every pairing is played both ways round: each version plays Player 1 in
//! one match and Player 2 in the other, with the same seed. One **round**
//! of the schedule is that, for every pair of versions: 264 matches a
//! pair. The builder sets the rounds.
//!
//! **Ratings** ([`rate`]): a Bradley–Terry model fitted by maximum
//! likelihood, a match won counting 1, drawn (or not ended in the frame
//! budget) a half. Ratings are on the Elo scale (400 points: ten to one),
//! with the first version fixed at 0, and come with standard errors from
//! the fit's information matrix. A small prior of one drawn match between
//! every two versions keeps a clean sweep finite. **Stronger** ([`verdict`];
//! the maintainer, 2026-12-15): the candidate's rating minus the current
//! version's has a one-sided 95% lower bound above zero (z > 1.645).
//!
//! **Determinism.** Every match's seed comes from the run's seed and the
//! match's place in the schedule, and results are kept in schedule order
//! whatever thread played them, so the same seed gives the same results.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::data_bank::DataBank;
use crate::era::{Loadout, Revision};
use crate::fair_cpu::{Delays, Level, Numbers, PlayStyle, Tuning, STYLE_KNOBS, STYLE_KNOB_COUNT};
use crate::measure::{measure_match_tuned, MeasureSpec};
use crate::roster::TournamentFighter;

/// One Fair CPU version in the league.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub name: String,
    /// 1 Easy to 4 Very Difficult: the delays it reacts at and the
    /// shipped table its knobs start from.
    pub level: u8,
    /// The stronger play (spec `#192`), or the old one.
    #[serde(default = "yes")]
    pub stronger: bool,
    /// Its reaction delays, focused and unfocused, where they are not its
    /// level's ([`crate::fair_cpu::Delays`]).
    #[serde(default)]
    pub delays: Option<[u32; 2]>,
    /// Knobs it plays differently from its level's shipped table, by name.
    #[serde(default)]
    pub knobs: BTreeMap<String, i64>,
    /// The play style it plays (PS12, `#398`), at a level that plays
    /// styles: HOME unless it names one.
    #[serde(default, skip_serializing_if = "is_home")]
    pub style: PlayStyle,
    /// Its style's numbers it plays differently from its fighter's own
    /// for that style, by name ([`crate::fair_cpu::STYLE_KNOBS`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub style_knobs: BTreeMap<String, i64>,
    /// What it is, for the report.
    #[serde(default)]
    pub note: String,
}

fn yes() -> bool {
    true
}

fn is_home(style: &PlayStyle) -> bool {
    *style == PlayStyle::Home
}

impl Version {
    /// The shipped CPU at `level`.
    pub fn shipped(level: u8) -> Version {
        Version {
            name: format!("shipped-{level}"),
            level,
            stronger: true,
            delays: None,
            knobs: BTreeMap::new(),
            style: PlayStyle::Home,
            style_knobs: BTreeMap::new(),
            note: String::new(),
        }
    }

    /// Everything it plays at: its [`Self::tuning`], its delays, and its
    /// style with the style knobs it sets. A style knob with no such name,
    /// or outside its range, is refused.
    pub fn numbers(&self) -> Result<Numbers, String> {
        let tune = self.tuning()?;
        let mut style_knobs = [None; STYLE_KNOB_COUNT];
        for (name, &value) in &self.style_knobs {
            let at = STYLE_KNOBS.iter().position(|k| k.name == name).ok_or_else(|| format!("{}: no style knob named {name}", self.name))?;
            let knob = &STYLE_KNOBS[at];
            if !(knob.min..=knob.max).contains(&value) {
                return Err(format!("{}: {name} = {value} is outside {}..={}", self.name, knob.min, knob.max));
            }
            style_knobs[at] = Some(value);
        }
        let mut delays = Delays::of(Level::from_difficulty(self.level));
        if let Some([reaction, unfocused]) = self.delays {
            if reaction == 0 || unfocused < reaction {
                return Err(format!("{}: delays {reaction}/{unfocused} need 0 < focused <= unfocused", self.name));
            }
            delays = Delays { reaction, unfocused };
        }
        Ok(Numbers { tune, delays, style: self.style, style_knobs })
    }

    /// Its numbers: the level's shipped table with its knobs set. A knob
    /// with no such name, or outside its range, is refused.
    pub fn tuning(&self) -> Result<Tuning, String> {
        if !(1..=4).contains(&self.level) {
            return Err(format!("{}: level {} is not 1 to 4", self.name, self.level));
        }
        let mut tune = Tuning::of(Level::from_difficulty(self.level));
        for (name, &value) in &self.knobs {
            let knob = Tuning::knob(name).ok_or_else(|| format!("{}: no knob named {name}", self.name))?;
            if !(knob.min..=knob.max).contains(&value) {
                return Err(format!("{}: {name} = {value} is outside {}..={}", self.name, knob.min, knob.max));
            }
            (knob.set)(&mut tune, value);
        }
        Ok(tune)
    }
}

/// The standard pairing set: every ordered pair of two different fighters.
pub fn standard_pairings() -> Vec<[TournamentFighter; 2]> {
    let all = TournamentFighter::ALL;
    all.iter().flat_map(|&a| all.iter().filter(move |&&b| b != a).map(move |&b| [a, b])).collect()
}

/// The style every standard match is played in.
pub const STANDARD_STYLE: (Revision, Loadout) = (Revision::Sf1Plus, Loadout::Standard);

/// One match of a schedule: which version plays each side, with which
/// fighter, and its seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Indexes into the run's versions: Player 1's, Player 2's.
    pub versions: [usize; 2],
    pub fighters: [TournamentFighter; 2],
    pub seed: u64,
}

/// SplitMix64: a well-mixed seed from a few numbers.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Every match of `rounds` rounds among `versions` versions over
/// `pairings`, from `seed`: each pair of versions, each pairing, each way
/// round. The two ways round share their seed.
pub fn schedule(versions: usize, pairings: &[[TournamentFighter; 2]], rounds: u32, seed: u64) -> Vec<Slot> {
    let mut out = Vec::new();
    for round in 0..rounds {
        for a in 0..versions {
            for b in a + 1..versions {
                for (p, &fighters) in pairings.iter().enumerate() {
                    let seed = mix(mix(mix(mix(seed) ^ u64::from(round)) ^ (a as u64) << 32 ^ b as u64) ^ p as u64);
                    out.push(Slot { versions: [a, b], fighters, seed });
                    out.push(Slot { versions: [b, a], fighters, seed });
                }
            }
        }
    }
    out
}

/// Every match of `rounds` rounds in which each of `candidates` plays
/// `subject` against `field` playing each of `opponents` (CA6, `#375`):
/// one fighter's numbers are tuned and rated against a fixed field. Each
/// match is played both ways round, the candidate once on each side, and
/// every candidate plays the same seeds, so they differ only by their
/// numbers.
pub fn subject_schedule(subject: TournamentFighter, opponents: &[TournamentFighter], candidates: &[usize], field: usize, rounds: u32, seed: u64) -> Vec<Slot> {
    let mut out = Vec::new();
    for round in 0..rounds {
        for (p, &other) in opponents.iter().enumerate() {
            let seed = mix(mix(mix(seed) ^ u64::from(round)) ^ (p as u64) << 32);
            for &c in candidates {
                out.push(Slot { versions: [c, field], fighters: [subject, other], seed });
                out.push(Slot { versions: [field, c], fighters: [other, subject], seed });
            }
        }
    }
    out
}

/// Each version's score from 0 to 1 and matches played, over `games`.
pub fn scores(versions: usize, games: &[Game]) -> Vec<(f64, usize)> {
    let mut out = vec![(0.0, 0); versions];
    for g in games {
        let [a, b] = g.versions;
        out[a] = (out[a].0 + g.score, out[a].1 + 1);
        out[b] = (out[b].0 + 1.0 - g.score, out[b].1 + 1);
    }
    out.into_iter().map(|(won, played)| (won / played.max(1) as f64, played)).collect()
}

/// One match's result: the versions on each side and Player 1's score (1
/// won, 0.5 drawn or not ended, 0 lost).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Game {
    pub versions: [usize; 2],
    pub score: f64,
}

/// Whether `versions` can all meet: names of their own, and the old play
/// only against versions at its own level (the measuring run refuses an
/// old side between two levels: its Utility AI follows the match's).
pub fn check(versions: &[Version]) -> Result<(), String> {
    for (i, v) in versions.iter().enumerate() {
        v.numbers()?;
        for w in &versions[..i] {
            if w.name == v.name {
                return Err(format!("two versions are named {}", v.name));
            }
            if w.level != v.level && !(w.stronger && v.stronger) {
                return Err(format!("{} and {} are at different levels, and the old play can meet only its own", w.name, v.name));
            }
        }
    }
    Ok(())
}

/// Play every slot of `slots`, `threads` at a time, through the measuring
/// run, and give each match's result in schedule order. `done` is told
/// each match as it ends.
pub fn play(
    program_rom: &[u8],
    data: Arc<DataBank>,
    versions: &[Version],
    slots: &[Slot],
    threads: usize,
    done: &(dyn Fn(usize) + Sync),
) -> Result<Vec<Game>, String> {
    check(versions)?;
    let numbers = versions.iter().map(Version::numbers).collect::<Result<Vec<_>, _>>()?;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<Result<Game, String>>>> = slots.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            // A whole match is deep in the translated program's calls.
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(scope, || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(slot) = slots.get(i) else { break };
                let [p1, p2] = slot.versions;
                let spec = MeasureSpec {
                    fighters: slot.fighters,
                    styles: [STANDARD_STYLE; 2],
                    difficulty: [versions[p1].level, versions[p2].level],
                    seed: slot.seed,
                    stronger: [versions[p1].stronger, versions[p2].stronger],
                };
                let game = measure_match_tuned(program_rom, Some(data.clone()), &spec, [Some(numbers[p1]), Some(numbers[p2])]).map(|report| Game {
                    versions: slot.versions,
                    score: match (report.ended, report.winner) {
                        (true, Some(0)) => 1.0,
                        (true, Some(_)) => 0.0,
                        _ => 0.5,
                    },
                });
                *results[i].lock().unwrap() = Some(game.map_err(|e| format!("{:?} vs {:?}, seed {}: {e}", slot.fighters[0], slot.fighters[1], slot.seed)));
                done(i);
            })
            .expect("a ladder thread starts");
        }
    });
    results.into_iter().map(|r| r.into_inner().unwrap().expect("every slot is played")).collect()
}

/// Elo points in one unit of the Bradley–Terry model's log strength.
const ELO: f64 = 400.0 / std::f64::consts::LN_10;
/// Drawn matches added between every two versions as a prior.
const PRIOR_DRAWS: f64 = 1.0;

/// Ratings from a set of results.
#[derive(Clone, Debug, PartialEq)]
pub struct Ratings {
    /// Each version's rating, the first's 0, in Elo points.
    pub elo: Vec<f64>,
    /// The covariance of the ratings, in Elo points squared.
    pub cov: Vec<Vec<f64>>,
    /// Matches each version played, and its score in them.
    pub played: Vec<u32>,
    pub score: Vec<f64>,
}

impl Ratings {
    /// A version's standard error.
    pub fn se(&self, v: usize) -> f64 {
        self.cov[v][v].sqrt()
    }
}

/// Fit the ratings of `n` versions to `games` (Bradley–Terry, draws a
/// half, the first version fixed at 0).
pub fn rate(n: usize, games: &[Game]) -> Ratings {
    // Wins (a half for a draw) of i over j, and matches between them.
    let mut wins = vec![vec![0.0f64; n]; n];
    let mut meets = vec![vec![0.0f64; n]; n];
    let mut played = vec![0u32; n];
    let mut score = vec![0.0f64; n];
    for g in games {
        let [a, b] = g.versions;
        wins[a][b] += g.score;
        wins[b][a] += 1.0 - g.score;
        meets[a][b] += 1.0;
        meets[b][a] += 1.0;
        played[a] += 1;
        played[b] += 1;
        score[a] += g.score;
        score[b] += 1.0 - g.score;
    }
    for i in 0..n {
        for j in 0..n {
            if i != j {
                wins[i][j] += PRIOR_DRAWS / 2.0;
                meets[i][j] += PRIOR_DRAWS;
            }
        }
    }
    // Newton's method on the log strengths of versions 1.. (0 is fixed).
    let mut theta = vec![0.0f64; n];
    let m = n.saturating_sub(1);
    let mut info = vec![vec![0.0f64; m]; m];
    for _ in 0..100 {
        let mut grad = vec![0.0f64; m];
        info = vec![vec![0.0f64; m]; m];
        for i in 0..n {
            for j in 0..n {
                if i == j || meets[i][j] == 0.0 {
                    continue;
                }
                let p = 1.0 / (1.0 + (theta[j] - theta[i]).exp());
                if i > 0 {
                    grad[i - 1] += wins[i][j] - meets[i][j] * p;
                    let w = meets[i][j] * p * (1.0 - p);
                    info[i - 1][i - 1] += w;
                    if j > 0 {
                        info[i - 1][j - 1] -= w;
                    }
                }
            }
        }
        let step = solve(&info, &grad);
        let mut largest = 0.0f64;
        for (k, s) in step.iter().enumerate() {
            theta[k + 1] += s;
            largest = largest.max(s.abs());
        }
        if largest < 1e-12 {
            break;
        }
    }
    let inverse = invert(&info);
    let mut cov = vec![vec![0.0f64; n]; n];
    for i in 1..n {
        for j in 1..n {
            cov[i][j] = inverse[i - 1][j - 1] * ELO * ELO;
        }
    }
    Ratings { elo: theta.iter().map(|t| t * ELO).collect(), cov, played, score }
}

/// `a x = b` by Gaussian elimination with partial pivoting.
fn solve(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut m: Vec<Vec<f64>> = a.iter().zip(b).map(|(row, &v)| row.iter().copied().chain([v]).collect()).collect();
    for c in 0..n {
        let pivot = (c..n).max_by(|&x, &y| m[x][c].abs().total_cmp(&m[y][c].abs())).unwrap();
        m.swap(c, pivot);
        let d = m[c][c];
        if d.abs() < 1e-300 {
            continue;
        }
        for r in 0..n {
            if r != c {
                let f = m[r][c] / d;
                for k in c..=n {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    (0..n).map(|r| if m[r][r].abs() < 1e-300 { 0.0 } else { m[r][n] / m[r][r] }).collect()
}

fn invert(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let columns: Vec<Vec<f64>> = (0..n).map(|c| solve(a, &(0..n).map(|r| f64::from(u8::from(r == c))).collect::<Vec<_>>())).collect();
    (0..n).map(|r| (0..n).map(|c| columns[c][r]).collect()).collect()
}

/// z for a one-sided 95% bound.
pub const Z_95_ONE_SIDED: f64 = 1.6449;

/// Whether `candidate` rates above `current`: the difference, its standard
/// error, the one-sided 95% lower bound, and whether that bound is above 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub difference: f64,
    pub se: f64,
    pub lower: f64,
    pub stronger: bool,
}

pub fn verdict(ratings: &Ratings, candidate: usize, current: usize) -> Verdict {
    let c = &ratings.cov;
    let difference = ratings.elo[candidate] - ratings.elo[current];
    let var = c[candidate][candidate] + c[current][current] - 2.0 * c[candidate][current];
    let se = var.max(0.0).sqrt();
    let lower = difference - Z_95_ONE_SIDED * se;
    Verdict { difference, se, lower, stronger: lower > 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` games of `a` against `b` (half each way round) in which `a`
    /// scores `share` of the points.
    fn games(a: usize, b: usize, n: usize, share: f64) -> Vec<Game> {
        let wins = (n as f64 * share).round() as usize;
        (0..n).map(|i| {
            let won = i < wins;
            if i % 2 == 0 { Game { versions: [a, b], score: f64::from(u8::from(won)) } } else { Game { versions: [b, a], score: f64::from(u8::from(!won)) } }
        }).collect()
    }

    #[test]
    fn the_standard_set_is_every_fighter_against_every_other_from_both_sides() {
        let set = standard_pairings();
        assert_eq!(set.len(), 12 * 11);
        assert!(set.iter().all(|[a, b]| a != b));
        for f in TournamentFighter::ALL {
            assert_eq!(set.iter().filter(|p| p[0] == f).count(), 11, "{f:?} on Player 1's side");
            assert_eq!(set.iter().filter(|p| p[1] == f).count(), 11, "{f:?} on Player 2's side");
        }
    }

    #[test]
    fn a_schedule_plays_every_pairing_both_ways_round_with_one_seed_and_repeats_exactly() {
        let set = standard_pairings();
        let slots = schedule(3, &set, 2, 7);
        assert_eq!(slots.len(), 2 * 3 * set.len() * 2, "rounds x version pairs x pairings x sides");
        for pair in slots.chunks(2) {
            assert_eq!(pair[0].versions, [pair[1].versions[1], pair[1].versions[0]]);
            assert_eq!((pair[0].fighters, pair[0].seed), (pair[1].fighters, pair[1].seed));
        }
        let mut seeds: Vec<u64> = slots.iter().step_by(2).map(|s| s.seed).collect();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds.len(), slots.len() / 2, "each pairing of each round has a seed of its own");
        assert_eq!(schedule(3, &set, 2, 7), slots, "the same seed, the same schedule");
        assert_ne!(schedule(3, &set, 2, 8)[0].seed, slots[0].seed);
    }

    #[test]
    fn a_subject_schedule_plays_one_fighter_for_every_candidate_on_shared_seeds() {
        use TournamentFighter::*;
        let others: Vec<TournamentFighter> = TournamentFighter::ALL.into_iter().filter(|&f| f != Ryu).collect();
        let slots = subject_schedule(Ryu, &others, &[1, 2, 3], 0, 2, 9);
        assert_eq!(slots.len(), 2 * 11 * 3 * 2, "rounds x opponents x candidates x sides");
        for s in &slots {
            let side = s.versions.iter().position(|&v| v != 0).expect("a candidate");
            assert_eq!(s.fighters[side], Ryu, "the candidate always plays the subject");
            assert_eq!(s.versions[1 - side], 0, "against the field");
        }
        // Every candidate meets each opponent on the same seed, once each side.
        for chunk in slots.chunks(6) {
            assert!(chunk.iter().all(|s| s.seed == chunk[0].seed && s.fighters.contains(&chunk[0].fighters[1])));
            assert_eq!(chunk.iter().filter(|s| s.versions[0] == 0).count(), 3);
        }
        assert_eq!(subject_schedule(Ryu, &others, &[1, 2, 3], 0, 2, 9), slots);
        assert_ne!(subject_schedule(Ryu, &others, &[1, 2, 3], 0, 2, 10)[0].seed, slots[0].seed);
        let scored = scores(3, &[Game { versions: [1, 0], score: 1.0 }, Game { versions: [0, 1], score: 0.5 }, Game { versions: [2, 0], score: 0.0 }]);
        assert_eq!(scored, vec![(0.5, 3), (0.75, 2), (0.0, 1)]);
    }

    #[test]
    fn even_results_rate_even_and_a_three_to_one_edge_rates_near_191_points() {
        let even = rate(2, &games(0, 1, 400, 0.5));
        assert_eq!(even.elo[0], 0.0);
        assert!(even.elo[1].abs() < 1e-6, "{:?}", even.elo);
        let edge = rate(2, &games(1, 0, 4000, 0.75));
        // 400 log10(3) = 190.8; the prior's draw pulls a hair toward 0.
        assert!((edge.elo[1] - 190.8).abs() < 1.0, "{:?}", edge.elo);
        assert!(edge.se(1) > 5.0 && edge.se(1) < 15.0, "se {}", edge.se(1));
        assert_eq!(edge.played, vec![4000, 4000]);
    }

    #[test]
    fn more_matches_narrow_the_interval() {
        let few = rate(2, &games(1, 0, 100, 0.6));
        let many = rate(2, &games(1, 0, 10_000, 0.6));
        assert!(many.se(1) < few.se(1) / 5.0, "{} vs {}", many.se(1), few.se(1));
    }

    #[test]
    fn a_clean_sweep_stays_finite() {
        let sweep = rate(2, &games(1, 0, 200, 1.0));
        assert!(sweep.elo[1].is_finite() && sweep.elo[1] > 400.0, "{:?}", sweep.elo);
    }

    #[test]
    fn three_versions_rate_in_order_through_their_meetings() {
        let mut all = games(1, 0, 2000, 0.64);
        all.extend(games(2, 1, 2000, 0.64));
        all.extend(games(2, 0, 2000, 0.76));
        let r = rate(3, &all);
        assert!(r.elo[0] < r.elo[1] && r.elo[1] < r.elo[2], "{:?}", r.elo);
        assert!(verdict(&r, 2, 1).stronger && verdict(&r, 1, 0).stronger);
        assert!(!verdict(&r, 0, 1).stronger);
    }

    #[test]
    fn stronger_needs_its_one_sided_95_percent_bound_above_zero() {
        // 55% over 400 matches: about +35 points, about 17 of error.
        let close = rate(2, &games(1, 0, 400, 0.55));
        let v = verdict(&close, 1, 0);
        assert!(v.difference > 0.0);
        assert!((v.lower - (v.difference - Z_95_ONE_SIDED * v.se)).abs() < 1e-9);
        assert_eq!(v.stronger, v.lower > 0.0);
        let level = verdict(&rate(2, &games(1, 0, 400, 0.5)), 1, 0);
        assert!(!level.stronger, "an even result is not stronger: {level:?}");
        let clear = verdict(&rate(2, &games(1, 0, 4000, 0.55)), 1, 0);
        assert!(clear.stronger, "{clear:?}");
    }

    #[test]
    fn a_version_plays_its_levels_table_with_its_knobs_and_refuses_bad_ones() {
        let mut v = Version::shipped(4);
        assert_eq!(v.tuning().unwrap(), Tuning::of(Level::VeryHard));
        v.knobs.insert("guard".into(), 99);
        assert_eq!(v.tuning().unwrap().guard, 99);
        v.knobs.insert("guard".into(), 101);
        assert!(v.tuning().unwrap_err().contains("outside"));
        v.knobs.clear();
        v.knobs.insert("no_such".into(), 1);
        assert!(v.tuning().unwrap_err().contains("no knob"));
        assert!(Version::shipped(5).tuning().is_err());
        let json = r#"{"name":"x","level":3,"knobs":{"poke":50}}"#;
        let parsed: Version = serde_json::from_str(json).unwrap();
        assert!(parsed.stronger, "the stronger play unless it says otherwise");
        assert_eq!(parsed.tuning().unwrap().poke, 50);
        assert!(serde_json::from_str::<Version>(r#"{"name":"x","level":3,"colour":1}"#).is_err());
    }

    #[test]
    fn a_league_needs_names_of_its_own_and_the_old_play_only_at_its_level() {
        let old = |level| Version { name: format!("old-{level}"), stronger: false, ..Version::shipped(level) };
        assert!(check(&[Version::shipped(4), Version::shipped(2), old(4)]).is_err(), "old-4 meets shipped-2");
        assert!(check(&[Version::shipped(4), old(4)]).is_ok());
        assert!(check(&[Version::shipped(4), Version::shipped(2)]).is_ok());
        assert!(check(&[Version::shipped(4), Version::shipped(4)]).unwrap_err().contains("named"));
    }

    /// PS12 (`#398`): a version may play a style, and set that style's
    /// numbers by name over its fighter's own; bad ones are refused, and a
    /// version that names neither is written as before.
    #[test]
    fn a_version_plays_its_style_with_its_style_knobs_and_refuses_bad_ones() {
        use crate::fair_cpu::{PlayStyle, STYLE_KNOBS};
        let shipped = Version::shipped(3).numbers().unwrap();
        assert_eq!(shipped.style, PlayStyle::Home);
        assert!(shipped.style_knobs.iter().all(Option::is_none));
        let v: Version = serde_json::from_str(r#"{"name":"flat","level":3,"style":"Rushdown","style_knobs":{"pressure":100,"range":0}}"#).unwrap();
        let n = v.numbers().unwrap();
        assert_eq!(n.style, PlayStyle::Rushdown);
        let at = |name: &str| STYLE_KNOBS.iter().position(|k| k.name == name).unwrap();
        assert_eq!((n.style_knobs[at("pressure")], n.style_knobs[at("range")]), (Some(100), Some(0)));
        assert_eq!(n.style_knobs.iter().flatten().count(), 2, "only the knobs it names");
        assert_eq!(n.tune, Tuning::of(Level::Hard), "the level's table");
        let bad = |json: &str| serde_json::from_str::<Version>(json).unwrap().numbers().unwrap_err();
        assert!(bad(r#"{"name":"x","level":3,"style":"Zoning","style_knobs":{"colour":1}}"#).contains("no style knob"));
        assert!(bad(r#"{"name":"x","level":3,"style":"Zoning","style_knobs":{"pressure":201}}"#).contains("outside"));
        let json = serde_json::to_string(&Version::shipped(3)).unwrap();
        assert!(!json.contains("style"), "a HOME version is written as before: {json}");
    }

    #[test]
    fn a_version_reacts_at_its_levels_delays_unless_it_names_its_own() {
        let shipped = Version::shipped(4).numbers().unwrap();
        assert_eq!(shipped, Numbers::of(Level::VeryHard));
        let v: Version = serde_json::from_str(r#"{"name":"vh-368","level":4,"delays":[15,24]}"#).unwrap();
        let n = v.numbers().unwrap();
        assert_eq!(n.delays, Delays { reaction: 15, unfocused: 24 });
        assert_eq!(n.tune, Tuning::of(Level::VeryHard), "only the delays differ");
        let bad: Version = serde_json::from_str(r#"{"name":"x","level":4,"delays":[20,10]}"#).unwrap();
        assert!(bad.numbers().is_err());
    }
}
