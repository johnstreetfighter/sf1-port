//! M. Bison's approved art loads in the game (BC9, #35): his recipe and
//! review are embedded with the tournament fighters', and the art pack's
//! manifest lists his poses, so the game builds his catalogue into the
//! extended sprite bank.

use std::path::Path;

use sf_host::art::{load_from, RECIPES, REVIEWS};
use sf_host::log::Log;
use sf_video::art::Source;
use sf_video::art_pack::ArtPack;
use sf_video::romset::load_assets;
use sf_video::sprite_bank::ROM_SPRITE_TILES;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const PACK: &str = "../../assets/sf1-port-art";

#[test]
fn bisons_catalogue_loads_from_the_embedded_recipe_and_the_art_pack() {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: the local ROM set is missing");
        return;
    }
    let assets = load_assets(Path::new(ROMS), MANIFEST).expect("the ROM set loads");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let log_path = std::env::temp_dir().join("sf1-port-bison-art-test.log");
    let mut log = Log::create(&log_path);
    let art = load_from(&assets, &RECIPES, &REVIEWS, Ok(pack), &mut log).expect("the art loads");

    assert!(
        !art.kept.iter().any(|(fighter, _)| fighter == "bison"),
        "Bison keeps no ROM art: {:?}",
        art.kept
    );
    let bison = art.catalogue("bison").expect("Bison's catalogue");
    assert_eq!(bison.poses.len(), 68, "his 68 approved poses");
    assert_eq!(bison.moves.len(), 48, "his 48 moves");
    for pose in &bison.poses {
        assert_eq!(pose.source, Source::Pack, "{} is generated", pose.name);
        assert!(
            usize::from(pose.grid.code) >= ROM_SPRITE_TILES,
            "{} is placed in the extended sprite bank",
            pose.name
        );
    }
    // The tournament fighters' art is unchanged by his.
    for fighter in ["ryu", "ken", "sagat", "adon"] {
        assert!(art.catalogue(fighter).is_some(), "{fighter} still loads");
    }
}
