//! Native machine state shared by the bounded scene translations.
//!
//! Original addresses (sfus_map @ mame0289):
//! - `videoram`:   0x800000-0x800fff (text tilemap, 64x32 big-endian u16).
//! - `paletteram`: 0xb00000-0xb007ff (1024 xRGB_444 entries).
//! - `fg_scroll` / `bg_scroll`: write-only registers 0xc00014 / 0xc00018.
//! - `gfxctrl`:    write-only register 0xc0001a (low byte: bit2 flip,
//!   bit3 tx, bit5 bg, bit6 fg, bit7 sprites).
//! - `sound_latch`: audio space 0xc800 (command byte; 0xff = idle).
//!
//! The struct carries only machine-visible state plus the frame counter;
//! the scene machines (`versus`, `cpu`) drive it through the translated
//! routines.

use crate::state::GameState;
use sf_video::scene::SceneState;

/// The machine-visible state for a bounded interval. State at frame f is the
/// end-of-frame-f state (post-update), matching the reference driver's
/// frame_done dump timing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineState {
    /// 0x800000-0x800fff.
    pub videoram: Vec<u8>,
    /// 0xb00000-0xb007ff.
    pub paletteram: Vec<u8>,
    /// Write-only register 0xc00018.
    pub bg_scroll: u16,
    /// Write-only register 0xc00014.
    pub fg_scroll: u16,
    /// Low byte of write-only register 0xc0001a.
    pub gfxctrl: u8,
    /// Write-only register 0xc00010 (coin counters bits 0-1, coin lockouts
    /// active-low bits 4-6; mirrored in work RAM at 0xff8684).
    pub coin_ctrl: u16,
    /// gfxctrl bit 2.
    pub flip_screen: bool,
    /// Audio space 0xc800.
    pub sound_latch: u8,
    /// 68000 cycles from the vblank handler's first instruction to this
    /// frame's sound-latch write (`scheduler::vblank::vblank_suffix`), 0 before the
    /// first native frame.
    pub latch_cycles: u32,
    /// Frame f such that this state is the end-of-frame-f state.
    pub frame: u32,
}

crate::canonical::canonical_struct!(MachineState, "MachineState.v3", {
    videoram, paletteram, bg_scroll, fg_scroll, gfxctrl, coin_ctrl,
    flip_screen, sound_latch, latch_cycles, frame,
});

impl MachineState {
    /// Construct from explicit parts (scene fixtures and tests build states
    /// with this).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        videoram: Vec<u8>,
        paletteram: Vec<u8>,
        bg_scroll: u16,
        fg_scroll: u16,
        gfxctrl: u8,
        flip_screen: bool,
        sound_latch: u8,
        frame: u32,
    ) -> Self {
        MachineState {
            videoram,
            paletteram,
            bg_scroll,
            fg_scroll,
            gfxctrl,
            coin_ctrl: 0x7070,
            flip_screen,
            sound_latch,
            latch_cycles: 0,
            frame,
        }
    }

    /// The renderer-facing view of the current state, with the sprites of
    /// the program's.
    pub(crate) fn scene(&self, game: &GameState) -> SceneState {
        let mut scene = SceneState {
            videoram: self.videoram.clone(),
            sprites: game.sprites(),
            paletteram: self.paletteram.clone(),
            bg_scroll: self.bg_scroll,
            fg_scroll: self.fg_scroll,
            active: self.gfxctrl,
            flip_screen: self.flip_screen,
        };
        crate::mirror::apply(game, &mut scene);
        scene
    }
}
