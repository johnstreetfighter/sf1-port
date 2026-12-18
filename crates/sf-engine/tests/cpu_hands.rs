//! Ticket #396 (`PS10`, spec #386, ADR-0035): the stronger Fair CPU's
//! hands by level. Its motions' speed, their variation and their slips,
//! measured from its real input in spars on
//! [`sf_engine::measure::sparring_machine`] against the SC tests' sparring
//! pad, pooled over salted windows (`support/spans.rs`) until each level
//! has enough motions. Local ROMs and the art pack only; each test skips
//! without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;
#[path = "support/spans.rs"]
mod spans;

use fingerprint::{data, deep, partner_pad, sparring, Spars};
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, EntrySituation, Hands, Level, Slip, Tuning, HANDS, SLOW_STEP_FRAMES};
use sf_engine::roster::TournamentFighter;
use sf_video::callouts::Side;

/// Frames of each spar.
const FRAMES: u32 = 3_000;
/// The most windows a level pools, and the motions that are enough.
const MAX_WINDOWS: u32 = 40;
const ENOUGH: u32 = 400;
/// Frames of a motion's pads read after its plan is made.
const READ: usize = 40;

/// The era styles the spars play: one whose specials go through the move
/// list's Alpha or family recognizers (SF6), one through the 1987 ones.
const STYLES: [(Revision, Loadout); 2] = [(Revision::Sf6, Loadout::Standard), (Revision::Arcade1987, Loadout::Standard)];

/// What the spars of one level showed.
#[derive(Debug, Default)]
struct Measured {
    motions: u32,
    step_frames: u32,
    fastest: u8,
    slowest: u8,
    slips: [u32; 5],
    by_situation: [u32; 3],
    slipped_by_situation: [u32; 3],
    buffered: u32,
    /// Clean, unbuffered motions whose first direction was read from the
    /// pad, and those whose run there lasted the step the CPU drew.
    read: u32,
    read_matches: u32,
    /// The first-direction runs read from the pad, by their length.
    runs: std::collections::BTreeMap<usize, u32>,
    /// Slow steps whose long hold showed in the pad.
    slow_seen: u32,
}

impl Measured {
    fn mean_step(&self) -> f64 {
        f64::from(self.step_frames) / f64::from(self.motions.max(1))
    }

    fn slip_rate(&self) -> f64 {
        100.0 * f64::from(self.slips.iter().sum::<u32>()) / f64::from(self.motions.max(1))
    }
}

fn pad_bits((dirs, buttons): ([bool; 4], [bool; 6])) -> (u16, bool) {
    let d = dirs.iter().enumerate().fold(0u16, |acc, (i, &on)| acc | (u16::from(on) << i));
    (d, buttons.iter().any(|&b| b))
}

/// One spar at `level`, its Fair CPU salted for sample `index`, folded
/// into `into`.
fn spar(level: u8, style: (Revision, Loadout), index: u64, into: &mut Measured) -> Option<()> {
    let spars = Spars::mirror(TournamentFighter::Ryu, style, level, 1);
    let m = sparring(&spars, spars.seed)?;
    let mut m = spans::salted(&m, index);
    // Each motion's step as drawn and its slip, and its pads as given.
    let mut open: Vec<(u8, Option<Slip>, bool, Vec<(u16, bool)>)> = Vec::new();
    for i in 0..FRAMES {
        let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
        let before = m.fair_cpu().map(|cpu| cpu.hands_tally()).unwrap_or_default();
        let (dirs, buttons) = partner_pad(i, &v);
        m.set_p1_direction(dirs & 1 != 0, dirs & 2 != 0, dirs & 4 != 0, dirs & 8 != 0);
        m.set_p1_buttons(std::array::from_fn(|b| buttons & (1 << b) != 0));
        m.step();
        let Some(cpu) = m.fair_cpu() else { continue };
        let after = cpu.hands_tally();
        if after.motions > before.motions {
            assert_eq!(after.motions, before.motions + 1, "one motion a frame");
            open.push((after.last_step, after.last_slip(), after.last_buffered, Vec::new()));
        }
        if let Some(pad) = m.fair_cpu_pad() {
            for (_, _, _, pads) in open.iter_mut().filter(|o| o.3.len() < READ) {
                pads.push(pad_bits(pad));
            }
        }
        if m.match_over() {
            break;
        }
    }
    let tally = m.fair_cpu()?.hands_tally();
    into.motions += tally.motions;
    into.step_frames += tally.step_frames;
    if tally.motions > 0 {
        into.fastest = if into.fastest == 0 { tally.fastest } else { into.fastest.min(tally.fastest) };
        into.slowest = into.slowest.max(tally.slowest);
    }
    for k in 0..5 {
        into.slips[k] += tally.slips[k];
    }
    for k in 0..3 {
        into.by_situation[k] += tally.by_situation[k];
        into.slipped_by_situation[k] += tally.slipped_by_situation[k];
    }
    into.buffered += tally.buffered;
    for (step, slip, buffered, pads) in open {
        // The run of the first stick position the motion gave, before
        // its first button.
        let first = pads.first().map(|p| p.0).filter(|&d| d != 0);
        let run = pads.iter().take_while(|p| Some(p.0) == first && !p.1).count();
        match slip {
            None if !buffered && first.is_some() => {
                into.read += 1;
                into.read_matches += u32::from(run == usize::from(step));
                *into.runs.entry(run).or_insert(0) += 1;
            }
            Some(Slip::SlowStep) => {
                let mut longest = 0;
                let mut at = 0;
                for w in pads.windows(2) {
                    at = if w[0] == w[1] { at + 1 } else { 0 };
                    longest = longest.max(at + 1);
                }
                into.slow_seen += u32::from(longest >= SLOW_STEP_FRAMES);
            }
            _ => {}
        }
    }
    Some(())
}

/// Every level's measurements, pooled over windows until each has
/// [`ENOUGH`] motions.
fn measured() -> Option<[Measured; 4]> {
    data()?;
    Some([1u8, 2, 3, 4].map(|level| {
        let (pooled, windows) = spans::span(
            MAX_WINDOWS,
            Measured::default(),
            |window, pooled| {
                for (s, &style) in STYLES.iter().enumerate() {
                    spar(level, style, spans::index(window, STYLES.len(), s) + 396_000, pooled).expect("the spar runs");
                }
            },
            |pooled| pooled.motions >= ENOUGH,
        );
        eprintln!("level {level}: {windows} windows, {pooled:?}");
        pooled
    }))
}

const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

/// The motions' speed and its variation by level match the table, as the
/// CPU drew them and as its pad gave them; its slips are of the table's
/// kinds, more often at the lower levels; Very Difficult alone half-enters
/// an anti-air while it watches the jump.
#[test]
fn the_stronger_cpus_hands_match_their_level_in_real_spars() {
    let Some(levels) = deep(measured) else { return };
    for (m, level) in levels.iter().zip(LEVELS) {
        let hands = Hands::of(level);
        let (low, high) = hands.step;
        let mean = f64::from(low + high) / 2.0;
        let why = format!("{level:?}: {m:?}");
        assert!(m.motions >= ENOUGH, "{why}");
        // The speed: inside the table's range, its mean near the table's,
        // and spread across it (it varies from one motion to the next).
        assert!(m.fastest >= low && m.slowest <= high, "{why}");
        assert!(high == low || m.slowest > m.fastest, "{why}");
        assert!((m.mean_step() - mean).abs() <= 0.5, "{level:?}: mean step {:.2} against {mean}", m.mean_step());
        // As the pad gave them: the first direction lasts the drawn step.
        assert!(m.read >= ENOUGH / 2, "{why}");
        assert!(m.read_matches * 100 >= m.read * 90, "{level:?}: {} of {} first steps last the drawn step: {:?}", m.read_matches, m.read, m.runs);
        // Slips: at least the neutral share the tuner's clean rate gives
        // (situations and pressure only add to it).
        let neutral = 100 - Tuning::of(level).execution;
        assert!(m.slip_rate() + 3.0 >= f64::from(neutral), "{level:?}: slips {:.1}% against {neutral}%", m.slip_rate());
        // A slow step's long hold shows in the pad, unless something it
        // answers cuts the motion short first.
        assert!(m.slow_seen * 10 >= m.slips[Slip::SlowStep.index()] * 6, "{why}");
        // Half-entered anti-airs at the level that buffers only.
        assert_eq!(m.buffered > 0, hands.buffers_anti_air, "{why}");
        eprintln!(
            "{level:?}: {} motions, step {:.2} ({}..={}), slips {:.1}% {:?}, situations {:?} slipped {:?}, buffered {}",
            m.motions,
            m.mean_step(),
            m.fastest,
            m.slowest,
            m.slip_rate(),
            m.slips,
            m.by_situation,
            m.slipped_by_situation,
            m.buffered
        );
    }
    // Each level up is faster and slips less.
    for pair in levels.windows(2) {
        assert!(pair[0].mean_step() > pair[1].mean_step(), "{:.2} {:.2}", pair[0].mean_step(), pair[1].mean_step());
        assert!(pair[0].slip_rate() > pair[1].slip_rate(), "{:.1} {:.1}", pair[0].slip_rate(), pair[1].slip_rate());
    }
    // Every slip kind the table weights shows up at Easy, where slips are
    // common.
    let easy = &levels[0];
    for kind in Slip::ALL {
        assert!(HANDS[0].1.slip_kinds[kind.index()] == 0 || easy.slips[kind.index()] > 0, "{kind:?} at Easy: {:?}", easy.slips);
    }
    assert!(easy.by_situation[EntrySituation::Neutral.index()] > 0);
}
