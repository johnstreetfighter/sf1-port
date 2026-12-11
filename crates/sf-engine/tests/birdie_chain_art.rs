//! ES12 (#17): Birdie's chain moves show his approved chain poses.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use sf_engine::box_audit::{walk_stream, FrameRecord};
use sf_engine::data_bank::{DataBank, DATA_BANK_BASE, DATA_BANK_END};
use sf_engine::era::EraFamily;
use sf_engine::roster::TournamentFighter::Birdie;
use sf_video::art::{load_art_from, ArtSources, Catalogue};
use sf_video::art_pack::ArtPack;
use sf_video::romset::load_assets;

/// Murderer Chain and Bandit Chain (Alpha 0x2c and 0x2d), SF5's EX Hanging
/// Chain (0x22), and the What-If kit's aliases of the two Alpha chains.
const MOVES: [(&str, EraFamily, u8, &[&str]); 5] = [
    ("murderer chain", EraFamily::SfZ, 0x2c, &["chain_windup", "chain_throw", "chain_slack"]),
    ("bandit chain", EraFamily::SfZ, 0x2d, &["chain_windup", "chain_lash"]),
    ("EX hanging chain", EraFamily::Sf5, 0x22, &["chain_windup", "chain_rise"]),
    ("what-if murderer chain", EraFamily::Sf2, 0x1b, &["chain_windup", "chain_throw", "chain_slack"]),
    ("what-if hanging chain", EraFamily::Sf2, 0x21, &["chain_windup", "chain_lash"]),
];

fn read_long(rom: &[u8], at: u32) -> u32 {
    u32::from_be_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

#[test]
fn birdie_chain_moves_show_his_chain_poses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let roms = root.join("tools/reference/local/roms/sf");
    let pack = root.join("assets/sf1-port-art");
    if !roms.is_dir() || !pack.is_dir() {
        eprintln!("skipping: local ROMs and approved art pack required");
        return;
    }
    let assets = load_assets(roms, root.join("tools/reference/rom-manifest.json")).unwrap();
    let pack = ArtPack::open(&pack).unwrap();
    let recipe = fs::read_to_string(root.join("art/recipes/birdie.json")).unwrap();
    let review = fs::read_to_string(root.join("art/review/birdie.json")).unwrap();
    let art = load_art_from(
        &assets,
        &ArtSources { recipes: &[recipe.as_str()], reviews: Some(&[review.as_str()]), pack: Ok(&pack) },
    )
    .unwrap();
    let catalogue: &Catalogue = art.catalogue("birdie").expect("his approved set loads");
    let bank = DataBank::build(&assets.maincpu, &art.catalogues);
    assert!(bank.fighters().contains(&Birdie), "{:?}", bank.notes());
    let mut program = assets.maincpu.clone();
    program.resize((DATA_BANK_END + 1) as usize, 0xff);
    for at in DATA_BANK_BASE..=DATA_BANK_END {
        program[at as usize] = bank.rb(at);
    }
    for (name, family, slot, poses) in MOVES {
        let header = bank
            .era_move_header(Birdie, family, slot)
            .or_else(|| bank.move_header(Birdie, slot))
            .unwrap_or_else(|| panic!("{name}: no header"));
        let first = FrameRecord::from_header(&program, header).expect("a valid header grid");
        let walk = walk_stream(&program, Some(first), read_long(&program, header + 0x2c));
        // A push box must reach the grid's centre: an extent past it would
        // read as a byte over 0x7f and shove him across the stage.
        for f in &walk.frames {
            assert!(f.push.iter().all(|&e| e < 0x80), "{name}: push box {:?} at {:#x} does not reach its centre", f.push, f.addr);
        }
        let codes: BTreeSet<u16> = walk.frames.iter().map(|f| f.code).collect();
        for pose in poses {
            let code = catalogue.pose(pose).unwrap_or_else(|| panic!("his catalogue has {pose}")).grid.code;
            assert!(codes.contains(&code), "{name} shows {pose} ({code:#06x}); it shows {codes:x?}");
        }
    }
}
