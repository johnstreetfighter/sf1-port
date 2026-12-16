//! Spanning: a test's sample fights in windows, each start with random
//! numbers of its own, until the event the test reads is in hand.
//!
//! Each start's Fair CPUs take a salt ([`salt`], through
//! `PowerOnMachine::salt_fair_cpus`) derived from the start's index alone,
//! so clones of one fight are independent samples and every run of a test
//! plays the same fights. [`span`] runs windows until the pooled counts
//! hold enough of the event, or a maximum is reached; the test then asserts
//! its own bar on the pooled counts: a rate stays a rate over the pooled
//! sample, a floor a floor, and a claim about every event holds over every
//! window run (spanning only adds events, it never excuses one).
#![allow(dead_code)]

use sf_engine::run::PowerOnMachine;

/// The salt of sample `index` (counted across windows from 0): never 0,
/// which is play's own stream. The CPU mixes it before use, so neighbouring
/// indexes give unrelated streams.
pub fn salt(index: u64) -> u64 {
    index + 1
}

/// The index of start `start` of window `window`, `per` starts a window.
pub fn index(window: u32, per: usize, start: usize) -> u64 {
    u64::from(window) * per as u64 + start as u64
}

/// `m` with its Fair CPUs salted for sample `index`, Player 2's seated
/// first if it has not yet played.
pub fn salted(m: &PowerOnMachine, index: u64) -> PowerOnMachine {
    let mut m = m.clone();
    m.seat_fair_cpu();
    m.salt_fair_cpus(salt(index));
    m
}

/// Windows 0, 1, ... up to `max`, each folded into `pooled` by `window`,
/// until `enough` holds of the pooled counts after a window. Window 0
/// always runs. Gives the pooled counts and the windows run.
pub fn span<A>(max: u32, mut pooled: A, mut window: impl FnMut(u32, &mut A), enough: impl Fn(&A) -> bool) -> (A, u32) {
    let mut ran = 0;
    while ran < max {
        window(ran, &mut pooled);
        ran += 1;
        if enough(&pooled) {
            break;
        }
    }
    (pooled, ran)
}
