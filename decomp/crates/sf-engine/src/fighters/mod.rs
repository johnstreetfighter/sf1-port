//! The fighters: what the stick and the buttons make them do,
//! their moves and the frames of a move, how a pose is drawn, and where a
//! fighter may stand.
//!
//! A fighter is a [`state::Fighter`]; `me` and `other` are the places the
//! two have ([`state::FighterSlot`]). Which of the two a fighter has is not
//! fixed: a frame can swap them, so a fighter is found through its player
//! ([`Bus::player_entities`]).
//!
//! [`Bus::player_entities`]: crate::fighter::Bus::player_entities

pub(crate) mod calls;
pub(crate) mod commands;
pub(crate) mod data;
mod frame_options;
pub(crate) mod input;
pub(crate) mod layout;
mod moves;
mod options;
mod place;
pub(crate) mod player;
mod pose;
pub(crate) mod state;
pub(crate) mod values;

pub(crate) use moves::Resume;
pub use pose::pose_grid_entries;

