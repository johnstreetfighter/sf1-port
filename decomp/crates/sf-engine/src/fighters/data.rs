//! What the fight reads of a fighter: from its typed data where it has
//! some (ADR-0041), and from the ROM where it has none. The state keeps
//! where the fighter is in his streams ([`At`]): for a fighter the ROM
//! loaded, the ROM's address of the entry, which the loader's layout turns
//! into the typed entry; for a fighter given from outside the ROM, his
//! place. A fighter with typed data whose state names an entry his data
//! lacks is a gap: it is noted as an untranslated branch, which stops every
//! run of the engine there, and the ROM is read.

use super::layout::{CALL, END, GO_TO, MOVE_SIZE, PARAMETER, TARGET};
use super::player::PlayerId;
use super::state::FighterSlot;
use super::values::Move;
use crate::fighter::Bus;
use crate::fighter_data::rom::{read_frame, read_header, Loaded};
use crate::fighter_data::{At, Damage, Entry, Frame, Header, MoveTable, Place, TournamentFighter};
use crate::routines::{AttackRoutine, Handler, StreamRoutine};

/// A stream's entry, as the fight takes it.
pub(crate) enum Step {
    Frame,
    Call {
        routine: Handler<StreamRoutine>,
        parameter: u8,
    },
    GoTo(At),
    End,
}

/// The routine of typed data, or the bytes in its place.
fn handler<R>(routine: Option<R>, filler: u32) -> Handler<R> {
    routine.map_or(Handler::NeverCalled(filler), Handler::Named)
}

impl Loaded {
    /// Where the fight keeps a place of this fighter's.
    pub(crate) fn at(&self, place: Place) -> At {
        if self.given {
            At::Place(place)
        } else {
            At::Rom(self.address(place))
        }
    }

    /// The place `at` names, if this fighter has it.
    fn place_of(&self, at: At) -> Option<Place> {
        match at {
            At::Rom(address) if !self.given => self.place(address),
            At::Place(place) if self.given => self.has(place).then_some(place),
            _ => None,
        }
    }

    fn has(&self, place: Place) -> bool {
        self.data
            .streams
            .get(usize::from(place.stream))
            .is_some_and(|stream| usize::from(place.entry) < stream.entries.len())
    }

    /// A frame's or a header's damage as the fight takes it: a 1987
    /// fighter's attack takes its damage from its routine, as the
    /// original's does.
    fn fight_damage(&self, damage: Option<u16>) -> Option<u16> {
        damage.filter(|_| self.given)
    }
}

impl<'a> Bus<'a> {
    /// The typed data of the fighter whose move table this is.
    pub(crate) fn loaded_moves(&self, moves: MoveTable) -> Option<&'a Loaded> {
        self.book.of_moves(moves)
    }

    /// The typed data of the fighter at `me`.
    pub(crate) fn loaded(&self, me: FighterSlot) -> Option<&'a Loaded> {
        let id = self.fighter(me).player?;
        self.loaded_moves(self.player(id).moves)
    }

    /// Whether the player's fighter has the move `mv` to start: not past
    /// his moves, and not one whose stream nothing in 1987 starts (Joe's
    /// crouch). Any move of a ROM table without typed data, as the original
    /// reads past none.
    pub(crate) fn has_move(&self, id: PlayerId, mv: Move) -> bool {
        self.loaded_moves(self.player(id).moves).is_none_or(|loaded| {
            usize::from(mv.0) < loaded.data.moves.len() && !loaded.unstarted(mv)
        })
    }

    /// A fighter's typed data.
    pub(crate) fn loaded_fighter(&self, fighter: TournamentFighter) -> Option<&'a Loaded> {
        self.book.loaded(fighter)
    }

    /// The address of the header of the move `mv` in a table of the ROM's.
    fn header_address(moves: MoveTable, mv: Move) -> u32 {
        moves
            .rom()
            .unwrap_or(0)
            .wrapping_add(u32::from(mv.0) * MOVE_SIZE)
    }

    /// The header of the move `mv` of the player `id`, what it names in its
    /// routine's place, and where its stream is.
    pub(crate) fn header_of(
        &mut self,
        id: PlayerId,
        mv: Move,
    ) -> (Header, Handler<AttackRoutine>, At) {
        let moves = self.player(id).moves;
        let at = Self::header_address(moves, mv);
        if let Some(loaded) = self.loaded_moves(moves) {
            let header = loaded.data.moves.get(usize::from(mv.0));
            if let Some(header) = header.filter(|_| !loaded.unstarted(mv)) {
                let stream = header
                    .stream
                    .map_or(At::Rom(0), |place| loaded.at(place));
                let header = Header {
                    damage: loaded.fight_damage(header.damage),
                    ..*header
                };
                let filler = loaded.header_filler(mv);
                return (header, handler(header.attack, filler), stream);
            }
            self.note(at);
        }
        let (header, filler) = read_header(self.rom, at, None);
        let stream = self.rom.long(at + super::layout::HEADER_STREAM);
        (header, handler(header.attack, filler), At::Rom(stream))
    }

    /// Where the stream of the move `mv` of the player `id` begins.
    pub(crate) fn header_stream(&self, id: PlayerId, mv: Move) -> At {
        let moves = self.player(id).moves;
        if let Some(loaded) = self.loaded_moves(moves) {
            let header = loaded.data.moves.get(usize::from(mv.0));
            if let Some(header) = header.filter(|_| !loaded.unstarted(mv)) {
                return header
                    .stream
                    .map_or(At::Rom(0), |place| loaded.at(place));
            }
        }
        let at = Self::header_address(moves, mv);
        At::Rom(self.rom.long(at + super::layout::HEADER_STREAM))
    }

    /// Note an entry the typed data of the fighter at `me` lacks.
    fn note_gap(&mut self, me: FighterSlot, at: At) {
        if let Some(loaded) = self.loaded(me) {
            if loaded.place_of(at).is_none() {
                self.note(at.address());
            }
        }
    }

    /// The entry at `at` of the fighter's stream, noting a gap.
    pub(crate) fn step(&mut self, me: FighterSlot, at: At) -> Step {
        self.note_gap(me, at);
        self.step_ahead(me, at)
    }

    /// The same, for a look ahead along the stream: a gap there is one the
    /// fighter's frames come to, and is noted there.
    pub(crate) fn step_ahead(&self, me: FighterSlot, at: At) -> Step {
        if let Some((loaded, place)) = self.loaded(me).and_then(|l| Some((l, l.place_of(at)?))) {
            let unnamed = loaded.unnamed_call(at.address()).filter(|_| !loaded.given);
            if let Some((bytes, parameter)) = unnamed {
                return Step::Call {
                    routine: Handler::NeverCalled(bytes),
                    parameter,
                };
            }
            return match *loaded.data.entry(place) {
                Entry::Frame(_) => Step::Frame,
                Entry::Call { routine, parameter } => Step::Call {
                    routine: Handler::Named(routine),
                    parameter,
                },
                Entry::GoTo(target) => Step::GoTo(loaded.at(target)),
                Entry::End => Step::End,
            };
        }
        let at = at.address();
        match self.rom.byte(at) {
            CALL => Step::Call {
                routine: Handler::of(self.rom.long(at + TARGET)),
                parameter: self.rom.byte(at + PARAMETER),
            },
            GO_TO => Step::GoTo(At::Rom(self.rom.long(at + TARGET))),
            END => Step::End,
            _ => Step::Frame,
        }
    }

    /// The frame at `at` of the fighter's stream, and what it names in its
    /// routine's place, noting a gap.
    pub(crate) fn frame_at(&mut self, me: FighterSlot, at: At) -> (Frame, Handler<AttackRoutine>) {
        self.note_gap(me, at);
        self.frame_ahead(me, at)
    }

    pub(crate) fn frame_ahead(&self, me: FighterSlot, at: At) -> (Frame, Handler<AttackRoutine>) {
        if let Some((loaded, place)) = self.loaded(me).and_then(|l| Some((l, l.place_of(at)?))) {
            if let Entry::Frame(frame) = *loaded.data.entry(place) {
                let frame = Frame {
                    damage: loaded.fight_damage(frame.damage),
                    ..frame
                };
                let filler = loaded.frame_filler(at.address());
                return (frame, handler(frame.attack, filler));
            }
        }
        let (frame, filler) = read_frame(self.rom, at.address());
        (frame, handler(frame.attack, filler))
    }

    /// The damage entry at `entry` of the attacker at `me`'s, noting a gap.
    /// A fighter given from outside the ROM has the damage his frame
    /// names, whatever entry the routine picks.
    pub(crate) fn damage_entry(&mut self, me: FighterSlot, entry: u32) -> Damage {
        if let Some(loaded) = self.loaded(me) {
            let damage = if loaded.given {
                let named = self.fighter(me).damage;
                named.and_then(|index| loaded.data.damage.get(usize::from(index)))
            } else {
                loaded.damage(entry)
            };
            match damage {
                Some(damage) => return *damage,
                None => self.note(entry),
            }
        }
        crate::hits::read_damage(self.rom, entry)
    }
}
