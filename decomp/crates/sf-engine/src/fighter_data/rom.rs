//! The ROM as a loader of typed fighters: Ryu and Ken, from their move
//! tables and what those reach. The loader keeps a layout beside the data,
//! which says where in the ROM each entry and damage entry is, and what
//! bytes a record has in a routine's place where they name none: the
//! state keeps the original's bytes ([`super`]).

use super::*;
use crate::display::effects::{HITS_TARGET, MEETS_ATTACKS};
use crate::display::state::template;
use crate::fighters::calls::{self, JumpAttacks};
use crate::fighters::layout::{
    frame, CALL, CALL_SIZE, END, GO_TO, HEADER_STREAM, KEN_MOVES, MOVE_SIZE, PLAYER_MOVE_COUNT,
    RYU_MOVES, TARGET,
};
use crate::fighters::values::FrameFlags;
use crate::rom::Rom;
use crate::routines::{EffectRoutine, Routine};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::ops::Range;

/// A fighter loaded from the ROM, and where its things are there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Loaded {
    pub(crate) data: FighterData,
    layout: Layout,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Layout {
    /// Each entry's address, and the entry at each address; an entry the
    /// loader put in where a stream runs on into another has none.
    places: HashMap<u32, Place>,
    addresses: Vec<Vec<Option<u32>>>,
    damage: HashMap<u32, u16>,
    /// The bytes in a routine's place of a frame, by its address, and of a
    /// header, by its move, where they name no routine.
    fillers: HashMap<u32, u32>,
    header_fillers: Vec<u32>,
    /// The ROM's bytes the data was read from.
    sources: Vec<Range<u32>>,
}

impl Loaded {
    /// The place of the entry at `address`.
    pub(crate) fn place(&self, address: u32) -> Option<Place> {
        self.layout.places.get(&address).copied()
    }

    /// The address of a place's entry, for the state.
    pub(crate) fn address(&self, place: Place) -> u32 {
        self.layout.addresses[usize::from(place.stream)][usize::from(place.entry)]
            .expect("a place the ROM has")
    }

    pub(crate) fn damage(&self, address: u32) -> Option<&Damage> {
        let index = *self.layout.damage.get(&address)?;
        Some(&self.data.damage[usize::from(index)])
    }

    /// The bytes the frame at `address` has where it names no routine.
    pub(crate) fn frame_filler(&self, address: u32) -> u32 {
        self.layout.fillers.get(&address).copied().unwrap_or(0)
    }

    pub(crate) fn header_filler(&self, mv: Move) -> u32 {
        self.layout
            .header_fillers
            .get(usize::from(mv.0))
            .copied()
            .unwrap_or(0)
    }
}

/// Ryu and Ken, where the ROM has them as the 1987 game's: a ROM whose
/// records the loader cannot type has none, and its fight reads the ROM.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub(crate) ryu: Option<Loaded>,
    pub(crate) ken: Option<Loaded>,
    /// The move tables of a whole program region that did not load: the
    /// fight notes them as untranslated, so that a fighter read from the
    /// ROM in place of his typed data is never unseen.
    pub(crate) unloaded: Vec<u32>,
}

impl Book {
    pub fn from_rom(rom: &[u8]) -> Book {
        // Short of the program region, as some unit tests give, it reads
        // 0xff past its end, which leads nowhere.
        if rom.len() < PROGRAM_SIZE {
            return Book::default();
        }
        let entries: Vec<u32> = crate::known::damage_entries(rom).into_iter().collect();
        let load = |fighter| fighter_of(Rom(rom), fighter, &entries);
        let (ryu, ken) = (load(TournamentFighter::Ryu), load(TournamentFighter::Ken));
        let unloaded = [(&ryu, RYU_MOVES), (&ken, KEN_MOVES)]
            .into_iter()
            .filter(|(loaded, _)| loaded.is_none())
            .map(|(_, table)| table)
            .collect();
        Book { ryu, ken, unloaded }
    }

    /// The ROM's bytes the typed fighters were read from: with them
    /// changed after the load, a fight plays as before.
    pub fn sources(&self) -> Vec<Range<u32>> {
        [&self.ryu, &self.ken]
            .into_iter()
            .flatten()
            .flat_map(|l| l.layout.sources.clone())
            .collect()
    }

    /// A fighter's typed data, if the ROM gave it.
    pub fn fighter(&self, fighter: TournamentFighter) -> Option<&FighterData> {
        self.loaded(fighter).map(|loaded| &loaded.data)
    }

    pub(crate) fn loaded(&self, fighter: TournamentFighter) -> Option<&Loaded> {
        match fighter {
            TournamentFighter::Ryu => self.ryu.as_ref(),
            TournamentFighter::Ken => self.ken.as_ref(),
            _ => None,
        }
    }

    /// The fighter whose move table this is, if it is loaded.
    pub(crate) fn of_moves(&self, moves: u32) -> Option<&Loaded> {
        match moves {
            RYU_MOVES => self.ryu.as_ref(),
            KEN_MOVES => self.ken.as_ref(),
            _ => None,
        }
    }
}

/// The bytes of the program region (0x000000-0x05ffff).
const PROGRAM_SIZE: usize = 0x60000;

/// The most entries a stream may have: no 1987 stream comes near it.
const MOST_ENTRIES: usize = 512;

/// Ryu or Ken from the ROM. `entries` are every fighter's damage entries,
/// whose reaction numbers say which of this fighter's reactions a hit can
/// start.
fn fighter_of(rom: Rom<'_>, fighter: TournamentFighter, entries: &[u32]) -> Option<Loaded> {
    let (table, jumps, ken) = match fighter {
        TournamentFighter::Ryu => (RYU_MOVES, JumpAttacks::of_moves(RYU_MOVES)?, false),
        TournamentFighter::Ken => (KEN_MOVES, JumpAttacks::of_moves(KEN_MOVES)?, true),
        _ => return None,
    };
    let mut loader = Loader::new(rom);
    let headers: Vec<u32> = (0..PLAYER_MOVE_COUNT)
        .map(|mv| table + mv * MOVE_SIZE)
        .collect();
    let jump_tables = jumps.tables(rom);
    loader.layout.sources.extend(jumps.sources(rom));
    let [reactions, knock_outs] = crate::hits::reaction_numbers(rom, entries);
    let records: Vec<(bool, u8, (u32, u8, u8))> = [(false, reactions), (true, knock_outs)]
        .into_iter()
        .flat_map(|(falls, numbers)| {
            numbers.into_iter().map(move |number| {
                (
                    falls,
                    number,
                    crate::hits::person_record(rom, ken, falls, number),
                )
            })
        })
        .collect();

    // A stream ends where another begins: the starts of the moves, the
    // jumps' attacks and the reactions.
    loader.starts.extend(
        headers
            .iter()
            .map(|&header| rom.long(header + HEADER_STREAM)),
    );
    loader.starts.extend(
        jump_tables
            .iter()
            .flatten()
            .flat_map(|(_, streams)| *streams),
    );
    loader
        .starts
        .extend(records.iter().map(|(_, _, (stream, _, _))| *stream));
    loader.starts.remove(&0);

    let mut moves = Vec::new();
    for (mv, &header) in headers.iter().enumerate() {
        let stream = rom.long(header + HEADER_STREAM);
        let place = match stream {
            0 => None,
            _ => Some(loader.stream(StreamName::Move(Move(mv as u8)), stream)?),
        };
        loader.layout.sources.push(header..header + MOVE_SIZE);
        let (header, filler) = read_header(rom, header, place);
        loader.attack(headers[mv], header.flags, header.attack);
        loader.layout.header_fillers.push(filler);
        moves.push(header);
    }
    let mut jump_attacks = [[JumpAttack::default(); 2]; 3];
    for (jump, tables) in jump_tables.iter().enumerate() {
        for (button, &(picks, streams)) in tables.iter().enumerate() {
            let mut places = [Place {
                stream: 0,
                entry: 0,
            }; 3];
            for (strength, &stream) in streams.iter().enumerate() {
                let name = StreamName::JumpAttack {
                    jump: jump as u8,
                    button: button as u8,
                    strength: strength as u8 + 1,
                };
                places[strength] = loader.stream(name, stream)?;
            }
            let pick = |n: u32| rom.byte(picks + n);
            let from = [2, 4, 6].map(pick);
            // A strength past the third would read past the table.
            if from[2] <= 0xfe {
                return None;
            }
            jump_attacks[jump][button] = JumpAttack {
                above: pick(0),
                from,
                moves: [1, 3, 5].map(|n| Move(pick(n))),
                streams: places,
            };
        }
    }
    let mut reactions = BTreeMap::new();
    let mut knock_outs = BTreeMap::new();
    for &(falls, number, _) in &records {
        loader
            .layout
            .sources
            .push(crate::hits::person_record_bytes(ken, falls, number));
    }
    for (falls, number, (stream, action, sound)) in records {
        let (name, records) = if falls {
            (StreamName::KnockOut(Move(number)), &mut knock_outs)
        } else {
            (StreamName::Reaction(Move(number)), &mut reactions)
        };
        let stream = loader.stream(name, stream)?;
        records.insert(
            number,
            Reaction {
                stream,
                action,
                sound,
            },
        );
    }
    loader.go_on()?;

    let mut damage = Vec::new();
    for &entry in &loader.damage_entries {
        loader.layout.damage.insert(entry, damage.len() as u16);
        loader
            .layout
            .sources
            .push(entry..entry + crate::hits::DAMAGE_ENTRY_SIZE);
        damage.push(crate::hits::read_damage(rom, entry));
    }
    Some(Loaded {
        data: FighterData {
            fighter,
            moves,
            streams: loader.streams,
            jump_attacks,
            damage,
            reactions,
            knock_outs,
        },
        layout: loader.layout,
    })
}

struct Loader<'a> {
    rom: Rom<'a>,
    streams: Vec<Stream>,
    layout: Layout,
    starts: BTreeSet<u32>,
    /// Where calls and jumps go on, still to load.
    pending: VecDeque<u32>,
    /// The jumps' targets, by the jump's place, to put in once all is
    /// loaded.
    jumps: Vec<(Place, u32)>,
    damage_entries: BTreeSet<u32>,
    templates: BTreeSet<u32>,
    made_to_hit: BTreeSet<u32>,
    goes_on: u16,
}

impl<'a> Loader<'a> {
    fn new(rom: Rom<'a>) -> Self {
        Loader {
            rom,
            streams: Vec::new(),
            layout: Layout::default(),
            starts: BTreeSet::new(),
            pending: VecDeque::new(),
            jumps: Vec::new(),
            damage_entries: BTreeSet::new(),
            templates: BTreeSet::new(),
            made_to_hit: crate::balanced_roster::frames_made_to_hit().collect(),
            goes_on: 0,
        }
    }

    /// The place of the stream at `address`: a stream of its own, by this
    /// name, unless one loaded before has it.
    fn stream(&mut self, name: StreamName, address: u32) -> Option<Place> {
        if let Some(&place) = self.layout.places.get(&address) {
            return Some(place);
        }
        let stream = self.streams.len() as u16;
        self.streams.push(Stream {
            name,
            entries: Vec::new(),
        });
        self.layout.addresses.push(Vec::new());
        let mut at = address;
        loop {
            let place = Place {
                stream,
                entry: self.streams[usize::from(stream)].entries.len() as u16,
            };
            if usize::from(place.entry) >= MOST_ENTRIES {
                return None;
            }
            if place.entry > 0
                && (self.starts.contains(&at) || self.layout.places.contains_key(&at))
            {
                // It runs on into another stream.
                self.jumps.push((place, at));
                self.pending.push_back(at);
                self.push(stream, Entry::GoTo(place), None);
                break;
            }
            self.layout.places.insert(at, place);
            let (entry, next) = self.entry(at, place)?;
            let size = match entry {
                Entry::Frame(_) => frame::SIZE,
                Entry::End => crate::fighters::layout::END_SIZE,
                Entry::Call { .. } | Entry::GoTo(_) => CALL_SIZE,
            };
            self.layout.sources.push(at..at + size);
            self.push(stream, entry, Some(at));
            match next {
                Some(next) => at = next,
                None => break,
            }
        }
        Some(Place { stream, entry: 0 })
    }

    fn push(&mut self, stream: u16, entry: Entry, address: Option<u32>) {
        self.streams[usize::from(stream)].entries.push(entry);
        self.layout.addresses[usize::from(stream)].push(address);
    }

    /// The entry at `at`, and where the stream goes on after it.
    fn entry(&mut self, at: u32, place: Place) -> Option<(Entry, Option<u32>)> {
        let rom = self.rom;
        Some(match rom.byte(at) {
            CALL => {
                let routine = StreamRoutine::of_address(rom.long(at + TARGET))?;
                let reach = calls::reach(rom, routine, at);
                self.pending.extend(reach.streams);
                for template in reach.templates {
                    self.template(template);
                }
                let parameter = rom.byte(at + crate::fighters::layout::PARAMETER);
                let next = reach.goes_on.then_some(at + CALL_SIZE);
                (Entry::Call { routine, parameter }, next)
            }
            GO_TO => {
                let target = rom.long(at + TARGET);
                self.jumps.push((place, target));
                self.pending.push_back(target);
                (Entry::GoTo(place), None)
            }
            END => (Entry::End, None),
            _ => {
                let (frame, filler) = read_frame(rom, at);
                if frame.attack.is_none() {
                    self.layout.fillers.insert(at, filler);
                }
                self.attack(at, frame.flags, frame.attack);
                (Entry::Frame(frame), Some(at + frame::SIZE))
            }
        })
    }

    /// What an attack that can hit reaches: its damage entries, and where
    /// it goes back to when guarded.
    fn attack(&mut self, record: u32, flags: u8, attack: Option<AttackRoutine>) {
        let hits = FrameFlags(flags).has(FrameFlags::CAN_HIT) || self.made_to_hit.contains(&record);
        let (true, Some(routine)) = (hits, attack) else {
            return;
        };
        let reach = crate::hits::attack_reach(self.rom, routine);
        self.damage_entries.extend(reach.entries);
        self.pending.extend(reach.streams);
    }

    /// A projectile's damage entries, from its template.
    fn template(&mut self, template: u32) {
        if !self.templates.insert(template) {
            return;
        }
        let collides = self.rom.byte(template + template::COLLIDES);
        for (bit, offset) in [
            (HITS_TARGET, template::ON_TARGET),
            (MEETS_ATTACKS, template::ON_ATTACK),
        ] {
            let routine = EffectRoutine::of_address(self.rom.long(template + offset));
            if let (true, Some(routine)) = (collides & bit != 0, routine) {
                let reach = crate::hits::effect_reach(self.rom, routine);
                self.damage_entries.extend(reach.entries);
                self.pending.extend(reach.streams);
            }
        }
    }

    /// Load every place calls and jumps go on at, and put the jumps in.
    fn go_on(&mut self) -> Option<()> {
        while let Some(address) = self.pending.pop_front() {
            if !self.layout.places.contains_key(&address) {
                let name = StreamName::GoesOn(self.goes_on);
                self.goes_on += 1;
                self.stream(name, address)?;
            }
        }
        for (place, target) in std::mem::take(&mut self.jumps) {
            let target = *self.layout.places.get(&target)?;
            let entry =
                &mut self.streams[usize::from(place.stream)].entries[usize::from(place.entry)];
            *entry = Entry::GoTo(target);
        }
        Some(())
    }
}

/// The body as a frame and a header have it, from its first byte.
fn read_body(rom: Rom<'_>, at: u32) -> Body {
    let four = |from: u32| [0, 1, 2, 3].map(|i| rom.byte(at + from + i));
    let signed = |from: u32| four(from).map(|byte| byte as i8);
    Body {
        reach: four(0),
        inner: signed(4),
        outer: signed(8),
        attack: signed(12),
    }
}

/// The attack routine of the bytes at `at`, or the bytes where they name
/// none.
fn read_attack(rom: Rom<'_>, at: u32) -> (Option<AttackRoutine>, u32) {
    let bytes = rom.long(at);
    (AttackRoutine::of_address(bytes), bytes)
}

/// The frame at `at`, and its bytes in a routine's place.
pub(crate) fn read_frame(rom: Rom<'_>, at: u32) -> (Frame, u32) {
    let byte = |offset: u32| rom.byte(at + offset);
    let (attack, filler) = read_attack(rom, at + frame::HIT_FUNCTION);
    let frame = Frame {
        repeats: byte(frame::REPEATS),
        hold: byte(frame::HOLD),
        code: rom.word(at + frame::CODE),
        attribute: rom.word(at + frame::ATTRIBUTE),
        step: [byte(frame::STEP_Y) as i8, byte(frame::STEP_X) as i8],
        rows: byte(frame::ROWS),
        columns: byte(frame::COLUMNS),
        body: read_body(rom, at + frame::BODY),
        flags: byte(frame::FLAGS),
        pose_x: byte(frame::POSE_X) as i8,
        attack,
    };
    (frame, filler)
}

/// The header at `at`, whose stream is at `stream`, and its bytes in a
/// routine's place.
pub(crate) fn read_header(rom: Rom<'_>, at: u32, stream: Option<Place>) -> (Header, u32) {
    let byte = |offset: u32| rom.byte(at + offset);
    let (attack, filler) = read_attack(rom, at + crate::fighters::layout::HEADER_HIT_FUNCTION);
    let header = Header {
        pose: Sprite {
            code: rom.word(at),
            attribute: rom.word(at + 2),
            y: rom.word(at + 4),
            x: rom.word(at + 6),
        },
        state: byte(8),
        action: byte(9),
        mv: Move(byte(0xa)),
        repeats: byte(0xb),
        rows: byte(0xc),
        columns: byte(0xd),
        hold: byte(0xe),
        flags: byte(0xf),
        sounds: [byte(0x10), byte(0x11), byte(0x12)],
        step: [byte(0x14) as i8, byte(0x15) as i8],
        body: read_body(rom, at + 0x16),
        pose_x: byte(0x26) as i8,
        attack,
        stream,
    };
    (header, filler)
}
