//! Ticket #391 (`PS5`, spec #386, ADR-0035): RUSHDOWN and GRAPPLER play
//! their intent for any fighter. Over many spars each leaves fingerprints
//! that differ clearly from HOME's and from each other's: both fight
//! closer and press on more after a guarded attack, GRAPPLER throws far
//! more than either, and RUSHDOWN pokes far more than GRAPPLER.
//!
//! Spars on [`sf_engine::measure::sparring_machine`] (a Local fight),
//! counted by the fingerprint harness (`support/fingerprint.rs`), at
//! Difficult, in the first 3,000 frames of each match, where drift has had
//! little to go on and the round posture seldom acts. Local ROMs and the
//! art pack only; each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{deep, fingerprint, Fingerprint, Spars};
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{FairCpu, PlayStyle, STYLE_PLAN_SLOTS};
use sf_engine::roster::TournamentFighter;

/// The fighters the styles are checked on: two without a command throw
/// (Ryu in SF6, Ken in SF5 CE) and one with one (Geki in USF4).
const CASES: [(TournamentFighter, (Revision, Loadout)); 3] = [
    (TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard)),
    (TournamentFighter::Ken, (Revision::Sf5Ce, Loadout::Skill1Trigger1)),
    (TournamentFighter::Geki, (Revision::Usf4, Loadout::Ultra1)),
];

/// Pairs the report prints beside [`CASES`]: two more with a command
/// throw, where GRAPPLER's pressing on after a guarded attack is not
/// clearly above HOME's (see the PS5 notes in the design).
const REPORTED: [(TournamentFighter, (Revision, Loadout)); 2] = [
    (TournamentFighter::Birdie, (Revision::Sf6, Loadout::Standard)),
    (TournamentFighter::Geki, (Revision::Sf6, Loadout::Standard)),
];

/// The level the styles are measured at: Difficult.
const LEVEL: u8 = 3;

/// Spars per fighter and style.
const SPARS: u32 = 120;

/// The fewest pixels closer than HOME each style fights on average.
const CLOSER: f64 = 6.0;
/// The fewest points above HOME's each style's share of guarded normals
/// it pressed on after.
const PRESSES_MORE: f64 = 3.0;
/// GRAPPLER's throws (command throws with them) per minute, at least this
/// many times HOME's and RUSHDOWN's.
const THROWS_MORE: f64 = 1.5;
/// RUSHDOWN's pokes per minute, at least this many times GRAPPLER's.
const POKES_MORE: f64 = 1.2;

/// RUSHDOWN's share of live frames spent resting, at most this part of
/// HOME's.
const RESTS_LESS: f64 = 0.9;
/// The fewest times over [`SPARS`] RUSHDOWN takes up its frame trap after
/// a guarded attack (its own "press on"), and its meaty.
const FRAME_TRAPS: u32 = 8;
const MEATIES: u32 = 150;
/// The fewest times over [`SPARS`] GRAPPLER takes up each half of its
/// wake-up guess, its meaty throw and its meaty short, and the least share
/// of the two together each has.
const WAKE_UP_HALF: u32 = 100;
const WAKE_UP_SHARE: f64 = 0.3;

/// The spars the replay check plays twice, and the frames of each: enough
/// for a few of each style's own plans, short enough to play twice.
const REPLAY_SPARS: u32 = 3;
const REPLAY_FRAMES: u32 = 2_000;

/// `style`'s fingerprint for `fighter` in `revision`: `spars` mirrors.
fn fingerprint_of(fighter: TournamentFighter, revision: (Revision, Loadout), style: PlayStyle, spars: u32) -> Option<Fingerprint> {
    fingerprint(&Spars::mirror(fighter, revision, LEVEL, spars).in_style(style))
}

/// HOME's, RUSHDOWN's and GRAPPLER's fingerprints for each of [`CASES`],
/// over [`SPARS`] spars each: measured once for every test here. `None`
/// without the local ROM set and art pack.
fn measured() -> Option<&'static [(String, [Fingerprint; 3])]> {
    static MEASURED: std::sync::OnceLock<Option<Vec<(String, [Fingerprint; 3])>>> = std::sync::OnceLock::new();
    MEASURED
        .get_or_init(|| {
            deep(|| {
                let mut all = Vec::new();
                for (fighter, revision) in CASES {
                    let [home, rushdown, grappler] =
                        [PlayStyle::Home, PlayStyle::Rushdown, PlayStyle::Grappler].map(|style| fingerprint_of(fighter, revision, style, SPARS));
                    let who = format!("{fighter:?} {:?}", revision.0);
                    let prints = [home?, rushdown?, grappler?];
                    eprintln!("{who} HOME: {}\n{who} RUSHDOWN: {}\n{who} GRAPPLER: {}", prints[0], prints[1], prints[2]);
                    all.push((who, prints));
                }
                Some(all)
            })
        })
        .as_deref()
}

/// Ticket #391: for each of [`CASES`], over [`SPARS`] spars a style,
/// RUSHDOWN and GRAPPLER fight at least [`CLOSER`] pixels nearer than HOME
/// and press on after a guarded normal at least [`PRESSES_MORE`] points
/// more often; GRAPPLER throws at least [`THROWS_MORE`] times as often as
/// HOME and as RUSHDOWN; RUSHDOWN pokes at least [`POKES_MORE`] times as
/// often as GRAPPLER. The measured numbers are in the design's PS5 notes.
#[test]
fn rushdown_and_grappler_leave_their_own_fingerprints() {
    let Some(measured) = measured() else { return };
    for (who, [home, rushdown, grappler]) in measured {
        for (style, found) in [("RUSHDOWN", rushdown), ("GRAPPLER", grappler)] {
            assert!(
                found.average_distance() <= home.average_distance() - CLOSER,
                "{who}: {style} fights closer than HOME: {:.1} against {:.1}",
                found.average_distance(),
                home.average_distance()
            );
            assert!(
                found.pressure() >= home.pressure() + PRESSES_MORE,
                "{who}: {style} presses on more than HOME: {:.1}% against {:.1}%",
                found.pressure(),
                home.pressure()
            );
        }
        for (other, found) in [("HOME", home), ("RUSHDOWN", rushdown)] {
            assert!(
                grappler.grabs_per_minute() >= found.grabs_per_minute() * THROWS_MORE,
                "{who}: GRAPPLER throws more than {other}: {:.2} against {:.2} a minute",
                grappler.grabs_per_minute(),
                found.grabs_per_minute()
            );
        }
        let pokes = |f: &Fingerprint| f.per_minute(f.pokes);
        assert!(
            pokes(rushdown) >= pokes(grappler) * POKES_MORE,
            "{who}: RUSHDOWN pokes more than GRAPPLER: {:.1} against {:.1} a minute",
            pokes(rushdown),
            pokes(grappler)
        );
    }
}

/// PS5 review: RUSHDOWN rests less than HOME, its share of live frames in
/// a rest (free, with nothing begun and no step toward him for half a
/// second) at most [`RESTS_LESS`] of HOME's; and it takes up its frame
/// trap after a guarded attack at least [`FRAME_TRAPS`] times and its
/// meaty at least [`MEATIES`] times over [`SPARS`] spars.
///
/// Measured (rest %, HOME / RUSHDOWN; frame traps; meaties): Ryu SF6
/// 18.6 / 14.4, 71, 754; Ken SF5 CE 19.1 / 15.0, 17, 646; Geki USF4
/// 16.4 / 13.5, 19, 381.
#[test]
fn rushdown_rests_less_and_uses_its_frame_traps_and_meaties() {
    let Some(measured) = measured() else { return };
    for (who, [home, rushdown, _]) in measured {
        assert!(
            rushdown.rest() <= home.rest() * RESTS_LESS,
            "{who}: RUSHDOWN rests less than HOME: {:.1}% against {:.1}%",
            rushdown.rest(),
            home.rest()
        );
        let (traps, meaties) = (rushdown.own_plan("press on"), rushdown.own_plan("meaty"));
        assert!(traps >= FRAME_TRAPS && meaties >= MEATIES, "{who}: RUSHDOWN's frame traps {traps}, meaties {meaties}");
        assert_eq!(home.own_plans, [0; STYLE_PLAN_SLOTS], "{who}: HOME takes no style's own plan");
    }
}

/// PS5 review: GRAPPLER's wake-up is a real guess: over [`SPARS`] spars it
/// takes up its meaty throw and its meaty short each at least
/// [`WAKE_UP_HALF`] times, each at least [`WAKE_UP_SHARE`] of the two.
///
/// Measured (meaty throw, meaty short): Ryu SF6 345, 368; Ken SF5 CE 291,
/// 312; Geki USF4 299, 292.
#[test]
fn grapplers_wake_up_is_a_guess_between_a_throw_and_a_strike() {
    let Some(measured) = measured() else { return };
    for (who, [_, _, grappler]) in measured {
        let (throw, strike) = (grappler.own_plan("meaty throw"), grappler.own_plan("meaty short"));
        let both = f64::from((throw + strike).max(1));
        assert!(
            throw.min(strike) >= WAKE_UP_HALF && f64::from(throw.min(strike)) >= both * WAKE_UP_SHARE,
            "{who}: GRAPPLER's meaty throw {throw}, meaty short {strike}"
        );
    }
}

/// The same spars play the same pads every time in RUSHDOWN and GRAPPLER,
/// their own plans included, so a recording replays them (ADR-0026).
#[test]
fn rushdown_and_grappler_play_the_same_every_time() {
    deep(|| {
        for style in [PlayStyle::Rushdown, PlayStyle::Grappler] {
            let spars = Spars { frames: REPLAY_FRAMES, ..Spars::mirror(TournamentFighter::Geki, (Revision::Usf4, Loadout::Ultra1), LEVEL, REPLAY_SPARS) }.in_style(style);
            let Some(first) = fingerprint(&spars) else { return };
            assert_eq!(fingerprint(&spars).unwrap(), first, "{style:?}");
            assert!(first.throws + first.pokes > 0, "{style:?}: {first}");
        }
    });
}

/// The fingerprints of HOME, RUSHDOWN and GRAPPLER for each of [`CASES`]
/// and [`REPORTED`], printed: the before-and-after record for a change to
/// either style (`cargo test --profile suite --test style_fingerprints
/// style_report -- --ignored --nocapture`; `STYLE_SPARS` sets the spars).
#[test]
#[ignore]
fn style_report() {
    deep(|| {
        let spars = std::env::var("STYLE_SPARS").ok().and_then(|s| s.parse().ok()).unwrap_or(SPARS);
        for (fighter, revision) in CASES.into_iter().chain(REPORTED) {
            for style in [PlayStyle::Home, PlayStyle::Rushdown, PlayStyle::Grappler] {
                let Some(found) = fingerprint_of(fighter, revision, style, spars) else { return };
                let own: Vec<String> = (0..STYLE_PLAN_SLOTS)
                    .filter_map(|at| FairCpu::own_plan_name(at).map(|(_, name)| (name, found.own_plans[at])))
                    .filter(|&(_, n)| n > 0)
                    .map(|(name, n)| format!("{name} {n}"))
                    .collect();
                println!("{fighter:?} {:?} {style:?}: {found}; own plans: {}", revision.0, own.join(", "));
            }
        }
    });
}
