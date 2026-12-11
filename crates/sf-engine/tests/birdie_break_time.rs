//! ES12 (#17): Birdie's SF5 Break Time shows a snack in his hand, held by his
//! chin and then at his mouth, drawn as a move effect in its own colours.

#[allow(dead_code)]
#[path = "support/alpha.rs"]
mod alpha;

use alpha::{local_fight, local_select_with_cast_art, pad, RIGHT, UP};
use sf_engine::era::{Loadout, Revision};
use sf_engine::front::fight::Fight;
use sf_engine::front::PlayerInputs;
use sf_engine::roster::TournamentFighter::Birdie;
use sf_video::render::{Frame, HEIGHT, WIDTH};
use sf_video::romset::Assets;

const MP: usize = 1;
const MK: usize = 4;
const BREAK_TIME: u8 = 0x2b;

/// Each snack's own colour, as the frame shows it.
const SNACKS: [(&str, u32); 3] = [("donut", 0xffff6fb0), ("can", 0xffe02028), ("banana", 0xffffe030)];

fn input(direction: u8, buttons: &[usize]) -> PlayerInputs {
    let mut input = pad(direction, None);
    for &button in buttons {
        input.buttons[button] = true;
    }
    input
}

/// One use of Break Time stepped on two copies of the fight, one drawing the
/// move effects and one the arcade's own: the snacks seen, in order, with
/// how many frames each showed. Frames go to `dump` as PNGs when given.
fn break_time(
    effects: &mut Fight,
    stock: &mut Fight,
    assets: &Assets,
    dump: Option<(&str, &str)>,
) -> Vec<(&'static str, usize)> {
    let mut seen: Vec<(&'static str, usize)> = Vec::new();
    let mut entered = false;
    for tick in 0..60 {
        let p1 = if tick == 0 { input(0, &[MP, MK]) } else { PlayerInputs::default() };
        let drawn = effects.step(assets, p1, PlayerInputs::default(), false);
        let plain = stock.step(assets, p1, PlayerInputs::default(), false);
        assert_eq!(effects.state_checksum(), stock.state_checksum(), "the snack is drawing only");
        let in_move = effects.fight_read().fighters[0].move_id == BREAK_TIME;
        let snack = SNACKS.iter().find(|(_, colour)| {
            drawn.frame.argb.iter().zip(&plain.frame.argb).any(|(a, b)| a != b && a == colour)
        });
        if let Some((dir, prefix)) = dump.filter(|_| in_move && tick % 3 == 0) {
            write_png(dir, &format!("{prefix}-{tick:02}"), &drawn.frame);
        }
        if entered && !in_move {
            assert!(snack.is_none(), "the snack goes when Break Time ends");
            break;
        }
        entered |= in_move;
        if let Some(&(name, _)) = snack {
            assert!(in_move, "a snack only during Break Time");
            match seen.last_mut() {
                Some((last, frames)) if *last == name => *frames += 1,
                _ => seen.push((name, 1)),
            }
        }
    }
    assert!(entered, "Birdie entered Break Time");
    seen
}

fn write_png(dir: &str, name: &str, frame: &Frame) {
    std::fs::create_dir_all(dir).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(std::path::Path::new(dir).join(format!("{name}.png"))).unwrap());
    let mut encoder = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let rgb: Vec<u8> = frame.argb.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    encoder.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn wait(effects: &mut Fight, stock: &mut Fight, assets: &Assets, ticks: usize, p1: PlayerInputs) {
    for _ in 0..ticks {
        effects.step(assets, p1, PlayerInputs::default(), false);
        stock.step(assets, p1, PlayerInputs::default(), false);
    }
}

#[test]
fn break_time_shows_a_snack_in_his_hand_and_changes_it_each_use() {
    // The whole cast's approved art, as the game loads it.
    let Some((select, _)) = local_select_with_cast_art(Birdie, Revision::Sf5Ce, Loadout::Skill1Trigger1) else {
        return;
    };
    let session = local_fight(&select, Revision::Sf1Plus, Loadout::Standard);
    let assets = session.fight_assets().expect("the fight draws with its art bank");
    let mut effects = session.fight().expect("local fight").clone();
    let mut stock = effects.clone();
    stock.set_stock_move_effects(true);
    assert!(effects.move_effects_on() && !stock.move_effects_on());
    let dump = std::env::var("BIRDIE_BREAK_TIME_FRAMES").ok();

    let mut snacks = Vec::new();
    for use_ in 0..3 {
        let prefix = format!("use{use_}");
        let seen = break_time(&mut effects, &mut stock, assets, dump.as_deref().map(|d| (d, prefix.as_str())));
        // One snack for the whole use: held by his chin, bitten, held again.
        assert_eq!(seen.len(), 1, "use {use_} shows one snack: {seen:?}");
        assert!(seen[0].1 >= 20, "use {use_} shows it through the move: {seen:?}");
        snacks.push(seen[0].0);
        wait(&mut effects, &mut stock, assets, 20, PlayerInputs::default());
    }
    snacks.sort();
    snacks.dedup();
    assert_eq!(snacks.len(), 3, "three uses show all three snacks: {snacks:?}");

    // Facing left, from the other side of his opponent.
    wait(&mut effects, &mut stock, assets, 40, input(RIGHT, &[]));
    wait(&mut effects, &mut stock, assets, 1, input(UP | RIGHT, &[]));
    wait(&mut effects, &mut stock, assets, 70, PlayerInputs::default());
    let seen = break_time(&mut effects, &mut stock, assets, dump.as_deref().map(|d| (d, "left")));
    assert_eq!(seen.len(), 1, "facing left shows one snack: {seen:?}");
}

fn read_long(rom: &[u8], at: u32) -> u32 {
    u32::from_be_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

/// The bank's two Break Time streams: the eating one shows his wind-up and
/// his eating pose, the plain one keeps the stand-in, and neither shoves him.
#[test]
fn break_time_streams_show_his_poses_and_keep_his_push_box() {
    use sf_engine::box_audit::{walk_stream, FrameRecord};
    use sf_engine::data_bank::{in_bank, DataBank, DATA_BANK_BASE, DATA_BANK_END, ROUTINE_BREAK_TIME};
    use sf_engine::era::EraFamily;
    use sf_video::art::{load_art_from, ArtSources};
    use sf_video::art_pack::ArtPack;
    use sf_video::romset::load_assets;
    use std::path::Path;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let roms = root.join("tools/reference/local/roms/sf");
    let pack = root.join("assets/sf1-port-art");
    if !roms.is_dir() || !pack.is_dir() {
        eprintln!("skipping: local ROMs and art pack required");
        return;
    }
    let assets = load_assets(roms, root.join("tools/reference/rom-manifest.json")).unwrap();
    let pack = ArtPack::open(&pack).unwrap();
    let recipe = std::fs::read_to_string(root.join("art/recipes/birdie.json")).unwrap();
    let review = std::fs::read_to_string(root.join("art/review/birdie.json")).unwrap();
    let art = load_art_from(
        &assets,
        &ArtSources { recipes: &[recipe.as_str()], reviews: Some(&[review.as_str()]), pack: Ok(&pack) },
    )
    .unwrap();
    let catalogue = art.catalogue("birdie").unwrap();
    let code = |pose: &str| catalogue.pose(pose).unwrap().grid.code;
    let bank = DataBank::build(&assets.maincpu, &art.catalogues);
    let mut program = assets.maincpu.clone();
    program.resize((DATA_BANK_END + 1) as usize, 0xff);
    for at in DATA_BANK_BASE..=DATA_BANK_END {
        program[at as usize] = bank.rb(at);
    }
    let header = bank.era_move_header(Birdie, EraFamily::Sf5, BREAK_TIME).expect("Break Time's header");
    let first = FrameRecord::from_header(&program, header).expect("a valid header grid");
    let walk = walk_stream(&program, Some(first), read_long(&program, header + 0x2c));
    let select = walk
        .calls
        .iter()
        .map(|&(_, routine)| routine)
        .find(|&routine| in_bank(routine) && program[routine as usize] == ROUTINE_BREAK_TIME)
        .expect("Break Time selects its stream");
    let mut lengths = Vec::new();
    // The plain stream keeps the stand-in, his ROM overhead wind-up (0x250c).
    for (branch, poses) in [(0, vec![0x250c]), (1, vec![code("headbutt_windup"), code("break_eat")])] {
        let stream = read_long(&program, select + 4 + 4 * branch);
        let walk = walk_stream(&program, None, stream);
        for f in &walk.frames {
            assert!(f.push.iter().all(|&e| e < 0x80), "branch {branch}: push box {:?} at {:#x}", f.push, f.addr);
        }
        let shown: Vec<u16> = walk.frames.iter().map(|f| f.code).collect();
        for pose in poses {
            assert!(shown.contains(&pose), "branch {branch} shows {pose:#06x}; it shows {shown:x?}");
        }
        // Each record shows (repeat + 1) * (duration + 1) frames.
        lengths.push(walk.path.iter().map(|&i| (u32::from(walk.frames[i].repeat) + 1) * (u32::from(walk.frames[i].duration) + 1)).sum::<u32>());
    }
    assert_eq!(lengths[0], lengths[1], "both streams last as long");
}
