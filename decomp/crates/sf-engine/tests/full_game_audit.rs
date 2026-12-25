//! The local coverage ledger confirms no
//! untranslated instruction and a disposition for every note. sf1-port's
//! full-game audit document, which the other test here checked, was not
//! copied; milestone 0's own audit is `sf-scenario`'s `milestone0_audit`.

use std::path::Path;

const LEDGER_JSON: &str = "../../tools/reference/local/coverage/ledger.json";

#[test]
fn local_ledger_json_confirms_zero_untranslated_and_complete_note_dispositions() {
    let json_path = Path::new(LEDGER_JSON);
    if !json_path.is_file() {
        eprintln!("skipping: local coverage ledger.json not present");
        return;
    }

    let raw = std::fs::read_to_string(json_path).expect("read ledger.json");
    let ledger: serde_json::Value = serde_json::from_str(&raw).expect("parse ledger.json");

    assert_eq!(
        ledger["scenario_count"].as_u64().expect("scenario_count"),
        137,
        "expected 137 scenarios in coverage ledger"
    );

    let cpu_totals = &ledger["cpu_totals"];
    for (cpu, expected_exec) in [("maincpu", 9287u64), ("audiocpu", 1394), ("audio2", 223)] {
        let executed = cpu_totals[cpu]["executed_pcs"]
            .as_u64()
            .expect("executed_pcs u64");
        let translated = cpu_totals[cpu]["translated_pcs"]
            .as_u64()
            .expect("translated_pcs u64");
        let untranslated = cpu_totals[cpu]["untranslated_pcs"]
            .as_u64()
            .expect("untranslated_pcs u64");
        assert_eq!(executed, expected_exec, "all-scenario {cpu} executed_pcs");
        assert_eq!(
            translated, expected_exec,
            "all-scenario {cpu} translated_pcs"
        );
        assert_eq!(
            untranslated, 0,
            "all-scenario {cpu} has {untranslated} untranslated PCs (expected 0)"
        );
    }

    let normal_totals = &ledger["normal_play_cpu_totals"];
    for (cpu, expected_exec) in [("maincpu", 8377u64), ("audiocpu", 1378), ("audio2", 223)] {
        let executed = normal_totals[cpu]["executed_pcs"]
            .as_u64()
            .expect("executed_pcs u64");
        let translated = normal_totals[cpu]["translated_pcs"]
            .as_u64()
            .expect("translated_pcs u64");
        let untranslated = normal_totals[cpu]["untranslated_pcs"]
            .as_u64()
            .expect("untranslated_pcs u64");
        assert_eq!(executed, expected_exec, "normal-play {cpu} executed_pcs");
        assert_eq!(
            translated, expected_exec,
            "normal-play {cpu} translated_pcs"
        );
        assert_eq!(
            untranslated, 0,
            "normal-play {cpu} has {untranslated} untranslated PCs (expected 0)"
        );
    }

    let doc_gaps = ledger["documented_gaps"]
        .as_array()
        .expect("documented_gaps array");
    assert!(
        doc_gaps.is_empty(),
        "expected 0 documented_gaps across all 137 scenarios, got {}",
        doc_gaps.len()
    );

    let undoc_all = ledger["undocumented_untranslated"]
        .as_array()
        .expect("undocumented_untranslated array");
    assert!(
        undoc_all.is_empty(),
        "expected 0 undocumented_untranslated across all 137 scenarios, got {}",
        undoc_all.len()
    );

    let note_sites = ledger["note_sites"].as_array().expect("note_sites array");
    assert_eq!(
        note_sites.len(),
        29,
        "25 original note sites, 2 raw-score guards, and 2 separate score stream guards"
    );
    for site in note_sites {
        let file = site["file"].as_str().unwrap_or("?");
        let line = site["line"].as_u64().unwrap_or(0);
        let disp = site["disposition"].as_str().unwrap_or("");
        assert!(
            !disp.is_empty(),
            "note site {file}:{line} is missing a disposition"
        );
        let reached = site["reached"].as_bool().expect("reached bool");
        assert!(
            !reached,
            "note site {file}:{line} is unexpectedly reached: {disp}"
        );
        assert!(
            disp.starts_with("Unreachable under MAME") || disp.starts_with("Deferred"),
            "unreached note site {file}:{line} has unexpected disposition: {disp}"
        );
    }
}
