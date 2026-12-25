//! The ROM tables the inputs subsystem reads. Its own state is in
//! [`super::state`].

// ---- coins --------------------------------------------------------------------

/// The coinage settings by three DIP switches: a word each, the price in
/// coins then the credits.
pub(crate) const COINAGE_TABLE: u32 = 0x1456a;
/// The coin control's counter bit for each slot: words, the last slot's
/// first.
pub(crate) const COUNTER_BITS: u32 = 0x48274;

// ---- buttons ------------------------------------------------------------------

/// The pad strength each button stands for (light, medium, heavy): the
/// punches' and the kicks' copies of one table.
pub(crate) const PUNCH_STRENGTHS: u32 = 0x3b450;
pub(crate) const KICK_STRENGTHS: u32 = 0x3b506;

// ---- the random state ---------------------------------------------------------

/// Slot 1's start screen, which a credit in the attract mode spawns.
pub(crate) const START_SCREEN_ENTRY: u32 = 0x3dec2;
