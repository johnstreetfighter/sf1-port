//! Native renderer for the original game's video hardware.
//!
//! It draws a frame from the decoded graphics ROMs and the game's scene: the
//! two scrolling backgrounds, the sprites and the text, 384 by 224 pixels.
//! The tests compare the pixels with MAME's, byte for byte.

pub mod decode;
pub mod palette;
pub mod render;
pub mod romset;
pub mod scene;
