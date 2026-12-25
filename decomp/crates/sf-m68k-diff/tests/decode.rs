//! The decoder reads every instruction of the game program's code map, at
//! the code map's length, and the emulator test's form table has every
//! form the program uses. `PRINT_CASES=1` prints the table's rows.

mod support;

use sf_m68k_diff::isa;

#[test]
fn every_code_map_instruction_decodes_at_its_length() {
    let roms = std::path::Path::new("../../tools/reference/local/roms/sf");
    if !roms.exists() {
        eprintln!("skipping: no ROM set");
        return;
    }
    let rom = sf_romset::load(roms).unwrap().assets.maincpu;
    let map = include_str!("../../../tools/reference/coverage/code-maincpu.txt");
    let mut wrong = Vec::new();
    let mut forms = std::collections::BTreeSet::new();
    for line in map
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut it = line.split_whitespace();
        let a = usize::from_str_radix(it.next().unwrap(), 16).unwrap();
        let n: u32 = it.next().unwrap().parse().unwrap();
        let words = isa::words(&rom[a..(a + 10).min(rom.len())]);
        match isa::decode(&words) {
            Some(i) if i.len == n => {
                if forms.insert(i.form()) && std::env::var("PRINT_CASES").is_ok() {
                    let w: Vec<String> = words[..n as usize / 2]
                        .iter()
                        .map(|w| format!("{w:#06x}"))
                        .collect();
                    println!("CASE (\"{}\", &[{}]),", i.form(), w.join(", "));
                }
            }
            Some(i) => wrong.push(format!("{a:06x}: length {} not {n}", i.len)),
            None => wrong.push(format!("{a:06x}: {:04x?} not decoded", &words[..2])),
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
    let table: std::collections::BTreeSet<&str> =
        support::forms::FORMS.iter().map(|f| f.0).collect();
    let missing: Vec<String> = forms
        .iter()
        .map(|f| f.to_string())
        .filter(|f| !table.contains(f.as_str()))
        .collect();
    assert!(missing.is_empty(), "forms without a case: {missing:?}");
    assert_eq!(
        table.len(),
        forms.len(),
        "the table has forms the program does not use"
    );
}
