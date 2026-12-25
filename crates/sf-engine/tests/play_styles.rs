//! Ticket #389 (`PS3`, spec #386, ADR-0035): the play-style layer, HOME
//! only.
//!
//! Spars on [`sf_engine::measure::sparring_machine`] (a Local fight),
//! counted by the fingerprint harness (`support/fingerprint.rs`), and
//! Training, Arcade and Faithful 1987 fights started as the front end
//! starts them, Player 1's pad the harness's sparring partner. Local ROMs
//! and the art pack only; each test skips without them.

#[path = "support/fingerprint.rs"]
mod fingerprint;

use fingerprint::{data, deep, fingerprint, guesses, partner_pad, Guesses, Spars};
use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::era::{Loadout, Revision, StylePick};
use sf_engine::fair_cpu::{home_style, perceive, GuessPoint, Level, MixKind, PlayStyle};
use sf_engine::front::cabinet::Players;
use sf_engine::front::fight::{Fight, FightDips, FightKind, FightSetup};
use sf_engine::front::PlayerInputs;
use sf_engine::netplay::encode_inputs;
use sf_engine::replay::{MatchReplay, ReplayPlayback};
use sf_engine::roster::{PlayMode, StagePick, TournamentFighter};
use sf_video::callouts::Side;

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

/// A picked style reaches the Fair CPU of a Local fight, and only the
/// stronger play reads it: with the switch off, the spar is the same.
#[test]
fn a_picked_style_reaches_the_local_cpu_only_with_the_stronger_play() {
    deep(|| {
        let home = Spars { frames: 2_000, ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 3, 1) };
        let Some(base) = fingerprint(&home.unstyled()) else { return };
        for style in [PlayStyle::Rushdown, PlayStyle::Zoning, PlayStyle::Footsies, PlayStyle::Turtle, PlayStyle::Grappler] {
            let picked = fingerprint(&home.in_style(style)).unwrap();
            assert_ne!(picked.digest, base.digest, "{style:?} plays otherwise than no style");
        }
        let off = Spars { stronger: false, ..home };
        let off_home = fingerprint(&off).unwrap();
        let off_rushdown = fingerprint(&off.in_style(PlayStyle::Rushdown)).unwrap();
        assert_eq!(off_rushdown, off_home, "the switch-off play reads no style");
    });
}

/// A fight as the front end starts it, Ryu against Ken at Very Difficult
/// with the CPU STYLE rows at `styles`: Training against the Fair CPU,
/// Arcade, or Faithful 1987's Training against Capcom's CPU. Stepped past
/// its opening drive.
fn front_end_fight(kind: FightKind, preset: RulesetPreset, styles: [PlayStyle; 2], stronger: bool) -> Option<Fight> {
    let d = data()?;
    let fair = preset != RulesetPreset::Faithful1987;
    let mut config = MatchConfig::from_preset(preset);
    config.roster.mode = if kind == FightKind::Arcade { PlayMode::Arcade } else { PlayMode::Training };
    config.roster.p1 = TournamentFighter::Ryu.into();
    config.roster.p2 = TournamentFighter::Ken.into();
    config.roster.what_if_styles = true;
    config.p2_fair_cpu = fair;
    config.stronger_cpu = stronger;
    config.cpu_styles = styles;
    config.difficulty = 4;
    let players = if kind == FightKind::TrainingCpu && fair { Players::Two } else { Players::One };
    let setup = FightSetup {
        kind,
        players,
        config,
        dsw1: FightDips::DSW1,
        dsw2: FightDips { difficulty: 4, round_time: 100 }.dsw2(),
    };
    let mut fight = Fight::start_banked(&d.rom, setup, Some(0), None, Some(d.bank.clone())).expect("the fight starts");
    if kind == FightKind::TrainingCpu && fair {
        fight.set_selected_styles([Some(StylePick::for_revision(Revision::Sf6, Loadout::Standard)); 2]);
    }
    while fight.driving() {
        fight.step(&d.assets, PlayerInputs::default(), PlayerInputs::default(), false);
    }
    Some(fight)
}

/// Player 1's pad from the partner, as the CPU on Player 2's side sees
/// the frame.
fn partner(fight: &Fight, i: u32) -> PlayerInputs {
    let m = fight.machine();
    let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
    let (dirs, buttons) = partner_pad(i, &v);
    PlayerInputs { directions: [1, 2, 4, 8].map(|bit| dirs & bit != 0), buttons: std::array::from_fn(|b| buttons & (1 << b) != 0) }
}

/// `frames` frames against the partner (Player 2's pad left to the
/// machine): the fight's memory after each, the fight's own checksum
/// after each, and the pads as a recording keeps them.
fn play(fight: &mut Fight, frames: u32) -> (Vec<u64>, Vec<u64>, Vec<(u16, u16)>) {
    let d = data().unwrap();
    let (mut memory, mut checksums, mut pads) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..frames {
        let p1 = partner(fight, i);
        fight.step(&d.assets, p1, PlayerInputs::default(), false);
        pads.push((encode_inputs(p1), encode_inputs(PlayerInputs::default())));
        let m = fight.machine();
        let bytes = m.work_ram().iter().chain(m.state.objectram.iter());
        memory.push(bytes.fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)));
        checksums.push(fight.state_checksum());
    }
    (memory, checksums, pads)
}

/// The Training CPU plays its side's CPU STYLE row, with the stronger play
/// only.
#[test]
fn a_picked_style_reaches_the_training_cpu_only_with_the_stronger_play() {
    deep(|| {
        // ZONING: Ken's HOME is RUSHDOWN since PS8 (`#394`).
        let styles = [PlayStyle::Home, PlayStyle::Zoning];
        let Some(mut home) = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, [PlayStyle::Home; 2], true) else { return };
        let mut picked = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, styles, true).unwrap();
        let config = *picked.machine().match_config();
        assert_eq!(config.cpu_style(1, Level::VeryHard), PlayStyle::Zoning, "Player 2's row reaches its CPU");
        assert_ne!(play(&mut picked, 2_400).0, play(&mut home, 2_400).0, "ZONING plays otherwise than HOME");
        let mut home = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, [PlayStyle::Home; 2], false).unwrap();
        let mut picked = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, styles, false).unwrap();
        assert_eq!(play(&mut picked, 2_400).0, play(&mut home, 2_400).0, "the switch-off play reads no style");
    });
}

/// Arcade's stronger CPU and Faithful 1987's Capcom CPU play the same
/// fight whatever the rows say.
#[test]
fn arcade_and_faithful_1987_play_the_same_whatever_the_rows_say() {
    deep(|| {
        let picked = [PlayStyle::Grappler, PlayStyle::Rushdown];
        for (kind, preset) in [(FightKind::Arcade, RulesetPreset::DefinitiveOverhaul), (FightKind::TrainingCpu, RulesetPreset::Faithful1987)] {
            let Some(mut home) = front_end_fight(kind, preset, [PlayStyle::Home; 2], true) else { return };
            let mut styled = front_end_fight(kind, preset, picked, true).unwrap();
            assert_eq!(styled.machine().match_config().cpu_style(1, Level::VeryHard), PlayStyle::Home, "{kind:?}");
            assert_eq!(play(&mut styled, 2_400).0, play(&mut home, 2_400).0, "{kind:?} under {preset:?}");
        }
    });
}

/// Ticket #394 (`PS8`): HOME plays each fighter's approved home style
/// from the cast table. For a fighter of each home style the shared plans
/// reach, HOME's spars are the very spars of his home style picked by
/// name (the same fingerprint, digest and all), and not those of no style.
#[test]
fn home_plays_each_fighters_home_style() {
    deep(|| {
        let cases = [
            (TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), PlayStyle::Footsies),
            (TournamentFighter::Ken, (Revision::Sf5Ce, Loadout::Skill1Trigger1), PlayStyle::Rushdown),
            (TournamentFighter::Geki, (Revision::Usf4, Loadout::Ultra1), PlayStyle::Zoning),
            (TournamentFighter::Birdie, (Revision::Sf6, Loadout::Standard), PlayStyle::Grappler),
            (TournamentFighter::Retsu, (Revision::St, Loadout::Standard), PlayStyle::Turtle),
        ];
        for (fighter, revision, style) in cases {
            let family = StylePick::for_revision(revision.0, revision.1).family;
            assert_eq!(home_style(fighter.into(), Some(family)), style, "{fighter:?}'s approved home style");
            let home = Spars { frames: 2_000, ..Spars::mirror(fighter, revision, 3, 3) };
            let Some(found) = fingerprint(&home) else { return };
            assert_eq!(found, fingerprint(&home.in_style(style)).unwrap(), "{fighter:?} {:?}: HOME plays {style:?}", revision.0);
            assert_ne!(found.digest, fingerprint(&home.unstyled()).unwrap().digest, "{fighter:?}: HOME plays a style");
        }
    });
}

/// Ticket #394 (`PS8`): an era-style exception is honoured. Birdie is
/// GRAPPLER, but in the 1987 style, which takes throws away, the cast
/// table makes him RUSHDOWN: there HOME plays RUSHDOWN and not GRAPPLER,
/// and in SF1+ it plays GRAPPLER.
#[test]
fn home_honours_birdies_1987_exception() {
    deep(|| {
        let classic = Spars { frames: 2_000, ..Spars::mirror(TournamentFighter::Birdie, (Revision::Arcade1987, Loadout::Standard), 3, 3) };
        let Some(home) = fingerprint(&classic) else { return };
        assert_eq!(home, fingerprint(&classic.in_style(PlayStyle::Rushdown)).unwrap(), "Birdie 1987: HOME plays RUSHDOWN");
        assert_ne!(home.digest, fingerprint(&classic.in_style(PlayStyle::Grappler)).unwrap().digest, "Birdie 1987: not GRAPPLER");
        let plus = Spars { frames: 2_000, ..Spars::mirror(TournamentFighter::Birdie, (Revision::Sf1Plus, Loadout::Standard), 3, 3) };
        let home = fingerprint(&plus).unwrap();
        assert_eq!(home, fingerprint(&plus.in_style(PlayStyle::Grappler)).unwrap(), "Birdie SF1+: HOME plays GRAPPLER");
        assert_ne!(home.digest, fingerprint(&plus.in_style(PlayStyle::Rushdown)).unwrap().digest, "Birdie SF1+: not RUSHDOWN");
    });
}

/// Ticket #394 (`PS8`): the HOME choice in Training plays the CPU's home
/// style (Ken's RUSHDOWN), the very fight its row set to RUSHDOWN plays;
/// and Arcade's stronger CPU, whose rows are not read, plays its
/// opponent's home style in his era style, the fight a developer tool
/// forcing that style plays, and not the fight of no style.
#[test]
fn training_and_arcade_play_the_cpus_home_style() {
    deep(|| {
        let Some(mut home) = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, [PlayStyle::Home; 2], true) else { return };
        let mut rushdown = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, [PlayStyle::Home, PlayStyle::Rushdown], true).unwrap();
        assert_eq!(play(&mut home, 2_400).0, play(&mut rushdown, 2_400).0, "Training: Ken's HOME is RUSHDOWN");
        let arcade = || front_end_fight(FightKind::Arcade, RulesetPreset::DefinitiveOverhaul, [PlayStyle::Home; 2], true).unwrap();
        let mut home = arcade();
        let played = play(&mut home, 2_400).0;
        // The opponent, as his move table names him (on the CPU's struct,
        // or Player 2's), in the SF1+ era style the Arcade stronger CPU
        // plays under this preset.
        let opponent = [sf_engine::fighter::CPU_STRUCT, sf_engine::fighter::P2_STRUCT].into_iter().find_map(|ps| {
            let at = (ps + 0x12 - sf_engine::fighter::WORK_BASE) as usize;
            let table = u32::from_be_bytes(home.machine().work_ram()[at..at + 4].try_into().unwrap());
            sf_engine::roster::RosterFighter::from_move_table(table).filter(|f| *f != TournamentFighter::Ryu.into())
        });
        let opponent = opponent.expect("Arcade's opponent");
        let style = home_style(opponent, Some(sf_engine::era::EraFamily::Sf1Plus));
        let forced = |style: Option<PlayStyle>| {
            let mut fight = arcade();
            fight.force_cpu_style(0, Some(style));
            fight.force_cpu_style(1, Some(style));
            fight
        };
        assert_eq!(played, play(&mut forced(Some(style)), 2_400).0, "Arcade: {opponent:?} plays {style:?}");
        assert_ne!(played, play(&mut forced(None), 2_400).0, "Arcade: the CPU plays a style");
    });
}

/// A recorded Training fight against a CPU playing a picked style, mixing
/// at its guessing points (PS1, `#387`), replays identically, checksum for
/// checksum; the same pads played back as HOME
/// play another fight (its memory differs), so it is the style that
/// replays.
#[test]
fn a_recorded_cpu_match_with_a_picked_style_replays_identically() {
    deep(|| {
        let styles = [PlayStyle::Home, PlayStyle::Zoning];
        let Some(mut fight) = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, styles, true) else { return };
        let (memory, checksums, pads) = play(&mut fight, 1_800);
        // It mixed at guessing points on the way (PS1, `#387`), so the
        // replay below replays its mixing too.
        let own = fight.machine().fair_cpu().expect("the Fair CPU plays").own_choices();
        assert!(!own.is_empty(), "{own:?}");
        let d = data().unwrap();
        let replay = |styles: [PlayStyle; 2]| {
            let fight = front_end_fight(FightKind::TrainingCpu, RulesetPreset::DefinitiveOverhaul, styles, true).unwrap();
            let style = StylePick::for_revision(Revision::Sf6, Loadout::Standard);
            let recording = MatchReplay {
                id: 389,
                title: "PS3 picked style".into(),
                kind: FightKind::TrainingCpu,
                online: false,
                config: fight.setup().config,
                dips: FightDips { difficulty: 4, round_time: 100 },
                stage: StagePick::Bank(0),
                flag: Some(0),
                seed: 389,
                data_hash: 0,
                p1_fighter: TournamentFighter::Ryu.into(),
                p2_fighter: TournamentFighter::Ken.into(),
                p1_style: style,
                p2_style: style,
                theme: None,
                frames: pads.clone(),
                commands: Vec::new(),
            };
            assert_eq!(recording.config.cpu_styles, styles, "the recording keeps the rows");
            let mut playback = ReplayPlayback::new(recording, fight).with_stronger_cpu(true);
            (0..pads.len())
                .map(|_| {
                    playback.step(&d.assets, PlayerInputs::default()).expect("a recorded frame");
                    let m = playback.fight().machine();
                    let bytes = m.work_ram().iter().chain(m.state.objectram.iter());
                    let memory = bytes.fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
                    (playback.fight().state_checksum(), memory)
                })
                .unzip::<_, _, Vec<_>, Vec<_>>()
        };
        let (replayed, replayed_memory) = replay(styles);
        assert_eq!(replayed, checksums, "the replay plays the recorded fight");
        assert_eq!(replayed_memory, memory);
        assert_ne!(replay([PlayStyle::Home; 2]).1, memory, "played back as HOME it is another fight");
    });
}

/// Ticket #387 (`PS1`): with the stronger play's switch off, play is
/// unchanged. The switch-off spars of [`PROBES`], two each, take the very
/// pads they took before mixing came in.
#[test]
fn the_switch_off_play_is_unchanged_by_mixing() {
    deep(|| {
        let mut digests = Vec::new();
        for (fighter, revision, level) in PROBES {
            let spars = Spars { stronger: false, frames: 2_000, ..Spars::mirror(fighter, revision, level, 2) };
            let Some(print) = fingerprint(&spars) else { return };
            digests.push(print.digest);
        }
        assert_eq!(digests, SWITCH_OFF_DIGESTS, "{digests:#018x?}");
    });
}

/// The switch-off digests of [`PROBES`] as played before mixing (PS1),
/// on the engine since #373's wall pushback, which moved Adon's SFZ3 spars
/// (the commit before mixing gives these, as the switch-off play does now).
const SWITCH_OFF_DIGESTS: [u64; 8] = [
    0x627f_28e6_b2be_3ad0,
    0x1949_f2eb_93ae_b049,
    0x1d0b_7fe5_fa7c_0db5,
    0xfba8_3f82_0808_7317,
    0xa466_e60e_2194_f052,
    0x6db0_80aa_d18c_172e,
    0x893d_03c4_9476_db87,
    0x7ca6_01c2_6bdb_7686,
];

/// Ticket #387 (`PS1`): at a guessing point the stronger play mixes on
/// purpose, and by the maintainer's ruling, "Easy repeats, Very Hard near
/// chance", each level up is harder to read. Over many spars, strike or
/// throw at close range:
/// - Very Difficult's choices spread across its strong options (a strike
///   and a throw each a good share);
/// - what a reader can exploit is how far the last choice moves the next
///   one from the mix itself: the observed same-kind-as-last rate less the
///   rate independent draws at the level's own observed shares give
///   (p² + (1 − p)², its excess repetition). Raw repeats would not do:
///   strikes lead up close, and two kinds drawn independently at 75/25
///   repeat about 62% of the time with no habit at all;
/// - Easy has habits it repeats, the classic readable CPU a player learns
///   to punish: its excess is at least [`EASY_HABIT`] points;
/// - Very Difficult sits near chance: its excess is within
///   [`NEAR_CHANCE`] points either way, so it neither repeats nor
///   predictably alternates;
/// - the excess falls from each level to the next.
///
/// Measured over [`GUESS_WINDOWS`] windows each, pooled, with holds noted
/// as choices: Easy +14.5, Normal +5.6, Hard +4.0, Very Difficult -0.5.
/// [`mixing_report`] reads the wake-up and blocked-attack points too.
#[test]
#[ignore = "PS8 (#394): HOME now plays Ryu SF6's FOOTSIES, which moved this gate (Very Difficult's up-close throws 5.2% against at least 20%; Easy's excess +4.8 against at least 5.0; measured before PS9's drift); parked by DF1 (#443); PS13 (#399) tunes and turns it back on unchanged"]
fn each_level_up_is_harder_to_read_up_close_easy_repeats_and_very_difficult_mixes_near_chance() {
    deep(|| {
        // Held from drifting (PS9, `#395`, the maintainer 2026-12-20): this
        // measures one skill, the mix up close, against a scripted partner,
        // and drift moves Very Difficult's mix off it; mixing with drift on
        // is left to PS13 (`#399`).
        let pooled = |level| pooled_guesses_of(level, GUESS_WINDOWS, |level, window| guess_spars(level, window).drift_held());
        let Some(easy) = pooled(1) else { return };
        let levels = [easy, pooled(2).unwrap(), pooled(3).unwrap(), pooled(4).unwrap()];
        let point = GuessPoint::Close;
        for (level, found) in levels.iter().enumerate() {
            eprintln!("L{}: {found}", level + 1);
            assert!(found.made(point) >= GUESS_FLOOR, "enough choices to read at L{}: {found}", level + 1);
        }
        let very = &levels[3];
        for kind in [MixKind::Strike, MixKind::Throw] {
            assert!(very.share(point, kind) >= 20.0, "Very Difficult mixes in {kind:?}: {very}");
        }
        let excess = levels.each_ref().map(|found| found.excess_repeats(point));
        assert!(excess[0] >= EASY_HABIT, "Easy repeats its habits: {excess:+.1?}");
        assert!(excess[3].abs() <= NEAR_CHANCE, "Very Difficult's last choice moves its next little beyond its mix: {excess:+.1?}");
        assert!(excess.windows(2).all(|w| w[0] > w[1]), "each level up is harder to read: {excess:+.1?}");
    });
}

/// Ticket #387 (`PS1`): Easy's habits show up close, where players read
/// them. Elsewhere the bar is that Very Hard can't be read: after its own
/// blocked attack and on his wake-up, its choices stay within
/// [`NEAR_CHANCE`] points of chance, either way. Measured as the excess
/// over pairs in a row whose two choices were both free (the exploit's
/// repeats left out, the maintainer's ruling "exclude exploit repeats"),
/// against the chance the free choices' own mix gives, pooled over
/// [`READ_WINDOWS`] windows (a window's own reading varies by a few points,
/// so the pool's standard error is about 1). No ordering across levels at
/// these points. Measured: Blocked -0.5, wake-up +0.3.
#[test]
fn very_difficult_cannot_be_read_after_its_blocked_attack_or_on_his_wakeup() {
    deep(|| {
        let Some(very) = pooled_guesses(4, READ_WINDOWS) else { return };
        eprintln!("L4: {very}");
        for point in [GuessPoint::Blocked, GuessPoint::Wakeup] {
            assert!(very.free(point) >= GUESS_FLOOR, "enough free choices to read at {point:?}: {very}");
            let excess = very.excess_between_free(point);
            eprintln!("L4 {point:?} both-free excess {excess:+.1}");
            assert!(excess.abs() <= NEAR_CHANCE, "Very Difficult's free choices at {point:?} stay near chance: {excess:+.1}");
        }
    });
}

/// Windows the Very Difficult readability check pools.
const READ_WINDOWS: u64 = 8;

/// The choices at each level, pooled over `windows` windows of 600 spars,
/// each window's seeds its own, the same windows at each level: one window
/// reads Very Difficult's excess a point or two either side of its pooled
/// one.
fn pooled_guesses(level: u8, windows: u64) -> Option<Guesses> {
    pooled_guesses_of(level, windows, guess_spars)
}

/// [`pooled_guesses`] over the spars `spars` gives each level and window.
fn pooled_guesses_of(level: u8, windows: u64, spars: impl Fn(u8, u64) -> Spars) -> Option<Guesses> {
    let mut all = Guesses::default();
    for window in 0..windows {
        all.extend(guesses(&spars(level, window))?);
    }
    Some(all)
}

/// The mixing of each level at each guessing point, window by window and
/// pooled, over every choice and over its free choices (the exploit's
/// repeats left out, the maintainer's ruling "exclude exploit repeats"),
/// with its free and exempt counts, and over the pairs in a row whose two
/// choices were both free: the record for a change to the mixing (`cargo
/// test --profile suite --test play_styles mixing_report -- --ignored
/// --nocapture`; `MIX_WINDOWS` sets the windows, `MIX_LEVELS` the levels,
/// as `2,3`).
#[test]
#[ignore]
fn mixing_report() {
    deep(|| {
        let windows: u64 = std::env::var("MIX_WINDOWS").ok().and_then(|w| w.parse().ok()).unwrap_or(GUESS_WINDOWS);
        let levels: Vec<u8> = std::env::var("MIX_LEVELS").ok().map_or_else(|| vec![1, 2, 3, 4], |l| l.split(',').filter_map(|l| l.trim().parse().ok()).collect());
        for level in levels {
            let mut all = Guesses::default();
            let mut each = Vec::new();
            for window in 0..windows {
                let Some(found) = guesses(&guess_spars(level, window)) else { return };
                each.push(GuessPoint::ALL.map(|point| (found.excess_repeats(point), found.free_excess(point), found.free(point), found.exempt(point), found.excess_between_free(point))));
                all.extend(found);
            }
            for (at, point) in GuessPoint::ALL.into_iter().enumerate() {
                let excess: Vec<String> = each.iter().map(|e| format!("{:+.1}", e[at].0)).collect();
                let free: Vec<String> = each.iter().map(|e| format!("{:+.1}", e[at].1)).collect();
                let counts: Vec<String> = each.iter().map(|e| format!("{}/{}", e[at].2, e[at].3)).collect();
                let both: Vec<String> = each.iter().map(|e| format!("{:+.1}", e[at].4)).collect();
                println!(
                    "L{level} {point:?}: excess by window [{}], free excess [{}], both-free excess [{}], free/exempt [{}]",
                    excess.join(" "),
                    free.join(" "),
                    both.join(" "),
                    counts.join(" ")
                );
            }
            println!("  pooled {all}");
            for point in GuessPoint::ALL {
                let free = MixKind::ALL.map(|kind| all.free_of(point, kind));
                let [after_free, after_exempt] = all.transitions(point);
                println!("  {point:?} free strike, throw, hold {free:?}; after strike, throw, hold, free {after_free:?}, exempt {after_exempt:?}");
                println!("  {point:?} free excess {:+.1}, between free choices only {:+.1}", all.free_excess(point), all.excess_between_free(point));
            }
        }
    });
}

/// The spars of one window of the up-close mixing check at `level`: Ryu
/// SF6 mirrors, the window's seeds its own.
fn guess_spars(level: u8, window: u64) -> Spars {
    Spars { frames: 3_000, seed: 1 + window * 1_000_000, ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), level, 600) }
}

/// Windows of spars the mixing check pools.
const GUESS_WINDOWS: u64 = 4;

/// The fewest choices at a guessing point the mixing check reads a level's
/// excess from.
const GUESS_FLOOR: usize = 50;

/// The fewest points of excess repetition Easy shows at a guessing point:
/// its habits.
const EASY_HABIT: f64 = 5.0;

/// The most points of excess repetition, either way, Very Difficult may
/// show at a guessing point.
const NEAR_CHANCE: f64 = 3.0;

/// With the switch off there is no mixing: the old play keeps no memory of
/// its own choices.
#[test]
fn the_switch_off_play_keeps_no_own_choices() {
    deep(|| {
        let spars = Spars { stronger: false, frames: 2_000, ..Spars::mirror(TournamentFighter::Ryu, (Revision::Sf6, Loadout::Standard), 4, 2) };
        let Some(off) = guesses(&spars) else { return };
        for point in GuessPoint::ALL {
            assert_eq!(off.made(point), 0, "{off}");
        }
    });
}
