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
use lifted_engine::power_on::PowerOnMachine;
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

    /// The assets the picture is drawn from.
    pub fn assets(&self) -> &Assets {
        &self.assets
    }
}
