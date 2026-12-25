//! Counting the game's decimal numbers: one digit a byte. The counts take
//! a number's digits from the last one up.

/// Count up by one. The carry goes on for as long as it meets 9s: nothing
/// marks a number's first digit, so the caller's digits go on into what is
/// before it, kept deliberately.
///
/// ROM: maincpu 0x3bb5c..0x3bb74 (pass 2)
pub(crate) fn count_up<'a>(digits: impl IntoIterator<Item = &'a mut u8>) {
    for digit in digits {
        if *digit != 9 {
            *digit = digit.wrapping_add(1);
            return;
        }
        *digit = 0;
    }
}

/// Count up `times` times; 0 counts 256 times, kept deliberately. Nothing
/// calls it: its twin that counts down is the round timer's.
///
/// ROM: maincpu 0x3bb34..0x3bb48 (pass 2)
#[cfg_attr(not(feature = "seam"), allow(dead_code))]
pub(crate) fn count_up_times(digits: &mut [u8], times: u8) {
    let times = if times == 0 { 256 } else { times as u32 };
    for _ in 0..times {
        count_up(digits.iter_mut().rev());
    }
}

/// Count down by one, the borrow going on for as long as it meets 0s.
/// [`crate::flow::numbers::count_down`] is this on a number by itself.
///
/// ROM: maincpu 0x3bb74..0x3bb98 (pass 2)
pub(crate) fn count_down<'a>(digits: impl IntoIterator<Item = &'a mut u8>) {
    for digit in digits {
        if *digit != 0 {
            *digit -= 1;
            return;
        }
        *digit = 9;
    }
}
