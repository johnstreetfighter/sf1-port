//! What a hit does: the points, the health, and the move the fighter that
//! is hit goes into, all by the hit's damage entry.

use crate::display::{decimal, hud};
use crate::fighter_data::{At, Damage, TournamentFighter};
use crate::fighter::Bus;
use crate::fighters::player::{Player, PlayerId};
use crate::fighters::state::{FighterSlot, LastHit};
use crate::fighters::values::{Action, Move, State};
use crate::flow::layout::FULL_CELLS;
use crate::flow::numbers;
use crate::rom::Rom;
use crate::rules::Struck;
use crate::scheduler::state::Mode;
use std::collections::BTreeSet;

/// A damage entry, by offset: its points (where they are in [`POINTS`]),
/// the quarters of health it takes, and the moves the fighter goes into,
/// if it has health left and if not: standing, crouching, in a jump.
pub(super) mod entry {
    pub(in crate::hits) const POINTS: u32 = 0;
    pub(in crate::hits) const DAMAGE: u32 = 1;
    pub(in crate::hits) const REACTIONS: u32 = 2;
    pub(in crate::hits) const KNOCK_OUTS: u32 = 5;
}
pub(crate) const ENTRY_SIZE: u32 = 8;
/// How much further on the entry of a hit in the inner box is, and those
/// of the next strength.
pub(super) const INNER_HIT: u32 = ENTRY_SIZE;
pub(super) const STRENGTH_ENTRIES: i32 = 2 * ENTRY_SIZE as i32;

/// The scores a hit can add, of seven digits.
const POINTS: u32 = 0x146d6;
const POINT_DIGITS: usize = 7;

/// The text column's tiles of a cell of the health bar, by the quarters
/// left of it, from none.
const HEALTH_TILES: u32 = 0x3c0a6;
const TEXT: u32 = 0x80_0000;

/// The moves a hit starts, from these numbers on, and their records: the
/// stream's low word, the action, the sound.
pub(super) const FIRST_REACTION: Move = Move(0x30);
pub(crate) const FIRST_KNOCK_OUT: Move = Move(0x40);
const RECORD_SIZE: i32 = 4;
const RECORD_ACTION: u32 = 2;
const RECORD_SOUND: u32 = 3;
/// The records, the reactions' and the knock-outs': Ryu's and Ken's, and
/// the numbers of the opponents' tables that point to
/// one for each of the CPU's fighters.
const RYU_RECORDS: [u32; 2] = [0x44662, 0x446ca];
const KEN_RECORDS: [u32; 2] = [0x4473a, 0x4479c];
const CPU_RECORDS: [u32; 2] = [13, 14];

/// The sounds of the landing from a hit in the air, and of the fall.
const THROWN_SOUND: u8 = 0x19;
const FALL_SOUND: u8 = 9;

impl Bus<'_> {
    /// A hit of a player's: the points, the damage, the reaction, a new
    /// top score, the spark.
    pub(super) fn land(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
        spark: u32,
        entry: u32,
        guarded: bool,
    ) {
        self.score_hit(me, entry);
        let quarters = self.entry_damage(me, entry, guarded);
        self.damage(me, quarters, guarded);
        self.react(me, other, entry, if guarded { Struck::Chip } else { Struck::Melee });
        numbers::check_top_score(self, self.player_of(me));
        self.spawn_effect(me, spark);
    }

    pub(super) fn score_hit(&mut self, me: FighterSlot, entry: u32) {
        let points = self.damage_entry(me, entry).points;
        self.score_points(me, points);
    }

    /// Score the points at `points` in the table, and draw the score.
    pub(crate) fn score_points(&mut self, me: FighterSlot, points: u8) {
        self.add_score(me, points);
        hud::draw_player_score(self, self.player_of(me));
    }

    /// Add the score at `points` in the table to that of the fighter's
    /// player, but not in the attract mode's demo.
    ///
    /// ROM: maincpu 0x3b9f0..0x3ba0e (pass 2)
    pub(crate) fn add_score(&mut self, me: FighterSlot, points: u8) {
        if self.game.system.mode == Mode::Attract {
            return;
        }
        let points: [u8; POINT_DIGITS] = self.digits(POINTS + points as u32);
        let id = self.player_of(me);
        decimal::add(&mut self.player_mut(id).score[..POINT_DIGITS], &points);
    }

    /// Take `quarters` of health from the opponent of the fighter `me`,
    /// down to none, and draw what is left.
    ///
    /// ROM: maincpu 0x3c034..0x3c0a6 (pass 2)
    pub(crate) fn damage(&mut self, me: FighterSlot, quarters: u8, guarded: bool) {
        let target = self.opponent_of(me);
        // What a guarded special takes: the original's can knock out, kept
        // deliberately (the fix is `balanced_roster`, without `chip_death`).
        let quarters = if guarded {
            self.rules_guarded_damage(target, quarters)
        } else {
            self.rules_hit_damage(target, quarters)
        };
        self.player_mut(target).health.take(quarters);
        if self.on_the_hud(target) {
            self.draw_health(target);
        }
    }

    /// Draw the cell of the health bar that is partly left, and the empty
    /// ones after it.
    fn draw_health(&mut self, player: PlayerId) {
        let Player {
            health, health_bar, ..
        } = *self.player(player);
        let bar = TEXT + u32::from(health_bar);
        let empty = self.rw(HEALTH_TILES);
        self.ww(
            bar + 2 * u32::from(health.cells),
            self.rw(HEALTH_TILES + 2 * u32::from(health.quarters)),
        );
        for cell in health.cells + 1..=FULL_CELLS {
            self.ww(bar + 2 * cell as u32, empty);
        }
    }

    pub(crate) fn has_health(&self, player: PlayerId) -> bool {
        self.player(player).health.points() != 0
    }

    /// The fighter `other` is hit by `me`: it turns to it and goes into
    /// the move the damage entry has for its posture, or falls if it has
    /// no health left. What it was doing is cut short.
    ///
    /// Kept deliberately, in the reaction streams (the fix is
    /// `true_combos`): a reaction is safe from a hit and runs to its end, so
    /// no attack can follow while it lasts.
    ///
    /// ROM: maincpu 0x4451a..0x44860 (pass 2)
    pub(super) fn react(&mut self, me: FighterSlot, other: FighterSlot, entry: u32, struck: Struck) {
        let damage = self.damage_entry(me, entry);
        self.react_with(me, other, damage, struck);
    }

    /// The same with the damage entry itself, as a fighter's own
    /// projectile has it (ADR-0049).
    pub(super) fn react_with(&mut self, me: FighterSlot, other: FighterSlot, damage: Damage, struck: Struck) {
        self.turn_to(other, me);
        let hit = self.fighter(other);
        self.game.fighters.last_hit = LastHit {
            code: hit.cells[0].code,
            mv: hit.mv,
            action: hit.action,
        };
        let player = self.player_of(other);
        self.rules_flight_ends(player);
        let falls = !self.has_health(player);
        let numbers = if falls { damage.knock_outs } else { damage.reactions };
        let number = numbers[self.posture(other)];
        let (stream, action, sound) = self.reaction(player, falls, number);
        let action = Action(action);
        self.fighter_mut(other).mv = Move(number);
        self.fighter_mut(other).stream = stream;
        self.fighter_mut(other).action = action;
        if falls {
            self.fighter_mut(other).state = State::KNOCKED_OUT;
            self.fighter_mut(other).landing_sound = FALL_SOUND;
        } else {
            self.fighter_mut(other).state = State::RUNNING;
            if action.has(Action::RISING) {
                self.fighter_mut(other).landing_sound = THROWN_SOUND;
            }
        }
        self.queue_sound(u16::from(sound));
        self.cut_short(other);
        self.rules_hit_reacts(me, other, struck);
    }

    /// The stream, the action and the sound of the player's move `number`
    /// that a hit starts, from the typed data of the fighter the player
    /// plays, on either side. Where that fighter has none, the ROM's
    /// records, which the original keys by side ([`Self::records`]): a
    /// person's Ryu's or Ken's, the CPU's the fighter it plays. The CPU's
    /// wait ends either way.
    fn reaction(&mut self, player: PlayerId, falls: bool, number: u8) -> (At, u8, u8) {
        let loaded = self.loaded_moves(self.player(player).moves);
        let records = self.records(player, falls);
        if let Some(loaded) = loaded {
            let reactions = if falls { &loaded.data.knock_outs } else { &loaded.data.reactions };
            if let Some(reaction) = reactions.get(&number) {
                return (loaded.at(reaction.stream), reaction.action, reaction.sound);
            }
        }
        let first = if falls { FIRST_KNOCK_OUT } else { FIRST_REACTION };
        let record = record_of(records, number, first);
        if loaded.is_some() {
            self.note(record);
        }
        (
            At::Rom(record_stream(self.rw(record), player.is_person())),
            self.rb(record + RECORD_ACTION),
            self.rb(record + RECORD_SOUND),
        )
    }

    /// Which of an entry's three moves the fighter goes into.
    fn posture(&self, fighter: FighterSlot) -> usize {
        match self.fighter(fighter).action.posture() {
            Action::LOW => 1,
            Action::RISING => 2,
            _ => 0,
        }
    }

    /// Where the records of a player's reactions, or knock-outs, are. The
    /// CPU's wait ends.
    fn records(&mut self, player: PlayerId, falls: bool) -> u32 {
        let falls = falls as usize;
        if !player.is_person() {
            self.game.players.range.wait = 0;
            return self.opponent_table(CPU_RECORDS[falls]);
        }
        if self.kens_side(player) {
            KEN_RECORDS[falls]
        } else {
            RYU_RECORDS[falls]
        }
    }

    /// Hold the pose the fighter has for two frames more at the most, and
    /// go on to the new stream. If the hold is over already, it is the
    /// steps left that are cut to two, kept deliberately.
    fn cut_short(&mut self, fighter: FighterSlot) {
        const MOST: u8 = 2;
        self.fighter_mut(fighter).hold = 0;
        let hold = self.fighter(fighter).hold_left;
        if hold != 0 {
            self.fighter_mut(fighter).repeats = 0;
            self.fighter_mut(fighter).hold_left = hold.min(MOST);
        } else {
            let fighter = self.fighter_mut(fighter);
            fighter.repeats = fighter.repeats.min(MOST);
        }
    }
}

/// The postures a damage entry has a move for: standing, crouching, in a
/// jump.
const POSTURES: u32 = 3;

/// The record of move `number` in a table of records from move `first`.
fn record_of(records: u32, number: u8, first: Move) -> u32 {
    records.wrapping_add_signed((i32::from(number) - i32::from(first.0)) * RECORD_SIZE)
}

/// A record's stream, from its word. A player's word is signed, the
/// CPU's is not, kept deliberately: every player's stream is low enough
/// for either.
fn record_stream(word: u16, person: bool) -> u32 {
    if person {
        word as i16 as u32
    } else {
        u32::from(word)
    }
}

/// The moves these damage entries start, with health left and with none.
pub(crate) fn reaction_numbers(rom: Rom<'_>, entries: &[u32]) -> [BTreeSet<u8>; 2] {
    let numbers = |moves: u32| -> BTreeSet<u8> {
        entries
            .iter()
            .flat_map(|&entry| (0..POSTURES).map(move |posture| rom.byte(entry + moves + posture)))
            .collect()
    };
    [numbers(entry::REACTIONS), numbers(entry::KNOCK_OUTS)]
}

/// The damage entry at `entry`, for the loader of typed fighters.
pub(crate) fn read_damage(rom: Rom<'_>, entry: u32) -> crate::fighter_data::Damage {
    let three = |at: u32| [0, 1, 2].map(|posture| rom.byte(entry + at + posture));
    crate::fighter_data::Damage {
        points: rom.byte(entry + entry::POINTS),
        damage: rom.byte(entry + entry::DAMAGE),
        reactions: three(entry::REACTIONS),
        knock_outs: three(entry::KNOCK_OUTS),
    }
}

/// Where a fighter's records of reactions and of knock-outs are: Ryu's
/// and Ken's own, or the numbers of the CPU's tables of them.
pub(crate) fn records_of(fighter: TournamentFighter) -> [u32; 2] {
    match fighter {
        TournamentFighter::Ryu => RYU_RECORDS,
        TournamentFighter::Ken => KEN_RECORDS,
        _ => CPU_RECORDS,
    }
}

/// A fighter's record of the move `number`, a reaction's or a
/// knock-out's, from its table of them at `records`: its stream, its
/// action and its sound, as [`Bus::react`] reads them, and the record's
/// bytes.
pub(crate) fn record(
    rom: Rom<'_>,
    records: u32,
    person: bool,
    falls: bool,
    number: u8,
) -> ((u32, u8, u8), std::ops::Range<u32>) {
    let first = if falls { FIRST_KNOCK_OUT } else { FIRST_REACTION };
    let record = record_of(records, number, first);
    let read = (
        record_stream(rom.word(record), person),
        rom.byte(record + RECORD_ACTION),
        rom.byte(record + RECORD_SOUND),
    );
    (read, record..record + RECORD_SIZE as u32)
}

/// The streams the reactions and knock-outs of these damage entries go on
/// with, for every fighter, for the check at load ([`crate::known`]). It
/// goes with [`Bus::react`].
pub(crate) fn reaction_streams(rom: Rom<'_>, entries: &[u32]) -> Vec<u32> {
    let [reactions, knock_outs] = reaction_numbers(rom, entries);
    let kinds = [(reactions, FIRST_REACTION), (knock_outs, FIRST_KNOCK_OUT)];
    let mut streams = Vec::new();
    for (falls, (numbers, first)) in kinds.iter().enumerate() {
        let players = [RYU_RECORDS[falls], KEN_RECORDS[falls]].map(|records| (records, true));
        let cpu = crate::opponent::tables_numbered(rom, CPU_RECORDS[falls])
            .into_iter()
            .map(|records| (records, false));
        for (records, person) in players.into_iter().chain(cpu) {
            streams.extend(numbers.iter().map(|&number| {
                record_stream(rom.word(record_of(records, number, *first)), person)
            }));
        }
    }
    streams
}
