//! Ticket #391 (`PS5`, spec #386, ADR-0035): RUSHDOWN and GRAPPLER play
//! their intent for any fighter. Over many spars each leaves fingerprints
//! that differ clearly from HOME's and from each other's: both fight
//! closer and press on more after a guarded attack, GRAPPLER throws far
//! more than either, and RUSHDOWN pokes far more than GRAPPLER.
//!
//! Ticket #392 (`PS6`): ZONING and TURTLE do the same, Birdie (who has no
//! projectile) among them: ZONING fights farther off than NONE, RUSHDOWN
//! and GRAPPLER and holds him out with more projectiles and long pokes
//! than any other style; TURTLE guards more and walks in less than any
//! other style. ZONING's anti-airs are taken and TURTLE's punishes land.
//!
//! Ticket #393 (`PS7`): FOOTSIES fights at mid range, between the close
//! styles and the far ones, long-pokes more than NONE, ZONING and TURTLE
//! and punishes his whiffs far more than any other style: checked for Ryu
//! SF6 and Ken SF5 CE, printed for the rest.
//!
//! Ticket #394 (`PS8`): HOME now plays each fighter's home style, so the
//! bars above compare with no style ([`NONE`]), the neutral numbers HOME
//! played when they were set and measured. Where the notes below say HOME,
//! read NONE: the measured numbers are its.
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

/// The fighters ZONING and TURTLE are checked on: [`CASES`] and Birdie in
/// SF6, who zones without a projectile.
const PS6_CASES: [(TournamentFighter, (Revision, Loadout)); 4] =
    [CASES[0], CASES[1], CASES[2], (TournamentFighter::Birdie, (Revision::Sf6, Loadout::Standard))];

/// The level the styles are measured at: Difficult.
const LEVEL: u8 = 3;

/// Spars per fighter and style.
const SPARS: u32 = 120;

/// The fewest pixels closer than NONE each style fights on average.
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

/// The fewest pixels farther off than NONE, RUSHDOWN and GRAPPLER ZONING
/// fights on average.
const FARTHER: f64 = 4.0;
/// ZONING's projectiles and long pokes per minute, at least this many times
/// every other style's.
const ZONES_MORE: f64 = 1.15;
/// TURTLE's share of live frames guarding, at least this many times every
/// other style's, and its share walking in, at most this part of theirs.
const GUARDS_MORE: f64 = 1.5;
const ADVANCES_LESS: f64 = 0.9;
/// The least share of the opponent's jumps ZONING answers (one answer at
/// most a jump, as the harness counts them), and the fewest of its answers
/// over [`SPARS`] that hit him in the air.
const JUMPS_ANSWERED: f64 = 0.2;
const ANTI_AIRS_LANDED: u32 = 3;
/// The fewest of TURTLE's punishes over [`SPARS`] that hit.
const PUNISHES_LANDED: u32 = 2;

/// The spars the replay check plays twice, and the frames of each: enough
/// for a few of each style's own plans, short enough to play twice.
const REPLAY_SPARS: u32 = 3;
const REPLAY_FRAMES: u32 = 2_000;

/// `style`'s fingerprint for `fighter` in `revision`: `spars` mirrors.
fn fingerprint_of(fighter: TournamentFighter, revision: (Revision, Loadout), style: Option<PlayStyle>, spars: u32) -> Option<Fingerprint> {
    fingerprint(&Spars { style, ..Spars::mirror(fighter, revision, LEVEL, spars) })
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
                    let [neutral, rushdown, grappler] =
                        [NONE, Some(PlayStyle::Rushdown), Some(PlayStyle::Grappler)].map(|style| fingerprint_of(fighter, revision, style, SPARS));
                    let who = format!("{fighter:?} {:?}", revision.0);
                    let prints = [neutral?, rushdown?, grappler?];
                    eprintln!("{who} NONE: {}\n{who} RUSHDOWN: {}\n{who} GRAPPLER: {}", prints[0], prints[1], prints[2]);
                    all.push((who, prints));
                }
                Some(all)
            })
        })
        .as_deref()
}

/// A case's name and its fingerprints in each of [`REPORT_STYLES`].
type StylePrints = (String, [Fingerprint; 5]);

/// HOME's, RUSHDOWN's, ZONING's, TURTLE's and GRAPPLER's fingerprints
/// ([`REPORT_STYLES`]) for each of [`PS6_CASES`], over [`SPARS`] spars
/// each, those [`measured`] has taken from it. `None` without the local
/// ROM set and art pack.
fn measured_ps6() -> Option<&'static [StylePrints]> {
    static MEASURED: std::sync::OnceLock<Option<Vec<StylePrints>>> = std::sync::OnceLock::new();
    MEASURED
        .get_or_init(|| {
            let earlier = measured()?;
            deep(move || {
                let mut all = Vec::new();
                for (fighter, revision) in PS6_CASES {
                    let who = format!("{fighter:?} {:?}", revision.0);
                    let known = earlier.iter().find(|(w, _)| *w == who).map(|(_, prints)| prints);
                    let print = |style: Option<PlayStyle>, at: usize| match known {
                        Some(prints) => Some(prints[at]),
                        None => fingerprint_of(fighter, revision, style, SPARS),
                    };
                    let prints = [
                        print(NONE, 0)?,
                        print(Some(PlayStyle::Rushdown), 1)?,
                        fingerprint_of(fighter, revision, Some(PlayStyle::Zoning), SPARS)?,
                        fingerprint_of(fighter, revision, Some(PlayStyle::Turtle), SPARS)?,
                        print(Some(PlayStyle::Grappler), 2)?,
                    ];
                    for (style, found) in REPORT_STYLES.iter().zip(&prints) {
                        eprintln!("{who} {style:?}: {found}");
                    }
                    all.push((who, prints));
                }
                Some(all)
            })
        })
        .as_deref()
}

/// Ticket #391: for each of [`CASES`], over [`SPARS`] spars a style,
/// RUSHDOWN and GRAPPLER fight at least [`CLOSER`] pixels nearer than NONE
/// and press on after a guarded normal at least [`PRESSES_MORE`] points
/// more often; GRAPPLER throws at least [`THROWS_MORE`] times as often as
/// HOME and as RUSHDOWN; RUSHDOWN pokes at least [`POKES_MORE`] times as
/// often as GRAPPLER. The measured numbers are in the design's PS5 notes.
#[test]
fn rushdown_and_grappler_leave_their_own_fingerprints() {
    let Some(measured) = measured() else { return };
    for (who, [neutral, rushdown, grappler]) in measured {
        for (style, found) in [("RUSHDOWN", rushdown), ("GRAPPLER", grappler)] {
            assert!(
                found.average_distance() <= neutral.average_distance() - CLOSER,
                "{who}: {style} fights closer than NONE: {:.1} against {:.1}",
                found.average_distance(),
                neutral.average_distance()
            );
            assert!(
                found.pressure() >= neutral.pressure() + PRESSES_MORE,
                "{who}: {style} presses on more than NONE: {:.1}% against {:.1}%",
                found.pressure(),
                neutral.pressure()
            );
        }
        for (other, found) in [("NONE", neutral), ("RUSHDOWN", rushdown)] {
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

/// PS5 review: RUSHDOWN rests less than NONE, its share of live frames in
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
    for (who, [neutral, rushdown, _]) in measured {
        assert!(
            rushdown.rest() <= neutral.rest() * RESTS_LESS,
            "{who}: RUSHDOWN rests less than NONE: {:.1}% against {:.1}%",
            rushdown.rest(),
            neutral.rest()
        );
        let (traps, meaties) = (rushdown.own_plan("press on"), rushdown.own_plan("meaty"));
        assert!(traps >= FRAME_TRAPS && meaties >= MEATIES, "{who}: RUSHDOWN's frame traps {traps}, meaties {meaties}");
        assert_eq!(neutral.own_plans, [0; STYLE_PLAN_SLOTS], "{who}: NONE takes no style's own plan");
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

/// Ticket #392: for each of [`PS6_CASES`], over [`SPARS`] spars a style,
/// ZONING fights at least [`FARTHER`] pixels farther off than NONE,
/// RUSHDOWN and GRAPPLER, and throws projectiles and long pokes at least
/// [`ZONES_MORE`] times as often as every other style; TURTLE guards at
/// least [`GUARDS_MORE`] times as much as every other style and walks in at
/// most [`ADVANCES_LESS`] as much. HOME takes no style's own plan.
///
/// Measured after the PS6 review (HOME / ZONING / TURTLE): average distance
/// Ryu SF6 106.8 / 112.4 / 121.4, Ken SF5 CE 104.3 / 114.3 / 117.3, Geki
/// USF4 89.5 / 104.7 / 116.8, Birdie SF6 91.8 / 97.8 / 140.4; projectiles
/// and long pokes a minute 11.0 / 13.5 / 6.3, 11.5 / 14.2 / 6.6, 11.5 /
/// 16.1 / 3.1, 8.4 / 10.2 / 3.9; guard % 2.1 / 3.2 / 8.5, 3.1 / 3.8 / 11.4,
/// 6.2 / 8.6 / 17.6, 4.3 / 5.7 / 12.8; walking in % 13.3 / 11.6 / 8.5, 10.9
/// / 10.1 / 5.3, 8.7 / 6.6 / 4.1, 9.3 / 7.9 / 4.3. The rest are in the
/// design's PS6 notes. ZONING need not stand farther off than TURTLE (the
/// maintainer's ruling): what each does tells them apart.
#[test]
fn zoning_and_turtle_leave_their_own_fingerprints() {
    let Some(measured) = measured_ps6() else { return };
    for (who, prints) in measured {
        let [neutral, rushdown, zoning, turtle, grappler] = prints;
        for (other, found) in [("NONE", neutral), ("RUSHDOWN", rushdown), ("GRAPPLER", grappler)] {
            assert!(
                zoning.average_distance() >= found.average_distance() + FARTHER,
                "{who}: ZONING fights farther off than {other}: {:.1} against {:.1}",
                zoning.average_distance(),
                found.average_distance()
            );
        }
        let others = |style: PlayStyle| REPORT_STYLES.iter().zip(prints).filter(move |&(&s, _)| s != Some(style));
        for (other, found) in others(PlayStyle::Zoning) {
            assert!(
                zoning.zoning_per_minute() >= found.zoning_per_minute() * ZONES_MORE,
                "{who}: ZONING holds him out more than {other:?}: {:.2} against {:.2} a minute",
                zoning.zoning_per_minute(),
                found.zoning_per_minute()
            );
        }
        for (other, found) in others(PlayStyle::Turtle) {
            assert!(
                turtle.guarding() >= found.guarding() * GUARDS_MORE,
                "{who}: TURTLE guards more than {other:?}: {:.1}% against {:.1}%",
                turtle.guarding(),
                found.guarding()
            );
            assert!(
                turtle.advance() <= found.advance() * ADVANCES_LESS,
                "{who}: TURTLE walks in less than {other:?}: {:.1}% against {:.1}%",
                turtle.advance(),
                found.advance()
            );
        }
        assert_eq!(neutral.own_plans, [0; STYLE_PLAN_SLOTS], "{who}: NONE takes no style's own plan");
    }
}

/// Ticket #392: the traits are built. ZONING answers at least
/// [`JUMPS_ANSWERED`] of his jumps, at least [`ANTI_AIRS_LANDED`] of its
/// answers hitting him in the air; at least [`PUNISHES_LANDED`] of TURTLE's
/// punishes (an attack begun in reach while his whiffed or guarded attack
/// recovers) hit. Counted as the PS6 review corrected them.
///
/// Measured (ZONING's jumps answered, hit, of his jumps; TURTLE's punishes,
/// hit; HOME's punishes that hit): Ryu SF6 76, 9, 178; 69, 6; 11. Ken SF5
/// CE 36, 4, 144; 4, 3; 13. Geki USF4 136, 41, 357; 112, 5; 15. Birdie SF6
/// 317, 57, 405; 168, 88; 40. Neither is above HOME's for every fighter
/// (see the design's PS6 notes): ZONING's anti-air strength is left to
/// PS13's tuning, and TURTLE's punishes are open.
#[test]
fn zoning_anti_airs_and_turtle_punishes() {
    let Some(measured) = measured_ps6() else { return };
    for (who, [_, _, zoning, turtle, _]) in measured {
        assert!(
            f64::from(zoning.anti_airs) >= f64::from(zoning.foe_jumps) * JUMPS_ANSWERED && zoning.anti_airs_landed >= ANTI_AIRS_LANDED,
            "{who}: ZONING answered {} of {} jumps, {} hitting",
            zoning.anti_airs,
            zoning.foe_jumps,
            zoning.anti_airs_landed
        );
        assert!(turtle.punishes >= PUNISHES_LANDED, "{who}: TURTLE's punishes {} ({} hit)", turtle.punish_tries, turtle.punishes);
    }
}

/// The same spars play the same pads every time in ZONING and TURTLE,
/// their own plans included, for a fighter with a projectile and one
/// without (ADR-0026).
#[test]
fn zoning_and_turtle_play_the_same_every_time() {
    deep(|| {
        let fighters = [CASES[2], PS6_CASES[3]];
        for ((fighter, revision), style) in fighters.into_iter().flat_map(|case| [PlayStyle::Zoning, PlayStyle::Turtle].map(|style| (case, style))) {
            let spars = Spars { frames: REPLAY_FRAMES, ..Spars::mirror(fighter, revision, LEVEL, REPLAY_SPARS) }.in_style(style);
            let Some(first) = fingerprint(&spars) else { return };
            assert_eq!(fingerprint(&spars).unwrap(), first, "{fighter:?} {style:?}");
            assert!(first.own_plans.iter().sum::<u32>() > 0, "{fighter:?} {style:?}: {first}");
        }
    });
}

/// PS7 (`#393`): FOOTSIES replays the same from a seed (ADR-0026), and
/// takes up its own plans.
#[test]
fn footsies_plays_the_same_every_time() {
    deep(|| {
        for (fighter, revision) in PS7_CASES {
            let spars = Spars { frames: REPLAY_FRAMES, ..Spars::mirror(fighter, revision, LEVEL, REPLAY_SPARS) }.in_style(PlayStyle::Footsies);
            let Some(first) = fingerprint(&spars) else { return };
            assert_eq!(fingerprint(&spars).unwrap(), first, "{fighter:?}");
            assert!(first.own_plans.iter().sum::<u32>() > 0, "{fighter:?}: {first}");
        }
    });
}

/// The fighters FOOTSIES is checked on (PS7, `#393`): Ryu SF6 and Ken SF5
/// CE. Geki USF4 and Birdie SF6 are printed by [`style_report`] only; the
/// maintainer shipped PS7 with two and left the third to PS13's tuning.
const PS7_CASES: [(TournamentFighter, (Revision, Loadout)); 2] = [
    (TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard)),
    (TournamentFighter::Ken, (Revision::Sf5Ce, Loadout::Skill1Trigger1)),
];

/// The fewest pixels FOOTSIES fights farther off on average than both
/// close styles (RUSHDOWN and GRAPPLER), and nearer than both far ones
/// (ZONING and TURTLE): mid range. Measured: Ryu SF6 109.5 against
/// ZONING's 112.4, the nearest it comes.
const MID_RANGE: f64 = 2.0;
/// FOOTSIES' long pokes (from the tip of its reach) a minute, at least
/// this many times HOME's, ZONING's and TURTLE's: the styles that do not
/// poke up close. Measured 1.73 (Ryu SF6) and 1.63 (Ken SF5 CE) times the
/// most of them.
const FOOTSIE_LONG_POKES_MORE: f64 = 1.4;
/// FOOTSIES' punishes of a whiffed attack, at least this many times every
/// other style's (measured 2.8 and 6.3 times), and the fewest of them over
/// [`SPARS`] that hit (measured 124 and 129).
const WHIFF_PUNISHES_MORE: f64 = 1.5;
const WHIFF_PUNISHES_LANDED: u32 = 60;

/// Every style's fingerprints for each of [`PS7_CASES`], over [`SPARS`]
/// spars each, with the CPU held from drifting (PS9, `#395`; a test seam):
/// [`REPORT_STYLES`]' beside FOOTSIES'. `None` without the local ROM set
/// and art pack.
fn measured_without_drift() -> Option<&'static [(String, [Fingerprint; 5], Fingerprint)]> {
    static MEASURED: std::sync::OnceLock<Option<Vec<(String, [Fingerprint; 5], Fingerprint)>>> = std::sync::OnceLock::new();
    MEASURED
        .get_or_init(|| {
            deep(|| {
                let mut all = Vec::new();
                for (fighter, revision) in PS7_CASES {
                    let who = format!("{fighter:?} {:?}", revision.0);
                    let held = |style| fingerprint(&Spars { style, ..Spars::mirror(fighter, revision, LEVEL, SPARS) }.drift_held());
                    let mut prints = [Fingerprint::default(); 5];
                    for (print, style) in prints.iter_mut().zip(REPORT_STYLES) {
                        *print = held(style)?;
                        eprintln!("{who} {style:?} without drift: {print}");
                    }
                    let footsies = held(Some(PlayStyle::Footsies))?;
                    eprintln!("{who} Footsies without drift: {footsies}");
                    all.push((who, prints, footsies));
                }
                Some(all)
            })
        })
        .as_deref()
}

/// Ticket #393 (`PS7`): for each of [`PS7_CASES`], over [`SPARS`] spars a
/// style, FOOTSIES fights at mid range, at least [`MID_RANGE`] pixels
/// farther off than RUSHDOWN and GRAPPLER and nearer than ZONING and
/// TURTLE; long-pokes at least [`FOOTSIE_LONG_POKES_MORE`] times as often
/// as HOME, ZONING and TURTLE; and punishes his whiffs at least
/// [`WHIFF_PUNISHES_MORE`] times as often as every other style, at least
/// [`WHIFF_PUNISHES_LANDED`] of them hitting. HOME takes no style's own
/// plan. Every style here is held from drifting (PS9, `#395`, the
/// maintainer 2026-12-19): against the sparring partner FOOTSIES drifts
/// out toward ZONING, off the mid range this measures.
#[test]
fn footsies_leaves_its_own_fingerprints() {
    let Some(measured) = measured_without_drift() else { return };
    for (who, prints, footsies) in measured {
        let [neutral, rushdown, zoning, turtle, grappler] = prints;
        for (other, found) in [("RUSHDOWN", rushdown), ("GRAPPLER", grappler)] {
            assert!(
                footsies.average_distance() >= found.average_distance() + MID_RANGE,
                "{who}: FOOTSIES fights farther off than {other}: {:.1} against {:.1}",
                footsies.average_distance(),
                found.average_distance()
            );
        }
        for (other, found) in [("ZONING", zoning), ("TURTLE", turtle)] {
            assert!(
                footsies.average_distance() <= found.average_distance() - MID_RANGE,
                "{who}: FOOTSIES fights nearer than {other}: {:.1} against {:.1}",
                footsies.average_distance(),
                found.average_distance()
            );
        }
        for (other, found) in [("NONE", neutral), ("ZONING", zoning), ("TURTLE", turtle)] {
            assert!(
                footsies.per_minute(footsies.long_pokes) >= found.per_minute(found.long_pokes) * FOOTSIE_LONG_POKES_MORE,
                "{who}: FOOTSIES long-pokes more than {other}: {:.2} against {:.2} a minute",
                footsies.per_minute(footsies.long_pokes),
                found.per_minute(found.long_pokes)
            );
        }
        for (other, found) in REPORT_STYLES.iter().zip(prints) {
            assert!(
                f64::from(footsies.whiff_punish_tries) >= f64::from(found.whiff_punish_tries) * WHIFF_PUNISHES_MORE,
                "{who}: FOOTSIES punishes whiffs more than {other:?}: {} against {}",
                footsies.whiff_punish_tries,
                found.whiff_punish_tries
            );
        }
        assert!(
            footsies.whiff_punishes >= WHIFF_PUNISHES_LANDED,
            "{who}: FOOTSIES' whiff punishes {} ({} hit)",
            footsies.whiff_punish_tries,
            footsies.whiff_punishes
        );
        assert_eq!(neutral.own_plans, [0; STYLE_PLAN_SLOTS], "{who}: NONE takes no style's own plan");
    }
}

/// The styles the PS5 and PS6 checks measure, and FOOTSIES' is set
/// beside: every style but FOOTSIES. ([`style_report`] prints them all.)
const REPORT_STYLES: [Option<PlayStyle>; 5] = [NONE, Some(PlayStyle::Rushdown), Some(PlayStyle::Zoning), Some(PlayStyle::Turtle), Some(PlayStyle::Grappler)];

/// No style (PS8, `#394`): the stronger play's neutral numbers, which HOME
/// played until PS8 and which the styles' bars were measured against. HOME
/// now plays each fighter's home style, so the bars compare with this.
const NONE: Option<PlayStyle> = None;

/// The fingerprints of every style for each of [`CASES`] and
/// [`REPORTED`], printed: the before-and-after record for a change to
/// either style (`cargo test --profile suite --test style_fingerprints
/// style_report -- --ignored --nocapture`; `STYLE_SPARS` sets the spars).
#[test]
#[ignore]
fn style_report() {
    deep(|| {
        let spars = std::env::var("STYLE_SPARS").ok().and_then(|s| s.parse().ok()).unwrap_or(SPARS);
        for (fighter, revision) in CASES.into_iter().chain(REPORTED) {
            for style in [NONE].into_iter().chain(PlayStyle::ALL.map(Some)) {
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

/// PS7 review (`#393`): the walk step the CPU learns from its own body is
/// its fighter's real one. Over FOOTSIES spars for Ryu SF6 and Ken SF5 CE
/// (pushes, hits and corners among them), the step it holds is never more
/// than the longest frame of its fighter's plain walk in, as the frames
/// show it here (walking forward in two frames running, the fighters' centres
/// 96 pixels apart or more, away from the walls, the camera still), and it
/// comes to that step: Ryu SF6 walks in 1 to 5 pixels a frame, Ken SF5 CE
/// 2 or in lumps of 8 to 10.
#[test]
fn the_learned_walk_step_is_its_fighters_own() {
    use sf_engine::fair_cpu::perceive;
    use sf_video::callouts::Side;
    deep(|| {
        for (fighter, revision) in PS7_CASES {
            let spars = Spars::mirror(fighter, revision, LEVEL, 1).in_style(PlayStyle::Footsies);
            let (mut real, mut learned) = (0i16, 0i16);
            for n in 0..2u64 {
                let Some(mut m) = fingerprint::sparring(&spars, spars.seed + n * 1_000) else { return };
                let mut was: Option<sf_engine::fair_cpu::Percept> = None;
                for i in 0..spars.frames {
                    let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
                    fingerprint::step(&mut m, fingerprint::partner_pad(i, &v));
                    let plain = |p: &sf_engine::fair_cpu::Percept| {
                        p.fighting && p.me.move_id == 2 && (p.foe.x - p.me.x).abs() >= 96 && (155..=359).contains(&p.me.x)
                    };
                    if let Some(w) = was.filter(|w| plain(w) && plain(&v) && w.camera == v.camera) {
                        real = real.max((v.me.x - w.me.x).abs());
                    }
                    was = Some(v);
                    if let Some(cpu) = m.fair_cpu() {
                        learned = learned.max(cpu.walk_step());
                    }
                }
            }
            assert!(real > 0, "{fighter:?} walked in");
            assert_eq!(learned, real, "{fighter:?} {:?}: learned {learned}, its plain walk in {real} a frame", revision.0);
        }
    });
}
