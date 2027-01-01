//! The 1987 game on the lifted engine, as the game binary's `--lifted` run
//! drives it (DF6, #448): the player's checked ROM set in, one frame of
//! cabinet inputs at a time, the picture and the frame's sound-latch writes
//! out. No window or device code, so the tests run it headless.
//!
//! Adapted from sf1-decomp's runner (`decomp/crates/sf-runner/src/game.rs`,
//! v1.2.0). The engine, picture and sound libraries are the lifted ones in
//! `decomp/crates`; the ROM set is read here, on the host side, by the
//! lifted `sf-romset`. The match's rules are the ones the player chose, as
//! the translation's configuration holds them (`rules_for`); the optional
//! fixes only sf1-decomp has stay off.

use std::path::Path;

use lifted_audio::live::LatchFrame;
use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{build_player, Pose, Poses, ThrowMoves, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, ReadModel};
use lifted_engine::tasks::Io;

/// The lifted engine's read model (ADR-0038), for the game binary.
pub use lifted_engine::read;
use lifted_video::romset::Assets;
use sf_engine::front::FrameInputs;
use sf_video::art::Art;
use sf_video::render::Frame;

/// The interrupt latency assumed for every latch write: the observed band's
/// middle, as the shipped sound path and the lifted runner assume.
pub const LATENCY: u32 = lifted_audio::IRQ_LATENCY_MID;

/// The sound programs, for [`crate::lifted_sound`].
pub struct SoundRoms {
    /// The ADPCM Z80's program and samples.
    pub audio2: Vec<u8>,
    /// The music Z80's program.
    pub audiocpu: Vec<u8>,
}

/// The 1987 game on the lifted engine, from power-on.
pub struct LiftedGame {
    machine: PowerOnMachine,
    assets: Assets,
}

/// The lifted engine's direct start (SM3, ADR-0039), for the game binary.
pub use lifted_engine::direct;

/// The lifted engine's rules for a match the translation's configuration
/// describes: its preset, and each fix both engines have as it sets it, set
/// as a player would, so a fix away from the preset makes the match Custom.
/// The three only sf1-decomp has stay off. Its SF1+ rules come as they are,
/// and leave the preset as it is.
pub fn rules_for(config: &sf_engine::config::MatchConfig) -> MatchConfig {
    use sf_engine::config::{CoreToggles, RulesetPreset};
    let preset = match config.preset {
        RulesetPreset::DefinitiveOverhaul => Preset::DefinitiveOverhaul,
        RulesetPreset::Faithful1987 => Preset::Faithful1987,
        RulesetPreset::ClassicCompetitive => Preset::ClassicCompetitive,
        RulesetPreset::PureFootsies1987Plus => Preset::PureFootsies1987Plus,
        RulesetPreset::Custom => Preset::Custom,
    };
    let CoreToggles {
        positive_edge_attacks,
        negative_edge_specials,
        recovery_input_buffer,
        recovery_buffer_window,
        lenient_command_trackers,
        command_tracker_window,
        command_release_grace,
        interruptible_walk_cycle,
        anytime_jump_attacks,
        fast_prejump_crouch,
        standard_high_low_block,
        balanced_roster,
        true_combos,
        cancels,
        throws,
        chip_death,
        disable_fireball_slowdown,
        real_second_timer_and_draws,
        fair_cpu_and_sagat_scaling,
        cpu_reaction_delay,
    } = config.toggles;
    let sf_engine::sf1plus::Sf1PlusRules {
        classic_1987_special_damage,
        disable_freeze_input_lockout,
        untechable_sf2_throws,
        allow_corner_throw_loops,
    } = config.sf1plus;
    let mut rules = MatchConfig::from_preset(preset);
    rules.set_positive_edge_attacks(positive_edge_attacks);
    rules.set_negative_edge_specials(negative_edge_specials);
    rules.set_recovery_input_buffer(recovery_input_buffer);
    rules.set_recovery_buffer_window(recovery_buffer_window);
    rules.set_lenient_command_trackers(lenient_command_trackers);
    rules.set_command_tracker_window(command_tracker_window);
    rules.set_command_release_grace(command_release_grace);
    rules.set_interruptible_walk_cycle(interruptible_walk_cycle);
    rules.set_anytime_jump_attacks(anytime_jump_attacks);
    rules.set_fast_prejump_crouch(fast_prejump_crouch);
    rules.set_standard_high_low_block(standard_high_low_block);
    rules.set_balanced_roster(balanced_roster);
    rules.set_true_combos(true_combos);
    rules.set_cancels(cancels);
    rules.set_throws(throws);
    rules.set_chip_death(chip_death);
    rules.set_disable_fireball_slowdown(disable_fireball_slowdown);
    rules.set_real_second_timer_and_draws(real_second_timer_and_draws);
    rules.set_fair_cpu_and_sagat_scaling(fair_cpu_and_sagat_scaling);
    rules.set_cpu_reaction_delay(cpu_reaction_delay);
    rules.sf1plus = lifted_engine::sf1plus::Sf1PlusRules {
        classic_1987_special_damage,
        disable_freeze_input_lockout,
        untechable_sf2_throws,
        allow_corner_throw_loops,
    };
    rules
}

/// The mirror palette the second player of `start`'s versus game is drawn
/// in (ADR-0067), as the translation's gate gives one in versus: under any
/// preset but Faithful 1987, with the full cast on and the versus mode
/// chosen, when both sides are the same fighter. `seats` names the fighter on a side, or `None` for the start's
/// own. Its pens are the fighter's committed mirror palette.
pub fn mirror_for(
    config: &sf_engine::config::MatchConfig,
    start: &direct::DirectStart,
    seats: [Option<TournamentFighter>; 2],
) -> Option<lifted_engine::mirror::Mirror> {
    let versus = start.players == direct::Players::Versus;
    let open = config.preset != sf_engine::config::RulesetPreset::Faithful1987
        && config.roster.full_cast
        && config.roster.mode == sf_engine::roster::PlayMode::Versus;
    let [p1, p2] = [0, 1].map(|side| seats[side].unwrap_or(start.fighters()[side]));
    if !(versus && open && p1 == p2) {
        return None;
    }
    let file = sf_video::mirror_palette::for_fighter(&format!("{p2:?}"))?;
    Some(lifted_engine::mirror::Mirror { from: file.from, slot: file.slot, pens: file.pens })
}

/// Load and check the player's ROM set (a folder, `.zip` or `.7z`), and
/// power the game on under `rules`. The error is a message for the player.
pub fn load(path: &Path, rules: MatchConfig) -> Result<(LiftedGame, SoundRoms), String> {
    let (assets, sound) = load_set(path)?;
    let machine = PowerOnMachine::new(assets.maincpu.clone()).with_match_config(rules);
    Ok((LiftedGame { machine, assets }, sound))
}

/// Load the ROM set as [`load`] does and start `start`'s fight directly,
/// under the cabinet's default switches: the game stands at the fight's
/// first frame, with no coin, Start or select pressed for it.
pub fn load_fight(
    path: &Path,
    start: &direct::DirectStart,
    rules: MatchConfig,
) -> Result<(LiftedGame, SoundRoms), String> {
    let (assets, sound) = load_set(path)?;
    let machine = PowerOnMachine::start_fight(assets.maincpu.clone(), Io::idle(), rules, start)
        .ok_or_else(|| "The lifted engine did not reach the fight it was asked to start.".to_owned())?;
    Ok((LiftedGame { machine, assets }, sound))
}

/// Load the ROM set as [`load_fight`] does and start `start`'s fight with a
/// fighter built as the bank built him (ADR-0050) in each seat given one,
/// his new poses drawn from `art`: its tiles go above the ROM's, with its
/// facing fix-ups, as the translation's game draws them. A seat given none
/// keeps the start's fighter. The error is a message for the player, and
/// names a fighter the art cannot build.
pub fn load_fight_seated(
    path: &Path,
    start: &direct::DirectStart,
    seats: [Option<TournamentFighter>; 2],
    art: &Art,
    rules: MatchConfig,
) -> Result<(LiftedGame, SoundRoms), String> {
    let (assets, sound) = load_set(path)?;
    let mut given = [None, None];
    for (seat, fighter) in given.iter_mut().zip(seats) {
        if let Some(fighter) = fighter {
            let built = build_player(&assets.maincpu, fighter, &poses(art, fighter)?, &throw_moves(art, fighter)?)
                .map_err(|why| format!("{fighter:?} cannot be built from the art: {why}."))?;
            *seat = Some(direct::Seat::Given(Box::new(built)));
        }
    }
    // Ryu and Ken throw as the art draws them, where it does; else as
    // their ROM poses alone make the throw.
    let drawings: Vec<_> = [TournamentFighter::Ryu, TournamentFighter::Ken]
        .into_iter()
        .filter_map(|f| Some((f, poses(art, f).ok()?, throw_moves(art, f).ok()?)))
        .collect();
    let drawn: Vec<_> = drawings.iter().map(|(f, poses, moves)| (*f, poses, moves)).collect();
    let machine = PowerOnMachine::start_fight_drawn(assets.maincpu.clone(), Io::idle(), rules, start, given, &drawn)
        .ok_or_else(|| "The lifted engine did not reach the fight it was asked to start.".to_owned())?;
    Ok((LiftedGame { machine, assets: with_art(assets, art) }, sound))
}

/// The poses `art` gives `fighter`, as the lifted engine takes them: each
/// one's grid and anchor, as the art placed it.
pub fn poses(art: &Art, fighter: TournamentFighter) -> Result<Poses, String> {
    let name = format!("{fighter:?}").to_lowercase();
    let catalogue = art.catalogue(&name).ok_or_else(|| {
        let why = art.kept.iter().find(|(f, _)| *f == name).map_or("the art has no recipe for him", |(_, why)| why.as_str());
        format!("{fighter:?} cannot be seated: his art has no poses ({why}).")
    })?;
    Ok(catalogue
        .poses
        .iter()
        .map(|p| (p.name.clone(), Pose { code: p.grid.code, large: p.grid.large, rows: p.grid.rows, cols: p.grid.cols, anchor: p.anchor }))
        .collect())
}

/// The moves of `fighter`'s throw as `art` gives them, as the lifted
/// engine takes them (ADR-0059): his throw's, his being thrown's and his
/// getting up's poses, each with the frames it shows for.
pub fn throw_moves(art: &Art, fighter: TournamentFighter) -> Result<ThrowMoves, String> {
    let name = format!("{fighter:?}").to_lowercase();
    let catalogue = art.catalogue(&name).ok_or_else(|| format!("{fighter:?} cannot be seated: his art has no poses."))?;
    let shown = |move_name: &str| {
        let found = catalogue.moves.iter().find(|m| m.name == move_name);
        let m = found.ok_or_else(|| format!("{fighter:?} cannot be seated: his art has no {move_name} move."))?;
        let frames = m.timing.iter().map(|&t| u8::try_from(t).map_err(|_| format!("{fighter:?}'s {move_name} holds a pose {t} frames")));
        m.poses.iter().cloned().zip(frames).map(|(pose, frames)| Ok((pose, frames?))).collect::<Result<Vec<_>, String>>()
    };
    Ok(ThrowMoves { throw: shown("throw")?, thrown: shown("thrown")?, get_up: shown("get-up")? })
}

/// The ROM's graphics with the art's tiles above its sprite tiles, laid out
/// as the translation's sprite bank lays them, and the art's facing fix-ups.
fn with_art(assets: Assets, art: &Art) -> Assets {
    let Assets { maincpu, gfx1, gfx2, gfx3, gfx4, tilerom, .. } = assets;
    let rom = sf_video::romset::Assets {
        maincpu: Vec::new(),
        gfx1: Vec::new(),
        gfx2: Vec::new(),
        gfx3,
        gfx4: Vec::new(),
        tilerom: Vec::new(),
        sprite_swaps: Default::default(),
    };
    let gfx3 = rom.with_sprite_bank(&art.bank).gfx3;
    Assets { maincpu, gfx1, gfx2, gfx3, gfx4, tilerom, sprite_swaps: art.bank.swaps().iter().collect() }
}

/// Why a ROM set whose program the engine does not know is refused: the
/// records that call bytes no routine has (ADR-0040).
fn refusal(path: &Path, unknown: &[lifted_engine::known::UnknownCall]) -> String {
    let calls: Vec<String> = unknown
        .iter()
        .map(|call| format!("{:#07x} calls {:#07x}", call.record, call.address))
        .collect();
    format!(
        "The ROM set at {} is not one the lifted engine knows: its program calls code the engine does not have ({}).\nIt needs the `sf` set (Street Fighter, US set 1).",
        path.display(),
        calls.join(", ")
    )
}

fn load_set(path: &Path) -> Result<(Assets, SoundRoms), String> {
    let set = sf_romset::load(path).map_err(|e| {
        format!(
            "The ROM set at {} cannot be used by the lifted engine: {e}.\nIt needs the `sf` set (Street Fighter, US set 1) as a folder, .zip or .7z.",
            path.display()
        )
    })?;
    let a = set.assets;
    lifted_engine::known::check(&a.maincpu).map_err(|unknown| refusal(path, &unknown))?;
    let assets = Assets {
        maincpu: a.maincpu,
        gfx1: a.gfx1,
        gfx2: a.gfx2,
        gfx3: a.gfx3,
        gfx4: a.gfx4,
        tilerom: a.tilerom,
        sprite_swaps: Default::default(),
    };
    Ok((assets, SoundRoms { audio2: set.audio2, audiocpu: set.audiocpu }))
}

impl LiftedGame {
    /// Step one 60 Hz frame with `inputs` held (the players' sticks and
    /// buttons and the cabinet's coins, Starts and service; the menu keys
    /// play no part), and return the frame's sound-latch writes.
    pub fn step(&mut self, inputs: &FrameInputs) -> LatchFrame {
        let m = &mut self.machine;
        let [r, l, d, u] = inputs.p1.directions;
        m.set_p1_direction(r, l, d, u);
        let [r, l, d, u] = inputs.p2.directions;
        m.set_p2_direction(r, l, d, u);
        m.set_p1_buttons(inputs.p1.buttons);
        m.set_p2_buttons(inputs.p2.buttons);
        let [coin1, coin2, start1, start2, service1] = inputs.cabinet;
        m.set_cabinet_inputs(coin1, coin2, start1, start2, service1);
        m.step();
        LatchFrame {
            frame: m.state.frame,
            writes: m.latch_writes().iter().map(|w| (w.value, w.cycles)).collect(),
            latency: LATENCY,
        }
    }

    /// The current picture, 384x224, in the shipped picture path's frame.
    pub fn picture(&self) -> Frame {
        let lifted = lifted_video::render::render_frame(&self.assets, &self.machine.scene());
        Frame { argb: lifted.argb }
    }

    /// The whole state of the game, the typed fighters with it, to come
    /// back to with [`Self::restore_snapshot`] (ADR-0044). The sound
    /// follows through a [`crate::lifted_sound::LatchHold`].
    pub fn save_snapshot(&self) -> lifted_engine::power_on::PowerOnSnapshot {
        self.machine.save_snapshot()
    }

    /// Come back to a snapshot. The sound's hold is told of it with
    /// [`crate::lifted_sound::LatchHold::restore`] and [`Self::frame`].
    pub fn restore_snapshot(&mut self, snapshot: &lifted_engine::power_on::PowerOnSnapshot) {
        self.machine.restore_snapshot(snapshot);
    }

    /// A hash of what the game plays on: two games with the same hash play
    /// on the same.
    pub fn gameplay_hash(&self) -> u64 {
        self.machine.gameplay_hash()
    }

    /// The frames stepped since power-on.
    pub fn frame(&self) -> u32 {
        self.machine.state.frame
    }

    pub fn machine(&self) -> &PowerOnMachine {
        &self.machine
    }

    /// The fight at a glance, by name: the lifted engine's read model
    /// (ADR-0038). Reading it changes nothing.
    pub fn read(&self) -> ReadModel {
        self.machine.read()
    }

    /// The assets the picture is drawn from.
    pub fn assets(&self) -> &Assets {
        &self.assets
    }
}

/// What changed in the fight between two readings, as log lines for the
/// `--lifted` run: where the game is, each round won and the match.
pub fn fight_notes(before: &ReadModel, now: &ReadModel) -> Vec<String> {
    let mut notes = Vec::new();
    if now.place != before.place {
        notes.push(match now.place {
            Place::Fight => {
                let [a, b, _] = now.players.map(|p| p.map_or("nobody".to_owned(), |p| name(p.who).to_owned()));
                format!("round {} fights: {a} against {b}", now.round)
            }
            Place::Attract => "the attract".to_owned(),
            Place::StartScreen => "the start screen".to_owned(),
            Place::Select => "the country select".to_owned(),
            Place::BetweenRounds => "between the rounds".to_owned(),
            Place::Bonus => "a bonus stage".to_owned(),
            Place::Continue => "the continue".to_owned(),
            Place::NameEntry => "the name entry".to_owned(),
            Place::Ending => "the ending".to_owned(),
            Place::GameOver => "the game over".to_owned(),
            Place::Service => "the service mode".to_owned(),
        });
    }
    let wins = |r: &ReadModel| r.players.iter().flatten().map(|p| p.wins).sum::<u8>();
    if wins(now) > wins(before) {
        if let Some(winner) = now.round_winner {
            let [a, b, _] = now.players.map(|p| p.map_or(String::new(), |p| format!("{} {}", name(p.who), p.wins)));
            notes.push(format!("round {} won by {} ({a}, {b})", now.round, name(winner)));
        }
    }
    if let (None, Some(winner)) = (before.match_winner, now.match_winner) {
        notes.push(format!("match won by {}", name(winner)));
    }
    notes
}

fn name(who: PlayerId) -> &'static str {
    match who {
        PlayerId::P1 => "P1",
        PlayerId::P2 => "P2",
        PlayerId::Cpu => "the CPU",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lifted_engine::known::UnknownCall;

    #[test]
    fn a_rom_the_engine_does_not_know_is_refused_by_its_calls() {
        let unknown = [UnknownCall { record: 0x103d6, address: 0x492d6 }];
        let message = refusal(Path::new("roms/sf"), &unknown);
        assert!(message.contains("not one the lifted engine knows"), "{message}");
        assert!(message.contains("0x103d6 calls 0x492d6"), "{message}");
    }
}
