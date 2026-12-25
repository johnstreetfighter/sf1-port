//! The sound queue: a ring of 16 command words. Any task
//! queues a command; each vblank sends one to the sound CPU's latch.

use super::state::{Mode, SoundQueue, SOUND_FREE, SOUND_RING};
use crate::fighter::Bus;

/// DSW1's attract-music switch (bit 9): off, the tunes 0x28..=0x3e are not
/// queued.
const ATTRACT_MUSIC_ON: u16 = 0x0200;
/// DSW1's demo-sounds switch (bit 13): set, nothing is queued in the
/// attract mode.
const DEMO_SOUNDS_OFF: u16 = 0x2000;
/// The tunes the attract-music switch holds back.
const ATTRACT_TUNES: std::ops::RangeInclusive<u16> = 0x28..=0x3e;

impl SoundQueue {
    /// The queue as the boot sets it up: every word free.
    pub(crate) fn empty() -> Self {
        SoundQueue {
            read: 0,
            write: 0,
            ring: [SOUND_FREE; SOUND_RING],
        }
    }

    /// The ring's index after `index`.
    fn next(index: u8) -> u8 {
        (index + 1) % SOUND_RING as u8
    }

    fn push(&mut self, cmd: u16) {
        self.ring[self.write as usize] = cmd;
        self.write = Self::next(self.write);
    }

    /// The word at the read index, freed unless it was.
    fn pop(&mut self) -> u16 {
        let word = std::mem::replace(&mut self.ring[self.read as usize], SOUND_FREE);
        if word != SOUND_FREE {
            self.read = Self::next(self.read);
        }
        word
    }
}

impl Bus<'_> {
    /// Queue a sound command, through the DIP switches' filters.
    ///
    /// ROM: maincpu 0x3b7c8..0x3b802 (pass 2)
    pub fn queue_sound(&mut self, cmd: u16) {
        if self.sound_allowed(cmd) {
            self.queue_sound_unfiltered(cmd);
        }
    }

    /// Whether the filters let `cmd` through.
    fn sound_allowed(&self, cmd: u16) -> bool {
        (self.dsw1 & ATTRACT_MUSIC_ON != 0 || !ATTRACT_TUNES.contains(&cmd))
            && (self.game.system.mode != Mode::Attract || self.dsw1 & DEMO_SOUNDS_OFF == 0)
    }

    /// Queue a sound command past the filters. A full ring is not checked:
    /// the write overwrites the word at the write index, kept deliberately.
    ///
    /// ROM: maincpu 0x3b802..0x3b828 (pass 2)
    pub fn queue_sound_unfiltered(&mut self, cmd: u16) {
        self.game.system.sounds.push(cmd);
    }

    /// Take the next queued command for the sound latch, its word freed;
    /// an empty ring gives 0xff (the low byte of a free word).
    ///
    /// ROM: maincpu 0x3b12c..0x3b15a (pass 2)
    pub fn pop_sound(&mut self) -> u8 {
        self.game.system.sounds.pop() as u8
    }
}
