//! Fighters as typed data (ADR-0041). A fighter is its
//! moves, the streams they run, the attacks at its jumps' tops, what its
//! attacks do, and the moves it goes into when it is hit: names and
//! numbers, with nothing of the original's addresses. The ROM is one loader
//! of it ([`rom`]).
//!
//! A frame is named by its fighter, the stream it is in (most streams are
//! a move's, by the move's number) and its place in the stream, counted
//! from 1 ([`FrameName`]). A stream that no header starts, as a reaction's,
//! is named for what starts it.
//!
//! The fight reads a fighter that has typed data from that data alone. Its
//! state keeps the original's bytes, as the projection and the checkpoints
//! need them, so where the state names a stream entry or a damage entry it
//! has the ROM's address of it: the loader's layout gives the typed thing at
//! that address, as `routines.rs` gives a routine's name.

pub(crate) mod rom;

pub use rom::Book;

pub use crate::fighters::values::Move;
pub use crate::read::TournamentFighter;
pub use crate::routines::{AttackRoutine, StreamRoutine};
pub use sf_video::scene::Sprite;
use std::collections::BTreeMap;

/// A fighter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FighterData {
    pub fighter: TournamentFighter,
    /// The moves' headers, by the move's number: a player's fighter's 31,
    /// a CPU fighter's 13.
    pub moves: Vec<Header>,
    pub streams: Vec<Stream>,
    /// The attacks at a jump's top: for each way to jump (up, forward,
    /// back), the punch's and then the kick's. No stream of a CPU fighter's
    /// calls a jump's top, so he has none.
    pub jump_attacks: Option<[[JumpAttack; 2]; 3]>,
    /// What its attacks and its projectiles do where they land.
    pub damage: Vec<Damage>,
    /// The moves a hit starts while the fighter has health left, and those
    /// it starts when none is left, by the number a damage entry gives.
    pub reactions: BTreeMap<u8, Reaction>,
    pub knock_outs: BTreeMap<u8, Reaction>,
}

impl FighterData {
    /// The entry at a place.
    pub fn entry(&self, place: Place) -> &Entry {
        &self.streams[usize::from(place.stream)].entries[usize::from(place.entry)]
    }

    /// The name of the frame at a place, if a frame is there.
    pub fn frame_name(&self, place: Place) -> Option<FrameName> {
        let stream = &self.streams[usize::from(place.stream)];
        let Entry::Frame(_) = stream.entries[usize::from(place.entry)] else {
            return None;
        };
        let before = stream.entries[..usize::from(place.entry)]
            .iter()
            .filter(|entry| matches!(entry, Entry::Frame(_)))
            .count();
        Some(FrameName {
            fighter: self.fighter,
            stream: stream.name,
            frame: before as u16 + 1,
        })
    }
}

/// A move's header: its first frame, and what the move is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// The pose's first cell, and where the move puts the fighter.
    pub pose: Sprite,
    pub state: u8,
    pub action: u8,
    pub mv: Move,
    pub repeats: u8,
    pub rows: u8,
    pub columns: u8,
    pub hold: u8,
    pub flags: u8,
    /// At the move's start, on a miss, on landing; 0 is none.
    pub sounds: [u8; 3],
    /// How far each step goes, down and across.
    pub step: [i8; 2],
    pub body: Body,
    pub pose_x: i8,
    /// The attack's behaviour, where its bytes name one.
    pub attack: Option<AttackRoutine>,
    /// Where its stream begins; none for a move of one frame.
    pub stream: Option<Place>,
}

/// A frame of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The steps it is repeated for, and how long each is held, less one.
    pub repeats: u8,
    pub hold: u8,
    /// The pose's tile and its attribute.
    pub code: u16,
    pub attribute: u16,
    pub step: [i8; 2],
    pub rows: u8,
    pub columns: u8,
    pub body: Body,
    pub flags: u8,
    pub pose_x: i8,
    pub attack: Option<AttackRoutine>,
}

impl Frame {
    /// The frames it is shown for, at 60 a second.
    pub fn ticks(&self) -> u32 {
        (u32::from(self.repeats) + 1) * (u32::from(self.hold) + 1)
    }
}

/// How far a body reaches from its centre (up, down, front, back), and its
/// three boxes, each as the ROM has it: up, half the height, across, half
/// the width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub reach: [u8; 4],
    pub inner: [i8; 4],
    pub outer: [i8; 4],
    pub attack: [i8; 4],
}

/// A stream: the frames of a move, and what it calls between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub name: StreamName,
    pub entries: Vec<Entry>,
}

/// What a stream is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StreamName {
    /// A move's, from its header.
    Move(Move),
    /// A jump's attack: the way to jump (0 up, 1 forward, 2 back), the
    /// button (0 punch, 1 kick), the strength from 1.
    JumpAttack {
        jump: u8,
        button: u8,
        strength: u8,
    },
    /// The move a hit starts, or a knock-out, by its number.
    Reaction(Move),
    KnockOut(Move),
    /// Where a call or a jump goes on, or an attack guarded goes back to,
    /// in no stream begun before it: by its order among those.
    GoesOn(u16),
}

/// Where an entry is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub stream: u16,
    pub entry: u16,
}

/// A frame's name: its fighter, its stream, and its place among the
/// stream's frames, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameName {
    pub fighter: TournamentFighter,
    pub stream: StreamName,
    pub frame: u16,
}

/// An entry of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Frame(Frame),
    /// A behaviour, with the byte it is given.
    Call {
        routine: StreamRoutine,
        parameter: u8,
    },
    /// The stream goes on at another place.
    GoTo(Place),
    /// The move's end.
    End,
}

/// The attack a jump's top starts with a button: by the button's
/// strength, none at `above` or less; strength 2 from the first of
/// `from`, 3 from the second. The last of `from` is above any button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JumpAttack {
    pub above: u8,
    pub from: [u8; 3],
    /// The move and its stream, by strength.
    pub moves: [Move; 3],
    pub streams: [Place; 3],
}

/// What an attack does where it lands: its points (their place in the
/// game's table of scores), the quarters of health it takes, and the move
/// the fighter it hits goes into, standing, crouching or in a jump, with
/// health left and with none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damage {
    pub points: u8,
    pub damage: u8,
    pub reactions: [u8; 3],
    pub knock_outs: [u8; 3],
}

/// A move a hit starts: its stream, the fighter's action, its sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reaction {
    pub stream: Place,
    pub action: u8,
    pub sound: u8,
}
