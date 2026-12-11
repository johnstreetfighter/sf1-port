//! Kage's drawings replace Ryu's frames in the Kage playtest (BC8, #34)
//! without changing how he plays.

use std::path::PathBuf;

use sf_host::roms::{self, Candidate};
use sf_video::art_pack::decode_png;
use sf_video::sprite_bank::SpriteBank;

#[path = "../src/kage_frames.rs"]
#[allow(dead_code)]
mod kage_frames;

use kage_frames::{apply, ryu_frames, KAGE_ART_PENS, POSES};

fn rom() -> Vec<u8> {
    let rom_dir = std::env::var_os("SF_EVIL_RYU_ROMS").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/reference/local/roms/sf")
    });
    roms::find(&[Candidate { label: rom_dir.display().to_string(), path: Some(rom_dir) }])
        .expect("the private playtest requires the local SF1 ROM set")
        .assets
        .maincpu
}

#[test]
fn kage_poses_load_in_his_pens() {
    let recipe: serde_json::Value =
        serde_json::from_str(include_str!("../../../art/pending-kage/kage.json")).unwrap();
    let review: serde_json::Value =
        serde_json::from_str(include_str!("../../../art/pending-review/kage.json")).unwrap();
    for pose in &POSES {
        let name = format!("rom-{:04x}", pose.code);
        let entry = recipe["poses"].as_array().unwrap().iter().find(|p| p["name"] == name.as_str()).unwrap();
        let crc = format!("{:08x}", crc32fast_hash(pose.png));
        assert_eq!(entry["pack"]["crc32"], crc.as_str(), "{name} is the approved file");
        assert_eq!(entry["anchor"][0], pose.anchor[0], "{name}'s anchor");
        assert_eq!(entry["anchor"][1], pose.anchor[1], "{name}'s anchor");
        let verdict = review.to_string();
        assert!(verdict.contains(&name), "{name} has a review verdict");
        let pens = decode_png(pose.png).unwrap();
        assert!(pens.pens.iter().any(|&p| p < 15), "{name} draws something");
    }
    let bonus: serde_json::Value = serde_json::from_str(include_str!("../../../art/bonus/kage.json")).unwrap();
    let words: Vec<u16> = bonus["pens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let rgb = u32::from_str_radix(p.as_str().unwrap().trim_start_matches('#'), 16).unwrap();
            (((rgb >> 20) & 0xf) << 8 | ((rgb >> 12) & 0xf) << 4 | ((rgb >> 4) & 0xf)) as u16
        })
        .collect();
    assert_eq!(words, KAGE_ART_PENS, "the playtest shows his poses in art/bonus/kage.json's pens");
}

fn crc32fast_hash(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

#[test]
fn kage_frames_cover_ryus_moves_and_keep_his_play() {
    let stock = rom();
    let mut patched = stock.clone();
    let mut bank = SpriteBank::new();
    let report = apply(&mut patched, &mut bank);
    let before = ryu_frames(&stock);
    let after = ryu_frames(&patched);
    assert_eq!(before.len(), after.len(), "the same frames");
    assert_eq!(report.records + report.headers, before.len(), "every frame his moves reach draws Kage");
    assert_eq!(report.placed.len(), 71, "Kage's 71 approved ROM-edit poses");
    assert!(report.kept.is_empty(), "every grid Ryu's moves reach has a Kage drawing");
    for (b, a) in before.iter().zip(&after) {
        assert_eq!(b.addr, a.addr);
        // Everything but the drawing is Ryu's.
        assert_eq!((b.repeat, b.duration, b.step_dy, b.step_dx), (a.repeat, a.duration, a.step_dy, a.step_dx));
        assert_eq!((b.push, b.tight, b.loose, b.attack), (a.push, a.tight, a.loose, a.attack), "boxes at {:#x}", b.addr);
        assert_eq!((b.flags, b.x_offset, b.hit_fn), (a.flags, a.x_offset, a.hit_fn));
        assert_eq!(b.attr & 0x03ff, a.attr & 0x03ff, "the palette row at {:#x}", b.addr);
        // The grid's centre stays where Ryu's was.
        let placed = report.placed.iter().find(|p| p.ryu.code == b.code).unwrap();
        assert_eq!(a.width(), b.width() + 2 * placed.margin.0);
        assert_eq!(a.height(), b.height() + 2 * placed.margin.1);
        assert_eq!(a.code, placed.kage.code, "the frame at {:#x} draws Kage's pose", b.addr);
        // A header places its grid's top absolutely: the top moves up by
        // the margin, so the centre stays.
        if b.header {
            let top = |rom: &[u8]| u16::from_be_bytes([rom[b.addr as usize + 4], rom[b.addr as usize + 5]]);
            assert_eq!(top(&patched), top(&stock).wrapping_sub(placed.margin.1 as u16), "the header at {:#x}", b.addr);
        }
    }
}
