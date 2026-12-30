//! Re-export shim over `cps_host::pads` (ADR 0060).

pub use cps_host::pads::{
    stick_past_deadzone, PadButton, PadFrame, PadReader, PadState, Slots, STICK_DEADZONE,
};
