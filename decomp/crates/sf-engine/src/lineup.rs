//! A fight of more than two fighters (ADR-0043). The 1987 fight has two,
//! each one the other's opponent for the round. A line-up seats a third:
//! each of the three players has a fighter, a side and a driver, and the
//! fighters on a side fight those on the other. Without a line-up the
//! fight is the 1987 one, and nothing here is read.

use crate::canonical::{canonical_enum, canonical_struct};
use crate::direct::{Driver, Side};
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::FrameFlags;
use crate::opponent::range::RangeRoll;

canonical_enum!(Side, "Side.v1"; Left => 0, Right => 1);
canonical_enum!(Driver, "Driver.v1"; Person => 0, Cpu => 1);

impl Side {
    pub(crate) const BOTH: [Side; 2] = [Side::Left, Side::Right];

    pub(crate) fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// Who is on which side, and who drives each, by the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lineup {
    pub(crate) sides: [Side; 3],
    pub(crate) drivers: [Driver; 3],
    /// The range rolls of P1's and P2's fighters when the CPU drives them.
    /// The CPU's own player keeps its roll, as in 1987.
    pub(crate) ranges: [RangeRoll; 2],
}

canonical_struct!(Lineup, "Lineup.v1", { sides, drivers, ranges });

impl Lineup {
    pub(crate) fn side(&self, id: PlayerId) -> Side {
        self.sides[id.index()]
    }

    pub(crate) fn driver(&self, id: PlayerId) -> Driver {
        self.drivers[id.index()]
    }

    /// The first player of `side`: his fighter has the side's health bar,
    /// name and round markers. The others have none.
    pub(crate) fn lead(&self, side: Side) -> PlayerId {
        self.on(side).next().expect("a fighter on each side")
    }

    /// The leads, the left side's first.
    pub(crate) fn leads(&self) -> [PlayerId; 2] {
        Side::BOTH.map(|side| self.lead(side))
    }

    /// The players on `side`, in their order.
    pub(crate) fn on(&self, side: Side) -> impl Iterator<Item = PlayerId> + '_ {
        PlayerId::ALL.into_iter().filter(move |&id| self.side(id) == side)
    }
}

impl crate::fighter::Bus<'_> {
    /// The player's place in the options' counts and the rules' state: one
    /// for each side of the screen, the CPU sharing P2's, as sf1-decomp has
    /// it; in a line-up, where P2 and the CPU fight at once, one each.
    pub(crate) fn place_of(&self, id: PlayerId) -> usize {
        match self.game.lineup {
            Some(_) => id.index(),
            None => usize::from(id != PlayerId::P1),
        }
    }

    /// The players whose fighters the HUD and the camera follow, the left
    /// one first: the mode's two, or a line-up's leads.
    pub(crate) fn sides(&self) -> [PlayerId; 2] {
        match self.game.lineup {
            Some(lineup) => lineup.leads(),
            None => crate::flow::layout::players(self.game.play.mode),
        }
    }

    /// Whether the player has a place on the HUD: in a line-up only the
    /// leads do.
    pub(crate) fn on_the_hud(&self, id: PlayerId) -> bool {
        self.game.lineup.is_none_or(|l| l.lead(l.side(id)) == id)
    }

    /// A frame of a line-up's inputs: each opponent chosen, then each
    /// fighter driven by his person or by the CPU.
    pub(crate) fn drive_lineup(&mut self, lineup: Lineup) {
        self.choose_opponents();
        for id in PlayerId::ALL {
            match lineup.driver(id) {
                Driver::Person => self.input_handler(id),
                Driver::Cpu => self.drive_as_cpu(id),
            }
        }
    }

    /// The CPU drives the player `id`'s fighter. For a person's it uses that
    /// player's range roll, in the CPU's place for the frame. A fighter it
    /// drives that is down is at the rules' named point too.
    fn drive_as_cpu(&mut self, id: PlayerId) {
        if self.fighter(self.fighter_of(id)).is_knocked_out() {
            self.rules_knocked_out(id);
        }
        if id == PlayerId::Cpu {
            return self.cpu_decide();
        }
        self.trade_range(id);
        self.decide_for(id);
        self.trade_range(id);
    }

    fn trade_range(&mut self, id: PlayerId) {
        let game = &mut *self.game;
        let lineup = game.lineup.as_mut().expect("a line-up");
        std::mem::swap(&mut lineup.ranges[id.index()], &mut game.players.range);
    }

    /// Each fighter's opponent is the nearest on the other side still
    /// standing, unless a rule holds him to the one he has. With none
    /// standing he keeps the last.
    fn choose_opponents(&mut self) {
        for id in PlayerId::ALL {
            let me = self.fighter_of(id);
            if self.rules_opponent_held(me) {
                continue;
            }
            if let Some(&other) = self.standing_opponents(me).first() {
                self.aim(me, other);
            }
        }
    }

    /// The fighters on the other side from `me`, the nearest first.
    pub(crate) fn opponents(&self, me: FighterSlot) -> Vec<FighterSlot> {
        let lineup = self.game.lineup.expect("a line-up");
        let side = lineup.side(self.player_of(me)).other();
        let x = self.fighter(me).centre_x();
        let mut them: Vec<FighterSlot> = lineup.on(side).map(|id| self.fighter_of(id)).collect();
        them.sort_by_key(|&o| self.fighter(o).centre_x().abs_diff(x));
        them
    }

    fn standing_opponents(&self, me: FighterSlot) -> Vec<FighterSlot> {
        let mut them = self.opponents(me);
        them.retain(|&o| !self.fighter(o).is_knocked_out());
        them
    }

    /// Make `other` the opponent of `me`: whom he faces, and whom the 1987
    /// routines he runs take the other to be.
    pub(crate) fn aim(&mut self, me: FighterSlot, other: FighterSlot) {
        let (id, theirs) = (self.player_of(me), self.player_of(other));
        self.fighter_mut(me).opponent = Some(theirs);
        self.player_mut(id).other_fighter = Some(other);
    }

    /// The fighter `me` against the other, or in a line-up against each on
    /// the other side, the nearest first: a frame that can hit hits each it
    /// touches, and no more once the frame is over (ADR-0043).
    pub(crate) fn strike_others(&mut self, me: FighterSlot, other: FighterSlot) {
        if self.game.lineup.is_none() {
            return self.strike(me, other);
        }
        let can_hit = self.fighter(me).flags.has(FrameFlags::CAN_HIT);
        if !can_hit {
            return;
        }
        let mut struck = false;
        for target in self.opponents(me) {
            let flags = &mut self.fighter_mut(me).flags;
            *flags = flags.with(FrameFlags::CAN_HIT);
            self.aim(me, target);
            self.strike(me, target);
            struck |= !self.fighter(me).flags.has(FrameFlags::CAN_HIT);
        }
        // He goes on facing the nearest still standing.
        if let Some(&nearest) = self.standing_opponents(me).first() {
            self.aim(me, nearest);
        }
        if struck {
            let flags = &mut self.fighter_mut(me).flags;
            *flags = flags.without(FrameFlags::CAN_HIT);
        }
    }

    /// Out of the other's body, or in a line-up out of each on the other
    /// side's: a side's own fighters pass through each other.
    pub(crate) fn push_out(&mut self, me: FighterSlot, other: FighterSlot) {
        if self.game.lineup.is_none() {
            return self.push_apart(me, other);
        }
        for them in self.opponents(me) {
            self.push_apart(me, them);
        }
    }

    /// Whether every fighter of `side` is down: the side is out of the
    /// round.
    pub(crate) fn side_is_out(&self, lineup: Lineup, side: Side) -> bool {
        lineup.on(side).all(|id| self.fighter(self.fighter_of(id)).is_knocked_out())
    }

    /// Whether a side is out, which ends the round as a knock-out ends the
    /// 1987 one.
    pub(crate) fn a_side_is_out(&self, lineup: Lineup) -> bool {
        Side::BOTH.into_iter().any(|side| self.side_is_out(lineup, side))
    }

    /// The health a side has left, all its fighters'.
    pub(crate) fn side_health(&self, lineup: Lineup, side: Side) -> u32 {
        lineup.on(side).map(|id| u32::from(self.player(id).health.points())).sum()
    }
}
