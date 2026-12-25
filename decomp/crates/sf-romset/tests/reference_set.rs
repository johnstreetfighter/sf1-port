//! The player's real `sf` set matches the embedded manifest. Skipped when no
//! local set is present (the automated builds have no Capcom data).

use std::path::Path;

const ROMS: &str = "../../tools/reference/local/roms/sf";

#[test]
fn the_local_reference_set_loads_from_the_embedded_manifest() {
    let folder = Path::new(ROMS);
    if !folder.is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let set = sf_romset::load(folder).expect("the local set is the reference version");
    assert_eq!(set.files, sf_romset::file_names().len());
    assert_eq!(set.assets.maincpu.len(), 0x60000);
    assert_eq!(sf_romset::set_name().0, "sf");
}
