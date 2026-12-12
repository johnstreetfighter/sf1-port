//! PROTOTYPE (throwaway, branch prototype/style-card-labelless): the select
//! screen with both style cards open, drawn by today's card and by the
//! labelless Gemini-style card (`STYLE_CARD_PROTO`), at 3x, nearest pixel.
//!
//! `cargo run -p sf-host --example style_card_proto -- <out folder>` (set SF1_ROMS
//! to the ROM folder when running from a worktree)

use std::path::Path;

use sf_engine::config::MatchConfig;
use sf_engine::front::{FrameInputs, FrameOutput, GameSession};
use sf_host::log::Log;
use sf_video::render::{Frame, HEIGHT, WIDTH};
use sf_video::romset::load_assets;

const ROMS_DEFAULT: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const RIGHT: usize = 0;
const DOWN: usize = 2;

fn main() {
    // The ROM folder: SF1_ROMS if set (a worktree has no local fixtures), else the checkout's.
    let roms = std::env::var("SF1_ROMS").unwrap_or_else(|_| ROMS_DEFAULT.to_string());
    let roms = roms.as_str();
    let out = Path::new(&std::env::args().nth(1).expect("out folder")).to_path_buf();
    std::fs::create_dir_all(&out).unwrap();
    let assets = load_assets(roms, MANIFEST).expect("local ROM set assembles");
    let mut log = Log::create(&std::env::temp_dir().join("style_card_proto.log"));
    let art = sf_host::art::load_with_fallbacks(&assets, &[Path::new(roms)], &[Path::new("assets").to_path_buf()], &mut log).expect("the art pack loads");
    let stages = sf_host::stages::load(&assets, &mut log).expect("the background bank builds");
    let mut s = GameSession::new(load_assets(roms, MANIFEST).unwrap(), MatchConfig::default())
        .with_sprite_bank(&art.bank)
        .with_background_bank(stages);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN] = true));
    tap(&mut s, confirm());
    assert_eq!(tap(&mut s, confirm()).screen, "select");
    // P1 opens the card on its first tile, moves the era on one, then goes to REV.
    tap(&mut s, confirm());
    tap(&mut s, with(|i| i.p1.directions[RIGHT] = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN] = true));
    // P2 opens its card on its own tile and moves the era on four.
    tap(&mut s, with(|i| i.p2.buttons[0] = true));
    for _ in 0..4 {
        tap(&mut s, with(|i| i.p2.directions[RIGHT] = true));
    }
    std::env::remove_var("STYLE_CARD_PROTO");
    let today = settle(&mut s);
    write_png(&out.join("card-today.png"), &today.frame);
    std::env::set_var("STYLE_CARD_PROTO", "1");
    let proto = settle(&mut s);
    write_png(&out.join("card-labelless.png"), &proto.frame);
    println!("screen: {}", proto.screen);
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn confirm() -> FrameInputs {
    with(|i| i.menu.confirm = true)
}

fn tap(s: &mut GameSession, input: FrameInputs) -> FrameOutput {
    let out = s.step(input);
    s.step(idle());
    out
}

fn settle(s: &mut GameSession) -> FrameOutput {
    let mut out = s.step(idle());
    for _ in 0..20 {
        out = s.step(idle());
    }
    out
}

fn write_png(path: &Path, frame: &Frame) {
    const K: usize = 3;
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), (WIDTH * K) as u32, (HEIGHT * K) as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut rgb = Vec::with_capacity(WIDTH * HEIGHT * K * K * 3);
    for y in 0..HEIGHT * K {
        for x in 0..WIDTH * K {
            let p = frame.argb[(y / K) * WIDTH + x / K];
            rgb.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
    encoder.write_header().unwrap().write_image_data(&rgb).unwrap();
}
