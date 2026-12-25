//! The vblank interrupt (0x3b052): each frame it counts the frame, runs the
//! button latches and the coin debounce, makes a requested palette load,
//! sends one queued sound command to the sound CPU, and counts the
//! sleeping slots down.
//!
//! The handler can hold. After a palette load it polls the system port's
//! bit 6, and repeats the load while the bit is low; then it polls the
//! Freeze switch, and spins while it is on. Both polls run with the
//! interrupt masked, so while one holds nothing else runs, and the next
//! vblank waits behind it. The engine runs the handler in steps that stop
//! at those reads ([`vblank_prefix`], [`vblank_read`], [`vblank_suffix`]),
//! and [`vblank_frame`] takes a held handler up again a frame later.
//!
//! The sound latch's write time is part of what MAME is compared on, so
//! the handler counts its 68000 cycles: the instruction costs of the path
//! the original takes ([`crate::cycles`]), which the pinned MAME reproduces exactly.

use super::layout::SLOT_COUNT;
use super::state::{Mode, SlotState};
use super::Slot;
use crate::cycles::vblank as cycles;
use crate::display::layers::{upload_palette, GFX_PALETTE_PULSE};
use crate::display::{gfx_off, gfx_on};
use crate::fighter::Bus;
use crate::inputs::buttons::{copy_in1, latch_buttons};
use crate::inputs::coins::CoinSlot;
use crate::tasks::Io;

/// The system port's bit 7: set, the handler skips its work.
const SYSTEM_SKIP: u16 = 0x80;
/// The system port's bit 6: low, a palette load repeats. MAME's port has
/// it high.
pub(crate) const SYSTEM_PALETTE_DONE: u16 = 0x40;
/// DSW1's Freeze switch (bit 14, active low).
const FREEZE_OFF: u16 = 0x4000;
/// The two coin inputs: (their coin slot, IN0's bit, the coin
/// control's lockout bit).
const COINS: [(CoinSlot, u16, u16); 2] =
    [(CoinSlot(0), 0x0001, 0x0010), (CoinSlot(1), 0x0002, 0x0020)];

/// One frame's sound-latch write: the byte, and the 68000 cycles from the
/// handler's first instruction (0x3b052) to the write's bus cycle. The
/// interrupt's acceptance latency before the first instruction is not part
/// of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatchWrite {
    pub value: u8,
    pub cycles: u32,
}

/// The two port reads that can hold the vblank handler, which polls them
/// with the interrupt masked until they let it go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VblankRead {
    /// 0x3b3a2: the system port's bit 6, after a palette load. While it is
    /// low the load repeats (0x3b378), with gfxctrl bit 1 set then cleared
    /// before each copy. MAME's port has the bit high.
    Palette,
    /// 0x3b100: DSW1's Freeze switch (bit 14, active low). While it is on
    /// the handler spins.
    Freeze,
}

/// A vblank handler stopped before one of its holding reads: the cycles
/// from its first instruction to the read, and which read. While the read
/// says to wait, game memory and the scheduler stand still, and the next
/// vblank is held behind this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldVblank {
    pub cycles: u32,
    pub at: VblankRead,
}

crate::canonical::canonical_enum!(VblankRead, "VblankRead.v1";
    Palette => 0,
    Freeze => 1,
);

crate::canonical::canonical_struct!(HeldVblank, "HeldVblank.v1", {
    cycles, at,
});

/// Where the vblank handler is after one of its steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VblankStep {
    /// The system port's bit 7 was set, and the handler skipped the rest of
    /// its work to its return.
    Skipped,
    /// Before a holding read. `waited`: the read just made said to wait, so
    /// the handler loops back to it.
    Read { held: HeldVblank, waited: bool },
    /// Past the holding reads, with the cycles so far: the suffix
    /// ([`vblank_suffix`]) is next.
    Ready(u32),
}

impl VblankStep {
    fn before(cycles: u32, at: VblankRead) -> VblankStep {
        VblankStep::Read {
            held: HeldVblank { cycles, at },
            waited: false,
        }
    }
}

/// The handler's work up to its first holding read: the frame byte; the
/// button latches; both coin inputs' debounce; the system port's skip; and
/// a requested palette load, the request consumed. Then the palette read
/// (after a load) or the Freeze read is next ([`vblank_read`]).
///
/// ROM: maincpu 0x3b052..0x3b05a (pass 2); maincpu 0x3b0cc..0x3b100 (pass 2); maincpu 0x3b362..0x3b378 (pass 2); maincpu 0x3b38c..0x3b3a2 (pass 2)
pub(crate) fn vblank_prefix(bus: &mut Bus, io: &Io) -> VblankStep {
    let mut cycles = cycles::ENTRY;
    let system = &mut bus.game.system;
    system.frame_byte = system.frame_byte.wrapping_add(1);
    cycles += latch_buttons(bus, io.in0, io.in1);
    for (slot, input, enable) in COINS {
        // MAME's coin_w (0xc00011, the low byte of 0xc00010) locks a coin
        // out through coin_lockout_w(0/1, ~data & 0x10/0x20), which keeps
        // the active-low IN0 coin bit high (released) while it lasts.
        let released = io.in0 & input != 0 || *bus.coin_ctrl & enable == 0;
        cycles += cycles::COIN_CALL + slot.debounce(bus, released);
    }
    if io.system & SYSTEM_SKIP != 0 {
        return VblankStep::Skipped;
    }
    cycles += cycles::SKIP_TEST + cycles::REQUEST_TEST;
    if !bus.game.system.palette.pending {
        return VblankStep::before(cycles + cycles::NO_REQUEST, VblankRead::Freeze);
    }
    cycles += cycles::REQUEST_CALL + cycles::PALETTE_COPY;
    bus.game.system.palette.pending = false;
    palette_copy(bus);
    VblankStep::before(cycles, VblankRead::Palette)
}

/// The palette load's copy, from the requested ROM source into the palette
/// at the requested offset. A repeat uses the same two fields: no code
/// changes them while the handler holds.
fn palette_copy(bus: &mut Bus) {
    let request = bus.game.system.palette;
    upload_palette(bus, request.source, request.offset);
}

/// One holding read of the handler, made with the ports as they are now.
/// The palette read goes on to the Freeze read when bit 6 is high; when it
/// is low, the load repeats (gfxctrl bit 1 on, then off, then the copy)
/// and the read is next again. The Freeze read lets the suffix run when the
/// switch is off. Cycles spent waiting are not counted: on the board they
/// depend on how long the port stays as it is.
///
/// ROM: maincpu 0x3b100..0x3b10a (pass 2); maincpu 0x3b378..0x3b38c (pass 2); maincpu 0x3b3a2..0x3b3ae (pass 2)
pub(crate) fn vblank_read(bus: &mut Bus, io: &Io, held: HeldVblank) -> VblankStep {
    match held.at {
        VblankRead::Palette if io.system & SYSTEM_PALETTE_DONE != 0 => {
            VblankStep::before(held.cycles + cycles::PALETTE_READ, VblankRead::Freeze)
        }
        VblankRead::Palette => {
            gfx_on(bus, GFX_PALETTE_PULSE);
            gfx_off(bus, GFX_PALETTE_PULSE);
            palette_copy(bus);
            VblankStep::Read { held, waited: true }
        }
        VblankRead::Freeze if io.dsw1 & FREEZE_OFF != 0 => {
            VblankStep::Ready(held.cycles + cycles::FREEZE_READ)
        }
        VblankRead::Freeze => VblankStep::Read { held, waited: true },
    }
}

/// What one frame's vblank did, for the machines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VblankFrame {
    /// The handler is holding at a read: nothing else runs this frame.
    pub held: Option<HeldVblank>,
    /// The sound-latch writes, in bus order: one for a vblank that
    /// finished; two when a held handler finished and the vblank held
    /// behind it ran (its cycles counted from the first's origin); none
    /// for a handler that holds or skipped its work.
    pub latches: Vec<LatchWrite>,
}

impl VblankFrame {
    fn quiet(held: Option<HeldVblank>) -> VblankFrame {
        VblankFrame {
            held,
            latches: Vec::new(),
        }
    }
}

/// One frame's vblank: a new handler, or the one `held` from an earlier
/// frame taken up at its read. A handler runs through its holding reads
/// with this frame's ports until one says to wait, which holds it to the
/// next frame. A held handler that finishes lets the vblank held behind it
/// run at once, as `rte` takes the pending interrupt.
pub(crate) fn vblank_frame(bus: &mut Bus, io: &Io, held: Option<HeldVblank>) -> VblankFrame {
    let resumed = held.is_some();
    let mut step = match held {
        Some(h) => vblank_read(bus, io, h),
        None => vblank_prefix(bus, io),
    };
    let first = loop {
        match step {
            VblankStep::Read { held, waited: true } => return VblankFrame::quiet(Some(held)),
            VblankStep::Read { held, .. } => step = vblank_read(bus, io, held),
            VblankStep::Skipped => return VblankFrame::quiet(None),
            VblankStep::Ready(cycles) => break vblank_suffix(bus, io, cycles),
        }
    };
    if !resumed {
        return VblankFrame {
            held: None,
            latches: vec![first.latch],
        };
    }
    let mut pending = vblank_frame(bus, io, None);
    if let Some(l) = pending.latches.first_mut() {
        l.cycles += first.latch.cycles + first.held_entry_cycles;
    }
    pending.latches.insert(0, first.latch);
    pending
}

pub(crate) struct VblankSuffix {
    pub latch: LatchWrite,
    /// Cycles from this write's bus cycle to a held vblank handler's first
    /// fetch, including this handler's work after the write and its `rte`.
    pub held_entry_cycles: u32,
}

/// The handler's work after its holding reads, with `cycles` the
/// handler's so far: the IN1 copy, one sound command sent to the latch,
/// the frame-done byte cleared, the vblank flag set, the frame word
/// counted, and the sleeping slots counted down, those reaching zero made
/// ready. Also counts the path to a held interrupt taken after the
/// handler's `rte`.
///
/// ROM: maincpu 0x3b15a..0x3b19a (pass 2)
pub(crate) fn vblank_suffix(bus: &mut Bus, io: &Io, mut cycles: u32) -> VblankSuffix {
    copy_in1(bus, io.in1);
    cycles += cycles::IN1_COPY
        + if bus.game.system.mode == Mode::Game {
            cycles::IN_GAME
        } else {
            cycles::NOT_IN_GAME
        };
    cycles += cycles::WRITE_OFFSET;
    let index = bus.game.system.sounds.read;
    let latch = bus.pop_sound();
    let next = bus.game.system.sounds.read;
    let sent = next != index;

    let mut after = cycles::AFTER_WRITE
        + if sent {
            cycles::SOMETHING_SENT
        } else {
            cycles::NOTHING_SENT
        };
    if sent {
        // The wrap: the index back at the ring's start.
        after += cycles::SENT
            + if next == 0 {
                cycles::RING_END
            } else {
                cycles::INSIDE_THE_RING
            };
    }
    after += cycles::FLAGS;

    let system = &mut bus.game.system;
    system.frame_done = false;
    system.vblank_done = true;
    system.frame_word = system.frame_word.wrapping_add(1);
    for slot in Slot::all() {
        after += cycles::SLOT_TEST;
        let record = slot.record_mut(bus);
        if record.state == SlotState::Sleeping {
            after += cycles::SLOT_ASLEEP;
            record.sleep = record.sleep.wrapping_sub(1);
            if record.sleep == 0 {
                after += cycles::WOKEN;
                record.state = SlotState::Ready;
            } else {
                after += cycles::SLEEPS_ON;
            }
        } else {
            after += cycles::SLOT_AWAKE;
        }
        after += if slot.0 + 1 == SLOT_COUNT {
            cycles::LAST_SLOT
        } else {
            cycles::NEXT_SLOT
        };
    }
    after += cycles::EXIT;
    VblankSuffix {
        latch: LatchWrite {
            value: latch,
            cycles,
        },
        held_entry_cycles: after,
    }
}
