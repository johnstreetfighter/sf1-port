//! Where a fighter may stand: out of the other's body, and on the screen.

use super::state::{FighterSlot, Reach};
use super::values::Action;
use crate::fighter::Bus;
use crate::flow::state::Scene;

/// The scene of the bonus stage with a narrower floor.
const NARROW_SCENE: Scene = Scene::BONUS_FIGHT;

/// Where the body must stay, down.
const TOP: u16 = 0x10;
const BOTTOM: u16 = 0xe8;
/// Where it must stay across, left and right, facing right or left; and in
/// the narrow scene.
const EDGES: [(u16, u16); 2] = [(0x60, 0x180), (0x80, 0x1a0)];
const NARROW_EDGES: [(u16, u16); 2] = [(0xb0, 0x150), (0xb0, 0x16e)];

impl Bus<'_> {
    /// Push the fighter out of the other's body, across, if the two are at
    /// one height.
    ///
    /// Kept deliberately: the upper body's reach up and the lower one's
    /// reach down are added, where the reaches towards each other would be
    /// meant; and the other is taken to face the other way, whichever way
    /// it does.
    ///
    /// ROM: maincpu 0x43d7c..0x43e82 (pass 2)
    pub(crate) fn push_apart(&mut self, me: FighterSlot, other: FighterSlot) {
        if self.rules_bodies_pass(me, other) {
            return;
        }
        let (mine, theirs) = (self.fighter(me), self.fighter(other));
        let (my_y, other_y) = (mine.centre_y(), theirs.centre_y());
        let (upper, lower) = if other_y >= my_y {
            (mine, theirs)
        } else {
            (theirs, mine)
        };
        if my_y.abs_diff(other_y) >= u16::from(lower.reach.down) + u16::from(upper.reach.up) {
            return;
        }
        let (my_x, other_x) = (mine.centre_x(), theirs.centre_x());
        let on_the_right = my_x as i16 > other_x as i16;
        let width = if on_the_right == mine.faces_left() {
            u16::from(mine.reach.front) + u16::from(theirs.reach.front)
        } else {
            u16::from(mine.reach.back) + u16::from(theirs.reach.back)
        };
        let apart = if on_the_right {
            my_x.wrapping_sub(other_x)
        } else {
            other_x.wrapping_sub(my_x)
        };
        if apart as i16 >= width as i16 {
            return;
        }
        let push = width.wrapping_sub(apart);
        let push = if on_the_right {
            push
        } else {
            push.wrapping_neg()
        };
        self.fighter_mut(me).shift_x(push);
    }

    /// Keep a fighter thrown by a hit on the screen, up and down. At its
    /// edge the frame's steps end.
    ///
    /// ROM: maincpu 0x43c18..0x43c82 (pass 2)
    pub(crate) fn clamp_y(&mut self, me: FighterSlot) {
        let fighter = self.fighter_mut(me);
        if !Action::THROWN.contains(&fighter.action) {
            return;
        }
        let middle = fighter.centre_y();
        let top = middle.wrapping_sub(u16::from(fighter.reach.up));
        let bottom = middle.wrapping_add(u16::from(fighter.reach.down));
        let by = if top < TOP {
            TOP - top
        } else if bottom > BOTTOM {
            BOTTOM.wrapping_sub(bottom)
        } else {
            return;
        };
        fighter.repeats = 0;
        (fighter.y_step, fighter.x_step) = (0, 0);
        fighter.shift_y(by);
    }

    /// Keep a fighter on the screen, left and right. At its edge the
    /// frame's step is asked of the camera instead.
    ///
    /// ROM: maincpu 0x43c9a..0x43d64 (pass 2)
    pub(crate) fn clamp_x(&mut self, me: FighterSlot) {
        let edges = if self.game.play.scene == NARROW_SCENE {
            NARROW_EDGES
        } else {
            EDGES
        };
        let fighter = self.fighter_mut(me);
        let faces_left = fighter.faces_left();
        let (left_edge, right_edge) = edges[usize::from(faces_left)];
        let Reach { front, back, .. } = fighter.reach;
        let (to_left, to_right) = if faces_left {
            (front, back)
        } else {
            (back, front)
        };
        let middle = fighter.centre_x();
        let left = middle.wrapping_sub(u16::from(to_left));
        let right = middle.wrapping_add(u16::from(to_right));
        let by = if right > right_edge {
            right_edge.wrapping_sub(right)
        } else if left < left_edge {
            left_edge - left
        } else {
            return;
        };
        fighter.scroll_request = fighter.x_step;
        fighter.shift_x(by);
        let step = fighter.x_step;
        self.rules_pushed_off_the_end(me, by as i16, step);
    }
}
