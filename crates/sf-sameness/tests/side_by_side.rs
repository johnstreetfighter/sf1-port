//! Side by side (CT6, ADR-0051): the old engine and the lifted engine play
//! the same scripted situations, Ryu against Ken in the 1987 style, and
//! what happens is compared by event. Each situation shows on both what it
//! is written to show, every event one engine shows and the other does not
//! is on the written list with its reason, and the set shows every kind of
//! event. A press taken from one engine, or made harder on it, fails the
//! run by event and frame. They need the ROM set, and skip without it.

use sf_engine::front::PlayerInputs;
use sf_sameness::side_by_side::{failures, intended, off_script, play, situations, Engine, Event, Listed, Parting, Played, Side};

#[test]
fn ryu_and_ken_play_the_same_on_both_engines() {
    let Some(assets) = sf_sameness::assets() else { return };
    let list = intended();
    let mut failed = Vec::new();
    let mut seen = Vec::new();
    let mut presets = std::collections::BTreeSet::new();
    for situation in situations() {
        presets.insert(situation.preset.clone());
        let played = play(&situation, &assets, None).unwrap_or_else(|why| panic!("{why}"));
        assert!(!situation.expect.is_empty(), "{}: it is written to show something", situation.name);
        failed.extend(off_script(&situation, &played));
        failed.extend(failures(&situation.name, &played, &list));
        seen.extend(played.shared.iter().map(|(_, e)| *e));
    }
    assert!(failed.is_empty(), "{failed:#?}");
    for preset in ["faithful_1987", "classic_competitive", "pure_footsies_1987_plus"] {
        assert!(presets.contains(preset), "the set plays under {preset}");
    }
    let shows = |what: &dyn Fn(&Event) -> bool| seen.iter().any(what);
    for side in [Side::P1, Side::P2] {
        assert!(shows(&|e| matches!(e, Event::Damage { on, .. } if *on == side)), "{side:?} takes damage");
        assert!(shows(&|e| matches!(e, Event::Guard { on: Some(on) } if *on == side)), "{side:?} guards");
        assert!(shows(&|e| matches!(e, Event::Hit { on, .. } if *on == side)), "{side:?} is hit");
        assert!(shows(&|e| matches!(e, Event::KnockedOut { on } if *on == side)), "{side:?} is knocked out");
        assert!(shows(&|e| matches!(e, Event::RoundOver { winner: Some(w) } if *w == side)), "{side:?} wins a round");
    }
}

fn the_jab() -> sf_sameness::side_by_side::Situation {
    situations().into_iter().find(|s| s.name == "Ryu's jab hits Ken").expect("the jab's situation")
}

/// The negative control: Ryu's jab taken from the lifted engine alone, the
/// hit it lands is on the old engine only, named with its frame.
#[test]
fn a_press_taken_from_one_engine_fails_by_event_and_frame() {
    let Some(assets) = sf_sameness::assets() else { return };
    fn no_jab(engine: Engine, _: u32, inputs: &mut [PlayerInputs; 2]) {
        if engine == Engine::Lifted {
            inputs[0].buttons = [false; 6];
        }
    }
    let jab = the_jab();
    let played = play(&jab, &assets, Some(no_jab)).expect("it plays");
    let failed = failures(&jab.name, &played, &intended());
    for lost in ["P2 is hit (reaction", "P2 takes 2 damage"] {
        assert!(failed.iter().any(|f| f.contains("frame 105: on the old engine, ") && f.contains(lost)), "{lost}: {failed:#?}");
    }
    assert!(!off_script(&jab, &played).is_empty(), "what it is written to show is not shown by both");
}

/// A changed outcome: the jab made a fierce punch on the lifted engine
/// alone, the damage it does differs, named on each engine.
#[test]
fn damage_changed_on_one_engine_fails_by_event_and_frame() {
    let Some(assets) = sf_sameness::assets() else { return };
    fn fierce(engine: Engine, _: u32, inputs: &mut [PlayerInputs; 2]) {
        if engine == Engine::Lifted && inputs[0].buttons[0] {
            inputs[0].buttons = [false, false, true, false, false, false];
        }
    }
    let jab = the_jab();
    let played = play(&jab, &assets, Some(fierce)).expect("it plays");
    let failed = failures(&jab.name, &played, &intended());
    assert!(failed.iter().any(|f| f.contains("on the old engine, P2 takes 2 damage")), "{failed:#?}");
    assert!(failed.iter().any(|f| f.contains("on the lifted engine, P2 takes") && !f.contains("takes 2 damage")), "{failed:#?}");
}

fn parting(frame: u32, only_on: Engine) -> Parting {
    Parting { situation: "a jab".into(), frame, event: Event::Hit { on: Side::P2, reaction: 0x30 }, only_on }
}

fn listed(frame: u32) -> Listed {
    Listed { situation: "a jab".into(), frame, event: "P2 is hit (reaction 0x30)".into(), only_on: Engine::Old, reason: "a reason".into() }
}

/// A listed parting covers only its own situation, frame, event and
/// engine; one the run does not find is named as stale, with its reason.
#[test]
fn the_list_covers_its_own_partings_and_names_a_stale_one() {
    let played = Played { shared: Vec::new(), partings: vec![parting(105, Engine::Old)] };
    assert!(failures("a jab", &played, &[listed(105)]).is_empty(), "listed");
    let other_frame = failures("a jab", &played, &[listed(106)]);
    assert_eq!(other_frame.len(), 2, "{other_frame:?}");
    assert!(other_frame[0].contains("frame 105: on the old engine, P2 is hit"), "{other_frame:?}");
    assert!(other_frame[1].contains("frame 106: the listed parting is not found") && other_frame[1].contains("a reason"), "{other_frame:?}");
    let other_engine = Played { shared: Vec::new(), partings: vec![parting(105, Engine::Lifted)] };
    assert_eq!(failures("a jab", &other_engine, &[listed(105)]).len(), 2, "another engine");
}

/// A situation both engines cannot play is refused, by its name: one with
/// another fighter, or a preset or fix an engine does not read.
#[test]
fn a_situation_both_engines_cannot_play_is_refused() {
    let Some(assets) = sf_sameness::assets() else { return };
    let refused = |change: &dyn Fn(&mut sf_sameness::side_by_side::Situation), named: &str| {
        let mut situation = situations().remove(0);
        change(&mut situation);
        let why = play(&situation, &assets, None).expect_err("refused");
        assert!(why.contains(&situation.name) && why.contains(named), "{why}");
    };
    refused(&|s| s.fighters = ["Ryu".into(), "Sagat".into()], "Sagat");
    refused(&|s| s.preset = "turbo".into(), "turbo");
    refused(&|s| _ = s.fixes.insert("throws".into(), "on".into()), "the lifted engine: unknown optional fix 'throws'");
}

/// A situation's written events are all it may show: one it is not
/// written to show is named, as is one it does not show.
#[test]
fn an_event_a_situation_is_not_written_to_show_fails_it() {
    let Some(assets) = sf_sameness::assets() else { return };
    let mut lost = situations().into_iter().find(|s| s.name == "Ryu's roundhouse, pressed in his jab, is lost").expect("the lost roundhouse");
    let played = play(&lost, &assets, None).expect("it plays");
    assert!(off_script(&lost, &played).is_empty());
    lost.fixes.insert("recovery_input_buffer".into(), "on".into());
    let kept = play(&lost, &assets, None).expect("it plays");
    let failed = off_script(&lost, &kept);
    assert!(failed.iter().any(|f| f.contains("frame 135: P2 takes 8 damage, which it is not written to show")), "{failed:#?}");
    lost.expect.pop();
    assert!(off_script(&lost, &played).iter().any(|f| f.contains("frame 105: P2 is hit (reaction 0x30), which it is not written to show")));
}
