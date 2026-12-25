//! Slot 3. In the attract mode it draws the copyright and blinks INSERT
//! COIN; in a one-player game it watches for the other player's start
//! button. Each has a place it goes on from ([`WatchPlaces`]), which the
//! original keeps in RAM as a code address.

use super::layout::text;
use super::state::{GameMode, Scene, SceneKind};
use crate::canonical::{canonical_enum, canonical_struct};
use crate::display::{erase_block, text_block};
use crate::fighter::Bus;
use crate::scheduler::state::Mode;
use crate::tasks::{Io, Yield};

/// Where slot 3 goes on: in the attract mode, and in a game. Neither has a
/// place before slot 3's task first runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WatchPlaces {
    pub(crate) prompt: Option<Prompt>,
    pub(crate) join: Option<Join>,
}

canonical_struct!(WatchPlaces, "WatchPlaces.v1", { prompt, join });

/// Where the prompt goes on. The program's own code stores only these three
/// addresses (0x3f37c to 0x3f414).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "seam"), allow(dead_code))]
pub(crate) enum Prompt {
    /// INSERT COIN to be drawn anew.
    Start = 0x3f3be,
    /// It is shown.
    Shown = 0x3f3d8,
    /// It is erased.
    Erased = 0x3f402,
}

/// Where the watch for a second player goes on. The program's own code
/// stores only these four addresses (0x3f384 to 0x3f4d6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "seam"), allow(dead_code))]
pub(crate) enum Join {
    /// No one-player fight.
    Start = 0x3f41e,
    /// No credit.
    Credit = 0x3f454,
    /// Waiting for the start button.
    Button = 0x3f47e,
    /// The second player is joining.
    Joined = 0x3f4c6,
}

canonical_enum!(Prompt, "Prompt.v1"; Start => 0, Shown => 1, Erased => 2);
canonical_enum!(Join, "Join.v1"; Start => 0, Credit => 1, Button => 2, Joined => 3);

impl Prompt {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) const ALL: [Prompt; 3] = [Prompt::Start, Prompt::Shown, Prompt::Erased];
}

impl Join {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) const ALL: [Join; 4] = [Join::Start, Join::Credit, Join::Button, Join::Joined];
}

/// The frames INSERT COIN is shown, and erased, for.
const PROMPT_FRAMES: u16 = 20;

/// The start buttons in the system port (active low).
pub(super) const P1_START: u16 = 1;
pub(super) const P2_START: u16 = 2;

/// Both places at their starts, as slot 3's task begins.
pub(crate) fn begin(bus: &mut Bus) {
    bus.game.watch = WatchPlaces {
        prompt: Some(Prompt::Start),
        join: Some(Join::Start),
    };
}

/// One frame of slot 3. `count` is the register both halves keep across
/// the sleep: the prompt's frames left, or the start button waited for.
///
/// ROM: maincpu 0x3f388..0x3f4de (pass 2)
pub(crate) fn run(bus: &mut Bus, io: &Io, count: &mut u16) -> Yield {
    let went_on = match bus.game.system.mode {
        Mode::Attract => prompt(bus, count),
        Mode::Game => watch(bus, io, count),
        Mode::Service => Some(()),
    };
    if went_on.is_none() {
        // The original would go on at address 0.
        bus.note(0);
        return Yield::Halt;
    }
    Yield::Sleep(1)
}

/// The attract mode's frame. `None` without a place to go on from, which
/// never happens: [`begin`] gives it one.
fn prompt(bus: &mut Bus, left: &mut u16) -> Option<()> {
    text_block(bus, text::COPYRIGHT);
    bus.game.watch.join = Some(Join::Start);
    let place = bus.game.watch.prompt?;
    if place != Prompt::Start {
        *left = left.wrapping_sub(1);
        if *left != 0 {
            return Some(());
        }
    }
    if place == Prompt::Shown {
        erase_block(bus, text::INSERT_COIN);
        bus.game.watch.prompt = Some(Prompt::Erased);
    } else {
        text_block(bus, text::INSERT_COIN);
        bus.game.watch.prompt = Some(Prompt::Shown);
    }
    *left = PROMPT_FRAMES;
    Some(())
}

/// A game's frame: the second player joins with a credit, their start
/// button, and a stage below the buy-in setting's. `None` as [`prompt`]'s.
fn watch(bus: &mut Bus, io: &Io, button: &mut u16) -> Option<()> {
    bus.game.watch.prompt = Some(Prompt::Start);
    let place = bus.game.watch.join?;
    let next = next_place(bus, io, button, place);
    bus.game.watch.join = Some(next);
    Some(())
}

/// Where the watch at `place` goes on from in the next frame.
fn next_place(bus: &mut Bus, io: &Io, button: &mut u16, mut place: Join) -> Join {
    let fighting = bus.game.play.scene == Scene::FIGHT;
    if place == Join::Start {
        if !fighting {
            return Join::Start;
        }
        *button = match bus.game.play.mode {
            GameMode::P1VsCpu => P2_START,
            GameMode::P2VsCpu => P1_START,
            _ => return Join::Start,
        };
        place = Join::Credit;
    }
    if place == Join::Credit {
        if bus.game.inputs.credits.number() == 0 {
            return if fighting { Join::Credit } else { Join::Start };
        }
        place = Join::Button;
    }
    if place == Join::Joined {
        // The fight clears the bit once it has shown the challenger.
        let joining = bus.game.play.scene.kind == SceneKind::Join;
        return if joining { Join::Joined } else { Join::Start };
    }
    if !fighting {
        return Join::Start;
    }
    if io.system & *button != 0 {
        return Join::Button;
    }
    // The comparison is signed, kept deliberately; both are small.
    if bus.game.settings.buy_ins_before as i8 <= bus.game.play.stage as i8 {
        return Join::Start;
    }
    bus.game.play.scene = Scene::JOIN;
    bus.game.inputs.take_credit();
    Join::Joined
}
