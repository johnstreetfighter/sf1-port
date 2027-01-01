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
//! The fight reads a fighter that has typed data from that data alone.
//! Where the state names a stream entry ([`At`]) or a player's moves
//! ([`MoveTable`]), a fighter the ROM loaded has the ROM's address of it,
//! the original's bytes, as the projection and the checkpoints need them:
//! the loader's layout gives the typed thing at that address, as
//! `routines.rs` gives a routine's name. A fighter given from outside the
//! ROM ([`Book::give`]) has his place, and the ROM has nothing of his.

mod balanced;
pub use balanced::{Balanced, CpuHit, EntryDamage, FrameChange, MoveStart, SecondStrike};
mod bank;
pub use bank::{build_player, Pose, Poses, ThrowMoves, THROWN_MOVE, THROW_MOVE};
pub(crate) use bank::own_name;
mod command_normals;
pub use command_normals::{AirNormal, CommandNormals, GroundNormal, Held, Way};
pub(crate) mod controls;
mod digest;
mod effects;
mod rom_effects;
pub(crate) use rom_effects::{of_names as load_effects, LoadedEffects};
mod file;
pub(crate) mod rom;

pub use controls::{Buttons, Cancel, Command, Controls, Direction, Fires, StrengthTable, Strengths, MOST_COMMANDS};
pub use crate::fighters::player::Button;
pub use digest::SharedBook;
pub(crate) use effects::EffectAt;
pub use effects::{Animation, EffectEntry, EffectFrame, EffectName, EffectPlace, EffectTemplate, OnAttack, OnProjectile, OnTarget};
pub use file::{FileError, FORMAT};
pub use rom::{with_command_normals_at, with_throw_at, Book};

pub use crate::fighters::values::Move;
pub use crate::read::TournamentFighter;
pub use crate::routines::{AnimationRoutine, AttackRoutine, EffectRoutine, MeetingRoutine, StreamRoutine};
pub use sf_video::scene::Sprite;
use std::collections::BTreeMap;

/// A fighter.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FighterData {
    /// His name, and which of the twelve of 1987 he is, if he is one.
    pub name: String,
    pub fighter: Option<TournamentFighter>,
    /// The moves' headers, by the move's number: a 1987 player's
    /// fighter's 31, a CPU fighter's 13; any number up to 256.
    pub moves: Vec<Header>,
    pub streams: Vec<Stream>,
    /// The attacks at a jump's top: for each way to jump (up, forward,
    /// back), the punch's and then the kick's. No stream of a CPU fighter's
    /// calls a jump's top, so he has none.
    pub jump_attacks: Option<[[JumpAttack; 2]; 3]>,
    /// How far down the screen the middle of his fighter is as he lands
    /// from a jump, where the bank built him: the height his apex record
    /// names, to which an attack begun anywhere in a jump is brought down
    /// (the fix `anytime_jump_attacks`). Ryu's and Ken's tables, as the ROM
    /// has them, land at the fix's own height; the fix does not take a
    /// fighter given without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_centre: Option<i16>,
    /// What its attacks and its projectiles do where they land.
    pub damage: Vec<Damage>,
    /// The moves a hit starts while the fighter has health left, and those
    /// it starts when none is left, by the number a damage entry gives.
    pub reactions: BTreeMap<u8, Reaction>,
    pub knock_outs: BTreeMap<u8, Reaction>,
    /// What each of his attacks' behaviours picks where it lands, and each
    /// of his projectiles' (ADR-0045): a behaviour picks a damage entry by
    /// the box it touches and the strength, and a stream to go back to when
    /// guarded. A fighter the ROM loaded has them at the ROM's addresses as
    /// well; a fighter given from outside the ROM has only these. A
    /// behaviour he has none for picks the damage his frame names.
    pub attacks: BTreeMap<AttackRoutine, Picks>,
    pub effects: BTreeMap<EffectRoutine, Picks>,
    /// His effects (ADR-0047): what his stream's calls start and what
    /// those become, by name, and the animations they run.
    pub templates: BTreeMap<EffectName, EffectTemplate>,
    pub animations: Vec<Animation>,
    /// His commands and strength tables (ADR-0048).
    pub controls: Controls,
    /// His throw, where he has one. The 1987 game has no throws, and
    /// nothing starts his but the rule that throws (ADR-0059).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub throws: Option<Throws>,
    /// His command normals, where he has them (ADR-0064). The 1987 game
    /// has none.
    #[serde(default, skip_serializing_if = "CommandNormals::is_empty")]
    pub command_normals: CommandNormals,
    /// What the balanced roster changes of him (the fix
    /// `balanced_roster`).
    #[serde(default, skip_serializing_if = "Balanced::changes_nothing")]
    pub balanced: Balanced,
}

/// A fighter's throw: the move he throws with, and the move he plays when
/// he is thrown, which ends with his getting up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Throws {
    pub throw: Header,
    pub thrown: Header,
    /// The throw's frames whose drawings already turn away from the one
    /// thrown, by their order in its stream after the first (bit 0 the
    /// second frame): they are drawn facing the other way.
    pub back_turned: u64,
}

/// What a behaviour picks, in the order the behaviour names them: its
/// damage entries, by their place in the fighter's damage, and its
/// streams.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picks {
    pub damage: Vec<u16>,
    pub streams: Vec<Place>,
}

impl FighterData {
    /// The entry at a place.
    pub fn entry(&self, place: Place) -> &Entry {
        &self.streams[usize::from(place.stream)].entries[usize::from(place.entry)]
    }

    /// Which of a move's frames shows, from 1, when his stream is at `now`,
    /// which points past the frame shown: the read model's count, as the
    /// ROM's walk makes it for a fighter the ROM loaded. The header's own
    /// frame is the first; a jump's attack counts from the frame its jump's
    /// top loaded, and a throw from his throws' headers. Calls are stepped
    /// over and goes-to followed. A move of one frame has no stream, and
    /// shows its first while `now` is none. A command normal's frames are
    /// its own: from its header on the ground, and from where its jump's
    /// top loaded it in the air.
    pub(crate) fn frame_shown(&self, slot: u8, strength: u8, now: Option<Place>) -> Option<u8> {
        // A jump's attack has no header among the moves: its frames are
        // the streams its jump's top loads. His throwing and his being
        // thrown have theirs with his throws.
        let header = match (slot, self.throws.as_ref()) {
            (THROW_MOVE, Some(throws)) => Some(&throws.throw),
            (THROWN_MOVE, Some(throws)) => Some(&throws.thrown),
            _ => self.command_normals.header(Move(slot), strength).or_else(|| self.moves.get(usize::from(slot))),
        };
        let stream = header.map(|header| header.stream);
        let Some(now) = now else {
            return (stream == Some(None)).then_some(1);
        };
        let walk = |start: Place| {
            let mut at = start;
            let mut frame: u8 = 1;
            // No move has this many frames: a walk this long is a loop.
            for _ in 0..64 {
                if at == now {
                    return Some(frame);
                }
                match self.streams.get(usize::from(at.stream))?.entries.get(usize::from(at.entry))? {
                    Entry::End => return None,
                    Entry::Call { .. } | Entry::Own(_) => at.entry += 1,
                    Entry::GoTo(to) => at = *to,
                    Entry::Frame(_) => {
                        at.entry += 1;
                        frame += 1;
                    }
                }
            }
            None
        };
        let jumps: Vec<Place> = match (self.jump_attacks, strength.checked_sub(1)) {
            (Some(attacks), Some(index)) if Move(slot).is_jump_attack() => {
                let index = usize::from(index).min(2);
                let normals = self.command_normals.air.iter().filter(|normal| normal.strength == strength);
                (0..2)
                    .flat_map(|button| (0..3).map(move |jump| attacks[jump][button].streams[index]))
                    .chain(normals.flat_map(|normal| normal.streams.iter().flatten().copied()))
                    .collect()
            }
            _ => Vec::new(),
        };
        let loaded = |start| walk(start)?.checked_sub(1).filter(|&f| f > 0);
        stream.flatten().and_then(walk).or_else(|| jumps.into_iter().find_map(loaded))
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
            fighter: self.name.clone(),
            stream: stream.name,
            frame: before as u16 + 1,
        })
    }
}

/// A move's header: its first frame, and what the move is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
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
    /// What the attack does where it lands, in the fighter's damage.
    pub damage: Option<u16>,
    /// Where its stream begins; none for a move of one frame.
    pub stream: Option<Place>,
}

/// A frame of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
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
    /// What the attack does where it lands, in the fighter's damage. The
    /// ROM's frames have the damage their attack's routine picks first:
    /// the outer box's, at the lightest strength. The fight takes a
    /// 1987 fighter's from the routine, by the box and the strength, as
    /// the original does.
    pub damage: Option<u16>,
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub reach: [u8; 4],
    pub inner: [i8; 4],
    pub outer: [i8; 4],
    pub attack: [i8; 4],
}

/// A stream: the frames of a move, and what it calls between them.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stream {
    pub name: StreamName,
    pub entries: Vec<Entry>,
}

/// What a stream is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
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
    /// His throw's, and his being thrown's, from their headers.
    Throw,
    Thrown,
    /// His command normals' (ADR-0064): one on the ground, from its
    /// header, by its order among his ground ones; one in the air, by its
    /// order among his air ones and the way to jump.
    GroundNormal(u8),
    AirNormal {
        normal: u8,
        jump: u8,
    },
}

/// Where an entry is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub stream: u16,
    pub entry: u16,
}

/// A frame's name: its fighter, its stream, and its place among the
/// stream's frames, from 1.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameName {
    pub fighter: String,
    pub stream: StreamName,
    pub frame: u16,
}

/// An entry of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Entry {
    Frame(Frame),
    /// A behaviour, with the byte it is given.
    Call {
        routine: StreamRoutine,
        parameter: u8,
    },
    /// A call of the fighter's own, which no routine of the ROM's makes
    /// (ADR-0049).
    Own(OwnCall),
    /// The stream goes on at another place.
    GoTo(Place),
    /// The move's end.
    End,
}

/// What a fighter's own stream can call that the 1987 game's routines do
/// not do: they hard-code Ryu's projectile, or Geki's choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OwnCall {
    /// Start his effect `effect` at his attack box, as the Hadoken starts,
    /// with the sound (0 for none) first.
    Spawn { effect: EffectName, sound: u8 },
    /// The same with the one of three his attack's strength picks, light
    /// to heavy.
    SpawnByStrength { effects: [EffectName; 3], sound: u8 },
    /// Move him, as he is, to `gap` pixels in front of the other fighter
    /// on his own side, and go on to the next entry.
    Teleport { gap: u16 },
    /// Move his grid `down` pixels (up where less than 0) as it is, with
    /// the sound (0 for none) first, and go on in the same frame: the
    /// next pose then keeps his centre from there.
    Shift { down: i16, sound: u8 },
    /// In his being thrown, once the window to break the throw has
    /// passed: turn the two for a throw that carries him over to the
    /// thrower's other side, the steps after carrying him there.
    ThrowArc,
    /// In his being thrown, as he lands: the slam's sound, score and
    /// damage, and a knock-out where it takes his last health.
    ThrowSlam,
    /// In his being thrown, after he has lain on the mat: stay down on a
    /// knock-out, or go on into getting up.
    ThrowGetUp,
}

/// The attack a jump's top starts with a button: by the button's
/// strength, none at `above` or less; strength 2 from the first of
/// `from`, 3 from the second. The last of `from` is above any button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JumpAttack {
    pub picks: StrengthTable,
    /// Each move's stream, by strength.
    pub streams: [Place; 3],
}

/// Where a fighter is in his streams: the ROM's address of an entry, for
/// a fighter the ROM loaded, whose state keeps the original's bytes; or a
/// place in his typed streams, for a fighter from outside the ROM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    Rom(u32),
    Place(Place),
}

impl Default for At {
    fn default() -> Self {
        At::Rom(0)
    }
}

impl At {
    /// The entry after this one, which is `size` bytes long in the ROM.
    pub(crate) fn after(self, size: u32) -> At {
        match self {
            At::Rom(address) => At::Rom(address.wrapping_add(size)),
            At::Place(place) => At::Place(Place {
                entry: place.entry.wrapping_add(1),
                ..place
            }),
        }
    }

    /// The entry before this one, which is `size` bytes long in the ROM.
    pub(crate) fn before(self, size: u32) -> At {
        match self {
            At::Rom(address) => At::Rom(address.wrapping_sub(size)),
            At::Place(place) => At::Place(Place { entry: place.entry.wrapping_sub(1), ..place }),
        }
    }

    /// The address the original's bytes have: a place has none.
    pub(crate) fn address(self) -> u32 {
        match self {
            At::Rom(address) => address,
            At::Place(_) => 0,
        }
    }
}

crate::canonical::canonical_struct!(Place, "Place.v1", { stream, entry });
crate::canonical::canonical_enum!(At, "At.v1"; Rom(address) => 0, Place(place) => 1);

/// Which fighter's moves a player runs: a table of the ROM's, by its
/// address, as the original's player keeps it; or a fighter the book was
/// given from outside the ROM, by his place among those.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveTable {
    Rom(u32),
    Given(u8),
}

impl Default for MoveTable {
    fn default() -> Self {
        MoveTable::Rom(0)
    }
}

impl MoveTable {
    /// The ROM's table, if it is one.
    pub(crate) fn rom(self) -> Option<u32> {
        match self {
            MoveTable::Rom(address) => Some(address),
            MoveTable::Given(_) => None,
        }
    }
}

crate::canonical::canonical_enum!(MoveTable, "MoveTable.v1"; Rom(address) => 0, Given(index) => 1);

/// What an attack does where it lands: its points (their place in the
/// game's table of scores), the quarters of health it takes, and the move
/// the fighter it hits goes into, standing, crouching or in a jump, with
/// health left and with none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Damage {
    pub points: u8,
    pub damage: u8,
    pub reactions: [u8; 3],
    pub knock_outs: [u8; 3],
}

/// A move a hit starts: its stream, the fighter's action, its sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reaction {
    pub stream: Place,
    pub action: u8,
    pub sound: u8,
}
