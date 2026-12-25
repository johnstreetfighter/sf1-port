//! Decimal numbers, one digit a byte with the most significant first.
//! [`crate::flow::numbers`] has the comparisons and the count-downs.

use crate::fighter::Bus;
use crate::flow::layout::BLANK;
use crate::rom::Rom;

/// The units a binary number is turned into digits with, from its lowest
/// four bits up: the digits of 1, 16, 256 and 4096 (their count less one,
/// then the digits), the shift down of the bits, and their mask.
const UNITS: u32 = 0x3bfbc;
const UNIT_COUNT: u32 = 4;
const UNIT_BYTES: u32 = 10;
const UNIT_END: u32 = 6;
const UNIT_SHIFT: u32 = 6;
const UNIT_MASK: u32 = 8;

/// Add a number to one with as many digits. A carry out of the first digit
/// is lost.
///
/// ROM: maincpu 0x3ba0e..0x3ba4a (pass 2)
pub(crate) fn add(number: &mut [u8], other: &[u8]) {
    let mut carry = 0;
    for (digit, &added) in number.iter_mut().zip(other).rev() {
        let sum = digit.wrapping_add(added) + carry;
        carry = (sum >= 10) as u8;
        *digit = sum - 10 * carry;
    }
}

/// Take a number from one with as many digits, and a one more if there is
/// a `borrow`; whether it borrows in turn. The original's numbers have 8
/// digits, and nothing calls it. Its first borrow is the opposite of the
/// flag its caller leaves, kept deliberately: here it is the caller's to
/// say.
///
/// ROM: maincpu 0x3ba4a..0x3ba84 (pass 2)
#[allow(dead_code)]
pub(crate) fn subtract(number: &mut [u8], other: &[u8], mut borrow: bool) -> bool {
    for (digit, &taken) in number.iter_mut().zip(other).rev() {
        let taken = taken + borrow as u8;
        borrow = *digit < taken;
        *digit = *digit + 10 * borrow as u8 - taken;
    }
    borrow
}

/// Whether a number is 0. The original has entries for 16, 8, 5 and 4
/// digits; only the last is called.
///
/// ROM: maincpu 0x3bac2..0x3baf6 (pass 2)
pub(crate) fn is_zero(number: &[u8]) -> bool {
    number.iter().all(|&digit| digit == 0)
}

/// Add a binary number to a decimal one, which the callers clear first.
/// The lowest four bits count one too many unless they are 0, kept
/// deliberately: a winner's vitality of 45 is tallied as 46.
///
/// ROM: maincpu 0x3bf5a..0x3bfbc (pass 2)
pub(crate) fn add_binary(rom: Rom, value: u16, number: &mut [u8]) {
    for unit in (0..UNIT_COUNT).map(|k| UNITS + UNIT_BYTES * k) {
        let bits = value & rom.word(unit + UNIT_MASK);
        if bits == 0 {
            continue;
        }
        let times = match rom.word(unit + UNIT_SHIFT) {
            0 => bits + 1,
            shift => bits >> shift,
        };
        // The unit's digits end before UNIT_END; a carry goes no further
        // than they do.
        let digits = rom.byte(unit) as u32 + 1;
        let one: Vec<u8> = (UNIT_END - digits..UNIT_END)
            .map(|i| rom.byte(unit + i))
            .collect();
        let first = number.len() - one.len();
        for _ in 0..times {
            add(&mut number[first..], &one);
        }
    }
}

/// Clear a number. The original does it with one of two routines: by bytes,
/// with entries for the odd counts from 3 to 19, of which only 3 and 5 are
/// called; and by words, with entries for 4, 8, 12, 16, 32 and 64 and one
/// for its caller's count, of which only the first two are.
///
/// ROM: maincpu 0x3b930..0x3b96c (pass 2); maincpu 0x3b96c..0x3b9bc (pass 2)
pub(crate) fn clear(number: &mut [u8]) {
    number.fill(0);
}

/// Draw a number at the text cell `cell`.
///
/// ROM: maincpu 0x3bdf2..0x3bdfa (pass 2); maincpu 0x3be0c..0x3be1e (pass 2)
pub(crate) fn draw_number(bus: &mut Bus, digits: &[u8], cell: u32, attribute: u16) {
    for (at, &digit) in (cell..).step_by(2).zip(digits) {
        bus.ww(at, attribute | u16::from(digit));
    }
}

/// [`draw_number`] of the `digits` digits from the address `number`.
pub(crate) fn draw_digits(bus: &mut Bus, number: u32, cell: u32, attribute: u16, digits: u32) {
    let digits: Vec<u8> = (0..digits).map(|i| bus.rb(number + i)).collect();
    draw_number(bus, &digits, cell, attribute);
}

/// [`draw_number`] with the leading 0s blank, but for the last digit.
///
/// ROM: maincpu 0x3bde6..0x3bdf2 (pass 2); maincpu 0x3bdfa..0x3be0c (pass 2)
pub(crate) fn draw_number_blanked(bus: &mut Bus, digits: &[u8], cell: u32, attribute: u16) {
    let zeros = digits[..digits.len() - 1]
        .iter()
        .take_while(|&&digit| digit == 0)
        .count();
    for (i, &digit) in digits.iter().enumerate() {
        let tile = if i < zeros {
            BLANK
        } else {
            attribute | u16::from(digit)
        };
        bus.ww(cell + 2 * i as u32, tile);
    }
}
