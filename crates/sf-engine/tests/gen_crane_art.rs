//! ES13 (#18): Gen's Crane stance shows his approved Crane drawings in its
//! idle, walks and crouch, and in the specials that start from it, with
//! boxes that still reach his centre and the ROM walk's timing and steps.
use std::fs;
use std::path::Path;

use sf_engine::box_audit::{walk_stream, FrameRecord, StreamWalk};
use sf_engine::data_bank::{DataBank, DATA_BANK_BASE, DATA_BANK_END};
use sf_engine::roster::TournamentFighter::Gen;
use sf_video::art::{load_art_from, ArtSources, Catalogue};
use sf_video::art_pack::ArtPack;
use sf_video::romset::load_assets;

/// His ROM move table and the walk headers the Crane walks copy.
const ROM_TABLE: u32 = 0x1782c;
const CRANE_IDLE: u8 = 0x28;
const JAKOUHA: u8 = 0x2b;
const OUGA: u8 = 0x2f;
const CRANE_WALK_FORWARD: u8 = 0x25;
const CRANE_WALK_BACK: u8 = 0x26;
const CRANE_CROUCH: u8 = 0x27;

fn read_long(rom: &[u8], at: u32) -> u32 {
    u32::from_be_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

fn walk(program: &[u8], header: u32) -> StreamWalk {
    let first = FrameRecord::from_header(program, header).expect("a valid header grid");
    walk_stream(program, Some(first), read_long(program, header + 0x2c))
}

/// Each played frame's timing and step, in path order.
fn cadence(w: &StreamWalk) -> Vec<(u8, u8, i8)> {
    w.path.iter().map(|&i| (w.frames[i].repeat, w.frames[i].duration, w.frames[i].step_dx)).collect()
}

#[test]
fn gen_crane_stance_shows_his_crane_drawings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let roms = root.join("tools/reference/local/roms/sf");
    let pack = root.join("assets/sf1-port-art");
    if !roms.is_dir() || !pack.is_dir() {
        eprintln!("skipping: local ROMs and approved art pack required");
        return;
    }
    let assets = load_assets(roms, root.join("tools/reference/rom-manifest.json")).unwrap();
    let pack = ArtPack::open(&pack).unwrap();
    let recipe = fs::read_to_string(root.join("art/recipes/gen.json")).unwrap();
    let review = fs::read_to_string(root.join("art/review/gen.json")).unwrap();
    let art = load_art_from(
        &assets,
        &ArtSources { recipes: &[recipe.as_str()], reviews: Some(&[review.as_str()]), pack: Ok(&pack) },
    )
    .unwrap();
    let catalogue: &Catalogue = art.catalogue("gen").expect("his approved set loads");
    let code = |pose: &str| catalogue.pose(pose).unwrap_or_else(|| panic!("his catalogue has {pose}")).grid.code;
    let (idle, crouch) = (code("crane_idle"), code("crane_crouch"));
    let bank = DataBank::build(&assets.maincpu, &art.catalogues);
    assert!(bank.fighters().contains(&Gen), "{:?}", bank.notes());
    let mut program = assets.maincpu.clone();
    program.resize((DATA_BANK_END + 1) as usize, 0xff);
    for at in DATA_BANK_BASE..=DATA_BANK_END {
        program[at as usize] = bank.rb(at);
    }
    let header = |id: u8| bank.move_header(Gen, id).unwrap_or_else(|| panic!("no header {id:#04x}"));

    // The idle, and the two specials that start from his Crane guard.
    for (name, id) in [("crane idle", CRANE_IDLE), ("jakouha", JAKOUHA), ("ouga", OUGA)] {
        let first = FrameRecord::from_header(&program, header(id)).expect("a valid header grid");
        assert_eq!(first.code, idle, "{name} starts on his Crane stance");
        // A push box must reach the grid's centre: an extent past it would
        // read as a byte over 0x7f and shove him across the stage.
        assert!(first.push.iter().all(|&e| e < 0x80), "{name}: push box {:?}", first.push);
    }

    // The walks: every frame his Crane stance, the ROM walk's cadence.
    for (name, id, rom_id) in [("walk forward", CRANE_WALK_FORWARD, 2u32), ("walk back", CRANE_WALK_BACK, 3)] {
        let crane = walk(&program, header(id));
        let rom = walk(&program, ROM_TABLE + rom_id * 0x30);
        assert!(!crane.frames.is_empty());
        for f in &crane.frames {
            assert_eq!(f.code, idle, "{name}: frame at {:#x} is his Crane stance", f.addr);
            assert!(f.push.iter().all(|&e| e < 0x80), "{name}: push box {:?} at {:#x}", f.push, f.addr);
        }
        assert_eq!(cadence(&crane), cadence(&rom), "{name} keeps his ROM walk's timing and steps");
        // The hop: one frame up two pixels, the next back down.
        let dys: Vec<i8> = crane.path.iter().map(|&i| crane.frames[i].step_dy).collect();
        assert_eq!(dys.iter().map(|&d| i32::from(d)).sum::<i32>() % 2, 0, "{name}: {dys:?}");
        assert!(dys.contains(&-2) && dys.contains(&2), "{name} hops: {dys:?}");
    }

    let first = FrameRecord::from_header(&program, header(CRANE_CROUCH)).expect("a valid header grid");
    assert_eq!(first.code, crouch, "his Crane crouch");
    assert!(first.push.iter().all(|&e| e < 0x80), "crane crouch: push box {:?}", first.push);
}
