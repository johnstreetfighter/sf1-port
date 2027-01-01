//! sf-engine: the 1987 game's 68000 program, translated into Rust.
//!
//! [`power_on::PowerOnMachine`] is the whole game: it runs from reset, one
//! frame of the cabinet's inputs at a time, and gives the picture's state,
//! the sound commands and save states. For the comparisons with MAME alone,
//! behind the `projection` feature, `fight::FightMachine` runs the same code
//! from a recording's checkpoint in a fight (`versus` and `cpu` keep the
//! frame ranges of two of them).
//!
//! The program's parts:
//!
//! - `scheduler`: power-on, the vertical blank and the tasks' turns;
//!   [`tasks`] lists the tasks and where each sleeps.
//! - `inputs`: coins, credits, sticks, buttons and the random state.
//! - `flow`: the attract mode, the start screen, the rounds, the bonus
//!   stages and the ending.
//! - `fighters`: movement, attacks, special moves and their animation.
//! - `hits`: what a blow does, projectiles, and effects.
//! - `opponent`: how the CPU's fighter decides.
//! - `display`: sprites, text, the background and the health bars.
//! - `service`: the service mode.
//! - [`state`]: the game's state in types. It alone knows where the
//!   original kept each part in its RAM.
//! - [`fighter`]: what the parts work on: that state, the program's ROM, and
//!   the machine's text layer and registers.
//! - [`config`]: the optional fixes, all off by default, and beside them
//!   the SF1+ rules ([`sf1plus`]).
//! - [`read`]: the read model, what the rest of sf1-port is told about a
//!   fight, by name (sf1-port's ADR-0038).
//! - [`style`]: the style each player is seated in, and when a match
//!   seats one (sf1-port's ADR-0065).
//! - [`stages`]: the ten stages, and the one a versus game is fought on
//!   (sf1-port's ADR-0066).
//! - [`mirror`]: the mirror palette the second player of a match of one
//!   fighter against himself is drawn in (sf1-port's ADR-0067).
//!
//! Move tables, animation frames, text and the CPU's tables are read from the
//! program ROM, which is data here: no original code runs. A recording gives
//! a run its start and its inputs, never its results.
//!
//! docs/lift-plan.md says how the translation was made and checked, and
//! docs/optional-fixes.md what the optional fixes change.

pub mod balanced_roster;
mod canonical;
pub mod config;
#[cfg(any(test, feature = "projection"))]
pub mod cpu;
mod cycles;
pub mod direct;
mod display;
#[cfg(any(test, feature = "projection"))]
pub mod fight;
pub mod fighter;
pub mod fighter_data;
mod fighters;
mod flow;
mod hits;
mod inputs;
pub mod known;
mod lineup;
pub mod machine;
pub mod mirror;
mod opponent;
pub mod power_on;
#[cfg(feature = "projection")]
pub mod projection;
pub mod read;
pub mod rom;
pub mod routines;
pub mod rules;
mod scheduler;
#[cfg(feature = "seam")]
pub mod seam;
mod service;
pub mod sf1plus;
pub mod stages;
pub mod state;
pub mod style;
pub mod tasks;
#[cfg(any(test, feature = "projection"))]
pub mod versus;

pub use machine::MachineState;
