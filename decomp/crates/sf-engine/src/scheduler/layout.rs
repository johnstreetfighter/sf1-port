//! The ROM tables the scheduler, vblank and power-on code reads. Its state is
//! in [`super::state`].

/// The number of slots.
pub(crate) const SLOT_COUNT: u8 = 16;

// ---- ROM --------------------------------------------------------------------

/// The four palette loads of the boot: (ROM source, palette byte offset).
pub(crate) const BOOT_PALETTES: [(u32, u16); 4] = [
    (0x1ae68, 0x0000),
    (0x1a268, 0x0200),
    (0x1ba68, 0x0400),
    (0x1bc68, 0x0600),
];
/// The game-continuation setting by DSW2's bits 0-2, and the buy-in
/// setting by its bits 7-9.
pub(crate) const CONTINUATION_TABLE: u32 = 0x3c16a;
pub(crate) const BUY_IN_TABLE: u32 = 0x3c188;
/// The ranking table's defaults (40 longs) and the players' structures'
/// (48 words).
pub(crate) const RANKING_DEFAULTS: u32 = 0x14598;
pub(crate) const PLAYER_DEFAULTS: u32 = 0x3c296;
pub(crate) const PLAYER_SIZE: u32 = 0x2a;
pub(crate) const SPIN_DEFAULTS: u32 = PLAYER_DEFAULTS + 2 * PLAYER_SIZE;
/// The warning screen's four text blocks: pointers at
/// `WARNING_TABLE` plus the signed byte at `WARNING_TABLE_OFFSET`.
pub(crate) const WARNING_TABLE: u32 = 0x3c300;
pub(crate) const WARNING_TABLE_OFFSET: u32 = 0x3cc9a;
pub(crate) const WARNING_BLOCKS: u8 = 4;
/// The boot's three sound commands.
pub(crate) const BOOT_SOUNDS: [u16; 3] = [0x27, 0x3f, 0x80];

// ---- task entries -----------------------------------------------------------

/// Slot 0's boot task, spawned by the reset.
pub(crate) const BOOT_ENTRY: u32 = 0x3c0c4;
/// Slot 1's game flow, from the attract mode; the boot spawns it.
pub(crate) const ATTRACT_ENTRY: u32 = 0x3ccae;
/// Slot 7's random-state and coin task; the boot spawns it.
pub(crate) const RANDOM_ENTRY: u32 = 0x4813e;
/// Slot 0's service-mode task, spawned after the RAM test.
pub(crate) const SERVICE_ENTRY: u32 = 0x483f8;
