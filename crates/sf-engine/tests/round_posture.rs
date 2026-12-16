//! Ticket #388 (`PS2`, spec #386, ADR-0035): the round posture. Well ahead
//! late in a round the stronger Fair CPU protects its lead; behind with
//! time running out it goes in; level, it plays as before.
//!
//! Spars on [`sf_engine::measure::sparring_machine`] (a Local fight),
//! counted by the fingerprint harness (`support/fingerprint.rs`): Ryu
//! mirrors in the SF6 era style at Difficult, each spar's first round set
//! up once its fight loop runs ([`Stage`]: the clock, both life bars and
//! the round lamps) and counted to that round's end, each spar's Fair CPU
//! salted on its own. Local ROMs and the art pack only; each test skips
//! without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{data, deep, fingerprint, fingerprint_staged, partner_pad, Fingerprint, Spars, Stage};
use sf_engine::config::MatchConfig;
use sf_engine::era::{Loadout, Revision, StylePick};
use sf_engine::fair_cpu::{perceive, Level, Posture, Stance, Tuning};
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

/// The spars of window `window`: Ryu SF6 mirrors at Difficult, the
/// window's seeds its own.
fn window_spars(window: u32, stronger: bool) -> Spars {
    Spars {
        stronger,
        seed: 1 + u64::from(window) * 1_000_000,
        ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 3, PER_WINDOW)
    }
}

/// `stage`'s counts over window `window`, each spar salted on its own.
fn staged(window: u32, stage: Stage) -> Fingerprint {
    fingerprint_staged(&window_spars(window, true), stage, u64::from(window * PER_WINDOW)).expect("the local data")
}

/// The counts of each of `stages`, pooled over windows until each holds
/// `live` live frames, up to `max` windows.
fn pooled<const N: usize>(stages: [Stage; N], live: u32, max: u32) -> [Fingerprint; N] {
    let mut prints = [Fingerprint::default(); N];
    for window in 0..max {
        for (print, stage) in prints.iter_mut().zip(stages) {
            add(print, staged(window, stage));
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
/// Measured over 4 windows: guard 4.5% against 2.7%, net advance 7.7
/// against 10.1, average distance 101.8 against 88.8.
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
/// over 4 windows: net advance 11.7 against 10.1, average distance 82.0
/// against 88.8.
#[test]
fn a_deficit_with_little_time_left_advances_more() {
    deep(|| {
        if data().is_none() {
            return;
        }
        let [chase, level] = pooled([CHASE, LEVEL], POOL_LIVE, POOL_MAX);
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
/// advances less than on a first round.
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
        let read = |decides| Posture::read(MATCH_POINT_LEAD.cpu, MATCH_POINT_LEAD.partner, Some(20), decides, &t);
        assert_eq!(read(false).stance, Stance::Protect);
        assert!(read(true).strength > read(false).strength, "{:?} {:?}", read(false), read(true));
        assert!(deciding.average_distance() > first.average_distance(), "it holds off farther");
        assert!(net_advance(&deciding) < net_advance(&first), "it advances less: {:.1} against {:.1}", net_advance(&deciding), net_advance(&first));
    });
}

/// Ticket #388: a round where no posture holds plays as before. The
/// stronger play's spars of [`PROBES`], two each of 2,000 frames (the
/// clock never runs below 67 in them), take the very pads they took before
/// the posture came in, and no posture held on any frame of them.
#[test]
fn a_neutral_round_plays_as_before() {
    deep(|| {
        let mut digests = Vec::new();
        for (fighter, revision, level) in PROBES {
            let spars = Spars { frames: 2_000, ..Spars::mirror(fighter, revision, level, 2) };
            let Some(print) = fingerprint(&spars) else { return };
            assert_eq!(print.postured, 0, "{fighter:?} {revision:?} L{level}: {print}");
            digests.push(print.digest);
        }
        assert_eq!(digests, NEUTRAL_DIGESTS, "{digests:#018x?}");
    });
}

/// The stronger play's digests of [`PROBES`] before the posture (at
/// 3f918af).
const NEUTRAL_DIGESTS: [u64; 8] = [
    0x4043_19fc_7f4f_8381,
    0x01db_3236_1f50_2047,
    0xf061_d472_6c22_843f,
    0xd573_ff99_91e1_aabe,
    0x86bd_eef3_6e49_f4c0,
    0xf53c_a6cf_53d0_7553,
    0xc780_b65d_b59a_2c34,
    0x4728_a41a_9929_fde4,
];

/// Ticket #388: with the stronger play's switch off there is no posture.
/// The switch-off spars set up with a lead, level life and a deficit late
/// in the round (each counted to its round's end) take the pads they took
/// before the posture came in (at 3f918af).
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

/// A Local fight as the front end starts it, Ryu against Ryu in the SF6
/// era style at Difficult, Player 2 the stronger Fair CPU, stepped until
/// its round's fight loop runs, then set up as `stage`.
fn staged_local_fight(stage: Stage) -> Option<Fight> {
    let d = data()?;
    let mut config = MatchConfig::definitive();
    config.roster.mode = PlayMode::Versus;
    config.roster.p1 = TournamentFighter::Ryu.into();
    config.roster.p2 = TournamentFighter::Ryu.into();
    config.roster.what_if_styles = true;
    config.p2_fair_cpu = true;
    config.stronger_cpu = true;
    config.difficulty = 3;
    let setup = FightSetup {
        kind: FightKind::Local,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: 3, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&d.rom, setup, Some(0), None, Some(d.bank.clone())).expect("the fight starts");
    fight.set_selected_styles([Some(StylePick::for_revision(Revision::Sf6, Loadout::Standard)); 2]);
    while fight.driving() {
        fight.step(&d.assets, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    for _ in 0..2_000 {
        if fight.machine().fair_cpu().is_some_and(|cpu| cpu.last_view().fighting) {
            let mut snap = fight.save_netplay_snapshot(0);
            fingerprint::stage_snapshot(&mut snap.machine, stage);
            fight.restore_netplay_snapshot(&snap);
            return Some(fight);
        }
        fight.step(&d.assets, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    panic!("the round's fight loop did not start");
}

/// Ticket #388: a recorded fight in which the posture acted replays
/// identically, checksum for checksum. The fight is set up with a lead late
/// in the round (not held: the round plays on from there), and the posture
/// holds on most of its frames.
#[test]
fn a_recorded_fight_where_the_posture_acted_replays_identically() {
    deep(|| {
        let stage = Stage { held: false, partner: 30, ..PROTECT };
        let Some(mut fight) = staged_local_fight(stage) else { return };
        let d = data().unwrap();
        let t = Tuning::of(Level::Hard);
        let (mut checksums, mut pads, mut postured) = (Vec::new(), Vec::new(), 0);
        for i in 0..1_200 {
            let m = fight.machine();
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            if m.fair_cpu().is_some_and(|cpu| cpu.last_view().fighting)
                && Posture::read(v.me.health, v.foe.health, Some(fingerprint::clock(m)), m.round_decides_match(), &t).acts()
            {
                postured += 1;
            }
            let (dirs, buttons) = partner_pad(i, &v);
            let p1 = PlayerInputs { directions: [1, 2, 4, 8].map(|bit| dirs & bit != 0), buttons: std::array::from_fn(|b| buttons & (1 << b) != 0) };
            fight.step(&d.assets, p1, PlayerInputs::default(), false);
            pads.push((encode_inputs(p1), encode_inputs(PlayerInputs::default())));
            checksums.push(fight.state_checksum());
        }
        assert!(postured >= 300, "the posture acted: {postured} frames");
        let fight = staged_local_fight(stage).unwrap();
        let style = StylePick::for_revision(Revision::Sf6, Loadout::Standard);
        let recording = MatchReplay {
            id: 388,
            title: "PS2 round posture".into(),
            kind: FightKind::Local,
            online: false,
            config: fight.setup().config,
            dips: FightDips { difficulty: 3, round_time: 100 },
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
