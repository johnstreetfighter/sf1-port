//! The inputs, the coins and the random state: subsystem 2 of
//! docs/lift-plan.md.
//!
//! Each vblank latches the attack buttons ([`buttons`]) and debounces the
//! two coin inputs ([`coins`]). Slot 7's task ([`random`]) then steps the
//! random state, turns the coins into credits, reads the service switch,
//! starts the start screen on a credit in the attract mode, and pulses the
//! coin counters. The control words those drive are in [`outputs`], and
//! the count-up of the game's decimal numbers in [`decimal`].
//!
//! The state is [`state::Inputs`].

pub(crate) mod buttons;
pub(crate) mod coins;
pub(crate) mod decimal;
pub(crate) mod layout;
pub(crate) mod outputs;
pub(crate) mod random;
pub(crate) mod state;
