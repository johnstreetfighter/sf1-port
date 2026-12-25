//! The original's RAM as the tests see it: an image made from the types,
//! looked at and changed by the original's addresses. Behind the features
//! `projection` and `seam`; the game has none of it.

use super::address::{OBJ_BASE, RAM_SIZE, WORK_BASE};
use super::{image, GameState};
use crate::fighter::{Bus, FighterSlot, Program};
use crate::machine::MachineState;

impl GameState {
    /// The RAM (0xff8000-0xffffff) as the original has it. Where it has a
    /// stack, a sleeping task's registers or nothing, this has 0.
    pub(crate) fn ram_image(&self) -> Vec<u8> {
        let mut ram = vec![0; RAM_SIZE];
        self.project(&mut ram);
        ram
    }

    /// Change bytes by their original address.
    fn poke(&mut self, address: u32, bytes: &[u8]) {
        let mut ram = self.ram_image();
        for (a, &byte) in (address..).zip(bytes) {
            assert!(GameState::owns(a), "no state is at {a:#x}");
            ram[(a - WORK_BASE) as usize] = byte;
        }
        *self = GameState::load(&ram);
    }
}

impl Program {
    /// The RAM projection of the state, in the original's layout.
    #[cfg(feature = "projection")]
    pub fn project(&self) -> crate::projection::Projection {
        let ram = self.game.ram_image();
        let (work, objects) = ram.split_at((OBJ_BASE - WORK_BASE) as usize);
        crate::projection::Projection::new(work, objects)
    }

    /// Write bytes of the RAM by their original address, for the tests that
    /// change a machine's memory.
    #[cfg(feature = "projection")]
    pub(crate) fn set_bytes(&mut self, state: &mut MachineState, address: u32, bytes: &[u8]) {
        self.bus(state).poke_bytes(address, bytes);
    }

    /// Write bytes of the object RAM, by their offset in it.
    #[cfg(feature = "projection")]
    pub(crate) fn set_object_bytes(
        &mut self,
        state: &mut MachineState,
        offset: usize,
        bytes: &[u8],
    ) {
        self.set_bytes(state, OBJ_BASE + offset as u32, bytes);
    }
}

impl Bus<'_> {
    /// [`GameState::ram_image`].
    pub(crate) fn ram_image(&self) -> Vec<u8> {
        self.game.ram_image()
    }

    /// The byte at an original address of the RAM.
    pub fn peek(&self, address: u32) -> u8 {
        image::byte(&self.ram_image(), address)
    }

    /// The word there.
    pub fn peek_word(&self, address: u32) -> u16 {
        image::word(&self.ram_image(), address)
    }

    /// Write bytes by their original address, where there is state.
    pub fn poke_bytes(&mut self, address: u32, bytes: &[u8]) {
        self.game.poke(address, bytes);
    }

    /// [`Bus::poke_bytes`] for one byte.
    pub fn poke(&mut self, address: u32, value: u8) {
        self.poke_bytes(address, &[value]);
    }

    /// The byte at `off` in the object of a fighter, by the object's offset,
    /// as the original has it: for the tests, like those after it.
    pub fn eb(&self, e: impl Into<u16>, off: u32) -> u8 {
        self.peek(OBJ_BASE + u32::from(e.into()) + off)
    }

    pub fn ew(&self, e: impl Into<u16>, off: u32) -> u16 {
        self.peek_word(OBJ_BASE + u32::from(e.into()) + off)
    }

    pub fn el(&self, e: impl Into<u16>, off: u32) -> u32 {
        let e = e.into();
        u32::from(self.ew(e, off)) << 16 | u32::from(self.ew(e, off + 2))
    }

    pub fn set_eb(&mut self, e: impl Into<u16>, off: u32, v: u8) {
        self.poke(OBJ_BASE + u32::from(e.into()) + off, v);
    }

    pub fn set_ew(&mut self, e: impl Into<u16>, off: u32, v: u16) {
        self.poke_bytes(OBJ_BASE + u32::from(e.into()) + off, &v.to_be_bytes());
    }

    pub fn set_el(&mut self, e: impl Into<u16>, off: u32, v: u32) {
        self.poke_bytes(OBJ_BASE + u32::from(e.into()) + off, &v.to_be_bytes());
    }

    /// The middle of a fighter's pose, across and down, for the tests.
    pub fn centre_x(&self, fighter: FighterSlot) -> u16 {
        self.fighter(fighter).centre_x()
    }

    pub fn centre_y(&self, fighter: FighterSlot) -> u16 {
        self.fighter(fighter).centre_y()
    }
}
