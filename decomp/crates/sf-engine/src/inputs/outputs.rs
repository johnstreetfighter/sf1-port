//! The coin control and the auxiliary control. Both ports can only be
//! written, so the program keeps a copy of each and changes bits through
//! it.

use crate::fighter::Bus;

/// The coin control's bits that let the coins in: on below 9 credits, off
/// from there.
pub(crate) const COINS_ON: u16 = 0x7070;
/// The bits tested to see whether the coins are on.
pub(crate) const COINS_ON_TEST: u16 = 0x01e0;

/// Set the coin control's `bits`.
///
/// ROM: maincpu 0x3b654..0x3b664 (pass 2)
pub(crate) fn coin_control_on(bus: &mut Bus, bits: u16) {
    write_coin_control(bus, bus.game.inputs.coin_control | bits);
}

/// Clear the coin control's `bits`.
///
/// ROM: maincpu 0x3b6a2..0x3b6b4 (pass 2)
pub(crate) fn coin_control_off(bus: &mut Bus, bits: u16) {
    write_coin_control(bus, bus.game.inputs.coin_control & !bits);
}

fn write_coin_control(bus: &mut Bus, value: u16) {
    bus.game.inputs.coin_control = value;
    *bus.coin_ctrl = value;
}

/// Set the auxiliary control's `bits`. The board does nothing with its
/// port, so the engine keeps only the copy.
///
/// ROM: maincpu 0x3b664..0x3b674 (pass 2)
pub(crate) fn aux_control_on(bus: &mut Bus, bits: u16) {
    bus.game.inputs.aux_control |= bits;
}

/// Clear the auxiliary control's `bits`.
///
/// ROM: maincpu 0x3b6b4..0x3b6c6 (pass 2)
pub(crate) fn aux_control_off(bus: &mut Bus, bits: u16) {
    bus.game.inputs.aux_control &= !bits;
}
