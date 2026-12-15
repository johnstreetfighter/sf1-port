//! Ticket #389 (`PS3`, spec #386, ADR-0035): the play-style layer, HOME
//! only.
//!
//! Spars on [`sf_engine::measure::sparring_machine`], counted by the
//! fingerprint harness (`support/fingerprint.rs`). Local ROMs and the art
//! pack only; each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{deep, fingerprint, Spars};
use sf_engine::era::{Loadout, Revision};
use sf_engine::roster::TournamentFighter;

/// The spars the before-and-after comparison plays: a fighter in each era
/// style the stronger play has plans in, at each level.
const PROBES: [(TournamentFighter, (Revision, Loadout), u8); 8] = [
    (TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 4),
    (TournamentFighter::Birdie, (Revision::St, Loadout::Standard), 3),
    (TournamentFighter::Ken, (Revision::Sf5Ce, Loadout::Skill1Trigger1), 2),
    (TournamentFighter::Sagat, (Revision::Usf4, Loadout::Ultra1), 1),
    (TournamentFighter::Ryu, (Revision::Sf3ThreeS, Loadout::Art1), 4),
    (TournamentFighter::Adon, (Revision::Sfz3, Loadout::AIsm), 3),
    (TournamentFighter::Joe, (Revision::Sf1Plus, Loadout::Standard), 2),
    (TournamentFighter::Lee, (Revision::Arcade1987, Loadout::Standard), 4),
];

#[test]
fn the_fingerprint_harness_reports_its_counts() {
    let Some(print) = deep(|| fingerprint(&Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 3, 2))) else { return };
    eprintln!("Ryu SF6 Hard: {print}");
    assert_eq!(print.spars, 2);
    assert!(print.live_frames > 2_000, "{print}");
    assert!(print.average_distance() > 0.0, "{print}");
    assert!(print.pokes > 0, "{print}");
    assert!(print.guard_frames > 0, "{print}");
    assert!(print.blocked > 0, "{print}");
    assert!(print.jumps + print.throws + print.projectiles > 0, "{print}");
}

/// The fingerprints of [`PROBES`], printed: the before-and-after record
/// for a change to the stronger play (`cargo test --test play_styles
/// fingerprints_report -- --ignored --nocapture`).
#[test]
#[ignore]
fn fingerprints_report() {
    deep(|| {
        for (fighter, revision, level) in PROBES {
            let Some(print) = fingerprint(&Spars::mirror(fighter, revision, level, 3)) else { return };
            println!("{fighter:?} {:?} L{level}: {print}", revision.0);
        }
    });
}
