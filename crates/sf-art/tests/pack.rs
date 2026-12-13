//! Ticket #169 (`AP5`): from a generated picture to the art pack, and the
//! record of what generation cost.
//!
//! - **Reduction.** A candidate becomes the fighter's pens: hard alpha,
//!   each opaque pixel the nearest of his opaque pens (never pen 15),
//!   cropped to what is opaque.
//! - **The ledger.** Every committed generation call is fully recorded, no
//!   month of the plan passes 90% of the allowance, and every generated
//!   pose a recipe names is a kept candidate in the ledger with the same
//!   checksum.
//! - **Derived poses (#170, AP6).** A pose made from another fighter's kept
//!   one, as Ken's throw is from Ryu's, names its source file and what was
//!   changed, and costs no generations.
//! - **Pens that share a colour (#175, AP11).** Geki's body blue (pen 14) is
//!   also his teleport smoke's colour (pen 6), so a picture cannot tell them
//!   apart; it goes to the pen his stance draws.

use std::path::Path;

use sf_art::ledger::{self, cycle, Ledger, CAP};
use sf_art::pack::{crop_to_opaque, default_anchor, reduce, reduce_canvas, stance_pens, Rgba};
use sf_engine::roster::TournamentFighter;
use sf_video::romset::load_assets;
use sf_video::art::{Pens, TRANSPARENT};
use sf_video::art_pack::ArtPack;

const COLOURS: [u32; 16] = [
    0xff000000, 0xff664400, 0xff996644, 0xffcc9977, 0xffddaa88, 0xffddccaa, 0xffbbbbbb, 0xff777777, 0xff999999,
    0xff555555, 0xff444444, 0xff440044, 0xff660099, 0xff990088, 0xffbb00bb, 0xff111111,
];

fn rgba(width: usize, pixels: &[[u8; 4]]) -> Rgba {
    Rgba { width, height: pixels.len() / width, bytes: pixels.concat() }
}

#[test]
fn a_candidate_is_reduced_to_his_pens_and_cropped() {
    const CLEAR: [u8; 4] = [0, 0, 0, 0];
    let picture = rgba(
        4,
        &[
            CLEAR, CLEAR, CLEAR, CLEAR,
            CLEAR, [0x66, 0x44, 0x00, 255], [0x00, 0x00, 0x00, 255], CLEAR,
            // #121212 is nearest his black, not the transparent pen's
            // #111111; a half-clear pixel is opaque, a mostly clear one
            // is not.
            CLEAR, [0x12, 0x12, 0x12, 255], [0xbb, 0x00, 0xbb, 128], [0xff, 0xff, 0xff, 127],
            CLEAR, CLEAR, CLEAR, CLEAR,
        ],
    );
    let r = reduce(&picture, &COLOURS, &[0; 16]).unwrap();
    assert_eq!(r.pens, Pens { width: 2, height: 2, pens: vec![1, 0, 0, 14] });
    assert_eq!((r.exact, r.nearest, r.soft_alpha), (3, 1, 2));
    assert!(!r.pens.pens.contains(&TRANSPARENT), "#121212 never becomes the transparent pen");
    assert!(reduce(&rgba(1, &[CLEAR]), &COLOURS, &[0; 16]).is_err(), "nothing opaque");

    // Its first anchor centres it on him with its lowest row on the ground.
    let tall = Pens { width: 63, height: 91, pens: vec![1; 63 * 91] };
    assert_eq!(default_anchor(&tall), [-31, -91]);
    let blank = Pens { width: 3, height: 3, pens: vec![TRANSPARENT; 9] };
    assert_eq!(crop_to_opaque(&blank).pens, Vec::<u8>::new());
}

/// A drawing laid on a ROM pose's whole grid keeps its canvas, transparent
/// margins and all, so its grid centre can stay the ROM pose's (ES12).
#[test]
fn a_kept_canvas_is_reduced_without_cropping() {
    const CLEAR: [u8; 4] = [0, 0, 0, 0];
    let picture = rgba(3, &[CLEAR, CLEAR, CLEAR, CLEAR, [0x66, 0x44, 0x00, 255], CLEAR]);
    let r = reduce_canvas(&picture, &COLOURS, &[0; 16]).unwrap();
    assert_eq!(r.pens, Pens { width: 3, height: 2, pens: vec![TRANSPARENT, TRANSPARENT, TRANSPARENT, TRANSPARENT, 1, TRANSPARENT] });
    assert_eq!(reduce(&picture, &COLOURS, &[0; 16]).unwrap().pens, Pens { width: 1, height: 1, pens: vec![1] });
    assert!(reduce_canvas(&rgba(1, &[CLEAR]), &COLOURS, &[0; 16]).is_err(), "nothing opaque");
}

/// Ticket #175 (`AP11`): where two of his pens share a colour, a pixel of
/// that colour (or nearest it) takes the one his stance draws more of; with
/// nothing to go on, the lower pen, as before.
#[test]
fn a_colour_two_pens_share_goes_to_the_pen_his_stance_draws() {
    let mut colours = COLOURS;
    colours[6] = 0xff6666bb;
    colours[14] = 0xff6666bb;
    let picture = rgba(2, &[[0x66, 0x66, 0xbb, 255], [0x67, 0x66, 0xbb, 255]]);
    let mut drawn = [0; 16];
    drawn[14] = 40;
    assert_eq!(reduce(&picture, &colours, &drawn).unwrap().pens.pens, [14, 14]);
    assert_eq!(reduce(&picture, &colours, &[0; 16]).unwrap().pens.pens, [6, 6]);
}

/// Geki's stance draws his body blue in pen 14 and never pen 6, his smoke's.
#[test]
fn gekis_stance_draws_his_blue_in_pen_14() {
    let roms = Path::new("../../tools/reference/local/roms/sf");
    if !roms.is_dir() {
        eprintln!("skipping: local ROM set not present");
        return;
    }
    let rom = load_assets(roms, "../../tools/reference/rom-manifest.json").unwrap();
    let drawn = stance_pens(&rom, TournamentFighter::Geki);
    assert!(drawn[14] > 0 && drawn[6] == 0, "{drawn:?}");
    assert!(drawn[15] > 0, "his stance's grid has clear pixels too");
}

#[test]
fn a_call_falls_in_the_month_of_the_plan_it_was_made_in() {
    assert_eq!(cycle("2026-11-03T00:33:30Z").unwrap(), "2026-10-27");
    assert_eq!(cycle("2026-11-26T23:59:59Z").unwrap(), "2026-10-27");
    assert_eq!(cycle("2026-11-27T00:00:00Z").unwrap(), "2026-11-27");
    assert_eq!(cycle("2027-01-05T10:00:00Z").unwrap(), "2026-12-27");
    assert!(cycle("yesterday").is_err());
    assert_eq!(CAP, 2_000);
}

/// Ticket #337: the 3.0 title's SUPER and RISING are in the art pack, in the
/// five pens of the edition's palette, and each is the kept candidate of an
/// agy round in the ledger with the same checksum.
#[test]
fn the_title_pieces_are_in_the_pack_and_the_ledger() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ledger = Ledger::load(&root.join("art/generations/title.json")).unwrap();
    ledger::check(std::slice::from_ref(&ledger)).unwrap();
    let pack = ArtPack::open(&root.join("assets/sf1-port-art")).unwrap();
    for (name, size) in [("super", (234, 101)), ("rising", (234, 14))] {
        let piece = pack.pose("title", name).unwrap_or_else(|| panic!("the pack holds title/{name}"));
        assert_eq!((piece.pens.width, piece.pens.height), size, "{name}");
        assert!(piece.pens.pens.iter().all(|&p| p < 5 || p == TRANSPARENT), "{name} uses pens 0 to 4 and the clear pen");
        let crc = format!("{:08x}", piece.crc32);
        assert!(ledger::kept(std::slice::from_ref(&ledger), "title", name, &crc), "{name} ({crc}) is a kept candidate in the ledger");
    }
    assert!(ledger.calls.iter().all(|c| c.unit == ledger::Unit::AntigravityImages && !c.prompt.is_empty()));
    // Every image the rounds made is recorded, kept or not: 14 in all.
    assert_eq!(
        ledger.calls.iter().map(|c| (c.job.as_str(), c.candidates, c.kept.len())).collect::<Vec<_>>(),
        [
            ("super_da2527", 3, 0),
            ("super_c1efd9", 3, 1),
            ("rising_A_93e554", 2, 0),
            ("rising_B_9badb6", 2, 0),
            ("rising_C_bb3c4c", 2, 0),
            ("rising_D_269a2b", 2, 1),
        ]
    );
    assert_eq!(ledger.calls.iter().map(|c| c.cost).sum::<u32>(), 14);
    assert!(ledger.calls.iter().all(|c| c.cost == c.candidates));
}

#[test]
fn the_committed_ledgers_are_complete_and_within_the_cap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art");
    let read = |dir: &str| -> Vec<(String, String)> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "json") {
                out.push((e.path().display().to_string(), std::fs::read_to_string(e.path()).unwrap()));
            }
        }
        out
    };
    let ledgers: Vec<Ledger> = read("generations").iter().map(|(p, t)| serde_json::from_str(t).unwrap_or_else(|e| panic!("{p}: {e}"))).collect();
    ledger::check(&ledgers).unwrap();
    for (month, spent) in ledger::by_cycle(&ledgers).unwrap() {
        println!("the month from {month}: {spent} of {CAP}");
    }
    // Every pack pose in a recipe is a kept candidate with its checksum,
    // derived from one, or adapted (ADR-0029).
    for (path, text) in read("recipes") {
        let recipe: serde_json::Value = serde_json::from_str(&text).unwrap();
        let fighter = recipe["fighter"].as_str().unwrap();
        for pose in recipe["poses"].as_array().unwrap() {
            let Some(crc) = pose["pack"]["crc32"].as_str() else { continue };
            let name = pose["name"].as_str().unwrap();
            assert!(
                ledger::recorded(&ledgers, fighter, name, crc),
                "{path}: {fighter} {name} {crc} is a pack pose but no ledger keeps, derives or adapts that file"
            );
        }
    }
}

#[test]
fn a_ledger_past_the_cap_or_missing_a_record_is_refused() {
    let call = |at: &str, cost: u32, references: &str| {
        format!(
            r##"{{ "at": "{at}", "move": "m", "tool": "t", "job": "j", "cost": {cost}, "canvas": [128, 128], "seed": 1,
                 "palette": ["#000000"], "references": [{references}], "prompt": "p", "candidates": 4 }}"##
        )
    };
    let rom_ref = r#"{ "rom": { "code": "0x2c00", "large": true, "rows": 3, "cols": 1 }, "usage": "u" }"#;
    let ledger = |calls: &[String]| -> Ledger {
        serde_json::from_str(&format!(r#"{{ "fighter": "f", "calls": [{}] }}"#, calls.join(","))).unwrap()
    };
    let within = ledger(&[call("2026-11-03T00:00:00Z", 1_000, rom_ref), call("2026-11-26T00:00:00Z", 1_000, rom_ref)]);
    ledger::check(&[within]).unwrap();
    let past = ledger(&[call("2026-11-03T00:00:00Z", 1_000, rom_ref), call("2026-11-26T00:00:00Z", 1_010, rom_ref)]);
    assert!(ledger::check(&[past]).unwrap_err().contains("past the cap of 2000"));
    // The next month starts afresh on the 27th.
    let next = ledger(&[call("2026-11-26T00:00:00Z", 2_000, rom_ref), call("2026-11-27T00:00:00Z", 2_000, rom_ref)]);
    ledger::check(&[next]).unwrap();
    let neither = ledger(&[call("2026-11-03T00:00:00Z", 10, r#"{ "usage": "u" }"#)]);
    assert!(ledger::check(&[neither]).unwrap_err().contains("must be a ROM pose or a candidate"));
    let free = ledger(&[call("2026-11-03T00:00:00Z", 0, rom_ref)]);
    assert!(ledger::check(&[free]).unwrap_err().contains("must all be recorded"));
}

#[test]
fn an_adapted_pose_must_name_its_source_and_what_was_changed() {
    let ledger = |set: &str, touch_ups: &str| -> Ledger {
        serde_json::from_str(&format!(
            r#"{{ "fighter": "mike", "calls": [], "adapted": [{{ "pose": "crouching_block", "crc32": "25e0fff6",
                 "from": {{ "set": "{set}", "file": "A-Mike/sff.sff", "group": 121, "image": 0 }}, "touch_ups": [{touch_ups}] }}] }}"#
        ))
        .unwrap()
    };
    let good = ledger("Falchion22's MUGEN Street Fighter", r#""mapped to his pens""#);
    ledger::check(std::slice::from_ref(&good)).unwrap();
    assert!(ledger::recorded(&[good], "mike", "crouching_block", "25e0fff6"));
    assert!(ledger::check(&[ledger("", r#""mapped to his pens""#)]).unwrap_err().contains("the set and file"));
    assert!(ledger::check(&[ledger("Falchion22's MUGEN Street Fighter", "")]).unwrap_err().contains("what was changed"));
}

#[test]
fn a_derived_pose_must_come_from_a_kept_one() {
    let source: Ledger = serde_json::from_str(
        r##"{ "fighter": "ryu", "calls": [{ "at": "2026-11-03T00:00:00Z", "move": "throw", "tool": "t", "job": "j", "cost": 10,
             "canvas": [108, 108], "seed": 1, "palette": ["#000000"], "prompt": "p", "candidates": 4,
             "references": [{ "rom": { "code": "0x0063", "large": true, "rows": 2, "cols": 1 }, "usage": "u" }],
             "kept": [{ "candidate": 2, "pose": "throw_turn", "crc32": "cc3890e5" }] }] }"##,
    )
    .unwrap();
    let derived = |crc: &str, touch_ups: &str| -> Ledger {
        serde_json::from_str(&format!(
            r#"{{ "fighter": "ken", "calls": [], "derived": [{{ "pose": "throw_turn", "crc32": "8ae7a3bb",
                 "from": {{ "fighter": "ryu", "pose": "throw_turn", "crc32": "{crc}" }}, "touch_ups": [{touch_ups}] }}] }}"#
        ))
        .unwrap()
    };
    ledger::check(&[source.clone(), derived("cc3890e5", r#""recoloured""#)]).unwrap();
    // From a file no call kept, or with nothing said of what changed.
    let stale = ledger::check(&[source.clone(), derived("3ba39388", r#""recoloured""#)]).unwrap_err();
    assert!(stale.contains("which no call kept"), "{stale}");
    let silent = ledger::check(&[source, derived("cc3890e5", "")]).unwrap_err();
    assert!(silent.contains("must be recorded"), "{silent}");
}

#[test]
fn a_drawn_pose_must_name_its_rom_pose_and_what_was_drawn() {
    let ledger = |code: &str, touch_ups: &str| -> Ledger {
        serde_json::from_str(&format!(
            r#"{{ "fighter": "birdie", "calls": [], "drawn": [{{ "pose": "chain_throw", "crc32": "0badf00d",
                 "rom": {{ "code": "{code}", "large": true, "rows": 3, "cols": 2 }}, "touch_ups": [{touch_ups}] }}] }}"#
        ))
        .unwrap()
    };
    let good = ledger("0x26a0", r#""his chain drawn from his fists in his steel pens""#);
    ledger::check(std::slice::from_ref(&good)).unwrap();
    assert!(ledger::recorded(&[good], "birdie", "chain_throw", "0badf00d"));
    let silent = ledger::check(&[ledger("0x26a0", "")]).unwrap_err();
    assert!(silent.contains("what was drawn"), "{silent}");
}

#[test]
fn openart_calls_name_uploads_and_stay_outside_the_cap() {
    let ledger = |calls: &str| -> Ledger { serde_json::from_str(&format!(r#"{{ "fighter": "bison", "calls": [{calls}] }}"#)).unwrap() };
    let call = |unit: &str, cost: u32, reference: &str| {
        format!(
            r##"{{ "at": "2026-12-11T00:00:00Z", "move": "m", "tool": "OpenArt nano-banana-3", "job": "j", "cost": {cost}, {unit}
                 "canvas": [1344, 756], "seed": 0, "palette": ["#000000"], "references": [{reference}], "prompt": "p", "candidates": 2 }}"##
        )
    };
    let upload = r#"{ "upload": "RUNOyvCq0OwlIKsLeFPx: his stance and fierce punch", "usage": "design" }"#;
    let openart = r#""unit": "openart-credits","#;
    // 3,000 credits in a month is not 3,000 generations.
    let big = ledger(&call(openart, 3_000, upload));
    ledger::check(std::slice::from_ref(&big)).unwrap();
    assert!(ledger::by_cycle(&[big.clone()]).unwrap().is_empty());
    assert_eq!(ledger::credits_by_move(&big)["m"], 3_000);
    assert!(big.by_move().is_empty());
    // A PixelLab call may not name an upload.
    let pixellab = ledger(&call("", 5, upload));
    assert!(ledger::check(&[pixellab]).unwrap_err().contains("only OpenArt and Antigravity calls name uploads"));
    // A reference is one kind, never two.
    let both = r#"{ "upload": "x", "candidate": "j#0", "usage": "u" }"#;
    assert!(ledger::check(&[ledger(&call(openart, 30, both))]).unwrap_err().contains("must be a ROM pose or a candidate"));
}

#[test]
fn antigravity_calls_count_images_outside_the_cap_and_credits() {
    let text = r##"{ "fighter": "bison", "calls": [{ "at": "2026-12-12T22:00:00Z", "move": "standing kicks",
        "tool": "Antigravity CLI generate_image (Nano Banana 3)", "job": "86ea5426", "cost": 2, "unit": "antigravity-images",
        "canvas": [1344, 756], "seed": 0, "palette": ["#000000"],
        "references": [{ "upload": "2d711642b726: his stance and fierce punch", "usage": "design" }], "prompt": "p", "candidates": 2 }] }"##;
    let l: Ledger = serde_json::from_str(text).unwrap();
    ledger::check(std::slice::from_ref(&l)).unwrap();
    assert_eq!(ledger::antigravity_by_move(&l)["standing kicks"], 2);
    assert!(ledger::credits_by_move(&l).is_empty());
    assert!(l.by_move().is_empty());
    assert!(ledger::by_cycle(&[l]).unwrap().is_empty());
}

