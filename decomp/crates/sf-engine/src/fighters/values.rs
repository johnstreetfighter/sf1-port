//! What a fighter's fields say. Each type keeps the original's byte, whose
//! values and bits have names here.

use crate::canonical::{Canonical, CanonicalHasher};

/// A type for a byte of the original's.
macro_rules! byte {
    ($(#[$doc:meta])* $visible:vis $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        $visible struct $name($visible u8);

        impl Canonical for $name {
            fn encode(&self, out: &mut CanonicalHasher) {
                self.0.encode(out);
            }
        }
    };
}

/// The same for one whose bits each say something.
macro_rules! bits {
    ($(#[$doc:meta])* $name:ident) => {
        byte!($(#[$doc])* pub(crate) $name);

        impl $name {
            /// Whether any of these bits is set.
            pub(crate) const fn has(self, any: Self) -> bool {
                self.0 & any.0 != 0
            }

            /// These bits as well.
            pub(crate) const fn with(self, bits: Self) -> Self {
                $name(self.0 | bits.0)
            }

            pub(crate) const fn without(self, bits: Self) -> Self {
                $name(self.0 & !bits.0)
            }
        }
    };
}

byte! {
    /// How far a fighter's move has come, or that it is down for good.
    pub(crate) State
}

impl State {
    pub(crate) const NONE: State = State(0);
    pub(crate) const BEGUN: State = State(1);
    pub(crate) const RUNNING: State = State(2);
    pub(crate) const KNOCKED_OUT: State = State(8);

    /// Down for good, by its bit, as the original asks in one place.
    pub(crate) const fn has_knocked_out_bit(self) -> bool {
        self.0 & Self::KNOCKED_OUT.0 != 0
    }
}

bits! {
    /// What a fighter does: whether it is in a move, attacks, is hit or
    /// guards, and its body's posture.
    Action
}

impl Action {
    pub(crate) const NONE: Action = Action(0);
    /// In a move.
    pub(crate) const BUSY: Action = Action(0x80);
    pub(crate) const ATTACKING: Action = Action(0x40);
    /// Guarding, as well as a posture.
    pub(crate) const GUARDING: Action = Action(0x20);
    pub(crate) const HIT: Action = Action(8);

    /// The postures; none is standing. An attack made standing has
    /// [`Action::FALLING`].
    pub(crate) const LOW: Action = Action(4);
    pub(crate) const FALLING: Action = Action(2);
    pub(crate) const RISING: Action = Action(1);
    const POSTURES: Action = Action(7);

    /// A jump, and one with an attack.
    pub(crate) const JUMP: Action = Self::BUSY.with(Self::RISING);
    pub(crate) const JUMP_ATTACK: Action = Self::JUMP.with(Self::ATTACKING);
    /// An attack made standing, and one crouching.
    pub(crate) const HIGH_ATTACK: Action = Self::BUSY.with(Self::ATTACKING).with(Self::FALLING);
    pub(crate) const LOW_ATTACK: Action = Self::BUSY.with(Self::ATTACKING).with(Self::LOW);
    /// The two guards.
    pub(crate) const STANDING_GUARD: Action = Self::GUARDING.with(Self::FALLING);
    pub(crate) const CROUCHING_GUARD: Action = Self::GUARDING.with(Self::LOW);
    /// Thrown back by a hit, up and down.
    pub(crate) const THROWN: [Action; 2] = [
        Self::BUSY.with(Self::HIT).with(Self::RISING),
        Self::BUSY.with(Self::HIT).with(Self::FALLING),
    ];

    pub(crate) const fn posture(self) -> Action {
        self.only(Self::POSTURES)
    }

    /// These bits alone.
    pub(crate) const fn only(self, bits: Action) -> Action {
        Action(self.0 & bits.0)
    }
}

byte! {
    /// A fighter's move: its place in the player's table of them, or, of the
    /// reactions to a hit, one in the tables of those.
    pub Move
}

impl Move {
    pub const ENTER: Move = Move(0);
    pub const STANCE: Move = Move(1);
    pub const WALK_FORWARD: Move = Move(2);
    pub const WALK_BACK: Move = Move(3);
    pub const GUARD: Move = Move(4);
    pub const CROUCH: Move = Move(5);
    pub const CROUCH_FORWARD: Move = Move(6);
    pub const CROUCH_BACK: Move = Move(7);
    pub const LOW_GUARD: Move = Move(8);
    pub const JUMP_UP: Move = Move(9);
    pub const JUMP_FORWARD: Move = Move(0xa);
    pub const JUMP_BACK: Move = Move(0xb);
    pub const VICTORY: Move = Move(0xc);
    /// The first of the attacks, Ryu's and Ken's light punch.
    pub const FIRST_ATTACK: Move = Move(0xd);
    /// Ryu's and Ken's specials.
    pub const SHORYUKEN: Move = Move(0x19);
    pub const HADOKEN: Move = Move(0x1a);
    pub const TATSUMAKI: Move = Move(0x1b);
    /// The attacks of a jump, from the punch of one straight up on.
    pub const PUNCH_JUMPING_UP: Move = Move(0x20);
    const LAST_JUMP_ATTACK: Move = Move(0x26);

    pub(crate) fn is_walk(self) -> bool {
        matches!(self, Self::WALK_FORWARD | Self::WALK_BACK)
    }

    /// One of the three jumps, with no attack yet.
    pub(crate) fn is_jump(self) -> bool {
        (Self::JUMP_UP..=Self::JUMP_BACK).contains(&self)
    }

    pub(crate) fn is_jump_attack(self) -> bool {
        (Self::PUNCH_JUMPING_UP..=Self::LAST_JUMP_ATTACK).contains(&self)
    }

    /// Either guard.
    pub(crate) fn is_guard(self) -> bool {
        matches!(self, Self::GUARD | Self::LOW_GUARD)
    }

    /// The two specials that leave the ground.
    pub(crate) fn is_rising_special(self) -> bool {
        matches!(self, Self::SHORYUKEN | Self::TATSUMAKI)
    }

    /// Whether any of these bits of its number is set, as the original asks
    /// of it in two places.
    pub(crate) const fn has_bits(self, bits: u8) -> bool {
        self.0 & bits != 0
    }

    /// The move after it in the table.
    pub(crate) const fn next(self) -> Move {
        Move(self.0.wrapping_add(1))
    }
}

bits! {
    /// What a frame says of the hits, and which fighter is drawn on top.
    FrameFlags
}

impl FrameFlags {
    /// The attack can hit.
    pub(crate) const CAN_HIT: FrameFlags = FrameFlags(0x80);
    /// The two fighters are to swap their places: for the one in the first,
    /// or in the second.
    pub(crate) const SWAP_FIRST: FrameFlags = FrameFlags(0x10);
    pub(crate) const SWAP_SECOND: FrameFlags = FrameFlags(0x20);
    pub(crate) const SWAP: FrameFlags = Self::SWAP_FIRST.with(Self::SWAP_SECOND);
    /// Nothing hits the fighter.
    pub(crate) const SAFE: FrameFlags = FrameFlags(8);
    pub(crate) const NONE: FrameFlags = FrameFlags(0);
}

bits! {
    /// Which way a fighter faces, and whether the turn is still to be made.
    Facing
}

impl Facing {
    pub(crate) const RIGHT: Facing = Facing(2);
    pub(crate) const LEFT: Facing = Facing(4);
    /// Still to turn.
    pub(crate) const TURN: Facing = Facing(1);
}
