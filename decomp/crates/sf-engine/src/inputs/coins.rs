//! The coin slots and the credits. The vblank debounces each coin input
//! into its slot's pending coins; slot 7's task ([`super::random`]) counts
//! those towards the slot's price, gives the credits, and pulses the
//! slot's coin counter.

use super::layout::{COINAGE_TABLE, COUNTER_BITS};
use super::outputs::{coin_control_off, coin_control_on, COINS_ON, COINS_ON_TEST};
use super::state::{CoinRecord, COIN_SLOT_COUNT};
use crate::cycles::coins as cycles;
use crate::fighter::Bus;

/// A coin input held for this many frames is jammed: its release gives no
/// coin.
pub(crate) const JAMMED: u8 = 100;
/// The credits at which the coins are switched off.
pub(crate) const CREDIT_LIMIT: u16 = 9;
/// The sound of a coin and of a service credit.
pub(crate) const COIN_SOUND: u16 = 0x0f;

/// One of the four coin slots, by number. Its counts are its
/// [`CoinRecord`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CoinSlot(pub(crate) u8);

impl CoinSlot {
    pub(crate) const FIRST: CoinSlot = CoinSlot(0);

    pub(crate) fn all() -> impl Iterator<Item = CoinSlot> {
        (0..COIN_SLOT_COUNT as u8).map(CoinSlot)
    }

    /// The slot after this one, if any.
    pub(crate) fn next(self) -> Option<CoinSlot> {
        (self.0 + 1 < COIN_SLOT_COUNT as u8).then_some(CoinSlot(self.0 + 1))
    }

    pub(crate) fn record<'a>(self, bus: &'a mut Bus) -> &'a mut CoinRecord {
        &mut bus.game.inputs.coin_slots[self.0 as usize]
    }

    /// The coin control's bit that drives the slot's counter.
    pub(crate) fn counter_bit(self, bus: &Bus) -> u16 {
        bus.rom
            .word(COUNTER_BITS + 2 * (COIN_SLOT_COUNT as u32 - 1 - u32::from(self.0)))
    }

    /// One frame of the slot's coin input: held, its frames are counted;
    /// released, a coin is pending, unless the input was jammed. Returns
    /// the 68000 cycles it takes, for the vblank's account.
    ///
    /// ROM: maincpu 0x3b31a..0x3b362 (pass 2)
    pub(crate) fn debounce(self, bus: &mut Bus, released: bool) -> u32 {
        let slot = self.record(bus);
        if !released {
            // Signed, as the original compares.
            if (slot.held as i8) < JAMMED as i8 {
                slot.held = slot.held.wrapping_add(1);
                return cycles::INPUT_HELD + cycles::HOLD_COUNTED;
            }
            return cycles::INPUT_HELD + cycles::HOLD_JAMMED;
        }
        if slot.held == 0 {
            return cycles::INPUT_RELEASED + cycles::NOTHING_HELD;
        }
        let branch = if slot.held == JAMMED {
            cycles::RELEASE_JAMMED
        } else if long_enough(slot) {
            slot.pending = slot.pending.wrapping_add(1);
            cycles::RELEASE_COIN
        } else {
            cycles::RELEASE_REFUSED
        };
        slot.held = 0;
        cycles::INPUT_RELEASED + cycles::RELEASE_TEST + branch + cycles::RELEASE_END
    }

    /// The slot's turn in slot 7's task: with a coin pending and room for
    /// credits, count the coin and owe the counter a pulse, and at the
    /// slot's price give its credits. Below the credit limit it also
    /// switches the coins back on, if they are off.
    ///
    /// ROM: maincpu 0x4827c..0x48326 (pass 2)
    pub(crate) fn count_coin(self, bus: &mut Bus) {
        if credits_full(bus) {
            return;
        }
        if bus.game.inputs.coin_control & COINS_ON_TEST == 0 {
            coin_control_on(bus, COINS_ON);
        }
        let slot = self.record(bus);
        if slot.pending == 0 {
            return;
        }
        slot.pending -= 1;
        slot.counted = slot.counted.wrapping_add(1);
        slot.pulses = slot.pulses.wrapping_add(1);
        let paid = slot.counted == slot.price;
        if paid {
            slot.counted = 0;
        }
        let award = slot.award;
        bus.queue_sound_unfiltered(COIN_SOUND);
        if !paid {
            return;
        }
        // The award is a signed byte counted as an unsigned word, so a
        // negative one would run to the credit limit: kept deliberately.
        // The coinage table's are 1 to 9.
        for _ in 0..award as i8 as u16 {
            bus.game.inputs.add_credit();
            if credits_full(bus) {
                coin_control_off(bus, COINS_ON);
                break;
            }
        }
    }

    /// Start a pulse of the slot's coin counter, if it is owed one; slot
    /// 7's task ends it ([`CoinSlot::end_counter_pulse`]) 6 frames later.
    ///
    /// ROM: maincpu 0x48326..0x48344 (pass 2)
    pub(crate) fn start_counter_pulse(self, bus: &mut Bus) -> bool {
        let slot = self.record(bus);
        if slot.pulses == 0 {
            return false;
        }
        slot.pulses -= 1;
        coin_control_on(bus, self.counter_bit(bus));
        true
    }

    /// ROM: maincpu 0x48344..0x4834e (pass 2)
    pub(crate) fn end_counter_pulse(self, bus: &mut Bus) {
        coin_control_off(bus, self.counter_bit(bus));
    }
}

/// Whether the coin was held long enough to count. The original means to
/// ask for two frames, but it compares the word of the held frames and the
/// pending coins with 2, so one frame is enough: kept deliberately. The
/// comparison is signed, which only a count past [`JAMMED`] would show.
fn long_enough(slot: &CoinRecord) -> bool {
    i16::from_be_bytes([slot.held, slot.pending]) >= 2
}

/// Whether the credits have reached the limit. The word holds two decimal
/// digits, so any second digit is past it too.
pub(crate) fn credits_full(bus: &Bus) -> bool {
    bus.game.inputs.credits.low_digits() >= CREDIT_LIMIT
}

/// The service switch's credit, and its sound.
///
/// ROM: maincpu 0x481f4..0x4820c (pass 2)
pub(crate) fn service_credit(bus: &mut Bus) {
    bus.game.inputs.add_credit();
    bus.queue_sound_unfiltered(COIN_SOUND);
}

/// The first two slots' prices and awards from DSW1's coinage switches
/// (active low): bits 0 to 2 for the first, 3 to 5 for the second.
///
/// ROM: maincpu 0x3b2e4..0x3b31a (pass 2)
pub(crate) fn decode_coinage(bus: &mut Bus, dsw1: u16) {
    for (slot, shift) in [(CoinSlot(0), 0), (CoinSlot(1), 3)] {
        let setting = (!dsw1 >> shift) & 7;
        let coinage = bus.rom.word(COINAGE_TABLE + 2 * setting as u32);
        let slot = slot.record(bus);
        [slot.price, slot.award] = coinage.to_be_bytes();
    }
}
