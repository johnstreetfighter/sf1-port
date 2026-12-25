//! Ticket #388 (`PS2`, spec #386, ADR-0035): the round posture. Well ahead
//! late in a round the stronger Fair CPU protects its lead; behind with
//! time running out it goes in; level, it plays as before.
//!
//! Spars on [`sf_engine::measure::sparring_machine`] (a Local fight),
//! counted by the fingerprint harness (`support/fingerprint.rs`): Ryu
//! mirrors in the SF6 era style at Difficult, each spar's first round set
//! up once its fight loop runs ([`Stage`]: the clock, both life bars and
//! the round lamps) and counted from the first frame its Fair CPU decides
//! from a view of it (its reaction delay later) to the round's end, each
//! spar's Fair CPU salted on its own. Local ROMs and the art pack only;
//! each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{data, deep, fingerprint, fingerprint_staged, Fingerprint, Spars, Stage};
use sf_engine::config::MatchConfig;
use sf_engine::era::{Loadout, Revision, StylePick};
use sf_engine::fair_cpu::{perceive, Level, Posture, RoundState, Stance, Tuning};
use sf_engine::front::cabinet::Players;
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::netplay::encode_inputs;
use sf_engine::replay::{MatchReplay, ReplayPlayback};
use sf_engine::roster::{PlayMode, StagePick, TournamentFighter};
use sf_video::callouts::Side;

/// The spars of PS3's before-and-after record (`play_styles.rs`): a
/// fighter in each era style the stronger play has plans in, at each level.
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

/// A big CPU lead late in the round.
const PROTECT: Stage = Stage { clock: 25, cpu: 48, partner: 12, cpu_rounds: 0, held: true };
/// Level life at the same time.
const LEVEL: Stage = Stage { clock: 25, cpu: 30, partner: 30, cpu_rounds: 0, held: true };
/// A big CPU deficit at the same time.
const CHASE: Stage = Stage { clock: 25, cpu: 12, partner: 48, cpu_rounds: 0, held: true };

/// Spars a window plays of each stage.
const PER_WINDOW: u32 = 12;

/// The spars of window `window`: Ryu SF6 mirrors at Difficult in no
/// style, the window's seeds its own. No style is the neutral numbers
/// HOME played when these bars were set and measured; since PS8 (`#394`)
/// HOME plays Ryu SF6's home style, FOOTSIES (DF1, `#443`).
fn window_spars(window: u32, stronger: bool) -> Spars {
    Spars {
        stronger,
        seed: 1 + u64::from(window) * 1_000_000,
        ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 3, PER_WINDOW).unstyled()
    }
}

/// `stage`'s counts over window `window`, each spar salted on its own,
/// its CPU drifting as in play or held from it (`drift` false).
fn staged(window: u32, stage: Stage, drift: bool) -> Fingerprint {
    let spars = Spars { drift, ..window_spars(window, true) };
    fingerprint_staged(&spars, stage, u64::from(window * PER_WINDOW)).expect("the local data")
}

/// The counts of each of `stages`, pooled over windows until each holds
/// `live` live frames, up to `max` windows.
fn pooled<const N: usize>(stages: [Stage; N], live: u32, max: u32) -> [Fingerprint; N] {
    pooled_as(stages, live, max, true)
}

/// [`pooled`], the CPU drifting as in play or held from it.
fn pooled_as<const N: usize>(stages: [Stage; N], live: u32, max: u32, drift: bool) -> [Fingerprint; N] {
    let mut prints = [Fingerprint::default(); N];
    for window in 0..max {
        for (print, stage) in prints.iter_mut().zip(stages) {
            add(print, staged(window, stage, drift));
        }
        if prints.iter().all(|p| p.live_frames >= live) {
            break;
        }
    }
    prints
}

fn add(into: &mut Fingerprint, from: Fingerprint) {
    into.spars += from.spars;
    into.live_frames += from.live_frames;
    into.distance += from.distance;
    into.jumps += from.jumps;
    into.throws += from.throws;
    into.command_throws += from.command_throws;
    into.resting += from.resting;
    into.old_blocked += from.old_blocked;
    into.old_pressed_on += from.old_pressed_on;
    for (into, from) in into.own_plans.iter_mut().zip(from.own_plans) {
        *into += from;
    }
    into.projectiles += from.projectiles;
    into.pokes += from.pokes;
    into.guard_frames += from.guard_frames;
    into.blocked += from.blocked;
    into.pressed_on += from.pressed_on;
    into.advancing += from.advancing;
    into.backing += from.backing;
    into.postured += from.postured;
    into.rounds_won += from.rounds_won;
    into.rounds += from.rounds;
    into.digest ^= from.digest;
}

/// Live frames a comparison pools of each stage, over salted windows (a
/// window of held rounds gives about 29,500).
const POOL_LIVE: u32 = 100_000;
/// The most windows a comparison pools.
const POOL_MAX: u32 = 8;

/// Frames it walks in less those it backs off, per 100 live frames.
fn net_advance(print: &Fingerprint) -> f64 {
    print.advance() - print.back_off()
}

/// Ticket #388: with a big lead late in the round the stronger CPU
/// protects it: against level spars at the same time it guards more,
/// advances less (walks in less, backs off more) and holds off farther.
/// Measured over 4 windows, counted once its delayed view shows the lead:
/// guard 4.5% against 2.7%, net advance 7.5 against 10.1, average distance
/// 101.3 against 88.6.
#[test]
fn a_big_lead_late_in_a_round_guards_more_and_advances_less() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let [protect, level] = pooled([PROTECT, LEVEL], POOL_LIVE, POOL_MAX);
        eprintln!("protect: {protect}\nlevel: {level}");
        assert_eq!(protect.postured, protect.live_frames, "the lead protects throughout");
        assert!(level.postured * 50 < level.live_frames, "level life takes no posture, but for its first frames: {level}");
        assert!(protect.guarding() >= level.guarding() * 1.25, "it guards more: {:.1}% against {:.1}%", protect.guarding(), level.guarding());
        assert!(net_advance(&protect) + 1.0 <= net_advance(&level), "it advances less: {:.1} against {:.1}", net_advance(&protect), net_advance(&level));
        assert!(protect.back_off() > level.back_off(), "it backs off more");
        assert!(protect.average_distance() >= level.average_distance() + 5.0, "it holds off");
    });
}

/// Ticket #388: behind with little time left it goes in: against level
/// spars at the same time it advances more and fights closer. Measured
/// over 4 windows: net advance 11.7 against 10.1, average distance 81.7
/// against 88.6.
#[test]
fn a_deficit_with_little_time_left_advances_more() {
    deep(|| {
        if data().is_none() {
            return;
        }
        // Held from drifting (PS9, `#395`, the maintainer 2026-12-19): the
        // scripted partner beats one approach, and drift moves the CPU off
        // the posture this measures.
        let [chase, level] = pooled_as([CHASE, LEVEL], POOL_LIVE, POOL_MAX, false);
        eprintln!("chase: {chase}\nlevel: {level}");
        assert_eq!(chase.postured, chase.live_frames, "the deficit chases throughout");
        assert!(chase.advance() > level.advance(), "it walks in more: {:.1}% against {:.1}%", chase.advance(), level.advance());
        assert!(net_advance(&chase) > net_advance(&level), "it advances more: {:.1} against {:.1}", net_advance(&chase), net_advance(&level));
        assert!(chase.average_distance() + 3.0 <= level.average_distance(), "it fights closer");
    });
}

/// A smaller lead, a little later: a posture part of the way.
const MATCH_POINT_LEAD: Stage = Stage { clock: 20, cpu: 48, partner: 36, cpu_rounds: 0, held: true };

/// Ticket #388: the round count shifts the posture. On a round that can
/// decide the match (the CPU has a round won, its lamp lit), the same
/// lead at the same time is protected harder: it holds off farther and
/// advances less than on a first round. Measured over 4 windows: average
/// distance 102.4 against 93.8, net advance 7.6 against 10.0.
#[test]
fn match_point_protects_the_same_lead_harder() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let decider = Stage { cpu_rounds: 1, ..MATCH_POINT_LEAD };
        let [first, deciding] = pooled([MATCH_POINT_LEAD, decider], POOL_LIVE, POOL_MAX);
        eprintln!("first round: {first}\ndeciding: {deciding}");
        let t = Tuning::of(Level::Hard);
        let read = |decides| Posture::read(RoundState { own: MATCH_POINT_LEAD.cpu, foe: MATCH_POINT_LEAD.partner, clock: Some(20), decides }, &t);
        assert_eq!(read(false).stance, Stance::Protect);
        assert!(read(true).strength > read(false).strength, "{:?} {:?}", read(false), read(true));
        assert!(deciding.average_distance() > first.average_distance(), "it holds off farther");
        assert!(net_advance(&deciding) < net_advance(&first), "it advances less: {:.1} against {:.1}", net_advance(&deciding), net_advance(&first));
    });
}

/// A smaller deficit, a little later: a chase part of the way.
const MATCH_POINT_DEFICIT: Stage = Stage { clock: 20, cpu: 36, partner: 48, cpu_rounds: 0, held: true };

/// Ticket #388: on match point the same deficit at the same time is chased
/// harder (the maintainer's ruling, 2026-12-16): it fights closer and
/// advances more than on a first round. Its strength is 48 on a first
/// round and 72 on match point. Measured over 8 windows: average distance
/// 82.2 against 83.5, net advance 12.3 against 11.2; over 16, 80.9 against
/// 83.2 and 12.3 against 11.6. Off since PS10 (`#396`, the maintainer
/// 2026-12-18): on the stronger play's new hands the pooled spars measure
/// average distance 81.4 on match point against 80.1 in the first round
/// (before PS10, 82.0 against 83.4; see `#399`), so the gate waits for PS13's
/// tuning, which turns it back on unchanged.
#[test]
#[ignore = "PS10 (#396): the stronger CPU's new hands moved this gate (match point 81.4 px against 80.1 in the first round); PS13 (#399) tunes and turns it back on unchanged"]
fn match_point_chases_the_same_deficit_harder() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let decider = Stage { cpu_rounds: 1, ..MATCH_POINT_DEFICIT };
        // The gap is narrower than protecting's, so it pools all its windows.
        let [first, deciding] = pooled([MATCH_POINT_DEFICIT, decider], 2 * POOL_LIVE, POOL_MAX);
        eprintln!("first round: {first}
deciding: {deciding}");
        let t = Tuning::of(Level::Hard);
        let read = |decides| {
            Posture::read(RoundState { own: MATCH_POINT_DEFICIT.cpu, foe: MATCH_POINT_DEFICIT.partner, clock: Some(20), decides }, &t)
        };
        assert_eq!(read(false).stance, Stance::Chase);
        assert!(read(false).strength < read(true).strength && read(true).strength < 100, "{:?} {:?}", read(false), read(true));
        assert!(deciding.average_distance() < first.average_distance(), "it fights closer");
        assert!(net_advance(&deciding) > net_advance(&first), "it advances more: {:.1} against {:.1}", net_advance(&deciding), net_advance(&first));
    });
}

/// Ticket #388: a round where no posture holds plays as if there were no
/// posture. The stronger play's spars of [`PROBES`], two each of 2,000
/// frames (the clock never runs below 67 in them), take the very pads the
/// same tree takes with the posture never taken ([`NEUTRAL_DIGESTS`]), and
/// no posture held on any frame of them.
#[test]
fn a_neutral_round_plays_as_before() {
    deep(|| {
        let mut digests = Vec::new();
        for (fighter, revision, level) in PROBES {
            // Held from drifting (PS9, `#395`, the maintainer 2026-12-19):
            // the digests pin the play from before the drift came in.
            let spars = Spars { frames: 2_000, ..Spars::mirror(fighter, revision, level, 2) }.drift_held();
            let Some(print) = fingerprint(&spars) else { return };
            assert_eq!(print.postured, 0, "{fighter:?} {revision:?} L{level}: {print}");
            digests.push(print.digest);
        }
        assert_eq!(digests, NEUTRAL_DIGESTS, "{digests:#018x?}");
    });
}

/// The stronger play's digests of [`PROBES`] with the posture never
/// taken: they pin the PS10 tree (`#396`), whose new hands change the
/// stronger play's pads. First pinned at 3f918af, before the posture came
/// in, the digests then matched the tree from before the posture. Since
/// PS10 there is no tree without the posture to take them from, so each
/// re-pin is checked this way: the tree with `Context::posture` forced to
/// return [`Posture::NEITHER`] gives these same eight digests as the tree as
/// it is (re-pinned and checked at PS10's review fixes, 2026-12-18, when
/// the slow step and the walked-in wrong special came to fit the motion
/// window; last re-pinned and checked at PS8, `#394`, 2026-12-19, when HOME
/// came to play each fighter's home style).
const NEUTRAL_DIGESTS: [u64; 8] = [
    0x1d38_5016_e453_a8a1,
    0xa257_7724_5edb_c28c,
    0x1661_9ebe_4edf_fbe3,
    0xdf52_f820_e533_efda,
    0xcf99_0766_c6ed_44f2,
    0xa848_76fe_417c_1aff,
    0x0ba1_5f77_c260_b4f2,
    0x66d6_e339_26e2_60bd,
];

/// Ticket #388: with the stronger play's switch off there is no posture.
/// The switch-off spars set up with a lead, level life and a deficit late
/// in the round (each counted to its round's end) take the pads they took
/// before the posture came in. Checked at 3f918af: that tree, with the
/// harness's staging helper (`fingerprint_staged`) copied onto it and its
/// posture count left out, gives these three digests for these spars.
#[test]
fn the_switch_off_play_takes_no_posture() {
    deep(|| {
        let mut digests = Vec::new();
        for stage in [PROTECT, LEVEL, CHASE] {
            let spars = Spars { stronger: false, ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 3, 12) };
            let Some(print) = fingerprint_staged(&spars, Stage { held: false, ..stage }, 0) else { return };
            digests.push(print.digest);
        }
        assert_eq!(digests, [0xf822_74db_593f_f2fd, 0xd53b_5c23_287e_9cfe, 0x19cb_5688_8eda_86bc], "{digests:#018x?}");
    });
}

/// Ticket #388: the posture is deterministic: the same staged spars, run
/// twice, play the same.
#[test]
fn the_posture_plays_the_same_every_time() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let spars = Spars { frames: 2_000, ..window_spars(0, true) };
        let once = fingerprint_staged(&spars, PROTECT, 0).unwrap();
        assert_eq!(fingerprint_staged(&spars, PROTECT, 0).unwrap(), once);
        assert_eq!(once.postured, once.live_frames);
    });
}

/// A Local fight from power-on as the front end starts it, Ryu against Ryu
/// in the SF6 era style at Easy, Player 2 the stronger Fair CPU, past
/// the hidden drive's black: nothing set up but the match settings.
fn local_fight() -> Option<Fight> {
    let d = data()?;
    let mut config = MatchConfig::definitive();
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = TournamentFighter::Ryu.into();
    config.roster.p2 = TournamentFighter::Ryu.into();
    config.roster.what_if_styles = true;
    config.p2_fair_cpu = true;
    config.stronger_cpu = true;
    config.difficulty = 1;
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: 1, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&d.rom, setup, Some(0), None, Some(d.bank.clone())).expect("the fight starts");
    fight.set_selected_styles([Some(StylePick::for_revision(Revision::Sf6, Loadout::Standard)); 2]);
    while fight.driving() {
        fight.step(&d.assets, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    Some(fight)
}

/// Frames the recorded fight runs: its match, both rounds, ends at about
/// 9,500.
const RECORDED_FRAMES: u32 = 10_000;

/// Player 1's directions, as `PlayerInputs::directions` orders them.
const R: u8 = 1;
const L: u8 = 2;
const D: u8 = 4;
const U: u8 = 8;

/// Ticket #388: a recorded Local fight from power-on in which the posture
/// acted replays identically from the recording's match settings and pads
/// alone, checksum for checksum, as the recording checker re-runs the Fair
/// CPU against a recording (ADR-0025). Nothing is set up mid-fight: at
/// Easy against a Player 1 who only holds back and guards, the second
/// round reaches the late clock with the CPU well ahead, and it protects
/// the lead (976 frames, at up to 90 strength on match point).
#[test]
fn a_recorded_fight_where_the_posture_acted_replays_identically() {
    deep(|| {
        let Some(mut fight) = local_fight() else { return };
        let d = data().unwrap();
        let (mut checksums, mut pads, mut protected) = (Vec::new(), Vec::new(), 0);
        for _ in 0..RECORDED_FRAMES {
            let m = fight.machine();
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            // Player 1 holds back, guarding, throughout.
            let away = if v.foe.x >= v.me.x { R } else { L };
            let p1 = PlayerInputs { directions: [R, L, D, U].map(|bit| away == bit), buttons: [false; 6] };
            fight.step(&d.assets, p1, PlayerInputs::default(), false);
            pads.push((encode_inputs(p1), encode_inputs(PlayerInputs::default())));
            checksums.push(fight.state_checksum());
            let posture = fight.machine().fair_cpu().map_or(Posture::NEITHER, |cpu| cpu.last_posture());
            protected += u32::from(posture.acts() && posture.stance == Stance::Protect);
        }
        assert!(protected >= 300, "the posture acted: it protected its lead on {protected} frames");
        let fight = local_fight().unwrap();
        let style = StylePick::for_revision(Revision::Sf6, Loadout::Standard);
        let recording = MatchReplay {
            id: 388,
            title: "PS2 round posture".into(),
            kind: FightKind::Local,
            online: false,
            config: fight.setup().config,
            dips: FightDips { difficulty: 1, round_time: 100 },
            stage: StagePick::Bank(0),
            flag: Some(0),
            seed: 388,
            data_hash: 0,
            p1_fighter: TournamentFighter::Ryu.into(),
            p2_fighter: TournamentFighter::Ryu.into(),
            p1_style: style,
            p2_style: style,
            theme: None,
            frames: pads.clone(),
            commands: Vec::new(),
        };
        let mut playback = ReplayPlayback::new(recording, fight).with_stronger_cpu(true);
        let replayed: Vec<_> = (0..pads.len())
            .map(|_| {
                playback.step(&d.assets, PlayerInputs::default()).expect("a recorded frame");
                playback.fight().state_checksum()
            })
            .collect();
        assert_eq!(replayed, checksums, "the replay plays the recorded fight");
    });
}

/// The staged rounds' counts, printed: the record for a change to the
/// posture (`cargo test --profile suite --test round_posture
/// posture_report -- --ignored --nocapture`).
#[test]
#[ignore]
fn posture_report() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let decider = |stage: Stage| Stage { cpu_rounds: 1, ..stage };
        let mild = Stage { clock: 30, cpu: 48, partner: 36, cpu_rounds: 0, held: true };
        let behind = Stage { clock: 30, cpu: 36, partner: 48, cpu_rounds: 0, held: true };
        let stages = [PROTECT, LEVEL, CHASE, mild, decider(mild), behind, decider(behind)];
        let windows: u32 = std::env::var("POSTURE_WINDOWS").ok().and_then(|w| w.parse().ok()).unwrap_or(4);
        for (at, print) in pooled(stages, u32::MAX, windows).iter().enumerate() {
            println!("{:?}: {print}", stages[at]);
        }
    });
}
