//! Captures for the screen-look review page (LK1, #380): one fixed fight
//! moment drawn through each named built-in look, offscreen, on the
//! maintainer's 3200x2000 screen at true 4:3 (a 2389x1792 picture), as the
//! game draws it in fullscreen. For each look it writes the whole screen
//! halved (`<id>-screen.png`) and two 1:1 crops: the fighters
//! (`<id>-fighters.png`) and the top-left corner, where a curve and the
//! corners show (`<id>-corner.png`). `game-frame.png` is the 384x224 frame
//! itself. `<id>-fighters-next.png` is the fighters a frame later, for a
//! look whose picture changes from frame to frame, as an interlaced one does.
//!
//! `cargo run -p sf-host --release --example look_shots -- <out folder> [look ids...]`
//! (ARCADE CABINET and ARCADE CABINET (CURVED) by default). Needs the local
//! ROM set and the art pack.

use std::path::{Path, PathBuf};

use sf_engine::config::MatchConfig;
use sf_engine::front::{FrameInputs, FrameOutput, GameSession};
use sf_host::log::Log;
use sf_host::look::{self, Look};
use sf_host::picture::PictureRect;
use sf_video::render::{Frame, HEIGHT, WIDTH};
use sf_video::romset::load_assets;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const RIGHT: usize = 0;
const DOWN: usize = 2;
/// The fight frame captured: both fighters close, mid-attack.
const MOMENT: u32 = 460;
const SCREEN: (u32, u32) = (3200, 2000);
const PICTURE: (u32, u32) = (2389, 1792);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("look-shots"));
    let ids: Vec<String> = if args.len() > 2 {
        args[2..].to_vec()
    } else {
        vec!["arcade_cabinet".into(), "arcade_cabinet_curved".into()]
    };
    std::fs::create_dir_all(&out).unwrap();
    let frame = fight_moment();
    write_png(&out.join("game-frame.png"), WIDTH as u32, HEIGHT as u32, &frame.argb.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect::<Vec<_>>());

    let (device, queue, info) = gpu();
    eprintln!("adapter: {} ({:?})", info.name, info.backend);
    let rect = PictureRect {
        origin: (((SCREEN.0 - PICTURE.0) / 2) as i32, ((SCREEN.1 - PICTURE.1) / 2) as i32),
        size: PICTURE,
        scale: PICTURE.1 / HEIGHT as u32,
    };
    for id in &ids {
        let built_in = sf_host::shaders::BUILT_IN.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("{id} is not a built-in look"));
        let preset = Path::new("shaders").join(built_in.preset);
        let chain = look::load(&preset, &device, &queue, &info).unwrap_or_else(|e| panic!("{id}: {e}"));
        let mut look = Look::new(id, chain, &device, wgpu::TextureFormat::Bgra8UnormSrgb);
        // A few frames first, as the game draws: some passes keep history.
        let mut rgb = Vec::new();
        for _ in 0..8 {
            rgb = draw(&device, &queue, &mut look, &frame, rect);
        }
        let (w, h) = SCREEN;
        let rgb_ref = &rgb;
        let half: Vec<u8> = (0..h / 2)
            .flat_map(|y| (0..w / 2).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let at = move |dx: u32, dy: u32, c: usize| u32::from(rgb_ref[(((y * 2 + dy) * w + x * 2 + dx) * 3) as usize + c]);
                (0..3).map(move |c| ((at(0, 0, c) + at(1, 0, c) + at(0, 1, c) + at(1, 1, c) + 2) / 4) as u8)
            })
            .collect();
        write_png(&out.join(format!("{id}-screen.png")), w / 2, h / 2, &half);
        let (ox, oy) = (rect.origin.0 as u32, rect.origin.1 as u32);
        // The fighters: the middle of the picture, a little below centre.
        let fighters = crop(&rgb, w, (ox + PICTURE.0 / 2 - 600, oy + PICTURE.1 / 2 - 250), (1200, 900));
        write_png(&out.join(format!("{id}-fighters.png")), 1200, 900, &fighters);
        let next = draw(&device, &queue, &mut look, &frame, rect);
        write_png(&out.join(format!("{id}-fighters-next.png")), 1200, 900, &crop(&next, w, (ox + PICTURE.0 / 2 - 600, oy + PICTURE.1 / 2 - 250), (1200, 900)));
        let corner = crop(&rgb, w, (ox.saturating_sub(40), oy.saturating_sub(40)), (800, 600));
        write_png(&out.join(format!("{id}-corner.png")), 800, 600, &corner);
        eprintln!("{id}: written");
    }
}

/// The game frame at [`MOMENT`] of a Local fight, Ryu against Ken, with the
/// art pack and the background bank as `sf-game` draws them.
fn fight_moment() -> Frame {
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let mut log = Log::create(&std::env::temp_dir().join("look_shots.log"));
    let art = sf_host::art::load_with_fallbacks(&assets, &[Path::new(ROMS)], &[Path::new("assets").to_path_buf()], &mut log).expect("the art pack loads");
    let stages = sf_host::stages::load(&assets, &mut log).expect("the background bank builds");
    let mut s = GameSession::new(assets, MatchConfig::default()).with_sprite_bank(&art.bank).with_background_bank(stages);
    for _ in 0..200 {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.menu.start = true));
    tap(&mut s, with(|i| i.p1.directions[DOWN] = true));
    tap(&mut s, confirm());
    assert_eq!(tap(&mut s, confirm()).screen, "select");
    tap(&mut s, confirm());
    tap(&mut s, confirm()); // P1's default style
    tap(&mut s, with(|i| i.p2.directions[RIGHT] = true));
    tap(&mut s, with(|i| i.p2.buttons[0] = true));
    s.step(with(|i| i.p2.buttons[0] = true)); // P2's default style
    s.step(idle());
    until(&mut s, "stage select", 60);
    tap(&mut s, confirm());
    until(&mut s, "fight", 60);
    let mut frame = None;
    for f in 0..=MOMENT {
        let o = s.step(fight_script(f));
        assert_eq!(o.screen, "fight", "the fight runs to frame {MOMENT}");
        frame = Some(o.frame);
    }
    frame.unwrap()
}

/// Both walk in, then trade buttons (the README stills' script).
fn fight_script(f: u32) -> FrameInputs {
    with(|i| {
        let phase = f % 150;
        i.p1.directions[RIGHT] = phase < 30;
        i.p2.directions[1] = phase < 25;
        if phase >= 40 && phase % 12 < 3 {
            i.p1.buttons[((f / 12) % 6) as usize] = true;
        }
        if phase >= 60 && phase % 30 < 3 {
            i.p2.buttons[if (f / 30).is_multiple_of(2) { 2 } else { 5 }] = true;
        }
    })
}

fn gpu() -> (wgpu::Device, wgpu::Queue, wgpu::AdapterInfo) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("a graphics adapter");
    let mut limits = wgpu::Limits::default();
    limits.max_inter_stage_shader_variables = adapter.limits().max_inter_stage_shader_variables;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("look shots"),
        required_features: look::wanted_features() & adapter.features(),
        required_limits: limits,
        ..wgpu::DeviceDescriptor::default()
    }))
    .expect("a device");
    (device, queue, adapter.get_info())
}

/// Draw `frame` through `look` on the whole screen and read it back as RGB.
fn draw(device: &wgpu::Device, queue: &wgpu::Queue, look: &mut Look, frame: &Frame, rect: PictureRect) -> Vec<u8> {
    let (w, h) = SCREEN;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(w * h * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    look.upload(queue, frame);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    look.draw(device, queue, &mut encoder, &view, rect).expect("the look draws");
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        },
        target.size(),
    );
    queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map the readback"));
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let bgra = readback.slice(..).get_mapped_range().expect("the mapped readback").to_vec();
    bgra.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect()
}

fn crop(rgb: &[u8], w: u32, origin: (u32, u32), size: (u32, u32)) -> Vec<u8> {
    (origin.1..origin.1 + size.1)
        .flat_map(|y| {
            let start = ((y * w + origin.0) * 3) as usize;
            rgb[start..start + (size.0 * 3) as usize].to_vec()
        })
        .collect()
}

fn write_png(path: &Path, w: u32, h: u32, rgb: &[u8]) {
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(rgb).unwrap();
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

fn until(s: &mut GameSession, name: &str, limit: u32) {
    for _ in 0..limit {
        if s.step(idle()).screen == name {
            return;
        }
    }
    panic!("never reached {name} in {limit} frames (at {})", s.screen());
}
