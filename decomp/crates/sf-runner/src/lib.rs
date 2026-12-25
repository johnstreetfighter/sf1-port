//! sf-runner: the thin native program that plays the 1987 game from the
//! player's own ROM set (see the glossary's _Runner_). It has the window,
//! input, sound and ROM-set loading, and the config file for controls,
//! nothing more: no screens of its own. All of the OS code lives here; the
//! game and sound libraries stay free of it.

pub mod config;
pub mod controls;
pub mod fixes;
pub mod game;
pub mod pacing;
pub mod picture;
pub mod sound;
pub mod window;
