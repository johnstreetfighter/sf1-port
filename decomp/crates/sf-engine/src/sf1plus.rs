//! The SF1+ rules: the switches sf1-port's configuration keeps beside its
//! toggles, for the styles a fighter can be seated in ([`crate::style`]).
//! Each acts only on a fighter seated in a style, and none of them acts
//! here yet, so none changes the game. The presets set them as sf1-port's
//! do.

use crate::config::Preset;

/// The SF1+ rules of a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sf1PlusRules {
    /// With the balanced roster on, a fighter seated in a style keeps the
    /// 1987 damage of the shoto specials and the Tiger Shot.
    pub classic_1987_special_damage: bool,
    /// The attack inputs made while the fight is frozen, as for a Super, are
    /// kept.
    pub disable_freeze_input_lockout: bool,
    /// Throws by Ryu, Ken or Sagat seated in one of the second game's styles
    /// open no tech window, so they cannot be teched.
    pub untechable_sf2_throws: bool,
    /// With throws on, after a throw by a fighter seated in the SF1+ style or
    /// in one of the second game's styles, the thrower is not pushed away as
    /// the thrown fighter gets up in the corner, so the throws can loop.
    pub allow_corner_throw_loops: bool,
}

// Canonical gameplay schema: explicit tags and exhaustive fields.
crate::canonical::canonical_struct!(Sf1PlusRules, "Sf1PlusRules.v1", {
    classic_1987_special_damage, disable_freeze_input_lockout, untechable_sf2_throws, allow_corner_throw_loops,
});

impl Sf1PlusRules {
    /// The rules `preset` sets: the 1987 damage under Faithful 1987 alone,
    /// and the inputs made while the fight is frozen kept under every other.
    pub const fn for_preset(preset: Preset) -> Self {
        let faithful = matches!(preset, Preset::Faithful1987);
        Self {
            classic_1987_special_damage: faithful,
            disable_freeze_input_lockout: !faithful,
            untechable_sf2_throws: false,
            allow_corner_throw_loops: false,
        }
    }
}
