//! Ticket #395 (`PS9`, spec #386, ADR-0035): drift. Within its style the
//! stronger Fair CPU leans toward what is working against this opponent,
//! and back when that stops working; how far scales by level, and every
//! level starts each match in its style.
//!
//! Spars on [`sf_engine::measure::sparring_machine`] (a Local fight, Player
//! 2 the Fair CPU), Player 1's pad a partner from the fingerprint harness
//! (`support/fingerprint.rs`) who beats one approach: [`stuffing_pad`]
//! stuffs going in and never comes in; against [`jumping_pad`], who jumps
//! in on a CPU that holds him out, going in works. A long spar holds both
//! life bars and the clock where the round began (as the round posture
//! tests hold a stage), so its one round runs long enough to show how far
//! the drift goes, with no round posture. Local ROMs and the art pack only;
//! each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{deep, jumping_pad, set_stage, sparring, step, stuffing_pad, Spars, Stage};
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, FairCpu, Level, Percept, PlayStyle, Tuning};
use sf_engine::roster::TournamentFighter;
use sf_video::callouts::Side;

/// What one spar's drift did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Trace {
    /// Each change of its lean: the frame and the lean after it.
    changes: Vec<(u32, i8)>,
    /// Its lean on the first live frame it decided from, and at the end.
    first: Option<i8>,
    last: i8,
    /// The most it leaned toward holding him out (above 0) and toward
    /// going in (below 0).
    most_out: i8,
    most_in: i8,
    /// The styles' own plans it took up, by style, while at full drift.
    full_plans: Vec<PlayStyle>,
    /// Rounds fought, and a hash of every pad its side took.
    rounds: u32,
    digest: u64,
}

/// Ryu in the SF6 era style, mirrored, at `level`, in no style: `spars`
/// spars of [`FRAMES`] frames, from seed 1. No style is the neutral
/// numbers HOME played when these bars were set and measured (PS9,
/// `#395`); since PS8 (`#394`) HOME plays Ryu SF6's home style, FOOTSIES,
/// which a partner stuffing its walk in rarely drives out (DF1, `#443`).
/// Drift moves no style as it moved HOME then (`Drift::over`).
fn spars(level: u8, spars: u32) -> Spars {
    Spars { frames: FRAMES, ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), level, spars) }.unstyled()
}

/// Frames of a long spar.
const FRAMES: u32 = 9_000;

/// The stage a long spar holds: full life, the clock at 99.
const HELD: Stage = Stage { clock: 99, cpu: 48, partner: 48, cpu_rounds: 0, held: true };

/// One spar from `seed`, Player 1's pad `partner`'s (from the frame count
/// and the CPU's view), its round held at [`HELD`] once live if `held`,
/// else played to the match's end.
fn spar(spars: &Spars, seed: u64, held: bool, partner: &dyn Fn(u32, &Percept) -> (u8, u8)) -> Option<Trace> {
    let mut m = sparring(spars, seed)?;
    let mut trace = Trace { digest: 0xcbf2_9ce4_8422_2325, ..Trace::default() };
    let mut lean = 0;
    let mut live = false;
    let mut began = None;
    for i in 0..spars.frames {
        let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
        step(&mut m, partner(i, &v));
        if let Some((dirs, buttons)) = m.fair_cpu_pad() {
            let bits = dirs.iter().chain(buttons.iter()).fold(0u64, |acc, &b| acc << 1 | u64::from(b));
            trace.digest = (trace.digest ^ bits).wrapping_mul(0x100_0000_01b3);
        }
        let Some(cpu) = m.fair_cpu() else { continue };
        let fighting = cpu.last_view().fighting;
        if fighting && !live {
            trace.rounds += 1;
        }
        live = fighting;
        if fighting && held {
            set_stage(&mut m, HELD);
        }
        let Some(cpu) = m.fair_cpu() else { continue };
        if fighting && trace.first.is_none() {
            trace.first = Some(cpu.drift().lean());
        }
        let now = cpu.drift().lean();
        if now != lean {
            trace.changes.push((m.state.frame, now));
            lean = now;
        }
        trace.most_out = trace.most_out.max(now);
        trace.most_in = trace.most_in.min(now);
        let run = cpu.own_plan().map(|at| (at, cpu.game_plan_began()));
        if let Some((at, _)) = run.filter(|&run| Some(run) != began && now.unsigned_abs() >= 100) {
            if let Some((style, _)) = FairCpu::own_plan_name(at) {
                trace.full_plans.push(style);
            }
        }
        began = run;
        if m.match_over() {
            break;
        }
    }
    trace.last = lean;
    Some(trace)
}

/// The traces of `spars`, seeds 1,000 apart as the harness's are.
fn traces(spars: &Spars, held: bool, partner: &dyn Fn(u32, &Percept) -> (u8, u8)) -> Option<Vec<Trace>> {
    (0..spars.spars).map(|n| spar(spars, spars.seed + u64::from(n) * 1_000, held, partner)).collect()
}

fn mean(values: impl Iterator<Item = i8>) -> f64 {
    let values: Vec<f64> = values.map(f64::from).collect();
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

/// The level's tuning, for its drift numbers.
fn tune(level: u8) -> Tuning {
    Tuning::of([Level::Easy, Level::Normal, Level::Hard, Level::VeryHard][usize::from(level - 1)])
}

/// Inertia, in every trace: each step comes at least the level's hold
/// after the one before, so no change of direction comes within it.
fn assert_held(traces: &[Trace], level: u8) {
    let hold = tune(level).drift_hold;
    for trace in traces {
        for pair in trace.changes.windows(2) {
            assert!(pair[1].0 - pair[0].0 >= hold, "L{level}: a step {} frames after the last: {:?}", pair[1].0 - pair[0].0, trace.changes);
        }
    }
}

fn show(name: &str, traces: &[Trace]) {
    for trace in traces {
        eprintln!(
            "{name}: first {:?} last {} out {} in {} rounds {} changes {:?} full plans {:?}",
            trace.first, trace.last, trace.most_out, trace.most_in, trace.rounds, trace.changes, trace.full_plans
        );
    }
}

/// The acceptance spars: against a partner who stuffs going in, HOME Ryu
/// drifts toward holding him out at every level, Easy no farther than its
/// reach, each level up farther, Very Difficult most of the way. Every
/// level starts its match in its style, and no step comes within the hold
/// of the last.
#[test]
fn a_cpu_stuffed_going_in_drifts_out_and_further_at_each_level_up() {
    deep(|| {
        let mut ends = Vec::new();
        for level in 1..=4 {
            let Some(traces) = traces(&spars(level, SPARS), true, &stuffing_pad) else { return };
            show(&format!("L{level} stuffed"), &traces);
            for trace in &traces {
                assert_eq!(trace.first, Some(0), "L{level}: every level starts the match in its style");
                assert!(trace.most_out <= tune(level).drift_reach as i8, "L{level}: within its reach");
            }
            assert_held(&traces, level);
            ends.push(mean(traces.iter().map(|t| t.last)));
            if level == 4 {
                assert!(traces.iter().any(|t| t.most_out >= 75), "Very Difficult goes most of the way");
            }
        }
        eprintln!("mean lean at the end, Easy to Very Difficult: {ends:.1?}");
        assert!(ends[0] > 0.0, "Easy leans away from going in: {ends:.1?}");
        assert!(ends.windows(2).all(|w| w[1] > w[0]), "each level up leans further: {ends:.1?}");
    });
}

/// Against a partner who jumps in on a CPU that holds him out, going in
/// works, and it drifts that way.
#[test]
fn a_cpu_that_wins_going_in_drifts_in() {
    deep(|| {
        let Some(traces) = traces(&spars(4, SPARS), true, &jumping_pad) else { return };
        show("L4 jumped on", &traces);
        for trace in &traces {
            assert_eq!(trace.first, Some(0));
        }
        assert_held(&traces, 4);
        let end = mean(traces.iter().map(|t| t.last));
        assert!(end < 0.0, "it leans toward going in: {end:.1}");
    });
}

/// And back when that stops working: stuffed going in for the first half
/// of a long spar, it drifts out; the partner then jumps in on it, going
/// in works again, and it drifts back in.
#[test]
fn it_drifts_back_when_that_stops_working() {
    deep(|| {
        let half = FRAMES / 2;
        let switch = move |i: u32, v: &Percept| if i < half { stuffing_pad(i, v) } else { jumping_pad(i, v) };
        let Some(traces) = traces(&spars(4, SPARS), true, &switch) else { return };
        show("L4 stuffed, then jumped on", &traces);
        assert_held(&traces, 4);
        let back = traces.iter().filter(|t| {
            let out = t.changes.iter().filter(|c| c.0 < half).map(|c| c.1).max().unwrap_or(0);
            out > 0 && t.last < out
        });
        assert!(back.count() * 2 > traces.len(), "most spars drift out, then back");
    });
}

/// "Very Hard is unbounded, so a stuffed rushdown fighter can become a
/// full zoner": RUSHDOWN Ryu at Very Difficult, stuffed going in, comes to
/// full drift and there takes up ZONING's own plans, never RUSHDOWN's.
#[test]
fn a_stuffed_rushdown_cpu_at_very_difficult_becomes_a_full_zoner() {
    deep(|| {
        let Some(traces) = traces(&spars(4, SPARS).in_style(PlayStyle::Rushdown), true, &stuffing_pad) else { return };
        show("L4 RUSHDOWN stuffed", &traces);
        assert_held(&traces, 4);
        assert!(traces.iter().any(|t| t.most_out == 100), "it comes to full drift");
        let full: Vec<_> = traces.iter().flat_map(|t| t.full_plans.iter().copied()).collect();
        assert!(full.contains(&PlayStyle::Zoning), "a full zoner takes up ZONING's plans: {full:?}");
        assert!(!full.contains(&PlayStyle::Rushdown), "and not RUSHDOWN's: {full:?}");
    });
}

/// Whole matches, unheld: every match starts in its style, and the lean it
/// reaches carries across the rounds (none of a spar's steps undoes itself
/// at a round's start).
#[test]
fn the_drift_carries_across_a_matchs_rounds() {
    deep(|| {
        let Some(traces) = traces(&Spars { frames: 20_000, ..spars(4, SPARS) }, false, &stuffing_pad) else { return };
        show("L4 stuffed, whole matches", &traces);
        for trace in &traces {
            assert_eq!(trace.first, Some(0));
            assert!(trace.rounds >= 2, "{trace:?}");
        }
        assert_held(&traces, 4);
        assert!(traces.iter().any(|t| t.most_out > 0), "it drifted in a whole match");
    });
}

/// Two matches back to back on one machine: the drift the first reached
/// is gone when the second's first round starts, which starts in its
/// style, and it drifts again from there.
#[test]
fn the_next_match_starts_with_no_drift() {
    deep(|| {
        let spars = spars(4, 1);
        let Some(mut m) = sparring(&spars, spars.seed) else { return };
        // (lean at the first match's end, lean on the second's first live
        // frame, the most it leaned in the second).
        let (mut first_end, mut second_start, mut second_most) = (None, None, 0i8);
        let mut ended = false;
        for i in 0..60_000u32 {
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            step(&mut m, stuffing_pad(i, &v));
            let over = m.match_over();
            let Some(cpu) = m.fair_cpu() else { continue };
            let lean = cpu.drift().lean();
            if !ended && over {
                ended = true;
                first_end = Some(lean);
            }
            if ended && !over && cpu.last_view().fighting {
                second_start.get_or_insert(lean);
                second_most = second_most.max(lean);
                if second_most > 0 {
                    break;
                }
            }
        }
        eprintln!("first match ended at {first_end:?}, the second began at {second_start:?} and reached {second_most}");
        assert!(first_end.is_some_and(|l| l > 0), "the first match drifted: {first_end:?}");
        assert_eq!(second_start, Some(0), "the second match starts in its style");
        assert!(second_most > 0, "and drifts again");
    });
}

/// The inward lean stops at the level's reach as well: against a partner
/// who jumps in on it, no level leans in farther than its reach.
#[test]
fn the_inward_lean_stays_within_the_levels_reach() {
    deep(|| {
        for level in 1..=4 {
            let Some(traces) = traces(&spars(level, SPARS), true, &jumping_pad) else { return };
            show(&format!("L{level} jumped on"), &traces);
            for trace in &traces {
                assert!(-i16::from(trace.most_in) <= tune(level).drift_reach as i16, "L{level}: within its reach: {trace:?}");
            }
            assert!(traces.iter().any(|t| t.most_in < 0), "L{level}: it leaned in");
        }
    });
}

/// Drift is deterministic: the same spars, run twice, drift and play the
/// same.
#[test]
fn drift_plays_the_same_every_time() {
    deep(|| {
        let spars = spars(4, 2);
        let Some(once) = traces(&spars, true, &stuffing_pad) else { return };
        assert!(once.iter().any(|t| !t.changes.is_empty()), "it drifted: {once:?}");
        assert_eq!(traces(&spars, true, &stuffing_pad).unwrap(), once);
    });
}

/// With the stronger play's switch off there is no drift.
#[test]
fn the_switch_off_play_never_drifts() {
    deep(|| {
        let spars = Spars { stronger: false, ..spars(4, 2) };
        let Some(off) = traces(&spars, true, &stuffing_pad) else { return };
        for trace in off {
            assert!(trace.changes.is_empty(), "{trace:?}");
        }
    });
}

/// Spars a level of the acceptance check plays.
const SPARS: u32 = 8;
