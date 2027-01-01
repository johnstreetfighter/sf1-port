//! The `--lifted` run's game and sound, headless (DF6, #448): the 1987 game
//! on the lifted engine steps from reset to the title screen through the
//! host's inputs, its picture is the lifted engine's own, coins and Start
//! begin a game, and the lifted sound library plays its sound. A
//! one-player game plays into a fight and through a round, seen through
//! the read model alone (SM1, #455). A fight started directly begins at
//! the fight and plays on the host's inputs (SM3, #457). Its fighters are
//! seated in styles exactly when the translation's configuration offers
//! them (CT11, #479). They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Facing, Place, ReadModel, FULL_HEALTH, FULL_SUB_HP};
use sf_engine::front::FrameInputs;
use sf_host::lifted::direct::{Country, DirectStart, Players};
use sf_host::lifted::{self, LiftedGame, SoundRoms};
use sf_host::lifted_sound::GameSound;

const ROMS: &str = "../../tools/reference/local/roms/sf";

/// The lifted engine reaches the title by this frame (the MAME reference
/// shows it from frame 1647).
const TITLE: u32 = 1700;

fn load() -> Option<(LiftedGame, SoundRoms)> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(lifted::load(Path::new(ROMS), MatchConfig::faithful()).expect("the local ROM set loads"))
}

fn colours(argb: &[u32]) -> usize {
    let mut seen: Vec<u32> = argb.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

#[test]
fn the_lifted_game_steps_from_reset_to_the_title_and_draws_the_engines_own_frame() {
    let Some((mut game, _)) = load() else { return };
    let mut bare = PowerOnMachine::new(game.assets().maincpu.clone());
    assert!(game.picture().argb.iter().all(|&p| p == 0xff00_0000), "power-on is black");
    for _ in 0..TITLE {
        game.step(&FrameInputs::default());
        bare.step();
    }
    assert_eq!(game.frame(), TITLE);
    let picture = game.picture();
    assert_eq!(picture.argb.len(), sf_video::render::WIDTH * sf_video::render::HEIGHT);
    let own = lifted_video::render::render_frame(game.assets(), &bare.scene());
    assert!(picture.argb == own.argb, "the host's frame is the lifted engine's, pixel for pixel");
    assert_eq!(game.machine().gameplay_hash(), bare.gameplay_hash());
    let n = colours(&picture.argb);
    assert!(n > 8, "the title screen has {n} colours");
}

#[test]
fn a_coin_and_start_through_the_hosts_inputs_begin_a_game() {
    let Some((mut played, _)) = load() else { return };
    let (mut idle, _) = load().expect("loaded once");
    for f in 1..=TITLE + 300 {
        let mut inputs = FrameInputs::default();
        // Coin 1 for six frames, then Start 1 for six, as a player taps them.
        inputs.cabinet[0] = (TITLE..TITLE + 6).contains(&f);
        inputs.cabinet[2] = (TITLE + 60..TITLE + 66).contains(&f);
        played.step(&inputs);
        idle.step(&FrameInputs::default());
    }
    assert_ne!(played.machine().gameplay_hash(), idle.machine().gameplay_hash(), "the game began");
    assert!(played.picture().argb != idle.picture().argb, "and the picture shows it");
}

#[test]
fn the_lifted_sound_library_plays_the_games_sound() {
    let Some((mut game, roms)) = load() else { return };
    let mut sound = GameSound::power_on(roms.audio2, roms.audiocpu);
    let rate = 48_000.0;
    let (mut t, mut loudest) = (0.0f64, 0.0f32);
    for _ in 0..TITLE {
        sound.push(game.step(&FrameInputs::default()));
        let known = sound.known_until() - 0.01;
        if !sound.wait_ready(known) {
            continue;
        }
        while t + 1.0 / rate <= known {
            t += 1.0 / rate;
            let [l, r] = sound.sample_at(t);
            assert!(l.abs() <= 1.0 && r.abs() <= 1.0);
            loudest = loudest.max(l.abs()).max(r.abs());
        }
    }
    assert!(t > f64::from(TITLE) / 60.0 - 0.5, "the output kept up with the game: {t:.2} s");
    assert!(loudest > 0.01, "the attract has sound (loudest sample {loudest})");
}

/// Coin 1 and Start 1 tapped at the title, then nothing: P1 plays the CPU
/// and stands still.
fn one_player_inputs(f: u32) -> FrameInputs {
    let mut inputs = FrameInputs::default();
    inputs.cabinet[0] = (TITLE..TITLE + 6).contains(&f);
    inputs.cabinet[2] = (TITLE + 60..TITLE + 66).contains(&f);
    inputs
}

/// The frames a one-player game is given to reach its second round.
const SECOND_ROUND_BY: u32 = 12_000;

/// The screen's width in pixels.
const SCREEN_WIDTH: i16 = sf_video::render::WIDTH as i16;

/// Play the one-player game until its second round's fight begins (or
/// [`SECOND_ROUND_BY`]), calling `each` with the frame and its reading;
/// returns the last reading.
fn play_to_round_two(game: &mut LiftedGame, mut each: impl FnMut(u32, &ReadModel)) -> ReadModel {
    let mut now = game.read();
    for f in 1..=SECOND_ROUND_BY {
        game.step(&one_player_inputs(f));
        now = game.read();
        each(f, &now);
        if now.round == 2 && now.place == Place::Fight {
            break;
        }
    }
    now
}

#[test]
fn a_one_player_game_plays_into_a_fight_and_through_a_round_seen_through_the_read_model() {
    let Some((mut game, _)) = load() else { return };
    assert_eq!(game.read().place, Place::Attract, "power-on is the attract");
    let (mut places, mut first_fight, mut round_over) = (vec![Place::Attract], None, None);
    let mut last: Option<ReadModel> = None;
    let next = play_to_round_two(&mut game, |f, &now| {
        if places.last() != Some(&now.place) {
            places.push(now.place);
        }
        if now.place == Place::Fight && first_fight.is_none() {
            first_fight = Some(now);
        }
        if let (Some(before), true) = (last, now.place == Place::Fight && now.round == 1) {
            if before.place == Place::Fight {
                assert!(now.timer <= before.timer, "frame {f}: TIME counts down");
                let p1 = |r: &ReadModel| r.player(PlayerId::P1).expect("P1 fights").health;
                assert!(p1(&now) <= p1(&before), "frame {f}: P1 heals in no round");
            }
        }
        if now.round_winner.is_some() && round_over.is_none() {
            round_over = Some(now);
        }
        last = Some(now);
    });
    let fight = first_fight.expect("a fight began");
    assert_eq!(fight.round, 1);
    assert_eq!(fight.timer, 100, "a round's TIME begins at 100");
    assert_eq!((fight.round_winner, fight.match_winner), (None, None));
    let [Some(p1), Some(cpu), None] = fight.players else {
        panic!("both fighters set up, and no third: {:?}", fight.players);
    };
    assert_eq!((p1.who, cpu.who), (PlayerId::P1, PlayerId::Cpu), "P1 plays the CPU");
    for p in [p1, cpu] {
        assert_eq!((p.health, p.wins, p.knocked_out), (FULL_HEALTH, 0, false), "{:?} begins whole", p.who);
        assert!((0..SCREEN_WIDTH).contains(&p.x), "{:?} begins on the screen: x {}", p.who, p.x);
    }
    assert!(p1.x < cpu.x, "P1 begins on the left: {} and {}", p1.x, cpu.x);
    assert_eq!((p1.facing, cpu.facing), (Facing::Right, Facing::Left), "they face each other");

    let over = round_over.expect("the first round was won");
    assert_eq!(over.round, 1);
    assert_eq!(over.round_winner, Some(PlayerId::Cpu), "the CPU beats a P1 who stands still");
    let wins = |who| over.player(who).expect("in the fight").wins;
    assert_eq!((wins(PlayerId::P1), wins(PlayerId::Cpu)), (0, 1));
    assert!(over.player(PlayerId::P1).expect("P1").health < FULL_HEALTH, "the CPU hit P1");

    assert_eq!((next.place, next.round), (Place::Fight, 2), "the second round began by frame {SECOND_ROUND_BY}");
    assert_eq!(next.timer, 100, "and its TIME begins again");
    assert_eq!(next.players.iter().flatten().count(), 2, "both fighters set up");
    for p in next.players.iter().flatten() {
        assert_eq!(p.health, FULL_HEALTH, "{:?} begins round 2 whole", p.who);
    }
    let seen: Vec<_> = places.iter().copied().filter(|p| *p != Place::BetweenRounds).collect();
    assert_eq!(seen[..4], [Place::Attract, Place::StartScreen, Place::Select, Place::Fight], "the way into the fight: {places:?}");
}

#[test]
fn reading_the_fight_every_frame_changes_nothing() {
    let Some((mut read, _)) = load() else { return };
    let (mut unread, _) = load().expect("loaded once");
    let mut fights = 0;
    for f in 1..=SECOND_ROUND_BY {
        read.step(&one_player_inputs(f));
        unread.step(&one_player_inputs(f));
        fights += usize::from(read.read().place == Place::Fight);
        assert_eq!(read.machine().gameplay_hash(), unread.machine().gameplay_hash(), "frame {f}");
    }
    assert!(fights > 600, "the run read a fight: {fights} frames of one");
    assert!(read.picture().argb == unread.picture().argb, "and both show the same picture");
}

#[test]
fn the_lifted_runs_log_tells_the_fight_from_the_read_model() {
    let Some((mut game, _)) = load() else { return };
    let mut before = game.read();
    let mut notes = Vec::new();
    play_to_round_two(&mut game, |_, now| {
        notes.extend(lifted::fight_notes(&before, now));
        before = *now;
    });
    let has = |line: &str| notes.iter().any(|n| n == line);
    assert!(has("round 1 fights: P1 against the CPU"), "{notes:#?}");
    assert!(has("round 1 won by the CPU (P1 0, the CPU 1)"), "{notes:#?}");
    assert!(has("round 2 fights: P1 against the CPU"), "{notes:#?}");
    assert!(!notes.iter().any(|n| n.starts_with("match won")), "one round won is no match: {notes:#?}");
}

/// P1 holding forward for a second and a half.
const WALK: u32 = 90;

#[test]
fn a_fight_started_directly_through_the_host_begins_at_the_fight_and_plays_on_its_inputs() {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    for (players, country) in [(Players::OnePlayer, Country::Usa), (Players::Versus, Country::Japan)] {
        let start = DirectStart { players, country, random: None };
        let (mut game, _) = lifted::load_fight(Path::new(ROMS), &start, MatchConfig::faithful()).expect("the fight starts");
        let read = game.read();
        assert_eq!((read.place, read.round, read.timer), (Place::Fight, 1, 100), "{start:?}: the first reading is the fight");
        let fighters = read.players.map(|p| p.and_then(|p| p.fighter));
        let [one, other] = start.fighters().map(Some);
        assert_eq!(fighters, [one, other, None], "{start:?}: the fighters it names");
        assert!(game.frame() < TITLE, "{start:?}: fighting at frame {}, before the title would show", game.frame());
        let n = colours(&game.picture().argb);
        assert!(n > 8, "{start:?}: the fight's picture has {n} colours");
        let x = |game: &LiftedGame| game.read().player(PlayerId::P1).expect("P1 fights").x;
        let before = x(&game);
        let mut inputs = FrameInputs::default();
        inputs.p1.directions = [true, false, false, false];
        for _ in 0..WALK {
            game.step(&inputs);
        }
        assert!(x(&game) > before, "{start:?}: P1 walked forward on the host's stick: {before} to {}", x(&game));
    }
}

/// The game's lifted runs, from reset and started directly, play the
/// match's chosen rules: each preset the translation's configuration names
/// is the lifted engine's same preset, a fix changed away from it comes
/// through and makes the match Custom, an SF1+ rule changed away from it
/// comes through and leaves the preset as it is, and the three fixes only
/// sf1-decomp has stay off, as nothing the host gives shows them to players.
#[test]
fn the_host_runs_the_lifted_game_under_the_match_s_chosen_rules() {
    use lifted_engine::config::Preset;
    use sf_engine::config::{MatchConfig as Chosen, RulesetPreset};
    for (chosen, lifted) in [
        (RulesetPreset::Faithful1987, Preset::Faithful1987),
        (RulesetPreset::DefinitiveOverhaul, Preset::DefinitiveOverhaul),
        (RulesetPreset::ClassicCompetitive, Preset::ClassicCompetitive),
        (RulesetPreset::PureFootsies1987Plus, Preset::PureFootsies1987Plus),
    ] {
        let rules = lifted::rules_for(&Chosen::from_preset(chosen));
        assert_eq!(rules, MatchConfig::from_preset(lifted), "{chosen:?}: the lifted engine's same preset");
    }
    let mut custom = Chosen::from_preset(RulesetPreset::ClassicCompetitive);
    custom.set_field_by_name("lenient_command_trackers", "off").expect("a fix both engines have");
    // And an SF1+ rule no preset sets, which the games loaded below carry.
    custom.sf1plus.allow_corner_throw_loops = true;
    let rules = lifted::rules_for(&custom);
    assert!(!rules.fixes.lenient_command_trackers && rules.fixes.positive_edge_attacks, "the changed fix comes through");
    assert!(rules.sf1plus.allow_corner_throw_loops, "and the changed SF1+ rule");
    assert_eq!(rules.preset, Preset::Custom, "a fix away from its preset makes the match Custom");
    let combos = lifted::rules_for(&Chosen::from_preset(RulesetPreset::Faithful1987).with_true_combos(true));
    assert!(combos.fixes.true_combos && combos.preset == Preset::Custom, "true combos come through");
    let cancels = lifted::rules_for(&Chosen::from_preset(RulesetPreset::Faithful1987).with_cancels(true));
    assert!(cancels.fixes.cancels && cancels.preset == Preset::Custom, "cancels come through");
    let throws = lifted::rules_for(&Chosen::from_preset(RulesetPreset::Faithful1987).with_throws(true));
    assert!(throws.fixes.throws && throws.preset == Preset::Custom, "throws come through");
    let mut changed = Chosen::from_preset(RulesetPreset::DefinitiveOverhaul);
    changed.sf1plus.untechable_sf2_throws = true;
    changed.sf1plus.classic_1987_special_damage = true;
    let sf1plus = lifted::rules_for(&changed);
    let expected = lifted_engine::sf1plus::Sf1PlusRules {
        classic_1987_special_damage: true,
        disable_freeze_input_lockout: true,
        untechable_sf2_throws: true,
        allow_corner_throw_loops: false,
    };
    assert_eq!(sf1plus.sf1plus, expected, "the SF1+ rules come through");
    assert_eq!(sf1plus.preset, Preset::DefinitiveOverhaul, "and leave the preset as it is");
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    // A Custom match, and a named preset's with SF1+ rules away from it,
    // which keeps its preset: each game keeps the rules as they were chosen.
    for chosen in [rules, sf1plus] {
        let games = [
            lifted::load(Path::new(ROMS), chosen).expect("the ROM set").0,
            lifted::load_fight(Path::new(ROMS), &start, chosen).expect("the fight starts").0,
        ];
        for game in games {
            let config = *game.machine().match_config();
            assert_eq!(config, chosen, "the match's chosen rules, its preset and SF1+ rules among them");
            let fixes = config.fixes;
            assert!(!fixes.knockout_before_time_over && !fixes.aimed_shurikens && !fixes.bonus_blocks_pay_in_full);
        }
    }
}

/// Under each preset the translation's configuration names, and Custom with
/// the balanced roster on and off, the host's lifted fight seats each
/// fighter in a style, with all his sub-HP, exactly when the translation
/// offers the style select (ADR-0065).
#[test]
fn the_lifted_fight_seats_styles_exactly_when_the_translation_offers_them() {
    use sf_engine::config::{MatchConfig as Chosen, RulesetPreset};
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let mut chosen: Vec<(String, Chosen)> = [
        RulesetPreset::DefinitiveOverhaul,
        RulesetPreset::Faithful1987,
        RulesetPreset::ClassicCompetitive,
        RulesetPreset::PureFootsies1987Plus,
    ]
    .into_iter()
    .map(|preset| (format!("{preset:?}"), Chosen::from_preset(preset)))
    .collect();
    for balanced in [true, false] {
        let mut custom = Chosen::from_preset(RulesetPreset::Custom);
        custom.set_balanced_roster(balanced);
        chosen.push((format!("Custom, the balanced roster {balanced}"), custom));
    }
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    for (what, chosen) in chosen {
        let (game, _) = lifted::load_fight(Path::new(ROMS), &start, lifted::rules_for(&chosen)).expect("the fight starts");
        let offered = chosen.era_select_enabled();
        let each = if offered { (true, Some(FULL_SUB_HP)) } else { (false, None) };
        let seated: Vec<_> = game.read().players.iter().flatten().map(|p| (p.style.is_some(), p.sub_hp)).collect();
        assert_eq!(seated, vec![each; 2], "{what}: the translation offers styles: {offered}");
    }
}
