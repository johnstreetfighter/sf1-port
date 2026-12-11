//! Kage's drawings replace Ryu's frames in the Kage playtest (BC8, #34)
//! without changing how he plays.

use std::path::PathBuf;

use sf_engine::box_audit::{walk_stream, FrameRecord};
use sf_engine::data_bank::{DataBank, DATA_BANK_BASE, DATA_BANK_END, KAGE_ART};
use sf_engine::era::EraFamily;
use sf_engine::roster::TournamentFighter;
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
    let report = apply(&mut patched, &mut bank, &[]);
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

fn long(memory: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(memory[at..at + 4].try_into().unwrap())
}

/// Every frame each of Ryu's SF5 moves plays (Kage's among them), header
/// first, its dispatched streams (Senha's charge levels, the Ryusokyaku's
/// strengths) walked in turn.
fn sf5_move_frames(bank: &DataBank, memory: &[u8]) -> Vec<(u8, Vec<FrameRecord>)> {
    use sf_engine::data_bank::{ROUTINE_KAGE_SENHA, ROUTINE_RYUSOKYAKU_VARIANT};
    let mut out = Vec::new();
    for slot in 0..=0xff {
        let Some(h) = bank.era_move_header(TournamentFighter::Ryu, EraFamily::Sf5, slot) else {
            continue;
        };
        let header = FrameRecord::from_header(memory, h).expect("a move header");
        let mut frames = vec![header.clone()];
        let mut pending = vec![(Some(header), long(memory, h as usize + 0x2c))];
        while let Some((header, start)) = pending.pop() {
            if start == 0 {
                continue;
            }
            let walk = walk_stream(memory, header, start);
            frames.extend(walk.frames.into_iter().filter(|f| !f.header));
            for (_, routine) in walk.calls {
                let count = match memory[routine as usize] {
                    ROUTINE_KAGE_SENHA => 4,
                    ROUTINE_RYUSOKYAKU_VARIANT => 5,
                    _ => 0,
                };
                for n in 0..count {
                    pending.push((None, long(memory, routine as usize + 4 + 4 * n)));
                }
            }
        }
        out.push((slot, frames));
    }
    out
}

/// `rom` with `bank` laid over the data bank's addresses.
fn memory(rom: &[u8], bank: &DataBank) -> Vec<u8> {
    let mut memory = rom.to_vec();
    memory.resize(DATA_BANK_END as usize + 1, 0xff);
    for at in DATA_BANK_BASE..=DATA_BANK_END {
        memory[at as usize] = bank.rb(at);
    }
    memory
}

#[test]
fn kage_own_move_drawings_play_in_his_moves_and_keep_them() {
    let mut rom = rom();
    let mut sprites = SpriteBank::new();
    let report = apply(&mut rom, &mut sprites, &[]);
    let kage = report.catalogue.expect("his own-move drawings");
    assert_eq!(kage.poses.len(), KAGE_ART.len());
    let drawn = DataBank::build(&rom, std::slice::from_ref(&kage));
    let stock = DataBank::build(&rom, &[]);
    let (drawn_memory, stock_memory) = (memory(&rom, &drawn), memory(&rom, &stock));
    let drawn_moves = sf5_move_frames(&drawn, &drawn_memory);
    let stock_moves = sf5_move_frames(&stock, &stock_memory);
    assert_eq!(drawn_moves.len(), stock_moves.len(), "the same moves");
    let banked = |a: u32| (DATA_BANK_BASE..=DATA_BANK_END).contains(&a);
    // A header places its grid's top absolutely: its centre's height.
    let centre = |f: &FrameRecord, memory: &[u8]| {
        let at = f.addr as usize;
        i32::from(u16::from_be_bytes([memory[at + 4], memory[at + 5]])) + f.height() as i32 / 2
    };
    let mut shown = std::collections::BTreeSet::new();
    for ((slot, a), (stock_slot, b)) in drawn_moves.iter().zip(&stock_moves) {
        assert_eq!(slot, stock_slot);
        assert_eq!(a.len(), b.len(), "move slot {slot:#x} plays the same frames");
        for (a, b) in a.iter().zip(b) {
            let at = format!("slot {slot:#x}, frame at {:#x}", b.addr);
            assert_eq!(
                (a.repeat, a.duration, a.step_dy, a.step_dx),
                (b.repeat, b.duration, b.step_dy, b.step_dx),
                "{at}"
            );
            assert_eq!(
                (a.push, a.tight, a.loose, a.attack),
                (b.push, b.tight, b.loose, b.attack),
                "boxes, {at}"
            );
            assert_eq!((a.flags, a.x_offset), (b.flags, b.x_offset), "{at}");
            assert_eq!(a.attr & 0x03ff, b.attr & 0x03ff, "palette, {at}");
            assert!(
                a.hit_fn == b.hit_fn || banked(a.hit_fn) && banked(b.hit_fn),
                "hit function, {at}"
            );
            // The grid grows evenly about the same centre.
            assert_eq!((a.width() - b.width()) % 2, 0, "{at}");
            assert_eq!((a.height() - b.height()) % 2, 0, "{at}");
            if a.header {
                assert_eq!(centre(a, &drawn_memory), centre(b, &stock_memory), "{at}");
            }
            if let Some(pose) = kage.poses.iter().find(|p| p.grid.code == a.code) {
                assert_eq!(
                    (a.rows, a.cols, a.big()),
                    (pose.grid.rows, pose.grid.cols, pose.grid.large),
                    "{at}"
                );
                shown.insert(pose.name.clone());
            }
        }
    }
    // Kage II's Raging Demon: the glide and finish the engine loads itself,
    // and the grab of the demon's own throw.
    for (at, name) in [(0x0e20, "ashura-senku@glide"), (0x09a8, "sgs-finish@victory")] {
        assert_eq!(stock.evil_ryu_frame(at), at);
        let copy = drawn.evil_ryu_frame(at) as usize;
        assert_ne!(copy, at as usize, "{name} stands in for {at:#x}");
        let (a, b) = (&drawn_memory[copy..copy + 0x20], &rom[at as usize..at as usize + 0x20]);
        let keep = |r: &[u8]| [&r[..2], &r[6..8], &r[10..]].concat();
        assert_eq!(keep(a), keep(b), "the record at {at:#x} keeps all but its grid");
        let pose = kage.pose(name).unwrap();
        assert_eq!((u16::from_be_bytes([a[2], a[3]]), a[8], a[9]), (pose.grid.code, pose.grid.rows, pose.grid.cols));
        shown.insert(name.to_owned());
    }
    assert_eq!(stock.evil_ryu_demon_throw(), None);
    let demon = drawn.evil_ryu_demon_throw().expect("Kage II's demon throws with his grab");
    let throw = drawn.throw_entry(TournamentFighter::Ryu).unwrap();
    // His ordinary throw sits later in the bank (his own Ryusokyaku comes
    // first) but plays as before.
    let before = stock.throw_entry(TournamentFighter::Ryu).unwrap();
    for (a, b) in [(throw.throw_header, before.throw_header), (throw.thrown_header, before.thrown_header)] {
        let walk = |memory: &[u8], h: u32| {
            let header = FrameRecord::from_header(memory, h).unwrap();
            let start = u32::from_be_bytes(memory[h as usize + 0x2c..h as usize + 0x30].try_into().unwrap());
            let frames = walk_stream(memory, Some(header.clone()), start).frames;
            std::iter::once(header).chain(frames).map(|f| (f.code, f.rows, f.cols, f.duration, f.push, f.flags)).collect::<Vec<_>>()
        };
        assert_eq!(walk(&drawn_memory, a), walk(&stock_memory, b), "his ordinary throw is unchanged");
    }
    let grab = FrameRecord::from_header(&drawn_memory, demon.throw_header).unwrap();
    let ordinary = FrameRecord::from_header(&drawn_memory, throw.throw_header).unwrap();
    let pose = kage.pose("sgs-grab@grab").unwrap();
    assert_eq!((grab.code, grab.rows, grab.cols), (pose.grid.code, pose.grid.rows, pose.grid.cols));
    assert_eq!((grab.push, grab.duration, grab.flags, grab.x_offset), (ordinary.push, ordinary.duration, ordinary.flags, ordinary.x_offset));
    shown.insert("sgs-grab@grab".to_owned());
    let missing: Vec<_> =
        kage.poses.iter().map(|p| &p.name).filter(|n| !shown.contains(*n)).collect();
    assert!(missing.is_empty(), "every own-move drawing plays in his moves; {missing:?} do not");
    // Without his drawings, the SF4 kit's Ryusokyaku is unchanged.
    let ryusokyaku = |bank: &DataBank| bank.era_move_header(TournamentFighter::Ryu, EraFamily::Sf4, 0x21);
    assert_eq!(ryusokyaku(&stock), ryusokyaku(&drawn));
}
