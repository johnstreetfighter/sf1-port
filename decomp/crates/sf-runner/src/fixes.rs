//! The optional fixes a player can switch on, by
//! the engine's own names ([`sf_engine::config::OptionalFixes`]). All are off
//! by default, and with all off the game is the faithful 1987 game. Each
//! fix's quirk is in docs/optional-fixes.md.

use sf_engine::config::{MatchConfig, OptionalFixes};

/// A switch: its name, and the fix it only works with (a sub-fix).
pub struct Switch {
    pub name: &'static str,
    pub needs: Option<&'static str>,
    get: fn(&OptionalFixes) -> bool,
}

/// A fix's setting: its name and the fix it tunes.
pub struct Setting {
    pub name: &'static str,
    pub of: &'static str,
    get: fn(&OptionalFixes) -> u8,
}

/// Every switch, in the config file's order.
pub const SWITCHES: &[Switch] = &[
    Switch { name: "positive_edge_attacks", needs: None, get: |t| t.positive_edge_attacks },
    Switch { name: "negative_edge_specials", needs: Some("positive_edge_attacks"), get: |t| t.negative_edge_specials },
    Switch { name: "recovery_input_buffer", needs: None, get: |t| t.recovery_input_buffer },
    Switch { name: "lenient_command_trackers", needs: None, get: |t| t.lenient_command_trackers },
    Switch { name: "interruptible_walk_cycle", needs: None, get: |t| t.interruptible_walk_cycle },
    Switch { name: "anytime_jump_attacks", needs: None, get: |t| t.anytime_jump_attacks },
    Switch { name: "fast_prejump_crouch", needs: Some("anytime_jump_attacks"), get: |t| t.fast_prejump_crouch },
    Switch { name: "standard_high_low_block", needs: None, get: |t| t.standard_high_low_block },
    Switch { name: "balanced_roster", needs: None, get: |t| t.balanced_roster },
    Switch { name: "chip_death", needs: Some("balanced_roster"), get: |t| t.chip_death },
    Switch { name: "true_combos", needs: None, get: |t| t.true_combos },
    Switch { name: "cancels", needs: None, get: |t| t.cancels },
    Switch { name: "throws", needs: None, get: |t| t.throws },
    Switch { name: "disable_fireball_slowdown", needs: None, get: |t| t.disable_fireball_slowdown },
    Switch { name: "real_second_timer_and_draws", needs: None, get: |t| t.real_second_timer_and_draws },
    Switch { name: "fair_cpu_and_sagat_scaling", needs: None, get: |t| t.fair_cpu_and_sagat_scaling },
    Switch { name: "knockout_before_time_over", needs: None, get: |t| t.knockout_before_time_over },
    Switch { name: "aimed_shurikens", needs: None, get: |t| t.aimed_shurikens },
    Switch { name: "bonus_blocks_pay_in_full", needs: None, get: |t| t.bonus_blocks_pay_in_full },
];

/// Every setting, in the config file's order.
pub const SETTINGS: &[Setting] = &[
    Setting { name: "recovery_buffer_window", of: "recovery_input_buffer", get: |t| t.recovery_buffer_window },
    Setting { name: "command_tracker_window", of: "lenient_command_trackers", get: |t| t.command_tracker_window },
    Setting { name: "command_release_grace", of: "lenient_command_trackers", get: |t| t.command_release_grace },
    Setting { name: "cpu_reaction_delay", of: "fair_cpu_and_sagat_scaling", get: |t| t.cpu_reaction_delay },
];

/// Set one fix or setting by name. A switch's value is `true` or `false`
/// (also `on`/`off`, `yes`/`no`, `1`/`0`); a setting's is a number of frames
/// in its range.
pub fn set(config: &mut MatchConfig, name: &str, value: &str) -> Result<(), String> {
    if !SWITCHES.iter().any(|s| s.name == name) && !SETTINGS.iter().any(|s| s.name == name) {
        return Err(format!("unknown fix \"{name}\" (the fixes are listed in docs/optional-fixes.md)"));
    }
    config.set_field_by_name(name, value)
}

/// Refuse a sub-fix switched on without the fix it works with: it would do
/// nothing.
pub fn check(config: &MatchConfig) -> Result<(), String> {
    for s in SWITCHES {
        if let Some(parent) = s.needs {
            let parent_on = SWITCHES.iter().any(|p| p.name == parent && (p.get)(&config.fixes));
            if (s.get)(&config.fixes) && !parent_on {
                return Err(format!("{} works only with {parent} on", s.name));
            }
        }
    }
    Ok(())
}

/// The switches that are on, with the settings of those fixes that differ
/// from their defaults, for a line at start-up ("" when the game is the
/// faithful game).
pub fn describe(config: &MatchConfig) -> String {
    let defaults = OptionalFixes::faithful();
    let mut parts = Vec::new();
    for s in SWITCHES.iter().filter(|s| (s.get)(&config.fixes)) {
        let mut part = s.name.to_owned();
        for setting in SETTINGS.iter().filter(|x| x.of == s.name) {
            let v = (setting.get)(&config.fixes);
            if v != (setting.get)(&defaults) {
                part += &format!(" ({} {v})", setting.name);
            }
        }
        parts.push(part);
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_engine_fix_is_a_named_one_and_all_are_off_by_default() {
        let config = MatchConfig::default();
        assert_eq!(config, MatchConfig::faithful());
        for s in SWITCHES {
            assert!(!(s.get)(&config.fixes), "{} is off by default", s.name);
        }
        assert_eq!(describe(&config), "");
        // The engine's text form names exactly these fields, after the
        // preset, which names a bundle of them and is not one, and before
        // the SF1+ rules, which are not fixes of the 1987 game.
        let text = config.to_toml();
        let (fixes, _) = text.split_once("[sf1plus]").expect("the SF1+ rules follow the fixes");
        let keys: Vec<&str> = fixes
            .lines()
            .filter_map(|l| l.split_once(" = ").map(|(k, _)| k.trim()))
            .filter(|k| *k != "preset")
            .collect();
        let ours: Vec<&str> = SWITCHES.iter().map(|s| s.name).chain(SETTINGS.iter().map(|s| s.name)).collect();
        let mut a = keys.clone();
        let mut b = ours.clone();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
    }

    #[test]
    fn fixes_are_set_by_name_and_sub_fixes_need_their_parent() {
        let mut config = MatchConfig::default();
        set(&mut config, "chip_death", "true").unwrap();
        assert_eq!(check(&config).unwrap_err(), "chip_death works only with balanced_roster on");
        set(&mut config, "balanced_roster", "on").unwrap();
        check(&config).unwrap();
        set(&mut config, "fair_cpu_and_sagat_scaling", "true").unwrap();
        set(&mut config, "cpu_reaction_delay", "12").unwrap();
        assert_eq!(
            describe(&config),
            "balanced_roster, chip_death, fair_cpu_and_sagat_scaling (cpu_reaction_delay 12)"
        );
        assert!(set(&mut config, "cpu_reaction_delay", "31").unwrap_err().contains("0..=30"));
        assert!(set(&mut config, "faster_game", "true").unwrap_err().contains("unknown fix"));
        assert!(set(&mut config, "balanced_roster", "maybe").is_err());
    }
}
