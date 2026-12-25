//! The screens after a round and after a match: who won, the tally of the
//! winner's TIME and vitality, and the match's cards.

use super::decimal::{add, add_binary, is_zero};
use super::hud;
use super::layers::set_bg_scroll;
use super::screens::{sleep, Next, Screen, TYPING_DELAY};
use super::{
    clear_text_layer, erase_block, gfx_off, request_palette, route_table, text_block, TextWriter,
};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::flow::layout::{sound, BG_PALETTE, FOREGROUND, SCORE_COMPARED, TITLE_BG_COLOURS};
use crate::flow::numbers::{check_top_score, count_down};
use crate::flow::objects;
use crate::flow::stage::fight_number;
use crate::flow::state::GameMode;

/// Per round, the text of who won it.
const P1_ROUND_TEXTS: u32 = 0x3fd52;
const P2_ROUND_TEXTS: u32 = 0x3fd66;
const CPU_ROUND_TEXTS: u32 = 0x3fd7a;
const ROUND_WON: u16 = 0x35;

const TALLY_TEXT: u32 = 0x1561c;
/// What a tick of the tally adds: seven digits, 10 with the score's last
/// digit, which is always 0, left out. The bonus gets the last four.
const TICK_POINTS: u32 = 0x3feea;
const BONUS_COUNTED: usize = 4;
const TICK_FRAMES: u8 = 3;
const TICK: u16 = 0xa;

/// Who won the match: the texts for P1 and P2 against the CPU (nobody, the
/// player, the CPU), and in versus (P1, P2).
const P1_MATCH_TEXTS: u32 = 0x4010c;
const P2_MATCH_TEXTS: u32 = 0x40140;
const VERSUS_MATCH_TEXTS: u32 = 0x40064;

/// The cards: a text and a sound over a place on the background. In versus
/// that is the winner's; against the CPU the opponent's, from the route's
/// table for a player's win or for the CPU's.
const VERSUS_CARD_PLACES: u32 = 0x400d8;
const VERSUS_CARD: (u32, u16) = (0x15a78, 0x9c);
const WON_PLACES: u32 = 0x4018a;
const WON_CARD: (u32, u16) = (0x158e4, 0x9e);
/// For the last opponent.
const FINAL_CARD: (u32, u16) = (0x159b2, 0xba);
const LAST_OPPONENT: u32 = 9;
const LOST_PLACES: u32 = 0x40250;
const LOST_CARD: (u32, u16) = (0x15848, 0x9d);

/// Who won the round, typed.
///
/// ROM: maincpu 0x3fcd4..0x3fd52 (pass 2)
pub(super) fn show_result(bus: &mut Bus) -> Next {
    let winner = bus.game.play.last_winner();
    let texts = match winner {
        PlayerId::Cpu => CPU_ROUND_TEXTS,
        PlayerId::P2 => P2_ROUND_TEXTS,
        _ => P1_ROUND_TEXTS,
    };
    if winner != PlayerId::Cpu {
        bus.queue_sound(ROUND_WON);
    }
    let text = bus.rl(texts + 4 * bus.game.play.round as u32);
    let writer = TextWriter::new(bus, text, TYPING_DELAY);
    type_result(bus, writer, text)
}

/// A player's win goes on with the tally; the CPU's has none.
pub(super) fn type_result(bus: &mut Bus, mut writer: TextWriter, text: u32) -> Next {
    if let Some(frames) = writer.run(bus) {
        return sleep(frames, Screen::ResultTyping { writer, text });
    }
    if bus.game.play.last_winner() == PlayerId::Cpu {
        return sleep(120, Screen::ResultHeld { text });
    }
    sleep(30, Screen::ResultTyped { text })
}

// ---- the tally ---------------------------------------------------------------------

/// The tally's block, with TIME and the winner's vitality in it.
///
/// ROM: maincpu 0x3fd8e..0x3fdf8 (pass 2)
pub(super) fn start_tally(bus: &mut Bus, text: u32) -> Next {
    erase_block(bus, text);
    text_block(bus, TALLY_TEXT);
    // Drawn twice, kept deliberately: at first only a TIME that is not 0.
    if !is_zero(&bus.game.tally.time) {
        hud::draw_tally_time(bus);
    }
    let points = bus.player(bus.game.play.last_winner()).health.points();
    bus.game.tally.vitality = [0; 4];
    add_binary(bus.rom, points, &mut bus.game.tally.vitality);
    hud::draw_tally_vitality(bus);
    bus.game.tally.bonus = [0; 5];
    hud::draw_tally_time(bus);
    hud::draw_tally_vitality(bus);
    sleep(30, Screen::TallyStart)
}

/// Turn a second of TIME into points; with none left, go on to vitality.
///
/// ROM: maincpu 0x3fdf8..0x3fe06 (pass 2)
pub(super) fn tally_time(bus: &mut Bus) -> Next {
    if is_zero(&bus.game.tally.time) {
        return tally_vitality(bus);
    }
    add_points(bus);
    count_down(&mut bus.game.tally.time);
    hud::draw_tally_time(bus);
    draw_points(bus);
    sleep(TICK_FRAMES, Screen::TallyTime)
}

/// Turn a point of vitality into points; with none left, the tally is over.
///
/// ROM: maincpu 0x3fe64..0x3feea (pass 2)
pub(super) fn tally_vitality(bus: &mut Bus) -> Next {
    if is_zero(&bus.game.tally.vitality) {
        bus.queue_sound(sound::STOP);
        return sleep(30, Screen::ResultSettle);
    }
    add_points(bus);
    count_down(&mut bus.game.tally.vitality);
    hud::draw_tally_vitality(bus);
    draw_points(bus);
    sleep(TICK_FRAMES, Screen::TallyVitality)
}

/// ROM: maincpu 0x3fe06..0x3fe3a (pass 2)
fn add_points(bus: &mut Bus) {
    let points: [u8; SCORE_COMPARED as usize] = bus.digits(TICK_POINTS);
    let winner = bus.game.play.last_winner();
    add(&mut bus.player_mut(winner).score[..points.len()], &points);
    let last = &points[points.len() - BONUS_COUNTED..];
    add(&mut bus.game.tally.bonus[..BONUS_COUNTED], last);
}

/// ROM: maincpu 0x3fe3a..0x3fe64 (pass 2)
fn draw_points(bus: &mut Bus) {
    hud::draw_tally_bonus(bus);
    let winner = bus.game.play.last_winner();
    hud::draw_player_score(bus, winner);
    check_top_score(bus, winner);
    bus.queue_sound(TICK);
}

// ---- the match's result ----------------------------------------------------------------

/// Who won the match, in place of the tally.
///
/// ROM: maincpu 0x4001c..0x40140 (pass 2)
pub(super) fn show_match_result(bus: &mut Bus) -> Next {
    erase_block(bus, TALLY_TEXT);
    let winner = bus.game.play.match_winner;
    let against_cpu = match winner {
        None => 0,
        Some(PlayerId::P1 | PlayerId::P2) => 1,
        Some(PlayerId::Cpu) => 2,
    };
    let entry = match bus.game.play.mode {
        GameMode::P1VsCpu => P1_MATCH_TEXTS + 4 * against_cpu,
        GameMode::P2VsCpu => P2_MATCH_TEXTS + 4 * against_cpu,
        _ => VERSUS_MATCH_TEXTS + 4 * versus_winner(winner),
    };
    let text = bus.rl(entry);
    text_block(bus, text);
    sleep(60, Screen::WinText { text })
}

/// The versus winner's row in the tables. Somebody has always won: the
/// flow does not ask for this screen otherwise.
fn versus_winner(winner: Option<PlayerId>) -> u32 {
    (winner == Some(PlayerId::P2)) as u32
}

/// The card after the match: what the winner says, or the opponent.
///
/// ROM: maincpu 0x4014c..0x4029e (pass 2); maincpu 0x402ee..0x402f8 (pass 2)
pub(super) fn show_card(bus: &mut Bus, text: u32) -> Next {
    erase_block(bus, text);
    objects::clear_all(bus);
    gfx_off(bus, FOREGROUND);
    clear_text_layer(bus);
    let winner = bus.game.play.match_winner;
    if !bus.game.play.mode.one_player() {
        let place = VERSUS_CARD_PLACES + 2 * versus_winner(winner);
        set_bg_scroll(bus, bus.rw(place));
        request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
        bus.queue_sound(VERSUS_CARD.1);
        return sleep(1, Screen::VersusWinCard { shown: false });
    }
    let opponent = fight_number(bus);
    let place = |bus: &Bus, places| bus.rw(route_table(bus, places) + 2 * opponent);
    if matches!(winner, Some(PlayerId::P1 | PlayerId::P2)) {
        let (text, voice) = if opponent == LAST_OPPONENT {
            FINAL_CARD
        } else {
            WON_CARD
        };
        bus.queue_sound(voice);
        text_block(bus, text);
        set_bg_scroll(bus, place(bus, WON_PLACES));
        return sleep(180, Screen::WinCard { held: false });
    }
    let (text, voice) = LOST_CARD;
    set_bg_scroll(bus, place(bus, LOST_PLACES));
    text_block(bus, text);
    bus.queue_sound(voice);
    sleep(240, Screen::WinCardCpu)
}

/// The versus winner's words, once the colours are loaded.
pub(super) fn show_versus_card(bus: &mut Bus) -> Next {
    text_block(bus, VERSUS_CARD.0);
    sleep(120, Screen::VersusWinCard { shown: true })
}
