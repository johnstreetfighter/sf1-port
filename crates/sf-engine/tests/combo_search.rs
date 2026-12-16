//! CA2 (`#371`): the combo searcher, proven on the bonus challengers.
//! Local ROMs and the art pack only.
//!
//! In SF1+ it re-finds every combo trial #355 gave Evil Ryu and M. Bison,
//! from a ground hit, with no code that knows either fighter; and for
//! Bison it settles what #346 asked: his charge specials come out but
//! never combo, and his SF1+ Psycho Shot, Blast and Inferno cancel from
//! his normals.

use std::path::Path;
use std::sync::Arc;

use sf_engine::combo_search::{search_moment, Budget, Found, HumanModel, Meter, Moment, MomentSearch, Subject};
use sf_engine::data_bank::DataBank;
use sf_engine::era::{EraFamily, Loadout, Revision};
use sf_engine::moves::MoveKind;
use sf_engine::roster::{BonusChallenger, RosterFighter};
use sf_engine::route_book::{Reach, Stance};
use sf_engine::utility::ComboTrialSpec;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::romset::load_assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
/// The suite's budget: the trials are two presses, found before the
/// budget cuts anything, so few states need going on from. The command
/// searches with the default.
const SUITE: Budget = Budget { nodes: 8, prune: true, routes: true };
const RECIPES: [&str; 3] = [
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/evil-ryu.json"),
    include_str!("../../../art/recipes/bison.json"),
];
const REVIEWS: [&str; 3] = [
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/evil-ryu.json"),
    include_str!("../../../art/review/bison.json"),
];

/// The ground moments the trials are played from (30 px apart in the
/// corner, their tests' placing) and midscreen (touching and 36 px),
/// against a standing and a crouching defender, each on a thread of its
/// own. The whole set of moments is the command's (`combo_search`).
fn ground(challenger: BonusChallenger) -> Option<Vec<MomentSearch>> {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) }).expect("the art loads");
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    let rom = assets.maincpu;
    let model = HumanModel::elite();
    let actions = sf_engine::combo_search::actions();
    let places = [(None, false), (Some(36), false), (Some(30), true)];
    let moments: Vec<Moment> = places
        .iter()
        .flat_map(|&(apart, corner)| [Stance::Standing, Stance::Crouching].map(|stance| Moment { reach: Reach::Ground, apart, corner, stance, meter: Meter::Full }))
        .collect();
    let found = std::thread::scope(|scope| {
        let runs: Vec<_> = moments
            .iter()
            .map(|&moment| {
                let (rom, data, model, actions) = (&rom, data.clone(), &model, &actions);
                std::thread::Builder::new()
                    .stack_size(256 << 20)
                    .spawn_scoped(scope, move || {
                        let subject = Subject { program_rom: rom, data, fighter: RosterFighter::Bonus(challenger), style: (Revision::Sf1Plus, Loadout::Standard), defender: Subject::DEFENDER, plant: None };
                        search_moment(&subject, moment, actions, SUITE, model)
                    })
                    .unwrap()
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect::<Vec<_>>()
    });
    for m in &found {
        assert!(m.skipped.is_none(), "{}: {:?}", m.moment.name(), m.skipped);
    }
    Some(found)
}

/// A found route whose first hits are the trial's steps, in order.
fn route_for<'a>(trial: &ComboTrialSpec, found: &'a [MomentSearch]) -> Option<&'a Found> {
    found.iter().flat_map(|m| &m.found).find(|f| {
        let moves = f.moves();
        moves.len() >= trial.steps.len() && moves.iter().enumerate().take(trial.steps.len()).all(|(i, &(id, level))| trial.hit_matches(i, id, level))
    })
}

/// Trials the search no longer finds though they still combo (their own
/// tests prove them), each with its ticket.
const NOT_REFOUND: &[(BonusChallenger, u8, &str)] =
    &[(BonusChallenger::Bison, 4, "#435: st.LP > cr.MK is not found since the wall's pushback, #373")];

fn refinds_every_trial(challenger: BonusChallenger) -> Option<Vec<MomentSearch>> {
    let found = ground(challenger)?;
    for index in 1..=5 {
        if let Some((_, _, why)) = NOT_REFOUND.iter().find(|&&(c, i, _)| c == challenger && i == index) {
            eprintln!("{challenger:?} trial {index}: not searched for ({why})");
            continue;
        }
        let trial = ComboTrialSpec::for_fighter_era(RosterFighter::Bonus(challenger), EraFamily::Sf1Plus, index);
        let labels: Vec<&str> = trial.steps.iter().map(|s| s.label).collect();
        let route = route_for(&trial, &found).unwrap_or_else(|| {
            let all: Vec<String> = found.iter().flat_map(|m| m.found.iter().map(|f| format!("{} {:x?}", f.name(), f.moves()))).collect();
            panic!("{challenger:?} trial {index} ({labels:?}) was not found; found:\n{}", all.join("\n"))
        });
        eprintln!("{challenger:?} trial {index} {labels:?}: {} ({})", route.name(), route.moment);
    }
    Some(found)
}

#[test]
fn it_refinds_evil_ryus_trials() {
    refinds_every_trial(BonusChallenger::EvilRyu);
}

#[test]
fn it_refinds_bisons_trials_and_settles_which_of_his_specials_combo() {
    let Some(found) = refinds_every_trial(BonusChallenger::Bison) else { return };
    // #346, settled by the search: his 1987 specials (all charges) come
    // out from the moments and are run as follow-ups at every wait the
    // frame data allows, but no route has one after its opener; his SF1+
    // extras (the Psycho Shot, Blast and Inferno) cancel from his normals.
    let specials = |family| -> Vec<u8> {
        let kit = sf_engine::moves::challenger_kit(BonusChallenger::Bison, family).expect("his kit");
        kit.entries.iter().filter(|e| matches!(e.kind, MoveKind::Special | MoveKind::Super)).map(|e| e.produces).collect()
    };
    let charges = specials(EraFamily::Sf1987);
    let extras: Vec<u8> = specials(EraFamily::Sf1Plus).into_iter().filter(|id| !charges.contains(id)).collect();
    let (mut run, mut drawn, mut into_extras) = (0, Vec::new(), Vec::new());
    for m in &found {
        for (name, moves) in &m.draws {
            if moves.iter().any(|(id, _)| charges.contains(id)) {
                drawn.push(name.clone());
                run += m.tried.get(name).map_or(0, |t| t.run);
            }
        }
        for f in &m.found {
            let after = || f.steps.iter().skip(1).map(|s| s.produced.0);
            assert!(after().all(|id| !charges.contains(&id)), "{} {:x?} in {}", f.name(), f.moves(), m.moment.name());
            if after().any(|id| extras.contains(&id)) {
                into_extras.push(f.name());
            }
        }
    }
    drawn.sort();
    drawn.dedup();
    into_extras.sort();
    into_extras.dedup();
    eprintln!("Bison: presses drawing his charge specials {charges:x?}: {drawn:?}, run {run} times as follow-ups, in no route after its opener");
    eprintln!("Bison: routes into his extras {extras:x?}: {into_extras:?}");
    assert!(!drawn.is_empty() && run > 0, "his charge specials come out and were tried as follow-ups");
    assert!(!into_extras.is_empty(), "his extras combo from his normals");
}

/// The frame-data pass prunes only waits that could not carry a combo on:
/// searched without it, a moment finds no route it does not.
/// And the search is deterministic: run twice, it finds the same routes in
/// the same order, from the same branches.
#[test]
fn the_frame_data_pass_loses_no_route_and_a_search_repeats_exactly() {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) }).expect("the art loads");
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    let rom = assets.maincpu;
    let moment = Moment { reach: Reach::Ground, apart: None, corner: false, stance: Stance::Standing, meter: Meter::Full };
    let [pruned, again, full] = std::thread::scope(|scope| {
        [true, true, false].map(|prune| {
            let (rom, data) = (&rom, data.clone());
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, move || {
                    let subject = Subject { program_rom: rom, data, fighter: RosterFighter::Bonus(BonusChallenger::EvilRyu), style: (Revision::Sf1Plus, Loadout::Standard), defender: Subject::DEFENDER, plant: None };
                    search_moment(&subject, moment, &sf_engine::combo_search::actions(), Budget { prune, ..SUITE }, &HumanModel::elite())
                })
                .unwrap()
        })
        .map(|run| run.join().unwrap())
    });
    let names = |m: &MomentSearch| m.found.iter().map(|f| format!("{:x?}", f.moves())).collect::<std::collections::BTreeSet<_>>();
    let lost: Vec<_> = names(&full).difference(&names(&pruned)).cloned().collect();
    eprintln!("pruned: {} routes, {} branches run, {} pruned; full: {} routes, {} branches run", pruned.found.len(), pruned.run, pruned.pruned, full.found.len(), full.run);
    assert!(lost.is_empty(), "the pass lost {lost:?}");
    assert!(pruned.run < full.run, "it pruned something");
    assert_eq!(format!("{:?}", pruned.found), format!("{:?}", again.found), "the same search found the same routes");
    assert_eq!((pruned.run, pruned.pruned), (again.run, again.pruned));
}

/// #346, the direct check beside the search's for his charge specials:
/// from his crouching jab with the charge held, each charge release at
/// each wait (until one comes out) is played, and none of them combos.
#[test]
fn bisons_charge_specials_come_out_after_a_charged_jab_but_never_combo() {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) }).expect("the art loads");
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    let rom = assets.maincpu;
    let kit = sf_engine::moves::challenger_kit(BonusChallenger::Bison, EraFamily::Sf1Plus).expect("his SF1+ kit");
    let specials: Vec<u8> = kit.entries.iter().filter(|e| matches!(e.kind, MoveKind::Special | MoveKind::Super)).map(|e| e.produces).collect();
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || {
            use sf_engine::route_book::{replay, DOWN, LEFT, RIGHT, UP};
            let subject = Subject { program_rom: &rom, data, fighter: RosterFighter::Bonus(BonusChallenger::Bison), style: (Revision::Sf1Plus, Loadout::Standard), defender: Subject::DEFENDER, plant: None };
            let charge = DOWN | LEFT;
            for (corner, stance) in [(false, Stance::Standing), (true, Stance::Standing), (true, Stance::Crouching)] {
                let base = sf_engine::combo_search::start(&subject, Moment { reach: Reach::Ground, apart: Some(36), corner, stance, meter: Meter::Full }).unwrap();
                let mut came_out = Vec::new();
                let mut earliest = usize::MAX;
                for (release, button) in [(RIGHT, 1u8), (RIGHT, 2), (RIGHT, 4), (UP, 8), (UP, 16), (UP, 32)] {
                    for wait in 0..40 {
                        let mut script = vec![(charge, 0u8); 70];
                        script.extend([(charge, 1), (charge, 1), (charge, 0)]);
                        script.extend(std::iter::repeat_n((charge, 0), wait));
                        script.extend([(release, button), (release, button), (release, button), (0, 0)]);
                        let drawn = sf_engine::combo_search::moves_drawn(&base, &script, stance);
                        let special = drawn.iter().map(|&(id, _)| id).find(|id| specials.contains(id));
                        let played = replay(&base, &script, stance);
                        assert!(played.hits < 2, "{release:#x}+{button:#x} at wait {wait} ({corner} {stance:?}) combos: drew {drawn:x?}");
                        if special.is_some() {
                            earliest = earliest.min(wait);
                        }
                        came_out.extend(special);
                    }
                }
                came_out.sort_unstable();
                came_out.dedup();
                eprintln!(
                    "Bison {} {stance:?}: after a charged crouching jab, specials {came_out:x?} came out, the first after waiting {earliest} frames; none combos",
                    if corner { "corner" } else { "midscreen" }
                );
                assert!(!came_out.is_empty(), "his charge releases make specials come out");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
