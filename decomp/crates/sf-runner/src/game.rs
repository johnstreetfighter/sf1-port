//! The game as the runner drives it: the player's checked ROM set in, one
//! frame of cabinet inputs at a time, the picture and the frame's sound-latch
//! writes out. No window or device code, so the tests run it headless.

use std::path::Path;

use sf_audio::live::LatchFrame;
use sf_engine::config::MatchConfig;
use sf_engine::power_on::PowerOnMachine;
use sf_video::render::{render_frame, Frame};
use sf_video::romset::Assets;

use crate::controls::{Inputs, COIN, DOWN, LEFT, LP, RIGHT, START, UP};

/// The interrupt latency the runner assumes for every latch write: the
/// observed band's middle, as sf1-port's runner did.
pub const LATENCY: u32 = sf_audio::IRQ_LATENCY_MID;

/// The sound programs, for [`crate::sound`].
pub struct SoundRoms {
    /// The ADPCM Z80's program and samples.
    pub audio2: Vec<u8>,
    /// The music Z80's program.
    pub audiocpu: Vec<u8>,
}

/// The game from power-on.
pub struct Game {
    machine: PowerOnMachine,
    assets: Assets,
}

/// Load and check the player's ROM set (a folder, `.zip` or `.7z`). The
/// error is a message for the player.
/// `fixes` are the optional fixes switched on ([`crate::fixes`]).
pub fn load_roms(path: &Path, fixes: MatchConfig) -> Result<(Game, SoundRoms), String> {
    let set = sf_romset::load(path).map_err(|e| {
        format!(
            "The ROM set at {} cannot be used: {e}.\nThe runner needs the `sf` set (Street Fighter, US set 1) as a folder, .zip or .7z.",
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
        sprite_swaps: Default::default(),
    };
    let game = Game {
        machine: PowerOnMachine::new(assets.maincpu.clone()).with_match_config(fixes),
        assets,
    };
    Ok((game, SoundRoms { audio2: set.audio2, audiocpu: set.audiocpu }))
}

impl Game {
    /// Step one 60 Hz frame with `inputs` held, and return the frame's
    /// sound-latch writes.
    pub fn step(&mut self, inputs: &Inputs) -> LatchFrame {
        let m = &mut self.machine;
        let [p1, p2] = inputs.players;
        m.set_p1_direction(p1[RIGHT], p1[LEFT], p1[DOWN], p1[UP]);
        m.set_p2_direction(p2[RIGHT], p2[LEFT], p2[DOWN], p2[UP]);
        m.set_p1_buttons(buttons(&p1));
        m.set_p2_buttons(buttons(&p2));
        m.set_cabinet_inputs(p1[COIN], p2[COIN], p1[START], p2[START], inputs.service);
        m.step();
        LatchFrame {
            frame: m.state.frame,
            writes: m.latch_writes().iter().map(|w| (w.value, w.cycles)).collect(),
            latency: LATENCY,
        }
    }

    /// The current picture, 384x224, before scaling.
    pub fn picture(&self) -> Frame {
        render_frame(&self.assets, &self.machine.scene())
    }

    /// The frames stepped since power-on.
    pub fn frame(&self) -> u32 {
        self.machine.state.frame
    }

    pub fn machine(&self) -> &PowerOnMachine {
        &self.machine
    }
}

fn buttons(player: &[bool; 12]) -> [bool; 6] {
    std::array::from_fn(|i| player[LP + i])
}
