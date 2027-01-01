//! The five ruleset presets: each sets its optional fixes and the SF1+
//! rules, a preset is read by its key, its name or an old name, choosing
//! one resets them, and a fix changed away from its preset makes it Custom.
//! None of it changes the game with every fix off.

use lifted_engine::config::{MatchConfig, OptionalFixes, Preset};
use lifted_engine::sf1plus::Sf1PlusRules;

/// Which switches a preset turns on, by name.
fn on(fixes: &OptionalFixes) -> Vec<&'static str> {
    let f = fixes;
    [
        ("positive_edge_attacks", f.positive_edge_attacks),
        ("negative_edge_specials", f.negative_edge_specials),
        ("recovery_input_buffer", f.recovery_input_buffer),
        ("lenient_command_trackers", f.lenient_command_trackers),
        ("interruptible_walk_cycle", f.interruptible_walk_cycle),
        ("anytime_jump_attacks", f.anytime_jump_attacks),
        ("fast_prejump_crouch", f.fast_prejump_crouch),
        ("standard_high_low_block", f.standard_high_low_block),
        ("balanced_roster", f.balanced_roster),
        ("true_combos", f.true_combos),
        ("cancels", f.cancels),
        ("throws", f.throws),
        ("chip_death", f.chip_death),
        ("disable_fireball_slowdown", f.disable_fireball_slowdown),
        ("real_second_timer_and_draws", f.real_second_timer_and_draws),
        ("fair_cpu_and_sagat_scaling", f.fair_cpu_and_sagat_scaling),
        ("knockout_before_time_over", f.knockout_before_time_over),
        ("aimed_shurikens", f.aimed_shurikens),
        ("bonus_blocks_pay_in_full", f.bonus_blocks_pay_in_full),
    ]
    .into_iter()
    .filter_map(|(name, on)| on.then_some(name))
    .collect()
}

const CONTROLS: [&str; 8] = [
    "positive_edge_attacks",
    "negative_edge_specials",
    "recovery_input_buffer",
    "lenient_command_trackers",
    "interruptible_walk_cycle",
    "anytime_jump_attacks",
    "fast_prejump_crouch",
    "standard_high_low_block",
];
const MODERN: [&str; 3] = ["disable_fireball_slowdown", "real_second_timer_and_draws", "fair_cpu_and_sagat_scaling"];

#[test]
fn each_preset_sets_the_fixes_it_sets() {
    let classic: Vec<&str> = CONTROLS.iter().chain(&MODERN).copied().collect();
    let mut definitive = classic.clone();
    let after_guards = definitive.iter().position(|f| *f == "standard_high_low_block").expect("the guards") + 1;
    definitive.splice(after_guards..after_guards, ["balanced_roster", "true_combos", "cancels", "throws"]);
    let footsies: Vec<&str> = classic.iter().copied().filter(|f| *f != "lenient_command_trackers").collect();
    for (preset, expected) in [
        (Preset::Faithful1987, Vec::new()),
        (Preset::DefinitiveOverhaul, definitive.clone()),
        (Preset::ClassicCompetitive, classic),
        (Preset::PureFootsies1987Plus, footsies),
        (Preset::Custom, definitive),
    ] {
        let fixes = OptionalFixes::for_preset(preset);
        assert_eq!(on(&fixes), expected, "{preset:?}");
        let faithful = OptionalFixes::faithful();
        let windows = (fixes.recovery_buffer_window, fixes.command_tracker_window, fixes.command_release_grace, fixes.cpu_reaction_delay);
        assert_eq!(windows, (faithful.recovery_buffer_window, faithful.command_tracker_window, faithful.command_release_grace, faithful.cpu_reaction_delay), "{preset:?}'s windows");
        let config = MatchConfig::from_preset(preset);
        assert_eq!((config.preset, config.fixes), (preset, fixes), "{preset:?}");
    }
    assert_eq!(OptionalFixes::for_preset(Preset::Faithful1987), OptionalFixes::faithful());
    assert_eq!(MatchConfig::faithful(), MatchConfig::from_preset(Preset::Faithful1987));
    assert_eq!(MatchConfig::default().preset, Preset::Faithful1987);
}

#[test]
fn each_preset_sets_the_sf1plus_rules_as_sf1_port_does() {
    // The 1987 special damage on under Faithful 1987 alone, the inputs made
    // while the fight is frozen kept under every other, and no untechable
    // throws or corner throw loops under any.
    for (preset, classic_damage, freeze_inputs_kept) in [
        (Preset::Faithful1987, true, false),
        (Preset::DefinitiveOverhaul, false, true),
        (Preset::ClassicCompetitive, false, true),
        (Preset::PureFootsies1987Plus, false, true),
        (Preset::Custom, false, true),
    ] {
        let rules = Sf1PlusRules::for_preset(preset);
        let expected = Sf1PlusRules {
            classic_1987_special_damage: classic_damage,
            disable_freeze_input_lockout: freeze_inputs_kept,
            untechable_sf2_throws: false,
            allow_corner_throw_loops: false,
        };
        assert_eq!(rules, expected, "{preset:?}");
        assert_eq!(MatchConfig::from_preset(preset).sf1plus, rules, "{preset:?}'s match");
    }
    assert_eq!(MatchConfig::default().sf1plus, Sf1PlusRules::for_preset(Preset::Faithful1987), "the default is Faithful 1987's");
}

#[test]
fn a_preset_is_read_by_its_key_its_name_or_an_old_name() {
    for preset in Preset::ALL {
        assert_eq!(Preset::from_name(preset.key()), Ok(preset));
        assert_eq!(Preset::from_name(&preset.name().to_uppercase()), Ok(preset));
    }
    let keys: Vec<&str> = Preset::ALL.iter().map(|p| p.key()).collect();
    assert_eq!(keys, ["definitive_overhaul", "faithful_1987", "classic_competitive", "pure_footsies_1987_plus", "custom"]);
    assert_eq!(Preset::from_name("Pure Footsies (1987+)"), Ok(Preset::PureFootsies1987Plus));
    for old in ["sf1_plus_plus_competitive", "SF1++ Competitive"] {
        assert_eq!(Preset::from_name(old), Ok(Preset::ClassicCompetitive), "{old}");
    }
    assert!(Preset::from_name("turbo").unwrap_err().contains("turbo"));
}

#[test]
fn choosing_a_preset_resets_its_fixes_and_a_fix_changed_away_makes_it_custom() {
    let mut config = MatchConfig::faithful();
    config.set_field_by_name("chip_death", "on").unwrap();
    assert_eq!(config.preset, Preset::Custom, "a fix away from Faithful 1987");
    config.apply_preset(Preset::ClassicCompetitive);
    assert_eq!(config, MatchConfig::from_preset(Preset::ClassicCompetitive), "reset");
    config.set_field_by_name("recovery_input_buffer", "on").unwrap();
    assert_eq!(config.preset, Preset::ClassicCompetitive, "a fix set to its preset's value");
    config.set_field_by_name("recovery_buffer_window", "9").unwrap();
    assert_eq!(config.preset, Preset::Custom, "a window away from its preset");
    config.apply_preset(Preset::Custom);
    assert_eq!(config.fixes.recovery_buffer_window, 9, "choosing Custom keeps the fixes");
    config.set_field_by_name("preset", "Faithful 1987").unwrap();
    assert_eq!(config, MatchConfig::faithful(), "chosen by name");
}

#[test]
fn choosing_a_preset_resets_its_sf1plus_rules_and_one_changed_away_leaves_it_as_it_is() {
    let mut config = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    config.sf1plus.untechable_sf2_throws = true;
    // A fix set to the value it has, so that the preset is checked again
    // with the SF1+ rule away from it.
    config.set_field_by_name("chip_death", "off").unwrap();
    assert_eq!(config.preset, Preset::DefinitiveOverhaul, "an SF1+ rule away from its preset is not a fix away from it");
    config.apply_preset(Preset::Custom);
    assert!(config.sf1plus.untechable_sf2_throws, "choosing Custom keeps them");
    config.apply_preset(Preset::Faithful1987);
    assert_eq!(config, MatchConfig::faithful(), "choosing a preset resets them");
}

#[test]
fn no_fix_s_name_sets_an_sf1plus_rule() {
    let mut config = MatchConfig::faithful();
    for key in ["classic_1987_special_damage", "disable_freeze_input_lockout", "untechable_sf2_throws", "allow_corner_throw_loops"] {
        let refused = config.set_field_by_name(key, "on").unwrap_err();
        assert!(refused.contains(key), "{refused}");
    }
    assert_eq!(config, MatchConfig::faithful(), "refused, they change nothing");
}

#[test]
fn a_fix_set_by_its_setter_away_from_its_preset_makes_it_custom() {
    let buffered = MatchConfig::faithful().with_recovery_input_buffer(true);
    assert_eq!(buffered.preset, Preset::Custom);
    assert_eq!(MatchConfig::from_toml(&buffered.to_toml()), Ok(buffered), "it reads back as written");
    let mut classic = MatchConfig::from_preset(Preset::ClassicCompetitive);
    classic.set_recovery_buffer_window(classic.fixes.recovery_buffer_window);
    assert_eq!(classic.preset, Preset::ClassicCompetitive, "a fix set to its preset's value");
    classic.set_cpu_reaction_delay(20);
    assert_eq!(classic.preset, Preset::Custom, "a window away from its preset");
}

#[test]
fn a_file_names_its_preset_before_its_fixes() {
    let classic = MatchConfig::from_preset(Preset::ClassicCompetitive);
    assert_eq!(MatchConfig::from_toml(&classic.to_toml()), Ok(classic), "it reads what it writes");
    let mut tuned = classic;
    tuned.set_field_by_name("command_tracker_window", "40").unwrap();
    assert_eq!(MatchConfig::from_toml(&tuned.to_toml()), Ok(tuned), "Custom, with its fixes");
    let read = MatchConfig::from_toml("preset = \"sf1_plus_plus_competitive\"\n[fixes]\nchip_death = on\n").unwrap();
    assert_eq!((read.preset, read.fixes.chip_death, read.fixes.positive_edge_attacks), (Preset::Custom, true, true));
    let late = MatchConfig::from_toml("chip_death = on\npreset = \"custom\"\n").unwrap_err();
    assert!(late.contains("line 2") && late.contains("before"), "{late}");
    assert_eq!(MatchConfig::from_toml("").unwrap(), MatchConfig::faithful(), "a file naming none is the 1987 game");
    let custom = MatchConfig::from_toml("preset = \"custom\"\n").unwrap();
    let mut definitive = MatchConfig::from_preset(Preset::Custom);
    definitive.fixes.true_combos = false;
    definitive.fixes.cancels = false;
    definitive.fixes.throws = false;
    assert_eq!(custom, definitive, "a Custom file starts as Definitive Overhaul's fixes, but for true combos, cancels and throws it does not name");
    let named = MatchConfig::from_toml("preset = \"custom\"\ntrue_combos = on\ncancels = on\nthrows = on\n").unwrap();
    assert_eq!(named, MatchConfig::from_preset(Preset::Custom), "true combos, cancels and throws it names");
    let one = MatchConfig::from_toml("preset = \"custom\"\ncancels = on\n").unwrap();
    assert!(one.fixes.cancels && !one.fixes.true_combos, "each it does not name stays off");
    let changed = MatchConfig::from_toml("preset = \"definitive_overhaul\"\nchip_death = on\n").unwrap();
    assert!(changed.preset == Preset::Custom && changed.fixes.true_combos && changed.fixes.cancels && changed.fixes.throws, "a Definitive Overhaul file keeps them, though a fix makes it Custom");
}

#[test]
fn a_file_keeps_the_sf1plus_rules_in_their_own_section() {
    let mut loops = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    loops.sf1plus.allow_corner_throw_loops = true;
    let text = loops.to_toml();
    assert!(text.contains("\n[sf1plus]\n") && text.contains("\nallow_corner_throw_loops = true\n"), "{text}");
    assert_eq!(MatchConfig::from_toml(&text), Ok(loops), "it reads what it writes, under its preset");
    let read = MatchConfig::from_toml("preset = \"classic_competitive\"\n[sf1plus]\nuntechable_sf2_throws = on\nclassic_1987_special_damage = yes\n").unwrap();
    assert_eq!(read.preset, Preset::ClassicCompetitive, "an SF1+ rule away from its preset leaves the preset as it is");
    let expected = Sf1PlusRules {
        classic_1987_special_damage: true,
        disable_freeze_input_lockout: true,
        untechable_sf2_throws: true,
        allow_corner_throw_loops: false,
    };
    assert_eq!(read.sf1plus, expected, "the rules it names, and its preset's for the rest");
    assert_eq!(read.fixes, OptionalFixes::for_preset(Preset::ClassicCompetitive), "and the preset's fixes");
    for preset in Preset::ALL {
        let preset_only = MatchConfig::from_toml(&format!("preset = \"{}\"\n", preset.key())).unwrap();
        assert_eq!(preset_only.sf1plus, Sf1PlusRules::for_preset(preset), "{preset:?}: a file naming none has its preset's");
    }
    for (text, line, why) in [
        ("[sf1plus]\nchip_death = on\n", "line 2:", "a fix is not an SF1+ rule"),
        ("untechable_sf2_throws = on\n", "line 1:", "an SF1+ rule is not a fix"),
        ("[sf1plus]\npreset = \"custom\"\n", "line 2:", "the preset is not an SF1+ rule"),
        ("[sf1plus]\nallow_corner_throw_loops = 3\n", "line 2:", "not a switch's value"),
        ("[sf1plus]\nallow_corner_throw_loops = on\nallow_corner_throw_loops = off\n", "line 3:", "named twice"),
    ] {
        let refused = MatchConfig::from_toml(text).map(|_| ()).expect_err(why);
        assert!(refused.starts_with(line), "{why}, refused at {line} {refused}");
    }
    let late = MatchConfig::from_toml("[sf1plus]\nuntechable_sf2_throws = on\n[fixes]\npreset = \"custom\"\n").unwrap_err();
    assert!(late.starts_with("line 4:") && late.contains("before"), "the preset comes first: {late}");
}
