//! In the 1987 game itself, every fix off, as `--lifted` plays it, Ryu's
//! and Ken's far moves are the export's, or the fixes [`changed_by`] names
//! make them so (SM2; moved onto the check by CT2). A difference the list
//! of intended differences covers is allowed here as in the check; the
//! fixes that explain the rest are this test's own, as they are about the
//! rules, not about the fighters' data. It needs the ROM set,
//! and skips without it.

use lifted_engine::config::MatchConfig;
use lifted_engine::fighter_data::TournamentFighter;
use lifted_engine::power_on::PowerOnMachine;
use sf_sameness::played::{self, FarMove};
use sf_sameness::{Intended, STYLE};

/// A fix of the lifted engine's that Definitive Overhaul turns on.
#[derive(Clone, Copy, Debug)]
enum Fix {
    PositiveEdgeAttacks,
    InterruptibleWalkCycle,
    AnytimeJumpAttacks,
    BalancedRoster,
    NoFireballSlowdown,
}

/// The 1987 game with `fixes` turned on.
fn faithful_with(fixes: &[Fix]) -> MatchConfig {
    let mut rules = MatchConfig::faithful();
    let f = &mut rules.fixes;
    for fix in fixes {
        match fix {
            Fix::PositiveEdgeAttacks => f.positive_edge_attacks = true,
            Fix::InterruptibleWalkCycle => f.interruptible_walk_cycle = true,
            Fix::AnytimeJumpAttacks => f.anytime_jump_attacks = true,
            Fix::BalancedRoster => f.balanced_roster = true,
            Fix::NoFireballSlowdown => f.disable_fireball_slowdown = true,
        }
    }
    rules
}

/// Why the 1987 game plays a move otherwise than the export: the fixes
/// that, turned on in it, make the move the export's.
fn changed_by(fighter: TournamentFighter, name: &str) -> &'static [Fix] {
    use Fix::*;
    let ken = fighter == TournamentFighter::Ken;
    let forward_jump = |button: char| name.strip_prefix("fj.").is_some_and(|b| b.ends_with(button));
    match name {
        // The roster's balance changes Ryu's and Ken's cr.HK, Shoryuken
        // and j.HK, and Ken's MK and forward jump kicks.
        "cr.HK" | "SHORYUKEN" | "j.HK" => &[BalancedRoster],
        "MK" if ken => &[BalancedRoster],
        _ if ken && forward_jump('K') => &[BalancedRoster],
        // Out of a forward jump the punch comes as the button is pressed.
        _ if forward_jump('P') => &[AnytimeJumpAttacks],
        // The export's press lets go of forward before the 1987 game takes
        // the button; its walk forward is the fix's, and its fireball is
        // not slowed. Ken's is the roster's balance's too.
        "HADOKEN" if ken => &[PositiveEdgeAttacks, InterruptibleWalkCycle, NoFireballSlowdown, BalancedRoster],
        "HADOKEN" => &[PositiveEdgeAttacks, InterruptibleWalkCycle, NoFireballSlowdown],
        "TATSUMAKI" => &[PositiveEdgeAttacks, BalancedRoster],
        _ => &[],
    }
}

/// Whether `mv` played from `place` is the export's, but where the list
/// of intended differences says, and if not, why.
fn agrees(list: &Intended, place: &PowerOnMachine, fighter: TournamentFighter, mv: &FarMove) -> Result<(), String> {
    let compared = played::compare(place, fighter, STYLE, mv);
    match compared.differences.iter().find(|d| list.covering(d).is_none()) {
        None => Ok(()),
        Some(d) => Err(d.to_string()),
    }
}

#[test]
fn the_1987_game_plays_ryus_and_kens_moves_as_the_export_but_where_its_fixes_change_them() {
    let Some(faithful) = played::versus(MatchConfig::faithful()) else { return };
    let list = Intended::load();
    let mut wrong = Vec::new();
    let (mut alike, mut changed) = (0, 0);
    for fighter in [TournamentFighter::Ryu, TournamentFighter::Ken] {
        let place = played::far(&faithful, fighter);
        let mut fixed = std::collections::HashMap::new();
        for mv in played::far_moves(fighter, STYLE) {
            let label = format!("{fighter:?} {} ({})", mv.name, mv.press);
            let fixes = changed_by(fighter, &mv.name);
            if fixes.is_empty() {
                match agrees(&list, &place, fighter, &mv) {
                    Ok(()) => alike += 1,
                    Err(why) => wrong.push(format!("{label}: differs in the 1987 game, with no fix to say why: {why}")),
                }
                continue;
            }
            let with = fixed
                .entry(format!("{fixes:?}"))
                .or_insert_with(|| played::far(&played::versus(faithful_with(fixes)).expect("the ROM set"), fighter));
            match (agrees(&list, &place, fighter, &mv), agrees(&list, with, fighter, &mv)) {
                (Err(_), Ok(())) => changed += 1,
                (Ok(()), _) => wrong.push(format!("{label}: listed as changed by {fixes:?}, but the 1987 game plays it as the export")),
                (Err(_), Err(why)) => wrong.push(format!("{label}: {fixes:?} do not make it the export's: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    eprintln!("{alike} moves alike in the 1987 game, {changed} changed by the fixes");
    assert_eq!(alike + changed, 108, "every far move of the two is compared");
}
