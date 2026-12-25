//! What the scheduler, the vblank, the sound queue and the boot keep: the
//! slot table, the frame counts, the vblank's requests, the queue, and the
//! settings the boot takes from the DIP switches; and where the original
//! keeps each in work RAM, for `load` and `project` alone (ADR-0006).

use super::layout::SLOT_COUNT;
#[cfg(any(test, feature = "projection"))]
use super::Slot;
use crate::canonical::{canonical_enum, canonical_struct};
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// Where the original keeps the state.
#[cfg(any(test, feature = "projection"))]
pub(crate) mod address {
    pub(crate) const VBLANK_FLAG: u32 = 0xff8000;
    pub(crate) const CURRENT_SLOT: u32 = 0xff8001;
    pub(crate) const FRAME_BYTE: u32 = 0xff8002;
    pub(crate) const MODE: u32 = 0xff8003;
    pub(crate) const FRAME_WORD: u32 = 0xff8004;
    /// The 16 task slots, 0x10 bytes each: the state byte, the sleep count,
    /// a sleeper's status register, the entry (a sleeper's place), its user
    /// stack pointer, and four bytes nothing uses.
    pub(crate) const SLOT_TABLE: u32 = 0xff8006;
    pub(crate) const SLOTS_END: u32 = 0xff8106;
    pub(crate) const SLOT_SIZE: u32 = 0x10;
    pub(crate) const BOOT_COUNT: u32 = 0xff8622;
    pub(crate) const FRAME_DONE: u32 = 0xff8632;
    pub(crate) const PALETTE_REQUEST: u32 = 0xff8633;
    pub(crate) const PALETTE_SOURCE: u32 = 0xff8634;
    pub(crate) const PALETTE_OFFSET: u32 = 0xff8638;
    /// The queue's read and write indices, byte offsets into its 16 words.
    pub(crate) const SOUND_READ: u32 = 0xff865e;
    pub(crate) const SOUND_WRITE: u32 = 0xff8660;
    pub(crate) const SOUND_QUEUE: u32 = 0xff8662;
    pub(crate) const GRAPHICS: u32 = 0xff8682;
    pub(crate) const ROUND_TIME: u32 = 0xff8e1c;
    pub(crate) const DIFFICULTY_SWITCH: u32 = 0xff8f28;
    pub(crate) const CONTINUES_BEFORE: u32 = 0xffc000;
    pub(crate) const BUY_INS_BEFORE: u32 = 0xffc001;
    pub(crate) const TWO_COUNTRIES: u32 = 0xffc005;
    pub(crate) const DIFFICULTY: u32 = 0xffc007;
}
#[cfg(any(test, feature = "projection"))]
use address::*;

/// [`VBLANK_FLAG`]'s value once the vblank has run.
#[cfg(any(test, feature = "projection"))]
pub(crate) const VBLANK_DONE: u8 = 0x88;

/// The state of the scheduler, the vblank and the sound queue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct System {
    /// The vblank has run since the scan of the slots started. The original
    /// has 0x88 for it and 0 for not, the only two values its code writes
    /// (0x3b15e and 0x3b19e).
    pub(crate) vblank_done: bool,
    /// The slot the scheduler last took (0 to 15).
    pub(crate) current_slot: u8,
    /// The vblank's two counts of the frames: one counted first, one last.
    pub(crate) frame_byte: u8,
    pub(crate) frame_word: u16,
    pub(crate) mode: Mode,
    pub(crate) slots: [SlotRecord; SLOT_COUNT as usize],
    /// The count of boots.
    pub(crate) boots: u16,
    /// The fight has done its work for this frame; the vblank clears it.
    /// The original's loops go round without their sleep once it is cleared
    /// (0x3ea20, 0x3eaea); the engine's frame never runs over, so it is not
    /// read here.
    /// 0xff and 0 are all the code writes.
    pub(crate) frame_done: bool,
    pub(crate) palette: PaletteRequest,
    pub(crate) sounds: SoundQueue,
    /// The graphics control as last written: its port can only be written.
    pub(crate) graphics: u8,
}

canonical_struct!(System, "System.v1", {
    vblank_done, current_slot, frame_byte, frame_word, mode, slots, boots,
    frame_done, palette, sounds, graphics,
});

/// What the machine is doing. The original's byte is 0 at power-on and after
/// a game over (0x3f33c), 0xff from the start screen on (0x3dec6) and 0x55
/// from the service mode's RAM test on (0x483d8); no other code writes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Attract,
    Game,
    Service,
}

canonical_enum!(Mode, "Mode.v1"; Attract => 0, Game => 1, Service => 2);

impl Mode {
    #[cfg(any(test, feature = "projection"))]
    fn load(byte: u8) -> Self {
        match byte {
            0 => Mode::Attract,
            0xff => Mode::Game,
            _ => Mode::Service,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn byte(self) -> u8 {
        match self {
            Mode::Attract => 0,
            Mode::Game => 0xff,
            Mode::Service => 0x55,
        }
    }
}

/// One slot of the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SlotRecord {
    pub(crate) state: SlotState,
    /// The frames left to sleep. A killed slot keeps what it had.
    pub(crate) sleep: u8,
    /// A new task's entry address. The original puts a sleeper's place here
    /// too; the engine holds that as the task's continuation, and leaves
    /// the entry.
    pub(crate) entry: u32,
}

canonical_struct!(SlotRecord, "SlotRecord.v1", { state, sleep, entry });

/// A slot's state. The original's bytes are 0, 1, 2, 4 and 8, all its code
/// writes (0x3b220, 0x3b246, 0x3b268, 0x3b2a8, 0x3b1de and 0x3b186). It takes a
/// slot with either of the low two bits set, and counts down one in exactly
/// 8.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SlotState {
    #[default]
    Empty,
    /// Spawned, not yet entered.
    New,
    /// Its sleep is over.
    Ready,
    /// Taken by the scheduler.
    Running,
    Sleeping,
}

canonical_enum!(SlotState, "SlotState.v1";
    Empty => 0, New => 1, Ready => 2, Running => 3, Sleeping => 4,
);

impl SlotState {
    #[cfg(any(test, feature = "projection"))]
    fn load(byte: u8) -> Self {
        match byte {
            8 => SlotState::Sleeping,
            4 => SlotState::Running,
            b if b & 1 != 0 => SlotState::New,
            b if b & 2 != 0 => SlotState::Ready,
            _ => SlotState::Empty,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn byte(self) -> u8 {
        match self {
            SlotState::Empty => 0,
            SlotState::New => 1,
            SlotState::Ready => 2,
            SlotState::Running => 4,
            SlotState::Sleeping => 8,
        }
    }
}

/// The palette load the vblank is to make.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaletteRequest {
    /// Asked for, and not yet made. 0xff and 0 are all the code writes.
    pub(crate) pending: bool,
    /// The colours in ROM, and where they go in the palette RAM. Both stay
    /// after the load.
    pub(crate) source: u32,
    pub(crate) offset: u16,
}

canonical_struct!(PaletteRequest, "PaletteRequest.v1", { pending, source, offset });

/// The words of the sound queue's ring.
pub(crate) const SOUND_RING: usize = 16;
/// A free word in the ring.
pub(crate) const SOUND_FREE: u16 = 0xffff;

/// The sound queue: a ring of command words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SoundQueue {
    /// The next word to send, and the next to fill (0 to 15). The original
    /// has them as byte offsets, which only its clears (0x3b78a, 0x3b78e)
    /// and its steps of 2, wrapping at 0x20 (0x3b156, 0x3b81e), write.
    pub(crate) read: u8,
    pub(crate) write: u8,
    pub(crate) ring: [u16; SOUND_RING],
}

canonical_struct!(SoundQueue, "SoundQueue.v1", { read, write, ring });

/// The settings the boot takes from the DIP switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Settings {
    /// The difficulty (0 to 3) of the game played now, and the switches'.
    /// The attract mode's fight has one of its own.
    pub(crate) difficulty: u8,
    pub(crate) difficulty_switch: u8,
    /// The round's time (0 to 3).
    pub(crate) round_time: u8,
    /// The country from which a lost game no longer continues, and the one
    /// from which a second player no longer joins.
    pub(crate) continues_before: u8,
    pub(crate) buy_ins_before: u8,
    /// Two countries to start from, not four. The original has 0xff for
    /// two and 0 for four, all its code writes (0x3c19e, 0x3c1a8).
    pub(crate) two_countries: bool,
}

canonical_struct!(Settings, "Settings.v1", {
    difficulty, difficulty_switch, round_time, continues_before,
    buy_ins_before, two_countries,
});

impl System {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let word = |a| image::word(work, a);
        let index = |a| (word(a) as usize / 2 % SOUND_RING) as u8;
        System {
            vblank_done: image::byte(work, VBLANK_FLAG) == VBLANK_DONE,
            current_slot: image::byte(work, CURRENT_SLOT),
            frame_byte: image::byte(work, FRAME_BYTE),
            frame_word: word(FRAME_WORD),
            mode: Mode::load(image::byte(work, MODE)),
            slots: std::array::from_fn(|k| {
                let at = SLOT_TABLE + k as u32 * SLOT_SIZE;
                SlotRecord {
                    state: SlotState::load(image::byte(work, at)),
                    sleep: image::byte(work, at + 1),
                    entry: image::long(work, at + 4),
                }
            }),
            boots: word(BOOT_COUNT),
            frame_done: image::byte(work, FRAME_DONE) != 0,
            palette: PaletteRequest {
                pending: image::byte(work, PALETTE_REQUEST) != 0,
                source: image::long(work, PALETTE_SOURCE),
                offset: word(PALETTE_OFFSET),
            },
            sounds: SoundQueue {
                read: index(SOUND_READ),
                write: index(SOUND_WRITE),
                ring: std::array::from_fn(|k| word(SOUND_QUEUE + 2 * k as u32)),
            },
            graphics: image::byte(work, GRAPHICS),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        let flag = |on: bool, byte: u8| [if on { byte } else { 0 }];
        let mut set = |a, bytes: &[u8]| image::set(work, a, bytes);
        set(VBLANK_FLAG, &flag(self.vblank_done, VBLANK_DONE));
        set(CURRENT_SLOT, &[self.current_slot]);
        set(FRAME_BYTE, &[self.frame_byte]);
        set(MODE, &[self.mode.byte()]);
        set(FRAME_WORD, &self.frame_word.to_be_bytes());
        for (at, slot) in (SLOT_TABLE..).step_by(SLOT_SIZE as usize).zip(&self.slots) {
            set(at, &[slot.state.byte(), slot.sleep]);
            set(at + 4, &slot.entry.to_be_bytes());
        }
        set(BOOT_COUNT, &self.boots.to_be_bytes());
        set(FRAME_DONE, &flag(self.frame_done, 0xff));
        set(PALETTE_REQUEST, &flag(self.palette.pending, 0xff));
        set(PALETTE_SOURCE, &self.palette.source.to_be_bytes());
        set(PALETTE_OFFSET, &self.palette.offset.to_be_bytes());
        set(SOUND_READ, &[0, 2 * self.sounds.read]);
        set(SOUND_WRITE, &[0, 2 * self.sounds.write]);
        for (at, word) in (SOUND_QUEUE..).step_by(2).zip(self.sounds.ring) {
            set(at, &word.to_be_bytes());
        }
        set(GRAPHICS, &[self.graphics]);
    }

    /// Whether this state is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        match address {
            // The state, the sleep count and the entry.
            SLOT_TABLE..SLOTS_END => matches!((address - SLOT_TABLE) % SLOT_SIZE, 0 | 1 | 4..=7),
            VBLANK_FLAG..SLOT_TABLE
            | BOOT_COUNT..=0xff8623
            | FRAME_DONE..=0xff8639
            | SOUND_READ..=GRAPHICS => true,
            _ => false,
        }
    }
}

impl Settings {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let byte = |a| image::byte(work, a);
        Settings {
            difficulty: byte(DIFFICULTY),
            difficulty_switch: byte(DIFFICULTY_SWITCH),
            round_time: byte(ROUND_TIME),
            continues_before: byte(CONTINUES_BEFORE),
            buy_ins_before: byte(BUY_INS_BEFORE),
            two_countries: byte(TWO_COUNTRIES) != 0,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        for (address, byte) in [
            (DIFFICULTY, self.difficulty),
            (DIFFICULTY_SWITCH, self.difficulty_switch),
            (ROUND_TIME, self.round_time),
            (CONTINUES_BEFORE, self.continues_before),
            (BUY_INS_BEFORE, self.buy_ins_before),
            (TWO_COUNTRIES, if self.two_countries { 0xff } else { 0 }),
        ] {
            image::set(work, address, &[byte]);
        }
    }

    /// Whether these settings are what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        matches!(
            address,
            DIFFICULTY
                | DIFFICULTY_SWITCH
                | ROUND_TIME
                | CONTINUES_BEFORE
                | BUY_INS_BEFORE
                | TWO_COUNTRIES
        )
    }
}

/// Where the original keeps a slot.
#[cfg(any(test, feature = "projection"))]
impl Slot {
    #[cfg(feature = "seam")]
    /// The slot whose first byte is `address`, one of the table's.
    pub(crate) fn from_address(address: u32) -> Slot {
        let offset = address.wrapping_sub(SLOT_TABLE);
        assert!(
            offset.is_multiple_of(SLOT_SIZE) && offset < SLOT_COUNT as u32 * SLOT_SIZE,
            "{address:#x} is not a slot"
        );
        Slot((offset / SLOT_SIZE) as u8)
    }

    /// The slot's first byte.
    pub(crate) fn address(self) -> u32 {
        Slot::address_of(self.0 as u16)
    }

    /// The first byte of the slot numbered by the word `number`, as the
    /// original works it out: the number shifted left 4 within the word,
    /// then added sign-extended. A number from 0x800 up (none is) would
    /// land below the table or wrap within it: kept deliberately.
    ///
    /// ROM: maincpu 0x3b2be..0x3b2ca (pass 2)
    pub(crate) fn address_of(number: u16) -> u32 {
        let offset = (number << 4) as i16 as i32 as u32;
        debug_assert_eq!(SLOT_SIZE, 1 << 4);
        SLOT_TABLE.wrapping_add(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::WORK_BASE;

    /// A work RAM with every byte different from its neighbours', but those
    /// with a fixed set of values.
    fn image() -> Vec<u8> {
        let mut work: Vec<u8> = (0..0x6000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        let states = [0, 1, 2, 4, 8].into_iter().cycle();
        let slots = (SLOT_TABLE..SLOTS_END)
            .step_by(SLOT_SIZE as usize)
            .zip(states);
        let fixed = [
            (VBLANK_FLAG, 0x88),
            (MODE, 0x55),
            (FRAME_DONE, 0xff),
            (PALETTE_REQUEST, 0),
            (SOUND_READ, 0),
            (SOUND_READ + 1, 0x1e),
            (SOUND_WRITE, 0),
            (SOUND_WRITE + 1, 2),
            (TWO_COUNTRIES, 0xff),
        ];
        for (address, byte) in fixed.into_iter().chain(slots) {
            work[(address - WORK_BASE) as usize] = byte;
        }
        work
    }

    #[test]
    fn the_state_goes_back_to_the_bytes_it_came_from() {
        let work = image();
        let mut back: Vec<u8> = work.iter().map(|b| !b).collect();
        System::load(&work).project(&mut back);
        Settings::load(&work).project(&mut back);
        for (at, (was, is)) in work.iter().zip(&back).enumerate() {
            let address = WORK_BASE + at as u32;
            // What the types don't own they leave alone.
            let owned = System::owns(address) || Settings::owns(address);
            assert_eq!(*is, if owned { *was } else { !was }, "{address:#x}");
        }
    }
}
