//! The extended data bank's builder of the CPU's ten as 1987 player
//! fighters (ADR-0050), copied from the translation (`crates/sf-engine/src/data_bank.rs`).
//! It writes each one's table in the bank's layout into a scratch memory
//! beside the ROM's, which the loader reads as typed data ([`super::rom`]).
//!
//! Its helpers are the bank's that the ten's 1987 builders call. The
//! builders' tables of numbers, and the routines the streams name, are
//! copied whole, used or not.
#![allow(dead_code)]

mod adon;
mod birdie;
mod command_normals;
mod eagle;
mod geki;
mod gen;
mod joe;
mod lee;
mod mike;
mod retsu;
mod sagat;
mod throws;

pub(crate) use command_normals::{has_command_normals, CommandNormal, Starts};
pub use throws::{ThrowMoves, THROWN_MOVE, THROW_MOVE};

use super::controls::{Command, Fires};
use super::{EffectName, FighterData, Move, TournamentFighter};
use crate::rom::Rom;

/// One of the CPU's ten as the bank builds him for a player's side, typed
/// (ADR-0050): his table written into a scratch beside `rom`, read by the
/// loader that reads the ROM's, and the scratch dropped. `poses` are his
/// own drawings, by name, and `throw` his throw's moves (ADR-0059).
pub fn build_player(rom: &[u8], fighter: TournamentFighter, poses: &Poses, throw: &ThrowMoves) -> Result<FighterData, String> {
    let (build, _) = module(fighter).ok_or_else(|| format!("no builder for {fighter:?} yet"))?;
    let mut region = build(rom, poses)?;
    let throw = throws::from_art(rom, &mut region, fighter, poses, throw).map_err(|why| format!("{fighter:?}'s throw: {why}"))?;
    let region = fits(region)?;
    let image = with_region(rom, &region);
    let entries: Vec<u32> = crate::known::damage_entries(rom).into_iter().collect();
    super::rom::fighter_of_bank(Rom(&image), fighter, region.base, &entries, Some(throw))
        .map(|loaded| loaded.data)
        .ok_or_else(|| format!("{fighter:?}'s table, as the bank wrote it, does not load"))
}

/// How the bank builds one of the ten: his region of it, from the ROM and
/// his own drawings.
type Build = fn(&[u8], &Poses) -> Result<Region, String>;

/// One of the ten's module in the bank: how it builds him, and the names
/// the read model gives the moves it names.
fn module(fighter: TournamentFighter) -> Option<(Build, &'static [(Move, &'static str)])> {
    Some(match fighter {
        TournamentFighter::Retsu => (retsu::build, retsu::NAMES),
        TournamentFighter::Geki => (geki::build, geki::NAMES),
        TournamentFighter::Joe => (joe::build, joe::NAMES),
        TournamentFighter::Mike => (mike::build, mike::NAMES),
        TournamentFighter::Lee => (lee::build, lee::NAMES),
        TournamentFighter::Gen => (gen::build, gen::NAMES),
        TournamentFighter::Birdie => (birdie::build, birdie::NAMES),
        TournamentFighter::Eagle => (eagle::build, eagle::NAMES),
        TournamentFighter::Adon => (adon::build, adon::NAMES),
        TournamentFighter::Sagat => (sagat::build, sagat::NAMES),
        _ => return None,
    })
}

/// The name the read model gives one of the ten's own moves in `slot`,
/// where the bank builds him and names the slot: his specials', and
/// Eagle's two-stick thrust, as the move registry gives them.
pub(crate) fn own_name(fighter: TournamentFighter, slot: u8) -> Option<&'static str> {
    let (_, names) = module(fighter)?;
    names.iter().find(|(mv, _)| mv.0 == slot).map(|&(_, name)| name)
}

/// The ROM with a region of the bank written beside it.
fn with_region(rom: &[u8], region: &Region) -> Vec<u8> {
    let (base, end) = (region.base as usize, region.here() as usize);
    let mut image = rom.to_vec();
    image.resize(image.len().max(end), 0);
    image[base..end].copy_from_slice(&region.bytes);
    image
}

/// Ryu or Ken as the ROM has him, with his throw (ADR-0059): from his
/// art where it is given, else from the ROM's poses alone, as the
/// translation builds it. The throw is written in his slot of the bank,
/// beside the ROM, and the fight keeps him at the ROM's addresses.
pub(crate) fn with_throw(rom: &[u8], fighter: TournamentFighter, art: Option<(&Poses, &ThrowMoves)>, entries: &[u32]) -> Result<super::rom::Loaded, String> {
    let mut region = Region::new(table_address(fighter));
    let throw = match art {
        Some((poses, moves)) => throws::from_art(rom, &mut region, fighter, poses, moves)?,
        None => throws::from_rom(rom, &mut region, fighter),
    };
    let image = with_region(rom, &fits(region)?);
    super::rom::fighter_with_throw(Rom(&image), fighter, entries, throw).ok_or_else(|| format!("{fighter:?} with his throw does not load"))
}

/// A fighter's slot at his table's address, with room for his table, the
/// apex pointer, the special slots' records, the move headers and the
/// room the bank keeps for more headers, as it lays every slot out; then
/// Lee's and Eagle's command-normal area ([`command_normals`]).
fn new_slot(fighter: TournamentFighter) -> Region {
    let mut region = Region::new(table_address(fighter));
    region.put(&[0; SLOT_RECORDS as usize]);
    if has_command_normals(fighter) {
        region.put(&[0; command_normals::POINTERS as usize * 4]);
    }
    region
}

/// Whether `address` is in the bank, where a table's own records are.
pub(crate) fn holds(address: u32) -> bool {
    (DATA_BANK_BASE..=DATA_BANK_END).contains(&address)
}

/// A bank table's move headers, by move, up to the last it has; and the
/// moves it leaves out, which have `instead`'s.
pub(crate) fn headers(rom: Rom<'_>, table: u32, instead: Move) -> Option<(Vec<u32>, Vec<usize>)> {
    let named: Vec<Option<u32>> = (0..u32::from(PLAYER_MOVES)).map(|mv| Some(rom.long(table + mv * 4)).filter(|&at| at != 0)).collect();
    let count = named.iter().rposition(Option::is_some)? + 1;
    let instead = named[usize::from(instead.0)]?;
    let left_out = (0..count).filter(|&mv| named[mv].is_none()).collect();
    Some((named[..count].iter().map(|at| at.unwrap_or(instead)).collect(), left_out))
}

/// The jumps' attacks a bank table's apex record names: for each jump
/// (up, forward, back) the punch's and the kick's strength table and
/// their streams, light to heavy. None where it names no record.
pub(crate) fn jump_tables(rom: Rom<'_>, table: u32) -> Option<crate::fighters::calls::JumpTables> {
    let record = apex_record(rom, table)?;
    Some(std::array::from_fn(|jump| {
        std::array::from_fn(|button| {
            let entry = record + 4 + 0x18 * button as u32 + 8 * jump as u32;
            let streams = rom.long(entry + 4);
            (rom.long(entry), [0, 1, 2].map(|strength| rom.long(streams + 4 * strength)))
        })
    }))
}

/// How far down the screen the middle of a bank table's fighter is as he
/// lands from a jump: the height its apex record names after the apex
/// call. None where it names no record.
pub(crate) fn landing_centre(rom: Rom<'_>, table: u32) -> Option<i16> {
    apex_record(rom, table).map(|record| rom.word(record + 2) as i16)
}

/// The apex record a bank table names, if it names one.
fn apex_record(rom: Rom<'_>, table: u32) -> Option<u32> {
    Some(rom.long(table + APEX_POINTER)).filter(|&record| record != 0)
}

/// Where each tracker fires its special, in [`TRACKERS`]' order: the
/// Tatsumaki's, the Shoryuken's, the Hadoken's.
const FIRES: [Fires; 3] = [Fires::Back, Fires::DownForward, Fires::Forward];

/// The commands a bank table's special slots name, in the trackers'
/// order, with the motions of `of_1987`, the 1987 handler's three in that
/// order. As the old port's handler does, a tracker and button fire the
/// first of the three slots that names them and whose move the table has.
/// None for a slot that names a charge, which no 1987 handler has.
pub(crate) fn commands(rom: Rom<'_>, table: u32, of_1987: &[Command]) -> Option<Vec<Command>> {
    let mut commands: Vec<(usize, Command)> = Vec::new();
    for slot in SPECIAL_SLOTS {
        let kind = rom.byte(table + SPECIALS + special_record(slot));
        let tracker = u32::from(kind & 0x7f);
        let header = rom.long(table + u32::from(slot) * 4);
        if tracker == 0 || header == 0 || rom.byte(header + 8) == 0 {
            continue;
        }
        let at = TRACKERS.iter().position(|&t| t == tracker)?;
        let button = if kind & 0x80 != 0 { crate::fighter_data::Button::Kick } else { crate::fighter_data::Button::Punch };
        if commands.iter().any(|&(was, c)| was == at && c.button == button) {
            continue;
        }
        commands.push((at, Command { directions: of_1987.get(at)?.directions, button, fires: FIRES[at], special: Move(slot) }));
    }
    commands.sort_by_key(|&(at, _)| at);
    Some(commands.into_iter().map(|(_, command)| command).collect())
}

/// His own effect whose template is at `template`, by its place among
/// `own`, which it joins if new.
pub(crate) fn own_effect(own: &mut Vec<u32>, template: u32) -> EffectName {
    let n = own.iter().position(|&at| at == template).unwrap_or_else(|| {
        own.push(template);
        own.len() - 1
    });
    EffectName::Own(n as u8)
}

/// The first address of the bank.
pub const DATA_BANK_BASE: u32 = 0x10_0000;
/// The last address of the bank: forty [`FIGHTER_SPAN`] slots, one for
/// each [`RosterFighter`]. Only the twelve tournament fighters' slots are
/// built so far.
pub const DATA_BANK_END: u32 = 0x37_ffff;
/// Each fighter's slot in the bank.
pub const FIGHTER_SPAN: u32 = 0x1_0000;
/// Move slots in an extended bank table (`0x00..=0x3f`).
pub const PLAYER_MOVES: u8 = 0x40;
const MOVE_HEADER_SIZE: u32 = 0x30;
/// Where, from a bank table, the long naming its jump-apex record sits
/// (just after the table), for the anytime jump attacks.
pub const APEX_POINTER: u32 = PLAYER_MOVES as u32 * 4;
/// Where, from a bank table, the special slots' records sit, one for each
/// of `0x19`, `0x1a` and `0x1b` (see the module docs and [`SpecialSlot`]).
pub const SPECIALS: u32 = APEX_POINTER + 4;
/// The size of a special slot's record.
pub const SPECIAL_SLOT_SIZE: u32 = 8;
/// The special slots, the move ids a command tracker starts.
pub const SPECIAL_SLOTS: [u8; 3] = [0x19, 0x1a, 0x1b];
/// The special slots' records a bank table has room for: the three, and
/// one more that no 1987 table uses.
const SPECIAL_RECORDS: u32 = 4;
const MOVE_HEADERS: u32 = SPECIALS + SPECIAL_RECORDS * SPECIAL_SLOT_SIZE;

/// Where special slot `slot`'s record sits from [`SPECIALS`].
const fn special_record(slot: u8) -> u32 {
    let index = if slot == 0x1f { 3 } else { slot.wrapping_sub(0x19) as u32 };
    index * SPECIAL_SLOT_SIZE
}
/// After the move headers, the bank keeps room for six more tables of
/// header pointers, which no 1987 table uses; a slot's own records begin
/// after them.
const LATER_HEADERS: u32 = MOVE_HEADERS + PLAYER_MOVES as u32 * MOVE_HEADER_SIZE;
const LATER_HEADER_TABLES: u32 = 6;
const SLOT_RECORDS: u32 = LATER_HEADERS + LATER_HEADER_TABLES * PLAYER_MOVES as u32 * 4;

/// A routine record that moves the pose's origin (the translation's 12).
pub const ROUTINE_POSE_ORIGIN: u8 = 12;

/// A special slot's flag: it lands by its own hit function (melee).
pub const SPECIAL_MELEE: u8 = 1;
/// A special slot's flag: guarded crouching even in the air.
pub const SPECIAL_LOW_IN_AIR: u8 = 2;
/// The command tracker offsets a special's command byte may name.
pub const TRACKERS: [u32; 3] = [0x16, 0x19, 0x1c];
/// The ground line: the bottom of every standing and crouching pose (a
/// standing large pose's header y is `0x88`, 96 pixels above it).
pub const GROUND: i32 = 0xe8;

/// A routine record that spawns a projectile (see the module docs).
pub const ROUTINE_PROJECTILE: u8 = 1;
/// A routine record for the jump's apex (see the module docs).
pub const ROUTINE_JUMP_APEX: u8 = 2;
/// A bank effect's hit on its target (`kind, flags, 0, 0, hit entry.l,
/// chip entry.l, impact template.l`): the Hadoken's hit (`0x433ba`) with
/// its damage and impact as parameters, named as an effect's +0x14 handler.
pub const ROUTINE_EFFECT_HIT: u8 = 3;
/// A bank effect meeting its target's attack box (`kind, 0, 0, 0, impact
/// template.l`, its +0x18 handler): the Hadoken's rule (`0x43490`), but it
/// breaks up into its own impact and leaves its thrower's hold alone.
pub const ROUTINE_EFFECT_VS_ATTACK: u8 = 4;
/// A bank effect meeting another projectile (`kind, 0, 0, 0, impact
/// template.l`, its +0x1c handler): as `0x43476`, both end, this one
/// breaking up into its own impact.
pub const ROUTINE_EFFECT_VS_PROJECTILE: u8 = 5;
/// A routine record that spawns a projectile chosen by the button's
/// strength (see the module docs).
pub const ROUTINE_PROJECTILE_BY_STRENGTH: u8 = 6;
/// A routine record that moves the fighter in front of the opponent (see
/// the module docs).
pub const ROUTINE_TELEPORT: u8 = 7;
/// A bank copy of a ROM projectile's hit handler that scores (see the
/// module docs).
pub const ROUTINE_EFFECT_ROM_HIT: u8 = 8;
/// A routine record in a fighter's being thrown, just before he lands
/// on the mat: the slam ([`super::OwnCall::ThrowSlam`]).
pub const ROUTINE_THROW_SLAM: u8 = 9;
/// A routine record in a fighter's being thrown, after he has lain on
/// the mat: his getting up ([`super::OwnCall::ThrowGetUp`]).
pub const ROUTINE_THROW_GET_UP: u8 = 10;
/// A routine record in a fighter's being thrown, just after he is
/// seized: the arc ([`super::OwnCall::ThrowArc`]).
pub const ROUTINE_THROW_ARC: u8 = 11;
/// What a special slot is (see the module docs): the command that fires it,
/// whether it is melee, whether it is guarded crouching in the air, and the
/// damage entry it scores with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecialSlot {
    /// The command's kind: a tracker's player structure offset (`0x16`,
    /// `0x19`, `0x1c`), or a charge, which no 1987 table has.
    pub tracker: u32,
    /// A kick fires it, not a punch.
    pub kick: bool,
    pub melee: bool,
    pub low_in_air: bool,
    /// The score entry, 0 for none.
    pub score: u32,
}

impl SpecialSlot {
    /// Ryu's and Ken's slot `slot`, as 1987 has it: the Shoryuken (the
    /// Shoryuken's tracker and a punch, melee, guarded crouching in the
    /// air), the Hadoken (the Hadoken's tracker and a punch, a projectile)
    /// and the Tatsumaki (its tracker and a kick, chipping a guard, guarded
    /// crouching in the air). Their hits score by their own hit functions.
    pub const fn ryu(slot: u8) -> SpecialSlot {
        match slot {
            0x19 => SpecialSlot { tracker: 0x19, kick: false, melee: true, low_in_air: true, score: 0 },
            0x1a => SpecialSlot { tracker: 0x1c, kick: false, melee: false, low_in_air: false, score: 0 },
            _ => SpecialSlot { tracker: 0x16, kick: true, melee: false, low_in_air: true, score: 0 },
        }
    }

    /// The record's bytes.
    pub fn bytes(&self) -> [u8; SPECIAL_SLOT_SIZE as usize] {
        let mut b = [0u8; SPECIAL_SLOT_SIZE as usize];
        b[0] = self.tracker as u8 | if self.kick { 0x80 } else { 0 };
        b[1] = if self.melee { SPECIAL_MELEE } else { 0 } | if self.low_in_air { SPECIAL_LOW_IN_AIR } else { 0 };
        b[4..8].copy_from_slice(&self.score.to_be_bytes());
        b
    }
}

/// Where `fighter`'s slot starts: his move table.
pub fn table_address(fighter: TournamentFighter) -> u32 {
    let index = TournamentFighter::ALL.iter().position(|&f| f == fighter).unwrap_or(0) as u32;
    DATA_BANK_BASE + index * FIGHTER_SPAN
}

// ---- reading the ROM ---------------------------------------------------------

fn rom_b(rom: &[u8], a: u32) -> u8 {
    rom.get(a as usize).copied().unwrap_or(0xff)
}

fn rom_w(rom: &[u8], a: u32) -> u16 {
    u16::from_be_bytes([rom_b(rom, a), rom_b(rom, a + 1)])
}

fn rom_l(rom: &[u8], a: u32) -> u32 {
    (rom_w(rom, a) as u32) << 16 | rom_w(rom, a + 2) as u32
}

/// A 1987 frame record (`0x20` bytes) as the ROM holds it.
fn rom_record(rom: &[u8], a: u32) -> [u8; 0x20] {
    std::array::from_fn(|i| rom_b(rom, a + i as u32))
}

// ---- writing the bank ----------------------------------------------------------

/// One fighter's slot as it is written: bytes from `base`.
#[derive(Clone, Debug)]
pub(crate) struct Region {
    base: u32,
    bytes: Vec<u8>,
}

impl Region {
    fn new(base: u32) -> Self {
        Region { base, bytes: Vec::new() }
    }

    /// The address the next byte goes to.
    fn here(&self) -> u32 {
        self.base + self.bytes.len() as u32
    }

    fn put(&mut self, bytes: &[u8]) -> u32 {
        let at = self.here();
        self.bytes.extend_from_slice(bytes);
        at
    }

    fn put_l(&mut self, v: u32) -> u32 {
        self.put(&v.to_be_bytes())
    }

    fn patch(&mut self, at: u32, bytes: &[u8]) {
        let i = (at - self.base) as usize;
        self.bytes[i..i + bytes.len()].copy_from_slice(bytes);
    }

    /// A stream's `0xff` entry calling `routine` with `arg`.
    fn call(&mut self, routine: u32, arg: u8) -> u32 {
        let at = self.put(&[0xff, arg]);
        self.put_l(routine);
        at
    }

    /// A stream's end (`0xfd`).
    fn end(&mut self) -> u32 {
        self.put(&[0xfd])
    }
}

/// A pose's tile grid and anchor, as the frame records place it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoseGeom {
    pub code: u16,
    /// The palette, with `0x400` for 32-pixel entries.
    pub attr: u16,
    pub rows: u8,
    pub cols: u8,
    /// The grid's top-left from the fighter's centre and the ground line,
    /// facing right.
    pub anchor: [i16; 2],
}

impl PoseGeom {
    fn cell(&self) -> i32 {
        if self.attr & 0x400 != 0 {
            32
        } else {
            16
        }
    }

    pub fn width(&self) -> i32 {
        (self.cols as i32 + 1) * self.cell()
    }

    pub fn height(&self) -> i32 {
        (self.rows as i32 + 1) * self.cell()
    }

    /// Half the grid's width and height (`0x43be8` / `0x43bda`).
    pub fn half(&self) -> (i32, i32) {
        (self.width() / 2, self.height() / 2)
    }

    /// The record's x-offset: the grid's left edge from the fighter's centre
    /// is the anchor's x, and the engine draws it at the centre less half
    /// the grid plus the x-offset.
    pub fn x_offset(&self) -> i8 {
        (self.anchor[0] as i32 + self.half().0) as i8
    }

    /// The grid's top on screen when the fighter stands on the ground.
    pub fn top_on_ground(&self) -> i32 {
        GROUND + self.anchor[1] as i32
    }
}

/// Boxes as rectangles in a pose's own pixels (x right, y down from the
/// grid's top-left, facing right; each `[x0, y0, x1, y1)`), turned into the
/// 1987 bytes about the grid's centre by [`PixelBoxes::bytes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelBoxes {
    /// The body the fighters push each other apart by (`+0x16..+0x19`): its
    /// extents above, below, in front of and behind the grid's centre, so
    /// it must reach the centre.
    pub push: [i32; 4],
    /// The head (`+0x1a..+0x1d`): a hit that reaches it is the deeper hit.
    pub head: [i32; 4],
    /// The body that can be hit (`+0x1e..+0x21`).
    pub body: [i32; 4],
    /// The attack (`+0x22..+0x25`), on its active frames.
    pub attack: Option<[i32; 4]>,
}

impl PixelBoxes {
    /// The record's sixteen box bytes for `pose`'s grid.
    pub fn bytes(&self, pose: &PoseGeom) -> [u8; 16] {
        let (hx, hy) = pose.half();
        // [y offset up from the centre, half height, x offset, half width].
        let centred = |[x0, y0, x1, y1]: [i32; 4]| -> [u8; 4] {
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            [(hy - cy) as u8, ((y1 - y0) / 2) as u8, (cx - hx) as u8, ((x1 - x0) / 2) as u8]
        };
        let [x0, y0, x1, y1] = self.push;
        // [above the centre, below it, in front, behind].
        let push = [(hy - y0) as u8, (y1 - hy) as u8, (x1 - hx) as u8, (hx - x0) as u8];
        let head = centred(self.head);
        let body = centred(self.body);
        let attack = self.attack.map(centred).unwrap_or([0; 4]);
        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&push);
        out[4..8].copy_from_slice(&head);
        out[8..12].copy_from_slice(&body);
        out[12..16].copy_from_slice(&attack);
        out
    }
}

/// One frame record to write.
#[derive(Clone, Copy, Debug)]
struct Rec {
    hold: u8,
    dur: u8,
    pose: PoseGeom,
    dy: i8,
    dx: i8,
    boxes: [u8; 16],
    flags: u8,
    x_offset: i8,
    hit: u32,
}

impl Rec {
    fn bytes(&self) -> [u8; 0x20] {
        let mut r = [0u8; 0x20];
        r[0] = self.hold;
        r[1] = self.dur;
        r[2..4].copy_from_slice(&self.pose.code.to_be_bytes());
        r[4..6].copy_from_slice(&self.pose.attr.to_be_bytes());
        r[6] = self.dy as u8;
        r[7] = self.dx as u8;
        r[8] = self.pose.rows;
        r[9] = self.pose.cols;
        r[0xa..0x1a].copy_from_slice(&self.boxes);
        r[0x1a] = self.flags;
        r[0x1b] = self.x_offset as u8;
        r[0x1c..0x20].copy_from_slice(&self.hit.to_be_bytes());
        r
    }
}

/// A move header (`0x30` bytes) from its first frame: the frame record's
/// fields where the header keeps them, the grid's top on screen (`+4`, the
/// header places the grid absolutely), its x (`+6`: the x-offset and the
/// frame's step, as a stream's load would place it), the first-frame flag,
/// the state and the move id, its three sounds and its stream.
fn header(rec: &[u8; 0x20], top: i32, state: u8, id: u8, sounds: [u8; 3], stream: u32) -> [u8; 0x30] {
    let mut h = [0u8; 0x30];
    h[0..2].copy_from_slice(&rec[2..4]);
    h[2..4].copy_from_slice(&rec[4..6]);
    h[4..6].copy_from_slice(&(top as u16).to_be_bytes());
    let x = rec[0x1b] as i8 as i16 + rec[7] as i8 as i16;
    h[6..8].copy_from_slice(&x.to_be_bytes());
    h[8] = 1;
    h[9] = state;
    h[0xa] = id;
    h[0xb] = rec[0];
    h[0xc] = rec[8];
    h[0xd] = rec[9];
    h[0xe] = rec[1];
    h[0xf] = rec[0x1a];
    h[0x10..0x13].copy_from_slice(&sounds);
    h[0x14] = rec[6];
    h[0x15] = rec[7];
    h[0x16..0x26].copy_from_slice(&rec[0xa..0x1a]);
    h[0x26] = rec[0x1b];
    h[0x28..0x2c].copy_from_slice(&rec[0x1c..0x20]);
    h[0x2c..0x30].copy_from_slice(&stream.to_be_bytes());
    h
}

/// Writes a stream while keeping track of where the grid's top is, so each
/// pose lands where its anchor says (the engine keeps the grid's centre
/// between frames: a new grid's top is the old centre less half the new
/// height, plus the step).
struct Stream<'r> {
    region: &'r mut Region,
    /// The grid's top on screen, and the current pose.
    top: i32,
    pose: PoseGeom,
}

fn pose_origin_record(region: &mut Region, dy: i32, sound: u8) -> u32 {
    let dy = i16::try_from(dy).expect("a pose-origin conversion fits a word");
    let [hi, lo] = dy.to_be_bytes();
    region.put(&[ROUTINE_POSE_ORIGIN, sound, hi, lo])
}

impl<'r> Stream<'r> {
    fn new(region: &'r mut Region, pose: PoseGeom, top: i32) -> Self {
        Stream { region, top, pose }
    }

    /// The step that places `pose` with its top at `top` after the current
    /// pose (before any movement).
    fn offset_to(&self, pose: &PoseGeom, top: i32) -> i32 {
        top - (self.top + self.pose.half().1 - pose.half().1)
    }

    /// `pose` held still for `frames` frames, its top at `top` (one record:
    /// the duration holds it, nothing repeats).
    fn hold(&mut self, pose: PoseGeom, top: i32, frames: u8, boxes: [u8; 16], flags: u8, hit: u32) -> u32 {
        let dy = self.offset_to(&pose, top);
        let rec = Rec { hold: 0, dur: frames - 1, pose, dy: dy as i8, dx: 0, boxes, flags, x_offset: pose.x_offset(), hit };
        self.top = top;
        self.pose = pose;
        self.region.put(&rec.bytes())
    }

    /// `pose` moving `(dy, dx)` a frame for `frames` frames, its top at
    /// `top` before the first frame's movement. One record repeating the
    /// step (the 1987 hold count) when the engine's kept centre already
    /// places the pose there; otherwise a record whose load places it (and
    /// moves once), then one repeating the step for the rest. An attack's
    /// active frames must be one record (a hit clears the active bit until
    /// the next record loads), so [`Self::strike`] asks for no placement
    /// step. Returns the first record's address.
    #[allow(clippy::too_many_arguments)]
    fn travel(&mut self, pose: PoseGeom, top: i32, frames: u8, (dy, dx): (i32, i32), boxes: [u8; 16], flags: u8, hit: u32) -> u32 {
        let offset = self.offset_to(&pose, top);
        let rec = Rec {
            hold: frames - 1,
            dur: 0,
            pose,
            dy: dy as i8,
            dx: dx as i8,
            boxes,
            flags,
            x_offset: pose.x_offset(),
            hit,
        };
        let at = if offset == 0 {
            self.region.put(&rec.bytes())
        } else {
            let at = self.region.put(&Rec { hold: 0, dy: (offset + dy) as i8, ..rec }.bytes());
            if frames > 1 {
                self.region.put(&Rec { hold: frames - 2, ..rec }.bytes());
            }
            at
        };
        self.top = top + dy * frames as i32;
        self.pose = pose;
        at
    }

    /// An attack's active frames in the air: as [`Self::travel`], placed
    /// where the kept centre puts it (one record).
    fn strike(&mut self, pose: PoseGeom, frames: u8, step: (i32, i32), boxes: [u8; 16], flags: u8, hit: u32) -> u32 {
        let top = self.top + self.pose.half().1 - pose.half().1;
        self.travel(pose, top, frames, step, boxes, flags, hit)
    }

    fn call(&mut self, routine: u32, arg: u8) -> u32 {
        self.region.call(routine, arg)
    }

    /// Convert the kept centre for the next pose without spending a visible
    /// frame moving the preceding drawing. The named bank routine carries
    /// the same offset and optional strike sound.
    fn change_origin(&mut self, routine: u32, dy: i32) {
        self.call(routine, 0);
        self.top += dy;
    }

    fn end(&mut self) -> u32 {
        self.region.end()
    }
}

/// The routines of the 1987 program the bank's streams call.
mod routine {
    /// The posture bits at a jump's launch (`0x45a7a`).
    pub const RISING: u32 = 0x45a7a;
    /// The posture bits past a jump's apex (`0x45ab2`).
    pub const FALLING: u32 = 0x45ab2;
    /// The posture bits when a jump returns to the ground (`0x45a96`).
    pub const TOUCHDOWN: u32 = 0x45a96;
    /// The landing sound (header `+0x12`).
    pub const LANDING: u32 = 0x454ee;
    /// The sound in the entry's second byte.
    pub const SOUND: u32 = 0x455de;
    /// The CPU's follow-up: the end of every boss stream in the ROM.
    pub const CPU_FOLLOW_UP: u32 = 0x45630;
}

/// The 1987 hit functions the bank's new moves use: Ryu's (his P1 copies),
/// which take the damage by the button's strength.
mod hit {
    pub const CROUCHING_PUNCH: u32 = 0x45d26;
    pub const CROUCHING_KICK: u32 = 0x46250;
    pub const JUMP_PUNCH: u32 = 0x45e10;
    pub const JUMP_KICK: u32 = 0x4638e;
    pub const LIGHT_PUNCH: u32 = 0x45af0;
    pub const LIGHT_KICK: u32 = 0x4602a;
    pub const SWEEP: u32 = 0x46300;
}

/// How [`copy_rom_stream`] changes the stream it copies.
#[derive(Clone, Copy, Default)]
struct CopyHow<'a> {
    /// A call entry (`(before, routine)`) inserted just before the ROM entry
    /// at `before`: the jump's apex.
    apex: Option<(u32, u32)>,
    /// The ROM entry the copy ends before (a bank stream's end there).
    stop: Option<u32>,
    /// ROM routines whose calls call a bank routine record instead.
    replace: &'a [(u32, u32)],
}

/// Copy a ROM stream from `start` into the region until its end, changed as
/// `how` says; the CPU follow-up and the end become the bank stream's end.
/// When copying a jump (`how.apex` is set) whose ROM stream omits the
/// landing call (`0x454ee`), insert it after the landing crouch that follows
/// `0x45ab2` so anytime jump attacks know where the jump touches down.
/// Returns the copy's address.
fn copy_rom_stream(region: &mut Region, rom: &[u8], start: u32, how: CopyHow) -> u32 {
    let at = region.here();
    let has_landing = {
        let mut scan = start;
        let mut found = false;
        for _ in 0..64 {
            match rom_b(rom, scan) {
                0xff => {
                    let r = rom_l(rom, scan + 2);
                    if r == routine::LANDING {
                        found = true;
                        break;
                    }
                    if r == routine::CPU_FOLLOW_UP {
                        break;
                    }
                    scan += 6;
                }
                0xfd => break,
                0xfe => scan = rom_l(rom, scan + 2),
                _ => scan += 0x20,
            }
        }
        found
    };
    let mut need_landing_after_next_frame = false;
    let mut a = start;
    for _ in 0..64 {
        if how.stop == Some(a) {
            region.end();
            return at;
        }
        if let Some((before, routine)) = how.apex {
            if a == before {
                region.call(routine, 0xff);
            }
        }
        match rom_b(rom, a) {
            0xff => {
                let r = rom_l(rom, a + 2);
                if r == routine::CPU_FOLLOW_UP {
                    region.end();
                    return at;
                }
                let r = how.replace.iter().find(|(rom_routine, _)| *rom_routine == r).map_or(r, |&(_, bank)| bank);
                region.call(r, rom_b(rom, a + 1));
                if how.apex.is_some() && !has_landing && r == routine::FALLING {
                    need_landing_after_next_frame = true;
                }
                a += 6;
            }
            0xfd => {
                region.end();
                return at;
            }
            0xfe => a = rom_l(rom, a + 2),
            _ => {
                region.put(&rom_record(rom, a));
                if need_landing_after_next_frame {
                    region.call(routine::LANDING, 0);
                    need_landing_after_next_frame = false;
                }
                a += 0x20;
            }
        }
    }
    region.end();
    at
}

// ---- what every fighter's table is built from ---------------------------------

/// A ROM frame's pose, with the anchor its x-offset gives (its height on the
/// ground taken from the grid: a standing pose's bottom on the ground line).
fn rom_pose(rom: &[u8], frame: u32) -> PoseGeom {
    let r = rom_record(rom, frame);
    let mut p = PoseGeom {
        code: u16::from_be_bytes([r[2], r[3]]),
        attr: u16::from_be_bytes([r[4], r[5]]),
        rows: r[8],
        cols: r[9],
        anchor: [0, 0],
    };
    let (hx, _) = p.half();
    p.anchor = [(r[0x1b] as i8 as i32 - hx) as i16, -(p.height() as i16)];
    p
}

/// A ROM frame's sixteen box bytes.
fn rom_boxes(rom: &[u8], frame: u32) -> [u8; 16] {
    let r = rom_record(rom, frame);
    std::array::from_fn(|i| r[0xa + i])
}

/// `boxes`, written about `from`'s grid centre, rewritten about `to`'s, so
/// every box stays where it was about the fighter. For a new drawing laid on
/// a ROM pose whose boxes it keeps: the grid centres differ when the grids
/// differ in size or place. An empty box (all four bytes zero) stays empty.
fn rebase_boxes(boxes: [u8; 16], from: &PoseGeom, to: &PoseGeom) -> [u8; 16] {
    // Each grid centre about the fighter's centre on the ground line.
    let centre = |p: &PoseGeom| (p.anchor[0] as i32 + p.half().0, p.anchor[1] as i32 + p.half().1);
    let ((fx, fy), (tx, ty)) = (centre(from), centre(to));
    // How far the centre moved, up and forward.
    let (up, fwd) = (fy - ty, tx - fx);
    let b = |i: usize| boxes[i] as i8 as i32;
    let mut out = boxes;
    // Push: above, below, in front, behind the centre.
    out[0] = (b(0) - up) as u8;
    out[1] = (b(1) + up) as u8;
    out[2] = (b(2) - fwd) as u8;
    out[3] = (b(3) + fwd) as u8;
    // Head, body, attack: offset up, half height, offset forward, half width.
    for at in [4usize, 8, 12] {
        if boxes[at..at + 4] == [0; 4] {
            continue;
        }
        out[at] = (b(at) - up) as u8;
        out[at + 2] = (b(at + 2) - fwd) as u8;
    }
    out
}

/// A ROM move header's pose and boxes: the header places its grid
/// absolutely (`+4` its top, `+0x26` its x-offset).
fn header_pose(rom: &[u8], h: u32) -> (PoseGeom, [u8; 16]) {
    let mut p = PoseGeom {
        code: rom_w(rom, h),
        attr: rom_w(rom, h + 2),
        rows: rom_b(rom, h + 0xc),
        cols: rom_b(rom, h + 0xd),
        anchor: [0, 0],
    };
    let (hx, _) = p.half();
    p.anchor = [(rom_b(rom, h + 0x26) as i8 as i32 - hx) as i16, (rom_w(rom, h + 4) as i32 - GROUND) as i16];
    (p, std::array::from_fn(|i| rom_b(rom, h + 0x16 + i as u32)))
}

/// A pose of his own drawing, by name: its grid's first tile, its
/// cells' size (32 pixels if large, else 16), its rows and columns, and
/// its anchor, the grid's top-left from the fighter's centre and the
/// ground line, facing right (ADR-0050).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pose {
    pub code: u16,
    pub large: bool,
    pub rows: u8,
    pub cols: u8,
    pub anchor: [i16; 2],
}

/// A fighter's poses, by name.
pub type Poses = std::collections::BTreeMap<String, Pose>;

/// A pose's geometry, in `palette`.
fn catalogue_pose(poses: &Poses, name: &str, palette: u16) -> Result<PoseGeom, String> {
    let p = poses.get(name).ok_or_else(|| format!("his poses have no {name}"))?;
    Ok(PoseGeom {
        code: p.code,
        attr: palette | if p.large { 0x400 } else { 0 },
        rows: p.rows,
        cols: p.cols,
        anchor: p.anchor,
    })
}

/// The box set named `name` in a fighter's list.
fn boxes_named(list: &[(&str, PixelBoxes)], name: &str) -> PixelBoxes {
    list.iter().find(|(n, _)| *n == name).map(|(_, b)| *b).expect("a box set for every new pose")
}

/// A record holding `pose` still for `frames` frames (the duration holds
/// it), placed where the engine's kept centre puts it.
fn still(pose: PoseGeom, frames: u8, boxes: [u8; 16]) -> Rec {
    Rec { hold: 0, dur: frames - 1, pose, dy: 0, dx: 0, boxes, flags: 0, x_offset: pose.x_offset(), hit: 0 }
}

const fn bank_header_offset(id: u8) -> u32 {
    MOVE_HEADERS + id as u32 * MOVE_HEADER_SIZE
}

/// Write a move header and bind its slot in the table.
fn put_header(region: &mut Region, base: u32, id: u8, h: &[u8]) {
    assert!(id < PLAYER_MOVES);
    let address = base + bank_header_offset(id);
    region.patch(base + u32::from(id) * 4, &address.to_be_bytes());
    region.patch(address, h);
}


fn keep_rom_header(region: &mut Region, rom: &[u8], rom_table: u32, base: u32, id: u8) {
    let h: Vec<u8> = (0..0x30).map(|i| rom_b(rom, rom_table + id as u32 * 0x30 + i)).collect();
    put_header(region, base, id, &h);
}

/// What a fighter's jump attacks are made from.
struct Air<'a> {
    rom: &'a [u8],
    /// The top of his jump (his catalogue's `jump_top`): every air pose's
    /// anchor is placed from it.
    jump_top: PoseGeom,
    top_boxes: [u8; 16],
    fall: PoseGeom,
    fall_boxes: [u8; 16],
    landing: PoseGeom,
    landing_boxes: [u8; 16],
    stance: PoseGeom,
    stance_boxes: [u8; 16],
}

impl Air<'_> {
    /// One jump attack from the top of a jump (`apex`, the top of his jump
    /// pose there): the top of the jump, the strike and back to the top
    /// (catalogue: 6, 14, 8 frames), moving `step_dx` a frame and down
    /// `plan` a frame in each part, then [`Self::land`]. A same-tick origin
    /// conversion puts the strike where its anchor says without displacing
    /// the preceding visible pose or splitting the active record.
    #[allow(clippy::too_many_arguments)]
    fn attack(&self, region: &mut Region, apex: i32, strike: PoseGeom, strike_boxes: [u8; 16], hit_fn: u32, step_dx: i32, plan: [i32; 3], sound: u8) -> Result<u32, String> {
        let top_boxes = self.top_boxes;
        let rise = (strike.anchor[1] - self.jump_top.anchor[1]) as i32;
        let nudge = rise - self.jump_top.half().1 + strike.half().1;
        let origin = pose_origin_record(region, nudge, sound);
        let mut s = Stream::new(region, self.jump_top, apex);
        let at = s.travel(self.jump_top, apex, 5, (plan[0], step_dx), top_boxes, 0x20, 0);
        let top = s.top;
        s.travel(self.jump_top, top, 1, (plan[0], step_dx), top_boxes, 0, 0);
        s.change_origin(origin, nudge);
        s.strike(strike, 14, (plan[1], step_dx), strike_boxes, 0x80, hit_fn);
        let top = s.top - rise;
        s.travel(self.jump_top, top, 8, (plan[2], step_dx), top_boxes, 0, 0);
        self.land(&mut s, step_dx, 4)?;
        Ok(at)
    }

    /// A ROM strike from the top of a jump, its ROM pose, boxes, flags and
    /// hit as they are: `lead` frames of the top of the jump (moving
    /// `step.1` a frame), then `prep` (a ROM frame held for its frames,
    /// moving its step) if any, the strike's sound, the ROM frame `strike`
    /// held for `frames` frames moving `step`, each placed on the kept
    /// centre as the ROM places them, then [`Self::land`] at `fall_dy` a
    /// frame.
    #[allow(clippy::too_many_arguments)]
    fn rom_strike(
        &self,
        region: &mut Region,
        apex: i32,
        lead: u8,
        prep: Option<(u32, u8, (i32, i32))>,
        sound: u8,
        strike: u32,
        frames: u8,
        step: (i32, i32),
        fall_dy: i32,
    ) -> Result<u32, String> {
        let mut s = Stream::new(region, self.jump_top, apex);
        let mut at = None;
        if lead > 0 {
            at = Some(s.travel(self.jump_top, apex, lead, (0, step.1), self.top_boxes, 0x20, 0));
        }
        if let Some((frame, n, prep_step)) = prep {
            let r = rom_record(self.rom, frame);
            let a = s.strike(rom_pose(self.rom, frame), n, prep_step, rom_boxes(self.rom, frame), r[0x1a], rom_l(self.rom, frame + 0x1c));
            at.get_or_insert(a);
        }
        let a = s.call(routine::SOUND, sound);
        at.get_or_insert(a);
        let r = rom_record(self.rom, strike);
        s.strike(rom_pose(self.rom, strike), frames, step, rom_boxes(self.rom, strike), r[0x1a], rom_l(self.rom, strike + 0x1c));
        self.land(&mut s, step.1, fall_dy)?;
        Ok(at.expect("a first entry"))
    }


    /// An air command normal: one frame of the top of the jump at `apex`,
    /// `chamber` for `lead` frames moving `step` a frame, then `strike`
    /// (with `sound`) falling `fall` a frame: active all the way down until
    /// his kept centre is his falling pose's at the ground (`active` `None`,
    /// a dive), or for `active` frames and then `chamber` again, falling the
    /// rest of the way unarmed. Then [`Self::land_for`] from there, the
    /// half-crouch held `landing` frames. Each pose is placed by its anchor,
    /// as [`Self::attack`] places its strike.
    #[allow(clippy::too_many_arguments)]
    fn dive(
        &self,
        region: &mut Region,
        apex: i32,
        (chamber, chamber_boxes): (PoseGeom, [u8; 16]),
        lead: u8,
        step: (i32, i32),
        (strike, strike_boxes): (PoseGeom, [u8; 16]),
        hit_fn: u32,
        fall: (i32, i32),
        sound: u8,
        active: Option<u8>,
        landing: u8,
    ) -> Result<u32, String> {
        let into_chamber = (chamber.anchor[1] - self.jump_top.anchor[1]) as i32 - self.jump_top.half().1 + chamber.half().1;
        let into_strike = (strike.anchor[1] - chamber.anchor[1]) as i32 - chamber.half().1 + strike.half().1;
        let back_to_chamber = (chamber.anchor[1] - strike.anchor[1]) as i32 - strike.half().1 + chamber.half().1;
        let to_chamber = pose_origin_record(region, into_chamber, 0);
        let to_strike = pose_origin_record(region, into_strike, sound);
        let to_recover = pose_origin_record(region, back_to_chamber, 0);
        let mut s = Stream::new(region, self.jump_top, apex);
        let at = s.travel(self.jump_top, apex, 1, (0, step.1), self.top_boxes, 0x20, 0);
        s.change_origin(to_chamber, into_chamber);
        s.strike(chamber, lead, step, chamber_boxes, 0, 0);
        s.change_origin(to_strike, into_strike);
        // Active until his centre is where his falling pose's would be at
        // the ground; the landing takes the rest.
        let ground_centre = GROUND - self.fall.height() + self.fall.half().1;
        let left = |s: &Stream| ((ground_centre - (s.top + s.pose.half().1)) / fall.0).clamp(1, 255) as u8;
        match active {
            None => {
                let frames = left(&s);
                s.strike(strike, frames, fall, strike_boxes, 0x80, hit_fn);
            }
            Some(frames) => {
                s.strike(strike, frames, fall, strike_boxes, 0x80, hit_fn);
                s.change_origin(to_recover, back_to_chamber);
                let rest = left(&s);
                s.strike(chamber, rest, fall, chamber_boxes, 0, 0);
            }
        }
        self.land_for(&mut s, fall.1, fall.0, landing)?;
        Ok(at)
    }

    /// Fall at `fall_dy` a frame in his falling pose (placed on the kept
    /// centre as the ROM does) until it stands at the ground line's height,
    /// then the 1987 landing: the half-crouch, the landing call and sound,
    /// the stance, the end.
    fn land(&self, s: &mut Stream, step_dx: i32, fall_dy: i32) -> Result<(), String> {
        self.land_for(s, step_dx, fall_dy, 3)
    }

    /// [`Self::land`] with the landing's half-crouch held `landing` frames
    /// after its first (the 1987 landing holds it 3).
    fn land_for(&self, s: &mut Stream, step_dx: i32, fall_dy: i32, landing: u8) -> Result<(), String> {
        let fall_boxes = self.fall_boxes;
        let ground_top = GROUND - self.fall.height();
        let top = s.top + s.pose.half().1 - self.fall.half().1;
        let left = ground_top - top;
        if left < 0 {
            return Err(format!("a jump attack ends {} pixels below the ground", -left));
        }
        let (n, rem) = (left / fall_dy, left % fall_dy);
        if n > 0 {
            s.travel(self.fall, top, n as u8, (fall_dy, step_dx), fall_boxes, 0, 0);
        }
        if rem > 0 || n == 0 {
            let top = if n > 0 { s.top } else { top };
            s.travel(self.fall, top, 1, (rem, step_dx), fall_boxes, 0, 0);
        }
        s.call(routine::FALLING, 0);
        let landing_boxes = self.landing_boxes;
        s.hold(self.landing, self.landing.top_on_ground(), 1, landing_boxes, 0, 0);
        s.call(routine::LANDING, 0);
        s.hold(self.landing, self.landing.top_on_ground(), landing, landing_boxes, 0, 0);
        s.hold(self.stance, self.stance.top_on_ground(), 1, self.stance_boxes, 0, 0);
        s.end();
        Ok(())
    }
}

/// The top of the jump pose at the ROM stream's entry `apex`, from the
/// header's grid at `header_top`, and that pose's half height: each
/// record's load keeps the centre and steps, each repeat steps again.
fn apex_top(rom: &[u8], stream: u32, apex: u32, header_top: i32, header_pose: PoseGeom) -> (i32, i32) {
    let (mut top, mut hy) = (header_top, header_pose.half().1);
    let mut a = stream;
    while a != apex {
        match rom_b(rom, a) {
            0xff => a += 6,
            0xfe => a = rom_l(rom, a + 2),
            0xfd => break,
            _ => {
                let p = rom_pose(rom, a);
                let dy = rom_b(rom, a + 6) as i8 as i32;
                let repeats = rom_b(rom, a) as i32;
                top = top + hy - p.half().1 + dy * (1 + repeats);
                hy = p.half().1;
                a += 0x20;
            }
        }
    }
    (top, hy)
}

/// For each of a ROM table's jumps (`(move, stream, apex entry)`), where
/// the top of `jump_top` is at the jump's apex: on the centre the jump pose
/// there has, which the engine keeps when an attack's first frame loads.
fn jump_top_at_apexes(rom: &[u8], rom_table: u32, jumps: &[(u8, u32, u32)], jump_top: PoseGeom) -> Vec<i32> {
    jumps
        .iter()
        .map(|&(id, stream, apex)| {
            let h = rom_table + id as u32 * 0x30;
            let p = PoseGeom {
                code: rom_w(rom, h),
                attr: rom_w(rom, h + 2),
                rows: rom_b(rom, h + 0xc),
                cols: rom_b(rom, h + 0xd),
                anchor: [0, 0],
            };
            let (top, half) = apex_top(rom, stream, apex, rom_w(rom, h + 4) as i32, p);
            top + half - jump_top.half().1
        })
        .collect()
}

/// Write the apex record (punch and kick entries for the neutral, forward and
/// back jumps: a strength table and a stream table of longs each) with the
/// landing centre `landing_centre`, named at `base + APEX_POINTER`, and return
/// its address.
fn put_apex_record(
    region: &mut Region,
    base: u32,
    landing_centre: i32,
    streams: [[(u8, u32); 3]; 6],
) -> u32 {
    let mut entries = Vec::new();
    for set in streams {
        let strtab = region.put(&[0x10, set[0].0, 0xd0, set[1].0, 0xf0, set[2].0, 0xff, set[2].0]);
        let at = region.put_l(set[0].1);
        region.put_l(set[1].1);
        region.put_l(set[2].1);
        entries.push((strtab, at));
    }
    let apex_routine = region.put(&[ROUTINE_JUMP_APEX, 0]);
    region.patch(base + APEX_POINTER, &apex_routine.to_be_bytes());
    region.put(&(landing_centre as u16).to_be_bytes());
    for (strtab, streams) in entries {
        region.put_l(strtab);
        region.put_l(streams);
    }
    apex_routine
}

/// The apex record (punch and kick entries for the neutral, forward and back
/// jumps: a strength table and a stream table of longs each) with the
/// landing centre `landing_centre`, named at `base + APEX_POINTER`; then
/// the table's jumps copied from the ROM with the apex call at their top.
/// `streams` are the jump attacks: `[neutral, forward, back]` punch then
/// kick, each `(light, medium, heavy)` move id and stream.
fn apex_and_jumps(
    region: &mut Region,
    rom: &[u8],
    rom_table: u32,
    base: u32,
    jumps: &[(u8, u32, u32); 3],
    landing_centre: i32,
    streams: [[(u8, u32); 3]; 6],
) {
    let apex_routine = put_apex_record(region, base, landing_centre, streams);
    let jump_snd: [u8; 3] = std::array::from_fn(|i| rom_b(rom, rom_table + jumps[0].0 as u32 * 0x30 + 0x10 + i as u32));
    for &(id, stream, apex) in jumps {
        let copy = copy_rom_stream(region, rom, stream, CopyHow { apex: Some((apex, apex_routine)), ..CopyHow::default() });
        keep_rom_header(region, rom, rom_table, base, id);
        let h = bank_header_offset(id) as usize;
        // CPU headers can carry the walking/standing bit and diagonal-walk
        // bit (0x82 / 0x92). Player input must hold the takeoff busy as 0x80,
        // as Ryu's jump header does; otherwise held Up restarts it each frame.
        // The stream's 0x45a7a call subsequently marks it airborne (0x81).
        region.bytes[h + 9] &= !0x12;
        if region.bytes[h + 0x10..h + 0x13] == [0, 0, 0] {
            region.bytes[h + 0x10..h + 0x13].copy_from_slice(&jump_snd);
        }
        region.patch(base + bank_header_offset(id) + 0x2c, &copy.to_be_bytes());
    }
}

/// Write special slot `slot`'s record into the table at `base`.
fn set_special(region: &mut Region, base: u32, slot: u8, special: SpecialSlot) {
    region.patch(base + SPECIALS + special_record(slot), &special.bytes());
}

/// The slot's size checked against [`FIGHTER_SPAN`].
fn fits(region: Region) -> Result<Region, String> {
    if region.bytes.len() > FIGHTER_SPAN as usize {
        return Err(format!("his data takes {} bytes, more than his slot", region.bytes.len()));
    }
    Ok(region)
}

