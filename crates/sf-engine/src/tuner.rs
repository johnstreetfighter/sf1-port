//! The Fair CPU tuner (CA6, `#375`; spec `#369`, ADR-0034): an evolution
//! strategy (CMA-ES) moves CA5's knobs ([`crate::fair_cpu::KNOBS`]) and
//! scores each candidate by playing it through the rating ladder
//! ([`crate::ladder`]) at its level's reaction delays.
//!
//! **The search.** CMA-ES (Hansen's covariance matrix adaptation) samples a
//! generation of candidates around a mean, keeps the better half by their
//! fitness, and moves the mean, the step size and the covariance toward
//! them. It needs no gradient and tolerates the noise of match results.
//! Every knob is searched as a number from 0 to 1 across its range
//! ([`KnobSpace`]); a candidate outside the range plays its nearest value
//! inside and is penalised by how far out it was, so the search keeps to
//! the ranges.
//!
//! **The goals** ([`Goal`]; the maintainer, 2026-12-16): the strongest
//! level is tuned as strong as it can be; a weaker level is tuned to a
//! target rating, with a small cost for every move away from its shipped
//! values, so it is made weaker or stronger by the smallest change.
//!
//! **Determinism.** The search draws from its own seeded generator, and
//! each generation's matches take seeds from the run's seed and the
//! generation, so the same seed gives the same search on any number of
//! threads.

use std::collections::BTreeMap;

use crate::fair_cpu::{Knob, Tuning, KNOBS};

/// SplitMix64, as the ladder's seeds.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The search's own seeded generator of normal draws.
#[derive(Clone, Debug)]
struct Normal {
    state: u64,
    spare: Option<f64>,
}

impl Normal {
    fn new(seed: u64) -> Normal {
        Normal { state: mix(seed), spare: None }
    }

    /// Uniform in (0, 1].
    fn uniform(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let bits = mix(self.state) >> 11;
        (bits as f64 + 1.0) / (1u64 << 53) as f64
    }

    /// A standard normal draw (Box–Muller).
    fn next(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        let (u, v) = (self.uniform(), self.uniform());
        let r = (-2.0 * u.ln()).sqrt();
        let a = 2.0 * std::f64::consts::PI * v;
        self.spare = Some(r * a.sin());
        r * a.cos()
    }
}

/// CMA-ES, minimising: [`Self::ask`] a generation, play it, and
/// [`Self::tell`] each candidate's fitness, lower being better.
#[derive(Clone, Debug)]
pub struct Cmaes {
    n: usize,
    lambda: usize,
    weights: Vec<f64>,
    mueff: f64,
    cc: f64,
    cs: f64,
    c1: f64,
    cmu: f64,
    damps: f64,
    chi_n: f64,
    mean: Vec<f64>,
    sigma: f64,
    /// The covariance, its eigenvectors (columns of `b`) and the square
    /// roots of its eigenvalues.
    c: Vec<Vec<f64>>,
    b: Vec<Vec<f64>>,
    d: Vec<f64>,
    pc: Vec<f64>,
    ps: Vec<f64>,
    generation: u64,
    /// The generation `b` and `d` were last taken from `c`.
    eigen_at: u64,
    normal: Normal,
    /// The last generation's steps (`x = mean + sigma * y`), for `tell`.
    asked: Vec<Vec<f64>>,
}

impl Cmaes {
    /// A search from `mean` with step size `sigma`, `lambda` candidates a
    /// generation (`None`: the usual 4 + 3 ln n), from `seed`.
    pub fn new(mean: Vec<f64>, sigma: f64, lambda: Option<usize>, seed: u64) -> Cmaes {
        let n = mean.len();
        assert!(n > 0, "a search needs a dimension");
        let nf = n as f64;
        let lambda = lambda.unwrap_or(4 + (3.0 * nf.ln()).floor() as usize).max(2);
        let mu = lambda / 2;
        let raw: Vec<f64> = (1..=mu).map(|i| (mu as f64 + 0.5).ln() - (i as f64).ln()).collect();
        let sum: f64 = raw.iter().sum();
        let weights: Vec<f64> = raw.iter().map(|w| w / sum).collect();
        let mueff = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();
        let cc = (4.0 + mueff / nf) / (nf + 4.0 + 2.0 * mueff / nf);
        let cs = (mueff + 2.0) / (nf + mueff + 5.0);
        let c1 = 2.0 / ((nf + 1.3).powi(2) + mueff);
        let cmu = (1.0 - c1).min(2.0 * (mueff - 2.0 + 1.0 / mueff) / ((nf + 2.0).powi(2) + mueff));
        let damps = 1.0 + 2.0 * (((mueff - 1.0) / (nf + 1.0)).sqrt() - 1.0).max(0.0) + cs;
        let chi_n = nf.sqrt() * (1.0 - 1.0 / (4.0 * nf) + 1.0 / (21.0 * nf * nf));
        let identity: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
        Cmaes {
            n,
            lambda,
            weights,
            mueff,
            cc,
            cs,
            c1,
            cmu,
            damps,
            chi_n,
            mean,
            sigma,
            c: identity.clone(),
            b: identity,
            d: vec![1.0; n],
            pc: vec![0.0; n],
            ps: vec![0.0; n],
            generation: 0,
            eigen_at: 0,
            normal: Normal::new(seed),
            asked: Vec::new(),
        }
    }

    /// Candidates a generation.
    pub fn lambda(&self) -> usize {
        self.lambda
    }

    /// The distribution's mean: the search's best estimate.
    pub fn mean(&self) -> &[f64] {
        &self.mean
    }

    /// The step size.
    pub fn sigma(&self) -> f64 {
        self.sigma
    }

    /// Generations told so far.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The square roots of the covariance's eigenvalues, largest over
    /// smallest: how stretched the search has become.
    pub fn condition(&self) -> f64 {
        let (lo, hi) = self.d.iter().fold((f64::MAX, 0.0f64), |(lo, hi), &d| (lo.min(d), hi.max(d)));
        hi / lo
    }

    /// The next generation's candidates.
    pub fn ask(&mut self) -> Vec<Vec<f64>> {
        let n = self.n;
        self.asked = (0..self.lambda)
            .map(|_| {
                let z: Vec<f64> = (0..n).map(|_| self.normal.next()).collect();
                let dz: Vec<f64> = (0..n).map(|j| self.d[j] * z[j]).collect();
                (0..n).map(|i| (0..n).map(|j| self.b[i][j] * dz[j]).sum()).collect()
            })
            .collect();
        self.asked.iter().map(|y| (0..n).map(|i| self.mean[i] + self.sigma * y[i]).collect()).collect()
    }

    /// Each candidate of the last [`Self::ask`]'s fitness, in its order;
    /// lower is better.
    pub fn tell(&mut self, fitness: &[f64]) {
        assert_eq!(fitness.len(), self.asked.len(), "a fitness for every candidate asked");
        let n = self.n;
        let mut order: Vec<usize> = (0..fitness.len()).collect();
        // Ties keep the order asked, so the search repeats.
        order.sort_by(|&a, &b| fitness[a].total_cmp(&fitness[b]).then(a.cmp(&b)));
        let mut yw = vec![0.0; n];
        for (w, &k) in self.weights.iter().zip(&order) {
            for i in 0..n {
                yw[i] += w * self.asked[k][i];
            }
        }
        for i in 0..n {
            self.mean[i] += self.sigma * yw[i];
        }
        // C^-1/2 yw = B D^-1 B' yw.
        let bt: Vec<f64> = (0..n).map(|j| (0..n).map(|i| self.b[i][j] * yw[i]).sum::<f64>() / self.d[j]).collect();
        let inv: Vec<f64> = (0..n).map(|i| (0..n).map(|j| self.b[i][j] * bt[j]).sum()).collect();
        let ks = (self.cs * (2.0 - self.cs) * self.mueff).sqrt();
        for i in 0..n {
            self.ps[i] = (1.0 - self.cs) * self.ps[i] + ks * inv[i];
        }
        let ps_norm = self.ps.iter().map(|p| p * p).sum::<f64>().sqrt();
        self.generation += 1;
        let gone = 1.0 - (1.0 - self.cs).powf(2.0 * self.generation as f64);
        let hsig = ps_norm / gone.sqrt() / self.chi_n < 1.4 + 2.0 / (n as f64 + 1.0);
        let kc = (self.cc * (2.0 - self.cc) * self.mueff).sqrt();
        for i in 0..n {
            self.pc[i] = (1.0 - self.cc) * self.pc[i] + if hsig { kc * yw[i] } else { 0.0 };
        }
        let keep = 1.0 - self.c1 - self.cmu + if hsig { 0.0 } else { self.c1 * self.cc * (2.0 - self.cc) };
        for i in 0..n {
            for j in 0..=i {
                let mut rank_mu = 0.0;
                for (w, &k) in self.weights.iter().zip(&order) {
                    rank_mu += w * self.asked[k][i] * self.asked[k][j];
                }
                let v = keep * self.c[i][j] + self.c1 * self.pc[i] * self.pc[j] + self.cmu * rank_mu;
                self.c[i][j] = v;
                self.c[j][i] = v;
            }
        }
        self.sigma *= ((self.cs / self.damps) * (ps_norm / self.chi_n - 1.0)).exp();
        // Take the eigenvectors anew often enough (Hansen's lazy gap).
        let gap = (self.lambda as f64 / ((self.c1 + self.cmu) * n as f64 * 10.0)).max(1.0) as u64;
        if self.generation - self.eigen_at >= gap {
            self.eigen_at = self.generation;
            let (values, vectors) = eigen(&self.c);
            self.d = values.iter().map(|v| v.max(1e-300).sqrt()).collect();
            self.b = vectors;
        }
    }
}

/// A symmetric matrix's eigenvalues and eigenvectors (as columns), by
/// cyclic Jacobi rotations.
fn eigen(m: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m.to_vec();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    for _ in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let diag: f64 = (0..n).map(|i| a[i][i] * a[i][i]).sum();
        if off <= 1e-24 * diag.max(1e-300) {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for row in v.iter_mut() {
                    let (vkp, vkq) = (row[p], row[q]);
                    row[p] = c * vkp - s * vkq;
                    row[q] = s * vkp + c * vkq;
                }
            }
        }
    }
    ((0..n).map(|i| a[i][i]).collect(), v)
}

/// The knobs a search moves, each as a number from 0 (its least) to 1
/// (its most), around a level's shipped values. Knobs whose range is one
/// value are left out.
#[derive(Clone, Debug)]
pub struct KnobSpace {
    knobs: Vec<&'static Knob>,
    base: Tuning,
}

impl KnobSpace {
    /// Every knob with a range to search, starting from `base`.
    pub fn new(base: Tuning) -> KnobSpace {
        KnobSpace { knobs: KNOBS.iter().filter(|k| k.max > k.min).collect(), base }
    }

    /// How many knobs it moves.
    pub fn len(&self) -> usize {
        self.knobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.knobs.is_empty()
    }

    /// The knobs it moves, in order.
    pub fn knobs(&self) -> &[&'static Knob] {
        &self.knobs
    }

    /// `tune`'s knobs as points from 0 to 1.
    pub fn point(&self, tune: &Tuning) -> Vec<f64> {
        self.knobs.iter().map(|k| ((k.get)(tune) - k.min) as f64 / (k.max - k.min) as f64).collect()
    }

    /// The shipped values' point: where a search starts.
    pub fn start(&self) -> Vec<f64> {
        self.point(&self.base)
    }

    /// The tuning a point plays: each knob the whole value nearest it,
    /// inside its range.
    pub fn tuning(&self, x: &[f64]) -> Tuning {
        let mut tune = self.base;
        for (k, &v) in self.knobs.iter().zip(x) {
            let value = k.min as f64 + v.clamp(0.0, 1.0) * (k.max - k.min) as f64;
            (k.set)(&mut tune, (value.round() as i64).clamp(k.min, k.max));
        }
        tune
    }

    /// The knobs `tune` sets differently from the base, by name: what a
    /// ladder version names.
    pub fn changed(&self, tune: &Tuning) -> BTreeMap<String, i64> {
        KNOBS.iter().filter(|k| (k.get)(tune) != (k.get)(&self.base)).map(|k| (k.name.to_string(), (k.get)(tune))).collect()
    }
}

/// How far `x` lies outside the box from 0 to 1, squared.
pub fn outside(x: &[f64]) -> f64 {
    x.iter().map(|&v| (v - v.clamp(0.0, 1.0)).powi(2)).sum()
}

/// The root mean square of how far `x` (clamped to its ranges) has moved
/// from `start`, each knob in parts of its range.
pub fn moved(x: &[f64], start: &[f64]) -> f64 {
    let n = x.len().max(1) as f64;
    (x.iter().zip(start).map(|(&v, &s)| (v.clamp(0.0, 1.0) - s).powi(2)).sum::<f64>() / n).sqrt()
}

/// What a level is tuned for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// As strong as it can be: the highest rating.
    Strongest,
    /// A target rating, in Elo against the same field, with `pull` Elo of
    /// cost for every whole range the knobs move on average (root mean
    /// square) from the shipped values.
    Target { elo: f64, pull: f64 },
}

/// Elo of cost for every whole range, squared, a candidate lies outside
/// its knobs' ranges.
pub const OUTSIDE_COST: f64 = 1000.0;

impl Goal {
    /// A candidate's fitness (lower is better) from its rating `elo`, its
    /// point `x` and the start `start`.
    pub fn fitness(self, elo: f64, x: &[f64], start: &[f64]) -> f64 {
        let aim = match self {
            Goal::Strongest => -elo,
            Goal::Target { elo: target, pull } => (elo - target).abs() + pull * moved(x, start),
        };
        aim + OUTSIDE_COST * outside(x)
    }
}

/// A score from 0 to 1 over `played` matches as Elo against the field
/// (400 points: ten to one), kept finite by counting half a match each
/// way at the ends.
pub fn elo_of(score: f64, played: usize) -> f64 {
    let half = 0.5 / played.max(1) as f64;
    let p = score.clamp(half, 1.0 - half);
    400.0 * (p / (1.0 - p)).log10()
}

/// Generation `generation`'s match seed from the run's seed.
pub fn generation_seed(seed: u64, generation: u64) -> u64 {
    mix(mix(seed) ^ generation.wrapping_mul(0x2545_f491_4f6c_dd1d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fair_cpu::Level;

    fn sphere(x: &[f64]) -> f64 {
        x.iter().map(|v| (v - 0.3).powi(2)).sum()
    }

    fn run(f: impl Fn(&[f64]) -> f64, n: usize, generations: usize, seed: u64) -> Cmaes {
        let mut es = Cmaes::new(vec![0.8; n], 0.3, None, seed);
        for _ in 0..generations {
            let xs = es.ask();
            let fit: Vec<f64> = xs.iter().map(|x| f(x)).collect();
            es.tell(&fit);
        }
        es
    }

    #[test]
    fn it_finds_a_spheres_centre() {
        let es = run(sphere, 10, 300, 1);
        assert!(sphere(es.mean()) < 1e-10, "{}", sphere(es.mean()));
    }

    #[test]
    fn it_learns_a_rotated_stretched_valley() {
        // Rosenbrock: a curved valley a fixed step size cannot follow.
        let rosen = |x: &[f64]| (0..x.len() - 1).map(|i| 100.0 * (x[i + 1] - x[i] * x[i]).powi(2) + (1.0 - x[i]).powi(2)).sum::<f64>();
        let es = run(rosen, 6, 2000, 2);
        assert!(rosen(es.mean()) < 1e-8, "{}", rosen(es.mean()));
        assert!(es.mean().iter().all(|v| (v - 1.0).abs() < 1e-3), "{:?}", es.mean());
    }

    #[test]
    fn a_noisy_fitness_still_brings_the_mean_near() {
        // Each evaluation is off by a normal draw of 0.05, from a start 5.0
        // away: the mean still comes within about the noise (twice it here).
        let noise = std::cell::RefCell::new(Normal::new(9));
        let es = run(|x| sphere(x) + 0.05 * noise.borrow_mut().next(), 20, 400, 3);
        assert!(sphere(es.mean()) < 0.1, "{}", sphere(es.mean()));
    }

    #[test]
    fn the_same_seed_gives_the_same_search() {
        let a = run(sphere, 8, 30, 5);
        let b = run(sphere, 8, 30, 5);
        let c = run(sphere, 8, 30, 6);
        assert_eq!(a.mean(), b.mean());
        assert_ne!(a.mean(), c.mean());
    }

    #[test]
    fn the_eigen_decomposition_rebuilds_its_matrix() {
        let m = vec![vec![4.0, 1.0, 0.5], vec![1.0, 3.0, 0.2], vec![0.5, 0.2, 2.0]];
        let (values, v) = eigen(&m);
        for i in 0..3 {
            for j in 0..3 {
                let back: f64 = (0..3).map(|k| v[i][k] * values[k] * v[j][k]).sum();
                assert!((back - m[i][j]).abs() < 1e-12, "{i},{j}: {back} vs {}", m[i][j]);
            }
        }
    }

    #[test]
    fn the_knob_space_starts_at_the_shipped_values_and_keeps_to_the_ranges() {
        let base = Tuning::of(Level::from_difficulty(4));
        let space = KnobSpace::new(base);
        assert!(space.len() > 100, "{}", space.len());
        assert_eq!(space.tuning(&space.start()), base, "the start plays the shipped values");
        assert!(space.changed(&space.tuning(&space.start())).is_empty());
        let far = space.tuning(&vec![2.0; space.len()]);
        assert!(far.out_of_range().is_empty(), "{:?}", far.out_of_range());
        assert!(space.knobs().iter().all(|k| (k.get)(&far) == k.max), "past the top plays each knob's most");
        assert_eq!(space.changed(&far).len(), space.knobs().iter().filter(|k| (k.get)(&base) != k.max).count());
    }

    #[test]
    fn the_goals_score_strength_and_a_target_with_its_pull() {
        let start = vec![0.5; 4];
        assert!(Goal::Strongest.fitness(100.0, &start, &start) < Goal::Strongest.fitness(50.0, &start, &start));
        let aim = Goal::Target { elo: 100.0, pull: 100.0 };
        assert_eq!(aim.fitness(90.0, &start, &start), 10.0);
        assert_eq!(aim.fitness(110.0, &start, &start), 10.0);
        let moved_x = vec![0.6; 4];
        assert!((aim.fitness(100.0, &moved_x, &start) - 10.0).abs() < 1e-9, "a tenth of every range costs 10");
        let out = vec![1.1, 0.5, 0.5, 0.5];
        assert!(aim.fitness(100.0, &out, &start) > aim.fitness(100.0, &[1.0, 0.5, 0.5, 0.5], &start), "outside the ranges costs more");
    }

    #[test]
    fn elo_follows_the_score() {
        assert_eq!(elo_of(0.5, 100), 0.0);
        assert!((elo_of(10.0 / 11.0, 100) - 400.0).abs() < 1e-9);
        assert!(elo_of(1.0, 100).is_finite() && elo_of(0.0, 100).is_finite());
        assert!(elo_of(0.0, 100) < -700.0);
    }
}
