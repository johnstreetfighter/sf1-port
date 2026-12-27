//! The two fighters' state: what each does, the frame of its move it is in,
//! its boxes, and the cells its pose is drawn with.

use super::layout::MOVE_SIZE;
use super::player::{Button, PlayerId};
use super::values::{Action, Facing, FrameFlags, Move, State};
use crate::canonical::{canonical_enum, canonical_struct};
use crate::display::state::Sprite;
#[cfg(any(test, feature = "projection"))]
use crate::display::state::OBJECT_SIZE;
use crate::fighter::Bus;
use crate::routines::{AttackRoutine, Handler};
#[cfg(any(test, feature = "projection"))]
use crate::fighter::OBJ_BASE;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;
use std::ops::{Index, IndexMut};

/// The cells of a pose, at the most.
pub(crate) const CELLS: usize = 24;
/// The bytes of a fighter in the original's object RAM: an object for each
/// cell, the first of which has the rest of the fighter too.
#[cfg(any(test, feature = "projection"))]
const FIGHTER_SIZE: usize = CELLS * OBJECT_SIZE;

/// Which of the two places in the object RAM a fighter is in. The board draws
/// one over the other, and a frame can swap them, so a fighter is found
/// through its player ([`Bus::player_entities`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FighterSlot {
    First,
    Second,
}

canonical_enum!(FighterSlot, "FighterSlot.v1"; First => 0, Second => 1);

impl FighterSlot {
    pub const BOTH: [FighterSlot; 2] = [FighterSlot::First, FighterSlot::Second];

    /// The place's offset in the object RAM, by which the original names
    /// the fighter.
    pub fn offset(self) -> u16 {
        match self {
            FighterSlot::First => 0x400,
            FighterSlot::Second => 0xa00,
        }
    }

    pub fn of_offset(offset: u16) -> Option<Self> {
        Self::BOTH.into_iter().find(|slot| slot.offset() == offset)
    }

    #[cfg(any(test, feature = "projection"))]
    fn address(self) -> u32 {
        OBJ_BASE + u32::from(self.offset())
    }
}

impl From<FighterSlot> for u16 {
    fn from(slot: FighterSlot) -> u16 {
        slot.offset()
    }
}

/// How far a body reaches from its centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reach {
    pub(crate) up: u8,
    pub(crate) down: u8,
    pub(crate) front: u8,
    pub(crate) back: u8,
}

canonical_struct!(Reach, "Reach.v1", { up, down, front, back });

/// A box about a fighter: where its middle is from the fighter's centre,
/// and half its size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HitBox {
    pub(crate) up: i8,
    pub(crate) half_height: u8,
    /// Across, to the right.
    pub(crate) x: i8,
    pub(crate) half_width: u8,
}

canonical_struct!(HitBox, "HitBox.v1", { up, half_height, x, half_width });

impl HitBox {
    /// The box by its numbers in the order the ROM has them.
    pub(crate) const fn of([up, half_height, x, half_width]: [i8; 4]) -> Self {
        HitBox {
            up,
            half_height: half_height as u8,
            x,
            half_width: half_width as u8,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn numbers(self) -> [u8; 4] {
        [
            self.up as u8,
            self.half_height,
            self.x as u8,
            self.half_width,
        ]
    }
}

/// A fighter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fighter {
    /// The pose's cells, by rows, and after them those of older poses, off
    /// the screen. The first is where the fighter is.
    pub(crate) cells: [Sprite; CELLS],
    pub(crate) state: State,
    pub(crate) action: Action,
    pub(crate) mv: Move,
    /// The steps left that the frame repeats for.
    pub(crate) repeats: u8,
    /// The pose's rows and columns, each less one.
    pub(crate) rows: u8,
    pub(crate) columns: u8,
    /// The frames a step is held for, less one, and the count of them.
    pub(crate) hold: u8,
    pub(crate) hold_left: u8,
    pub(crate) flags: FrameFlags,
    /// The move's sounds: at its start, on a miss, on landing. 0 is none.
    pub(crate) start_sound: u8,
    pub(crate) miss_sound: u8,
    pub(crate) landing_sound: u8,
    /// How far each step goes.
    pub(crate) y_step: i8,
    pub(crate) x_step: i8,
    pub(crate) reach: Reach,
    /// Where the fighter can be hit, a box in a box, and where its attack
    /// hits. While the CPU's fighter is free the inner one's height is the
    /// count of its wait, kept deliberately.
    pub(crate) inner: HitBox,
    pub(crate) outer: HitBox,
    pub(crate) attack: HitBox,
    /// How far across the pose is drawn from its place.
    pub(crate) pose_x: i8,
    /// What the attack does where it touches.
    pub(crate) hit_function: Handler<AttackRoutine>,
    /// Where the move's stream goes on.
    pub(crate) stream: u32,
    /// The frames the move has run for.
    pub(crate) age: u8,
    /// How strong the attack is, from 1; in a jump, the punch and the kick
    /// held for its top.
    pub(crate) strength: u8,
    pub(crate) held_kick: u8,
    /// The scroll asked of the camera.
    pub(crate) scroll_request: i8,
    pub(crate) facing: Facing,
    /// Whose it is, and against whom; none before the first round is set
    /// up.
    pub(crate) player: Option<PlayerId>,
    pub(crate) opponent: Option<PlayerId>,
}

canonical_struct!(Fighter, "Fighter.v1", {
    cells, state, action, mv, repeats, rows, columns, hold, hold_left, flags,
    start_sound, miss_sound, landing_sound, y_step, x_step, reach, inner,
    outer, attack, pose_x, hit_function, stream, age, strength, held_kick,
    scroll_request, facing, player, opponent,
});

impl Fighter {
    /// The fighter in the original's bytes.
    #[cfg(any(test, feature = "projection"))]
    fn from_bytes(bytes: &[u8; FIGHTER_SIZE]) -> Self {
        let long = |at: usize| u32::from_be_bytes([0, 1, 2, 3].map(|i| bytes[at + i]));
        let mut fighter = Fighter {
            cells: std::array::from_fn(|k| Sprite::from_bytes(&bytes[k * OBJECT_SIZE..])),
            age: bytes[0x30],
            hold_left: bytes[0x33],
            strength: bytes[0x34],
            held_kick: bytes[0x35],
            scroll_request: bytes[0x36] as i8,
            facing: Facing(bytes[0x37]),
            player: PlayerId::of_structure(long(0x38)),
            opponent: PlayerId::of_structure(long(0x3c)),
            ..Fighter::default()
        };
        fighter.take_header(bytes.first_chunk().expect("a header's bytes"));
        fighter
    }

    /// The bytes the original has for it.
    #[cfg(any(test, feature = "projection"))]
    fn to_bytes(self) -> [u8; FIGHTER_SIZE] {
        let mut bytes = [0; FIGHTER_SIZE];
        let mut set = |at: usize, of: &[u8]| bytes[at..at + of.len()].copy_from_slice(of);
        let structure = |player: Option<PlayerId>| player.map_or(0, PlayerId::structure);
        for (k, cell) in self.cells.iter().enumerate() {
            set(k * OBJECT_SIZE, &cell.to_bytes());
        }
        set(8, &[self.state.0, self.action.0, self.mv.0, self.repeats]);
        set(0xc, &[self.rows, self.columns, self.hold, self.flags.0]);
        set(
            0x10,
            &[self.start_sound, self.miss_sound, self.landing_sound, 0],
        );
        set(0x14, &[self.y_step as u8, self.x_step as u8]);
        let Reach {
            up,
            down,
            front,
            back,
        } = self.reach;
        set(0x16, &[up, down, front, back]);
        set(0x1a, &self.inner.numbers());
        set(0x1e, &self.outer.numbers());
        set(0x22, &self.attack.numbers());
        set(0x26, &[self.pose_x as u8]);
        set(0x30, &[self.age, 0, 0, self.hold_left]);
        set(0x34, &[self.strength, self.held_kick]);
        set(0x36, &[self.scroll_request as u8, self.facing.0]);
        for (at, long) in [
            (0x28, self.hit_function.address()),
            (0x2c, self.stream),
            (0x38, structure(self.player)),
            (0x3c, structure(self.opponent)),
        ] {
            set(at, &long.to_be_bytes());
        }
        bytes
    }

    /// Take a move's header, which gives all but the counts, the buttons
    /// held, the facing and the players.
    pub(super) fn take_header(&mut self, header: &[u8; MOVE_SIZE as usize]) {
        let long = |at: usize| u32::from_be_bytes([0, 1, 2, 3].map(|i| header[at + i]));
        self.cells[0] = Sprite::from_bytes(header);
        self.state = State(header[8]);
        self.action = Action(header[9]);
        self.mv = Move(header[0xa]);
        [self.repeats, self.rows, self.columns, self.hold] =
            [0xb, 0xc, 0xd, 0xe].map(|i| header[i]);
        self.flags = FrameFlags(header[0xf]);
        [self.start_sound, self.miss_sound, self.landing_sound] =
            [0x10, 0x11, 0x12].map(|i| header[i]);
        [self.y_step, self.x_step] = [0x14, 0x15].map(|i| header[i] as i8);
        self.take_body(header[0x16..].first_chunk().expect("a body's bytes"));
        self.pose_x = header[0x26] as i8;
        self.hit_function = Handler::of(long(0x28));
        self.stream = long(0x2c);
    }

    /// The body's reach and the three boxes, which a frame has in the same
    /// order as a header.
    fn take_body(&mut self, body: &[u8; 16]) {
        let [up, down, front, back] = [0, 1, 2, 3].map(|i| body[i]);
        self.reach = Reach {
            up,
            down,
            front,
            back,
        };
        [self.inner, self.outer, self.attack] =
            [4, 8, 12].map(|at| HitBox::of([0, 1, 2, 3].map(|i| body[at + i] as i8)));
    }

    /// Take a frame of a stream. Its tile and where the stream goes on are
    /// left to the caller.
    pub(super) fn take_frame(&mut self, frame: &[u8; super::layout::frame::SIZE as usize]) {
        use super::layout::frame as at;
        let byte = |at: u32| frame[at as usize];
        let long = |at: u32| u32::from_be_bytes([0, 1, 2, 3].map(|i| byte(at + i)));
        self.cells[0].attribute = (long(at::ATTRIBUTE) >> 16) as u16;
        self.repeats = byte(at::REPEATS);
        self.hold = byte(at::HOLD);
        self.hold_left = byte(at::HOLD);
        self.y_step = byte(at::STEP_Y) as i8;
        self.x_step = byte(at::STEP_X) as i8;
        self.rows = byte(at::ROWS);
        self.columns = byte(at::COLUMNS);
        self.take_body(
            frame[at::BODY as usize..]
                .first_chunk()
                .expect("a body's bytes"),
        );
        self.flags = FrameFlags(byte(at::FLAGS));
        self.pose_x = byte(at::POSE_X) as i8;
        self.hit_function = Handler::of(long(at::HIT_FUNCTION));
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.action.has(Action::BUSY)
    }

    pub(crate) fn is_knocked_out(&self) -> bool {
        self.state == State::KNOCKED_OUT
    }

    pub(crate) fn faces_left(&self) -> bool {
        self.facing.has(Facing::LEFT)
    }

    /// The strength a button has in the fighter's jump, or its attack's.
    pub(super) fn held(&self, button: Button) -> u8 {
        match button {
            Button::Punch => self.strength,
            Button::Kick => self.held_kick,
        }
    }

    pub(super) fn held_mut(&mut self, button: Button) -> &mut u8 {
        match button {
            Button::Punch => &mut self.strength,
            Button::Kick => &mut self.held_kick,
        }
    }

    /// Give it no state, and its cells no place.
    ///
    /// ROM: maincpu 0x3b9bc..0x3b9f0 (pass 2)
    pub(crate) fn clear(&mut self) {
        self.state = State::NONE;
        self.cells.iter_mut().for_each(Sprite::hide);
    }

    /// Become `from`, but for the cells from `cells` on, which stay.
    fn copy_pose(&mut self, from: &Fighter, cells: usize) {
        let mut own = self.cells;
        own[..cells].copy_from_slice(&from.cells[..cells]);
        *self = Fighter {
            cells: own,
            ..*from
        };
    }
}

/// A Tatsumaki's turns: those left, and the first frame of each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Spin {
    pub(crate) turns: u8,
    pub(crate) frame: u32,
}

canonical_struct!(Spin, "Spin.v1", { turns, frame });

/// What a fighter was doing when it was hit. Nothing reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LastHit {
    pub(crate) code: u16,
    pub(crate) mv: Move,
    pub(crate) action: Action,
}

canonical_struct!(LastHit, "LastHit.v1", { code, mv, action });

/// The two fighters, and what the fight keeps of both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fighters {
    pub(crate) first: Fighter,
    pub(crate) second: Fighter,
    /// The spins of Ryu's Tatsumaki and of Ken's.
    pub(crate) spins: [Spin; 2],
    pub(crate) last_hit: LastHit,
}

canonical_struct!(Fighters, "Fighters.v1", { first, second, spins, last_hit });

#[cfg(any(test, feature = "projection"))]
const SPINS: u32 = 0xff8704;
/// A spin in the original: its turns, a byte unused, its frame.
pub(crate) const SPIN_SIZE: u32 = 6;
#[cfg(any(test, feature = "projection"))]
const LAST_HIT: u32 = 0xff8d12;

impl Fighters {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(ram: &[u8]) -> Self {
        let fighter = |slot: FighterSlot| Fighter::from_bytes(&image::bytes(ram, slot.address()));
        Fighters {
            first: fighter(FighterSlot::First),
            second: fighter(FighterSlot::Second),
            spins: [0, 1].map(|k| Spin {
                turns: image::byte(ram, SPINS + SPIN_SIZE * k),
                frame: image::long(ram, SPINS + SPIN_SIZE * k + 2),
            }),
            last_hit: LastHit {
                code: image::word(ram, LAST_HIT),
                mv: Move(image::byte(ram, LAST_HIT + 2)),
                action: Action(image::byte(ram, LAST_HIT + 3)),
            },
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, ram: &mut [u8]) {
        for slot in FighterSlot::BOTH {
            image::set(ram, slot.address(), &self[slot].to_bytes());
        }
        for (at, spin) in (SPINS..).step_by(SPIN_SIZE as usize).zip(self.spins) {
            image::set(ram, at, &[spin.turns, 0]);
            image::set(ram, at + 2, &spin.frame.to_be_bytes());
        }
        let LastHit { code, mv, action } = self.last_hit;
        image::set(ram, LAST_HIT, &code.to_be_bytes());
        image::set(ram, LAST_HIT + 2, &[mv.0, action.0]);
    }

    /// Whether these are what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        let fighters = FighterSlot::First.address()..FighterSlot::Second.address() + SIZE;
        const SIZE: u32 = FIGHTER_SIZE as u32;
        fighters.contains(&address)
            || (SPINS..SPINS + 2 * SPIN_SIZE).contains(&address)
            || (LAST_HIT..LAST_HIT + 4).contains(&address)
    }

    pub(crate) fn clear(&mut self) {
        self.first.clear();
        self.second.clear();
    }

    /// Their sprites, in the order of the objects.
    pub(crate) fn sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        let both = [&self.first, &self.second];
        both.into_iter().flat_map(|fighter| fighter.cells)
    }

    /// The cell `k` of the two, the second's after the first's.
    pub(crate) fn cell_mut(&mut self, k: usize) -> Option<&mut Sprite> {
        match k.checked_sub(CELLS) {
            None => self.first.cells.get_mut(k),
            Some(k) => self.second.cells.get_mut(k),
        }
    }
}

impl Index<FighterSlot> for Fighters {
    type Output = Fighter;

    fn index(&self, slot: FighterSlot) -> &Fighter {
        match slot {
            FighterSlot::First => &self.first,
            FighterSlot::Second => &self.second,
        }
    }
}

impl IndexMut<FighterSlot> for Fighters {
    fn index_mut(&mut self, slot: FighterSlot) -> &mut Fighter {
        match slot {
            FighterSlot::First => &mut self.first,
            FighterSlot::Second => &mut self.second,
        }
    }
}

/// Where a fighter waits while two swap. It keeps what the last swap left,
/// and a bigger pose takes some of that with it. In the original the
/// service mode has its state in the same bytes ([`crate::state`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SwapBuffer {
    fighter: Fighter,
    /// How much of it the last swap filled.
    cells: usize,
}

canonical_struct!(SwapBuffer, "SwapBuffer.v1", { fighter, cells });

#[cfg(any(test, feature = "projection"))]
const SWAP_LONGS: u32 = 0xff8710;
#[cfg(any(test, feature = "projection"))]
const SWAP_BUFFER: u32 = 0xff8712;
/// The longs of a cell. The original counts by them, less one.
#[cfg(any(test, feature = "projection"))]
const CELL_LONGS: usize = OBJECT_SIZE / 4;

impl SwapBuffer {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        SwapBuffer {
            fighter: Fighter::from_bytes(&image::bytes(work, SWAP_BUFFER)),
            cells: (usize::from(image::word(work, SWAP_LONGS)) + 1) / CELL_LONGS,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        let longs = (self.cells * CELL_LONGS).saturating_sub(1) as u16;
        image::set(work, SWAP_LONGS, &longs.to_be_bytes());
        image::set(work, SWAP_BUFFER, &self.fighter.to_bytes());
    }

    /// Whether this is what the original keeps at `address`, or the service
    /// mode's state is.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        (SWAP_LONGS..SWAP_BUFFER + FIGHTER_SIZE as u32).contains(&address)
    }

    /// Swap `mine` and `theirs`. Each takes as many cells of the other as
    /// the bigger of the two poses has. Where that is `theirs`, the last of
    /// the cells it gets back are not of `mine` but what the buffer had,
    /// with no place.
    fn swap(&mut self, mine: &mut Fighter, theirs: &mut Fighter) {
        self.fighter.cells.iter_mut().for_each(Sprite::hide);
        mine.flags = mine.flags.without(FrameFlags::SWAP);
        self.cells = mine.pose_cells();
        self.fighter.copy_pose(mine, self.cells);
        let bigger = self.cells.max(theirs.pose_cells());
        mine.copy_pose(theirs, bigger);
        theirs.copy_pose(&self.fighter, bigger);
    }
}

impl Bus<'_> {
    pub(crate) fn fighter(&self, slot: FighterSlot) -> &Fighter {
        &self.game.fighters[slot]
    }

    pub(crate) fn fighter_mut(&mut self, slot: FighterSlot) -> &mut Fighter {
        &mut self.game.fighters[slot]
    }

    /// The fighter of the player `id` and the other one, once a round is
    /// set up.
    pub(crate) fn player_entities(&self, id: PlayerId) -> (FighterSlot, FighterSlot) {
        let player = self.player(id);
        let slots = player.fighter.zip(player.other_fighter);
        slots.expect("a player with a fighter")
    }

    /// The fighter of the player `id`.
    pub(crate) fn fighter_of(&self, id: PlayerId) -> FighterSlot {
        self.player_entities(id).0
    }

    /// The player of a fighter.
    pub(crate) fn player_of(&self, slot: FighterSlot) -> PlayerId {
        self.fighter(slot).player.expect("a fighter with a player")
    }

    /// The opponent of a fighter's player.
    pub(crate) fn opponent_of(&self, slot: FighterSlot) -> PlayerId {
        let opponent = self.fighter(slot).opponent;
        opponent.expect("a fighter with an opponent")
    }

    /// The two fighters trade places in the object RAM.
    ///
    /// ROM: maincpu 0x3b852..0x3b8bc (pass 2); maincpu 0x3b8bc..0x3b900 (pass 2)
    pub(super) fn swap_places(&mut self, me: FighterSlot) {
        let buffer = &mut self.game.swap;
        let Fighters { first, second, .. } = &mut self.game.fighters;
        match me {
            FighterSlot::First => buffer.swap(first, second),
            FighterSlot::Second => buffer.swap(second, first),
        }
        // Their players take the new places.
        for slot in FighterSlot::BOTH {
            let id = self.player_of(slot);
            let player = self.player_mut(id);
            std::mem::swap(&mut player.fighter, &mut player.other_fighter);
        }
        // The swap clears the places of the last two objects before the
        // effects' too.
        for sprite in &mut self.game.effects.plain[2..] {
            sprite.hide();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fighters_go_back_to_the_bytes_they_came_from() {
        let mut ram: Vec<u8> = (0..0x8000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        for (n, slot) in FighterSlot::BOTH.into_iter().enumerate() {
            let object = slot.address();
            for k in 1..CELLS {
                let cell = object + (k * OBJECT_SIZE) as u32;
                image::set(&mut ram, cell + 8, &[0; OBJECT_SIZE - 8]);
            }
            // What no code writes.
            for spare in [0x13, 0x27, 0x31, 0x32] {
                image::set(&mut ram, object + spare, &[0]);
            }
            let player = PlayerId::ALL[n].structure();
            image::set(&mut ram, object + 0x38, &player.to_be_bytes());
            image::set(&mut ram, object + 0x3c, &[0; 4]);
        }
        for spare in [SPINS + 1, SPINS + SPIN_SIZE + 1] {
            image::set(&mut ram, spare, &[0]);
        }
        let mut back: Vec<u8> = ram.iter().map(|b| !b).collect();
        Fighters::load(&ram).project(&mut back);
        for (at, (was, is)) in ram.iter().zip(&back).enumerate() {
            let address = 0xff8000 + at as u32;
            let expected = if Fighters::owns(address) { *was } else { !was };
            assert_eq!(*is, expected, "{address:#x}");
        }
    }

    /// A fighter whose pose has this many cells, in a row. Every cell, those
    /// after the pose too, has the code `code` and more by its number.
    fn posed(cells: u8, code: u16, player: PlayerId) -> Fighter {
        let cell = |k: usize| Sprite {
            code: code + k as u16,
            attribute: code,
            y: 0x80,
            x: 0x100 + 16 * k as u16,
        };
        let mut fighter = Fighter {
            cells: std::array::from_fn(cell),
            columns: cells - 1,
            flags: FrameFlags::SWAP,
            player: Some(player),
            ..Fighter::default()
        };
        fighter.cells[usize::from(cells)..]
            .iter_mut()
            .for_each(Sprite::hide);
        fighter
    }

    /// A small pose swapped with a big one gives it cells the buffer still
    /// had of an older swap, with no place on the screen.
    #[test]
    fn a_swap_copies_as_many_cells_as_the_bigger_pose_has() {
        let (small, big) = (
            posed(2, 0x100, PlayerId::P1),
            posed(5, 0x200, PlayerId::Cpu),
        );
        let mut buffer = SwapBuffer {
            fighter: posed(24, 0x300, PlayerId::P2),
            cells: 24,
        };
        let (mut mine, mut theirs) = (small, big);
        buffer.swap(&mut mine, &mut theirs);
        assert_eq!(buffer.cells, 2, "the small pose is what it was filled with");
        assert_eq!((mine.player, theirs.player), (big.player, small.player));
        assert_eq!((mine.flags, theirs.flags), (FrameFlags::SWAP, FrameFlags::NONE));
        let codes = |f: &Fighter| f.cells.map(|cell| cell.code);
        let places = |f: &Fighter| f.cells.map(|cell| cell.x != 0);
        // Five cells of the big one's; after them the small one's own.
        assert_eq!(codes(&mine)[..5], codes(&big)[..5]);
        assert_eq!(codes(&mine)[5..], codes(&small)[5..]);
        // Two of the small one's, three of the buffer's, the big one's own.
        assert_eq!(codes(&theirs)[..2], codes(&small)[..2]);
        assert_eq!(codes(&theirs)[2..5], [0x302, 0x303, 0x304]);
        assert_eq!(codes(&theirs)[5..], codes(&big)[5..]);
        assert_eq!(places(&theirs), std::array::from_fn(|k| k < 2));
        assert_eq!(places(&mine), std::array::from_fn(|k| k < 5));
    }

    #[test]
    fn a_swap_buffer_goes_back_to_the_bytes_it_came_from() {
        let mut work = vec![0; 0x6000];
        let buffer = SwapBuffer {
            fighter: posed(7, 0x100, PlayerId::P2),
            cells: 7,
        };
        buffer.project(&mut work);
        // Seven cells of 16 longs, less one.
        assert_eq!(image::word(&work, SWAP_LONGS), 0x6f);
        let back = SwapBuffer::load(&work);
        assert_eq!(back, buffer);
        assert_eq!(SwapBuffer::load(&vec![0; 0x6000]).cells, 0);
    }
}
