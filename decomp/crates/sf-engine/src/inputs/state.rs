//! The inputs' state: the coin slots, the credits, the control words, the
//! sticks and buttons as the vblank read them, the button latches and the
//! random state; and where the original keeps each in work RAM, for
//! [`Inputs::load`] and [`Inputs::project`] alone.

use super::decimal;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// Where the original keeps the state.
#[cfg(any(test, feature = "projection"))]
pub(crate) mod address {
    pub(crate) const COIN_SLOTS: u32 = 0xff863a;
    pub(crate) const CREDITS: u32 = 0xff865a;
    pub(crate) const CREDITS_END: u32 = 0xff865e;
    pub(crate) const COIN_CONTROL: u32 = 0xff8684;
    pub(crate) const AUX_CONTROL: u32 = 0xff8686;
    /// The four latches, 8 bytes apart. Each uses the first five.
    pub(crate) const LATCHES: u32 = 0xff8690;
    pub(crate) const LATCH_STRIDE: u32 = 8;
    pub(crate) const LATCH_SIZE: u32 = 5;
    pub(crate) const RANDOM_STATE: u32 = 0xff8e4a;
}
#[cfg(any(test, feature = "projection"))]
use address::*;

pub(crate) const COIN_SLOT_COUNT: usize = 4;

/// The state of the inputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// The board has two coin inputs, so only the first two ever change.
    pub(crate) coin_slots: [CoinRecord; COIN_SLOT_COUNT],
    pub(crate) credits: Credits,
    /// The coin control, and the auxiliary control, whose ports can only be
    /// written.
    pub(crate) coin_control: u16,
    pub(crate) aux_control: u16,
    /// IN1 as the vblank read it: P2's byte, then P1's, active low.
    pub(crate) in1: u16,
    pub(crate) latches: Latches,
    pub(crate) random: RandomState,
}

crate::canonical::canonical_struct!(Inputs, "Inputs.v1", {
    coin_slots, credits, coin_control, aux_control, in1, latches, random,
});

/// The bytes of a coin slot's counts.
const COIN_SLOT_SIZE: u32 = 8;

/// The two halves of IN1's copy, a player's each: the ROM's records of the
/// players name their sticks by these.
pub(crate) const P2_INPUT: u32 = 0xff868e;
pub(crate) const P1_INPUT: u32 = 0xff868f;

/// Which half of IN1 a player's stick and buttons are in. The original
/// keeps the address of its copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stick {
    P1,
    P2,
}

crate::canonical::canonical_enum!(Stick, "Stick.v1"; P1 => 0, P2 => 1);

impl Stick {
    pub(crate) fn of_address(address: u32) -> Option<Self> {
        match address & 0xff_ffff {
            P1_INPUT => Some(Stick::P1),
            P2_INPUT => Some(Stick::P2),
            _ => None,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn address(self) -> u32 {
        match self {
            Stick::P1 => P1_INPUT,
            Stick::P2 => P2_INPUT,
        }
    }
}

/// A coin slot's counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CoinRecord {
    /// The frames the coin input has been held, up to
    /// [`super::coins::JAMMED`].
    pub(crate) held: u8,
    /// Coins in, not yet counted.
    pub(crate) pending: u8,
    /// The coins one award takes, and the credits it gives (the coinage
    /// setting).
    pub(crate) price: u8,
    pub(crate) award: u8,
    /// The coins counted towards the next award.
    pub(crate) counted: u8,
    /// The pulses the slot's coin counter still owes.
    pub(crate) pulses: u8,
    /// Two bytes nothing uses but the borrow out of the credits
    /// ([`Inputs::take_credit`]): before the pulses, and last.
    pub(crate) spare: [u8; 2],
}

crate::canonical::canonical_struct!(CoinRecord, "CoinRecord.v1", {
    held, pending, price, award, counted, pulses, spare,
});

impl CoinRecord {
    #[cfg(any(test, feature = "projection"))]
    fn load(
        [held, pending, price, award, counted, before, pulses, last]: [u8; COIN_SLOT_SIZE as usize],
    ) -> Self {
        CoinRecord {
            held,
            pending,
            price,
            award,
            counted,
            pulses,
            spare: [before, last],
        }
    }

    /// The bytes in the original's order.
    fn bytes(&mut self) -> [&mut u8; COIN_SLOT_SIZE as usize] {
        let [before, last] = &mut self.spare;
        [
            &mut self.held,
            &mut self.pending,
            &mut self.price,
            &mut self.award,
            &mut self.counted,
            before,
            &mut self.pulses,
            last,
        ]
    }
}

/// The credits: a decimal number, one digit a byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Credits {
    pub(crate) digits: [u8; 4],
}

crate::canonical::canonical_struct!(Credits, "Credits.v1", { digits });

impl Credits {
    /// The digits as one number. It compares as the credits do.
    pub(crate) fn number(self) -> u32 {
        u32::from_be_bytes(self.digits)
    }

    /// The last two digits the same way, which is all the limit looks at.
    pub(crate) fn low_digits(self) -> u16 {
        self.number() as u16
    }
}

/// The four button latches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Latches {
    pub(crate) p1_punches: Latch,
    pub(crate) p1_kicks: Latch,
    pub(crate) p2_punches: Latch,
    pub(crate) p2_kicks: Latch,
}

crate::canonical::canonical_struct!(Latches, "Latches.v1", {
    p1_punches, p1_kicks, p2_punches, p2_kicks,
});

impl Latches {
    /// In the original's order.
    #[cfg(any(test, feature = "projection"))]
    fn from_all([p1_punches, p1_kicks, p2_punches, p2_kicks]: [Latch; 4]) -> Self {
        Latches {
            p1_punches,
            p1_kicks,
            p2_punches,
            p2_kicks,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn all(self) -> [Latch; 4] {
        [
            self.p1_punches,
            self.p1_kicks,
            self.p2_punches,
            self.p2_kicks,
        ]
    }
}

/// One player's punches or kicks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Latch {
    /// Whether a button of the latch is held. The original has 0xff for
    /// held and 0 for not, the only two values its code writes (0x3b3ae's
    /// `st` and `clr`, the reset at 0x3b6c6, the RAM clear).
    pub(crate) held: bool,
    /// The frames it has been held, up to 0xff.
    pub(crate) frames: u8,
    /// The strongest button held: 1 light, 2 medium, 3 heavy.
    pub(crate) strongest: u8,
}

crate::canonical::canonical_struct!(Latch, "Latch.v1", { held, frames, strongest });

impl Latch {
    #[cfg(any(test, feature = "projection"))]
    fn load(bytes: [u8; LATCH_SIZE as usize]) -> Self {
        // The two bytes between are only ever cleared (0x3b6c6).
        let [held, _, _, frames, strongest] = bytes;
        Latch {
            held: held != 0,
            frames,
            strongest,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn bytes(self) -> [u8; LATCH_SIZE as usize] {
        let held = if self.held { 0xff } else { 0 };
        [held, 0, 0, self.frames, self.strongest]
    }
}

/// The random state's eight bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RandomState(pub(crate) [u8; 8]);

impl crate::canonical::Canonical for RandomState {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        self.0.encode(out);
    }
}

impl RandomState {
    /// Four random bits, from the byte `from`.
    pub(crate) fn nibble(self, from: usize) -> u8 {
        self.0[from] & 0xf
    }
}

impl Inputs {
    /// The credits' digits from the last one up, and on into the coin
    /// slots, which come before the credits in the original's memory.
    fn credit_digits_and_before(&mut self) -> impl Iterator<Item = &mut u8> {
        let slots = self.coin_slots.iter_mut().rev();
        let before = slots.flat_map(|slot| slot.bytes().into_iter().rev());
        self.credits.digits.iter_mut().rev().chain(before)
    }

    /// Count a credit in. Nothing marks a number's first digit, so 9999
    /// credits would carry into the last coin slot, kept deliberately. (The
    /// callers stop at 9.)
    pub(crate) fn add_credit(&mut self) {
        decimal::count_up(self.credit_digits_and_before());
    }

    /// Count a credit out. With none left it borrows from the last coin
    /// slot's bytes, kept deliberately. (There is always one: the screens
    /// that take a credit come up with one.)
    pub(crate) fn take_credit(&mut self) {
        decimal::count_down(self.credit_digits_and_before());
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        Inputs {
            coin_slots: std::array::from_fn(|k| {
                CoinRecord::load(image::bytes(work, coin_slot_address(k)))
            }),
            credits: Credits {
                digits: image::bytes(work, CREDITS),
            },
            coin_control: image::word(work, COIN_CONTROL),
            aux_control: image::word(work, AUX_CONTROL),
            in1: image::word(work, P2_INPUT),
            latches: Latches::from_all(std::array::from_fn(|k| {
                Latch::load(image::bytes(work, latch_address(k)))
            })),
            random: RandomState(image::bytes(work, RANDOM_STATE)),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        for (k, mut slot) in self.coin_slots.into_iter().enumerate() {
            image::set(work, coin_slot_address(k), &slot.bytes().map(|b| *b));
        }
        image::set(work, CREDITS, &self.credits.digits);
        image::set(work, COIN_CONTROL, &self.coin_control.to_be_bytes());
        image::set(work, AUX_CONTROL, &self.aux_control.to_be_bytes());
        image::set(work, P2_INPUT, &self.in1.to_be_bytes());
        for (k, latch) in self.latches.all().into_iter().enumerate() {
            image::set(work, latch_address(k), &latch.bytes());
        }
        image::set(work, RANDOM_STATE, &self.random.0);
    }
}

#[cfg(any(test, feature = "projection"))]
pub(crate) fn coin_slot_address(slot: usize) -> u32 {
    COIN_SLOTS + slot as u32 * COIN_SLOT_SIZE
}

#[cfg(any(test, feature = "projection"))]
fn latch_address(latch: usize) -> u32 {
    LATCHES + latch as u32 * LATCH_STRIDE
}

/// Whether the inputs' state is what the original keeps at `address`.
#[cfg(any(test, feature = "projection"))]
pub(crate) fn owns(address: u32) -> bool {
    match address {
        COIN_SLOTS..CREDITS_END | COIN_CONTROL..=0xff8687 | P2_INPUT..=P1_INPUT => true,
        LATCHES..=0xff86af => (address - LATCHES) % LATCH_STRIDE < LATCH_SIZE,
        _ => (RANDOM_STATE..RANDOM_STATE + 8).contains(&address),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::WORK_BASE;

    /// A work RAM with every byte different from its neighbours'.
    fn image() -> Vec<u8> {
        let mut work: Vec<u8> = (0..0x6000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        for latch in 0..4 {
            let at = (latch_address(latch) - WORK_BASE) as usize;
            work[at..at + 3].copy_from_slice(&[if latch % 2 == 0 { 0xff } else { 0 }, 0, 0]);
        }
        work
    }

    #[test]
    fn the_state_goes_back_to_the_bytes_it_came_from() {
        let work = image();
        let mut back: Vec<u8> = work.iter().map(|b| !b).collect();
        Inputs::load(&work).project(&mut back);
        for (i, (&was, &is)) in work.iter().zip(&back).enumerate() {
            let address = WORK_BASE + i as u32;
            let want = if owns(address) { was } else { !was };
            assert_eq!(is, want, "{address:#x}");
        }
    }

    #[test]
    fn a_credit_carries_and_borrows_past_the_first_digit() {
        let mut inputs = Inputs::default();
        inputs.credits.digits = [0, 0, 0, 9];
        inputs.add_credit();
        assert_eq!(inputs.credits.digits, [0, 0, 1, 0]);
        inputs.take_credit();
        assert_eq!(inputs.credits.digits, [0, 0, 0, 9]);
        // From none: the last coin slot's last byte lends one.
        inputs.credits.digits = [0; 4];
        inputs.coin_slots[3].spare[1] = 5;
        inputs.take_credit();
        assert_eq!(inputs.credits.digits, [9; 4]);
        assert_eq!(inputs.coin_slots[3].spare[1], 4);
        // And with that at 0, its pulses.
        inputs.credits.digits = [0; 4];
        inputs.coin_slots[3].spare[1] = 0;
        inputs.coin_slots[3].pulses = 2;
        inputs.take_credit();
        assert_eq!(inputs.coin_slots[3].spare[1], 9);
        assert_eq!(inputs.coin_slots[3].pulses, 1);
    }
}
