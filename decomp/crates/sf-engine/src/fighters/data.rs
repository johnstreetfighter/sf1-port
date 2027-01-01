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
use crate::fighter_data::{At, Damage, Entry, Frame, Header, MoveTable, OwnCall, Place};
use crate::fighter_data::Picks;
use crate::hits::{attack_reach, effect_reach, HitReach};
use crate::rom::Rom;
use crate::routines::{AttackRoutine, Handler, StreamRoutine};

/// A stream's entry, as the fight takes it.
pub(crate) enum Step {
    Frame,
    Call {
        routine: Handler<StreamRoutine>,
        parameter: u8,
    },
    /// A call of the fighter's own (ADR-0049).
    Own(OwnCall),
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
    pub(crate) fn place_of(&self, at: At) -> Option<Place> {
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

    /// The pick a behaviour of his makes at the ROM's `address`, which it
    /// names among its damage entries (`damage`) or its streams: the place
    /// in his data his picks give it, for a fighter given from outside the
    /// ROM, who has no addresses.
    /// The behaviour running (`running`, the attack's, if one is) is asked
    /// first, so that two behaviours naming one address each keep their own
    /// pick; a projectile's hit, which lands after its attack is over, asks
    /// his projectiles' behaviours.
    fn picked<T: Copy>(
        &self,
        rom: Rom<'_>,
        address: u32,
        running: Option<AttackRoutine>,
        addresses: impl Fn(&HitReach) -> &Vec<u32>,
        places: impl Fn(&Picks) -> &Vec<T>,
    ) -> Option<T> {
        let find = |reach: HitReach, made: &Picks| {
            let at = addresses(&reach).iter().position(|&a| a == address)?;
            places(made).get(at).copied()
        };
        let data = &self.data;
        let attack = |r: &AttackRoutine| Some(find(attack_reach(rom, *r), data.attacks.get(r)?));
        running
            .and_then(|r| attack(&r).flatten())
            .or_else(|| data.attacks.keys().find_map(|r| attack(r).flatten()))
            .or_else(|| {
                (data.effects.iter()).find_map(|(&r, made)| find(effect_reach(rom, r), made))
            })
    }
}

impl<'a> Bus<'a> {
    /// The typed data of the fighter whose move table this is.
    pub(crate) fn loaded_moves(&self, moves: MoveTable) -> Option<&'a Loaded> {
        self.book.of_moves(moves)
    }

    /// Where the fight keeps the stream at the ROM's `address` that a
    /// behaviour of the fighter at `me` goes to: a fighter given from
    /// outside the ROM has the place his picks give it.
    pub(crate) fn picked_stream(&self, me: FighterSlot, address: u32) -> At {
        match self.loaded(me) {
            Some(loaded) if loaded.given => {
                let running = self.fighter(me).hit_function.named();
                (loaded.picked(self.rom, address, running, |r| &r.streams, |p| &p.streams))
                    .map_or(At::Rom(address), At::Place)
            }
            _ => At::Rom(address),
        }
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

    /// The address of the header of the move `mv` in a table of the ROM's.
    fn header_address(moves: MoveTable, mv: Move) -> u32 {
        moves
            .rom()
            .unwrap_or(0)
            .wrapping_add(u32::from(mv.0) * MOVE_SIZE)
    }

    /// The header one of his ground command normals (ADR-0064) starts `mv`
    /// from, at the strength of the fighter at `e` now, in place of his
    /// table's: with its stream, as [`Self::header_of`] gives a move's.
    pub(crate) fn ground_normal_of(&self, e: FighterSlot, id: PlayerId, mv: Move) -> Option<(Header, Handler<AttackRoutine>, At)> {
        let loaded = self.loaded_moves(self.player(id).moves)?;
        let header = loaded.data.command_normals.header(mv, self.fighter(e).strength)?;
        let stream = header.stream.map_or(At::Rom(0), |place| loaded.at(place));
        let header = Header {
            damage: loaded.fight_damage(header.damage),
            ..*header
        };
        // Only a given fighter has command normals, and his headers name
        // nothing in a routine's place.
        Some((header, handler(header.attack, 0), stream))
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
                Entry::Own(call) => Step::Own(call),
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
    /// A fighter given from outside the ROM has the one his picks give the
    /// entry the behaviour picks, or, with none, the one his frame names.
    pub(crate) fn damage_entry(&mut self, me: FighterSlot, entry: u32) -> Damage {
        if let Some(loaded) = self.loaded(me) {
            let damage = self.damage_index(me, entry).and_then(|index| loaded.data.damage.get(usize::from(index)));
            match damage {
                Some(damage) => return *damage,
                None => self.note(entry),
            }
        }
        crate::hits::read_damage(self.rom, entry)
    }

    /// The index of the damage entry at `entry` among the entries of the
    /// attacker at `me`, if his typed data has it.
    pub(crate) fn damage_index(&self, me: FighterSlot, entry: u32) -> Option<u16> {
        let loaded = self.loaded(me)?;
        if loaded.given {
            let running = self.fighter(me).hit_function.named();
            let picked = loaded.picked(self.rom, entry, running, |r| &r.entries, |p| &p.damage);
            picked.or(self.fighter(me).damage)
        } else {
            loaded.damage_index(entry)
        }
    }

    /// What the balanced roster changes of the fighter at `me`: his typed
    /// data's, or with none, nothing.
    pub(crate) fn balanced(&self, me: FighterSlot) -> &'a crate::fighter_data::Balanced {
        static NONE: crate::fighter_data::Balanced = crate::fighter_data::Balanced {
            starts: Vec::new(),
            frames: Vec::new(),
            damage: Vec::new(),
            cpu_hits: Vec::new(),
            second_strike: None,
        };
        match self.loaded(me) {
            Some(loaded) => &loaded.data.balanced,
            None => &NONE,
        }
    }
}
