//! Where the original keeps its RAM, and the players in it, for `load` and
//! `project` and the tests. Each group's own addresses are beside its type.

/// A5: work RAM base.
pub const WORK_BASE: u32 = 0xff8000;
/// A4: object RAM base.
pub const OBJ_BASE: u32 = 0xffe000;
/// The bytes of the two.
pub(crate) const RAM_SIZE: usize = 0x8000;
/// ($4002,A5): 1 = 2P versus, 2 = 1P vs CPU.
pub const GAME_MODE: u32 = 0xffc002;
/// ($4008,A5): 0x80 during the fight.
pub const SCENE_MODE: u32 = 0xffc008;
/// The two places the attract texts and the challenger watch go on from.
pub(crate) const PROMPT_NEXT: u32 = 0xff8f20;
pub(crate) const JOIN_NEXT: u32 = 0xff8f24;
