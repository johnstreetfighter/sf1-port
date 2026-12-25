//! Each clock cost of the music program has a name in `music/cost.rs`: the
//! program's code adds no number to its clock itself.

use std::path::Path;

/// What `code` adds to the clock, by `spend(bus, …)` or `self.t += …`, that
/// has a number in it.
fn numbers_spent(code: &str) -> Vec<String> {
    let code: String = code
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" ");
    let mut found = Vec::new();
    for (start, end) in [(".spend(", ';'), (".t += ", ';')] {
        for (at, _) in code.match_indices(start) {
            let spent = &code[at + start.len()..];
            let spent = &spent[..spent.find(end).unwrap_or(spent.len())];
            // The end of a loop is told by its count: `again(index < 7)`.
            let spent: String = spent
                .split("cost::")
                .map(|part| match part.split_once('(') {
                    Some((_, rest)) => rest.split_once(')').map_or("", |(_, after)| after),
                    None => part,
                })
                .collect();
            let is_number =
                |word: &str| word.starts_with(|c: char| c.is_ascii_digit()) && word != "0";
            if spent
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(is_number)
            {
                found.push(spent);
            }
        }
    }
    found
}

#[test]
fn the_music_program_spends_no_number() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("music.rs")];
    for entry in std::fs::read_dir(src.join("music")).unwrap() {
        files.push(entry.unwrap().path());
    }
    assert!(files.len() > 8, "the program's files are here: {files:?}");
    let mut spent = 0;
    for file in files {
        let code = std::fs::read_to_string(&file).unwrap();
        spent += code.matches(".spend(").count();
        let found = numbers_spent(&code);
        assert!(found.is_empty(), "{}: {found:?}", file.display());
    }
    assert!(spent > 400, "the program spends its clock: {spent}");
}

#[test]
fn the_scan_finds_a_number() {
    for bad in [
        "self.spend(bus, 7 + 17);",
        "self.spend(bus, cost::CALL + 4);",
        "self.spend(\n    bus,\n    if on { 7 } else { 12 },\n);",
        "self.t += 11;",
        "self.spend(bus, cost::again(k < 7) + 13);",
    ] {
        assert_eq!(numbers_spent(bad).len(), 1, "{bad}");
    }
    for good in [
        "self.spend(bus, cost::CALL); // 17",
        "self.spend(bus, cost::mute::NEXT_OPERATOR + cost::again(k < 7));",
        "self.t += cost::NMI_ACCEPT;",
        "self.t += t_states;",
    ] {
        assert!(numbers_spent(good).is_empty(), "{good}");
    }
}
