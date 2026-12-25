//! The seam for the inputs subsystem: the vblank's button
//! latches and coin debounce, the control outputs, the coinage decode, the
//! decimal count-up, and slot 7's task (the random state, the coins, the
//! service switch and the coin counters).

use super::regs::{A5, X};
use super::{io_of, move_w, sleep, trap_call, Exit, Regs};
use crate::fighter::{Bus, WORK_BASE};
use crate::fighters::player::PlayerId;
use crate::flow::state::GameMode;
use crate::inputs::coins::CoinSlot;
use crate::inputs::layout::{COINAGE_TABLE, COUNTER_BITS, START_SCREEN_ENTRY};
use crate::inputs::outputs::COINS_ON;
use crate::inputs::random::Random;
use crate::inputs::state::{address, coin_slot_address, CoinRecord, Stick};
use crate::inputs::{buttons, coins, decimal, outputs, random as task};
use crate::scheduler::{Scheduler, Slot};
use crate::state::GameState;
use crate::tasks::Yield;

/// The last latch, where the reset leaves A0.
const LAST_LATCH: u32 = address::LATCHES + 3 * address::LATCH_STRIDE;

/// The auxiliary control word.
pub fn aux_control(bus: &Bus) -> u16 {
    bus.game.inputs.aux_control
}

/// The address of a coin slot's record.
fn record_at(slot: CoinSlot) -> u32 {
    coin_slot_address(slot.0 as usize)
}

/// The coin slot whose record is at `address`.
fn slot_at(address: u32) -> CoinSlot {
    CoinSlot::all()
        .find(|slot| record_at(*slot) == address)
        .unwrap_or_else(|| panic!("{address:#x} is not a coin slot"))
}

/// 0x3b05a..0x3b0cc, in the vblank: the button latches the scene and the
/// game mode call for, with their cycles. The handler's `movem` restores
/// every register the latches use, so they are not kept here.
pub fn vblank_buttons(bus: &mut Bus, inputs: [u16; 8]) -> (Exit, u64) {
    let cycles = buttons::latch_buttons(bus, inputs[0], inputs[1]);
    (Exit::Pc(0x3b0cc), cycles as u64)
}

/// 0x3b10a..0x3b12c, in the vblank: IN1's copy. Also returns the byte its
/// `move.b D0,($1a,A6)` writes to 0xc0001a's high half, which the board
/// does not take.
pub fn latch_in1(bus: &mut Bus, r: &Regs, inputs: [u16; 8]) -> (Exit, u8) {
    buttons::copy_in1(bus, inputs[1]);
    (Exit::Pc(0x3b12c), r.d[0] as u8)
}

/// 0x3b31a: one coin input's debounce, its bit of IN0 in D0.w and its
/// structure at A1, with its cycles.
pub fn coin_debounce(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8]) -> (Exit, u64) {
    let input = inputs[0] & r.d[0] as u16;
    r.set_dw(1, input);
    let cycles = slot_at(r.a[1]).debounce(bus, input != 0);
    (Exit::Pc(r.pop_long(bus)), cycles as u64)
}

/// 0x3b2e4: the coinage decode.
pub fn decode_coinage(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8]) -> Exit {
    coins::decode_coinage(bus, inputs[4]);
    let settings = !inputs[4];
    r.set_dw(1, settings);
    r.set_dw(0, (settings & 0x38) >> 2);
    r.a[1] = record_at(CoinSlot(1));
    r.a[3] = COINAGE_TABLE;
    // `asr.w #2` shifts out clear bits.
    r.sr &= !X;
    let slot = CoinSlot(1).record(bus);
    r.flags_nz(u16::from_be_bytes([slot.price, slot.award]) as u32, 16);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b654, 0x3b664, 0x3b6a2 and 0x3b6b4: D0.w's bits set or cleared in
/// the coin or the auxiliary control word. Also returns the word written
/// to 0xc00012, which the engine does not hold.
pub fn control(bus: &mut Bus, r: &mut Regs, at: u32) -> (Exit, Option<u16>) {
    let port = match at {
        0x3b654 | 0x3b6a2 => false,
        0x3b664 | 0x3b6b4 => true,
        _ => panic!("no control output at {at:#x}"),
    };
    let copy = |bus: &Bus| match port {
        false => bus.game.inputs.coin_control,
        true => bus.game.inputs.aux_control,
    };
    let mask = r.d[0] as u16;
    r.set_dw(6, copy(bus));
    match at {
        0x3b654 => outputs::coin_control_on(bus, mask),
        0x3b6a2 => outputs::coin_control_off(bus, mask),
        0x3b664 => outputs::aux_control_on(bus, mask),
        _ => outputs::aux_control_off(bus, mask),
    }
    let written = copy(bus);
    move_w(r, 0, written);
    (Exit::Pc(r.pop_long(bus)), port.then_some(written))
}

/// 0x3b6c6: the button latches cleared.
pub fn reset_button_latches(bus: &mut Bus, r: &mut Regs) -> Exit {
    buttons::reset_latches(bus);
    move_w(r, 0, 0);
    r.a[0] = LAST_LATCH;
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bb5c: the decimal number ending before A0 counted up; A0 is left at
/// the digit that did not carry.
pub fn decimal_up(bus: &mut Bus, r: &mut Regs) -> Exit {
    let mut last = r.a[0] - 1;
    while r.rb(bus, last) == 9 {
        last -= 1;
    }
    let carry = r.rb(bus, last) == 0xff;
    let mut digits = r.bytes(bus, last, r.a[0]);
    decimal::count_up(digits.iter_mut().rev());
    r.put(bus, last, &digits);
    r.a[0] = last;
    r.sr = (r.sr & !X) | if carry { X } else { 0 };
    r.flags_nz(r.d[1], 32);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bb34: the decimal number ending before A0 counted up D0.b times (0
/// is 256), its digits 0 to 9.
pub fn decimal_up_times(bus: &mut Bus, r: &mut Regs) -> Exit {
    // Eight digits: the check leaves the first one room for the carry.
    let first = r.a[0] - 8;
    let mut digits = r.bytes(bus, first, first + 8);
    decimal::count_up_times(&mut digits, r.d[0] as u8);
    r.put(bus, first, &digits);
    r.set_dw(0, 0xffff);
    r.sr &= !X;
    r.flags_nz(r.d[1], 32);
    Exit::Pc(r.pop_long(bus))
}

/// A `jsr` to one of the routines above that the task makes, returning to
/// it.
fn called(bus: &mut Bus, r: &mut Regs, ret: u32, f: impl FnOnce(&mut Bus, &mut Regs) -> Exit) {
    r.push_long(bus, ret);
    let exit = f(bus, r);
    debug_assert_eq!(exit, Exit::Pc(ret));
}

/// The registers 0x3b654 and 0x3b6a2 leave, `before` the control word they
/// found.
fn coins_switched(r: &mut Regs, before: u16, on: bool) {
    r.set_dw(6, before);
    let after = if on {
        before | COINS_ON
    } else {
        before & !COINS_ON
    };
    move_w(r, 0, after);
}

/// 0x4827c: one coin slot's step, its structure at A1.
pub fn coin_slot(bus: &mut Bus, r: &mut Regs) -> Exit {
    let slot = r.a[1];
    let control = bus.game.inputs.coin_control;
    let credits = bus.game.inputs.credits.low_digits();
    let CoinRecord {
        pending,
        pulses,
        price: needed,
        award,
        counted,
        ..
    } = *slot_at(slot).record(bus);
    let counted = counted.wrapping_add(1);
    slot_at(slot).count_coin(bus);
    let ret = Exit::Pc(r.pop_long(bus));

    r.flags_nz(pending as u32, 8);
    r.compare(credits as u32, 9, 16);
    if credits >= 9 {
        return ret;
    }
    move_w(r, 0, control & 0x1e0);
    let switch_on = control & 0x1e0 == 0;
    if switch_on {
        coins_switched(r, control, true);
    }
    if pending == 0 {
        return ret;
    }
    r.add(pulses as u32, 1, 8);
    // The sound queue: `addq.w #2` to its write index does not carry.
    move_w(r, 0, coins::COIN_SOUND);
    r.sr &= !X;
    r.set_db(0, needed);
    r.compare(needed as u32, counted as u32, 8);
    if needed != counted {
        return ret;
    }
    let award = award as i8 as u16;
    let left = r.sub(award as u32, 1, 16) as u16;
    r.set_dw(2, left);
    if award == 0 {
        return ret;
    }
    // The credits are decimal digits below 9, so no count carries.
    let now = bus.game.inputs.credits.low_digits();
    r.a[0] = address::CREDITS_END - 1;
    r.sr &= !X;
    r.compare(now as u32, 9, 16);
    r.set_dw(2, left.wrapping_sub(now - credits - 1));
    if now >= 9 {
        let before = if switch_on {
            control | COINS_ON
        } else {
            control
        };
        coins_switched(r, before, false);
    } else {
        r.set_dw(2, 0xffff);
    }
    ret
}

/// Slot 7's task (0x4813e..0x4834e), from its entry or a place it goes on
/// after a sleep or a trap, to its next `trap`. Where the engine's own
/// task ([`Random::run`]) goes on from the same place, it is run too,
/// and must leave the same memory, sleep and resume point.
pub fn random(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8], at: u32) -> Exit {
    let resume = match at {
        0x4813e | 0x48270 => Some(Random::Pass),
        0x4819e => Some(Random::Coins),
        0x481e8 => Some(Random::ServiceDebounce),
        0x48212 => Some(Random::ServiceCooldown),
        0x4824e => Some(Random::AttractStarted),
        0x48344 => Some(Random::Pulse {
            slot: slot_at(r.a[1]),
        }),
        _ => None,
    };
    let before = (bus.game.clone(), *bus.coin_ctrl);
    let exit = random_segment(bus, r, inputs, at);
    if let Some(resume) = resume {
        engine_task_agrees(bus, r, inputs, resume, exit, before);
    }
    exit
}

/// Runs the engine's task from `before` and compares what it leaves with
/// what the segment left.
fn engine_task_agrees(
    bus: &mut Bus,
    r: &Regs,
    inputs: [u16; 8],
    mut resume: Random,
    exit: Exit,
    before: (GameState, u16),
) {
    let segment = (bus.game.clone(), *bus.coin_ctrl);
    let mut expected = bus.ram_image();
    let (frames, next) = if exit == (Exit::Trap { n: 1, at: 0x3b234 }) {
        // The engine's step goes on past the kill, the spawn and into the
        // one-frame sleep after them.
        Slot(2).kill(bus);
        Slot(1).spawn(bus, START_SCREEN_ENTRY);
        expected = bus.ram_image();
        (1, 0x4824e)
    } else {
        // The saved registers and 0x3b5a8, then the task's own return.
        (r.d[0] as u8, r.rl(bus, r.usp + 64))
    };
    *bus.game = before.0;
    *bus.coin_ctrl = before.1;
    let slept = resume.run(&mut Scheduler::new(), bus, &io_of(inputs));
    assert!(matches!(slept, Yield::Sleep(n) if n == frames));
    let resumes = match resume {
        Random::Pass => 0x48270,
        Random::Coins => 0x4819e,
        Random::ServiceDebounce => 0x481e8,
        Random::ServiceCooldown => 0x48212,
        Random::AttractStarted => 0x4824e,
        Random::Pulse { slot } => {
            assert_eq!(slot, slot_at(r.a[1]));
            0x48344
        }
    };
    assert_eq!(resumes, next, "where the task goes on");
    for (i, (engine, segment)) in bus.ram_image().iter().zip(&expected).enumerate() {
        let a = A5 + i as u32;
        assert!(
            engine == segment,
            "the engine's task leaves {engine:#04x} at {a:#x}, its parts {segment:#04x}"
        );
    }
    assert_eq!(*bus.coin_ctrl, segment.1);
    *bus.game = segment.0;
}

/// Sleeps through the wrapper at `wrapper`, going on at `ret`.
fn sleeps(bus: &mut Bus, r: &mut Regs, wrapper: u32, ret: u32) -> Exit {
    r.push_long(bus, ret);
    sleep(bus, r, wrapper)
}

fn random_segment(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8], at: u32) -> Exit {
    match at {
        0x4813e | 0x48270 => {
            if at == 0x4813e {
                r.set_sp(A5 + 0x622);
            }
            let player = if bus.game.play.mode == GameMode::P1VsCpu {
                PlayerId::P1
            } else {
                PlayerId::P2
            };
            r.a[1] = bus.player(player).stick.map_or(0, Stick::address);
            r.a[0] = address::RANDOM_STATE + 8;
            let old = bus.game.inputs.random.0[7];
            task::step_random(bus);
            // The last two additions: the eighth byte, then its 15.
            let sum = r.add(bus.game.inputs.random.0[6] as u32, old as u32, 8);
            let sum = r.add(sum, 15, 8);
            r.set_db(0, sum as u8);
            sleeps(bus, r, 0x3b51a, 0x4819e)
        }
        0x4819e => {
            for (slot, ret) in CoinSlot::all().zip([0x481a6, 0x481ae, 0x481b6, 0x481be]) {
                r.a[1] = record_at(slot);
                called(bus, r, ret, coin_slot);
            }
            let credits = bus.game.inputs.credits.low_digits();
            r.compare(credits as u32, 9, 16);
            if credits >= 9 {
                move_w(r, 0, COINS_ON);
                called(bus, r, 0x481d2, |bus, r| control(bus, r, 0x3b6a2).0);
                return start_check(bus, r);
            }
            if service_released(r, inputs) {
                return start_check(bus, r);
            }
            sleeps(bus, r, 0x3b532, 0x481e8)
        }
        0x481e8 => {
            if service_released(r, inputs) {
                return start_check(bus, r);
            }
            // The count's A0, from the credits it finds.
            let work = bus.ram_image();
            r.a[0] = address::CREDITS_END;
            loop {
                r.a[0] -= 1;
                if work[(r.a[0] - WORK_BASE) as usize] != 9 {
                    break;
                }
            }
            coins::service_credit(bus);
            move_w(r, 0, coins::COIN_SOUND);
            r.sr &= !X;
            sleeps(bus, r, 0x3b552, 0x48212)
        }
        0x48212 => start_check(bus, r),
        0x48238 => {
            move_w(r, 0, 1);
            r.a[0] = START_SCREEN_ENTRY;
            r.push_long(bus, 0x48248);
            trap_call(bus, r, 0x3b20a)
        }
        0x48248 => sleeps(bus, r, 0x3b51a, 0x4824e),
        0x4824e => pulses(bus, r, 3, record_at(CoinSlot::FIRST)),
        0x48344 => {
            let mask = r.d[2] as u16;
            move_w(r, 0, mask);
            called(bus, r, 0x4834c, |bus, r| control(bus, r, 0x3b6a2).0);
            let ret = r.pop_long(bus);
            assert_eq!(ret, 0x48262, "the pulse's caller");
            next_pulse(bus, r)
        }
        _ => panic!("no segment of slot 7's task at {at:#x}"),
    }
}

/// `move.w ($c,A6),D0`, `andi.w #4,D0`: the service switch, active low.
fn service_released(r: &mut Regs, inputs: [u16; 8]) -> bool {
    move_w(r, 0, inputs[6] & 4);
    inputs[6] & 4 != 0
}

/// 0x48212: the attract mode's start on a credit, to the `trap #1` that
/// ends slot 2, or on to the pulses.
fn start_check(bus: &mut Bus, r: &mut Regs) -> Exit {
    let demo = bus.game.system.mode.byte();
    r.compare(demo as u32, 0, 8);
    if task::credit_starts(bus) {
        move_w(r, 0, 2);
        r.push_long(bus, 0x48238);
        return trap_call(bus, r, 0x3b230);
    }
    pulses(bus, r, 3, record_at(CoinSlot::FIRST))
}

/// 0x4824e and 0x48256: the coin counters from the loop count `d1` and the
/// structure `a1`, to a pulse's sleep or the pass's last one.
fn pulses(bus: &mut Bus, r: &mut Regs, d1: u16, a1: u32) -> Exit {
    r.set_dw(1, d1);
    r.a[1] = a1;
    // `asl.w #1` of a count from 0 to 3.
    r.set_dw(0, d1 << 1);
    r.sr &= !X;
    let mask = bus.rw(COUNTER_BITS + 2 * d1 as u32);
    move_w(r, 2, mask);
    r.push_long(bus, 0x48262);
    let before = bus.game.inputs.coin_control;
    if slot_at(a1).start_counter_pulse(bus) {
        r.set_dw(6, before);
        move_w(r, 0, before | mask);
        return sleeps(bus, r, 0x3b532, 0x48344);
    }
    r.flags_nz(0, 8);
    r.pop_long(bus);
    next_pulse(bus, r)
}

/// 0x48262: `adda.w #8,A1`, `dbra D1`, then the pass's last sleep.
fn next_pulse(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.a[1] += 8;
    let d1 = r.d[1] as u16;
    if d1 != 0 {
        return pulses(bus, r, d1 - 1, r.a[1]);
    }
    r.set_dw(1, 0xffff);
    sleeps(bus, r, 0x3b532, 0x48270)
}
