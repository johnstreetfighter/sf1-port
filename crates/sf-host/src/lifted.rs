//! The 1987 game on the lifted engine, as the game binary's `--lifted` run
//! drives it (DF6, #448): the player's checked ROM set in, one frame of
//! cabinet inputs at a time, the picture and the frame's sound-latch writes
//! out. No window or device code, so the tests run it headless.
//!
//! Adapted from sf1-decomp's runner (`decomp/crates/sf-runner/src/game.rs`,
//! v1.2.0). The engine, picture and sound libraries are the lifted ones in
//! `decomp/crates`; the ROM set is read here, on the host side, by the
//! lifted `sf-romset`. The match configuration is the faithful one, so the
//! optional fixes only sf1-decomp has stay off.

use std::path::Path;

use lifted_audio::live::LatchFrame;
use lifted_engine::config::MatchConfig;
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, ReadModel};

/// The lifted engine's read model (ADR-0038), for the game binary.
pub use lifted_engine::read;
use lifted_video::romset::Assets;
use sf_engine::front::FrameInputs;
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

/// Load and check the player's ROM set (a folder, `.zip` or `.7z`). The
/// error is a message for the player.
pub fn load(path: &Path) -> Result<(LiftedGame, SoundRoms), String> {
    let set = sf_romset::load(path).map_err(|e| {
        format!(
            "The ROM set at {} cannot be used by the lifted engine: {e}.\nIt needs the `sf` set (Street Fighter, US set 1) as a folder, .zip or .7z.",
            path.display()
        )
    })?;
    let a = set.assets;
    let assets = Assets {
        maincpu: a.maincpu,
        gfx1: a.gfx1,
        gfx2: a.gfx2,
        gfx3: a.gfx3,
        gfx4: a.gfx4,
        tilerom: a.tilerom,
    };
    let game = LiftedGame {
        machine: PowerOnMachine::new(assets.maincpu.clone()).with_match_config(MatchConfig::faithful()),
        assets,
    };
    Ok((game, SoundRoms { audio2: set.audio2, audiocpu: set.audiocpu }))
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
                let [a, b] = now.players.map(|p| p.map_or("nobody".to_owned(), |p| name(p.who).to_owned()));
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
            let [a, b] = now.players.map(|p| p.map_or(String::new(), |p| format!("{} {}", name(p.who), p.wins)));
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
