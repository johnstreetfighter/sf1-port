//! The optional fixes: which are on ([`OptionalFixes`], in the
//! [`MatchConfig`] a game is given). What they keep from frame to frame is
//! the rules' ([`crate::rules::RulesState`]). Most were sf1-port's core
//! toggles. Every one is off by default ([`MatchConfig::faithful`],
//! [`MatchConfig::default`]): then execution is bit-for-bit the 1987 arcade
//! ROM's, as the MAME 0.289 comparisons check. The ruleset presets
//! ([`Preset`]) bundle them, as sf1-port's did. Beside them a match keeps
//! the SF1+ rules ([`crate::sf1plus::Sf1PlusRules`]), which act on a fighter
//! seated in a style alone.

use std::collections::BTreeMap;

/// A switch's value in the file or on the command line: `true`, `1`,
/// `on` or `yes` and their opposites.
fn parse_switch(key: &str, value: &str) -> Result<bool, String> {
    match value {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err(format!("expected boolean for '{key}', got '{value}'")),
    }
}

/// Default window (in 60 Hz frames) before hitstun, blockstun, or attack recovery
/// ends during which [`OptionalFixes::recovery_input_buffer`] retains normal and
/// special attack inputs.
pub const DEFAULT_RECOVERY_BUFFER_WINDOW: u8 = 4;

/// Default total motion window (in 60 Hz frames) for *Hadoken*, *Shoryuken*, and
/// *Tatsumaki Senpukyaku* command trackers when [`OptionalFixes::lenient_command_trackers`]
/// is enabled (original 1987 window is `0x12` = 18 frames).
pub const DEFAULT_COMMAND_TRACKER_WINDOW: u8 = 28;

/// Default directional release grace window (in 60 Hz frames) after releasing the
/// final direction of a completed special command when [`OptionalFixes::lenient_command_trackers`]
/// is enabled (original 1987 grace is 0 frames).
pub const DEFAULT_COMMAND_RELEASE_GRACE: u8 = 8;

/// Default human-like reaction delay (in 60 Hz frames) before the CPU's
/// next decision may answer the player's attack when
/// [`OptionalFixes::fair_cpu_and_sagat_scaling`] is enabled (original
/// 1987 delay is 0 frames / immediate frame-1 input reading).
pub const DEFAULT_CPU_REACTION_DELAY: u8 = 8;

/// The five ruleset presets, each a bundle of the optional fixes as
/// sf1-port's presets set its core toggles. Faithful 1987 has every fix
/// off. Custom is any mix: its own fixes are Definitive Overhaul's, and a
/// fix set away from a preset's value makes the match Custom. No preset turns on
/// the three fixes only sf1-decomp has, or chip death.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preset {
    DefinitiveOverhaul,
    #[default]
    Faithful1987,
    ClassicCompetitive,
    PureFootsies1987Plus,
    Custom,
}

impl Preset {
    pub const ALL: [Preset; 5] = [
        Preset::DefinitiveOverhaul,
        Preset::Faithful1987,
        Preset::ClassicCompetitive,
        Preset::PureFootsies1987Plus,
        Preset::Custom,
    ];

    /// The names Classic Competitive had before it was renamed; a file
    /// naming either still reads as it.
    pub const OLD_CLASSIC_COMPETITIVE_NAMES: [&'static str; 2] =
        ["sf1_plus_plus_competitive", "SF1++ Competitive"];

    /// The key a file names it by.
    pub const fn key(self) -> &'static str {
        match self {
            Preset::DefinitiveOverhaul => "definitive_overhaul",
            Preset::Faithful1987 => "faithful_1987",
            Preset::ClassicCompetitive => "classic_competitive",
            Preset::PureFootsies1987Plus => "pure_footsies_1987_plus",
            Preset::Custom => "custom",
        }
    }

    /// The name a player sees.
    pub const fn name(self) -> &'static str {
        match self {
            Preset::DefinitiveOverhaul => "Definitive Overhaul",
            Preset::Faithful1987 => "Faithful 1987",
            Preset::ClassicCompetitive => "Classic Competitive",
            Preset::PureFootsies1987Plus => "Pure Footsies (1987+)",
            Preset::Custom => "Custom",
        }
    }

    /// A preset by its key, its name or an old name, in any case.
    pub fn from_name(name: &str) -> Result<Self, String> {
        let name = name.trim();
        if Self::OLD_CLASSIC_COMPETITIVE_NAMES.iter().any(|old| old.eq_ignore_ascii_case(name)) {
            return Ok(Preset::ClassicCompetitive);
        }
        Self::ALL
            .into_iter()
            .find(|p| p.key().eq_ignore_ascii_case(name) || p.name().eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("unknown ruleset preset '{name}'"))
    }
}

/// The optional fixes, all off by default.
///
/// Each is checked where the translation takes the 1987 path. When all are
/// `false` ([`OptionalFixes::faithful`], the default),
/// the engine executes the exact 1987 arcade paths with zero diffs against MAME 0.289.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionalFixes {
    /// Trigger normal and special attacks on button press (`F+1`) rather than waiting
    /// for button release, and prevent 255-frame (`0xff`) hold saturation lockouts.
    pub positive_edge_attacks: bool,
    /// Optional sub-fix for `positive_edge_attacks`: also trigger special moves on
    /// button release.
    pub negative_edge_specials: bool,
    /// Retain normal and special attack inputs entered within `recovery_buffer_window`
    /// frames before an attack's recovery or a hit's ends and execute them on the
    /// first actionable frame.
    pub recovery_input_buffer: bool,
    /// Configurable window in frames (`0..=30`, default [`DEFAULT_RECOVERY_BUFFER_WINDOW`] = 4)
    /// for `recovery_input_buffer`.
    pub recovery_buffer_window: u8,
    /// Lenient special command trackers: configurable motion window, directional
    /// release grace window, and diagonal *Shoryuken* shortcuts.
    pub lenient_command_trackers: bool,
    /// Configurable motion window in frames (`1..=60`, default [`DEFAULT_COMMAND_TRACKER_WINDOW`] = 28)
    /// for `lenient_command_trackers`.
    pub command_tracker_window: u8,
    /// Configurable directional release grace window in frames (`0..=30`, default
    /// [`DEFAULT_COMMAND_RELEASE_GRACE`] = 8) for `lenient_command_trackers`.
    pub command_release_grace: u8,
    /// Allow special moves, normal attacks, blocks, crouches, and jumps to interrupt
    /// a walk's locked frames immediately, and suppress the 16-pixel first-frame
    /// backward shift when starting a back walk.
    pub interruptible_walk_cycle: bool,
    /// Allow neutral and directional jump attacks during ascent, apex, or descent
    /// (up to 4 frames before landing).
    pub anytime_jump_attacks: bool,
    /// Sub-fix for `anytime_jump_attacks`: shorten pre-jump crouch startup from
    /// 9 frames (`0..=8`) to 4 frames (`0..=3`).
    pub fast_prejump_crouch: bool,
    /// Unconditional back/down-back guard, low-block vs jump attacks, and the
    /// same guard with the stick to either side.
    pub standard_high_low_block: bool,
    /// Balanced roster: the tuning layer that evens out the 1987 fighters
    /// with numbers only. Its first content is the two rebalance switches it
    /// absorbed, so the game never rebalances twice: the walk's guard and
    /// its specials alike with the stick to either side, and shoto frames
    /// with a blockable single-hit Shoryuken; then rebalanced special
    /// damage, multi-hit knockdown scaling and normalized stage chip damage.
    /// Off, the ROM's own numbers.
    pub balanced_roster: bool,
    /// True combos: a fighter in a ground hit reaction can be hit again, for
    /// the hitstun the attacking move gives, and a guarded attack holds a
    /// person's guard for its blockstun.
    pub true_combos: bool,
    /// Cancels: in the window a cancelable normal opens when it connects,
    /// hit or guarded, a special's command cuts the normal short.
    pub cancels: bool,
    /// Throws: forward or back with a heavy button, close to an opponent who
    /// can be thrown, throws him, unless he techs it in its first frames.
    pub throws: bool,
    /// Sub-fix for `balanced_roster`: allow chip damage to KO at 1 HP
    /// (default `false`).
    pub chip_death: bool,
    /// No slow motion after a projectile's hit that does not end the round.
    pub disable_fireball_slowdown: bool,
    /// 60-frame real-second timer ticks and Sudden Death / Draw decider round
    /// on tied matches.
    pub real_second_timer_and_draws: bool,
    /// CPU input-reading reaction delay, Retsu unblockable fix, and Sagat/Adon
    /// difficulty scaling.
    pub fair_cpu_and_sagat_scaling: bool,
    /// Configurable CPU input-reading reaction delay in frames (`0..=30`, default
    /// [`DEFAULT_CPU_REACTION_DELAY`] = 8) for `fair_cpu_and_sagat_scaling`.
    pub cpu_reaction_delay: u8,
    /// A knock-out on the last tick of TIME is a knock-out, not time over.
    pub knockout_before_time_over: bool,
    /// Geki's shurikens go by how far his opponent is: the steepest to one near,
    /// the flattest to one far.
    pub aimed_shurikens: bool,
    /// The points a stage of blocks shows at its end are the player's, not
    /// only those of one stack.
    pub bonus_blocks_pay_in_full: bool,
}

/// The fixes that came from sf1-port after a Custom file could be saved,
/// by their file keys: Custom starts from Definitive Overhaul, which has
/// them on, so a file that names none of them keeps them off.
const LATER_FIXES: [(&str, fn(&mut OptionalFixes) -> &mut bool); 3] = [
    ("true_combos", |f| &mut f.true_combos),
    ("cancels", |f| &mut f.cancels),
    ("throws", |f| &mut f.throws),
];

// Canonical gameplay schema: explicit tags and exhaustive fields.
crate::canonical::canonical_struct!(OptionalFixes, "OptionalFixes.v7", {
    positive_edge_attacks, negative_edge_specials, recovery_input_buffer, recovery_buffer_window, lenient_command_trackers, command_tracker_window, command_release_grace, interruptible_walk_cycle, anytime_jump_attacks, fast_prejump_crouch, standard_high_low_block, balanced_roster, true_combos, cancels, throws, chip_death, disable_fireball_slowdown, real_second_timer_and_draws, fair_cpu_and_sagat_scaling, cpu_reaction_delay, knockout_before_time_over, aimed_shurikens, bonus_blocks_pay_in_full,
});

crate::canonical::canonical_struct!(AirCorrection, "AirCorrection.v1", { frames, pixels });

impl crate::canonical::Canonical for MatchConfig {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self { preset: _, fixes, sf1plus } = self;
        out.tag("MatchConfig.v6");
        fixes.encode(out);
        sf1plus.encode(out);
    }
}

impl OptionalFixes {
    /// Every fix off: the 1987 game.
    pub const fn faithful() -> Self {
        Self {
            positive_edge_attacks: false,
            negative_edge_specials: false,
            recovery_input_buffer: false,
            recovery_buffer_window: DEFAULT_RECOVERY_BUFFER_WINDOW,
            lenient_command_trackers: false,
            command_tracker_window: DEFAULT_COMMAND_TRACKER_WINDOW,
            command_release_grace: DEFAULT_COMMAND_RELEASE_GRACE,
            interruptible_walk_cycle: false,
            anytime_jump_attacks: false,
            fast_prejump_crouch: false,
            standard_high_low_block: false,
            balanced_roster: false,
            true_combos: false,
            cancels: false,
            throws: false,
            chip_death: false,
            disable_fireball_slowdown: false,
            real_second_timer_and_draws: false,
            fair_cpu_and_sagat_scaling: false,
            cpu_reaction_delay: DEFAULT_CPU_REACTION_DELAY,
            knockout_before_time_over: false,
            aimed_shurikens: false,
            bonus_blocks_pay_in_full: false,
        }
    }
}

impl OptionalFixes {
    /// The fixes `preset` sets. The control fixes (attacks on the press,
    /// specials on the release, the recovery buffer, lenient commands, the
    /// walk left at once, jump attacks at any point, the fast pre-jump and
    /// standard guards) are on in all but Faithful 1987, lenient commands
    /// but in Pure Footsies; so are no fireball slowdown, the real second
    /// timer and the fair CPU. Balanced Roster, true combos, cancels and throws
    /// are on in Definitive Overhaul and Custom. The windows are the defaults in each.
    pub const fn for_preset(preset: Preset) -> Self {
        let off = Self::faithful();
        let (controls, lenient, balanced) = match preset {
            Preset::Faithful1987 => return off,
            Preset::DefinitiveOverhaul | Preset::Custom => (true, true, true),
            Preset::ClassicCompetitive => (true, true, false),
            Preset::PureFootsies1987Plus => (true, false, false),
        };
        Self {
            positive_edge_attacks: controls,
            negative_edge_specials: controls,
            recovery_input_buffer: controls,
            lenient_command_trackers: lenient,
            interruptible_walk_cycle: controls,
            anytime_jump_attacks: controls,
            fast_prejump_crouch: controls,
            standard_high_low_block: controls,
            balanced_roster: balanced,
            true_combos: balanced,
            cancels: balanced,
            throws: balanced,
            disable_fireball_slowdown: controls,
            real_second_timer_and_draws: controls,
            fair_cpu_and_sagat_scaling: controls,
            ..off
        }
    }
}

impl Default for OptionalFixes {
    fn default() -> Self {
        Self::faithful()
    }
}

/// Session-level match configuration: the [`OptionalFixes`] and the SF1+
/// rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchConfig {
    /// The preset the match's fixes were chosen by, or Custom. It names
    /// them and changes nothing of the game itself: the hash takes the
    /// fixes and the SF1+ rules alone.
    pub preset: Preset,
    pub fixes: OptionalFixes,
    /// The SF1+ rules, which act on a fighter seated in a style alone.
    pub sf1plus: crate::sf1plus::Sf1PlusRules,
}

impl Default for MatchConfig {
    /// Every fix off ([`MatchConfig::faithful`]).
    fn default() -> Self {
        Self::faithful()
    }
}

impl MatchConfig {
    /// The 1987 game: every fix `false`, and the SF1+ rules Faithful
    /// 1987's.
    pub const fn faithful() -> Self {
        Self::from_preset(Preset::Faithful1987)
    }

    /// The match `preset` sets.
    pub const fn from_preset(preset: Preset) -> Self {
        Self { preset, fixes: OptionalFixes::for_preset(preset), sf1plus: crate::sf1plus::Sf1PlusRules::for_preset(preset) }
    }

    /// Choose `preset`: its fixes and SF1+ rules are set, but Custom's,
    /// which keeps them as they are.
    pub fn apply_preset(&mut self, preset: Preset) {
        self.preset = preset;
        if preset != Preset::Custom {
            self.fixes = OptionalFixes::for_preset(preset);
            self.sf1plus = crate::sf1plus::Sf1PlusRules::for_preset(preset);
        }
    }

    /// The match is Custom once its fixes are not its preset's.
    fn sync_preset(&mut self) {
        if self.preset != Preset::Custom && self.fixes != OptionalFixes::for_preset(self.preset) {
            self.preset = Preset::Custom;
        }
    }

    /// Builder: override `positive_edge_attacks`.
    pub fn with_positive_edge_attacks(mut self, enabled: bool) -> Self {
        self.set_positive_edge_attacks(enabled);
        self
    }

    /// Builder: override `negative_edge_specials`.
    pub fn with_negative_edge_specials(mut self, enabled: bool) -> Self {
        self.set_negative_edge_specials(enabled);
        self
    }

    /// Builder: override `recovery_input_buffer`.
    pub fn with_recovery_input_buffer(mut self, enabled: bool) -> Self {
        self.set_recovery_input_buffer(enabled);
        self
    }

    /// Builder: override `recovery_buffer_window`.
    pub fn with_recovery_buffer_window(mut self, window: u8) -> Self {
        self.set_recovery_buffer_window(window);
        self
    }

    /// Set `positive_edge_attacks`.
    pub fn set_positive_edge_attacks(&mut self, enabled: bool) {
        self.fixes.positive_edge_attacks = enabled;
        self.sync_preset();
    }

    /// Set `negative_edge_specials`.
    pub fn set_negative_edge_specials(&mut self, enabled: bool) {
        self.fixes.negative_edge_specials = enabled;
        self.sync_preset();
    }

    /// Set `recovery_input_buffer`.
    pub fn set_recovery_input_buffer(&mut self, enabled: bool) {
        self.fixes.recovery_input_buffer = enabled;
        self.sync_preset();
    }

    /// Set `recovery_buffer_window` (`0..=30`).
    pub fn set_recovery_buffer_window(&mut self, window: u8) {
        self.fixes.recovery_buffer_window = window.min(30);
        self.sync_preset();
    }

    /// Builder: override `lenient_command_trackers`.
    pub fn with_lenient_command_trackers(mut self, enabled: bool) -> Self {
        self.set_lenient_command_trackers(enabled);
        self
    }

    /// Builder: override `command_tracker_window`.
    pub fn with_command_tracker_window(mut self, window: u8) -> Self {
        self.set_command_tracker_window(window);
        self
    }

    /// Builder: override `command_release_grace`.
    pub fn with_command_release_grace(mut self, grace: u8) -> Self {
        self.set_command_release_grace(grace);
        self
    }

    /// Builder: override `interruptible_walk_cycle`.
    pub fn with_interruptible_walk_cycle(mut self, enabled: bool) -> Self {
        self.set_interruptible_walk_cycle(enabled);
        self
    }

    /// Builder: override `anytime_jump_attacks`.
    pub fn with_anytime_jump_attacks(mut self, enabled: bool) -> Self {
        self.set_anytime_jump_attacks(enabled);
        self
    }

    /// Builder: override `fast_prejump_crouch`.
    pub fn with_fast_prejump_crouch(mut self, enabled: bool) -> Self {
        self.set_fast_prejump_crouch(enabled);
        self
    }

    /// Builder: override `standard_high_low_block`.
    pub fn with_standard_high_low_block(mut self, enabled: bool) -> Self {
        self.set_standard_high_low_block(enabled);
        self
    }

    /// Builder: override `balanced_roster`.
    pub fn with_balanced_roster(mut self, enabled: bool) -> Self {
        self.set_balanced_roster(enabled);
        self
    }

    /// Set `lenient_command_trackers`.
    pub fn set_lenient_command_trackers(&mut self, enabled: bool) {
        self.fixes.lenient_command_trackers = enabled;
        self.sync_preset();
    }

    /// Set `command_tracker_window` (`1..=60`).
    pub fn set_command_tracker_window(&mut self, window: u8) {
        self.fixes.command_tracker_window = window.clamp(1, 60);
        self.sync_preset();
    }

    /// Set `command_release_grace` (`0..=30`).
    pub fn set_command_release_grace(&mut self, grace: u8) {
        self.fixes.command_release_grace = grace.min(30);
        self.sync_preset();
    }

    /// Set `interruptible_walk_cycle`.
    pub fn set_interruptible_walk_cycle(&mut self, enabled: bool) {
        self.fixes.interruptible_walk_cycle = enabled;
        self.sync_preset();
    }

    /// Set `anytime_jump_attacks`.
    pub fn set_anytime_jump_attacks(&mut self, enabled: bool) {
        self.fixes.anytime_jump_attacks = enabled;
        self.sync_preset();
    }

    /// Set `fast_prejump_crouch`.
    pub fn set_fast_prejump_crouch(&mut self, enabled: bool) {
        self.fixes.fast_prejump_crouch = enabled;
        self.sync_preset();
    }

    /// Set `standard_high_low_block`.
    pub fn set_standard_high_low_block(&mut self, enabled: bool) {
        self.fixes.standard_high_low_block = enabled;
        self.sync_preset();
    }

    /// Set `balanced_roster`.
    pub fn set_balanced_roster(&mut self, enabled: bool) {
        self.fixes.balanced_roster = enabled;
        self.sync_preset();
    }

    /// Builder: override `true_combos`.
    pub fn with_true_combos(mut self, enabled: bool) -> Self {
        self.set_true_combos(enabled);
        self
    }

    /// Set `true_combos`.
    pub fn set_true_combos(&mut self, enabled: bool) {
        self.fixes.true_combos = enabled;
        self.sync_preset();
    }

    /// Builder: override `throws`.
    pub fn with_throws(mut self, enabled: bool) -> Self {
        self.set_throws(enabled);
        self
    }

    /// Set `throws`.
    pub fn set_throws(&mut self, enabled: bool) {
        self.fixes.throws = enabled;
        self.sync_preset();
    }

    /// Builder: override `cancels`.
    pub fn with_cancels(mut self, enabled: bool) -> Self {
        self.set_cancels(enabled);
        self
    }

    /// Set `cancels`.
    pub fn set_cancels(&mut self, enabled: bool) {
        self.fixes.cancels = enabled;
        self.sync_preset();
    }

    /// Builder: override `chip_death`.
    pub fn with_chip_death(mut self, enabled: bool) -> Self {
        self.set_chip_death(enabled);
        self
    }

    /// Builder: override `disable_fireball_slowdown`.
    pub fn with_disable_fireball_slowdown(mut self, enabled: bool) -> Self {
        self.set_disable_fireball_slowdown(enabled);
        self
    }

    /// Builder: override `real_second_timer_and_draws`.
    pub fn with_real_second_timer_and_draws(mut self, enabled: bool) -> Self {
        self.set_real_second_timer_and_draws(enabled);
        self
    }

    /// Builder: override `fair_cpu_and_sagat_scaling`.
    pub fn with_fair_cpu_and_sagat_scaling(mut self, enabled: bool) -> Self {
        self.set_fair_cpu_and_sagat_scaling(enabled);
        self
    }

    /// Builder: override `cpu_reaction_delay` (`0..=30`).
    pub fn with_cpu_reaction_delay(mut self, delay: u8) -> Self {
        self.set_cpu_reaction_delay(delay);
        self
    }

    /// Builder: override `knockout_before_time_over`.
    pub fn with_knockout_before_time_over(mut self, enabled: bool) -> Self {
        self.set_knockout_before_time_over(enabled);
        self
    }

    /// Builder: override `aimed_shurikens`.
    pub fn with_aimed_shurikens(mut self, enabled: bool) -> Self {
        self.set_aimed_shurikens(enabled);
        self
    }

    /// Builder: override `bonus_blocks_pay_in_full`.
    pub fn with_bonus_blocks_pay_in_full(mut self, enabled: bool) -> Self {
        self.set_bonus_blocks_pay_in_full(enabled);
        self
    }

    /// Set `chip_death`.
    pub fn set_chip_death(&mut self, enabled: bool) {
        self.fixes.chip_death = enabled;
        self.sync_preset();
    }

    /// Set `disable_fireball_slowdown`.
    pub fn set_disable_fireball_slowdown(&mut self, enabled: bool) {
        self.fixes.disable_fireball_slowdown = enabled;
        self.sync_preset();
    }

    /// Set `real_second_timer_and_draws`.
    pub fn set_real_second_timer_and_draws(&mut self, enabled: bool) {
        self.fixes.real_second_timer_and_draws = enabled;
        self.sync_preset();
    }

    /// Set `fair_cpu_and_sagat_scaling`.
    pub fn set_fair_cpu_and_sagat_scaling(&mut self, enabled: bool) {
        self.fixes.fair_cpu_and_sagat_scaling = enabled;
        self.sync_preset();
    }

    /// Set `cpu_reaction_delay` (`0..=30`).
    pub fn set_cpu_reaction_delay(&mut self, delay: u8) {
        self.fixes.cpu_reaction_delay = delay.min(30);
        self.sync_preset();
    }

    /// Set `knockout_before_time_over`.
    pub fn set_knockout_before_time_over(&mut self, enabled: bool) {
        self.fixes.knockout_before_time_over = enabled;
        self.sync_preset();
    }

    /// Set `aimed_shurikens`.
    pub fn set_aimed_shurikens(&mut self, enabled: bool) {
        self.fixes.aimed_shurikens = enabled;
        self.sync_preset();
    }

    /// Set `bonus_blocks_pay_in_full`.
    pub fn set_bonus_blocks_pay_in_full(&mut self, enabled: bool) {
        self.fixes.bonus_blocks_pay_in_full = enabled;
        self.sync_preset();
    }

    /// Set a named fix or parameter (`key = value`).
    pub fn set_field_by_name(&mut self, key: &str, value: &str) -> Result<(), String> {
        let k = key.trim();
        let v = value.trim();
        let parse_bool = |s: &str| parse_switch(k, s);
        if k == "preset" {
            self.apply_preset(Preset::from_name(v.trim_matches('"'))?);
            return Ok(());
        }
        match k {
            "positive_edge_attacks" => self.fixes.positive_edge_attacks = parse_bool(v)?,
            "negative_edge_specials" => self.fixes.negative_edge_specials = parse_bool(v)?,
            "recovery_input_buffer" => self.fixes.recovery_input_buffer = parse_bool(v)?,
            "recovery_buffer_window" => {
                let w: u8 = v
                    .parse()
                    .map_err(|_| format!("expected u8 integer for '{k}', got '{v}'"))?;
                if w > 30 {
                    return Err(format!(
                        "recovery_buffer_window must be in 0..=30 frames, got {w}"
                    ));
                }
                self.fixes.recovery_buffer_window = w;
            }
            "lenient_command_trackers" => self.fixes.lenient_command_trackers = parse_bool(v)?,
            "command_tracker_window" => {
                let w: u8 = v
                    .parse()
                    .map_err(|_| format!("expected u8 integer for '{k}', got '{v}'"))?;
                if !(1..=60).contains(&w) {
                    return Err(format!(
                        "command_tracker_window must be in 1..=60 frames, got {w}"
                    ));
                }
                self.fixes.command_tracker_window = w;
            }
            "command_release_grace" => {
                let g: u8 = v
                    .parse()
                    .map_err(|_| format!("expected u8 integer for '{k}', got '{v}'"))?;
                if g > 30 {
                    return Err(format!(
                        "command_release_grace must be in 0..=30 frames, got {g}"
                    ));
                }
                self.fixes.command_release_grace = g;
            }
            "interruptible_walk_cycle" => self.fixes.interruptible_walk_cycle = parse_bool(v)?,
            "anytime_jump_attacks" => self.fixes.anytime_jump_attacks = parse_bool(v)?,
            "fast_prejump_crouch" => self.fixes.fast_prejump_crouch = parse_bool(v)?,
            "standard_high_low_block" => self.fixes.standard_high_low_block = parse_bool(v)?,
            "balanced_roster" => self.fixes.balanced_roster = parse_bool(v)?,
            "true_combos" => self.fixes.true_combos = parse_bool(v)?,
            "cancels" => self.fixes.cancels = parse_bool(v)?,
            "throws" => self.fixes.throws = parse_bool(v)?,
            "chip_death" => self.fixes.chip_death = parse_bool(v)?,
            "disable_fireball_slowdown" => self.fixes.disable_fireball_slowdown = parse_bool(v)?,
            "real_second_timer_and_draws" => {
                self.fixes.real_second_timer_and_draws = parse_bool(v)?
            }
            "fair_cpu_and_sagat_scaling" => {
                self.fixes.fair_cpu_and_sagat_scaling = parse_bool(v)?
            }
            "cpu_reaction_delay" => {
                let d: u8 = v
                    .parse()
                    .map_err(|_| format!("expected u8 integer for '{k}', got '{v}'"))?;
                if d > 30 {
                    return Err(format!(
                        "cpu_reaction_delay must be in 0..=30 frames, got {d}"
                    ));
                }
                self.fixes.cpu_reaction_delay = d;
            }
            "knockout_before_time_over" => self.fixes.knockout_before_time_over = parse_bool(v)?,
            "aimed_shurikens" => self.fixes.aimed_shurikens = parse_bool(v)?,
            "bonus_blocks_pay_in_full" => self.fixes.bonus_blocks_pay_in_full = parse_bool(v)?,
            _ => return Err(format!("unknown optional fix '{k}'")),
        }
        self.sync_preset();
        Ok(())
    }

    /// Serialize this [`MatchConfig`] to TOML text.
    pub fn to_toml(&self) -> String {
        let t = &self.fixes;
        let crate::sf1plus::Sf1PlusRules {
            classic_1987_special_damage,
            disable_freeze_input_lockout,
            untechable_sf2_throws,
            allow_corner_throw_loops,
        } = self.sf1plus;
        format!(
            "# sf1-decomp match configuration: the preset, the optional fixes (all off is the 1987 game) and the SF1+ rules\n\
             preset = \"{}\"\n\
             [fixes]\n\
             positive_edge_attacks = {}\n\
             negative_edge_specials = {}\n\
             recovery_input_buffer = {}\n\
             recovery_buffer_window = {}\n\
             lenient_command_trackers = {}\n\
             command_tracker_window = {}\n\
             command_release_grace = {}\n\
             interruptible_walk_cycle = {}\n\
             anytime_jump_attacks = {}\n\
             fast_prejump_crouch = {}\n\
             standard_high_low_block = {}\n\
             balanced_roster = {}\n\
             true_combos = {}\n\
             cancels = {}\n\
             throws = {}\n\
             chip_death = {}\n\
             disable_fireball_slowdown = {}\n\
             real_second_timer_and_draws = {}\n\
             fair_cpu_and_sagat_scaling = {}\n\
             cpu_reaction_delay = {}\n\
             knockout_before_time_over = {}\n\
             aimed_shurikens = {}\n\
             bonus_blocks_pay_in_full = {}\n\
             [sf1plus]\n\
             classic_1987_special_damage = {}\n\
             disable_freeze_input_lockout = {}\n\
             untechable_sf2_throws = {}\n\
             allow_corner_throw_loops = {}\n\
             ",
            self.preset.key(),
            t.positive_edge_attacks,
            t.negative_edge_specials,
            t.recovery_input_buffer,
            t.recovery_buffer_window,
            t.lenient_command_trackers,
            t.command_tracker_window,
            t.command_release_grace,
            t.interruptible_walk_cycle,
            t.anytime_jump_attacks,
            t.fast_prejump_crouch,
            t.standard_high_low_block,
            t.balanced_roster,
            t.true_combos,
            t.cancels,
            t.throws,
            t.chip_death,
            t.disable_fireball_slowdown,
            t.real_second_timer_and_draws,
            t.fair_cpu_and_sagat_scaling,
            t.cpu_reaction_delay,
            t.knockout_before_time_over,
            t.aimed_shurikens,
            t.bonus_blocks_pay_in_full,
            classic_1987_special_damage,
            disable_freeze_input_lockout,
            untechable_sf2_throws,
            allow_corner_throw_loops,
        )
    }

    /// Parse a [`MatchConfig`] from TOML text: every fix starts off and the
    /// SF1+ rules as Faithful 1987's, a `preset` key before any other starts
    /// them as that preset sets them (Custom as Definitive Overhaul), the
    /// `[fixes]` keys (or keys before any section) set the fixes, and the
    /// `[sf1plus]` keys the SF1+ rules, of which the preset is not one.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let mut section: Option<String> = None;
        let mut seen_keys = BTreeMap::new();
        let mut config = Self::faithful();
        let mut named = Preset::Faithful1987;
        for (idx, raw_line) in text.lines().enumerate() {
            let line_num = idx + 1;
            let without_comment = match raw_line.find('#') {
                Some(pos) => &raw_line[..pos],
                None => raw_line,
            };
            let line = without_comment.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let sec = line[1..line.len() - 1].trim().to_string();
                if sec != "fixes" && sec != "sf1plus" {
                    return Err(format!("line {line_num}: unknown section '[{sec}]'"));
                }
                section = Some(sec);
                continue;
            }
            let Some((raw_lhs, raw_rhs)) = line.split_once('=') else {
                return Err(format!(
                    "line {line_num}: expected 'key = value', got '{line}'"
                ));
            };
            let lhs = raw_lhs.trim();
            let rhs = raw_rhs.trim();
            if let Some(prev_line) = seen_keys.insert((section.clone(), lhs.to_string()), line_num)
            {
                return Err(format!(
                    "line {line_num}: duplicate key '{lhs}' (first defined on line {prev_line})"
                ));
            }
            if section.as_deref() == Some("sf1plus") {
                config.set_sf1plus_rule(lhs, rhs).map_err(|e| format!("line {line_num}: {e}"))?;
            } else if lhs == "preset" {
                if seen_keys.len() > 1 {
                    return Err(format!("line {line_num}: the preset must come before every other key"));
                }
                let preset = Preset::from_name(rhs.trim_matches('"')).map_err(|e| format!("line {line_num}: {e}"))?;
                config = Self::from_preset(preset);
                named = preset;
            } else {
                config.set_field_by_name(lhs, rhs).map_err(|e| format!("line {line_num}: {e}"))?;
            }
        }
        // A Custom file saved before a fix came from sf1-port does not name
        // it, and must not gain it.
        if named == Preset::Custom {
            for (key, fix) in LATER_FIXES {
                if !seen_keys.keys().any(|(_, seen)| seen == key) {
                    *fix(&mut config.fixes) = false;
                }
            }
        }
        Ok(config)
    }

    /// Set the SF1+ rule named `key` from the file. Not a fix, it leaves the
    /// preset as it is.
    fn set_sf1plus_rule(&mut self, key: &str, value: &str) -> Result<(), String> {
        let rules = &mut self.sf1plus;
        let rule = match key {
            "classic_1987_special_damage" => &mut rules.classic_1987_special_damage,
            "disable_freeze_input_lockout" => &mut rules.disable_freeze_input_lockout,
            "untechable_sf2_throws" => &mut rules.untechable_sf2_throws,
            "allow_corner_throw_loops" => &mut rules.allow_corner_throw_loops,
            _ => return Err(format!("unknown SF1+ rule '{key}'")),
        };
        *rule = parse_switch(key, value)?;
        Ok(())
    }

    /// Compact single-line summary of the fixes.
    pub fn summary(&self) -> String {
        let t = &self.fixes;
        format!(
            "positive_edge={} neg_edge_specials={} recovery_buffer={}({}f) lenient_cmd={}({}f/{}f) walk_cancel={} air_atk={}(fast_jump={}) std_block={} balanced_roster={}(chip_ko={}) true_combos={} cancels={} throws={} no_fb_slow={} real_timer={} fair_cpu={}({}f) ko_first={} aimed_shurikens={} blocks_pay={}",
            t.positive_edge_attacks,
            t.negative_edge_specials,
            t.recovery_input_buffer,
            t.recovery_buffer_window,
            t.lenient_command_trackers,
            t.command_tracker_window,
            t.command_release_grace,
            t.interruptible_walk_cycle,
            t.anytime_jump_attacks,
            t.fast_prejump_crouch,
            t.standard_high_low_block,
            t.balanced_roster,
            t.chip_death,
            t.true_combos,
            t.cancels,
            t.throws,
            t.disable_fireball_slowdown,
            t.real_second_timer_and_draws,
            t.fair_cpu_and_sagat_scaling,
            t.cpu_reaction_delay,
            t.knockout_before_time_over,
            t.aimed_shurikens,
            t.bonus_blocks_pay_in_full,
        )
    }
}

/// Pixels a jump attack is still to be moved down (or up, below 0), spread
/// over the frames left for them ([`OptionalFixes::anytime_jump_attacks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AirCorrection {
    pub frames: u8,
    pub pixels: i16,
}

impl AirCorrection {
    /// A frame's part of what is left. There must be a frame left.
    pub(crate) fn step(&mut self) -> i16 {
        let step = self.pixels / i16::from(self.frames);
        self.pixels -= step;
        self.frames -= 1;
        step
    }
}
