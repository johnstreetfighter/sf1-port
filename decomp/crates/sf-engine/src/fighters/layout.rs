//! A move's records as the ROM has them.

#[cfg(doc)]
use super::values::Move;

/// The bytes of a move's header, of which a player has a table by [`Move`].
pub(crate) const MOVE_SIZE: u32 = 0x30;
/// Where a header has its flags, its hit function and its move's stream.
pub(crate) const HEADER_FLAGS: u32 = 0xf;
pub(crate) const HEADER_HIT_FUNCTION: u32 = 0x28;
pub(crate) const HEADER_STREAM: u32 = 0x2c;
/// The moves in Ryu's and Ken's tables, and in each of the CPU's fighters'.
pub(crate) const PLAYER_MOVE_COUNT: u32 = 31;
pub(crate) const CPU_MOVE_COUNT: u32 = 13;

/// Ryu's and Ken's move tables.
pub(crate) const RYU_MOVES: u32 = 0x1605c;
pub(crate) const KEN_MOVES: u32 = 0x1662c;
/// The CPU's fighters' move tables, which are all that tells them apart.
pub(crate) const RETSU_MOVES: u32 = 0x16e6c;
pub(crate) const GEKI_MOVES: u32 = 0x16bfc;
pub(crate) const MIKE_MOVES: u32 = 0x170dc;
pub(crate) const JOE_MOVES: u32 = 0x1734c;
pub(crate) const LEE_MOVES: u32 = 0x175bc;
pub(crate) const GEN_MOVES: u32 = 0x1782c;
pub(crate) const BIRDIE_MOVES: u32 = 0x17a9c;
pub(crate) const EAGLE_MOVES: u32 = 0x17d0c;
pub(crate) const ADON_MOVES: u32 = 0x17f7c;
pub(crate) const SAGAT_MOVES: u32 = 0x181ec;

/// A stream's entry, by its first byte: a call of a routine (its address
/// from the third byte), a jump, the move's end, or else a frame.
pub(crate) const CALL: u8 = 0xff;
pub(crate) const GO_TO: u8 = 0xfe;
pub(crate) const END: u8 = 0xfd;
/// A call's parameter, a byte; and the routine, or where a jump goes.
pub(crate) const PARAMETER: u32 = 1;
pub(crate) const TARGET: u32 = 2;
pub(crate) const CALL_SIZE: u32 = 6;
pub(crate) const END_SIZE: u32 = 2;

/// A frame, by offset.
pub(crate) mod frame {
    pub(crate) const REPEATS: u32 = 0;
    pub(crate) const HOLD: u32 = 1;
    pub(crate) const CODE: u32 = 2;
    pub(crate) const ATTRIBUTE: u32 = 4;
    pub(crate) const STEP_Y: u32 = 6;
    pub(crate) const STEP_X: u32 = 7;
    pub(crate) const ROWS: u32 = 8;
    pub(crate) const COLUMNS: u32 = 9;
    /// The body's reaches and the boxes, as a header has them.
    pub(crate) const BODY: u32 = 0xa;
    pub(crate) const FLAGS: u32 = 0x1a;
    pub(crate) const POSE_X: u32 = 0x1b;
    pub(crate) const HIT_FUNCTION: u32 = 0x1c;
    pub(crate) const SIZE: u32 = 0x20;
}
