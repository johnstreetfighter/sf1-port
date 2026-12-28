//! The camera. A fighter at the screen's edge asks for a scroll; the
//! camera follows, and the other fighter is moved back by as much.

use super::add_fg_scroll;
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::{FighterSlot, Reach};
use crate::fighters::values::Facing;

/// How far the camera goes along a stage.
const CAMERA_END: u16 = 0x180;
/// Where the body's edges must stay, on the left and on the right, facing
/// right or left.
const LEFT_EDGES: [u16; 2] = [0x60, 0x80];
const RIGHT_EDGES: [u16; 2] = [0x180, 0x1a0];

impl Bus<'_> {
    /// Follow the fighters' requests. Opposite ones cancel. Of two the
    /// same way the camera takes the greater, and the fighter who asked
    /// for less is moved back by the difference.
    ///
    /// ROM: maincpu 0x4392c..0x43aa8 (pass 2)
    pub fn resolve_camera(&mut self) {
        let sides = self.sides();
        if self.game.lineup.is_some() {
            // In a line-up the camera follows the leads; the others'
            // requests are dropped (ADR-0043).
            for id in PlayerId::ALL.into_iter().filter(|id| !sides.contains(id)) {
                let other = self.fighter_of(id);
                self.fighter_mut(other).scroll_request = 0;
            }
        }
        let fighters = sides.map(|p| self.fighter_of(p));
        let asked =
            fighters.map(|f| i16::from(std::mem::take(&mut self.fighter_mut(f).scroll_request)));
        if asked == [0, 0] || asked[0] * asked[1] < 0 {
            return;
        }
        let (follows, scroll, other) = if asked[1].abs() >= asked[0].abs() {
            (fighters[0], asked[1], asked[0])
        } else {
            (fighters[1], asked[0], asked[1])
        };
        // Only the stage's end stops the camera here, kept deliberately:
        // the original's test for its start takes 0 away, which never
        // borrows. A place before the start wraps to one past the end.
        if self.game.view.camera.wrapping_add_signed(scroll) > CAMERA_END {
            return;
        }
        self.fighter_mut(follows).scroll_request = (scroll - other) as i8;
        let scroll = self.camera_room(follows, scroll as u16);
        if scroll == 0 {
            return;
        }
        self.game.view.camera = self.game.view.camera.wrapping_add(scroll);
        add_fg_scroll(self, scroll);
        let fighter = self.fighter_mut(follows);
        let back = std::mem::take(&mut fighter.scroll_request);
        fighter.shift_x((back as u16).wrapping_neg());
        self.shift_effects_x(scroll.wrapping_neg());
    }

    /// Cut a scroll short so that `fighter`, moved back by its request,
    /// stays on the screen; the request is cut by as much. To the left the
    /// original looks where the scroll would take the fighter, not the
    /// request, kept deliberately.
    ///
    /// ROM: maincpu 0x43aa8..0x43b56 (pass 2)
    pub(crate) fn camera_room(&mut self, fighter: FighterSlot, scroll: u16) -> u16 {
        let fighter = self.fighter_mut(fighter);
        let asked = fighter.scroll_request;
        let back = (asked as u16).wrapping_neg();
        let left = usize::from(fighter.facing >= Facing::LEFT);
        let Reach {
            front,
            back: behind,
            ..
        } = fighter.reach;
        // To the right and to the left, facing right or left.
        let reaches = [front, behind].map(u16::from);
        let centre = fighter.centre_x();
        let over = if (back as i16) < 0 {
            let edge = centre.wrapping_add(scroll).wrapping_sub(reaches[1 - left]);
            if edge >= LEFT_EDGES[left] {
                return scroll;
            }
            edge.wrapping_sub(LEFT_EDGES[left])
        } else {
            let edge = reaches[left].wrapping_add(centre.wrapping_add(back));
            if edge <= RIGHT_EDGES[left] {
                return scroll;
            }
            edge - RIGHT_EDGES[left]
        };
        fighter.scroll_request = asked.wrapping_add(over as i8);
        scroll.wrapping_add(over)
    }
}
