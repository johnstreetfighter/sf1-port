//! What the fight reads of a fighter: from its typed data where it has
//! some (ADR-0041), and from the ROM where it has none. The state keeps the
//! ROM's address of a stream entry or a damage entry, which the loader's
//! layout turns into the typed entry. A fighter with typed data whose
//! state names an address the layout lacks is a gap in the loader: the
//! address is noted as an untranslated branch, which stops every run of the
//! engine there, and the ROM is read.

use super::layout::{CALL, END, GO_TO, MOVE_SIZE, PARAMETER, TARGET};
use super::player::PlayerId;
use super::state::FighterSlot;
use super::values::Move;
use crate::fighter::Bus;
use crate::fighter_data::rom::{read_frame, read_header, Loaded};
use crate::fighter_data::{Damage, Entry, Frame, Header, TournamentFighter};
use crate::routines::{AttackRoutine, Handler, StreamRoutine};

/// A stream's entry, as the fight takes it.
pub(crate) enum Step {
    Frame,
    Call {
        routine: Handler<StreamRoutine>,
        parameter: u8,
    },
    GoTo(u32),
    End,
}

/// The routine of typed data, or the bytes in its place.
fn handler<R>(routine: Option<R>, filler: u32) -> Handler<R> {
    routine.map_or(Handler::NeverCalled(filler), Handler::Named)
}

impl<'a> Bus<'a> {
    /// The typed data of the fighter whose move table this is.
    pub(crate) fn loaded_moves(&self, moves: u32) -> Option<&'a Loaded> {
        self.book.of_moves(moves)
    }

    /// The typed data of the fighter at `me`.
    pub(crate) fn loaded(&self, me: FighterSlot) -> Option<&'a Loaded> {
        let id = self.fighter(me).player?;
        self.loaded_moves(self.player(id).moves)
    }

    /// A fighter's typed data.
    pub(crate) fn loaded_fighter(&self, fighter: TournamentFighter) -> Option<&'a Loaded> {
        self.book.loaded(fighter)
    }

    /// The header of the move `mv` of the player `id`, what it names in its
    /// routine's place, and where its stream is.
    pub(crate) fn header_of(
        &mut self,
        id: PlayerId,
        mv: Move,
    ) -> (Header, Handler<AttackRoutine>, u32) {
        let moves = self.player(id).moves;
        let at = moves.wrapping_add(u32::from(mv.0) * MOVE_SIZE);
        if let Some(loaded) = self.loaded_moves(moves) {
            let header = loaded.data.moves.get(usize::from(mv.0));
            if let Some(header) = header.filter(|_| !loaded.unstarted(mv)) {
                let stream = header.stream.map_or(0, |place| loaded.address(place));
                return (
                    *header,
                    handler(header.attack, loaded.header_filler(mv)),
                    stream,
                );
            }
            self.note(at);
        }
        let (header, filler) = read_header(self.rom, at, None);
        let stream = self.rom.long(at + super::layout::HEADER_STREAM);
        (header, handler(header.attack, filler), stream)
    }

    /// Where the stream of the move `mv` of the player `id` begins.
    pub(crate) fn header_stream(&self, id: PlayerId, mv: Move) -> u32 {
        let moves = self.player(id).moves;
        if let Some(loaded) = self.loaded_moves(moves) {
            let header = loaded.data.moves.get(usize::from(mv.0));
            if let Some(header) = header.filter(|_| !loaded.unstarted(mv)) {
                return header.stream.map_or(0, |place| loaded.address(place));
            }
        }
        let at = moves.wrapping_add(u32::from(mv.0) * MOVE_SIZE);
        self.rom.long(at + super::layout::HEADER_STREAM)
    }

    /// The entry at `at` of the fighter's stream, noting a gap.
    pub(crate) fn step(&mut self, me: FighterSlot, at: u32) -> Step {
        if let Some(loaded) = self.loaded(me) {
            match loaded.place(at) {
                Some(_) => return self.step_ahead(me, at),
                None => self.note(at),
            }
        }
        self.step_ahead(me, at)
    }

    /// The same, for a look ahead along the stream: a gap there is one the
    /// fighter's frames come to, and is noted there.
    pub(crate) fn step_ahead(&self, me: FighterSlot, at: u32) -> Step {
        if let Some((loaded, place)) = self.loaded(me).and_then(|l| Some((l, l.place(at)?))) {
            if let Some((bytes, parameter)) = loaded.unnamed_call(at) {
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
                Entry::GoTo(target) => Step::GoTo(loaded.address(target)),
                Entry::End => Step::End,
            };
        }
        match self.rom.byte(at) {
            CALL => Step::Call {
                routine: Handler::of(self.rom.long(at + TARGET)),
                parameter: self.rom.byte(at + PARAMETER),
            },
            GO_TO => Step::GoTo(self.rom.long(at + TARGET)),
            END => Step::End,
            _ => Step::Frame,
        }
    }

    /// The frame at `at` of the fighter's stream, and what it names in its
    /// routine's place, noting a gap.
    pub(crate) fn frame_at(&mut self, me: FighterSlot, at: u32) -> (Frame, Handler<AttackRoutine>) {
        if self
            .loaded(me)
            .is_some_and(|loaded| loaded.place(at).is_none())
        {
            self.note(at);
        }
        self.frame_ahead(me, at)
    }

    pub(crate) fn frame_ahead(&self, me: FighterSlot, at: u32) -> (Frame, Handler<AttackRoutine>) {
        if let Some((loaded, place)) = self.loaded(me).and_then(|l| Some((l, l.place(at)?))) {
            if let Entry::Frame(frame) = *loaded.data.entry(place) {
                return (frame, handler(frame.attack, loaded.frame_filler(at)));
            }
        }
        let (frame, filler) = read_frame(self.rom, at);
        (frame, handler(frame.attack, filler))
    }

    /// The damage entry at `entry` of the attacker at `me`'s, noting a gap.
    pub(crate) fn damage_entry(&mut self, me: FighterSlot, entry: u32) -> Damage {
        if let Some(loaded) = self.loaded(me) {
            match loaded.damage(entry) {
                Some(damage) => return *damage,
                None => self.note(entry),
            }
        }
        crate::hits::read_damage(self.rom, entry)
    }
}
