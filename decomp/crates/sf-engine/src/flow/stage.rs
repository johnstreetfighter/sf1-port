//! Into the fights: a country's screen, the players' places, the next
//! opponent, and the round's set-up up to the fighters walking in.

use super::layout::{
    in_fight, players, sound, text, BACKGROUND, ENEMY, FIGHTS_PER_STAGE, FOREGROUND, FULL_CELLS,
    FULL_QUARTERS, PLAYER_1, PLAYER_2, SPRITES, STAGES, STAGE_MUSIC, TEXT,
};
use super::state::{Event, GameMode, Scene};
use super::timers::START_ROUND;
use super::{continuation, objects, pause, request, Flow, Next};
use crate::display::hud::{
    draw_name, draw_player_score, draw_top_score, health_bars, round_markers,
};
use crate::display::layers::{drift_stage, stage_reset};
use crate::display::{
    erase_block, gfx_off, gfx_on, request_country_palette, request_stage_palette, text_block,
};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Facing, Move};
use crate::direct::Side;
use crate::lineup::Lineup;
use crate::scheduler::state::Mode;
use crate::tasks::Io;

/// Text cells of the HUD: the health bars, the round markers of P1's and
/// P2's sides, their scores, the names, the top score.
const HEALTH_BARS: [u16; 2] = [0x2bc, 0x3bc];
const P1_MARKERS: u16 = 0x298;
const P2_MARKERS: u16 = 0x2e0;
const P1_SCORE: u16 = 0x19a;
const P2_SCORE: u16 = 0x1dc;
const NAMES: [u32; 2] = [0x2ac, 0x3ac];

/// The frames FIGHT! is shown for.
const FIGHT_FRAMES: u16 = 29;
/// Where the CPU's fighter walks in from, on the left and on the right.
const CPU_LEFT_ENTRANCE: u16 = 0x40;
const CPU_RIGHT_ENTRANCE: u16 = 0x1c0;
/// Where a line-up's leads stand as a round begins, and how far behind the
/// next on a side stands.
const LEFT_PLACE: u16 = 0xc0;
const RIGHT_PLACE: u16 = 0x120;
const BEHIND: u16 = 0x3c;

/// A country: its screen first (slot 2's). The demo has none, only the
/// country's colours.
///
/// ROM: maincpu 0x3e59c..0x3e5d6 (pass 2)
pub(super) fn begin(bus: &mut Bus, io: &Io) -> Next {
    objects::clear_all(bus);
    if bus.game.system.mode == Mode::Attract {
        gfx_off(bus, SPRITES | FOREGROUND | BACKGROUND);
        request_country_palette(bus);
        return pause(bus, io, Flow::DemoCountryPalette);
    }
    request(bus, io, Event::Country, Flow::AwaitCountryScreen)
}

/// The next country, after the bonus stage of the last, or the game over
/// after the ending.
///
/// ROM: maincpu 0x3efc4..0x3efda (pass 2)
pub(crate) fn next_country(bus: &mut Bus, io: &Io) -> Next {
    let stage = bus.game.play.stage.wrapping_add(1);
    bus.game.play.stage = stage;
    if stage == STAGES {
        return continuation::game_over(bus);
    }
    bus.game.play.scene = Scene::NONE;
    begin(bus, io)
}

/// Seat the players and go on to the opponent.
pub(super) fn enter(bus: &mut Bus, io: &Io) -> Next {
    place_players(bus);
    next_opponent(bus, io)
}

/// Give each side its fighter, its HUD and its opponent. A player keeps
/// their own round markers and score cells on whichever side they stand;
/// the CPU takes the markers left over, and has no score.
///
/// ROM: maincpu 0x3e5d6..0x3e6ca (pass 2)
pub(super) fn place_players(bus: &mut Bus) {
    if let Some(lineup) = bus.game.lineup {
        return place_lineup(bus, lineup);
    }
    let sides = players(bus.game.play.mode);
    for (side, &p) in sides.iter().enumerate() {
        let opponent = sides[1 - side];
        // The first fighter starts on the left.
        let (own, other) = (FighterSlot::BOTH[side], FighterSlot::BOTH[1 - side]);
        let markers = if p == PlayerId::P1 || opponent == PlayerId::P2 {
            P1_MARKERS
        } else {
            P2_MARKERS
        };
        bus.player_mut(p).health_bar = HEALTH_BARS[side];
        bus.player_mut(p).markers = markers;
        bus.player_mut(p).fighter = Some(own);
        bus.player_mut(p).other_fighter = Some(other);
        match p {
            PlayerId::P1 => bus.player_mut(p).score_cell = P1_SCORE,
            PlayerId::P2 => bus.player_mut(p).score_cell = P2_SCORE,
            _ => {}
        }
        let fighter = bus.fighter_mut(own);
        (fighter.player, fighter.opponent) = (Some(p), Some(opponent));
    }
}

/// A line-up's places: P1's fighter in the first, P2's in the second, the
/// CPU's in the third. Each lead has his side's bar and markers, and each
/// person his score; a fighter's first opponent is the other side's lead
/// (ADR-0043).
fn place_lineup(bus: &mut Bus, lineup: Lineup) {
    for (n, lead) in lineup.leads().into_iter().enumerate() {
        bus.player_mut(lead).health_bar = HEALTH_BARS[n];
        bus.player_mut(lead).markers = [P1_MARKERS, P2_MARKERS][n];
    }
    bus.player_mut(PlayerId::P1).score_cell = P1_SCORE;
    bus.player_mut(PlayerId::P2).score_cell = P2_SCORE;
    for (id, own) in PlayerId::ALL.into_iter().zip(FighterSlot::ALL) {
        let opponent = lineup.lead(lineup.side(id).other());
        let other = FighterSlot::ALL[opponent.index()];
        bus.player_mut(id).fighter = Some(own);
        bus.player_mut(id).other_fighter = Some(other);
        let fighter = bus.fighter_mut(own);
        (fighter.player, fighter.opponent) = (Some(id), Some(opponent));
    }
}

/// The opponent's screen (slot 2's); in the demo only the stage's colours.
///
/// ROM: maincpu 0x3e6ca..0x3e714 (pass 2)
pub(super) fn next_opponent(bus: &mut Bus, io: &Io) -> Next {
    bus.game.fighters.clear();
    if bus.game.system.mode == Mode::Attract {
        request_stage_palette(bus);
        return pause(bus, io, Flow::DemoStagePalette);
    }
    request(bus, io, Event::Opponent, Flow::AwaitOpponentIntro)
}

/// The demo goes straight in, whatever screen event is asked for.
pub(super) fn enter_demo(bus: &mut Bus, io: &Io) -> Next {
    stage_reset(bus);
    gfx_on(bus, SPRITES | FOREGROUND | BACKGROUND | TEXT);
    enter_ring(bus, io, true)
}

/// The stage's start position, and the round's announcement.
pub(super) fn announce(bus: &mut Bus, io: &Io, new_opponent: bool) -> Next {
    stage_reset(bus);
    let next = Flow::AwaitAnnounce { new_opponent };
    request(bus, io, Event::Announce, next)
}

/// Set the round up and start the fighters' walk in.
pub(super) fn enter_ring(bus: &mut Bus, io: &Io, new_opponent: bool) -> Next {
    if new_opponent {
        if bus.game.play.mode.one_player() {
            bus.setup_cpu_opponent();
        } else if bus.game.lineup.is_some() {
            // The CPU's fighter is seated: only its tables are the country's.
            bus.read_opponent_tables();
        }
        for &p in in_fight(bus.game) {
            bus.player_mut(p).wins = 0;
        }
    }
    set_up_round(bus);
    queue_music(bus);
    bus.game.system.frame_done = true;
    bus.drive_fight_inputs();
    walk_in(bus, io)
}

/// The HUD, full health, and the fighters in their corners. The original
/// has this three times over, once for each game mode.
///
/// ROM: maincpu 0x3e714..0x3e9bc (pass 2)
fn set_up_round(bus: &mut Bus) {
    let mode = bus.game.play.mode;
    let sides = bus.sides();
    let people = match bus.game.lineup {
        Some(_) => [PlayerId::P1, PlayerId::P2],
        None => sides,
    };
    for block in [text::LEFT_MARKERS, text::RIGHT_MARKERS, text::TOP_LABEL] {
        text_block(bus, block);
    }
    for p in people {
        match p {
            PlayerId::P1 => text_block(bus, text::P1_LABEL),
            PlayerId::P2 => text_block(bus, text::P2_LABEL),
            _ => continue,
        }
        draw_player_score(bus, p);
    }
    draw_top_score(bus);
    for (cell, p) in NAMES.into_iter().zip(sides) {
        let name = match p {
            PlayerId::P1 => PLAYER_1,
            PlayerId::P2 => PLAYER_2,
            _ => ENEMY,
        };
        draw_name(bus, name, cell);
    }
    for &p in in_fight(bus.game) {
        bus.player_mut(p).health.quarters = FULL_QUARTERS;
        bus.player_mut(p).health.cells = FULL_CELLS;
        place_fighter(bus, p, mode);
    }
    bus.rules_round_set_up();
    health_bars(bus);
    for p in sides {
        round_markers(bus, p);
    }
}

/// The fighter of the player `p` where it walks in from. A player starts
/// where the move's header says; the CPU on the side away from the player.
///
/// ROM: maincpu 0x44114..0x44174 (pass 2)
pub(crate) fn place_fighter(bus: &mut Bus, p: PlayerId, mode: GameMode) {
    let fighter = bus.fighter_of(p);
    if let Some(lineup) = bus.game.lineup {
        // A table's walk in goes to its own side's place, so in a line-up
        // each stands at his side's, one behind the other (ADR-0043).
        let side = lineup.side(p);
        let behind = BEHIND * lineup.on(side).position(|id| id == p).unwrap_or(0) as u16;
        let (x, facing) = match side {
            Side::Left => (LEFT_PLACE - behind, Facing::RIGHT),
            Side::Right => (RIGHT_PLACE + behind, Facing::LEFT),
        };
        bus.fighter_mut(fighter).facing = facing;
        return bus.start_move_at(fighter, p, Move::STANCE, x);
    }
    let x = if p != PlayerId::Cpu {
        0
    } else {
        let (x, facing) = if mode == GameMode::P1VsCpu {
            (CPU_RIGHT_ENTRANCE, Facing::LEFT)
        } else {
            (CPU_LEFT_ENTRANCE, Facing::RIGHT)
        };
        bus.fighter_mut(fighter).facing = facing;
        x
    };
    bus.start_move_at(fighter, p, Move::ENTER, x);
}

/// The number of the current fight, over all the countries.
pub(crate) fn fight_number(bus: &Bus) -> u32 {
    (FIGHTS_PER_STAGE * bus.game.play.stage + bus.game.play.fight) as u32
}

/// The stage's tune: the route's for the fight, or the chosen stage's own.
///
/// ROM: maincpu 0x42332..0x42358 (pass 2)
fn queue_music(bus: &mut Bus) {
    let tune = crate::display::fight_word(bus, STAGE_MUSIC);
    bus.queue_sound(tune);
}

/// A frame of the fighters walking in; once both stand, FIGHT!
///
/// ROM: maincpu 0x3e9bc..0x3ea3e (pass 2)
pub(super) fn walk_in(bus: &mut Bus, io: &Io) -> Next {
    bus.game.system.frame_done = true;
    drift_stage(bus);
    bus.dispatch_fighters();
    if bus
        .slots_in_fight()
        .any(|f| bus.fighter(f).action == Action::BUSY)
    {
        return pause(bus, io, Flow::Intro);
    }
    text_block(bus, text::FIGHT);
    bus.queue_sound(sound::FIGHT);
    pause(bus, io, Flow::FightShown { left: FIGHT_FRAMES })
}

/// FIGHT! is on the screen for `left` more frames; then TIME is set.
pub(super) fn show_fight(bus: &mut Bus, io: &Io, left: u16) -> Next {
    let left = left - 1;
    if left != 0 {
        return pause(bus, io, Flow::FightShown { left });
    }
    erase_block(bus, text::FIGHT);
    bus.game.timers.starts |= START_ROUND;
    pause(bus, io, Flow::RoundStart)
}
