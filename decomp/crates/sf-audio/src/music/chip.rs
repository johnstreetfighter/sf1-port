//! The chip write and the routines built on it: mute and key off, and the
//! music's versions that leave a channel an effect owns alone.

use super::cost;
use super::layout::{global, reg};
use super::{MusicBus, MusicCpu, INDIRECT_ACCESS};

impl MusicCpu {
    /// Wait until the chip is not busy (status bit 7, polled), then write
    /// `data` to `register`.
    ///
    /// ROM: audiocpu 0x00fc..0x010e (pass 2)
    pub(super) fn chip_write(&mut self, bus: &mut impl MusicBus, register: u8, data: u8) {
        self.spend(bus, cost::chip_write::ENTER);
        loop {
            let status = bus.status(self.t + INDIRECT_ACCESS);
            self.spend(bus, cost::chip_write::TEST_BUSY);
            if status & 0x80 != 0 {
                self.spend(bus, cost::BRANCH);
            } else {
                self.spend(bus, cost::NO_BRANCH);
                break;
            }
        }
        self.spend(bus, cost::chip_write::TO_ADDRESS);
        bus.write(self.t + INDIRECT_ACCESS, 0, register);
        self.spend(bus, cost::chip_write::TO_DATA);
        bus.write(self.t + INDIRECT_ACCESS, 1, data);
        self.spend(bus, cost::chip_write::LEAVE);
    }

    /// Total level 0x7f on the channel's four operators.
    ///
    /// ROM: audiocpu 0x009d..0x00b9 (pass 2)
    pub(super) fn mute(&mut self, bus: &mut impl MusicBus, channel: u8) {
        self.spend(bus, cost::mute::ENTER);
        let mut register = reg::TOTAL_LEVEL.wrapping_add(channel);
        for operator in 0..4 {
            self.spend(bus, cost::mute::WRITE);
            self.chip_write(bus, register, 0x7f);
            register = register.wrapping_add(reg::OPERATOR_STEP);
            self.spend(bus, cost::mute::NEXT_OPERATOR + cost::again(operator < 3));
        }
        self.spend(bus, cost::RETURN);
    }

    /// Key off: register 8 = the channel, with no operators.
    ///
    /// ROM: audiocpu 0x00b9..0x00ca (pass 2)
    pub(super) fn key_off(&mut self, bus: &mut impl MusicBus, channel: u8) {
        self.spend(bus, cost::key_off::ENTER);
        self.chip_write(bus, reg::KEY_ON, channel);
        self.spend(bus, cost::key_off::LEAVE);
    }

    /// Does an effect own the music's current channel (the ownership bit
    /// 7)? The music's write is then skipped: the original drops its return
    /// into IY and returns to its caller's caller. Spends the check and its
    /// exit (`ex af,af'` at either end).
    ///
    /// ROM: audiocpu 0x0a10..0x0a1a (pass 2)
    pub(super) fn effect_owns_channel(&mut self, bus: &mut impl MusicBus) -> bool {
        self.spend(bus, cost::effect_owns_channel::CHECK);
        if self.byte(global::OWNED) & global::OWNS_CURRENT == 0 {
            self.spend(bus, cost::effect_owns_channel::FREE);
            false
        } else {
            self.spend(bus, cost::effect_owns_channel::OWNED);
            observe!(self.owned_skips += 1);
            true
        }
    }

    /// The music's chip write: skipped on a channel an effect owns (the
    /// caller spends its `call`).
    ///
    /// ROM: audiocpu 0x09f8..0x0a00 (pass 2)
    pub(super) fn music_write(&mut self, bus: &mut impl MusicBus, register: u8, data: u8) {
        if !self.effect_owns_channel(bus) {
            self.spend(bus, cost::JUMP);
            self.chip_write(bus, register, data);
        }
    }

    /// The music's key off: skipped on a channel an effect owns.
    ///
    /// ROM: audiocpu 0x0a00..0x0a08 (pass 2)
    pub(super) fn music_key_off(&mut self, bus: &mut impl MusicBus, channel: u8) {
        if !self.effect_owns_channel(bus) {
            self.spend(bus, cost::JUMP);
            self.key_off(bus, channel);
        }
    }

    /// The music's mute, skipped on a channel an effect owns; true when it
    /// was. Nothing calls it: no `call`, jump or table in the ROM names
    /// 0x0a08, so only the differential tests run it.
    ///
    /// ROM: audiocpu 0x0a08..0x0a10 (pass 2)
    #[cfg_attr(not(feature = "seam"), allow(dead_code))]
    pub(super) fn music_mute(&mut self, bus: &mut impl MusicBus, channel: u8) -> bool {
        if self.effect_owns_channel(bus) {
            return true;
        }
        self.spend(bus, cost::JUMP);
        self.mute(bus, channel);
        false
    }
}
