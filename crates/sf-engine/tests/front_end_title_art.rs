//! Ticket #337: the 3.0 title. SUPER stands behind the ROM's STREET FIGHTER
//! logo and RISING under it, on the title screen and the Main Menu.
//!
//! Every check drives the headless game session from power-on and reads the
//! presented pixels. The pieces are the art pack's `title/` files. The
//! crate is 2.x, so 3.x is passed in as a value: a `TitleArt` built for
//! `Super Street Fighter: Rising`. Local ROMs only; each test skips without
//! them.
//!
//! The rule the screens follow, written out here independently of the game:
//! a piece pixel shows unless a logo pixel is drawn within 1 pixel of it
//! (diagonals too), and the logo is in front.

use std::collections::BTreeMap;
use std::path::Path;

use sf_engine::config::MatchConfig;
use sf_engine::front::attract::TitleLogo;
use sf_engine::front::{FrameInputs, GameSession, MenuScreen, TitleArt};
use sf_video::art::{Pens, TRANSPARENT};
use sf_video::art_pack::ArtPack;
use sf_video::compositor::RomFont;
use sf_video::render::{HEIGHT, WIDTH};
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const PACK: &str = "../../assets/sf1-port-art";

const SSF: &str = "Super Street Fighter: Rising";
const BLACK: u32 = 0xff00_0000;
/// The five pens of the 3.0 pieces, `#242949 #405b79 #7c92a8 #bbc7d3 #e6eaee`.
const PENS: [u32; 5] = [0xff24_2949, 0xff40_5b79, 0xff7c_92a8, 0xffbb_c7d3, 0xffe6_eaee];
/// ANNIVERSARY EDITION's cream pens.
const SUBTITLE_PENS: [u32; 3] = [0xffff_f3cb, 0xff7d_4919, 0xffec_d99c];
/// Where each piece's top-left sits, from the logo's top row of cells.
const SUPER_AT: (usize, usize) = (75, 1);
const RISING_AT: (usize, usize) = (75, 106);
const TITLE_LOGO_Y: usize = 24;
const MENU_LOGO_Y: usize = 20;
const MENU_FIRST_ITEM_Y: usize = 144;
/// What the lift does to the logo on the Main Menu's first frames.
const LIFT: [usize; 6] = [2, 2, 1, 1, 1, 0];

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn pieces() -> BTreeMap<String, Pens> {
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let pieces = pack.folder_pens("title");
    assert_eq!(pieces.keys().map(String::as_str).collect::<Vec<_>>(), ["rising", "super"], "the pack holds the title pieces");
    pieces
}

fn art() -> TitleArt {
    TitleArt::from_pack(SSF, &pieces()).expect("3.x has its pieces")
}

/// The same layout with nothing drawn in it: the screens as they are
/// without the art, in the 3.x layout.
fn blank_art() -> TitleArt {
    let blank = |p: &Pens| Pens { width: p.width, height: p.height, pens: vec![TRANSPARENT; p.pens.len()] };
    let blanks = pieces().into_iter().map(|(name, pens)| (name, blank(&pens))).collect();
    TitleArt::from_pack(SSF, &blanks).expect("3.x has its pieces")
}

fn session(art: Option<TitleArt>) -> GameSession {
    GameSession::new(assets().unwrap(), MatchConfig::default()).with_title_art(art)
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn start() -> FrameInputs {
    let mut i = FrameInputs::default();
    i.menu.start = true;
    i
}

fn down() -> FrameInputs {
    let mut i = FrameInputs::default();
    i.p1.directions[2] = true;
    i
}

/// The frame after `n` idle steps from power-on.
fn frame_at(s: &mut GameSession, n: usize) -> Vec<u32> {
    let mut last = Vec::new();
    for _ in 0..n {
        last = s.step(idle()).frame.argb;
    }
    last
}

// --- the rule, independent of the game -------------------------------------

/// Whether any of `mask` lies within Chebyshev distance `r` of (`x`, `y`).
fn near(mask: &[bool], x: usize, y: usize, r: usize) -> bool {
    let (x0, x1) = (x.saturating_sub(r), (x + r).min(WIDTH - 1));
    let (y0, y1) = (y.saturating_sub(r), (y + r).min(HEIGHT - 1));
    (y0..=y1).any(|yy| (x0..=x1).any(|xx| mask[yy * WIDTH + xx]))
}

/// The pixels of a piece with its top-left at (`x0`, `y0`): (x, y, pen).
fn piece_pixels(p: &Pens, x0: usize, y0: usize) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for y in 0..p.height {
        for x in 0..p.width {
            let pen = p.pens[y * p.width + x];
            if pen != TRANSPARENT {
                assert!(pen < 5, "a title piece uses pens 0 to 4 and the clear pen");
                out.push((x0 + x, y0 + y, pen as usize));
            }
        }
    }
    out
}

/// What the screen shows over `bare` with the logo's top row of cells at
/// `logo_y`: the pieces where no logo pixel is within 1, with the mask of
/// the pixels that show SUPER and of those that show RISING.
fn dress(bare: &[u32], ink: &[bool], logo_y: usize, p: &BTreeMap<String, Pens>) -> (Vec<u32>, Vec<bool>, Vec<bool>) {
    dress_parts(bare, ink, logo_y, p, true)
}

/// [`dress`], with RISING left out when `rising` is false (a notice stands
/// in its place).
fn dress_parts(bare: &[u32], ink: &[bool], logo_y: usize, p: &BTreeMap<String, Pens>, rising: bool) -> (Vec<u32>, Vec<bool>, Vec<bool>) {
    let mut out = bare.to_vec();
    let mut masks = [vec![false; WIDTH * HEIGHT], vec![false; WIDTH * HEIGHT]];
    for (m, (name, at)) in [("super", SUPER_AT), ("rising", RISING_AT)].into_iter().enumerate() {
        if m == 1 && !rising {
            continue;
        }
        for (x, y, pen) in piece_pixels(&p[name], at.0, logo_y + at.1) {
            if !near(ink, x, y, 1) {
                out[y * WIDTH + x] = PENS[pen];
                masks[m][y * WIDTH + x] = true;
            }
        }
    }
    let [word, subtitle] = masks;
    (out, word, subtitle)
}

/// The pixels `draw` puts down, found by drawing on two different grounds.
fn drawn(draw: impl Fn(&mut [u32])) -> Vec<bool> {
    let magenta = 0xffff_00ff;
    let (mut a, mut b) = (vec![BLACK; WIDTH * HEIGHT], vec![magenta; WIDTH * HEIGHT]);
    draw(&mut a);
    draw(&mut b);
    (0..a.len()).map(|i| a[i] != BLACK || b[i] != magenta).collect()
}

fn bbox(mask: &[bool]) -> Option<(usize, usize, usize, usize)> {
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for (i, &on) in mask.iter().enumerate() {
        if on {
            let (x, y) = (i % WIDTH, i / WIDTH);
            found = Some(match found {
                None => (x, y, x, y),
                Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x), d.max(y)),
            });
        }
    }
    found
}

fn any_near(a: &[bool], b: &[bool], r: usize) -> bool {
    (0..a.len()).any(|i| a[i] && near(b, i % WIDTH, i / WIDTH, r))
}

fn min_distance(a: &[bool], b: &[bool]) -> usize {
    (0..=40).find(|&r| any_near(a, b, r)).unwrap_or(41)
}

// --- the title screen -------------------------------------------------------

/// SUPER behind the logo with a 1-pixel gap, RISING under it, the copyright
/// line as it was; and nothing is added while the wall is behind the logo.
#[test]
fn the_title_screen_draws_super_and_rising_round_the_logo() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let logo = TitleLogo::from_rom(&a.maincpu).unwrap();
    assert_eq!(logo.screen_cell().1 * 8, TITLE_LOGO_Y, "the title screen draws the logo from y 24");
    let ink = logo.ink(&font, TITLE_LOGO_Y);
    let p = pieces();

    let (mut plain, mut titled) = (session(None), session(Some(art())));
    let (mut dressed, mut untouched) = (0, 0);
    for n in 1..=1700 {
        let bare = plain.step(idle()).frame.argb;
        let got = titled.step(idle()).frame.argb;
        if got == bare {
            untouched += 1;
            continue;
        }
        let (expected, word, rising) = dress(&bare, &ink, TITLE_LOGO_Y, &p);
        assert!(got == expected, "frame {n}: the title is the ROM's with SUPER and RISING placed by the rule");
        assert!(word.iter().any(|&b| b) && rising.iter().any(|&b| b), "frame {n}");
        dressed += 1;
        if n == 1500 {
            // The gap is exactly 1 pixel: SUPER's pixels shrink back from
            // the logo's until none is within 1, and some stand 2 away.
            assert!(any_near(&word, &ink, 2), "a SUPER pixel stands 2 pixels from the logo");
            assert!(!any_near(&word, &ink, 1) && !any_near(&rising, &ink, 1), "none within 1");
            let (_, unclipped, _) = dress(&bare, &vec![false; WIDTH * HEIGHT], TITLE_LOGO_Y, &p);
            let cut = (0..ink.len()).filter(|&i| unclipped[i] && !word[i]).count();
            assert!(cut > 500, "the logo's gap cuts SUPER ({cut} pixels)");
            // Behind the logo: the logo's own pixels are the ROM's.
            assert!((0..ink.len()).all(|i| !ink[i] || got[i] == bare[i]), "the logo is in front");
            // Both pieces stand where the ticket puts them.
            assert_eq!(bbox(&rising).map(|b| (b.0, b.1)), Some((75, TITLE_LOGO_Y + 106)), "RISING's top-left, from its first drawn row");
        }
    }
    assert!(dressed >= 280, "the clean title shows the pieces for its whole stay ({dressed} frames)");
    assert!(untouched >= 1300, "the rest is the ROM's frames ({untouched})");
}

// --- the Main Menu ----------------------------------------------------------

/// One Main Menu frame with the art and the same frame without it.
struct Shot {
    art: Vec<u32>,
    bare: Vec<u32>,
    /// The offset the logo is lifted by on this frame.
    lift: usize,
    /// The item under the cursor.
    cursor: usize,
}

/// Every Main Menu frame of: the entry, the return from Single Player (the
/// logo settles from 2 pixels up over its first six frames), and a walk down
/// every item and back to the first, with the seven frames after each move
/// (the arrow's kick).
fn menu_shots() -> Vec<Shot> {
    let (mut with, mut without) = (session(Some(art())), session(Some(blank_art())));
    for s in [&mut with, &mut without] {
        for _ in 0..200 {
            s.step(idle());
        }
    }
    let mut shots = Vec::new();
    let mut step = |input: FrameInputs, screen: &str, shot: Option<(usize, usize)>| {
        let (x, y) = (with.step(input.clone()), without.step(input));
        assert_eq!((x.screen, y.screen), (screen, screen));
        if let Some((lift, cursor)) = shot {
            shots.push(Shot { art: x.frame.argb, bare: y.frame.argb, lift, cursor });
        }
    };
    step(start(), "main menu", Some((0, 0)));
    for _ in 0..7 {
        step(idle(), "main menu", Some((0, 0)));
    }
    let mut confirm = FrameInputs::default();
    confirm.menu.confirm = true;
    let mut back = FrameInputs::default();
    back.menu.back = true;
    step(confirm, "single player", None);
    step(idle(), "single player", None);
    step(back, "main menu", Some((LIFT[0], 0)));
    for lift in &LIFT[1..] {
        step(idle(), "main menu", Some((*lift, 0)));
    }
    for cursor in 1..=6 {
        step(down(), "main menu", Some((0, cursor % 6)));
        for _ in 0..7 {
            step(idle(), "main menu", Some((0, cursor % 6)));
        }
    }
    shots
}

fn the_gold_frame(font: &RomFont<'_>) -> Vec<bool> {
    drawn(|argb| font.gold_frame(argb, 5, 1, 38, 26, 0..0))
}

/// The cells of every option, as a mask: each row from 17 pixels left of
/// its label (the arrow's furthest throw) to its end.
fn option_mask(art: &TitleArt) -> Vec<bool> {
    let main = MenuScreen::main();
    let mut mask = vec![false; WIDTH * HEIGHT];
    for (i, item) in main.items().iter().enumerate() {
        let (x, y) = (MenuScreen::item_x(*item), main.item_y_with(i, Some(art)));
        let width = item.label().chars().count() * 8;
        for yy in y..y + 8 {
            for xx in x - 17..x + width {
                mask[yy * WIDTH + xx] = true;
            }
        }
    }
    mask
}

/// The layout is the ticket's: the logo 4 pixels lower, the options from
/// y 144, 11 apart, the last one ending on y 206.
#[test]
fn the_main_menu_layout_is_the_proposed_one() {
    let art = art();
    assert_eq!((art.menu_logo_y(), art.menu_first_item_y()), (MENU_LOGO_Y, MENU_FIRST_ITEM_Y));
    let main = MenuScreen::main();
    let ys: Vec<_> = (0..main.items().len()).map(|i| main.item_y_with(i, Some(&art))).collect();
    assert_eq!(ys, [144, 155, 166, 177, 188, 199]);
    assert_eq!(ys[5] + 7, 206);
    // Without the art the rows stand where 2.x puts them.
    let classic: Vec<_> = (0..main.items().len()).map(|i| main.item_y_with(i, None)).collect();
    assert_eq!(classic, [132, 143, 154, 165, 176, 187]);
}

/// The Main Menu is the bare menu with SUPER and RISING over the logo's
/// stack by the rule, on every frame of the lift and with the cursor on
/// every item, and no art pixel comes within 2 pixels of the frame or an
/// option (and the logo keeps clear of the frame too).
#[test]
fn the_main_menu_draws_the_pieces_clear_of_the_frame_and_the_options() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let logo = TitleLogo::from_rom(&a.maincpu).unwrap();
    let p = pieces();
    let art = art();
    let frame_mask = the_gold_frame(&font);
    let options = option_mask(&art);
    let shots = menu_shots();
    let mut seen = [false; 6];
    let (mut gap_to_frame, mut gap_to_options) = (usize::MAX, usize::MAX);
    for (n, shot) in shots.iter().enumerate() {
        let logo_y = MENU_LOGO_Y - shot.lift;
        let ink = logo.ink(&font, logo_y);
        let (expected, word, rising) = dress(&shot.bare, &ink, logo_y, &p);
        assert!(shot.art == expected, "menu frame {n} (lift {}, cursor {}): the bare menu with the pieces by the rule", shot.lift, shot.cursor);
        seen[shot.cursor] = true;
        let both: Vec<bool> = word.iter().zip(&rising).map(|(a, b)| *a || *b).collect();
        assert!(both.iter().any(|&b| b));
        // Nothing of the pieces, the logo or an option touches another or
        // the frame, and the pieces keep 2 pixels clear of the frame and
        // the options.
        assert!(!any_near(&both, &frame_mask, 2), "menu frame {n}: art within 2 pixels of the frame");
        assert!(!any_near(&both, &options, 2), "menu frame {n}: art within 2 pixels of an option");
        assert!(!any_near(&ink, &frame_mask, 2), "menu frame {n}: the logo within 2 pixels of the frame");
        assert!(!any_near(&ink, &options, 2), "menu frame {n}: the logo within 2 pixels of an option");
        assert!(!any_near(&rising, &ink, 1) && !any_near(&word, &ink, 1), "menu frame {n}: the gap");
        if n == 0 {
            assert!(any_near(&word, &ink, 2), "a SUPER pixel stands 2 pixels from the logo");
        }
        if shot.lift == 0 && shot.cursor == 0 && gap_to_frame == usize::MAX {
            gap_to_frame = min_distance(&both, &frame_mask);
            gap_to_options = min_distance(&both, &options);
            let top = bbox(&word).unwrap().1;
            let bottom = bbox(&rising).unwrap().3;
            let last_option = bbox(&options).unwrap().3;
            let frame_inside = (bbox(&frame_mask).unwrap().1, bbox(&frame_mask).unwrap().3);
            println!(
                "main menu 3.x: SUPER top y {top}, RISING bottom y {bottom}, last option cell bottom y {last_option}, frame rows {frame_inside:?}; smallest distance art to frame {gap_to_frame}, art to options {gap_to_options}"
            );
        }
        // ANNIVERSARY EDITION is not drawn.
        assert!(shot.art.iter().all(|px| !SUBTITLE_PENS.contains(px)), "menu frame {n}: the subtitle's cream pens are on screen");
    }
    assert_eq!(seen, [true; 6], "the cursor stood on every item");
    assert!(gap_to_frame >= 3 && gap_to_options >= 3, "at least 2 pixels clear");
}

/// RISING stands the same distance under the logo's top on both screens.
#[test]
fn rising_stands_the_same_way_under_the_logo_on_both_screens() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let logo = TitleLogo::from_rom(&a.maincpu).unwrap();
    let p = pieces();

    let (mut plain, mut titled) = (session(None), session(Some(art())));
    frame_at(&mut plain, 1499);
    frame_at(&mut titled, 1499);
    let (bare, got) = (plain.step(idle()).frame.argb, titled.step(idle()).frame.argb);
    let title: Vec<bool> = (0..got.len()).map(|i| got[i] != bare[i]).collect();
    let (_, _, rising_title) = dress(&bare, &logo.ink(&font, TITLE_LOGO_Y), TITLE_LOGO_Y, &p);
    let top_of_rising = bbox(&rising_title).unwrap();

    let shots = menu_shots();
    let settled = shots.iter().find(|s| s.lift == 0 && s.cursor == 0).unwrap();
    let menu: Vec<bool> = (0..settled.art.len()).map(|i| settled.art[i] != settled.bare[i]).collect();
    let rows = |mask: &[bool], from: usize, to: usize| {
        let rows: Vec<usize> = (from..to).filter(|&y| (0..WIDTH).any(|x| mask[y * WIDTH + x])).collect();
        (*rows.first().unwrap(), *rows.last().unwrap())
    };
    let (t0, t1) = rows(&title, TITLE_LOGO_Y + 104, HEIGHT);
    let (m0, m1) = rows(&menu, MENU_LOGO_Y + 104, MENU_FIRST_ITEM_Y);
    assert_eq!((t0 - TITLE_LOGO_Y, t1 - TITLE_LOGO_Y), (m0 - MENU_LOGO_Y, m1 - MENU_LOGO_Y), "RISING's rows, from the logo's top");
    assert_eq!(t0, top_of_rising.1);
    assert!(t0 - TITLE_LOGO_Y >= RISING_AT.1);
}

// --- without the pieces, and the other editions -----------------------------

/// A pack without both pieces, or pieces for another edition, leave the
/// screens as they are: the game draws what it drew before and does not
/// panic.
#[test]
fn without_the_pieces_the_screens_draw_as_before() {
    let Some(_) = assets() else { return };
    let p = pieces();
    let (word, subtitle) = (p["super"].clone(), p["rising"].clone());
    let only = |name: &str, pens: &Pens| BTreeMap::from([(name.to_owned(), pens.clone())]);
    assert!(TitleArt::from_pack(SSF, &BTreeMap::new()).is_none(), "no pieces");
    assert!(TitleArt::from_pack(SSF, &only("super", &word)).is_none(), "no RISING");
    assert!(TitleArt::from_pack(SSF, &only("rising", &subtitle)).is_none(), "no SUPER");
    // A piece that uses a colour the edition's palette does not have is refused.
    let mut odd = word.clone();
    odd.pens[0] = 7;
    assert!(TitleArt::from_pack(SSF, &BTreeMap::from([("super".to_owned(), odd), ("rising".to_owned(), subtitle.clone())])).is_none());

    // 2.x, 1.x and the editions whose pieces do not exist yet keep what they draw.
    for edition in [
        "Street Fighter: The World Tournament",
        "Street Fighter': The World Tournament",
        "Street Fighter: The World Tournament — Anniversary Edition",
        "Hyper Street Fighter: Bloodlines",
        "Ultra Street Fighter: Final Round",
    ] {
        assert!(TitleArt::from_pack(edition, &p).is_none(), "{edition}");
    }

    // A session with no art draws the title and the Main Menu exactly as a
    // session that was never given any does.
    let mut never = GameSession::new(assets().unwrap(), MatchConfig::default());
    let mut none = session(None);
    for n in 1..=1500 {
        assert!(never.step(idle()).frame.argb == none.step(idle()).frame.argb, "title frame {n}");
    }
    let (menu_never, menu_none) = (never.step(start()), none.step(start()));
    assert_eq!(menu_never.screen, "main menu");
    assert!(menu_never.frame.argb == menu_none.frame.argb, "the Main Menu");
}

/// The production path: a session given the art pack's pieces in the 2.x
/// build (this crate) draws every frame of the title and the Main Menu
/// exactly as a session never given them does, because 2.x has no title
/// pieces.
#[test]
fn pieces_given_to_a_2x_session_change_nothing() {
    let Some(_) = assets() else { return };
    let mut plain = GameSession::new(assets().unwrap(), MatchConfig::default());
    let mut fed = GameSession::new(assets().unwrap(), MatchConfig::default()).with_title_pieces(&pieces());
    for n in 1..=1500 {
        assert!(plain.step(idle()).frame.argb == fed.step(idle()).frame.argb, "title frame {n}");
    }
    let (a, b) = (plain.step(start()), fed.step(start()));
    assert_eq!((a.screen, b.screen), ("main menu", "main menu"));
    assert!(a.frame.argb == b.frame.argb, "the Main Menu on entry");
    for n in 0..10 {
        assert!(plain.step(idle()).frame.argb == fed.step(idle()).frame.argb, "Main Menu frame {n}");
    }
}

/// The maintainer's call (2026-12-13): a Main Menu notice in 3.x stands where
/// RISING does, centred in its band and following the lift, with RISING
/// hidden; RISING comes back when the notice clears. Nothing of it touches
/// an option or the frame.
#[test]
fn a_notice_stands_where_rising_does_and_rising_returns_when_it_clears() {
    let Some(a) = assets() else { return };
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let logo = TitleLogo::from_rom(&a.maincpu).unwrap();
    let p = pieces();
    let frame_mask = the_gold_frame(&font);
    let options = option_mask(&art());
    let (notice, shown_as) = ("SHADER MISSING", "LOOK FAILED: SHADER MISSING");
    let width = shown_as.len() * 8;

    // Four sessions stepped alike: the art and the blank art, each with a
    // notice (`loud`, `loud_blank`) and without (`calm`, `calm_blank`). The
    // blank art draws nothing, so what differs from it is the art or the notice.
    let mut all = [session(Some(art())), session(Some(blank_art())), session(Some(art())), session(Some(blank_art()))];
    let [loud, loud_blank, calm, calm_blank] = [0, 1, 2, 3];
    fn step(all: &mut [GameSession; 4], input: FrameInputs) -> Vec<Vec<u32>> {
        all.iter_mut().map(|s| s.step(input.clone()).frame.argb).collect()
    }
    for _ in 0..200 {
        step(&mut all, idle());
    }
    step(&mut all, start());
    for _ in 0..7 {
        step(&mut all, idle());
    }
    let mut confirm = FrameInputs::default();
    confirm.menu.confirm = true;
    let mut back = FrameInputs::default();
    back.menu.back = true;
    step(&mut all, confirm);
    step(&mut all, idle());
    // The return from Single Player: the logo settles from 2 pixels up.
    step(&mut all, back);
    for s in [loud, loud_blank] {
        // look_failed names the id it could not load: not the current look,
        // so only the notice line is set.
        all[s].look_failed("zz-look", notice);
    }
    for (i, lift) in LIFT[1..].iter().enumerate() {
        let f = step(&mut all, idle());
        let logo_y = MENU_LOGO_Y - lift;
        let ink = logo.ink(&font, logo_y);
        let (band_top, band_bottom) = (logo_y + RISING_AT.1, logo_y + RISING_AT.1 + 13);
        // The notice's pixels: what the notice added to the blank menu.
        let added: Vec<bool> = (0..f[loud_blank].len()).map(|k| f[loud_blank][k] != f[calm_blank][k]).collect();
        let (x0, y0, x1, y1) = bbox(&added).expect("the notice is drawn");
        let left = (WIDTH - width) / 2;
        assert!(x0 >= left && x1 < left + width, "frame {i}: the notice is centred on the screen ({x0}..{x1})");
        assert!(((x0 + x1) as isize - (2 * left + width) as isize + 1).abs() <= 8, "frame {i}: centred to within a letter's slack");
        assert!(y0 >= band_top && y1 <= band_bottom, "frame {i}: the notice is in RISING's band, y {y0}..{y1} in {band_top}..{band_bottom}");
        // RISING is hidden and SUPER stays: the art frame is the blank one
        // dressed with SUPER alone.
        let (expected, word, _) = dress_parts(&f[loud_blank], &ink, logo_y, &p, false);
        assert!(f[loud] == expected, "frame {i}: the notice menu is SUPER over the bare one, with no RISING");
        // And with no notice, RISING is there.
        let (with_rising, _, rising) = dress(&f[calm_blank], &ink, logo_y, &p);
        assert!(f[calm] == with_rising && rising.iter().any(|&b| b), "frame {i}: RISING without the notice");
        // Nothing touches an option or the frame.
        assert!(!any_near(&added, &options, 2), "frame {i}: the notice within 2 pixels of an option");
        assert!(!any_near(&added, &frame_mask, 2), "frame {i}: the notice within 2 pixels of the frame");
        assert!(!any_near(&added, &word, 2) && !any_near(&added, &ink, 2), "frame {i}: the notice within 2 pixels of SUPER or the logo");
    }
    // The notice clears with the next input and RISING is back.
    let cleared = step(&mut all, down());
    let more = (0..8).map(|_| step(&mut all, idle())).last().unwrap();
    for f in [cleared, more] {
        let ink = logo.ink(&font, MENU_LOGO_Y);
        let (expected, _, _) = dress(&f[loud_blank], &ink, MENU_LOGO_Y, &p);
        assert!(f[loud] == expected && f[loud] == f[calm], "RISING is back and the notice is gone");
    }
}
