//! The round: the fight's own loop, and a second player breaking into it.

use super::layout::{sound, text};
use super::state::{Event, GameMode, Scene};
use super::{objects, pause, request, sleep, stage, Flow, Next};
use crate::display::hud::draw_time_digits;
use crate::display::layers::drift_stage;
use crate::display::{text_block, TextWriter};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::inputs::buttons::reset_latches;
use crate::tasks::Io;

/// The challenger's screen: the frames the first text is held, those
/// between the second's letters, and those it is held.
const CHALLENGER_FRAMES: u8 = 120;
const COMES_DELAY: u8 = 3;
const COMES_FRAMES: u8 = 240;

/// ROM: maincpu 0x3ea3e..0x3ea66 (pass 2)
pub(super) fn begin(bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.scene = Scene::FIGHT;
    reset_latches(bus);
    for p in [PlayerId::P1, PlayerId::P2] {
        bus.player_mut(p).clear_strengths();
    }
    bus.rules_round_begins();
    text_block(bus, text::TIME);
    fight(bus, io)
}

/// After a frame's sleep: time over, a knock-out, or the next frame. Time
/// over comes first, kept deliberately (the fix is
/// `knockout_before_time_over`): a knock-out on the last tick is shown as
/// time over. The one knocked out has no health left, so the winner is the
/// same.
///
/// ROM: maincpu 0x3eafa..0x3eb44 (pass 2)
pub(super) fn after_frame(bus: &mut Bus, io: &Io) -> Next {
    let knocked_out = match bus.game.lineup {
        // A line-up's round ends once a side is out (ADR-0043).
        Some(lineup) => bus.a_side_is_out(lineup),
        None => FighterSlot::BOTH
            .iter()
            .any(|&f| bus.fighter(f).is_knocked_out()),
    };
    let time_over_first = !(knocked_out && bus.fixes.knockout_before_time_over);
    if bus.game.timers.time_is_up() && time_over_first {
        return pause(bus, io, Flow::TimeOverStart);
    }
    if knocked_out {
        return pause(bus, io, Flow::KoStart);
    }
    fight(bus, io)
}

/// One frame of the fight, unless a second player joins.
///
/// The original goes round without the sleep when a vblank came during the
/// frame's work (the byte it sets here is cleared by then). The engine's
/// frame never runs over, so it always sleeps.
///
/// ROM: maincpu 0x3ea66..0x3eafa (pass 2)
fn fight(bus: &mut Bus, io: &Io) -> Next {
    bus.game.system.frame_done = true;
    bus.drive_fight_inputs();
    if bus.game.play.scene == Scene::JOIN {
        bus.queue_sound(sound::STOP);
        bus.queue_sound(sound::CHALLENGER);
        text_block(bus, text::CHALLENGER);
        return sleep(CHALLENGER_FRAMES, Flow::ChallengerHold1);
    }
    drift_stage(bus);
    bus.dispatch_fighters();
    bus.run_effects();
    bus.resolve_camera();
    draw_time_digits(bus);
    pause(bus, io, Flow::FightLoop)
}

pub(super) fn announce_challenger(bus: &mut Bus) -> Next {
    let writer = TextWriter::new(bus, text::CHALLENGER_COMES, COMES_DELAY);
    type_challenger(bus, writer)
}

pub(super) fn type_challenger(bus: &mut Bus, mut writer: TextWriter) -> Next {
    match writer.run(bus) {
        Some(frames) => sleep(frames, Flow::ChallengerTyping { writer }),
        None => sleep(COMES_FRAMES, Flow::ChallengerHold2),
    }
}

pub(super) fn leave_challenger(bus: &mut Bus, io: &Io) -> Next {
    request(bus, io, Event::Wipe, Flow::ChallengerWipe)
}

/// The game goes on as a versus match, from its first round. The one-player
/// match it broke into is forgotten.
///
/// ROM: maincpu 0x423b8..0x42422 (pass 2)
pub(super) fn start_versus(bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.mode = GameMode::Versus;
    bus.game.play.round = 0;
    bus.game.play.scene = Scene::NONE;
    objects::clear_all(bus);
    stage::enter(bus, io)
}
