//! The seam for the game flow's helpers: the word fills, the
//! object clears, the byte compares, the top score and the decimal
//! count-down. Its tasks' steps are in [`super::places`].

use super::fighters::fighter_at;
use super::regs::X;
use super::{Exit, Regs};
use crate::fighter::{Bus, OBJ_BASE, WORK_BASE};
use crate::flow::numbers;
use crate::flow::state::address::TOP_SCORE;
use std::cmp::Ordering;

/// 0x3b930..0x3b96c: 4 to 64 words cleared from A0, the count by the entry
/// (0x3b930 takes the caller's D1).
pub fn clear_words(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let words = match at {
        0x3b930 => (r.d[1] as u16) as u32 + 1,
        0x3b934 => 4,
        0x3b93c => 8,
        0x3b944 => 12,
        0x3b94c => 16,
        0x3b954 => 32,
        0x3b95c => 64,
        _ => panic!("no clear at {at:#x}"),
    };
    super::display::clear(bus, r, r.a[0], 2 * words);
    r.a[0] = r.a[0].wrapping_add(2 * words);
    r.set_dw(1, 0xffff);
    r.flags_nz(0, 16);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b9bc, 0x3b9c8 and 0x3b9d4: one of the three object regions cleared.
pub fn clear_objects(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (first, count) = match at {
        0x3b9bc => {
            bus.game.effects.clear();
            (OBJ_BASE, 16)
        }
        0x3b9c8 => {
            bus.game.fighters.first.clear();
            (OBJ_BASE + 0x400, 24)
        }
        0x3b9d4 => {
            bus.game.fighters.second.clear();
            (OBJ_BASE + 0xa00, 24)
        }
        _ => panic!("no object clear at {at:#x}"),
    };
    r.a[0] = first;
    // The offset's last `addi.w #$40`.
    const OBJECT_SIZE: u32 = 0x40;
    let last = r.add(OBJECT_SIZE * (count - 1), OBJECT_SIZE, 16);
    r.set_dw(2, last as u16);
    r.set_dw(0, 0xffff);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3baf6 (3 bytes), 0x3bafe (7), 0x3bb06 (15) and 0x3bb0e (D0.w): the
/// bytes at A1 against those at A0. It returns to its caller's next
/// instruction when they are equal, 4 bytes on when A1's are below and 8
/// when above, where the callers have a branch for each.
pub fn compare_bytes(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (a0, a1) = (r.a[0], r.a[1]);
    let count = match at {
        0x3baf6 => 3,
        0x3bafe => 7,
        0x3bb06 => 15,
        0x3bb0e => r.d[0] as u16,
        _ => panic!("no compare at {at:#x}"),
    };
    // Either number may be the game's top score, which is in types.
    let work = r.image(bus);
    let bytes = |from: u32| -> Vec<u8> {
        let byte = |a: u32| match a.checked_sub(WORK_BASE) {
            Some(at) if (at as usize) < work.len() => work[at as usize],
            _ => bus.rb(a),
        };
        (from..from + count as u32).map(byte).collect()
    };
    let (number, with) = (bytes(a1), bytes(a0));
    let order = numbers::compare(&number, &with);
    let differs = (0..count as u32).find(|&i| number[i as usize] != with[i as usize]);
    let compared = differs.map_or(count as u32, |i| i + 1);
    if at != 0x3bb0e {
        r.flags_nz(count as u32, 16);
    }
    if compared != 0 {
        let last = compared as usize - 1;
        r.compare(number[last] as u32, with[last] as u32, 8);
    }
    r.a[0] = a0.wrapping_add(compared);
    r.a[1] = a1.wrapping_add(compared);
    // `dbra` counts before each compare, and once more at the end.
    let counted = compared + differs.is_none() as u32;
    r.set_dw(0, count.wrapping_sub(counted as u16));
    let ret = r.pop_long(bus);
    let skip = match order {
        Ordering::Equal => return Exit::Pc(ret),
        Ordering::Less => 4,
        Ordering::Greater => 8,
    };
    r.a[0] = ret + skip;
    Exit::Pc(ret + skip)
}

/// 0x3ba84: the score of the player of the fighter at D1 against the top
/// score, up to the call that draws a new one (0x3be42).
pub fn check_hiscore(bus: &mut Bus, r: &mut Regs) -> Exit {
    let demo = bus.game.system.mode.byte();
    r.compare(demo as u32, 0, 8);
    if demo == 0 {
        return Exit::Pc(r.pop_long(bus));
    }
    let player = bus.player_of(fighter_at(r));
    let score = player.structure() + 0x22;
    r.a[0] = TOP_SCORE;
    r.a[1] = score;
    r.push_long(bus, 0x3ba9e);
    let compared = compare_bytes(bus, r, 0x3bafe);
    let beaten = numbers::take_top_score(bus, player);
    assert_eq!(beaten, compared == Exit::Pc(0x3baa6));
    if !beaten {
        return Exit::Pc(r.pop_long(bus));
    }
    r.a[0] = TOP_SCORE + 8;
    r.a[1] = score + 8;
    r.set_dw(0, 0xffff);
    r.flags_nz(bus.game.ranking.top_score[7] as u32, 8);
    r.push_long(bus, 0x3bac0);
    Exit::Pc(0x3be42)
}

/// 0x3bb74 (once) and 0x3bb48 (D0.b times, 0 for 256): the decimal number
/// ending before A0 counted down.
pub fn decimal_down(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let end = r.a[0];
    // The number, up to the last digit a borrow reaches; eight digits when
    // it is counted many times (the check leaves the first ones room).
    let first = match at {
        0x3bb74 => (0..end)
            .rev()
            .find(|&a| r.rb(bus, a) != 0)
            .expect("a digit"),
        0x3bb48 => end - 8,
        _ => panic!("no count-down at {at:#x}"),
    };
    let mut digits = r.bytes(bus, first, end);
    match at {
        0x3bb74 => numbers::count_down(&mut digits),
        _ => numbers::count_down_times(&mut digits, r.d[0] as u8),
    }
    r.put(bus, first, &digits);
    // The last digit counted down: the first from the end the borrow, if
    // any, stopped at.
    let mut last = end - 1;
    while r.rb(bus, last) == 9 {
        last -= 1;
    }
    r.sr &= !X;
    r.flags_nz(r.rb(bus, last) as u32, 8);
    if at == 0x3bb74 {
        r.a[0] = last;
    } else {
        r.set_dw(0, 0xffff);
    }
    Exit::Pc(r.pop_long(bus))
}
