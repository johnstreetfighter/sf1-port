//! Whether the engine knows a ROM: every routine its records can call has a
//! name (ADR-0040). A ROM is checked when it loads, before any fight, by a
//! walk of everything a fight and the screens around it can run:
//!
//! - every move of Ryu's and Ken's tables and of each CPU fighter's, and
//!   each frame of its stream, through every call and jump in it;
//! - the streams the calls go on with: the jumps' attacks, Geki's places,
//!   the CPU's deeds (each answer and attack of every row of every
//!   opponent, for every country a game can start in), and an attack's
//!   recoil when guarded;
//! - the reactions and knock-outs of every damage entry a reached hit can
//!   take, for every fighter;
//! - every effect those make, the screens' (the planes, the breaking
//!   stages, the name entry, the game over) and the projectiles', each
//!   entry of its animation, and the animations of broken blocks;
//! - each output of the service mode's output test.
//!
//! A frame names its attack routine only where it can hit: the ROM's flags
//! say so, or the balanced roster makes it. An effect names its routines
//! only for what it collides with.

use crate::balanced_roster;
use crate::display::effects::{self, HITS_TARGET, MEETS_ATTACKS, MEETS_PROJECTILES};
use crate::display::state::template;
use crate::fighters::calls;
use crate::hits::HitReach;
use crate::fighters::layout::{
    frame, CALL, CALL_SIZE, CPU_MOVE_COUNT, END, GO_TO, HEADER_FLAGS, HEADER_HIT_FUNCTION,
    HEADER_STREAM, JOE_MOVES, KEN_MOVES, MOVE_SIZE, PLAYER_MOVE_COUNT, RYU_MOVES, TARGET,
};
use crate::fighters::values::{FrameFlags, Move};
use crate::rom::Rom;
use crate::routines::{
    AnimationRoutine, AttackRoutine, EffectRoutine, MeetingRoutine, OutputRoutine, Routine,
    StreamRoutine,
};
use std::collections::BTreeSet;

/// A header of the 1987 ROM's that nothing starts: Joe's crouch. Its stream
/// begins six bytes before his move 4's, so its frames are that stream's
/// bytes read out of line, one of them with the flag of a frame that can
/// hit. Only a player's stick starts a crouch, and no table of Joe's
/// chooses one; the walk checks that before it leaves the header out.
const UNUSED_HEADER: u32 = JOE_MOVES + Move::CROUCH.0 as u32 * MOVE_SIZE;

/// Whether no table of Joe's chooses his crouch, so nothing starts it.
pub(crate) fn joes_crouch_unstarted(rom: Rom<'_>) -> bool {
    !crate::opponent::moves_started(rom, JOE_MOVES).contains(&Move::CROUCH.0)
}

/// A record of the ROM that calls bytes no routine has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnknownCall {
    /// The frame, header, stream entry, effect template or output test
    /// entry.
    pub record: u32,
    /// The bytes it names in the routine's place; for a fighter's effect
    /// template that does not load as his typed data (ADR-0047), the
    /// template's own address.
    pub address: u32,
}

/// A ROM the engine knows: what the walk reached.
#[derive(Debug)]
pub struct Known {
    reached: BTreeSet<(&'static str, u32)>,
}

impl Known {
    /// The routines no record the walk reached calls, by family and name:
    /// `AttackRoutine::Birdie7`.
    pub fn unreached(&self) -> Vec<String> {
        let mut names = Vec::new();
        self.unreached_of::<AttackRoutine>(&mut names);
        self.unreached_of::<EffectRoutine>(&mut names);
        self.unreached_of::<MeetingRoutine>(&mut names);
        self.unreached_of::<StreamRoutine>(&mut names);
        self.unreached_of::<AnimationRoutine>(&mut names);
        self.unreached_of::<OutputRoutine>(&mut names);
        names
    }

    fn unreached_of<R: Routine>(&self, names: &mut Vec<String>) {
        names.extend(
            R::ALL
                .iter()
                .filter(|routine| !self.reached.contains(&(R::FAMILY, routine.address())))
                .map(|routine| format!("{}::{routine:?}", R::FAMILY)),
        );
    }
}

/// Every damage entry a hit the walk reached can take, whoever's.
pub(crate) fn damage_entries(rom: &[u8]) -> BTreeSet<u32> {
    let mut walk = Walk::new(Rom(rom));
    walk.run();
    walk.damage_entries_seen
}

/// Check that every routine the ROM's records can call has a name: the
/// walk's reach, or each record that calls bytes no name maps.
pub fn check(rom: &[u8]) -> Result<Known, Vec<UnknownCall>> {
    let mut walk = Walk::new(Rom(rom));
    walk.run();
    if walk.unknown.is_empty() {
        Ok(Known {
            reached: walk.reached,
        })
    } else {
        Err(walk.unknown.into_iter().collect())
    }
}

struct Walk<'a> {
    rom: Rom<'a>,
    streams: Vec<u32>,
    templates: Vec<u32>,
    animations: Vec<u32>,
    /// Damage entries whose reactions are still to walk.
    entries: Vec<u32>,
    /// What the walk has been through: stream entries, templates and
    /// animation entries.
    entries_seen: BTreeSet<u32>,
    templates_seen: BTreeSet<u32>,
    animation_seen: BTreeSet<u32>,
    damage_entries_seen: BTreeSet<u32>,
    made_to_hit: BTreeSet<u32>,
    /// The header left out, if nothing starts it.
    unused_header: Option<u32>,
    reached: BTreeSet<(&'static str, u32)>,
    unknown: BTreeSet<UnknownCall>,
}

impl<'a> Walk<'a> {
    fn new(rom: Rom<'a>) -> Self {
        Walk {
            rom,
            streams: crate::opponent::deed_streams(rom),
            templates: [
                crate::flow::templates(rom),
                crate::display::plane_templates(rom),
                crate::hits::PROJECTILE_EFFECTS.to_vec(),
            ]
            .concat(),
            animations: Vec::new(),
            entries: Vec::new(),
            entries_seen: BTreeSet::new(),
            templates_seen: BTreeSet::new(),
            animation_seen: BTreeSet::new(),
            damage_entries_seen: BTreeSet::new(),
            made_to_hit: balanced_roster::frames_made_to_hit().collect(),
            unused_header: joes_crouch_unstarted(rom).then_some(UNUSED_HEADER),
            reached: BTreeSet::new(),
            unknown: BTreeSet::new(),
        }
    }

    fn run(&mut self) {
        for (entry, address) in crate::service::outputs::routines(self.rom) {
            self.name::<OutputRoutine>(entry, address);
        }
        let cpu_tables: BTreeSet<u32> = crate::opponent::move_tables(self.rom).into_iter().collect();
        let tables = [(RYU_MOVES, PLAYER_MOVE_COUNT), (KEN_MOVES, PLAYER_MOVE_COUNT)]
            .into_iter()
            .chain(cpu_tables.into_iter().map(|table| (table, CPU_MOVE_COUNT)));
        for (table, moves) in tables {
            for header in (0..moves).map(|mv| table + mv * MOVE_SIZE) {
                self.header(header);
            }
        }
        // Each part can find more of the others: go round until none does.
        loop {
            if let Some(stream) = self.streams.pop() {
                self.stream(stream);
            } else if let Some(template) = self.templates.pop() {
                self.template(template);
            } else if let Some(animation) = self.animations.pop() {
                self.animation(animation);
            } else if !self.entries.is_empty() {
                let entries = std::mem::take(&mut self.entries);
                self.streams.extend(crate::hits::reaction_streams(self.rom, &entries));
            } else {
                return;
            }
        }
    }

    fn take(&mut self, reach: HitReach) {
        self.templates.extend(reach.templates);
        self.streams.extend(reach.streams);
        self.animations.extend(reach.animations);
        let new: Vec<u32> = reach
            .entries
            .into_iter()
            .filter(|&entry| self.damage_entries_seen.insert(entry))
            .collect();
        self.entries.extend(new);
    }

    /// The routine of this family at `address`, which `record` calls.
    fn name<R: Routine>(&mut self, record: u32, address: u32) -> Option<R> {
        let routine = R::of_address(address);
        match routine {
            Some(_) => {
                self.reached.insert((R::FAMILY, address));
            }
            None => {
                self.unknown.insert(UnknownCall { record, address });
            }
        }
        routine
    }

    fn header(&mut self, header: u32) {
        let stream = self.rom.long(header + HEADER_STREAM);
        if stream == 0 || Some(header) == self.unused_header {
            return;
        }
        let flags = FrameFlags(self.rom.byte(header + HEADER_FLAGS));
        self.attack(header, flags, header + HEADER_HIT_FUNCTION);
        self.streams.push(stream);
    }

    fn attack(&mut self, record: u32, flags: FrameFlags, hit_function: u32) {
        if !flags.has(FrameFlags::CAN_HIT) && !self.made_to_hit.contains(&record) {
            return;
        }
        let Some(routine) = self.name::<AttackRoutine>(record, self.rom.long(hit_function)) else {
            return;
        };
        self.take(crate::hits::attack_reach(self.rom, routine));
    }

    fn stream(&mut self, mut entry: u32) {
        while self.entries_seen.insert(entry) {
            match self.rom.byte(entry) {
                CALL => {
                    let address = self.rom.long(entry + TARGET);
                    let Some(routine) = self.name::<StreamRoutine>(entry, address) else {
                        return;
                    };
                    let reach = calls::reach(self.rom, routine, entry);
                    self.streams.extend(reach.streams);
                    self.templates.extend(reach.templates);
                    if !reach.goes_on {
                        return;
                    }
                    entry += CALL_SIZE;
                }
                GO_TO => entry = self.rom.long(entry + TARGET),
                END => return,
                _ => {
                    let flags = FrameFlags(self.rom.byte(entry + frame::FLAGS));
                    self.attack(entry, flags, entry + frame::HIT_FUNCTION);
                    entry += frame::SIZE;
                }
            }
        }
    }

    fn template(&mut self, template: u32) {
        if self.templates_seen.contains(&template) {
            return;
        }
        // A fighter's effect is walked as the fight takes it: typed.
        if let Some(name) = crate::fighter_data::EffectName::of_address(template) {
            match crate::fighter_data::load_effects(self.rom, [name], &mut Vec::new()) {
                Some(loaded) => return self.typed_effects(&loaded),
                // One the typed loader refuses is refused here too, by its
                // template, as the fighter would not load.
                None => {
                    self.unknown.insert(UnknownCall { record: template, address: template });
                }
            }
        }
        self.templates_seen.insert(template);
        let collides = self.rom.byte(template + template::COLLIDES);
        let rom = self.rom;
        let handler = |offset| rom.long(template + offset);
        for (bit, offset) in [(HITS_TARGET, template::ON_TARGET), (MEETS_ATTACKS, template::ON_ATTACK)] {
            if collides & bit == 0 {
                continue;
            }
            if let Some(routine) = self.name::<EffectRoutine>(template, handler(offset)) {
                self.take(crate::hits::effect_reach(self.rom, routine));
            }
        }
        if collides & MEETS_PROJECTILES != 0 {
            self.name::<MeetingRoutine>(template, handler(template::ON_PROJECTILE));
        }
        self.animation(self.rom.long(template + template::STREAM));
    }

    /// A fighter's effects, typed (ADR-0047): each template's routines for
    /// what it collides with, and each call of each animation, by the
    /// record that names it.
    fn typed_effects(&mut self, loaded: &crate::fighter_data::LoadedEffects) {
        let layout = &loaded.layout;
        let mut templates: Vec<_> = layout.templates.iter().map(|(&at, &(name, bytes))| (at, name, bytes)).collect();
        templates.sort();
        for (at, name, bytes) in templates {
            if !self.templates_seen.insert(at) {
                continue;
            }
            let collides = loaded.templates[&name].collides;
            for (bit, bytes) in [(HITS_TARGET, bytes[0]), (MEETS_ATTACKS, bytes[1])] {
                if collides & bit == 0 {
                    continue;
                }
                if let Some(routine) = self.name::<EffectRoutine>(at, bytes) {
                    self.take(crate::hits::effect_reach(self.rom, routine));
                }
            }
            if collides & MEETS_PROJECTILES != 0 {
                self.name::<MeetingRoutine>(at, bytes[2]);
            }
        }
        let mut calls: Vec<(u32, u32)> = layout.places.iter().filter_map(|(&at, place)| {
            let entry = loaded.animations[usize::from(place.animation)].entries[usize::from(place.entry)];
            match entry {
                crate::fighter_data::EffectEntry::Call { routine, .. } => Some((at, routine.address())),
                _ => layout.unnamed_calls.get(&at).map(|&(bytes, _)| (at, bytes)),
            }
        }).collect();
        calls.sort();
        for (at, bytes) in calls {
            self.animation_seen.insert(at);
            self.name::<AnimationRoutine>(at, bytes);
        }
    }

    /// An effect's animation. Each of its calls goes on to the next entry.
    fn animation(&mut self, mut entry: u32) {
        while self.animation_seen.insert(entry) {
            match self.rom.byte(entry) {
                effects::CALL => {
                    let address = self.rom.long(entry + effects::ENTRY_ADDRESS);
                    if self.name::<AnimationRoutine>(entry, address).is_none() {
                        return;
                    }
                    entry += effects::CALL_BYTES;
                }
                effects::JUMP => entry = self.rom.long(entry + effects::ENTRY_ADDRESS),
                effects::END => return,
                _ => entry += effects::FRAME_BYTES,
            }
        }
    }
}
