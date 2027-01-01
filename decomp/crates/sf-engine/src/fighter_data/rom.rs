//! The ROM as a loader of typed fighters: the twelve of 1987, from their
//! move tables and what those reach. The loader keeps a layout beside the data,
//! which says where in the ROM each entry and damage entry is, and what
//! bytes a record has in a routine's place where they name none: the
//! state keeps the original's bytes ([`super`]).

use super::bank::{CommandNormal, Starts};
use super::*;
use crate::display::effects::{HITS_TARGET, MEETS_ATTACKS};
use crate::display::state::template;
use crate::fighters::calls::{self, JumpAttacks};
use crate::fighters::layout::{
    frame, CALL, CALL_SIZE, CPU_MOVE_COUNT, END, GO_TO, HEADER_STREAM, JOE_MOVES, MOVE_SIZE,
    PLAYER_MOVE_COUNT, TARGET,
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
    /// From outside the ROM: the state names his places, not addresses.
    pub(crate) given: bool,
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
    /// A move nothing starts, whose header is kept but not its stream.
    unstarted: Option<Move>,
    /// A call whose bytes name no routine, by its address: the bytes and
    /// the call's byte. The typed stream ends there.
    unnamed_calls: HashMap<u32, (u32, u8)>,
    /// The ROM's bytes the data was read from.
    sources: Vec<Range<u32>>,
    /// Where his effects are (ADR-0047).
    pub(crate) effects: super::rom_effects::EffectLayout,
}

impl Loaded {
    /// The typed entry of his effects' at `at`, and the bytes and the
    /// parameter of a call there whose bytes name no routine.
    pub(crate) fn effect_entry(&self, at: EffectAt) -> Option<(EffectEntry, Option<(u32, u8)>)> {
        let place = match at {
            EffectAt::Rom(address) if !self.given => *self.layout.effects.places.get(&address)?,
            EffectAt::Given { place, .. } if self.given => place,
            _ => return None,
        };
        let entry = *self.data.animations.get(usize::from(place.animation))?.entries.get(usize::from(place.entry))?;
        let unnamed = self.layout.effects.unnamed_calls.get(&at.address()).copied().filter(|_| !self.given);
        Some((entry, unnamed))
    }

    /// Where the fight keeps a place of his effects': given from outside the
    /// ROM as the book's `given`th.
    pub(crate) fn effect_at(&self, place: EffectPlace, given: u8) -> EffectAt {
        if self.given {
            EffectAt::Given { given, place }
        } else {
            EffectAt::Rom(self.layout.effects.addresses[usize::from(place.animation)][usize::from(place.entry)])
        }
    }

    /// His template of `name`, and the bytes it has in its routines' places
    /// where it names none: none for a fighter given from outside the ROM.
    pub(crate) fn template(&self, name: EffectName) -> Option<(&EffectTemplate, [u32; 3])> {
        let template = self.data.templates.get(&name)?;
        let fillers = (self.layout.effects.templates.get(&name.address()))
            .filter(|_| !self.given)
            .map_or([0; 3], |&(_, bytes)| bytes);
        Some((template, fillers))
    }

    /// The place of the entry at `address`.
    pub(crate) fn place(&self, address: u32) -> Option<Place> {
        self.layout.places.get(&address).copied()
    }

    /// The address of a place's entry, for the state.
    pub(crate) fn address(&self, place: Place) -> u32 {
        self.layout.addresses[usize::from(place.stream)][usize::from(place.entry)]
            .expect("a place the ROM has")
    }

    /// The index among his damage entries of the one at `address`.
    pub(crate) fn damage_index(&self, address: u32) -> Option<u16> {
        self.layout.damage.get(&address).copied()
    }

    /// The bytes the frame at `address` has where it names no routine.
    pub(crate) fn frame_filler(&self, address: u32) -> u32 {
        self.layout.fillers.get(&address).copied().unwrap_or(0)
    }

    /// The bytes and the byte of the call at `address`, where they name no
    /// routine.
    pub(crate) fn unnamed_call(&self, address: u32) -> Option<(u32, u8)> {
        self.layout.unnamed_calls.get(&address).copied()
    }

    /// Whether nothing starts the move, so the data has no stream for it.
    pub(crate) fn unstarted(&self, mv: Move) -> bool {
        self.layout.unstarted == Some(mv)
    }

    pub(crate) fn header_filler(&self, mv: Move) -> u32 {
        self.layout
            .header_fillers
            .get(usize::from(mv.0))
            .copied()
            .unwrap_or(0)
    }
}

/// The twelve fighters, where the ROM has them as the 1987 game's: a
/// fighter whose records the loader cannot type is not in it, and his fight
/// reads the ROM.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    fighters: Vec<Loaded>,
    /// The fighters given it from outside the ROM.
    given: Vec<Loaded>,
    /// The move tables of a whole program region that did not load: the
    /// fight notes them as untranslated, so that a fighter read from the
    /// ROM in place of his typed data is never unseen.
    pub(crate) unloaded: Vec<u32>,
}

impl Book {
    /// The fighters' typed data, the ROM's and then those given, for the
    /// digest; and the tables that did not load.
    pub(super) fn encode_fighters(&self, out: &mut crate::canonical::CanonicalHasher) {
        use crate::canonical::Canonical;
        for loaded in self.fighters.iter().chain(&self.given) {
            (&loaded.data, loaded.given).encode(out);
        }
        self.unloaded.encode(out);
    }

    /// The twelve as the ROM has them; Ryu and Ken with the throw the
    /// ROM's poses alone make (ADR-0059).
    pub fn from_rom(rom: &[u8]) -> Book {
        Book::from_rom_with_art(rom, &[])
    }

    /// The twelve as the ROM has them, Ryu and Ken with their throws:
    /// drawn by `art`'s poses and throw moves where it gives a fighter
    /// them, else by the ROM's poses alone.
    pub fn from_rom_with_art(rom: &[u8], art: &[(TournamentFighter, &Poses, &super::ThrowMoves)]) -> Book {
        // Short of the program region, as some unit tests give, it reads
        // 0xff past its end, which leads nowhere.
        if rom.len() < PROGRAM_SIZE {
            return Book::default();
        }
        let entries: Vec<u32> = crate::known::damage_entries(rom).into_iter().collect();
        let mut book = Book::default();
        for fighter in TournamentFighter::ALL {
            // A throw that does not build leaves him as the ROM has him,
            // without one, as the translation leaves him.
            let drawn = art.iter().find(|(f, ..)| *f == fighter).map(|&(_, poses, moves)| (poses, moves));
            let thrower = fighter.is_players().then(|| super::bank::with_throw(rom, fighter, drawn, &entries).ok()).flatten();
            let loaded = thrower.or_else(|| fighter_of(Rom(rom), fighter, &entries));
            match loaded {
                Some(loaded) => book.fighters.push(loaded),
                None => book.unloaded.push(fighter.moves()),
            }
        }
        book
    }

    /// The ROM's bytes the typed fighters were read from: with them
    /// changed after the load, a fight plays as before.
    pub fn sources(&self) -> Vec<Range<u32>> {
        self.fighters
            .iter()
            .flat_map(|l| l.layout.sources.clone())
            .collect()
    }

    /// A fighter's typed data, if the ROM gave it.
    pub fn fighter(&self, fighter: TournamentFighter) -> Option<&FighterData> {
        self.loaded(fighter).map(|loaded| &loaded.data)
    }

    /// Where the ROM has a place of a fighter's, if the ROM gave him and
    /// has it.
    pub fn rom_address(&self, fighter: TournamentFighter, place: Place) -> Option<u32> {
        let layout = &self.loaded(fighter)?.layout;
        *layout.addresses.get(usize::from(place.stream))?.get(usize::from(place.entry))?
    }

    /// Where the ROM has a fighter's damage entry, by its index among his.
    pub fn damage_address(&self, fighter: TournamentFighter, index: u16) -> Option<u32> {
        let layout = &self.loaded(fighter)?.layout;
        layout.damage.iter().find(|&(_, &i)| i == index).map(|(&address, _)| address)
    }

    pub(crate) fn loaded(&self, fighter: TournamentFighter) -> Option<&Loaded> {
        self.fighters.iter().find(|l| l.data.fighter == Some(fighter))
    }

    /// The typed data whose effects have the entry at `at`, if any does: a
    /// fighter the ROM loaded, by its address; one given, by his place in
    /// the book.
    pub(crate) fn of_effect(&self, at: EffectAt) -> Option<&Loaded> {
        match at {
            EffectAt::Rom(address) => self.fighters.iter().find(|l| l.layout.effects.places.contains_key(&address)),
            EffectAt::Given { given, .. } => self.given.get(usize::from(given)),
        }
    }

    /// The first fighter the ROM loaded, if it loaded one.
    pub(crate) fn first_loaded(&self) -> Option<&Loaded> {
        self.fighters.first()
    }

    /// The fighter the ROM loaded whose effects have a template at
    /// `address`, if one does.
    pub(crate) fn of_template(&self, address: u32) -> Option<&Loaded> {
        self.fighters.iter().find(|l| l.layout.effects.templates.contains_key(&address))
    }

    /// The fighter whose move table this is, if it is loaded.
    pub(crate) fn of_moves(&self, moves: MoveTable) -> Option<&Loaded> {
        match moves {
            MoveTable::Rom(table) => self.loaded(TournamentFighter::of_moves(table)?),
            MoveTable::Given(index) => self.given.get(usize::from(index)),
        }
    }

    /// Give the book a fighter from outside the ROM, and what a player's
    /// moves are to play him. His streams are his places, and the ROM has
    /// nothing of his.
    pub fn give(&mut self, data: FighterData) -> MoveTable {
        let index = u8::try_from(self.given.len()).expect("fewer than 256 given");
        let commands = data.controls.commands.len();
        assert!(commands <= super::MOST_COMMANDS, "{commands} commands: a player follows {}", super::MOST_COMMANDS);
        self.given.push(Loaded {
            data,
            layout: Layout::default(),
            given: true,
        });
        MoveTable::Given(index)
    }
}

/// The bytes of the program region (0x000000-0x05ffff).
const PROGRAM_SIZE: usize = 0x60000;

/// The most entries a stream may have: no 1987 stream comes near it.
const MOST_ENTRIES: usize = 512;

/// A fighter's record of a reaction or a knock-out, as the loader takes
/// it.
struct Record {
    falls: bool,
    number: u8,
    stream: u32,
    action: u8,
    sound: u8,
}

/// Where a fighter's move table is: the ROM's own, or a player's table the
/// bank's builder wrote at `at` in a scratch beside the ROM (ADR-0050).
#[derive(Clone, Copy)]
enum Source {
    Rom,
    Bank { at: u32 },
}

/// A fighter from the ROM. `entries` are every fighter's damage entries,
/// whose reaction numbers say which of this fighter's reactions a hit can
/// start.
fn fighter_of(rom: Rom<'_>, fighter: TournamentFighter, entries: &[u32]) -> Option<Loaded> {
    fighter_of_table(rom, fighter, entries, Source::Rom, None, None)
}

/// A fighter from the ROM, with the throw the bank's builder wrote in
/// `image`, the ROM with the scratch beside it (ADR-0059). The fight
/// keeps his throw at the scratch's addresses, as it keeps his moves at
/// the ROM's; the ROM's bytes he was read from leave the scratch out.
pub(crate) fn fighter_with_throw(image: Rom<'_>, fighter: TournamentFighter, entries: &[u32], throw: ThrowAt) -> Option<Loaded> {
    let mut loaded = fighter_of_table(image, fighter, entries, Source::Rom, Some(throw), None)?;
    loaded.layout.sources.retain(|bytes| !super::bank::holds(bytes.start));
    Some(loaded)
}

/// One of the CPU's fighters as a player's, from the table the bank's
/// builder wrote at `table` in `image`: the ROM with the scratch beside it.
pub(crate) fn fighter_of_bank(
    image: Rom<'_>,
    fighter: TournamentFighter,
    table: u32,
    entries: &[u32],
    throw: Option<ThrowAt>,
) -> Option<Loaded> {
    let normals_at = super::bank::has_command_normals(fighter).then_some(table);
    fighter_of_table(image, fighter, entries, Source::Bank { at: table }, throw, normals_at)
}

/// `fighter` as the ROM has him, with the throw whose headers are at
/// `throw` and `thrown` in `image`, the ROM with a scratch beside it, and
/// whose frames `back_turned` names are drawn turned away: for holding a
/// throw another builder wrote against the bank's (ADR-0059).
pub fn with_throw_at(image: &[u8], fighter: TournamentFighter, throw: u32, thrown: u32, back_turned: u64) -> Option<FighterData> {
    let entries: Vec<u32> = crate::known::damage_entries(image).into_iter().collect();
    fighter_with_throw(Rom(image), fighter, &entries, ThrowAt { throw, thrown, back_turned }).map(|loaded| loaded.data)
}

/// `fighter` as the ROM has him, with the command normals whose pointers
/// are in the area of the slot whose table is at `table` in `image`, the
/// ROM with a scratch beside it: for holding command normals another
/// builder wrote against the bank's (ADR-0064).
pub fn with_command_normals_at(image: &[u8], fighter: TournamentFighter, table: u32) -> Option<FighterData> {
    let entries: Vec<u32> = crate::known::damage_entries(image).into_iter().collect();
    fighter_of_table(Rom(image), fighter, &entries, Source::Rom, None, Some(table)).map(|loaded| loaded.data)
}

/// Where the bank's builder wrote a fighter's throw: the headers of his
/// throw and of his being thrown, and the throw's frames drawn turned
/// away ([`super::Throws::back_turned`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ThrowAt {
    pub throw: u32,
    pub thrown: u32,
    pub back_turned: u64,
}

/// `fighter` from `source`, with the throw at `throw` and the command
/// normals in the area of the slot whose table is at `normals_at`, where
/// they are given.
fn fighter_of_table(
    rom: Rom<'_>,
    fighter: TournamentFighter,
    entries: &[u32],
    source: Source,
    throw: Option<ThrowAt>,
    normals_at: Option<u32>,
) -> Option<Loaded> {
    let table = fighter.moves();
    let person = fighter.is_players();
    let mut loader = Loader::new(rom);
    // A move a bank table leaves out, which nothing starts, holds his
    // stance.
    let (headers, left_out): (Vec<u32>, Vec<usize>) = match source {
        Source::Rom => {
            let count = if person { PLAYER_MOVE_COUNT } else { CPU_MOVE_COUNT };
            ((0..count).map(|mv| table + mv * MOVE_SIZE).collect(), Vec::new())
        }
        Source::Bank { at } => super::bank::headers(rom, at, Move::STANCE)?,
    };
    // The CPU's fighters' records are in its tables, and its deeds start
    // their streams. A player's table from the bank keeps the CPU's
    // records and has no deeds.
    let (deeds, records_at) = if person {
        (Vec::new(), crate::hits::records_of(fighter))
    } else {
        let (deeds, records) = crate::opponent::cpu_fighter(rom, table, crate::hits::records_of(fighter))?;
        (if matches!(source, Source::Rom) { deeds } else { Vec::new() }, records)
    };
    // Joe's crouch, which nothing starts (the check at load leaves it out
    // too, [`crate::known`]).
    if table == JOE_MOVES && crate::known::joes_crouch_unstarted(rom) {
        loader.layout.unstarted = Some(Move::CROUCH);
    }
    let jumps = JumpAttacks::of_moves(table);
    let (jump_tables, landing_centre) = match source {
        Source::Rom => (jumps.as_ref().map(|jumps| jumps.tables(rom)), None),
        Source::Bank { at } => (super::bank::jump_tables(rom, at), super::bank::landing_centre(rom, at)),
    };
    if let Some(jumps) = &jumps {
        loader.layout.sources.extend(jumps.sources(rom));
    }
    let [reactions, knock_outs] = crate::hits::reaction_numbers(rom, entries);
    let mut records = Vec::new();
    for (falls, numbers) in [(false, reactions), (true, knock_outs)] {
        for number in numbers {
            let ((stream, action, sound), bytes) =
                crate::hits::record(rom, records_at[falls as usize], person, falls, number);
            loader.layout.sources.push(bytes);
            records.push(Record { falls, number, stream, action, sound });
        }
    }

    // A stream ends where another begins: the starts of the moves, the
    // jumps' attacks and the reactions.
    let started = |mv: usize| loader.layout.unstarted != Some(Move(mv as u8));
    let streams: Vec<u32> = headers
        .iter()
        .enumerate()
        .filter(|&(mv, _)| started(mv))
        .map(|(_, &header)| rom.long(header + HEADER_STREAM))
        .collect();
    loader.starts.extend(streams);
    loader
        .starts
        .extend(jump_tables.iter().flatten().flatten().flat_map(|(_, streams)| *streams));
    loader.starts.extend(records.iter().map(|record| record.stream));
    loader.starts.extend(throw.iter().flat_map(|t| [t.throw, t.thrown]).map(|header| rom.long(header + HEADER_STREAM)));
    // His command normals, with their pointers: 0 names nothing. A ground
    // one's stream starts at its header's.
    let written: Vec<(CommandNormal, Vec<u32>)> = match normals_at {
        Some(at) => CommandNormal::ALL
            .into_iter()
            .filter(|normal| normal.fighter() == fighter)
            .map(|normal| (normal, normal.pointers().into_iter().map(|offset| rom.long(at + offset)).collect()))
            .collect(),
        None => Vec::new(),
    };
    for (normal, pointers) in &written {
        let streams = pointers.iter().filter(|&&pointer| pointer != 0);
        loader.starts.extend(streams.map(|&pointer| if normal.airborne() { pointer } else { rom.long(pointer + HEADER_STREAM) }));
    }
    loader.starts.remove(&0);
    loader.pending.extend(deeds);

    let mut moves = Vec::new();
    for (mv, &header) in headers.iter().enumerate() {
        let stream = rom.long(header + HEADER_STREAM);
        let place = match stream {
            _ if loader.layout.unstarted == Some(Move(mv as u8)) => None,
            0 => None,
            _ => Some(loader.stream(StreamName::Move(Move(mv as u8)), stream)?),
        };
        loader.layout.sources.push(header..header + MOVE_SIZE);
        let (header, filler) = read_header(rom, header, place);
        if place.is_some() {
            if let Some(first) = loader.attack(headers[mv], header.flags, header.attack) {
                loader.header_firsts.push((mv, first));
            }
        }
        loader.layout.header_fillers.push(filler);
        moves.push(header);
    }
    for mv in left_out {
        moves[mv].mv = Move(mv as u8);
    }
    let mut jump_attacks = jump_tables.map(|_| [[JumpAttack::default(); 2]; 3]);
    for (jump, tables) in jump_tables.iter().flatten().enumerate() {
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
            jump_attacks.as_mut()?[jump][button] = JumpAttack {
                picks: super::StrengthTable::of_rom(rom, picks)?,
                streams: places,
            };
        }
    }
    let mut reactions = BTreeMap::new();
    let mut knock_outs = BTreeMap::new();
    for record in records {
        let (name, kept) = if record.falls {
            (StreamName::KnockOut(Move(record.number)), &mut knock_outs)
        } else {
            (StreamName::Reaction(Move(record.number)), &mut reactions)
        };
        let stream = loader.stream(name, record.stream)?;
        let reaction = Reaction { stream, action: record.action, sound: record.sound };
        kept.insert(record.number, reaction);
    }
    // His throw, after his moves, jumps and reactions, so that it leaves
    // their places where they were.
    let mut throws = None;
    if let Some(at) = throw {
        let mut header = |name, header: u32| {
            let place = loader.stream(name, rom.long(header + HEADER_STREAM))?;
            Some(read_header(rom, header, Some(place)).0)
        };
        let throw = header(StreamName::Throw, at.throw)?;
        let thrown = header(StreamName::Thrown, at.thrown)?;
        throws = Some(super::Throws { throw, thrown, back_turned: at.back_turned });
    }
    // His command normals, after his throw for the same reason. A ground
    // one's header can hit as a move's can.
    let mut command_normals = super::CommandNormals::default();
    let mut normal_firsts = Vec::new();
    for (normal, pointers) in written {
        match normal.starts() {
            Starts::Ground { mv, strength } => {
                let Some(&header) = pointers.first().filter(|&&pointer| pointer != 0) else {
                    continue;
                };
                let normal = command_normals.ground.len();
                let place = match rom.long(header + HEADER_STREAM) {
                    0 => None,
                    stream => Some(loader.stream(StreamName::GroundNormal(normal as u8), stream)?),
                };
                let read = read_header(rom, header, place).0;
                if place.is_some() {
                    if let Some(first) = loader.attack(header, read.flags, read.attack) {
                        normal_firsts.push((normal, first));
                    }
                }
                command_normals.ground.push(super::GroundNormal { mv, strength, header: read });
            }
            Starts::Air { button, strength, held } => {
                let normal = command_normals.air.len() as u8;
                let mut streams = [None; 3];
                for (jump, &pointer) in pointers.iter().enumerate().filter(|&(_, &pointer)| pointer != 0) {
                    let name = StreamName::AirNormal { normal, jump: jump as u8 };
                    *streams.get_mut(jump)? = Some(loader.stream(name, pointer)?);
                }
                command_normals.air.push(super::AirNormal { button, strength, held, streams });
            }
        }
    }
    loader.go_on()?;

    // His effects: what his calls start, and what those become; and the
    // damage entries his own ones land with.
    let names = loader.templates.iter().filter_map(|&at| EffectName::of_address(at));
    let mut loaded_effects = super::rom_effects::of_names(rom, names.collect::<Vec<_>>(), &mut loader.own_templates)?;
    loader.damage_entries.extend(loaded_effects.lands.iter().flat_map(|&(_, hit, chip)| [hit, chip]));
    for &(_, routine, score) in &loaded_effects.scores {
        let reach = crate::hits::effect_reach(rom, routine);
        // Its routine's streams would have to load with his own.
        if !reach.streams.is_empty() {
            return None;
        }
        loader.effect_routines.insert(routine);
        loader.damage_entries.extend(reach.entries.iter().copied().chain([score]));
    }

    let mut damage = Vec::new();
    for &entry in &loader.damage_entries {
        loader.layout.damage.insert(entry, damage.len() as u16);
        loader
            .layout
            .sources
            .push(entry..entry + crate::hits::DAMAGE_ENTRY_SIZE);
        damage.push(crate::hits::read_damage(rom, entry));
    }
    // Each attack's first damage entry, in the data.
    let first = |entry: &u32| loader.layout.damage.get(entry).copied();
    for (mv, entry) in &loader.header_firsts {
        moves[*mv].damage = first(entry);
    }
    for (normal, entry) in &normal_firsts {
        command_normals.ground[*normal].header.damage = first(entry);
    }
    for (place, entry) in &loader.frame_firsts {
        let damage = first(entry);
        if let Entry::Frame(frame) =
            &mut loader.streams[usize::from(place.stream)].entries[usize::from(place.entry)]
        {
            frame.damage = damage;
        }
    }
    // What each behaviour picks, by the places its addresses loaded at.
    let picks = |reach: crate::hits::HitReach| -> Option<Picks> {
        let place = |stream: &u32| loader.layout.places.get(stream).copied();
        Some(Picks {
            damage: reach.entries.iter().map(first).collect::<Option<_>>()?,
            streams: reach.streams.iter().map(place).collect::<Option<_>>()?,
        })
    };
    let attacks: BTreeMap<AttackRoutine, Picks> = (loader.attack_routines.iter())
        .map(|&r| Some((r, picks(crate::hits::attack_reach(rom, r))?)))
        .collect::<Option<_>>()?;
    let effects = (loader.effect_routines.iter())
        .map(|&r| Some((r, picks(crate::hits::effect_reach(rom, r))?)))
        .collect::<Option<_>>()?;
    for &(name, hit, chip) in &loaded_effects.lands {
        let template = loaded_effects.templates.get_mut(&name)?;
        if let Some(OnTarget::Lands { hit: h, chip: c, .. }) = &mut template.on_target {
            (*h, *c) = (first(&hit)?, first(&chip)?);
        }
    }
    for &(name, _, score) in &loaded_effects.scores {
        let template = loaded_effects.templates.get_mut(&name)?;
        if let Some(OnTarget::Scores { score: s, .. }) = &mut template.on_target {
            *s = first(&score)?;
        }
    }
    loader.layout.sources.extend(loaded_effects.layout.sources.iter().cloned());
    loader.layout.effects = loaded_effects.layout;
    // His controls: the 1987 player handler's, which every fighter of the
    // ROM's has (ADR-0048).
    let (mut controls, control_sources) = super::Controls::of_rom(rom)?;
    if let Source::Bank { at } = source {
        controls.commands = super::bank::commands(rom, at, &controls.commands)?;
    }
    // A player's table has the normals cancels let a person cancel; the
    // CPU's own tables have none (ADR-0057).
    if person || matches!(source, Source::Bank { .. }) {
        controls.cancels = crate::rules::cancels::player_cancels();
    }
    loader.layout.sources.extend(control_sources);
    let frames = loader.layout.places.iter().filter_map(|(&address, &place)| {
        let entry = loader.streams.get(usize::from(place.stream))?.entries.get(usize::from(place.entry))?;
        matches!(entry, Entry::Frame(_)).then_some((address, place))
    });
    let balanced = super::Balanced::of(
        fighter,
        matches!(source, Source::Rom),
        frames,
        |address| loader.layout.places.get(&address).copied(),
        |address| loader.layout.damage.get(&address).copied(),
        attacks.keys().copied(),
    );
    Some(Loaded {
        data: FighterData {
            name: format!("{fighter:?}"),
            fighter: Some(fighter),
            moves,
            streams: loader.streams,
            jump_attacks,
            landing_centre,
            damage,
            reactions,
            knock_outs,
            attacks,
            effects,
            templates: loaded_effects.templates,
            animations: loaded_effects.animations,
            controls,
            throws,
            command_normals,
            balanced,
        },
        layout: loader.layout,
        given: false,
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
    /// The first damage entry of each attack that can hit, by its header's
    /// move or its frame's place.
    header_firsts: Vec<(usize, u32)>,
    frame_firsts: Vec<(Place, u32)>,
    templates: BTreeSet<u32>,
    made_to_hit: BTreeSet<u32>,
    goes_on: u16,
    /// The behaviours his attacks and projectiles have, for their picks.
    attack_routines: BTreeSet<AttackRoutine>,
    effect_routines: BTreeSet<EffectRoutine>,
    /// His own effects' templates, by their place: `EffectName::Own`'s
    /// number.
    own_templates: Vec<u32>,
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
            header_firsts: Vec::new(),
            frame_firsts: Vec::new(),
            templates: BTreeSet::new(),
            made_to_hit: crate::balanced_roster::frames_made_to_hit().collect(),
            goes_on: 0,
            attack_routines: BTreeSet::new(),
            effect_routines: BTreeSet::new(),
            own_templates: Vec::new(),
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
                Entry::Call { .. } | Entry::Own(_) | Entry::GoTo(_) => CALL_SIZE,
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
            CALL if super::bank::holds(rom.long(at + TARGET)) => {
                let parameter = rom.byte(at + crate::fighters::layout::PARAMETER);
                (self.bank_call(rom.long(at + TARGET), parameter)?, Some(at + CALL_SIZE))
            }
            CALL => {
                let parameter = rom.byte(at + crate::fighters::layout::PARAMETER);
                let Some(routine) = StreamRoutine::of_address(rom.long(at + TARGET)) else {
                    // The fight notes the bytes where it comes to them.
                    self.layout.unnamed_calls.insert(at, (rom.long(at + TARGET), parameter));
                    return Some((Entry::End, None));
                };
                let reach = calls::reach(rom, routine, at);
                self.pending.extend(reach.streams);
                for template in reach.templates {
                    self.template(template);
                }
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
                if let Some(first) = self.attack(at, frame.flags, frame.attack) {
                    self.frame_firsts.push((place, first));
                }
                (Entry::Frame(frame), Some(at + frame::SIZE))
            }
        })
    }

    /// A call of a bank table's to its routine record at `record`: one of
    /// his own (ADR-0049), or the top of a jump, whose attacks the jumps'
    /// tables name. None for a record the loader does not know.
    fn bank_call(&mut self, record: u32, parameter: u8) -> Option<Entry> {
        use super::bank::*;
        let rom = self.rom;
        let sound = rom.byte(record + 1);
        let effect = |loader: &mut Self, n: u32| own_effect(&mut loader.own_templates, rom.long(record + 4 + 4 * n));
        let call = match rom.byte(record) {
            ROUTINE_PROJECTILE => OwnCall::Spawn { effect: effect(self, 0), sound },
            ROUTINE_PROJECTILE_BY_STRENGTH => OwnCall::SpawnByStrength { effects: [0, 1, 2].map(|n| effect(self, n)), sound },
            ROUTINE_TELEPORT => OwnCall::Teleport { gap: rom.word(record + 2) },
            ROUTINE_POSE_ORIGIN => OwnCall::Shift { down: rom.word(record + 2) as i16, sound },
            ROUTINE_THROW_ARC => OwnCall::ThrowArc,
            ROUTINE_THROW_SLAM => OwnCall::ThrowSlam,
            ROUTINE_THROW_GET_UP => OwnCall::ThrowGetUp,
            // Either fighter's top of a jump runs a given fighter's own
            // jump attacks.
            ROUTINE_JUMP_APEX => return Some(Entry::Call { routine: StreamRoutine::RyuJumpTop, parameter }),
            _ => return None,
        };
        Some(Entry::Own(call))
    }

    /// What an attack that can hit reaches: its damage entries, and where
    /// it goes back to when guarded. Its first damage entry, which the
    /// routine picks for the outer box at the lightest strength.
    fn attack(&mut self, record: u32, flags: u8, attack: Option<AttackRoutine>) -> Option<u32> {
        let hits = FrameFlags(flags).has(FrameFlags::CAN_HIT) || self.made_to_hit.contains(&record);
        let (true, Some(routine)) = (hits, attack) else {
            return None;
        };
        self.attack_routines.insert(routine);
        let reach = crate::hits::attack_reach(self.rom, routine);
        let first = reach.entries.iter().min().copied();
        self.damage_entries.extend(reach.entries);
        self.pending.extend(reach.streams);
        first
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
                self.effect_routines.insert(routine);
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
        damage: None,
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
        damage: None,
        stream,
    };
    (header, filler)
}
