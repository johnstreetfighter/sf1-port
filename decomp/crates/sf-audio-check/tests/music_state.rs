//! The music program's RAM projection. Its state region
//! (0xc000-0xc5cf) holds everything the program keeps: in every reference
//! RAM dump of the eight sound-test captures, the bytes past it are zero
//! except the stack's, near the top of RAM. And a single altered byte in
//! the state is reported where it is.

use sf_audio::music::projection::{Projection, STATE_END};
use sf_audio_check::{music_state_differences, read_music_state};

const CAPTURES: &str = "../../tools/reference/local/captures";
/// The lowest stack byte the comparison allows to be set: 0x80 below the
/// stack's top at 0xc800, more than the deepest the dumps show.
const STACK_FLOOR: usize = 0x780;

fn dumps() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let Ok(dirs) = std::fs::read_dir(CAPTURES) else {
        return out;
    };
    for dir in dirs {
        let dir = dir.unwrap().path();
        if !dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("sound-test-")
        {
            continue;
        }
        for f in std::fs::read_dir(&dir).unwrap() {
            let f = f.unwrap().path();
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            if name.starts_with("ram_") && name.ends_with("_music.bin") {
                out.push(f);
            }
        }
    }
    out.sort();
    out
}

#[test]
fn the_state_region_holds_everything_but_the_stack() {
    let dumps = dumps();
    if dumps.is_empty() {
        eprintln!("skipping: local reference captures not present");
        return;
    }
    let mut deepest = 0x800;
    for path in &dumps {
        let ram = std::fs::read(path).unwrap();
        assert_eq!(ram.len(), 0x800, "{}", path.display());
        for (i, &b) in ram.iter().enumerate().skip(STATE_END) {
            if b != 0 {
                assert!(
                    i >= STACK_FLOOR,
                    "{}: {:#06x} is {b:#04x}, outside the state region and below the stack",
                    path.display(),
                    0xc000 + i
                );
                deepest = deepest.min(i);
            }
        }
    }
    println!(
        "{} music RAM dumps: past the state region only the stack is set, down to {:#06x}",
        dumps.len(),
        0xc000 + deepest
    );
}

#[test]
fn an_altered_state_byte_is_reported_where_it_is() {
    let dumps = dumps();
    if dumps.is_empty() {
        eprintln!("skipping: local reference captures not present");
        return;
    }
    let path = &dumps[dumps.len() / 2];
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let frame: u32 = name["ram_".len()..name.len() - "_music.bin".len()]
        .parse()
        .unwrap();
    let reference = read_music_state(path.parent().unwrap(), frame).unwrap();
    assert!(music_state_differences(&reference, &reference).is_empty());
    let mut altered = reference.clone();
    altered.ram[0x123] ^= 0x40; // a channel byte
    assert_eq!(
        music_state_differences(&altered, &reference),
        [format!(
            "c123: native {:02x} reference {:02x}",
            altered.ram[0x123], reference.ram[0x123]
        )]
    );
    // Past the state region nothing is compared.
    let mut ram = std::fs::read(path).unwrap();
    ram[0x7f0] ^= 0xff;
    assert_eq!(Projection::from_ram(&ram), reference);
}
