//! Who owns each byte of the original's RAM: the map the state moves into
//! types by (docs/typed-state-plan.md). Only tests use it.
//!
//! A byte is [`Owner::Unused`] when neither the program's code nor any
//! recording's dump gives it a value: `tests/state_round_trip.rs` checks
//! that it is 0 in every dump. A group's own spare bytes stay in its range.

/// What the bytes of a range are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The state of one group.
    Group(Group),
    /// A stack: a slot's or the supervisor's. No type holds it; a task's
    /// place is what the scheduler keeps instead.
    Stack,
    /// The slot table, whose slots are the scheduler's in part:
    /// [`owner`] tells which.
    Slots,
    /// Registers of a sleeping task's, or the supervisor routines' records
    /// of some. No type holds them, for the same reason.
    Registers,
    /// Never used.
    Unused,
}

/// A group of state, which is one part of [`crate::state::GameState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// The scheduler, the vblank's requests, the sound queue, the settings
    /// and the watch's two places.
    Scheduler,
    /// The coins, credits, sticks, buttons and random state.
    Inputs,
    /// The game, the round and its timers, and the ranking.
    Game,
    /// The players' structures, the CPU's among them.
    Players,
    /// The objects before the fighters: effects and sprites.
    Effects,
    /// The fighters, and what a frame of the fight keeps of them.
    Fighters,
    /// The tables the CPU decides by.
    Opponent,
    /// The bonus stages.
    BonusStages,
    /// The fighters' swap buffer, which the service mode keeps its state in.
    /// They never meet: the service mode starts from a reset and ends in one,
    /// and the swap leaves nothing it reads again.
    SwapBufferOrService,
}

const fn group(first: u32, end: u32, group: Group) -> (u32, u32, Owner) {
    (first, end, Owner::Group(group))
}

/// The ranges, in order: first address, end, owner.
pub const RAM: &[(u32, u32, Owner)] = &[
    group(0xff8000, 0xff8006, Group::Scheduler),
    (0xff8006, 0xff8106, Owner::Slots),
    // The supervisor routines' records.
    (0xff8106, 0xff8122, Owner::Registers),
    // The supervisor's, then slots 0 to 7's. No later slot is ever used.
    (0xff8122, 0xff8622, Owner::Stack),
    // The count of boots.
    group(0xff8622, 0xff8624, Group::Scheduler),
    (0xff8624, 0xff8632, Owner::Unused),
    // The vblank's requests.
    group(0xff8632, 0xff863a, Group::Scheduler),
    // The coin slots and the credits.
    group(0xff863a, 0xff865e, Group::Inputs),
    // The sound queue, the graphics control's copy.
    group(0xff865e, 0xff8683, Group::Scheduler),
    (0xff8683, 0xff8684, Owner::Unused),
    // The coin and the auxiliary control.
    group(0xff8684, 0xff8688, Group::Inputs),
    (0xff8688, 0xff868c, Owner::Unused),
    // The typewriter's sound.
    group(0xff868c, 0xff868e, Group::Game),
    // IN1's copy and the four button latches.
    group(0xff868e, 0xff8695, Group::Inputs),
    (0xff8695, 0xff8698, Owner::Unused),
    group(0xff8698, 0xff869d, Group::Inputs),
    (0xff869d, 0xff86a0, Owner::Unused),
    group(0xff86a0, 0xff86a5, Group::Inputs),
    (0xff86a5, 0xff86a8, Owner::Unused),
    group(0xff86a8, 0xff86ad, Group::Inputs),
    (0xff86ad, 0xff86b0, Owner::Unused),
    group(0xff86b0, 0xff8704, Group::Players),
    // The spins' counts and starts.
    group(0xff8704, 0xff8710, Group::Fighters),
    group(0xff8710, 0xff8d12, Group::SwapBufferOrService),
    // The hit.
    group(0xff8d12, 0xff8d16, Group::Fighters),
    (0xff8d16, 0xff8e16, Owner::Unused),
    // The timers, the event, the round's result, the tally.
    group(0xff8e16, 0xff8e17, Group::Game),
    (0xff8e17, 0xff8e18, Owner::Unused),
    group(0xff8e18, 0xff8e1c, Group::Game),
    // The round time's setting.
    group(0xff8e1c, 0xff8e1d, Group::Scheduler),
    (0xff8e1d, 0xff8e1e, Owner::Unused),
    group(0xff8e1e, 0xff8e37, Group::Game),
    (0xff8e37, 0xff8e38, Owner::Unused),
    group(0xff8e38, 0xff8e3f, Group::Game),
    (0xff8e3f, 0xff8e40, Owner::Unused),
    group(0xff8e40, 0xff8e49, Group::Game),
    (0xff8e49, 0xff8e4a, Owner::Unused),
    // The random state.
    group(0xff8e4a, 0xff8e52, Group::Inputs),
    // The name entry and the ranking.
    group(0xff8e52, 0xff8f0e, Group::Game),
    group(0xff8f0e, 0xff8f20, Group::BonusStages),
    // The watch's places, the difficulty switches.
    group(0xff8f20, 0xff8f29, Group::Scheduler),
    (0xff8f29, 0xff8f2a, Owner::Unused),
    // The recorded fight's place.
    group(0xff8f2a, 0xff8f2c, Group::Game),
    (0xff8f2c, 0xffc000, Owner::Unused),
    // The continuation's and the buy-in's settings.
    group(0xffc000, 0xffc002, Group::Scheduler),
    group(0xffc002, 0xffc005, Group::Game),
    // The countries' setting.
    group(0xffc005, 0xffc006, Group::Scheduler),
    group(0xffc006, 0xffc007, Group::Game),
    // The difficulty.
    group(0xffc007, 0xffc008, Group::Scheduler),
    // The game, the camera, the top score, the blinks, the opponents'
    // tables.
    group(0xffc008, 0xffc011, Group::Game),
    (0xffc011, 0xffc012, Owner::Unused),
    group(0xffc012, 0xffc058, Group::Game),
    group(0xffc058, 0xffc664, Group::Opponent),
    // The CPU's structure, as far as the scroll copies.
    group(0xffc664, 0xffc67e, Group::Players),
    (0xffc67e, 0xffc67f, Owner::Unused),
    group(0xffc67f, 0xffc680, Group::Players),
    group(0xffc680, 0xffc684, Group::Game),
    // The CPU's score and its text cell, always 0.
    group(0xffc684, 0xffc68e, Group::Players),
    (0xffc68e, 0xffe000, Owner::Unused),
    group(0xffe000, 0xffe400, Group::Effects),
    group(0xffe400, 0xfff000, Group::Fighters),
    (0xfff000, 0x1000000, Owner::Unused),
];

/// Who owns the byte at `address`, the slot table's told apart.
pub fn owner(address: u32) -> Owner {
    let range = RAM.iter().find(|r| (r.0..r.1).contains(&address));
    let &(first, _, owner) = range.expect("an address in RAM");
    match owner {
        Owner::Slots => match (address - first) % 0x10 {
            // The state, the sleep count, the entry.
            0 | 1 | 4..=7 => Owner::Group(Group::Scheduler),
            // The status register, the user stack pointer.
            2 | 3 | 8..=11 => Owner::Registers,
            _ => Owner::Unused,
        },
        owner => owner,
    }
}

#[cfg(test)]
mod tests {
    use super::{owner, Group, Owner, RAM};
    use crate::state::GameState;

    #[test]
    fn every_byte_has_one_owner() {
        // Each range starts where the one before it ends.
        let mut next = 0xff8000;
        for &(first, end, owner) in RAM {
            assert_eq!(first, next, "{owner:?}");
            assert!(end > first, "{owner:?} at {first:#x}");
            next = end;
        }
        assert_eq!(next, 0x1000000);
    }

    #[test]
    fn the_types_own_the_bytes_of_the_moved_groups() {
        let moved = [
            Group::Inputs,
            Group::Scheduler,
            Group::Game,
            Group::Players,
            Group::Effects,
            Group::Fighters,
            Group::Opponent,
            Group::BonusStages,
            Group::SwapBufferOrService,
        ]
        .map(Owner::Group);
        for address in 0xff8000..0x1000000 {
            let owned = moved.contains(&owner(address));
            assert_eq!(GameState::owns(address), owned, "{address:#x}");
        }
    }
}
