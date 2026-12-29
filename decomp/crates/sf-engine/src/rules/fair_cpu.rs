//! The fair CPU (`OptionalFixes::fair_cpu_and_sagat_scaling`): the CPU sees
//! a player's attack only once it has been on for the reaction delay
//! (`OptionalFixes::cpu_reaction_delay`); Thailand's two are scaled by the
//! difficulty; and Retsu's kick, which has no guard, can be guarded.

use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Move};
use crate::opponent::state::{Deed, CHANGE, READ};

/// The last country, Thailand, and the fight in it that is Adon's; the
/// other is Sagat's.
const THAILAND: u8 = 4;
const ADON: u8 = 0;

/// By the difficulty: how many of the 16 rolls change the CPU's range, for
/// Adon and for Sagat; how many see the player's attack; and how many frames
/// longer it waits after a hit, and after an answer.
const RANGE_CHANGES: [[usize; 4]; 2] = [[4, 8, 12, 16], [3, 6, 10, 14]];
const READS: [usize; 4] = [2, 5, 8, 12];
const WAITS_AFTER_HIT: [u8; 4] = [6, 3, 1, 0];
const WAITS_AFTER_ANSWER: [u8; 4] = [8, 4, 2, 0];
/// By the difficulty, how many of each four special attacks are a plain one
/// instead.
const PLAIN_OF_FOUR: [usize; 4] = [3, 2, 1, 0];
/// A roll that neither changes the range nor sees an attack.
const KEEP: u8 = 0x20;
const NO_READ: u8 = 0x40;

/// The special attacks there are fewer of, by their moves: Adon's leap and
/// Jaguar Kick; Sagat's combination, Tiger Knee and Tiger Shot.
const ADON_SPECIALS: [Move; 2] = [Move(0x20), Move(0x21)];
const SAGAT_SPECIALS: [Move; 3] = [Move(0x19), Move(0x23), Move(0x24)];
/// The plain ones in their place, in turn: a standing punch and a standing
/// kick, each a stream and its move.
const ADON_PLAIN: [(u32, Move); 2] = [(0x132dc, Move(0x0d)), (0x1336c, Move(0x0f))];
const SAGAT_PLAIN: [(u32, Move); 2] = [(0x13ec0, Move(0x0d)), (0x14030, Move(0x15))];

impl Bus<'_> {
    /// Count the frames the fighter has been in his attack.
    pub(super) fn count_attack_frames(&mut self, me: FighterSlot) {
        if !self.fixes.fair_cpu_and_sagat_scaling {
            return;
        }
        let slot = self.place_of(self.player_of(me));
        let attacks = self.fighter(me).action.has(Action::ATTACKING);
        let frames = &mut self.rules.attack_frames[slot];
        *frames = if attacks { frames.saturating_add(1) } else { 0 };
    }

    /// A new move's attack is counted from its start.
    pub(super) fn forget_attack_frames(&mut self, id: PlayerId) {
        if self.fixes.fair_cpu_and_sagat_scaling {
            self.rules.attack_frames[self.place_of(id)] = 0;
        }
    }

    /// Whether the player's attack has been on for as long as the CPU takes
    /// to see it; without the rule, it sees it at once.
    pub(super) fn has_had_time_to_react(&self, other: FighterSlot) -> bool {
        if !self.fixes.fair_cpu_and_sagat_scaling {
            return true;
        }
        let slot = self.place_of(self.player_of(other));
        self.rules.attack_frames[slot] >= self.fixes.cpu_reaction_delay
    }

    /// Whether the fighter guards an attack of the CPU's that has no guard,
    /// Retsu's kick.
    pub(super) fn guards_the_unguarded(&self, other: FighterSlot) -> bool {
        self.fixes.fair_cpu_and_sagat_scaling && self.is_guarding(other)
    }

    /// Thailand's two by the difficulty: the easier it is, the less they
    /// change their range, see the player's attacks and use their specials,
    /// and the longer they wait.
    pub(super) fn scale_thailand(&mut self) {
        if !self.fixes.fair_cpu_and_sagat_scaling || self.game.play.stage != THAILAND {
            return;
        }
        let level = usize::from(self.game.settings.difficulty).min(READS.len() - 1);
        let adon = self.game.play.fight == ADON;
        let tables = &mut self.game.opponent;
        let changes = RANGE_CHANGES[usize::from(!adon)][level];
        tables.range_changes = std::array::from_fn(|i| if i < changes { CHANGE } else { KEEP });
        tables.reads = std::array::from_fn(|i| if i < READS[level] { READ } else { NO_READ });
        for choice in &mut tables.moves_when_hit {
            choice.wait = choice.wait.saturating_add(WAITS_AFTER_HIT[level]);
        }
        let answers = tables
            .high_answers
            .iter_mut()
            .chain(&mut tables.low_answers);
        for answer in answers.filter(|answer| answer.action != Action::JUMP) {
            let wait = &mut answer.miss_sound_or_wait;
            *wait = wait.saturating_add(WAITS_AFTER_ANSWER[level]);
        }
        let (specials, plain) = if adon {
            (&ADON_SPECIALS[..], ADON_PLAIN)
        } else {
            (&SAGAT_SPECIALS[..], SAGAT_PLAIN)
        };
        let attacks = tables.attacks.as_flattened_mut().as_flattened_mut();
        for (i, attack) in attacks.iter_mut().enumerate() {
            if i % 4 < PLAIN_OF_FOUR[level] && specials.contains(&attack.mv) {
                let (stream, mv) = plain[i % 2];
                *attack = Deed {
                    stream,
                    action: Action::HIGH_ATTACK,
                    mv,
                    miss_sound_or_wait: 0,
                    landing_sound: 0,
                };
            }
        }
    }
}
