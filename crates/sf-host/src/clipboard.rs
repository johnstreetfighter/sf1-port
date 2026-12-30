//! Re-export shim over `cps_host::clipboard` (ADR 0060).

pub use cps_host::clipboard::{read_text, write_text};
