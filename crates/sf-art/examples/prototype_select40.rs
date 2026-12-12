//! PROTOTYPE, throwaway (select-40, 2026-12-12). Not production code.
//!
//! Question: what should the select screen look like once Wave 1 (Evil Ryu,
//! M. Bison) joins the twelve, and later at 40? Three structurally different
//! layouts, each in Local and Arcade, at 14 and 40 fighters, with tiles cut
//! from the VS busts or from each fighter's stance pose. Drawn with the
//! game's own gold frame, ROM font, ROM busts and ROM stance frames; Bison
//! from the art pack; Evil Ryu is a placeholder (Ryu with a darkened gi).
//! Slots 15-40 are stand-ins (the twelve again) to judge density only.
//!
//! Run: cargo run --profile suite -p sf-art --example prototype_select40 -- <out dir>
//! Writes `<layout>-<mode>-<n>-<art>.png` plus `index.html`, a switcher.

use std::path::Path;

use sf_art::frame::fight_frame;
use sf_art::site::opponent;
use sf_engine::roster::TournamentFighter;
use sf_video::busts::decode_select_busts;
use sf_video::compositor::{fallback_text, ink, outline, RomFont};
use sf_video::render::{render_frame, Frame, HEIGHT, WIDTH};
use sf_video::romset::{load_assets, Assets};
use sf_video::scene::SceneState;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const ART: &str = "assets/sf1-port-art/bison";

/// A picture; alpha 0 is transparent.
#[derive(Clone)]
struct Pic {
    argb: Vec<u32>,
    w: usize,
    h: usize,
}

impl Pic {
    fn mirrored(&self) -> Pic {
        let mut argb = Vec::with_capacity(self.argb.len());
        for row in self.argb.chunks(self.w) {
            argb.extend(row.iter().rev());
        }
        Pic { argb, w: self.w, h: self.h }
    }
    /// The x centre of the head: opaque pixels in the top 18 rows.
    fn head_x(&self) -> usize {
        let (mut sum, mut n) = (0, 0);
        for y in 0..self.h.min(18) {
            for x in 0..self.w {
                if self.argb[y * self.w + x] >> 24 != 0 {
                    sum += x;
                    n += 1;
                }
            }
        }
        if n == 0 { self.w / 2 } else { sum / n }
    }
}

struct Fighter {
    name: String,
    bust: Pic,
    pose: Pic,
}

/// `pic` through the `w`×`h` window at (`x`, `y`), the pic's (`sx`, `sy`)
/// on the window's top-left; transparent pixels leave the frame alone.
#[allow(clippy::too_many_arguments)]
fn blit(argb: &mut [u32], x: usize, y: usize, w: usize, h: usize, pic: &Pic, sx: isize, sy: isize) {
    for dy in 0..h {
        for dx in 0..w {
            let (px, py) = (sx + dx as isize, sy + dy as isize);
            if px < 0 || py < 0 || px as usize >= pic.w || py as usize >= pic.h {
                continue;
            }
            let p = pic.argb[py as usize * pic.w + px as usize];
            if p >> 24 != 0 && x + dx < WIDTH && y + dy < HEIGHT {
                argb[(y + dy) * WIDTH + x + dx] = p | 0xff00_0000;
            }
        }
    }
}

fn clone_scene(s: &SceneState) -> SceneState {
    SceneState {
        videoram: s.videoram.clone(),
        objectram: s.objectram.clone(),
        paletteram: s.paletteram.clone(),
        bg_scroll: s.bg_scroll,
        fg_scroll: s.fg_scroll,
        active: s.active,
        flip_screen: s.flip_screen,
        bg_page: s.bg_page,
        fg_page: s.fg_page,
    }
}

/// P1's stance in a real fight: the frame with him minus the frame without.
fn rom_stance(rom: &Assets, f: TournamentFighter) -> Pic {
    let ff = fight_frame(rom, f, opponent(f)).expect("fight frame");
    let full = render_frame(rom, &ff.scene);
    let mut parked = clone_scene(&ff.scene);
    for i in 0..24 {
        let at = ff.entity + i * 0x40;
        parked.objectram[at + 4..at + 8].fill(0);
    }
    let without = render_frame(rom, &parked);
    let (mut x0, mut y0, mut x1, mut y1) = (WIDTH, HEIGHT, 0, 0);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if full.argb[y * WIDTH + x] != without.argb[y * WIDTH + x] {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut argb = vec![0; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = (y0 + y) * WIDTH + x0 + x;
            if full.argb[i] != without.argb[i] {
                argb[y * w + x] = full.argb[i] | 0xff00_0000;
            }
        }
    }
    Pic { argb, w, h }
}

/// An art-pack PNG: indexed (pen 15 transparent) or RGBA.
fn read_png(path: &str) -> Pic {
    let file = std::fs::File::open(path).expect(path);
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    let (w, h) = (info.width as usize, info.height as usize);
    let argb = match info.color_type {
        png::ColorType::Indexed => {
            let plte = reader.info().palette.as_ref().unwrap().to_vec();
            buf[..w * h]
                .iter()
                .map(|&i| {
                    let i = i as usize;
                    if i == 15 {
                        0
                    } else {
                        0xff00_0000 | (plte[3 * i] as u32) << 16 | (plte[3 * i + 1] as u32) << 8 | plte[3 * i + 2] as u32
                    }
                })
                .collect()
        }
        png::ColorType::Rgba => buf[..w * h * 4]
            .chunks(4)
            .map(|p| if p[3] == 0 { 0 } else { 0xff00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 })
            .collect(),
        png::ColorType::Rgb => buf[..w * h * 3]
            .chunks(3)
            .map(|p| 0xff00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32)
            .collect(),
        other => panic!("{path}: {other:?}"),
    };
    Pic { argb, w, h }
}

/// Evil Ryu placeholder: Ryu with his white gi turned charcoal.
fn darken_gi(p: &Pic) -> Pic {
    let argb = p
        .argb
        .iter()
        .map(|&c| {
            let (r, g, b) = ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff);
            if c >> 24 != 0 && r.min(g).min(b) > 120 && r.max(g).max(b) - r.min(g).min(b) < 40 {
                let v = (r + g + b) / 3 * 3 / 10;
                0xff00_0000 | (v + 8) << 16 | v << 8 | v
            } else {
                c
            }
        })
        .collect();
    Pic { argb, w: p.w, h: p.h }
}

fn opaque(b: &sf_video::busts::Bust) -> Pic {
    Pic { argb: b.argb.clone(), w: b.width, h: b.height }
}

// ---------------------------------------------------------------------------
// Drawing.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Art {
    Crop,
    Pose,
    /// Busts in the large frames, poses on the tiles.
    Mixed,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Local,
    Arcade,
}

struct Ctx<'a> {
    font: RomFont<'a>,
    roster: Vec<&'a Fighter>,
    art: Art,
    mode: Mode,
    /// Cursor slots: P1, P2.
    cursors: [usize; 2],
}

const STYLES: [(&str, bool); 8] = [
    ("SF1", true),
    ("SF1+", true),
    ("SF2", false),
    ("SFA", false),
    ("SF3", false),
    ("SF4", false),
    ("SF5", false),
    ("SF6", false),
];

impl Ctx<'_> {
    fn framed(&self) -> Frame {
        let mut argb = vec![0xff00_0000; WIDTH * HEIGHT];
        let header = "PLAYER SELECT";
        let (col, cols) = (1, WIDTH / 8 - 2);
        let width = 2 * header.len();
        let start = (cols - width) / 2;
        self.font.gold_frame(&mut argb, col, 2, cols, 25, start..start + width);
        self.font.header_px(&mut argb, (col + start) * 8, 8, header, ink::BLUE);
        Frame { argb }
    }

    fn gold(&self) -> u32 {
        self.font.pen(ink::GOLD_A, 2)
    }

    /// A tile: gold outline, a window onto the bust's face or the pose's head.
    fn tile(&self, argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize), slot: usize) {
        outline(argb, x, y, w, h, self.gold());
        let f = self.roster[slot];
        let (iw, ih) = (w - 2, h - 2);
        match self.art {
            Art::Crop => {
                let b = &f.bust;
                let sx = (b.w as isize - iw as isize) / 2;
                let sy = (b.h as isize * 2 / 5 - ih as isize / 2).max(0);
                blit(argb, x + 1, y + 1, iw, ih, b, sx, sy);
            }
            Art::Pose | Art::Mixed => {
                let p = &f.pose;
                let sx = p.head_x() as isize - iw as isize / 2;
                blit(argb, x + 1, y + 1, iw, ih, p, sx, -2);
            }
        }
    }

    /// A large frame with the side's fighter: the bust centred, or the
    /// whole stance standing on the frame's floor. `face_right` mirrors.
    fn panel(&self, argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize), slot: usize, side: usize, face_right: bool) {
        let colour = [self.font.pen(ink::YELLOW, 0), self.font.pen(ink::P2_BLUE, 2)][side];
        outline(argb, x, y, w, h, self.gold());
        outline(argb, x + 1, y + 1, w - 2, h - 2, colour);
        let f = self.roster[slot];
        let src = match self.art {
            Art::Crop | Art::Mixed => &f.bust,
            Art::Pose => &f.pose,
        };
        let pic = if face_right { src.mirrored() } else { src.clone() };
        let (iw, ih) = (w - 4, h - 4);
        let sx = (pic.w as isize - iw as isize) / 2;
        let sy = match self.art {
            Art::Crop | Art::Mixed => (pic.h as isize - ih as isize) / 2,
            // Standing on the floor when he fits; head and torso when not.
            Art::Pose if pic.h <= ih => pic.h as isize - ih as isize,
            Art::Pose => -4,
        };
        blit(argb, x + 2, y + 2, iw, ih, &pic, sx, sy);
    }

    fn cursors(&self, argb: &mut [u32], rect: impl Fn(usize) -> (usize, usize, usize, usize)) {
        let sides = if self.mode == Mode::Local { 2 } else { 1 };
        for side in 0..sides {
            let (x, y, w, h) = rect(self.cursors[side]);
            let c = [self.font.pen(ink::YELLOW, 0), self.font.pen(ink::P2_BLUE, 2)][side];
            outline(argb, x, y, w, h, c);
            outline(argb, x + 1, y + 1, w - 2, h - 2, c);
            fallback_text(argb, x + 2, y + 2, ["1P", "2P"][side], c, 1);
        }
    }

    fn name(&self, argb: &mut [u32], cx: usize, y: usize, slot: usize, side: usize) {
        let name = &self.roster[slot].name;
        let c = [ink::YELLOW, ink::P2_BLUE][side];
        self.font.text_px(argb, cx - 4 * name.len(), y, name, c);
    }

    fn styles_column(&self, argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize)) {
        outline(argb, x, y, w, h, self.gold());
        self.font.text_px(argb, x + (w - 40) / 2, y + 6, "STYLE", ink::BLUE);
        for (i, (s, native)) in STYLES.iter().enumerate() {
            let colour = if *native { ink::YELLOW } else { ink::DIM };
            self.font.text_px(argb, x + 8, y + 22 + 10 * i, s, colour);
        }
    }

    fn grid(&self, argb: &mut [u32], cols: usize, origin: (usize, usize), pitch: (usize, usize), tile: (usize, usize)) {
        let rect = |s: usize| (origin.0 + (s % cols) * pitch.0, origin.1 + (s / cols) * pitch.1, tile.0, tile.1);
        for s in 0..self.roster.len() {
            self.tile(argb, rect(s), s);
        }
        self.cursors(argb, rect);
    }

    /// The origin that centres a `cols`×`rows` block in `area` (x, y, w, h).
    fn centred(n: usize, cols: usize, pitch: (usize, usize), tile: (usize, usize), area: (usize, usize, usize, usize)) -> (usize, usize) {
        let rows = n.div_ceil(cols);
        let bw = (cols - 1) * pitch.0 + tile.0;
        let bh = (rows - 1) * pitch.1 + tile.1;
        (area.0 + (area.2 - bw) / 2, area.1 + (area.3 - bh) / 2)
    }

    /// A: the 3 Nov mockup. Tall 64×108 frames either side, a centred grid
    /// of 26×30 tiles that never changes size (7×2 at 14, 8×5 at 40).
    fn variant_a(&self) -> Frame {
        let mut f = self.framed();
        let a = &mut f.argb;
        let n = self.roster.len();
        let cols = [8, 7, 6].into_iter().find(|c| n % c == 0).unwrap();
        let (pitch, tile) = ((27, 32), (26, 30));
        let origin = Self::centred(n, cols, pitch, tile, (84, 28, 216, 170));
        let left = (20, 32, 64, 108);
        let right = (300, 32, 64, 108);
        self.panel(a, left, self.cursors[0], 0, self.mode == Mode::Local);
        self.name(a, 52, 146, self.cursors[0], 0);
        fallback_text(a, 22, 160, "WAVE 1: RISING", self.font.pen(ink::DIM, 2), 1);
        match self.mode {
            Mode::Local => {
                self.panel(a, right, self.cursors[1], 1, false);
                self.name(a, 332, 146, self.cursors[1], 1);
                fallback_text(a, 302, 160, "WAVE 1: RISING", self.font.pen(ink::DIM, 2), 1);
            }
            Mode::Arcade => self.styles_column(a, right),
        }
        self.grid(a, cols, origin, pitch, tile);
        f
    }

    /// B: today's Local VS look kept. Big bust frames across the top, names
    /// and VS between, a full-width strip of tiles below that shrinks as
    /// the roster grows (46×30 at 14, 32×22 at 40).
    fn variant_b(&self) -> Frame {
        let mut f = self.framed();
        let a = &mut f.argb;
        let n = self.roster.len();
        let (panel, cols, pitch, tile, top) = if n <= 14 {
            (102, 7, (48, 32), (46, 30), 134)
        } else {
            (70, 10, (34, 24), (32, 22), 102)
        };
        let origin = Self::centred(n, cols, pitch, tile, (16, top, 352, 200 - top));
        let left = (20, 26, panel, panel);
        let right = (364 - panel, 26, panel, panel);
        self.panel(a, left, self.cursors[0], 0, self.mode == Mode::Local);
        let mid = (left.0 + panel, right.0);
        let cx = (mid.0 + mid.1) / 2;
        self.name(a, cx, 34, self.cursors[0], 0);
        match self.mode {
            Mode::Local => {
                self.panel(a, right, self.cursors[1], 1, false);
                self.name(a, cx, 26 + panel - 12, self.cursors[1], 1);
                self.font.header_px(a, cx - 16, 26 + panel / 2 - 8, "VS", ink::BLUE);
            }
            Mode::Arcade => {
                for (i, (s, native)) in STYLES.iter().enumerate() {
                    let colour = if *native { ink::YELLOW } else { ink::DIM };
                    let (col, row) = (i % 4, i / 4);
                    self.font.text_px(a, mid.0 + 8 + col * 40, 52 + row * 12, s, colour);
                }
            }
        }
        self.grid(a, cols, origin, pitch, tile);
        f
    }

    /// C: today's Arcade look grown. The side's fighters in a column on the
    /// left, the grid filling the rest with the largest tiles that fit
    /// (32×40 at 14, 29×32 at 40).
    fn variant_c(&self) -> Frame {
        let mut f = self.framed();
        let a = &mut f.argb;
        let n = self.roster.len();
        let (cols, pitch, tile) = if n <= 14 { (7, (34, 42), (32, 40)) } else { (8, (31, 34), (29, 32)) };
        let origin = Self::centred(n, cols, pitch, tile, (114, 26, 252, 174));
        match self.mode {
            Mode::Local => {
                self.panel(a, (20, 26, 88, 76), self.cursors[0], 0, true);
                self.name(a, 64, 104, self.cursors[0], 0);
                self.panel(a, (20, 114, 88, 76), self.cursors[1], 1, true);
                self.name(a, 64, 192, self.cursors[1], 1);
            }
            Mode::Arcade => {
                self.panel(a, (20, 26, 88, 120), self.cursors[0], 0, true);
                self.name(a, 64, 150, self.cursors[0], 0);
                for (i, (s, native)) in STYLES.iter().enumerate() {
                    let colour = if *native { ink::YELLOW } else { ink::DIM };
                    self.font.text_px(a, 22 + (i % 2) * 44, 164 + (i / 2) * 9, s, colour);
                }
            }
        }
        self.grid(a, cols, origin, pitch, tile);
        f
    }
}

fn write_png(path: &Path, frame: &Frame) {
    let file = std::fs::File::create(path).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), WIDTH as u32, HEIGHT as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().unwrap();
    let data: Vec<u8> = frame.argb.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    w.write_image_data(&data).unwrap();
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "select40-prototype".into());
    let out = Path::new(&out);
    std::fs::create_dir_all(out).unwrap();
    let rom = load_assets(ROMS, MANIFEST).expect("ROM set");
    let busts = decode_select_busts(&rom);

    let mut fighters: Vec<Fighter> = TournamentFighter::ALL
        .iter()
        .zip(busts.iter())
        .map(|(&f, b)| {
            eprintln!("stance: {}", f.name());
            Fighter {
                name: f.name().to_ascii_uppercase(),
                bust: opaque(b.as_ref().expect("bust")),
                // Busts face left on the select; so do the poses.
                pose: rom_stance(&rom, f).mirrored(),
            }
        })
        .collect();
    let ryu = &fighters[0];
    let evil = Fighter { name: "EVIL RYU".into(), bust: darken_gi(&ryu.bust), pose: darken_gi(&ryu.pose) };
    let bison_pose = read_png(&format!("{ART}/stance.png"));
    let bison_bust = read_png(&format!("{ART}/vs-bust.png"));
    // Debug: show which way the art-pack pictures face.
    write_png(&out.join("_bison-raw.png"), &{
        let mut f = Frame { argb: vec![0xff00_0000; WIDTH * HEIGHT] };
        blit(&mut f.argb, 10, 10, bison_bust.w, bison_bust.h, &bison_bust, 0, 0);
        blit(&mut f.argb, 120, 10, bison_pose.w, bison_pose.h, &bison_pose, 0, 0);
        blit(&mut f.argb, 200, 10, fighters[0].pose.w, fighters[0].pose.h, &fighters[0].pose, 0, 0);
        blit(&mut f.argb, 280, 10, fighters[0].bust.w, fighters[0].bust.h, &fighters[0].bust, 0, 0);
        f
    });
    let flip_bust = std::env::var("FLIP_BISON_BUST").is_ok();
    let flip_pose = std::env::var("FLIP_BISON_POSE").is_ok();
    let bison = Fighter {
        name: "M. BISON".into(),
        bust: if flip_bust { bison_bust.mirrored() } else { bison_bust },
        pose: if flip_pose { bison_pose.mirrored() } else { bison_pose },
    };
    fighters.push(evil);
    fighters.push(bison);

    let font = RomFont::new(&rom.gfx4, &rom.maincpu);
    for n in [14usize, 40] {
        let roster: Vec<&Fighter> = (0..n).map(|s| if s < 14 { &fighters[s] } else { &fighters[(s - 14) % 12] }).collect();
        for (mode, mname) in [(Mode::Local, "local"), (Mode::Arcade, "arcade")] {
            for (art, aname) in [(Art::Crop, "crop"), (Art::Pose, "pose"), (Art::Mixed, "mixed")] {
                let ctx = Ctx { font: RomFont::new(&rom.gfx4, &rom.maincpu), roster: roster.clone(), art, mode, cursors: [13, 12] };
                for (v, frame) in [("a", ctx.variant_a()), ("b", ctx.variant_b()), ("c", ctx.variant_c())] {
                    write_png(&out.join(format!("{v}-{mname}-{n}-{aname}.png")), &frame);
                }
            }
        }
    }
    let _ = font;
    eprintln!("wrote {}", out.display());
}
