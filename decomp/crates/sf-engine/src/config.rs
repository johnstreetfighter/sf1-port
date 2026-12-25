//! The optional fixes: which are on ([`OptionalFixes`], in the
//! [`MatchConfig`] a game is given), and what they keep from frame to frame
//! ([`FixState`]). Most were sf1-port's core toggles. Every one is
//! off by default ([`MatchConfig::faithful`], [`MatchConfig::default`]): then
//! execution is bit-for-bit the 1987 arcade ROM's, as the MAME 0.289
//! comparisons check. sf1-port's ruleset presets, which only bundled these,
//! were removed with the expanded content.

use std::collections::BTreeMap;

use crate::fighters::player::Button;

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
    /// Balanced roster: the tuning layer that evens out
    /// the 1987 fighters with numbers only. Its first content is the two rebalance
    /// switches it absorbed, so the game never rebalances twice: symmetric P1/P2
    /// forward-punch priority and shoto frames with a blockable single-hit
    /// Shoryuken, and rebalanced special damage, multi-hit
    /// knockdown scaling and normalized stage chip damage. Off, the
    /// ROM's own numbers.
    pub balanced_roster: bool,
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

// Canonical gameplay schema: explicit tags and exhaustive fields.
crate::canonical::canonical_struct!(OptionalFixes, "OptionalFixes.v4", {
    positive_edge_attacks, negative_edge_specials, recovery_input_buffer, recovery_buffer_window, lenient_command_trackers, command_tracker_window, command_release_grace, interruptible_walk_cycle, anytime_jump_attacks, fast_prejump_crouch, standard_high_low_block, balanced_roster, chip_death, disable_fireball_slowdown, real_second_timer_and_draws, fair_cpu_and_sagat_scaling, cpu_reaction_delay, knockout_before_time_over, aimed_shurikens, bonus_blocks_pay_in_full,
});

crate::canonical::canonical_struct!(KeptButton, "KeptButton.v1", {
    punch, kick, held, commands_done, age,
});
crate::canonical::canonical_struct!(AirCorrection, "AirCorrection.v1", { frames, pixels });

impl crate::canonical::Canonical for MatchConfig {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self { fixes } = self;
        out.tag("MatchConfig.v5");
        fixes.encode(out);
    }
}

impl crate::canonical::Canonical for FixState {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self {
            neg_edge_latch, recovery_buffer, tracker_release_age, dp_connected,
            human_attack_frames, air_corrections,
        } = self;
        out.tag("FixState.v1");
        neg_edge_latch.encode(out);
        recovery_buffer.encode(out);
        tracker_release_age.encode(out);
        dp_connected.encode(out);
        human_attack_frames.encode(out);
        air_corrections.encode(out);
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

impl Default for OptionalFixes {
    fn default() -> Self {
        Self::faithful()
    }
}

/// Session-level match configuration: the [`OptionalFixes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchConfig {
    pub fixes: OptionalFixes,
}

impl Default for MatchConfig {
    /// Every fix off ([`MatchConfig::faithful`]).
    fn default() -> Self {
        Self::faithful()
    }
}

impl MatchConfig {
    /// The 1987 game: every fix `false`.
    pub const fn faithful() -> Self {
        Self { fixes: OptionalFixes::faithful() }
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
    }

    /// Set `negative_edge_specials`.
    pub fn set_negative_edge_specials(&mut self, enabled: bool) {
        self.fixes.negative_edge_specials = enabled;
    }

    /// Set `recovery_input_buffer`.
    pub fn set_recovery_input_buffer(&mut self, enabled: bool) {
        self.fixes.recovery_input_buffer = enabled;
    }

    /// Set `recovery_buffer_window` (`0..=30`).
    pub fn set_recovery_buffer_window(&mut self, window: u8) {
        self.fixes.recovery_buffer_window = window.min(30);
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
    }

    /// Set `command_tracker_window` (`1..=60`).
    pub fn set_command_tracker_window(&mut self, window: u8) {
        self.fixes.command_tracker_window = window.clamp(1, 60);
    }

    /// Set `command_release_grace` (`0..=30`).
    pub fn set_command_release_grace(&mut self, grace: u8) {
        self.fixes.command_release_grace = grace.min(30);
    }

    /// Set `interruptible_walk_cycle`.
    pub fn set_interruptible_walk_cycle(&mut self, enabled: bool) {
        self.fixes.interruptible_walk_cycle = enabled;
    }

    /// Set `anytime_jump_attacks`.
    pub fn set_anytime_jump_attacks(&mut self, enabled: bool) {
        self.fixes.anytime_jump_attacks = enabled;
    }

    /// Set `fast_prejump_crouch`.
    pub fn set_fast_prejump_crouch(&mut self, enabled: bool) {
        self.fixes.fast_prejump_crouch = enabled;
    }

    /// Set `standard_high_low_block`.
    pub fn set_standard_high_low_block(&mut self, enabled: bool) {
        self.fixes.standard_high_low_block = enabled;
    }

    /// Set `balanced_roster`.
    pub fn set_balanced_roster(&mut self, enabled: bool) {
        self.fixes.balanced_roster = enabled;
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
    }

    /// Set `disable_fireball_slowdown`.
    pub fn set_disable_fireball_slowdown(&mut self, enabled: bool) {
        self.fixes.disable_fireball_slowdown = enabled;
    }

    /// Set `real_second_timer_and_draws`.
    pub fn set_real_second_timer_and_draws(&mut self, enabled: bool) {
        self.fixes.real_second_timer_and_draws = enabled;
    }

    /// Set `fair_cpu_and_sagat_scaling`.
    pub fn set_fair_cpu_and_sagat_scaling(&mut self, enabled: bool) {
        self.fixes.fair_cpu_and_sagat_scaling = enabled;
    }

    /// Set `cpu_reaction_delay` (`0..=30`).
    pub fn set_cpu_reaction_delay(&mut self, delay: u8) {
        self.fixes.cpu_reaction_delay = delay.min(30);
    }

    /// Set `knockout_before_time_over`.
    pub fn set_knockout_before_time_over(&mut self, enabled: bool) {
        self.fixes.knockout_before_time_over = enabled;
    }

    /// Set `aimed_shurikens`.
    pub fn set_aimed_shurikens(&mut self, enabled: bool) {
        self.fixes.aimed_shurikens = enabled;
    }

    /// Set `bonus_blocks_pay_in_full`.
    pub fn set_bonus_blocks_pay_in_full(&mut self, enabled: bool) {
        self.fixes.bonus_blocks_pay_in_full = enabled;
    }

    /// Set a named fix or parameter (`key = value`).
    pub fn set_field_by_name(&mut self, key: &str, value: &str) -> Result<(), String> {
        let k = key.trim();
        let v = value.trim();
        let parse_bool = |s: &str| parse_switch(k, s);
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
        Ok(())
    }

    /// Serialize this [`MatchConfig`] to TOML text.
    pub fn to_toml(&self) -> String {
        let t = &self.fixes;
        format!(
            "# sf1-decomp match configuration: the optional fixes (all off is the 1987 game)\n\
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
             chip_death = {}\n\
             disable_fireball_slowdown = {}\n\
             real_second_timer_and_draws = {}\n\
             fair_cpu_and_sagat_scaling = {}\n\
             cpu_reaction_delay = {}\n\
             knockout_before_time_over = {}\n\
             aimed_shurikens = {}\n\
             bonus_blocks_pay_in_full = {}\n\
             ",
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
            t.disable_fireball_slowdown,
            t.real_second_timer_and_draws,
            t.fair_cpu_and_sagat_scaling,
            t.cpu_reaction_delay,
            t.knockout_before_time_over,
            t.aimed_shurikens,
            t.bonus_blocks_pay_in_full,
        )
    }

    /// Parse a [`MatchConfig`] from TOML text: every fix starts off, and
    /// the `[fixes]` keys (or keys before any section) set them.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let mut section: Option<String> = None;
        let mut seen_keys = BTreeMap::new();
        let mut config = Self::faithful();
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
                if sec != "fixes" {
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
            config
                .set_field_by_name(lhs, rhs)
                .map_err(|e| format!("line {line_num}: {e}"))?;
        }
        Ok(config)
    }

    /// Compact single-line summary of the fixes.
    pub fn summary(&self) -> String {
        let t = &self.fixes;
        format!(
            "positive_edge={} neg_edge_specials={} recovery_buffer={}({}f) lenient_cmd={}({}f/{}f) walk_cancel={} air_atk={}(fast_jump={}) std_block={} balanced_roster={}(chip_ko={}) no_fb_slow={} real_timer={} fair_cpu={}({}f) ko_first={} aimed_shurikens={} blocks_pay={}",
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

/// A player's button pressed while the fighter could not act, kept until it
/// can ([`OptionalFixes::recovery_input_buffer`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptButton {
    /// The strengths of the punch and the kick, 0 for none.
    pub punch: u8,
    pub kick: u8,
    /// The directions held with it.
    pub held: u8,
    /// The commands done by then, in the order of the player's trackers:
    /// the Tatsumaki's, the Shoryuken's, the Hadoken's.
    pub commands_done: [bool; 3],
    /// The frames it has been kept, from 1.
    pub age: u8,
}

impl KeptButton {
    pub(crate) fn strength(&self, button: Button) -> u8 {
        match button {
            Button::Punch => self.punch,
            Button::Kick => self.kick,
        }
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

/// What the optional fixes keep from frame to frame, saved with the game's
/// state. Each has a place for P1, P2 and the CPU's fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixState {
    /// Whether the strength pressed, a punch's and a kick's for each, came
    /// from a button's release ([`OptionalFixes::negative_edge_specials`]).
    pub neg_edge_latch: [bool; 6],
    pub recovery_buffer: [Option<KeptButton>; 3],
    /// The frames since the last direction of a finished command was let
    /// go, in the order of the trackers
    /// ([`OptionalFixes::lenient_command_trackers`]).
    pub tracker_release_age: [[u8; 3]; 3],
    /// Whether the Shoryuken or the Tatsumaki the fighter is in has
    /// connected, guarded or not ([`OptionalFixes::balanced_roster`]).
    pub dp_connected: [bool; 3],
    /// The frames the fighter has been in its attack, which the CPU waits
    /// for ([`OptionalFixes::fair_cpu_and_sagat_scaling`]).
    pub human_attack_frames: [u8; 3],
    /// What is left of a jump attack's way, for the two halves of its time.
    pub air_corrections: [[AirCorrection; 2]; 3],
}

impl FixState {
    /// Forget what belongs to the fixes that are off.
    pub(crate) fn drop_unused(&mut self, fixes: &OptionalFixes) {
        let new = Self::default();
        if !fixes.positive_edge_attacks {
            self.neg_edge_latch = new.neg_edge_latch;
        }
        if !fixes.recovery_input_buffer {
            self.recovery_buffer = new.recovery_buffer;
        }
        if !fixes.lenient_command_trackers {
            self.tracker_release_age = new.tracker_release_age;
        }
        if !fixes.anytime_jump_attacks {
            self.air_corrections = new.air_corrections;
        }
        if !fixes.balanced_roster {
            self.dp_connected = new.dp_connected;
        }
    }
}
