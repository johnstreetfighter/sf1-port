//! sf-scenario: test tooling around the game library. It runs `sf-engine`
//! on scenarios and recorded checkpoints, writes native captures for
//! `sf-compare`, and reads ROM files, recordings and config files. The game
//! library itself has no file or OS code; everything that touches the disk
//! for the tests and tools is here.
//!
//! Its modules keep the paths the tests have always used: [`run`] and
//! [`romset`] re-export the pure items of `sf_engine::power_on` and
//! `sf_video::romset` next to the file-based ones.

pub mod capture;
pub mod config;
pub mod fixture;
pub mod romset;
pub mod run;
