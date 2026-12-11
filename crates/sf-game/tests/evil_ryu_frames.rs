//! Evil Ryu's Satsui drawings play in his moves in his playtests (BC8, #34)
//! without changing how he plays.

use std::collections::BTreeSet;
use std::path::PathBuf;

use sf_engine::box_audit::{walk_stream, FrameRecord};
use sf_engine::config::EvilRyuPlaytest;
use sf_engine::data_bank::{
    DataBank, DATA_BANK_BASE, DATA_BANK_END, EVIL_RYU_ART, ROUTINE_KAGE_SENHA,
    ROUTINE_RYUSOKYAKU_VARIANT,
};
use sf_engine::era::EraFamily;
use sf_engine::roster::TournamentFighter::Ryu;
use sf_host::roms::{self, Candidate};
use sf_video::art::Catalogue;
use sf_video::romset::Assets;
use sf_video::sprite_bank::SpriteBank;

#[path = "../src/evil_ryu_art.rs"]
#[allow(dead_code)]
mod evil_ryu_art;

#[path = "../src/kage_frames.rs"]
#[allow(dead_code)]
mod kage_frames;

fn assets() -> Assets {
    let rom_dir = std::env::var_os("SF_EVIL_RYU_ROMS").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/reference/local/roms/sf")
    });
    roms::find(&[Candidate { label: rom_dir.display().to_string(), path: Some(rom_dir) }])
        .expect("the private playtest requires the local SF1 ROM set")
        .assets
}

fn long(memory: &[u8], at: u32) -> u32 {
    u32::from_be_bytes(memory[at as usize..at as usize + 4].try_into().unwrap())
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

/// Every frame the move at header `h` plays, header first, its dispatched
/// streams (Senha's charge levels, the Ryusokyaku's strengths) walked too.
fn move_frames(memory: &[u8], h: u32) -> Vec<FrameRecord> {
    let header = FrameRecord::from_header(memory, h).expect("a move header");
    let mut frames = vec![header.clone()];
    let mut pending = vec![(Some(header), long(memory, h + 0x2c))];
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
                pending.push((None, long(memory, routine + 4 + 4 * n)));
            }
        }
    }
    frames
}

/// Every move header Ryu's table and era slots hold in `bank`.
fn ryu_headers(bank: &DataBank) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for id in 0..=0xff {
        if let Some(h) = bank.move_header(Ryu, id).filter(|&h| h != 0) {
            out.push((format!("move {id:#x}"), h));
        }
    }
    for family in [EraFamily::Sf2, EraFamily::SfZ, EraFamily::Sf3, EraFamily::Sf4, EraFamily::Sf5, EraFamily::Sf6] {
        for slot in 0..=0xff {
            if let Some(h) = bank.era_move_header(Ryu, family, slot).filter(|&h| h != 0) {
                out.push((format!("{family:?} slot {slot:#x}"), h));
            }
        }
    }
    out
}

/// `a` plays as `b` does: the same timing, steps, boxes, flags and hits,
/// on a grid grown evenly about the same centre. Returns the drawing it
/// shows, if `art` has it.
fn same_play<'a>(a: &FrameRecord, b: &FrameRecord, at: &str, a_memory: &[u8], b_memory: &[u8], art: &'a Catalogue) -> Option<&'a str> {
    let banked = |x: u32| (DATA_BANK_BASE..=DATA_BANK_END).contains(&x);
    assert_eq!((a.repeat, a.duration, a.step_dy, a.step_dx), (b.repeat, b.duration, b.step_dy, b.step_dx), "{at}");
    assert_eq!((a.push, a.tight, a.loose, a.attack), (b.push, b.tight, b.loose, b.attack), "boxes, {at}");
    assert_eq!((a.flags, a.x_offset), (b.flags, b.x_offset), "{at}");
    assert_eq!(a.attr & 0x03ff, b.attr & 0x03ff, "palette, {at}");
    assert!(a.hit_fn == b.hit_fn || banked(a.hit_fn) && banked(b.hit_fn), "hit function, {at}");
    assert_eq!((a.width() - b.width()) % 2, 0, "{at}");
    assert_eq!((a.height() - b.height()) % 2, 0, "{at}");
    if a.header {
        // A header places its grid's top absolutely: compare centres.
        let centre = |f: &FrameRecord, memory: &[u8]| {
            let top = u16::from_be_bytes([memory[f.addr as usize + 4], memory[f.addr as usize + 5]]);
            i32::from(top) + f.height() as i32 / 2
        };
        assert_eq!(centre(a, a_memory), centre(b, b_memory), "header centre, {at}");
    }
    let pose = art.poses.iter().find(|p| p.grid.code == a.code)?;
    assert_eq!((a.rows, a.cols, a.big()), (pose.grid.rows, pose.grid.cols, pose.grid.large), "{at}");
    Some(pose.name.as_str())
}

fn build(assets: &Assets) -> (Catalogue, DataBank, DataBank) {
    let (_, art) = evil_ryu_art::apply_evil_ryu_frames(assets, Some(&SpriteBank::new()), &[], EvilRyuPlaytest::Usf4)
        .expect("his playtests other than Kage's draw his Satsui frames");
    let rom = &assets.maincpu;
    let drawn = DataBank::build(rom, std::slice::from_ref(&art));
    let stock = DataBank::build(rom, &[]);
    (art, drawn, stock)
}

#[test]
fn evil_ryu_satsui_drawings_play_in_his_moves_and_keep_them() {
    let assets = assets();
    let rom = &assets.maincpu;
    let (art, drawn, stock) = build(&assets);
    assert_eq!(art.poses.len(), EVIL_RYU_ART.len());
    assert!(
        evil_ryu_art::apply_evil_ryu_frames(&assets, None, &[], EvilRyuPlaytest::Kage).is_none(),
        "Kage's playtests keep Kage's drawings"
    );
    let (a_memory, b_memory) = (memory(rom, &drawn), memory(rom, &stock));
    let mut shown = BTreeSet::new();

    // His move streams: the Collarbone Breaker and the Ryusokyaku.
    let (a_moves, b_moves) = (ryu_headers(&drawn), ryu_headers(&stock));
    assert_eq!(a_moves.len(), b_moves.len(), "the same moves");
    for ((name, a), (b_name, b)) in a_moves.iter().zip(&b_moves) {
        assert_eq!(name, b_name);
        let (a, b) = (move_frames(&a_memory, *a), move_frames(&b_memory, *b));
        assert_eq!(a.len(), b.len(), "{name} plays the same frames");
        for (a, b) in a.iter().zip(&b) {
            let at = format!("{name}, frame at {:#x}", b.addr);
            shown.extend(same_play(a, b, &at, &a_memory, &b_memory, &art).map(str::to_owned));
        }
    }

    // The frames the engine loads itself: the glide and the demon's finish.
    for at in [0x0e20, 0x09a8] {
        assert_eq!(stock.evil_ryu_frame(at), at, "without his drawings the engine loads the 1987 record");
        let copy = drawn.evil_ryu_frame(at);
        assert_ne!(copy, at, "his drawing stands in for {at:#x}");
        let (a, b) = (rom_record(&a_memory, copy), rom_record(&b_memory, at));
        let same = |r: &[u8]| [&r[..2], &r[6..8], &r[10..]].concat();
        assert_eq!(same(&a), same(&b), "the record at {at:#x} keeps all but its grid");
        let code = u16::from_be_bytes([a[2], a[3]]);
        let pose = art.poses.iter().find(|p| p.grid.code == code).expect("a Satsui drawing");
        assert_eq!((a[8], a[9]), (pose.grid.rows, pose.grid.cols));
        shown.insert(pose.name.clone());
    }

    // The demon's own throw: Ryu's, grabbing with the Shun Goku Satsu.
    assert_eq!(stock.evil_ryu_demon_throw(), None);
    let demon = drawn.evil_ryu_demon_throw().expect("the demon's own throw");
    let throw = drawn.throw_entry(Ryu).expect("Ryu's throw");
    assert_eq!(throw, stock.throw_entry(Ryu).unwrap(), "his ordinary throw is unchanged");
    // The engine gives the victim Ryu's ordinary thrown reaction; the copy
    // written beside the demon's throw plays the same.
    let (a, b) = (move_frames(&a_memory, demon.thrown_header), move_frames(&a_memory, throw.thrown_header));
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(&b) {
        assert_eq!(same_play(a, b, "thrown", &a_memory, &a_memory, &art), None);
        assert_eq!((a.code, a.rows, a.cols), (b.code, b.rows, b.cols));
    }
    assert_eq!(demon.back_turned_poses, throw.back_turned_poses);
    let (a, b) = (move_frames(&a_memory, demon.throw_header), move_frames(&a_memory, throw.throw_header));
    assert_eq!(a.len(), b.len(), "the demon's throw plays the same frames");
    for (n, (a, b)) in a.iter().zip(&b).enumerate() {
        let at = format!("demon throw frame {n}");
        let drawing = same_play(a, b, &at, &a_memory, &a_memory, &art);
        if a.code != b.code {
            assert_eq!(drawing, Some("sgs-grab@grab"), "only the grab changes, {at}");
        }
        shown.extend(drawing.map(str::to_owned));
    }

    let missing: Vec<_> = art.poses.iter().map(|p| &p.name).filter(|n| !shown.contains(*n)).collect();
    assert!(missing.is_empty(), "every Satsui drawing plays; {missing:?} do not");
}

fn rom_record(memory: &[u8], at: u32) -> Vec<u8> {
    memory[at as usize..at as usize + 0x20].to_vec()
}
