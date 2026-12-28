//! The seam for the display: the palette load, the scroll and
//! layer registers, the text blocks and digits, the decimal arithmetic, the
//! effects and the camera. The screen task's steps are in
//! [`super::places`].

use super::fighters::{fighter_at, player_at};
use super::regs::X;
use super::{io_of, sleep, Exit, Regs};
use crate::display::{decimal, hud, layers, screens, text};
use crate::display::{draw_number, draw_number_blanked, TextWriter};
use crate::fighter::Bus;
use crate::flow::state::{address, Event};

const TEXT: u32 = 0x80_0000;

/// 0x3b5f8 (A0 the palette, D1 its place) and 0x3b61c (A1 the palette RAM):
/// the load, up to its sleep.
pub fn load_palette(bus: &mut Bus, r: &mut Regs) -> Exit {
    layers::upload_palette(bus, r.a[0], r.d[1] as u16);
    loaded(bus, r)
}

/// The load done: its place saved, asleep for a frame.
fn loaded(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.movem_push(bus, &[1, 8]);
    r.a[1] = 0xb0_0000;
    let end = (r.d[1] as u16).wrapping_add(0x200);
    r.add(end.wrapping_sub(4) as u32, 4, 16);
    r.set_dw(1, end);
    r.a[0] += 0x200;
    r.set_dw(2, 0);
    r.push_long(bus, 0x3b634);
    sleep(bus, r, 0x3b51a)
}

/// 0x3b634, its sleep over: the return, or the pulse and a frame's sleep.
pub fn palette_loaded(bus: &mut Bus, r: &mut Regs, inputs: [u16; 8]) -> Exit {
    r.movem_pop(bus, &[1, 8]);
    let before = bus.game.system.graphics;
    if layers::palette_loaded(bus, &io_of(inputs)) {
        r.set_dw(0, 0x40);
        r.flags_nz(0x40, 16);
        return Exit::Pc(r.pop_long(bus));
    }
    r.set_db(6, before);
    r.push_long(bus, 0x3b612);
    sleep(bus, r, 0x3b51a)
}

/// 0x3b612: the pulse over, the load again.
pub fn load_palette_again(bus: &mut Bus, r: &mut Regs) -> Exit {
    r.set_db(6, bus.game.system.graphics);
    layers::load_palette_again(bus, r.a[0], r.d[1] as u16);
    loaded(bus, r)
}

/// 0x3b644 (on) and 0x3b690 (off): D0.b's layers.
pub fn layers(bus: &mut Bus, r: &mut Regs, on: bool) -> Exit {
    r.set_db(6, bus.game.system.graphics);
    let mask = r.d[0] as u8;
    if on {
        layers::gfx_on(bus, mask);
    } else {
        layers::gfx_off(bus, mask);
    }
    let now = bus.game.system.graphics;
    r.set_db(0, now);
    r.flags_nz(now as u32, 8);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3b674 (the foreground) and 0x3b682 (the background): scrolled by D0.w.
pub fn scroll(bus: &mut Bus, r: &mut Regs, foreground: bool) -> Exit {
    scrolled(bus, r, foreground);
    Exit::Pc(r.pop_long(bus))
}

fn scroll_of(bus: &Bus, foreground: bool) -> u16 {
    if foreground {
        bus.game.view.fg_scroll
    } else {
        bus.game.view.bg_scroll
    }
}

fn scrolled(bus: &mut Bus, r: &mut Regs, foreground: bool) {
    let by = r.d[0] as u16;
    r.add(scroll_of(bus, foreground) as u32, by as u32, 16);
    if foreground {
        layers::add_fg_scroll(bus, by);
    } else {
        layers::add_bg_scroll(bus, by);
    }
    left_scrolled(bus, r, foreground);
}

fn left_scrolled(bus: &Bus, r: &mut Regs, foreground: bool) {
    let now = scroll_of(bus, foreground);
    r.set_dw(0, now);
    r.flags_nz(now as u32, 16);
}

/// 0x437d8: the stage's place on both scroll layers.
pub fn stage_reset(bus: &mut Bus, r: &mut Regs) -> Exit {
    layers::stage_reset(bus);
    let country = (bus.game.play.route as i8 as i32 as u32) << 2;
    let stage = (bus.game.play.stage as i8 as u16) << 1;
    let index = (stage & 0xff00) | (stage as u8).wrapping_add(bus.game.play.fight) as u16;
    r.set_dw(2, index << 1);
    r.a[0] = bus.rl(0x437ee + country);
    // The background's scroll starts from 0: no carry.
    r.sr &= !X;
    left_scrolled(bus, r, false);
    r.flags_nz(0, 16);
    Exit::Pc(r.pop_long(bus))
}

/// 0x438ea: a frame of the stage's drift.
pub fn drift(bus: &mut Bus, r: &mut Regs) -> Exit {
    let count = bus.game.view.drift_frames;
    let (at, before) = (bus.game.view.drift, bus.game.view.bg_scroll);
    layers::drift_stage(bus);
    if count != 4 {
        r.add(count as u32, 1, 8);
    } else {
        let by = bus.game.view.drift.wrapping_sub(at);
        r.add(before as u32, by as u32, 16);
        left_scrolled(bus, r, false);
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x436b8 (the country's) and 0x43748 (the stage's): the palette asked of
/// the vblank, then the speed sleep.
pub fn request_palette(bus: &mut Bus, r: &mut Regs, country: bool) -> Exit {
    if country {
        layers::request_country_palette(bus);
    } else {
        layers::request_stage_palette(bus);
    }
    r.set_dw(2, (bus.game.play.stage as u16) << 2);
    r.a[0] = bus.game.system.palette.source;
    // The stage's `lsl.w #2`, then the request's `ori.b #$ff`.
    r.sr &= !X;
    r.flags_nz(0xff, 8);
    r.push_long(bus, if country { 0x436e6 } else { 0x43776 });
    sleep(bus, r, 0x3b5aa)
}

/// 0x436e6 and 0x43776, their sleep over: the return.
pub fn end(bus: &mut Bus, r: &mut Regs) -> Exit {
    Exit::Pc(r.pop_long(bus))
}

/// 0x422ba: the text layer filled with tile 0x4a, for the announcement.
pub fn blank_screen(bus: &mut Bus, r: &mut Regs) -> Exit {
    text::cover_screen(bus);
    r.a[0] = TEXT + 0x1000;
    r.set_dw(0, 0xffff);
    r.set_dw(1, 0x4a);
    r.flags_nz(0x4a, 16);
    Exit::Pc(r.pop_long(bus))
}

/// 0x422d0 (D0.b the event) and 0x422e0, its sleep over.
pub fn event(bus: &mut Bus, r: &mut Regs, asked: bool) -> Exit {
    if asked {
        screens::request_event(bus, Event::load(r.d[0] as u8));
    } else {
        let waits = bus.game.play.scene.byte() & 0x20;
        r.set_db(0, waits);
        r.flags_nz(waits as u32, 8);
        if waits == 0 {
            return Exit::Pc(r.pop_long(bus));
        }
    }
    r.flags_nz(bus.game.play.scene.byte() as u32, 8);
    r.push_long(bus, 0x422e0);
    sleep(bus, r, 0x3b5aa)
}

/// The text blocks at A0: 0x3bba0 and 0x3bb98 with no delay in D4 (single
/// cells), 0x3bc3e and 0x3bc36 (2 x 2), 0x3bd00 and 0x3bd3e (erased).
pub fn block(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let block = r.a[0];
    match at {
        0x3bba0 | 0x3bb98 => text::text_block(bus, block),
        0x3bc3e | 0x3bc36 => text::text_block_2x2(bus, block),
        0x3bd00 => text::erase_block(bus, block),
        0x3bd3e => text::erase_block_2x2(bus, block),
        _ => panic!("no text block at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// A text block being typed: 0x3bb98 (single cells) or 0x3bc36 (2 x 2) with
/// a delay in D4.
pub struct Typing {
    writer: TextWriter,
    big: bool,
}

impl Typing {
    pub fn new(bus: &Bus, at: u32, block: u32, delay: u8) -> Typing {
        let big = match at {
            0x3bb98 => false,
            0x3bc36 => true,
            _ => panic!("no typewriter at {at:#x}"),
        };
        let writer = TextWriter::new(bus, block, delay);
        Typing { writer, big }
    }

    /// On to the next sleep, and its frames; none at the block's end.
    pub fn run(&mut self, bus: &mut Bus) -> Option<u8> {
        if self.big {
            self.writer.run_2x2(bus)
        } else {
            self.writer.run(bus)
        }
    }
}

/// 0x3bd96 (the credits' cells) and 0x3bdb0 (the whole layer): blanked.
pub fn blank(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    match at {
        0x3bd96 => hud::erase_credit_digits(bus),
        0x3bdb0 => text::clear_text_layer(bus),
        _ => panic!("nothing blanked at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// The digits: A0's at the cells A1 with the attribute D0.w, the leading
/// zeros blank (0x3bdce and 0x3bea8: 8, 0x3bdda: 4, 0x3bde6: 3) or not
/// (0x3bdf2, D1.w and one more); and those with a place of their own.
pub fn digits(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (src, cell) = (r.a[0], r.a[1]);
    let (d0, d1) = (r.d[0] as u16, r.d[1] as u16);
    match at {
        0x3bdce | 0x3bea8 | 0x3bdda | 0x3bde6 => {
            let count = match at {
                0x3bdda => 4,
                0x3bde6 => 3,
                _ => 8,
            };
            let digits = r.bytes(bus, src, src + count);
            draw_number_blanked(bus, &digits, cell, d0);
        }
        0x3bdf2 => {
            let digits = r.bytes(bus, src, src + d1 as u32 + 1);
            draw_number(bus, &digits, cell, d0);
        }
        // A fighter's name, at P1's place and P2's.
        0x3be1e | 0x3be26 => {
            let place = if at == 0x3be1e { 0x2ac } else { 0x3ac };
            hud::draw_name(bus, src, place);
            r.set_dw(0, place as u16);
        }
        0x3be42 => hud::draw_top_score(bus),
        0x3be5e | 0x3be66 | 0x3be6a => {
            match at {
                0x3be5e => r.a[0] = 0xff_86b0,
                0x3be66 => r.a[0] = 0xff_86da,
                _ => {}
            }
            hud::draw_player_score(bus, player_at(r));
        }
        0x3be8a => hud::draw_credit_digits(bus),
        0x3beb4 => hud::draw_time_digits(bus),
        0x422ec | 0x42302 | 0x42318 => {
            let (src, cell) = match at {
                0x422ec => (address::TALLY_TIME, 0x80_063e),
                0x42302 => (address::TALLY_VITALITY + 1, 0x80_073e),
                _ => (address::TALLY_BONUS, 0x80_0846),
            };
            match at {
                0x422ec => hud::draw_tally_time(bus),
                0x42302 => hud::draw_tally_vitality(bus),
                _ => {
                    hud::draw_tally_bonus(bus);
                    r.set_dw(1, 4);
                }
            }
            (r.a[0], r.a[1]) = (src, cell);
            r.set_dw(0, 0x9000);
        }
        _ => panic!("no digits at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bfe4 (D0.w, eight hex digits), 0x3bffc (D0.w, four) and 0x3c014 (D0.b, two), at A0 with the
/// attribute D1.w.
pub fn hex(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (cell, value, attribute) = (r.a[0], r.d[0], r.d[1] as u16);
    match at {
        0x3bfe4 => {
            text::write_hex_bytes(bus, cell, value as u16, attribute);
            r.a[0] += 16;
            r.set_dw(0, value as u16 & 0xff);
        }
        0x3bffc => {
            text::write_hex_word(bus, cell, value as u16, attribute);
            r.a[0] += 8;
            r.set_dw(0, value as u16 & 0xff);
        }
        0x3c014 => {
            text::write_hex_byte(bus, cell, value as u8, attribute);
            r.a[0] += 4;
        }
        _ => panic!("no hex digits at {at:#x}"),
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bed2: the player at A0's round wins.
pub fn round_markers(bus: &mut Bus, r: &mut Regs) -> Exit {
    hud::round_markers(bus, player_at(r));
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bf22: both empty health bars.
pub fn health_bars(bus: &mut Bus, r: &mut Regs) -> Exit {
    hud::health_bars(bus);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bf5a: D0.w as the decimal digits before A0.
pub fn to_decimal(bus: &mut Bus, r: &mut Regs) -> Exit {
    let mut number = r.bytes(bus, r.a[0] - 8, r.a[0]);
    decimal::add_binary(bus.rom, r.d[0] as u16, &mut number);
    r.put(bus, r.a[0] - number.len() as u32, &number);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3ba0e (7 digits) and 0x3ba12 (D0.w and one more): the decimal number
/// before A1 added to the one before A0.
pub fn decimal_add(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let digits = match at {
        0x3ba0e => 7,
        0x3ba12 => (r.d[0] as u16) as u32 + 1,
        _ => panic!("no decimal sum at {at:#x}"),
    };
    let mut number = r.bytes(bus, r.a[0] - digits, r.a[0]);
    decimal::add(&mut number, &r.bytes(bus, r.a[1] - digits, r.a[1]));
    r.put(bus, r.a[0] - number.len() as u32, &number);
    added(r, digits);
    Exit::Pc(r.pop_long(bus))
}

fn added(r: &mut Regs, digits: u32) {
    r.a[0] -= digits;
    r.a[1] -= digits;
    r.set_dw(0, 0xffff);
}

/// 0x3b9f0: the points at D0.w in the table to the score of the fighter at
/// D1's player.
pub fn add_score(bus: &mut Bus, r: &mut Regs) -> Exit {
    let (fighter, points) = (fighter_at(r), r.d[0] as u8);
    r.a[0] = bus.player_of(fighter).structure() + 0x29;
    r.a[1] = 0x146d6 + points as u32 + 7;
    bus.add_score(fighter, points);
    if bus.game.system.mode != crate::scheduler::state::Mode::Attract {
        added(r, 7);
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x3ba4a: the 8-digit decimal number before A1 taken from the one before
/// A0.
pub fn decimal_sub(bus: &mut Bus, r: &mut Regs) -> Exit {
    let mut number = r.bytes(bus, r.a[0] - 8, r.a[0]);
    let borrow = decimal::subtract(
        &mut number,
        &r.bytes(bus, r.a[1] - 8, r.a[1]),
        r.sr & X == 0,
    );
    r.put(bus, r.a[0] - number.len() as u32, &number);
    r.set_dw(0, 7);
    r.sr = r.sr & !X | if borrow { X } else { 0 };
    r.flags_nz(r.rb(bus, r.a[0] - 8) as u32, 8);
    Exit::Pc(r.pop_long(bus))
}

/// 0x3bac2 (16 digits), 0x3baca (8), 0x3bad2 (5) and 0x3bada (4): whether
/// those at A0 are all 0. It returns to its caller's next instruction when
/// they are, 4 bytes on when not.
pub fn all_zero(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let digits = match at {
        0x3bac2 => 16,
        0x3baca => 8,
        0x3bad2 => 5,
        0x3bada => 4,
        _ => panic!("no test for 0 at {at:#x}"),
    };
    let start = r.a[0];
    let zero = decimal::is_zero(&r.bytes(bus, start, start + digits));
    let ret = r.pop_long(bus);
    if zero {
        r.a[0] = start + digits;
        r.set_dw(0, 0xffff);
        r.set_dw(2, 0);
        return Exit::Pc(ret);
    }
    let first = (0..digits).find(|&i| r.rb(bus, start + i) != 0).unwrap();
    r.set_dw(0, (digits - 1 - first) as u16);
    r.set_dw(2, r.rb(bus, start + first) as u16);
    r.a[0] = ret + 4;
    Exit::Pc(ret + 4)
}

/// 0x3b96c..0x3b9ac: 3, 5, 7 .. 19 bytes cleared from A0, by the entry.
pub fn clear_bytes(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let count = 3 + 2 * ((at - 0x3b96c) / 8);
    clear(bus, r, r.a[0], count);
    r.a[0] += count;
    r.set_dw(0, 0xffff);
    r.flags_nz(0, 8);
    Exit::Pc(r.pop_long(bus))
}

/// The offset of an effect's slot, or of a fighter's object after them, and
/// the slot at the offset D2 has.
fn slot_offset(slot: usize) -> u16 {
    0x100 + 0x40 * slot as u16
}

fn slot_at(r: &Regs) -> usize {
    (r.d[2] as usize & 0xffff) / 0x40 - 4
}

/// 0x42d22: a frame of every effect.
pub fn run_effects(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.run_effects();
    Exit::Pc(r.pop_long(bus))
}

/// 0x42e1e (at the fighter's attack), 0x42f1e (big) and 0x42f72 (small): an
/// effect from the template at A0, D1 the fighter.
pub fn spawn_effect(bus: &mut Bus, r: &mut Regs, at: u32) -> Exit {
    let (template, fighter) = (r.a[0], fighter_at(r));
    let free = bus.free_effect_slot().is_some();
    match at {
        0x42e1e => bus.spawn_effect(fighter, template),
        0x42f1e => bus.spawn_effect_absolute(template, Some(fighter)),
        0x42f72 => bus.spawn_effect_small(template, Some(fighter)),
        _ => panic!("no effect spawned at {at:#x}"),
    }
    if free && at != 0x42e1e {
        r.a[0] = template + 0x20;
        // Where 0x4304c went on.
        r.a[2] = at + 0x0c;
    }
    Exit::Pc(r.pop_long(bus))
}

/// 0x42eb4: the effect at D2 made the template at A0.
pub fn transform_effect(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.transform_effect(slot_at(r), r.a[0]);
    r.a[0] += 0x20;
    Exit::Pc(r.pop_long(bus))
}

/// 0x42fc6: the effect at D2 takes the frame at A0.
pub fn effect_frame(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.effect_frame(slot_at(r), crate::fighter_data::EffectAt::Rom(r.a[0]));
    r.a[0] += 8;
    Exit::Pc(r.pop_long(bus))
}

/// 0x4302c: every effect moved D0.w across.
pub fn shift_effects(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.shift_effects_x(r.d[0] as u16);
    r.set_dw(2, 0x400);
    r.set_dw(7, 0xffff);
    Exit::Pc(r.pop_long(bus))
}

/// 0x4304c: D2 the first free slot. It returns to its caller's next
/// instruction when there is none, 4 bytes on when there is.
pub fn free_slot(bus: &mut Bus, r: &mut Regs) -> Exit {
    let ret = r.pop_long(bus);
    let Some(slot) = bus.free_effect_slot() else {
        r.set_dw(0, 0xffff);
        r.set_dw(2, 0x400);
        return Exit::Pc(ret);
    };
    r.set_dw(0, 11 - slot as u16);
    r.set_dw(2, slot_offset(slot));
    r.a[2] = ret + 4;
    Exit::Pc(ret + 4)
}

/// 0x43072: D3 the next live projectile after the effect at D2, returning
/// as [`free_slot`] does.
pub fn next_projectile(bus: &mut Bus, r: &mut Regs) -> Exit {
    let ret = r.pop_long(bus);
    let Some(slot) = bus.next_projectile(slot_at(r)) else {
        return Exit::Pc(ret);
    };
    r.set_dw(3, slot_offset(slot));
    r.a[2] = ret + 4;
    Exit::Pc(ret + 4)
}

/// 0x43234: the effect at D2's centre in D0, x in its high word.
pub fn effect_centre(bus: &mut Bus, r: &mut Regs) -> Exit {
    let (x, y) = bus.effect(slot_at(r)).centre();
    r.d[0] = (x as u32) << 16 | y as u32;
    Exit::Pc(r.pop_long(bus))
}

/// 0x43268: the effect at D2 freed if it has left the screen.
pub fn effect_offscreen(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.effect_offscreen(slot_at(r));
    Exit::Pc(r.pop_long(bus))
}

/// 0x4329c: how many effects are live, in D0.w.
pub fn count_effects(bus: &mut Bus, r: &mut Regs) -> Exit {
    let live = bus.live_effect_count();
    r.set_dw(0, live);
    Exit::Pc(r.pop_long(bus))
}

/// 0x4333a, as the collision handler of the effect at D2, which ends: its
/// caller's D1-D2/A1-A2 are on the stack.
pub fn end_effect(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.end_effect(slot_at(r));
    r.movem_pop(bus, &[1, 2, 9, 10]);
    Exit::Pc(r.pop_long(bus))
}

/// 0x4392c: the fighters' scroll requests.
pub fn camera(bus: &mut Bus, r: &mut Regs) -> Exit {
    bus.resolve_camera();
    Exit::Pc(r.pop_long(bus))
}

/// 0x43aa8: the scroll in D3.w cut to the room the fighter at D1 has.
pub fn camera_room(bus: &mut Bus, r: &mut Regs) -> Exit {
    let room = bus.camera_room(fighter_at(r), r.d[3] as u16);
    r.set_dw(3, room);
    Exit::Pc(r.pop_long(bus))
}

/// Clear `count` bytes from `start`.
pub(super) fn clear(bus: &mut Bus, r: &mut Regs, start: u32, count: u32) {
    let mut number = r.bytes(bus, start, start + count);
    decimal::clear(&mut number);
    r.put(bus, start, &number);
}
