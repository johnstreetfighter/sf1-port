//! The operators' total levels at key-on: each operator's base level plus
//! a key scaling from the key code, through a curve and a product table.
//! The computation exists twice in the ROM: the music's, and the effects
//! player's copy.

use super::cost;
use super::layout::{global, patch, reg, rom};
use super::{MusicBus, MusicCpu};

/// Which copy of the computation runs.
#[derive(Debug, Clone, Copy)]
pub(super) struct LevelTables {
    /// The global holding the channel.
    channel: u16,
    curve: u16,
    product: u16,
    /// Writes go to the chip directly, not through the music's ownership
    /// check.
    direct: bool,
}

pub(super) const MUSIC_TABLES: LevelTables = LevelTables {
    channel: global::CHANNEL,
    curve: rom::CURVE,
    product: rom::PRODUCT,
    direct: false,
};

/// The effects player's copy: its tables are copies at other addresses,
/// which changes the cost of a lookup across a page.
pub(super) const EFFECT_TABLES: LevelTables = LevelTables {
    channel: global::EFFECT_CHANNEL,
    curve: rom::EFFECT_CURVE,
    product: rom::EFFECT_PRODUCT,
    direct: true,
};

/// The largest total level: an operator's sum past it is clamped.
const SILENT: u8 = 0x7f;

impl MusicCpu {
    /// The four operators' total levels from the patch at `at`: each
    /// operator's base level plus its key scaling, clamped.
    ///
    /// ROM: audiocpu 0x059b..0x0600 (pass 2)
    pub(super) fn operator_levels(
        &mut self,
        bus: &mut impl MusicBus,
        at: u16,
        tables: LevelTables,
    ) {
        self.spend(bus, cost::operator_levels::ENTER);
        for operator in 0..4u8 {
            let levels = at.wrapping_add(patch::LEVELS + 3 * operator as u16);
            self.spend(bus, cost::operator_levels::EACH_OPERATOR);
            let weight = self.byte(levels.wrapping_add(1));
            let parameter = self.byte(levels.wrapping_add(2));
            let scaling = self.key_scale(bus, at, parameter, weight, tables);
            self.spend(bus, cost::operator_levels::read_base(operator < 3));
            let base = self.byte(levels);
            self.spend(bus, cost::operator_levels::BEFORE_CLAMP);
            let level = self.clamp_level(bus, scaling, base);
            self.spend(bus, cost::operator_levels::TO_WRITE);
            let register = self
                .byte(tables.channel)
                .wrapping_add(reg::TOTAL_LEVEL)
                .wrapping_add(reg::OPERATOR_STEP * operator);
            if tables.direct {
                self.chip_write(bus, register, level);
            } else {
                self.music_write(bus, register, level);
            }
            self.spend(bus, cost::RETURN);
        }
        self.spend(bus, cost::operator_levels::LEAVE);
    }

    /// `a` + `b`, clamped to [`SILENT`] past it or on a carry.
    fn clamp_level(&mut self, bus: &mut impl MusicBus, a: u8, b: u8) -> u8 {
        let (sum, carry) = a.overflowing_add(b);
        if carry {
            self.spend(bus, cost::clamp_level::CARRY);
            SILENT
        } else if sum > SILENT {
            self.spend(bus, cost::clamp_level::PAST);
            SILENT
        } else {
            self.spend(bus, cost::clamp_level::WITHIN);
            sum
        }
    }

    /// An operator's key scaling from its `parameter` (low nibble added
    /// after the curve, bits 4-6 the depth) and curve `weight`, with the
    /// patch's direction and depth.
    ///
    /// **Quirk** (kept deliberately): the first clamp can never act, since
    /// the curve gives at most 0x1f and the nibble at most 0x0f; the
    /// original has it, and its cost is spent.
    ///
    /// ROM: audiocpu 0x0600..0x064b (pass 2)
    fn key_scale(
        &mut self,
        bus: &mut impl MusicBus,
        at: u16,
        parameter: u8,
        weight: u8,
        tables: LevelTables,
    ) -> u8 {
        self.spend(bus, cost::key_scale::ENTER);
        let offset = parameter & 0x0f;
        let depth = (parameter >> 4) & 7;
        let key_code = self.byte(global::KEY_CODE);
        let curve = self.curve(bus, key_code, weight, tables);
        self.spend(bus, cost::key_scale::ADD_OFFSET);
        let curved = self.clamp_level(bus, curve, offset);
        self.spend(bus, cost::key_scale::TO_SCALING);
        let depth = depth.rotate_left(1) & 0x0f;
        let scaling = self.byte(at.wrapping_add(patch::SCALING));
        let mut amount = scaling;
        if amount & 0x80 == 0 {
            self.spend(bus, cost::key_scale::INVERT);
            amount ^= 0xff;
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::key_scale::TO_PRODUCT);
        let product = self.product(bus, amount.rotate_left(1), depth, tables.product);
        self.spend(bus, cost::key_scale::AFTER_PRODUCT);
        let mut adjust = product.rotate_right(4) & 0x0f;
        if scaling & 0x80 != 0 {
            self.spend(bus, cost::key_scale::NEGATE);
            adjust = adjust.wrapping_neg();
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::key_scale::ADD_ADJUSTMENT);
        let level = self.clamp_level(bus, adjust, curved);
        self.spend(bus, cost::RETURN);
        level
    }

    /// The key-scaling curve (64 entries per half, the half by the weight's
    /// bit 7) for `key_code`, weighted by `weight`, to five bits.
    ///
    /// ROM: audiocpu 0x064b..0x0675 (pass 2)
    fn curve(
        &mut self,
        bus: &mut impl MusicBus,
        key_code: u8,
        weight: u8,
        tables: LevelTables,
    ) -> u8 {
        self.spend(bus, cost::curve::ENTER);
        let mut index = key_code.rotate_right(1) & 0x3f;
        if weight & 0x80 != 0 {
            self.spend(bus, cost::curve::SECOND_HALF);
            index = index.wrapping_add(0x40);
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::curve::LOAD_TABLE);
        let entry = self.lookup(bus, tables.curve, index);
        self.spend(bus, cost::curve::TO_LOW);
        let low = self.product(bus, entry, weight, tables.product);
        self.spend(bus, cost::curve::TO_HIGH);
        let high = self.product(bus, entry.rotate_left(4), weight, tables.product);
        self.spend(bus, cost::curve::LEAVE);
        let sum = (high.rotate_right(4) & 0x0f).wrapping_add(low);
        sum.rotate_right(3) & 0x1f
    }

    /// The 16 x 16 product table at `table`, indexed by the high nibble of
    /// `a` and the low nibble of `b` (spends its body and `ret`).
    ///
    /// ROM: audiocpu 0x06f5..0x0701 (pass 2)
    fn product(&mut self, bus: &mut impl MusicBus, a: u8, b: u8, table: u16) -> u8 {
        self.spend(bus, cost::product::ENTER);
        let value = self.lookup(bus, table, (a & 0xf0) | (b & 0x0f));
        self.spend(bus, cost::RETURN);
        value
    }
}
