//! The seam for the fighters: their frame of the fight, the
//! input handler, the start of a move, facing, the centres, and the
//! clamps and the pushing apart.

use super::{Exit, Regs};
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;
use crate::flow::stage;
use crate::flow::state::GameMode;

/// The player whose structure A0 has.
pub(super) fn player_at(r: &Regs) -> PlayerId {
    PlayerId::of_structure(r.a[0]).expect("a player at A0")
}

/// The fighter D1 has, and the one above it.
pub(super) fn fighters_at(r: &Regs) -> (FighterSlot, FighterSlot) {
    (fighter_at(r), slot((r.d[1] >> 16) as u16))
}

pub(super) fn fighter_at(r: &Regs) -> FighterSlot {
    slot(r.d[1] as u16)
}

fn slot(offset: u16) -> FighterSlot {
    FighterSlot::of_offset(offset).expect("a fighter in D1")
}

/// 0x429f2: a frame of both fighters. D1 is left with the second's object
/// and, above it, its opponent's.
pub fn run(bus: &mut Bus, r: &mut Regs) -> Exit {
    let second = bus.dispatch_order()[1];
    bus.dispatch_fighters();
    let (me, other) = bus.player_entities(second);
    r.d[1] = u32::from(other.offset()) << 16 | u32::from(me.offset());
    Exit::Pc(r.pop_long(bus))
}

/// 0x402f8: the input of the player at A0.
pub fn input(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.input_handler(player_at(r));
    Exit::Pc(r.pop_long(bus))
}

/// 0x43be8 (across) and 0x43bda (down): D7 the centre of the object at D1.
pub fn centre(bus: &mut Bus, r: &mut Regs, across: bool) -> Exit {
    let fighter = bus.fighter(fighter_at(r));
    let (at, centre) = if across {
        (fighter.cells[0].x, fighter.centre_x())
    } else {
        (fighter.cells[0].y, fighter.centre_y())
    };
    r.set_dw(6, at);
    let half = centre.wrapping_sub(at);
    r.add(half as u32, at as u32, 16);
    // The multiplication clears the high word.
    r.d[7] = centre as u32;
    Exit::Pc(r.pop_long(bus))
}

/// The object at D1 kept on the screen, down (0x43c18) and across
/// (0x43c9a), clear of the other's body (0x43d7c), and turned to the left
/// (0x43fa8) or the right (0x4405a).
pub fn place(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (me, other) = fighters_at(r);
    match at {
        0x43c18 => bus.clamp_y(me),
        0x43c9a => bus.clamp_x(me),
        0x43d7c => bus.push_apart(me, other),
        0x43fa8 => bus.fighter_mut(me).face_left(),
        0x4405a => bus.fighter_mut(me).face_right(),
        _ => panic!("nothing placed at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x441b0: the object at D1 starts the move D2 of the player at A0.
pub fn start_move(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.start_move(fighter_at(r), player_at(r), Move(r.d[2] as u8));
    Exit::Pc(r.pop_long(bus))
}

/// 0x44114 (P1's), 0x44128 (P2's), 0x4413c and 0x44158 (the CPU's, against
/// P1 and P2): a fighter placed for the start of a round.
pub fn enter(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (player, mode) = match at {
        0x44114 => (PlayerId::P1, GameMode::Versus),
        0x44128 => (PlayerId::P2, GameMode::Versus),
        0x4413c => (PlayerId::Cpu, GameMode::P1VsCpu),
        0x44158 => (PlayerId::Cpu, GameMode::P2VsCpu),
        _ => panic!("no fighter placed at {at:#x}"),
    };
    stage::place_fighter(bus, player, mode);
    Exit::Pc(r.pop_long(bus))
}

/// 0x40b72 (the punch) and 0x40b80 (the kick) of the player at A0: D2 the
/// move the table at A3 has for its strength. It returns to its caller's
/// next instruction when it has one, 4 bytes on when not.
pub fn pick(bus: &mut Bus, r: &mut Regs, kick: bool) -> Exit {
    let player = player_at(r);
    let button = if kick { Button::Kick } else { Button::Punch };
    let strength = bus.player(player).strength(button) & 0xfe;
    let ret = r.pop_long(bus);
    let Some(mv) = bus.pick_by_strength(player, button, r.a[3], fighter_at(r)) else {
        r.set_dw(2, strength as u16);
        r.a[3] = ret + 4;
        return Exit::Pc(ret + 4);
    };
    r.set_dw(2, mv.0 as u16);
    Exit::Pc(ret)
}
