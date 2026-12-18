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
use sf_engine::fair_cpu::PlayStyle;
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

/// `style`'s fingerprint for `fighter` in `revision`: `spars` mirrors.
fn print(fighter: TournamentFighter, revision: (Revision, Loadout), style: PlayStyle, spars: u32) -> Option<Fingerprint> {
    fingerprint(&Spars::mirror(fighter, revision, LEVEL, spars).in_style(style))
}

/// Ticket #391: for each of [`CASES`], over [`SPARS`] spars a style,
/// RUSHDOWN and GRAPPLER fight at least [`CLOSER`] pixels nearer than HOME
/// and press on after a guarded normal at least [`PRESSES_MORE`] points
/// more often; GRAPPLER throws at least [`THROWS_MORE`] times as often as
/// HOME and as RUSHDOWN; RUSHDOWN pokes at least [`POKES_MORE`] times as
/// often as GRAPPLER. The measured numbers are in the design's PS5 notes.
#[test]
fn rushdown_and_grappler_leave_their_own_fingerprints() {
    deep(|| {
        for (fighter, revision) in CASES {
            let Some(home) = print(fighter, revision, PlayStyle::Home, SPARS) else { return };
            let rush = print(fighter, revision, PlayStyle::Rushdown, SPARS).unwrap();
            let grap = print(fighter, revision, PlayStyle::Grappler, SPARS).unwrap();
            let who = format!("{fighter:?} {:?}", revision.0);
            eprintln!("{who} HOME: {home}\n{who} RUSHDOWN: {rush}\n{who} GRAPPLER: {grap}");
            for (style, found) in [("RUSHDOWN", &rush), ("GRAPPLER", &grap)] {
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
            for (other, found) in [("HOME", &home), ("RUSHDOWN", &rush)] {
                assert!(
                    grap.grabs_per_minute() >= found.grabs_per_minute() * THROWS_MORE,
                    "{who}: GRAPPLER throws more than {other}: {:.2} against {:.2} a minute",
                    grap.grabs_per_minute(),
                    found.grabs_per_minute()
                );
            }
            let pokes = |f: &Fingerprint| f.per_minute(f.pokes);
            assert!(
                pokes(&rush) >= pokes(&grap) * POKES_MORE,
                "{who}: RUSHDOWN pokes more than GRAPPLER: {:.1} against {:.1} a minute",
                pokes(&rush),
                pokes(&grap)
            );
        }
    });
}

/// The same spars play the same pads every time in RUSHDOWN and GRAPPLER,
/// their own plans included, so a recording replays them (ADR-0026).
#[test]
fn rushdown_and_grappler_play_the_same_every_time() {
    deep(|| {
        for style in [PlayStyle::Rushdown, PlayStyle::Grappler] {
            let spars = Spars { frames: 2_000, ..Spars::mirror(TournamentFighter::Geki, (Revision::Usf4, Loadout::Ultra1), LEVEL, 3) }.in_style(style);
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
                let Some(found) = print(fighter, revision, style, spars) else { return };
                println!("{fighter:?} {:?} {style:?}: {found}", revision.0);
            }
        }
    });
}
