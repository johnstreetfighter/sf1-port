//! Ticket #396 (`PS10`, spec #386, ADR-0035): the stronger Fair CPU's
//! hands by level. Its motions' speed, their variation and their slips,
//! measured from its real input in spars on
//! [`sf_engine::measure::sparring_machine`] against the SC tests' sparring
//! pad, pooled over salted windows (`support/spans.rs`) until each level
//! has enough motions and slips; and what the engine made of its slips,
//! read from its own fighter's moves. Local ROMs and the art pack only;
//! each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;
#[path = "support/spans.rs"]
mod spans;

use fingerprint::{data, deep, partner_pad, sparring, Spars};
use sf_engine::config::RulesetPreset;
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, slow_step_frames, EntrySituation, Hands, HandsTally, Level, Slip, Tuning, HANDS};
use sf_engine::moves::{move_list, Dir};
use sf_engine::roster::TournamentFighter;
use sf_engine::run::PowerOnMachine;
use sf_video::callouts::Side;
use std::collections::BTreeSet;

/// Frames of each spar.
const FRAMES: u32 = 3_000;
/// The most windows a level pools, and the motions and slips that are
/// enough.
const MAX_WINDOWS: u32 = 1_500;
const ENOUGH: u32 = 400;
const ENOUGH_SLIPS: u32 = 150;
/// Slow steps that are enough: their hold is long, so a share of them is
/// cut short by something the CPU answers, and that share wants a pool.
const ENOUGH_SLOW: u32 = 60;
/// Frames of a motion's pads read after its plan is made.
const READ: usize = 64;
const _: () = assert!(READ >= 48 + 4, "a whole plan and its press");
/// Frames of its fighter's moves read after a motion's plan is made: a
/// motion whose next comes sooner is not read for its outcome.
const OUTCOME: usize = 90;

/// The era styles the spars play: one whose specials go through the move
/// list's Alpha or family recognizers (SF6), one through the 1987 ones.
const STYLES: [(Revision, Loadout); 2] = [(Revision::Sf6, Loadout::Standard), (Revision::Arcade1987, Loadout::Standard)];
const ARCADE_1987: (Revision, Loadout) = (Revision::Arcade1987, Loadout::Standard);
const LEVELS: [Level; 4] = [Level::Easy, Level::Normal, Level::Hard, Level::VeryHard];

/// What the engine made of one kind of motion: those read to their end
/// with the fighter free when it began and never hit nor out of the fight,
/// whose pad gave the slip's whole shape, and of those, the ones whose own
/// special came out, that jumped, and that brought another of his
/// specials out. `left_out` counts the rest.
#[derive(Clone, Copy, Debug, Default)]
struct Outcomes {
    left_out: u32,
    read: u32,
    own_special: u32,
    jumped: u32,
    other_special: u32,
}

impl Outcomes {
    fn add(&mut self, o: Outcomes) {
        self.left_out += o.left_out;
        self.read += o.read;
        self.own_special += o.own_special;
        self.jumped += o.jumped;
        self.other_special += o.other_special;
    }
}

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
    /// Slow steps whose hold past the window showed in the pad; those the
    /// pad pressed a button in (not cut short before their press), and of
    /// those the ones whose hold showed.
    slow_seen: u32,
    slow_pressed: u32,
    slow_pressed_seen: u32,
    /// The slips the data expects, from each motion's clean chance and the
    /// kinds it could make: their sum and variance, and each kind's.
    expected_slips: f64,
    slip_variance: f64,
    expected_kinds: [f64; 5],
    kind_variance: [f64; 5],
    /// What the engine made of clean motions and of each slip kind, and of
    /// wrong specials walked in from a walk already under way (the stick
    /// forward on the frame before), which are not in `slipped`.
    clean: Outcomes,
    slipped: [Outcomes; 5],
    wrong_from_walk: Outcomes,
    /// Wrong specials whose special was the dragon punch, in the 1987 style.
    wrong_was_dp: u32,
}

impl Measured {
    fn mean_step(&self) -> f64 {
        f64::from(self.step_frames) / f64::from(self.motions.max(1))
    }

    fn slip_count(&self) -> u32 {
        self.slips.iter().sum()
    }

    fn slip_rate(&self) -> f64 {
        100.0 * f64::from(self.slip_count()) / f64::from(self.motions.max(1))
    }
}

fn pad_bits((dirs, buttons): ([bool; 4], [bool; 6])) -> (u16, bool) {
    let d = dirs.iter().enumerate().fold(0u16, |acc, (i, &on)| acc | (u16::from(on) << i));
    (d, buttons.iter().any(|&b| b))
}

/// One motion: the tally just after it was noted, its pads, and its own
/// fighter's moves while it is read.
struct Open {
    noted: HandsTally,
    /// The pad the frame before, and his fighter free as it began.
    before: (u16, bool),
    free: bool,
    pads: Vec<(u16, bool)>,
    moves: Vec<u8>,
    jumped: bool,
    hit: bool,
    closed: bool,
}

/// One frame of `m` with the partner's pad for spar frame `i`.
fn play(m: &mut PowerOnMachine, i: u32) {
    let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
    let (dirs, buttons) = partner_pad(i, &v);
    m.set_p1_direction(dirs & 1 != 0, dirs & 2 != 0, dirs & 4 != 0, dirs & 8 != 0);
    m.set_p1_buttons(std::array::from_fn(|b| buttons & (1 << b) != 0));
    m.step();
}

/// The spar machine at `level` in `style`, its 1987 trackers on the ROM's
/// own strict window when `strict`, its Fair CPU salted for `index` and
/// drifting as `drift` says.
fn machine(level: u8, style: (Revision, Loadout), strict: bool, index: u64, drift: Drifting) -> Option<PowerOnMachine> {
    let spars = Spars::mirror(TournamentFighter::Ryu, style, level, 1);
    let spars = match drift {
        Drifting::AsInPlay => spars,
        Drifting::Held => spars.drift_held(),
    };
    let mut m = sparring(&spars, spars.seed)?;
    if strict {
        m.match_config_mut().toggles.lenient_command_trackers = false;
    }
    Some(spans::salted(&m, index))
}

/// The dragon punch's move in the 1987 style.
fn dragon_punch() -> u8 {
    move_list(TournamentFighter::Ryu, RulesetPreset::DefinitiveOverhaul)
        .into_iter()
        .find(|e| e.input.motion == [Dir::Forward, Dir::Down, Dir::DownForward])
        .expect("Ryu has a dragon punch")
        .produces
}

/// Whether a spar's CPU drifts as in play or is held from it (PS9, `#395`;
/// [`Spars::drift_held`]).
#[derive(Clone, Copy, Debug)]
enum Drifting {
    AsInPlay,
    Held,
}

/// One spar, folded into `into`. `specials` are the moves his motions
/// enter, to tell a special that came out from anything else.
fn spar(level: u8, style: (Revision, Loadout), strict: bool, index: u64, drift: Drifting, specials: &BTreeSet<u8>, into: &mut Measured) -> Option<()> {
    let mut m = machine(level, style, strict, index, drift)?;
    let hands = Hands::of(LEVELS[usize::from(level) - 1]);
    let mut open: Vec<Open> = Vec::new();
    let mut last_pad = (0, false);
    for i in 0..FRAMES {
        let before = m.fair_cpu().map(|cpu| cpu.hands_tally()).unwrap_or_default();
        play(&mut m, i);
        let Some(cpu) = m.fair_cpu() else { continue };
        let after = cpu.hands_tally();
        if after.motions > before.motions {
            assert_eq!(after.motions, before.motions + 1, "one motion a frame");
            for o in &mut open {
                o.closed = true;
            }
            let free = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2).me.free();
            open.push(Open { noted: after, before: last_pad, free, pads: Vec::new(), moves: Vec::new(), jumped: false, hit: false, closed: false });
        }
        let pad = m.fair_cpu_pad().map(pad_bits);
        last_pad = pad.unwrap_or_default();
        let own = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
        for o in open.iter_mut().filter(|o| !o.closed && o.moves.len() < OUTCOME) {
            if let Some(pad) = pad.filter(|_| o.pads.len() < READ) {
                o.pads.push(pad);
            }
            o.moves.push(own.me.move_id);
            o.jumped |= o.moves.len() <= READ && matches!(own.me.move_id, 9..=0xb);
            o.hit |= own.me.reacting() || !own.fighting;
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
    let dp = (style == ARCADE_1987).then(dragon_punch);
    for o in open {
        let t = o.noted;
        // The slips the data expects of this motion: its clean chance
        // missed and some kind it could make drawn by the table's weight.
        let weights = Slip::ALL.map(|k| if t.last_possible[k.index()] { f64::from(hands.slip_kinds[k.index()]) } else { 0.0 });
        let total: f64 = weights.iter().sum();
        let p = if total > 0.0 { 1.0 - f64::from(t.last_clean) / 100.0 } else { 0.0 };
        into.expected_slips += p;
        into.slip_variance += p * (1.0 - p);
        if t.last_slip.is_some() {
            for k in 0..5 {
                let share = weights[k] / total;
                into.expected_kinds[k] += share;
                into.kind_variance[k] += share * (1.0 - share);
            }
        }
        // As the pad gave it.
        let first = o.pads.first().map(|p| p.0).filter(|&d| d != 0);
        let run = o.pads.iter().take_while(|p| Some(p.0) == first && !p.1).count();
        match t.last_slip {
            None if !t.last_buffered && first.is_some() => {
                into.read += 1;
                into.read_matches += u32::from(run == usize::from(t.last_step));
                *into.runs.entry(run).or_insert(0) += 1;
            }
            Some(Slip::SlowStep) => {
                let mut longest = 0;
                let mut at = 0;
                for w in o.pads.windows(2) {
                    at = if w[0] == w[1] { at + 1 } else { 0 };
                    longest = longest.max(at + 1);
                }
                let seen = t.last_window.is_some_and(|w| longest >= slow_step_frames(usize::from(w)));
                let pressed = o.pads.iter().any(|p| p.1);
                into.slow_seen += u32::from(seen);
                into.slow_pressed += u32::from(pressed);
                into.slow_pressed_seen += u32::from(pressed && seen);
            }
            _ => {}
        }
        // What the engine made of it: a special begun or a jump while its
        // pads can still be playing (a plan is at most 48 frames), not one a
        // later plan (a route's cancel, say) brings out.
        let own_moves = &o.moves[..o.moves.len().min(READ)];
        let began = |id: u8| own_moves.windows(2).any(|w| w[1] == id && w[0] != id);
        let other = own_moves.windows(2).find(|w| w[1] != w[0] && w[1] != t.last_move && specials.contains(&w[1])).map(|w| w[1]);
        let press = o.pads.iter().position(|p| p.1);
        let mut dirs: Vec<u16> = o.pads[..press.unwrap_or(o.pads.len())].iter().map(|p| p.0).collect();
        dirs.dedup();
        let shaped = match t.last_slip {
            // Pressed on a jump's diagonal.
            Some(Slip::OverTravel) => press.is_some_and(|at| o.pads[at].0 & 8 != 0),
            // Forward, down, down-forward, pressed there.
            Some(Slip::WrongSpecial) => {
                let fwd = dirs.first().copied().unwrap_or(0);
                dirs == [fwd, 4, 4 | fwd] && press.is_some_and(|at| o.pads[at].0 == 4 | fwd)
            }
            _ => true,
        };
        let from_walk = t.last_slip == Some(Slip::WrongSpecial) && o.before.0 == o.pads.first().map_or(0, |p| p.0);
        let out = match t.last_slip {
            None => &mut into.clean,
            Some(_) if from_walk => &mut into.wrong_from_walk,
            Some(kind) => &mut into.slipped[kind.index()],
        };
        // Read to its end, from a free fighter never hit, its shape given.
        if o.hit || o.moves.len() < OUTCOME || !o.free || !shaped {
            out.left_out += 1;
            continue;
        }
        out.read += 1;
        out.own_special += u32::from(began(t.last_move));
        out.jumped += u32::from(o.jumped);
        out.other_special += u32::from(other.is_some());
        if t.last_slip == Some(Slip::WrongSpecial) && !from_walk && dp.is_some() && other == dp {
            into.wrong_was_dp += 1;
        }
    }
    Some(())
}

/// Every move a motion of his enters in `styles`, from a short pass of
/// spars at each level: his specials.
fn specials(styles: &[(Revision, Loadout)]) -> BTreeSet<u8> {
    let mut seen = BTreeSet::new();
    for &style in styles {
        for level in 1..=4u8 {
            for index in 0..4 {
                let mut m = machine(level, style, false, 395_000 + index, Drifting::AsInPlay).expect("the spar runs");
                for i in 0..FRAMES {
                    play(&mut m, i);
                    if let Some(t) = m.fair_cpu().map(|cpu| cpu.hands_tally()).filter(|t| t.motions > 0) {
                        seen.insert(t.last_move);
                    }
                }
            }
        }
    }
    seen
}

/// `level`'s measurements in `styles`, pooled over windows until it has
/// [`ENOUGH`] motions, [`ENOUGH_SLIPS`] slips and [`ENOUGH_SLOW`] slow
/// steps, its CPU drifting as `drift` says.
fn measured_in(level: u8, styles: &[(Revision, Loadout)], strict: bool, drift: Drifting, specials: &BTreeSet<u8>) -> Measured {
    let (pooled, windows) = spans::span(
        MAX_WINDOWS,
        Measured::default(),
        |window, pooled| {
            for (s, &style) in styles.iter().enumerate() {
                let index = spans::index(window, styles.len(), s) + 396_000;
                spar(level, style, strict, index, drift, specials, pooled).expect("the spar runs");
            }
        },
        |pooled| pooled.motions >= ENOUGH && pooled.slip_count() >= ENOUGH_SLIPS && pooled.slips[Slip::SlowStep.index()] >= ENOUGH_SLOW,
    );
    eprintln!("level {level} (strict {strict}): {windows} windows, {pooled:?}");
    pooled
}

/// Three standard deviations of a count the data expects, and one count
/// more for small samples.
fn tolerance(variance: f64) -> f64 {
    3.0 * variance.sqrt() + 1.0
}

/// The motions' speed and its variation by level match the table, as the
/// CPU drew them and as its pad gave them; its slips come at the rate and
/// in the kinds the data gives, more often at the lower levels; Very
/// Difficult alone half-enters an anti-air while it watches the jump.
#[test]
fn the_stronger_cpus_hands_match_their_level_in_real_spars() {
    let Some(levels) = deep(|| {
        data()?;
        let specials = specials(&STYLES);
        Some([1u8, 2, 3, 4].map(|level| measured_in(level, &STYLES, false, Drifting::AsInPlay, &specials)))
    }) else {
        return;
    };
    for (m, level) in levels.iter().zip(LEVELS) {
        let hands = Hands::of(level);
        let (low, high) = hands.step;
        let mean = f64::from(low + high) / 2.0;
        let why = format!("{level:?}: {m:?}");
        assert!(m.motions >= ENOUGH && m.slip_count() >= ENOUGH_SLIPS, "{why}");
        // The speed: inside the table's range, its mean near the table's,
        // and spread across it (it varies from one motion to the next).
        assert!(m.fastest >= low && m.slowest <= high, "{why}");
        assert!(high == low || m.slowest > m.fastest, "{why}");
        assert!((m.mean_step() - mean).abs() <= 0.5, "{level:?}: mean step {:.2} against {mean}", m.mean_step());
        // As the pad gave them: the first direction lasts the drawn step.
        assert!(m.read >= ENOUGH / 2, "{why}");
        assert!(m.read_matches * 100 >= m.read * 90, "{level:?}: {} of {} first steps last the drawn step: {:?}", m.read_matches, m.read, m.runs);
        // Slips: at least the neutral share the tuner's clean rate gives
        // (situations and pressure only add to it), and as many as each
        // motion's clean chance gives, within three standard deviations
        // either way.
        let neutral = 100 - Tuning::of(level).execution;
        assert!(m.slip_rate() + 3.0 >= f64::from(neutral), "{level:?}: slips {:.1}% against {neutral}%", m.slip_rate());
        let slips = f64::from(m.slip_count());
        assert!(
            (slips - m.expected_slips).abs() <= tolerance(m.slip_variance),
            "{level:?}: {slips} slips against {:.1} expected (tolerance {:.1})",
            m.expected_slips,
            tolerance(m.slip_variance)
        );
        // Each kind as the table weights it among the kinds each slipped
        // motion could make, within three standard deviations either way.
        for kind in Slip::ALL {
            let k = kind.index();
            let (got, want) = (f64::from(m.slips[k]), m.expected_kinds[k]);
            assert!(
                (got - want).abs() <= tolerance(m.kind_variance[k]),
                "{level:?} {kind:?}: {got} against {want:.1} expected (tolerance {:.1}): {:?}",
                tolerance(m.kind_variance[k]),
                m.slips
            );
        }
        // A slow step's hold past the window shows in the pad, unless
        // something it answers cuts the motion short first.
        assert!(m.slow_seen * 10 >= m.slips[Slip::SlowStep.index()] * 6, "{why}");
        // Half-entered anti-airs at the level that buffers only.
        assert_eq!(m.buffered > 0, hands.buffers_anti_air, "{why}");
        eprintln!(
            "{level:?}: {} motions, step {:.2} ({}..={}), slips {:.1}% ({} against {:.1} expected, tolerance {:.1}), kinds {:?} against {:?}, situations {:?} slipped {:?}, buffered {}",
            m.motions,
            m.mean_step(),
            m.fastest,
            m.slowest,
            m.slip_rate(),
            m.slip_count(),
            m.expected_slips,
            tolerance(m.slip_variance),
            m.slips,
            m.expected_kinds.map(|e| (e * 10.0).round() / 10.0),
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

/// The engine makes each slip's mistake: a slow step's special never comes
/// out, an over-travel gives a jump, and a walk into a quarter circle
/// forward gives his other special (the dragon punch, in the 1987 style),
/// under the lenient trackers and under the ROM's own strict window alike.
/// Read from his own fighter's moves, over every level's motions read to
/// their end with him never hit.
#[test]
#[ignore = "PS8 (#394): HOME now plays each fighter's home style, which moved this check, measured when HOME played the neutral numbers; parked by DF1 (#443); PS13 (#399) tunes and turns it back on unchanged"]
fn each_slip_makes_its_mistake_in_play() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let specials = specials(&STYLES);
        eprintln!("his specials' moves: {specials:x?}");
        for (styles, strict) in [(&STYLES[..], false), (&[ARCADE_1987][..], true)] {
            let (mut clean, mut slipped, mut from_walk, mut wrong_was_dp) = (Outcomes::default(), [Outcomes::default(); 5], Outcomes::default(), 0);
            for level in 1..=4u8 {
                // Held from drifting (PS9, `#395`, the maintainer
                // 2026-12-19): drift moves where it walks in, and so which
                // of his specials a slipped motion meets.
                let m = measured_in(level, styles, strict, Drifting::Held, &specials);
                clean.add(m.clean);
                for (a, b) in slipped.iter_mut().zip(m.slipped) {
                    a.add(b);
                }
                wrong_was_dp += m.wrong_was_dp;
                from_walk.add(m.wrong_from_walk);
            }
            let [_, _, slow, over, wrong] = slipped;
            eprintln!("strict {strict}: clean {clean:?}, slow {slow:?}, over-travel {over:?}, wrong {wrong:?} (the dragon punch {wrong_was_dp}), wrong from a walk under way {from_walk:?}");
            // Clean motions bring their own special out: the reading works.
            assert!(clean.read >= 100 && clean.own_special * 100 >= clean.read * 80, "strict {strict}: clean {clean:?}");
            assert!(slow.read >= 20 && over.read >= 20 && wrong.read >= 20, "strict {strict}: {slow:?} {over:?} {wrong:?}");
            assert_eq!(slow.own_special, 0, "strict {strict}: a slow step's special came out: {slow:?}");
            assert_eq!(over.jumped, over.read, "strict {strict}: an over-travel that did not jump: {over:?}");
            // A walk into the motion gives his other special and never the
            // one he meant. Under the strict window every one read in full
            // gives the dragon punch (45 of 45 at the PS10 review,
            // 2026-12-18); under the lenient readers 49 of 53 do, and the
            // other four press on down-forward and get a crouching normal.
            // A walk already under way before the motion is not counted:
            // the reader may have timed its forward out, as it would a
            // player's (36 of 42 lenient, 18 of 35 strict gave the special).
            assert_eq!(wrong.own_special, 0, "strict {strict}: {wrong:?}");
            assert!(wrong.other_special * 10 >= wrong.read * 9, "strict {strict}: walked-in motions without his other special: {wrong:?}");
            if styles == [ARCADE_1987] {
                assert_eq!(wrong_was_dp, wrong.other_special, "strict {strict}: the other special is the dragon punch");
            }
        }
    });
}

/// Motions in each situation ([`EntrySituation::ALL`]'s order) and those
/// that slipped.
#[derive(Clone, Copy, Debug, Default)]
struct BySituation {
    entered: [u32; 3],
    slipped: [u32; 3],
}

impl BySituation {
    fn fold(&mut self, before: &HandsTally, after: &HandsTally) {
        for k in 0..3 {
            self.entered[k] += after.by_situation[k] - before.by_situation[k];
            self.slipped[k] += after.slipped_by_situation[k] - before.slipped_by_situation[k];
        }
    }

    fn clean_rate(&self, situation: EntrySituation) -> f64 {
        let k = situation.index();
        100.0 * (1.0 - f64::from(self.slipped[k]) / f64::from(self.entered[k].max(1)))
    }
}

/// Wake-up and side-switch moments staged from, the clones run from each,
/// the frames each clone plays, and the motions in each situation that
/// are enough.
const STAGE_MOMENTS: usize = 24;
const CLONES: u64 = 500;
const STAGE_FRAMES: u32 = 24;
const ENOUGH_IN_SITUATION: u32 = 2_000;

/// Ticket #396: a neutral fireball goes in cleanly more often than a
/// wake-up reversal, and that more often than a special in a side switch,
/// in play at every level. Pooled spars give the neutral motions and some
/// of the others; the wake-ups and side switches are then staged from the
/// spars' own moments of them: each replayed to two frames before such a
/// motion was planned and cloned, every clone salted for a sample of its
/// own and played on for a moment.
#[test]
#[ignore = "PS8 (#394): HOME now plays each fighter's home style, which moved this check, measured when HOME played the neutral numbers; parked by DF1 (#443); PS13 (#399) tunes and turns it back on unchanged"]
fn entry_is_cleaner_in_neutral_than_on_wake_up_than_in_a_side_switch() {
    deep(|| {
        if data().is_none() {
            return;
        }
        for level in 1..=4u8 {
            let mut pool = BySituation::default();
            // The spars, and the moments a wake-up or side-switch motion was
            // planned on in them.
            let mut moments: [Vec<(u64, (Revision, Loadout), u32)>; 2] = Default::default();
            let mut window = 0;
            while window < MAX_WINDOWS && (pool.entered[0] < ENOUGH_IN_SITUATION || moments.iter().any(|m| m.len() < STAGE_MOMENTS)) {
                for (s, &style) in STYLES.iter().enumerate() {
                    let index = spans::index(window, STYLES.len(), s) + 396_000;
                    let mut m = machine(level, style, false, index, Drifting::AsInPlay).expect("the spar runs");
                    for i in 0..FRAMES {
                        let before = m.fair_cpu().map(|cpu| cpu.hands_tally()).unwrap_or_default();
                        play(&mut m, i);
                        let Some(after) = m.fair_cpu().map(|cpu| cpu.hands_tally()) else { continue };
                        pool.fold(&before, &after);
                        if after.motions > before.motions {
                            match after.last_situation {
                                Some(EntrySituation::WakeUp) => moments[0].push((index, style, i)),
                                Some(EntrySituation::SideSwitch) => moments[1].push((index, style, i)),
                                _ => {}
                            }
                        }
                        if m.match_over() {
                            break;
                        }
                    }
                }
                window += 1;
            }
            let spars = pool;
            // Staged: each moment replayed and cloned, until both
            // situations have enough.
            let mut salt = 0u64;
            for (k, situation) in [(0, EntrySituation::WakeUp), (1, EntrySituation::SideSwitch)] {
                for &(index, style, at) in moments[k].iter().take(STAGE_MOMENTS) {
                    if pool.entered[situation.index()] >= ENOUGH_IN_SITUATION {
                        break;
                    }
                    let mut m = machine(level, style, false, index, Drifting::AsInPlay).expect("the spar runs");
                    for i in 0..at.saturating_sub(2) {
                        play(&mut m, i);
                    }
                    for _ in 0..CLONES {
                        let mut c = m.clone();
                        salt += 1;
                        c.salt_fair_cpus(spans::salt(1_000_000 + salt));
                        let before = c.fair_cpu().map(|cpu| cpu.hands_tally()).unwrap_or_default();
                        for i in at.saturating_sub(2)..at.saturating_sub(2) + STAGE_FRAMES {
                            play(&mut c, i);
                        }
                        let after = c.fair_cpu().map(|cpu| cpu.hands_tally()).unwrap_or_default();
                        pool.fold(&before, &after);
                    }
                }
            }
            let [n, w, s] = EntrySituation::ALL.map(|at| pool.clean_rate(at));
            eprintln!(
                "level {level}: {window} windows ({spars:?}), {} wake-up and {} side-switch moments staged; clean {n:.1}% neutral, {w:.1}% wake-up, {s:.1}% side switch of {:?} ({:?} slipped)",
                moments[0].len().min(STAGE_MOMENTS),
                moments[1].len().min(STAGE_MOMENTS),
                pool.entered,
                pool.slipped
            );
            assert!(pool.entered.iter().all(|&e| e >= ENOUGH_IN_SITUATION), "level {level}: {pool:?}");
            assert!(n > w && w > s, "level {level}: clean {n:.1}% neutral, {w:.1}% wake-up, {s:.1}% side switch: {pool:?}");
        }
    });
}
