//! The program's arithmetic routines: shift-and-add multiply,
//! shift-and-subtract divides, and two that nothing calls.

use super::cost;
use super::{MusicBus, MusicCpu};

impl MusicCpu {
    /// `a` x `b`, 16 bits. Spends its body.
    ///
    /// ROM: audiocpu 0x010e..0x0117 (pass 2)
    pub(super) fn multiply(&mut self, bus: &mut impl MusicBus, a: u8, b: u8) -> u16 {
        self.spend(bus, cost::multiply::ENTER);
        let mut product = (a as u16) << 8;
        for bit in 0..8 {
            let carry = product & 0x8000 != 0;
            product <<= 1;
            if carry {
                self.spend(bus, cost::multiply::ADD);
                product = product.wrapping_add(b as u16);
            } else {
                self.spend(bus, cost::multiply::SHIFT);
            }
            self.spend(bus, cost::again(bit < 7));
        }
        self.spend(bus, cost::RETURN);
        product
    }

    /// (quotient, remainder) of `dividend` / `divisor`: the divisor shifted
    /// up to bit 15, then shift-and-subtract. Its one caller divides by
    /// 0x00ff. A divisor of 0 never reaches bit 15: the original loops
    /// forever, and so does this.
    ///
    /// ROM: audiocpu 0x0155..0x017d (pass 2)
    pub(super) fn divide(
        &mut self,
        bus: &mut impl MusicBus,
        dividend: u16,
        divisor: u16,
    ) -> (u16, u16) {
        self.spend(bus, cost::divide::ENTER);
        let mut divisor = divisor;
        let mut steps: u8 = 0;
        loop {
            steps = steps.wrapping_add(1);
            self.spend(bus, cost::divide::TEST_ALIGNED);
            if divisor & 0x8000 != 0 {
                self.spend(bus, cost::BRANCH);
                break;
            }
            self.spend(bus, cost::divide::ALIGN);
            divisor <<= 1;
        }
        let (mut remainder, mut quotient) = (dividend, 0u16);
        loop {
            self.spend(bus, cost::divide::SUBTRACT);
            if remainder >= divisor {
                self.spend(bus, cost::divide::FITS);
                remainder -= divisor;
                quotient |= 1;
            } else {
                self.spend(bus, cost::divide::PUT_BACK);
            }
            self.spend(bus, cost::divide::COUNT_STEP);
            steps -= 1;
            if steps == 0 {
                self.spend(bus, cost::BRANCH);
                break;
            }
            self.spend(bus, cost::divide::NEXT_STEP);
            quotient <<= 1;
            divisor >>= 1;
        }
        self.spend(bus, cost::divide::LEAVE);
        (quotient, remainder)
    }

    /// `remainder` x 256 / `divisor` to eight bits, 0 when `remainder` is 0.
    ///
    /// ROM: audiocpu 0x017d..0x019d (pass 2)
    pub(super) fn fraction(&mut self, bus: &mut impl MusicBus, remainder: u16, divisor: u16) -> u8 {
        self.spend(bus, cost::fraction::TEST_ZERO);
        if remainder == 0 {
            self.spend(bus, cost::RETURN_IF);
            return 0;
        }
        self.spend(bus, cost::fraction::ENTER);
        let mut rest = remainder;
        let mut fraction: u8 = 0;
        for bit in 0..8 {
            self.spend(bus, cost::fraction::SUBTRACT);
            fraction <<= 1;
            rest = rest.wrapping_shl(1);
            if rest >= divisor {
                self.spend(bus, cost::fraction::FITS);
                rest -= divisor;
                fraction |= 1;
            } else {
                self.spend(bus, cost::fraction::PUT_BACK);
            }
            self.spend(bus, cost::again(bit < 7));
        }
        self.spend(bus, cost::fraction::LEAVE);
        fraction
    }

    /// (quotient, remainder) of `dividend` / `divisor`, 8 bits: the divisor
    /// shifted up to bit 7, then shift-and-subtract. A divisor of 0 never
    /// reaches bit 7: the original loops forever, and so does this. No
    /// `call`, jump or table in the ROM names 0x0117, so only the
    /// differential tests run it.
    ///
    /// ROM: audiocpu 0x0117..0x0138 (pass 2)
    #[cfg_attr(not(feature = "seam"), allow(dead_code))]
    pub(super) fn divide_8(
        &mut self,
        bus: &mut impl MusicBus,
        dividend: u8,
        divisor: u8,
    ) -> (u8, u8) {
        self.spend(bus, cost::divide_8::ENTER);
        let (mut remainder, mut divisor, mut quotient, mut steps) = (dividend, divisor, 0u8, 0u8);
        loop {
            steps = steps.wrapping_add(1);
            self.spend(bus, cost::divide_8::TEST_ALIGNED);
            if divisor & 0x80 != 0 {
                self.spend(bus, cost::BRANCH);
                break;
            }
            self.spend(bus, cost::divide_8::ALIGN);
            divisor <<= 1;
        }
        loop {
            self.spend(bus, cost::divide_8::SUBTRACT);
            if remainder < divisor {
                self.spend(bus, cost::divide_8::PUT_BACK);
            } else {
                self.spend(bus, cost::divide_8::FITS);
                remainder -= divisor;
                quotient |= 1;
            }
            steps = steps.wrapping_sub(1);
            self.spend(bus, cost::divide_8::COUNT_STEP);
            if steps == 0 {
                self.spend(bus, cost::BRANCH);
                break;
            }
            self.spend(bus, cost::divide_8::NEXT_STEP);
            quotient <<= 1;
            divisor >>= 1;
        }
        self.spend(bus, cost::divide_8::LEAVE);
        (quotient, remainder)
    }

    /// `numerator` x 256 / `divisor` to eight bits (for `numerator` <
    /// `divisor`), 0 when `numerator` is 0. No `call`, jump or table in the
    /// ROM names 0x0138, so only the differential tests run it.
    ///
    /// ROM: audiocpu 0x0138..0x0155 (pass 2)
    #[cfg_attr(not(feature = "seam"), allow(dead_code))]
    pub(super) fn ratio_8(&mut self, bus: &mut impl MusicBus, numerator: u8, divisor: u8) -> u8 {
        self.spend(bus, cost::ratio_8::TEST_ZERO);
        if numerator == 0 {
            self.spend(bus, cost::RETURN_IF);
            return 0;
        }
        self.spend(bus, cost::ratio_8::ENTER);
        let (mut rest, mut ratio) = (numerator, 0u8);
        for bit in 0..8 {
            ratio <<= 1;
            rest <<= 1;
            self.spend(bus, cost::ratio_8::SUBTRACT);
            if rest < divisor {
                self.spend(bus, cost::ratio_8::PUT_BACK);
            } else {
                self.spend(bus, cost::ratio_8::FITS);
                rest -= divisor;
                ratio |= 1;
            }
            self.spend(bus, cost::again(bit < 7));
        }
        self.spend(bus, cost::ratio_8::LEAVE);
        ratio
    }
}
