//! A fighter's file (ADR-0045): his typed data as JSON, under a format tag,
//! read back as the same data. The engine reads and writes the text; where
//! the file lives is the host's. A file whose places or damage entries name
//! nothing the fighter has is refused, naming the record, so the fight never
//! meets one.

use super::{EffectEntry, EffectName, EffectPlace, Entry, FighterData, OwnCall, Place, MOST_COMMANDS};
use crate::display::effects::{HITS_TARGET, MEETS_ATTACKS, MEETS_PROJECTILES};
use crate::routines::AnimationRoutine;
use serde::{Deserialize, Serialize};

/// The format a fighter's file is written in. A file under any other tag
/// is refused.
pub const FORMAT: &str = "fighter.v1";

#[derive(Serialize, Deserialize)]
struct File<T> {
    format: String,
    fighter: T,
}

/// Why a file was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// It is not JSON in a fighter file's shape.
    NotAFighter(String),
    /// It is a fighter file under another format.
    Format(String),
    /// A record names a place or a damage entry the fighter does not have.
    Missing(String),
    /// An effect the fight cannot play as it is written (ADR-0047).
    Unplayable(String),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileError::NotAFighter(why) => write!(f, "not a fighter file: {why}"),
            FileError::Format(format) => {
                write!(f, "a fighter file in format {format}, not {FORMAT}")
            }
            FileError::Missing(what) => write!(f, "{what}, which is not there"),
            FileError::Unplayable(what) => write!(f, "{what}, which the fight cannot play"),
        }
    }
}

impl std::error::Error for FileError {}

impl FighterData {
    /// The fighter as his file's text.
    pub fn to_file(&self) -> String {
        let file = File {
            format: FORMAT.to_string(),
            fighter: self,
        };
        serde_json::to_string_pretty(&file).expect("a fighter's data is always JSON")
    }

    /// The fighter a file's text holds, checked: every place and damage
    /// entry it names is his.
    pub fn from_file(text: &str) -> Result<FighterData, FileError> {
        let tag: File<serde::de::IgnoredAny> =
            serde_json::from_str(text).map_err(|e| FileError::NotAFighter(e.to_string()))?;
        if tag.format != FORMAT {
            return Err(FileError::Format(tag.format));
        }
        let file: File<FighterData> =
            serde_json::from_str(text).map_err(|e| FileError::NotAFighter(e.to_string()))?;
        file.fighter.check()?;
        Ok(file.fighter)
    }

    /// Every place and damage entry the data names is in it.
    fn check(&self) -> Result<(), FileError> {
        let place = |place: Place, record: &dyn Fn() -> String| {
            let there = self
                .streams
                .get(usize::from(place.stream))
                .is_some_and(|s| usize::from(place.entry) < s.entries.len());
            if there {
                Ok(())
            } else {
                Err(FileError::Missing(format!(
                    "{}: stream {}, entry {}",
                    record(),
                    place.stream,
                    place.entry
                )))
            }
        };
        let damage = |entry: u16, record: &dyn Fn() -> String| {
            if usize::from(entry) < self.damage.len() {
                Ok(())
            } else {
                Err(FileError::Missing(format!("{}: damage {entry}", record())))
            }
        };
        let throws = self.throws.iter().flat_map(|t| [("his throw", t.throw), ("his being thrown", t.thrown)]);
        let moves = self.moves.iter().enumerate().map(|(n, &header)| (format!("move {n}"), header));
        let normals = self.command_normals.ground.iter().enumerate();
        let normals = normals.map(|(n, normal)| (format!("ground command normal {n}"), normal.header));
        for (name, header) in moves.chain(throws.map(|(name, header)| (name.to_owned(), header))).chain(normals) {
            let record = || name.clone();
            if let Some(stream) = header.stream {
                place(stream, &record)?;
            }
            if let Some(entry) = header.damage {
                damage(entry, &record)?;
            }
        }
        for (s, stream) in self.streams.iter().enumerate() {
            for (e, entry) in stream.entries.iter().enumerate() {
                let record = || format!("stream {s} ({:?}), entry {e}", stream.name);
                match entry {
                    Entry::GoTo(to) => place(*to, &record)?,
                    Entry::Frame(frame) => {
                        if let Some(entry) = frame.damage {
                            damage(entry, &record)?;
                        }
                    }
                    Entry::Own(call) => {
                        let named: &[EffectName] = match call {
                            OwnCall::Spawn { effect, .. } => std::slice::from_ref(effect),
                            OwnCall::SpawnByStrength { effects, .. } => effects,
                            OwnCall::Teleport { .. }
                            | OwnCall::Shift { .. }
                            | OwnCall::ThrowArc
                            | OwnCall::ThrowSlam
                            | OwnCall::ThrowGetUp => &[],
                        };
                        self.has_effects(named.iter().copied(), &record)?;
                    }
                    Entry::Call { .. } | Entry::End => {}
                }
            }
        }
        for (jump, buttons) in self.jump_attacks.iter().flatten().enumerate() {
            for (button, attack) in buttons.iter().enumerate() {
                for (strength, stream) in attack.streams.iter().enumerate() {
                    place(*stream, &|| {
                        format!(
                            "jump {jump}'s attack, button {button}, strength {}",
                            strength + 1
                        )
                    })?;
                }
            }
        }
        for (n, normal) in self.command_normals.air.iter().enumerate() {
            for (jump, stream) in normal.streams.iter().enumerate() {
                if let Some(stream) = stream {
                    place(*stream, &|| format!("air command normal {n}, jump {jump}"))?;
                }
            }
        }
        let picks = self
            .attacks
            .iter()
            .map(|(r, p)| (format!("{r:?}"), p))
            .chain(self.effects.iter().map(|(r, p)| (format!("{r:?}"), p)));
        for (routine, made) in picks {
            for (n, &entry) in made.damage.iter().enumerate() {
                damage(entry, &|| format!("{routine}'s pick {n}"))?;
            }
            for (n, &stream) in made.streams.iter().enumerate() {
                place(stream, &|| format!("{routine}'s stream {n}"))?;
            }
        }
        for (n, entry) in self.damage.iter().enumerate() {
            let reacts = entry.reactions.iter().map(|m| ("reaction", &self.reactions, m));
            let falls = entry.knock_outs.iter().map(|m| ("knock-out", &self.knock_outs, m));
            for (kind, known, number) in reacts.chain(falls) {
                if !known.contains_key(number) {
                    return Err(FileError::Missing(format!("damage {n}: {kind} {number}")));
                }
            }
        }
        for (kind, reactions) in [
            ("reaction", &self.reactions),
            ("knock-out", &self.knock_outs),
        ] {
            for (n, reaction) in reactions {
                place(reaction.stream, &|| format!("{kind} {n}"))?;
            }
        }
        self.check_effects()?;
        self.check_controls()
    }

    /// His controls (ADR-0048): no more commands than a player has
    /// trackers for, and each strength table's last step above any button,
    /// as a strength past the third has no move. A command or a table may
    /// name a move he does not have: as in 1987, it starts nothing.
    fn check_controls(&self) -> Result<(), FileError> {
        let controls = &self.controls;
        if controls.commands.len() > MOST_COMMANDS {
            return Err(FileError::Unplayable(format!(
                "{} commands: a player follows {MOST_COMMANDS}",
                controls.commands.len()
            )));
        }

        let s = &controls.strengths;
        let tables = [
            ("the standing punches", &s.standing.punch),
            ("the standing kicks", &s.standing.kick),
            ("the low punches", &s.low.punch),
            ("the low kicks", &s.low.kick),
            ("the low punches forward", &s.low_punches_forward),
            ("the low punches back", &s.low_punches_back),
        ];
        for (name, table) in tables {
            if table.from[2] <= 0xfe {
                return Err(FileError::Unplayable(format!("{name}: a strength past the third")));
            }
        }
        Ok(())
    }

    /// Each effect named is one of his templates.
    fn has_effects(&self, mut names: impl Iterator<Item = EffectName>, record: &dyn Fn() -> String) -> Result<(), FileError> {
        match names.find(|name| !self.templates.contains_key(name)) {
            Some(name) => Err(FileError::Missing(format!("{}: effect {name}", record()))),
            None => Ok(()),
        }
    }

    /// His effects (ADR-0047): each template's animation is there, and a
    /// routine for each thing it collides with; each animation ends or
    /// jumps, a jump goes to a frame, and no call is the ranking's, whose
    /// streams are the ROM's.
    fn check_effects(&self) -> Result<(), FileError> {
        let entry = |place: EffectPlace| {
            self.animations.get(usize::from(place.animation))?.entries.get(usize::from(place.entry))
        };
        let missing = |record: String, place: EffectPlace| {
            FileError::Missing(format!("{record}: animation {}, entry {}", place.animation, place.entry))
        };
        for (name, template) in &self.templates {
            let record = || format!("effect {name:?}");
            entry(template.animation).ok_or_else(|| missing(record(), template.animation))?;
            let collides = [
                (HITS_TARGET, template.on_target.is_some(), "the target"),
                (MEETS_ATTACKS, template.on_attack.is_some(), "an attack"),
                (MEETS_PROJECTILES, template.on_projectile.is_some(), "a projectile"),
            ];
            for (bit, handled, what) in collides {
                if template.collides & bit != 0 && !handled {
                    return Err(FileError::Unplayable(format!("{}: it collides with {what} and does nothing there", record())));
                }
            }
            // What his own handlers become, and the damage they land
            // (ADR-0049), are his.
            self.has_effects(template.becomes(), &record)?;
            if let Some(entry) = template.damage_places().into_iter().find(|&entry| usize::from(entry) >= self.damage.len()) {
                return Err(FileError::Missing(format!("{}: damage {entry}", record())));
            }
        }
        for (a, animation) in self.animations.iter().enumerate() {
            for (e, at) in animation.entries.iter().enumerate() {
                let record = || format!("animation {a}, entry {e}");
                match at {
                    EffectEntry::GoTo(to) => match entry(*to) {
                        Some(EffectEntry::Frame(_)) => {}
                        Some(_) => return Err(FileError::Unplayable(format!("{}: it jumps to an entry that is not a frame", record()))),
                        None => return Err(missing(record(), *to)),
                    },
                    EffectEntry::Call { routine: AnimationRoutine::MoveCursor | AnimationRoutine::ChooseLetter, .. } => {
                        return Err(FileError::Unplayable(format!("{}: the ranking's call", record())));
                    }
                    EffectEntry::Call { routine: AnimationRoutine::LoopStart, .. } => {
                        let next = EffectPlace { animation: a as u16, entry: e as u16 + 1 };
                        if !matches!(entry(next), Some(EffectEntry::Frame(_))) {
                            return Err(FileError::Unplayable(format!("{}: its loop does not start at a frame", record())));
                        }
                    }
                    EffectEntry::Frame(_) | EffectEntry::Call { .. } | EffectEntry::End => {}
                }
            }
            if !matches!(animation.entries.last(), Some(EffectEntry::End | EffectEntry::GoTo(_))) {
                return Err(FileError::Unplayable(format!("animation {a}: it runs past its last entry")));
            }
        }
        Ok(())
    }
}
