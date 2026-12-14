//! M. Bison's 1987 player table (BC9, #35; his roster slot, BC4a #344; his
//! moveset is BC4's, #30).
//!
//! M. Bison is a Bonus Challenger with no ROM art. His table is at his own
//! roster slot, 13 ([`TABLE`]), in the Local and Training bank
//! ([`DataBank::build_local`]), built from his approved catalogue
//! (`art/recipes/bison.json`). Nothing here reads any fighter's ROM art:
//! every pose is his. Sagat's ROM table is his [`TEMPLATE`] for what is
//! not art (his block and win sounds, the 1987 CPU reaction tables his own
//! reactions follow), and the palette row his records name
//! ([`RECORD_ROW`]), which the fight points at a row it borrows for his
//! pens ([`crate::bonus_palette`]); Sagat's slot and pens are never his.
//!
//! Boxes ([`BOXES`]) are rectangles in each drawing's own pixels, proposed
//! from the drawn pens about his centre (the anchor) and checked against
//! them by `tests/bison_player.rs`.

use super::*;

/// His table: roster slot 13 of the extended data bank.
pub const TABLE: u32 = roster_table_address(RosterFighter::Bonus(BonusChallenger::Bison));

/// The tournament fighter whose ROM table his is modelled on (Sagat, his
/// art host in `art/bonus/bison.json`): sounds and reaction tables only.
pub const TEMPLATE: TournamentFighter = TournamentFighter::Sagat;

/// The sprite palette row his frame records name: his template's.
pub const RECORD_ROW: u8 = TEMPLATE.sprite_palette();

/// The second M. Bison's pens when he fights himself: the same skin, greys
/// and white, his reds turned to navy (red and blue swapped). A
/// port-authored stand-in (`docs/planning/art-upgrades.md`).
pub const MIRROR_PENS: [u16; 15] = [
    0x104, 0x212, 0x205, 0x217, 0x334, 0x218, 0x326, 0x31a, 0x742, 0x555, 0xb74, 0x888, 0xaab, 0xda7, 0xddd,
];

/// His Psycho Crusher torpedo's grid, rows and columns less one (large
/// cells): the move effects tell its flight by it.
pub const TORPEDO_GRID: (u8, u8) = (1, 4);
/// How far his upside-down torpedo's grid is raised so the drawing stays
/// level: the grid's height less the drawing's.
pub const TORPEDO_LIFT: i32 = 18;

/// His 15 pens (`art/bonus/bison.json`), pen 0 to 14.
const BONUS_FILE: &str = include_str!("../../../../art/bonus/bison.json");

/// His 15 pens as the palette RAM's `xRGB_444` words; pen 15 is the
/// borrowed row's own (transparent).
pub fn palette_words() -> [u16; 15] {
    let v: serde_json::Value = serde_json::from_str(BONUS_FILE).expect("art/bonus/bison.json parses");
    let pens = v["pens"].as_array().expect("his pens");
    assert_eq!(pens.len(), 15, "his 15 pens");
    std::array::from_fn(|i| {
        let hex = pens[i].as_str().expect("a #rrggbb pen").trim_start_matches('#');
        let rgb = u32::from_str_radix(hex, 16).expect("a #rrggbb pen");
        let nib = |shift: u32| ((rgb >> shift) & 0xf) as u16;
        (nib(16) << 8) | (nib(8) << 4) | nib(0)
    })
}

/// A fighter's sprite palette row as his ROM stance header names it.
pub fn rom_palette_row(rom: &[u8], fighter: TournamentFighter) -> u16 {
    rom_w(rom, fighter.move_table() + 0x30 + 2) & 0xff
}

/// Every pose's boxes, in its own pixels.
pub const BOXES: [(&str, PixelBoxes); N] = [
        ("stance", PixelBoxes { push: [21, 8, 49, 107], head: [29, 0, 46, 16], body: [11, 0, 57, 107], attack: None }),
        ("fierce-punch", PixelBoxes { push: [37, 8, 65, 89], head: [59, 0, 87, 16], body: [37, 0, 93, 89], attack: Some([98, 16, 126, 29]) }),
        ("crusher-windup", PixelBoxes { push: [26, 8, 54, 90], head: [18, 0, 52, 16], body: [10, 0, 55, 90], attack: None }),
        // The torpedo strikes with its front: his head and fists.
        ("crusher-torpedo", PixelBoxes { push: [62, 8, 90, 46], head: [90, 0, 117, 16], body: [11, 0, 118, 46], attack: Some([96, 10, 152, 36]) }),
        ("walk-1", PixelBoxes { push: [23, 8, 51, 110], head: [32, 0, 49, 16], body: [14, 0, 60, 110], attack: None }),
        ("walk-2", PixelBoxes { push: [16, 8, 40, 113], head: [22, 0, 38, 16], body: [8, 0, 40, 113], attack: None }),
        ("walk-3", PixelBoxes { push: [16, 8, 38, 111], head: [22, 0, 38, 16], body: [7, 0, 38, 111], attack: None }),
        ("walk-4", PixelBoxes { push: [22, 8, 50, 110], head: [33, 0, 50, 16], body: [14, 0, 57, 110], attack: None }),
        ("block", PixelBoxes { push: [20, 8, 49, 106], head: [29, 0, 47, 16], body: [11, 0, 54, 106], attack: None }),
        ("crouch", PixelBoxes { push: [20, 8, 49, 86], head: [26, 0, 50, 16], body: [14, 0, 62, 86], attack: None }),
        ("crouch-block", PixelBoxes { push: [20, 8, 49, 83], head: [26, 0, 59, 16], body: [15, 0, 60, 83], attack: None }),
        ("jump-up", PixelBoxes { push: [16, 8, 43, 113], head: [22, 0, 38, 16], body: [8, 0, 43, 113], attack: None }),
        ("jump-tuck", PixelBoxes { push: [13, 8, 41, 72], head: [15, 0, 43, 16], body: [7, 0, 43, 72], attack: None }),
        ("jab", PixelBoxes { push: [24, 8, 65, 103], head: [35, 0, 70, 16], body: [24, 0, 76, 103], attack: Some([87, 15, 115, 28]) }),
        ("strong-punch", PixelBoxes { push: [32, 8, 65, 103], head: [54, 0, 77, 16], body: [32, 0, 85, 103], attack: Some([92, 16, 120, 29]) }),
        ("roundhouse-chamber", PixelBoxes { push: [17, 8, 45, 113], head: [22, 0, 37, 16], body: [17, 0, 55, 113], attack: None }),
        // The roundhouse reaches 14 pixels past its drawn foot (90 from his
        // centre, past the forward kick's 76), as Alpha 3 has it: the owner's call.
        ("roundhouse", PixelBoxes { push: [23, 8, 65, 98], head: [12, 0, 35, 16], body: [10, 0, 61, 98], attack: Some([85, 6, 127, 22]) }),
        ("jumping-punch", PixelBoxes { push: [54, 8, 82, 84], head: [69, 0, 102, 16], body: [33, 0, 102, 84], attack: Some([114, 18, 142, 31]) }),
        ("jumping-kick", PixelBoxes { push: [31, 8, 65, 77], head: [16, 0, 37, 16], body: [14, 0, 67, 77], attack: Some([91, 26, 119, 39]) }),
        ("crouch-jab", PixelBoxes { push: [21, 8, 65, 85], head: [28, 0, 61, 16], body: [21, 0, 68, 85], attack: Some([74, 15, 102, 27]) }),
        ("crouch-strong", PixelBoxes { push: [20, 8, 65, 83], head: [29, 0, 64, 16], body: [20, 0, 69, 83], attack: Some([78, 14, 106, 27]) }),
        ("crouch-fierce", PixelBoxes { push: [20, 8, 48, 110], head: [32, 0, 51, 16], body: [13, 0, 51, 110], attack: Some([51, 7, 62, 110]) }),
        ("crouch-short", PixelBoxes { push: [22, 8, 50, 87], head: [16, 0, 44, 16], body: [8, 0, 56, 87], attack: Some([66, 63, 94, 87]) }),
        ("crouch-forward", PixelBoxes { push: [26, 8, 65, 73], head: [16, 0, 46, 16], body: [9, 0, 59, 73], attack: Some([73, 53, 101, 73]) }),
        ("psycho-axe-windup", PixelBoxes { push: [20, 8, 49, 118], head: [41, 0, 57, 16], body: [10, 0, 57, 118], attack: None }),
        ("psycho-axe", PixelBoxes { push: [20, 8, 49, 102], head: [27, 0, 56, 16], body: [15, 0, 63, 102], attack: Some([58, 36, 86, 62]) }),
        ("hit-high", PixelBoxes { push: [20, 8, 49, 107], head: [11, 0, 25, 16], body: [9, 0, 50, 107], attack: None }),
        ("hit-low", PixelBoxes { push: [20, 8, 48, 96], head: [20, 0, 54, 16], body: [11, 0, 54, 96], attack: None }),
        ("crouch-hit", PixelBoxes { push: [20, 8, 47, 81], head: [12, 0, 26, 16], body: [9, 0, 47, 81], attack: None }),
        ("fall", PixelBoxes { push: [35, 8, 65, 64], head: [12, 0, 66, 16], body: [9, 0, 79, 64], attack: None }),
        ("lying", PixelBoxes { push: [41, 8, 69, 26], head: [27, 0, 99, 16], body: [22, 0, 107, 26], attack: None }),
        ("get-up-1", PixelBoxes { push: [32, 8, 60, 62], head: [24, 0, 39, 16], body: [5, 0, 67, 62], attack: None }),
        ("get-up-2", PixelBoxes { push: [17, 8, 45, 84], head: [27, 0, 48, 16], body: [10, 0, 53, 84], attack: None }),
        ("throw-grab", PixelBoxes { push: [20, 8, 49, 104], head: [35, 0, 54, 16], body: [18, 0, 66, 104], attack: None }),
        ("throw-toss", PixelBoxes { push: [20, 8, 49, 113], head: [22, 0, 52, 16], body: [20, 0, 67, 113], attack: None }),
        ("jumping-heavy-kick", PixelBoxes { push: [32, 7, 71, 84], head: [4, 0, 19, 14], body: [4, 0, 60, 84], attack: Some([93, 31, 118, 45]) }),
        // The Skull Diver strikes with his fists, diving.
        ("skull-diver", PixelBoxes { push: [27, 8, 55, 101], head: [16, 0, 25, 16], body: [16, 0, 73, 101], attack: Some([58, 80, 82, 101]) }),
        ("devil-reverse-1", PixelBoxes { push: [23, 8, 51, 77], head: [17, 0, 41, 16], body: [10, 0, 64, 77], attack: None }),
        // The Devil Reverse strikes with his fist, upside down.
        ("devil-reverse-2", PixelBoxes { push: [26, 8, 54, 111], head: [20, 0, 36, 16], body: [8, 0, 55, 111], attack: Some([44, 70, 80, 94]) }),
        ("psycho-shot-windup", PixelBoxes { push: [20, 8, 49, 98], head: [29, 0, 57, 16], body: [20, 0, 68, 98], attack: None }),
        ("psycho-shot", PixelBoxes { push: [20, 8, 49, 117], head: [37, 0, 64, 16], body: [19, 0, 64, 117], attack: None }),
        ("short-kick", PixelBoxes { push: [15, 8, 65, 107], head: [23, 0, 39, 16], body: [15, 0, 57, 107], attack: Some([69, 52, 97, 75]) }),
        ("forward-kick", PixelBoxes { push: [20, 8, 65, 107], head: [25, 0, 43, 16], body: [6, 0, 57, 107], attack: Some([82, 19, 110, 42]) }),
        ("slide", PixelBoxes { push: [20, 8, 65, 67], head: [27, 0, 51, 16], body: [11, 0, 57, 67], attack: Some([71, 43, 99, 67]) }),
        // The Head Press stomps with his feet.
        ("head-press", PixelBoxes { push: [36, 8, 65, 114], head: [38, 0, 64, 16], body: [24, 0, 71, 114], attack: Some([40, 92, 74, 114]) }),
        // The Knee Press's two kicks: the leg out flat, then the foot out low.
        ("knee-press-1", PixelBoxes { push: [37, 8, 65, 71], head: [18, 7, 77, 16], body: [5, 0, 77, 71], attack: Some([70, 36, 103, 52]) }),
        ("knee-press-2", PixelBoxes { push: [33, 8, 61, 96], head: [33, 0, 66, 16], body: [24, 0, 77, 96], attack: Some([54, 72, 95, 90]) }),
        ("close-fierce-windup", PixelBoxes { push: [22, 8, 49, 96], head: [33, 0, 67, 16], body: [22, 0, 71, 96], attack: None }),
        ("close-fierce", PixelBoxes { push: [24, 8, 65, 103], head: [35, 0, 70, 16], body: [24, 0, 76, 103], attack: Some([80, 1, 108, 22]) }),
        ("jumping-jab", PixelBoxes { push: [40, 8, 68, 94], head: [45, 0, 79, 16], body: [24, 0, 79, 94], attack: Some([94, 12, 122, 25]) }),
        ("jumping-strong", PixelBoxes { push: [52, 8, 81, 84], head: [68, 0, 101, 16], body: [35, 0, 101, 84], attack: Some([106, 18, 134, 31]) }),
        ("jumping-short", PixelBoxes { push: [19, 8, 49, 94], head: [22, 0, 38, 16], body: [12, 0, 45, 94], attack: Some([50, 36, 72, 72]) }),
        ("jumping-forward", PixelBoxes { push: [23, 8, 65, 94], head: [21, 0, 37, 16], body: [7, 0, 49, 94], attack: Some([79, 44, 107, 59]) }),
        ("psycho-blast-windup", PixelBoxes { push: [20, 8, 49, 98], head: [23, 0, 51, 16], body: [13, 0, 64, 98], attack: None }),
        ("psycho-blast", PixelBoxes { push: [23, 8, 49, 100], head: [38, 0, 62, 16], body: [23, 0, 72, 100], attack: None }),
        ("psycho-inferno-start", PixelBoxes { push: [20, 8, 49, 100], head: [26, 0, 52, 16], body: [11, 0, 59, 100], attack: None }),
        ("psycho-inferno", PixelBoxes { push: [20, 8, 49, 111], head: [36, 0, 50, 16], body: [19, 0, 70, 111], attack: None }),
        ("backfist-1", PixelBoxes { push: [21, 8, 49, 103], head: [36, 0, 62, 16], body: [21, 0, 64, 103], attack: None }),
        ("backfist-2", PixelBoxes { push: [21, 8, 49, 101], head: [40, 0, 60, 16], body: [21, 0, 73, 101], attack: None }),
        ("warp", PixelBoxes { push: [20, 8, 39, 115], head: [18, 0, 31, 16], body: [10, 0, 39, 115], attack: None }),
        ("win", PixelBoxes { push: [23, 8, 49, 113], head: [47, 0, 68, 16], body: [23, 0, 74, 113], attack: None }),
        ("air-hit", PixelBoxes { push: [20, 8, 49, 107], head: [14, 0, 24, 16], body: [14, 0, 59, 107], attack: None }),
        ("grabbed", PixelBoxes { push: [20, 8, 49, 103], head: [15, 0, 39, 16], body: [4, 0, 42, 103], attack: None }),
        ("thrown-1", PixelBoxes { push: [23, 8, 51, 82], head: [36, 0, 67, 16], body: [17, 0, 67, 82], attack: None }),
        ("thrown-2", PixelBoxes { push: [19, 8, 49, 98], head: [9, 0, 43, 16], body: [9, 0, 51, 98], attack: None }),
        ("intro-1", PixelBoxes { push: [20, 8, 42, 107], head: [21, 0, 36, 16], body: [7, 0, 42, 107], attack: None }),
        ("intro-2", PixelBoxes { push: [52, 8, 81, 119], head: [31, 0, 46, 16], body: [31, 0, 95, 119], attack: None }),
        ("dizzy", PixelBoxes { push: [20, 8, 49, 95], head: [24, 0, 58, 16], body: [15, 0, 58, 95], attack: None }),
];

const N: usize = 68;

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

/// The 1987 punch and kick sounds.
const PUNCH_SOUND: u8 = 0xa1;
const KICK_SOUND: u8 = 0xa2;

/// His moves' frames (the owner, 2026-12-11: as Super Turbo times them,
/// other games where it has none). Super Turbo's are the MAME audit's
/// (`docs/research/bison-super-turbo-bonus-audit.md`), counted from the
/// move's first frame: each normal is its wind-up, its active frames and
/// its recovery. His recipe's own timings are the art's, kept as drawn.
mod frames {
    pub const JAB: [u8; 3] = [4, 4, 4];
    /// The far strong (the close one strikes sooner; his table has one).
    pub const STRONG: [u8; 3] = [7, 4, 8];
    pub const FIERCE: [u8; 3] = [9, 6, 19];
    /// The far short.
    pub const SHORT: [u8; 3] = [5, 4, 3];
    pub const FORWARD: [u8; 3] = [7, 5, 9];
    /// Stance, chamber, the kick, chamber, stance.
    pub const ROUNDHOUSE: [u8; 5] = [3, 4, 6, 9, 9];
    pub const CROUCHING_JAB: [u8; 3] = [4, 4, 4];
    pub const CROUCHING_STRONG: [u8; 3] = [5, 4, 8];
    pub const CROUCHING_FIERCE: [u8; 3] = [9, 6, 19];
    pub const CROUCHING_SHORT: [u8; 3] = [5, 4, 5];
    pub const SLIDE: [u8; 3] = [7, 29, 17];
    /// SFV's (Super Turbo has none): 18 startup, 3 active, 25 recovery on a
    /// whiff. Stance, wind-up, the axe, stance.
    pub const PSYCHO_AXE: [u8; 4] = [4, 13, 3, 25];
    /// His SF1+ extras' first frames in his stance (as the Axe's), before
    /// their wind-ups ([`super::extras`]).
    pub const EXTRA_STANCE: u8 = 4;
}

/// The Psycho Crusher (`0x1a`): back charged, then forward and a punch, as
/// Super Turbo has it (BC9, #35). His wind-up, the torpedo's flight and his
/// landing, each strength timed and paced as Super Turbo's: the torpedo
/// strikes on frame 18, 15 or 11 and flies 210, 322 or 398 pixels, and he
/// is back in his stance on frame 66, 67 or 63 ([`crusher::STRENGTHS`]).
/// It lands with the boxers' lunging hook's hit (16 deep, 10 otherwise) and
/// scores as the Hadoken, whose slot it takes.
///
/// The torpedo spins: [`crusher::SPIN`] frames as drawn, as many upside
/// down (the sprite hardware's vertical flip; the owner, 2026-12-11), and
/// so on. It lands once, as Super Turbo's does: a 1987 hit leaves Ken
/// untouchable until the flight has passed him.
mod crusher {
    pub const SPIN: u8 = 4;
    /// Light, medium, heavy: the wind-up's frames, the flight's frames and
    /// its pixels a frame.
    pub const STRENGTHS: [(u8, u8, i32); 3] = [(18, 40, 5), (15, 44, 7), (11, 44, 9)];
    pub const LAND: u8 = 8;
    pub const HIT: u32 = 0x46a0a;
    pub const SCORE: u32 = 0x4345e;
}

/// The Head Press (`0x19`): down charged, then up and a kick, as Super
/// Turbo has it (BC9, #35). A squat, then he leaps tucked up and forward
/// and stomps down feet first on frame 30, as Super Turbo's does; he
/// bounces back off, up and then down to his crouch, and stands on frame
/// 81 (Super Turbo's hit, less its freeze). The leap and stomp carry him
/// [`head_press::DX`] pixels a frame forward; the stomp lands with the
/// boxers' lunging hook's hit (16 deep, 10 otherwise) and scores as the
/// Shoryuken, whose slot it takes.
mod head_press {
    pub const SQUAT: u8 = 2;
    pub const LEAP: u8 = 27;
    pub const RISE: i32 = 4;
    pub const DX: i32 = 5;
    pub const STOMP: u8 = 8;
    pub const DROP: i32 = 2;
    /// The bounce: up, then the first and second part of the fall.
    pub const BOUNCE_UP: u8 = 10;
    pub const BOUNCE_RISE: i32 = 2;
    pub const FALL_FIRST: u8 = 10;
    pub const FALL_SECOND: u8 = 15;
    pub const BACK: i32 = 2;
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 4;
    pub const HIT: u32 = 0x46a0a;
    pub const SCORE: u32 = 0x45f52;
}

/// The Somersault Skull Diver: a punch in the Head Press's bounce (BC9,
/// #35). From the bounce he rises tucked, then dives fists first down to
/// the ground as the recipe times it, through his crouch to his stance. The
/// fists land with the boxers' lunging hook's hit; it scores as the Head
/// Press it follows.
mod skull_diver {
    /// Super Turbo has no frames for it on its own: from the bounce he
    /// rises for these, dives for [`DIVE`] and is back in his stance on
    /// frame 28.
    pub const UP: u8 = 5;
    pub const RISE: i32 = 3;
    pub const DX: i32 = 2;
    pub const DIVE: u8 = 12;
    pub const DIVE_DX: i32 = 4;
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 6;
    pub const HIT: u32 = 0x46a0a;
}

/// The Devil Reverse (`0x1f`): down charged, then up and a punch, as Super
/// Turbo has it (BC9, #35). A squat, a tucked leap up and forward, his flip
/// still rising, then the upside-down fist falling on the opponent as the
/// recipe times them, and he drops tucked to his crouch. The fist lands
/// with the boxers' lunging hook's hit and scores as the Shoryuken.
///
/// Its frames are Super Turbo's automatic one (the Old loadout's): the
/// fist strikes on frame 53 and he stands on frame 81.
mod devil_reverse {
    pub const SQUAT: u8 = 2;
    pub const LEAP: u8 = 30;
    pub const RISE: i32 = 3;
    pub const FLIP: u8 = 20;
    pub const FLIP_RISE: i32 = 1;
    pub const DX: i32 = 3;
    pub const STRIKE: u8 = 12;
    pub const STRIKE_DX: i32 = 2;
    pub const DROP: i32 = 4;
    pub const FALL: u8 = 8;
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 4;
    pub const HIT: u32 = 0x46a0a;
    pub const SCORE: u32 = 0x45f52;
}

/// The Double Knee Press (`0x1b`): back charged, then forward and a kick,
/// as Super Turbo has it (BC9, #35). A short start from his stance, then
/// his two kicks, each its own hit (Lee's Double Kick's two hits: 12 deep /
/// 8 shallow, then 14 / 10), carrying him forward; he lands through his
/// crouch. Super Turbo's frames: the first kick from frame 5, the second
/// from 16 to 25, his stance on 37, and 140, 182 or 224 pixels covered by
/// strength ([`knee_press::SPEEDS`]). It scores as the Tatsumaki, whose
/// slot it takes.
mod knee_press {
    pub const START: u8 = 5;
    pub const FIRST: u8 = 11;
    pub const SECOND: u8 = 10;
    /// Light, medium, heavy: pixels a frame while he kicks.
    pub const SPEEDS: [i32; 3] = [7, 9, 11];
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 7;
    pub const FIRST_HIT: u32 = 0x46fa0;
    pub const SECOND_HIT: u32 = 0x4700e;
    pub const SCORE: u32 = 0x46012;
}

/// His SF1+ extras (BC4b, #345): the Psycho Shot (`236` + a punch), the
/// Psycho Blast (`236` + a kick), the Psycho Inferno (`214` + a punch) and
/// the Bison Warp (`623` or `421` + three punches or three kicks). The
/// 1987 style keeps his SF1 kit: the fighter code starts them only where it
/// starts his command normals. Their move ids are past his 1987 moves and
/// throws, clear of his reactions (`0x30..`); the heavy (or three-punch)
/// header is his table's, the others his command-normal area's.
///
/// Each move keeps the frames of the game it comes from at 60 Hz, one frame
/// for one, as the Psycho Axe does: a startup of `S` strikes on the move's
/// frame `S - 1` counted from 0.
pub mod extras {
    pub const SHOT: u8 = 0x29;
    pub const BLAST: u8 = 0x2a;
    pub const INFERNO: u8 = 0x2b;
    /// The `623` warp (three punches: behind the opponent; three kicks: in
    /// front of him) and the `421` warp (three punches: half a screen back;
    /// three kicks: as far back as the screen allows).
    pub const WARP_FORWARD: u8 = 0x2c;
    pub const WARP_BACK: u8 = 0x2d;

    /// The unseen tiles the Blast's and Inferno's strikes draw (each a
    /// 32-pixel cell of four empty ROM tiles): they strike in front of him
    /// with no ROM art, and the move effects draw their burst and pillar
    /// over them ([`crate::fighter`]'s cues tell them apart by these).
    pub const BLAST_TILE: u16 = 0x000e;
    pub const INFERNO_TILE: u16 = 0x0066;

    /// Psycho Shot, Street Fighter Alpha 2's (light, medium, heavy).
    /// `source: supercombo export 2026-12-11, page "Street Fighter Alpha
    /// 2/M. Bison"`: startup 13; on block -16, -18, -20; damage 12, 13, 14;
    /// speed 350, 400 and 450 pixels per 100 frames. The damage keeps Alpha
    /// 2's ratio to its Double Knee Press (15 + 7 = 22, the same source)
    /// against his own Knee Press (12 + 14 = 26, [`super::knee_press`]):
    /// 12, 13, 14 times 26 / 22 is 14.2, 15.4, 16.5.
    pub const SHOT_STARTUP: u8 = 13;
    pub const SHOT_DAMAGE: [u8; 3] = [14, 15, 17];
    pub const SHOT_CHIP: [u8; 3] = [3, 4, 4];
    /// Pixels a frame, two frames each (3.5, 4 and 4.5 a frame).
    pub const SHOT_STEPS: [[u8; 2]; 3] = [[3, 4], [4, 4], [4, 5]];
    /// The frames after the ball leaves his hands: his shot pose held, then
    /// his stance for [`SETTLE`]. Alpha 2 gives no recovery, only the
    /// advantage on block, so these are set from it: a Shot guarded
    /// point-blank (it strikes on his frame 12) puts the opponent in the
    /// Hadoken's 30-frame guard reaction, free on frame 42, and him free 16,
    /// 18 or 20 frames after that, on frame 58, 60 or 62 (`tests/
    /// bison_player.rs` measures it).
    pub const SHOT_HELD: [u8; 3] = [37, 39, 41];
    pub const SETTLE: u8 = 8;

    /// Psycho Blast, Street Fighter V's (light, medium, heavy): startup,
    /// active, recovery. `source: FAT SFVFrameData.json @ 33cda6dabc,
    /// M.Bison / LP|MP|HP Psycho Blast`: 12/10/19, 15/10/18, 19/10/14;
    /// damage 70. The damage keeps SFV's ratio to its Psycho Crusher (100,
    /// `source: FAT SFVFrameData.json @ 33cda6dabc, M.Bison / Psycho
    /// Crusher`) against his own Crusher's deep hit (16, [`super::crusher`]):
    /// 70 / 100 of 16 is 11.2.
    pub const BLAST_FRAMES: [(u8, u8, u8); 3] = [(12, 10, 19), (15, 10, 18), (19, 10, 14)];
    pub const BLAST_DAMAGE: u8 = 11;
    pub const BLAST_CHIP: u8 = 3;

    /// Psycho Inferno, Street Fighter V's (light, medium, heavy): startup,
    /// active, recovery and each hit's damage. `source: FAT
    /// SFVFrameData.json @ 33cda6dabc, M.Bison / LP|MP|HP Psycho Inferno`:
    /// 14/11/32 in 3 hits (25, 25, 30: 80), 16/13/30 in 4 (25 x 3, 15: 90),
    /// 18/15/31 in 5 (20 x 5: 100). Against SFV's Crusher (100), of his
    /// Crusher's 16: 12.8, 14.4 and 16, split as SFV splits them.
    pub const INFERNO_FRAMES: [(u8, u8, u8); 3] = [(14, 11, 32), (16, 13, 30), (18, 15, 31)];
    pub const INFERNO_HITS: [&[u8]; 3] = [&[4, 4, 5], &[4, 4, 4, 2], &[3, 3, 3, 3, 4]];
    pub const INFERNO_CHIP: u8 = 1;

    /// Bison Warp, Ultra Street Fighter IV's. `source: FAT
    /// USF4FrameData.json @ 33cda6dabc, M.Bison / Bison Warp`: he moves on
    /// frame 12, is invincible on frames 1 to 29, and the move lasts 47.
    pub const WARP_MOVES_ON: u8 = 12;
    pub const WARP_INVINCIBLE: u8 = 29;
    pub const WARP_TOTAL: u8 = 47;
    /// Where he reappears from the opponent's centre: Geki's Teleport
    /// Strike's gap (72), in front of him or behind him.
    pub const WARP_GAP: i16 = 72;
    /// How far the three-punch `421` warp takes him back: half the 384-pixel
    /// screen. The three-kick one asks for the whole screen; the wall stops
    /// him.
    pub const WARP_HALF_SCREEN: i16 = 192;
    pub const WARP_FULL_SCREEN: i16 = 384;
}

/// What the bank keeps of his table besides its bytes.
pub(crate) struct Entries {
    pub throw: ThrowEntry,
    /// His intro's cape: the pose code that shows once it is thrown and
    /// where it leaves his hand from that pose's grid centre
    /// ([`super::DataBank::cape`]).
    pub cape: (u16, (i16, i16)),
    /// His hit and knock-out reaction tables ([`DataBank::reaction_tables`]).
    pub reactions: (u32, u32),
    /// His dizzy frame ([`DataBank::dizzy_frame`]).
    pub dizzy: u32,
}

/// His table at his roster slot, his throw entry and his reaction tables.
pub(crate) fn build(rom: &[u8], catalogue: &Catalogue) -> Result<(Region, Entries), String> {
    let base = TABLE;
    let mut region = new_roster_slot(RosterFighter::Bonus(BonusChallenger::Bison));
    let palette = u16::from(RECORD_ROW);
    let geom = |name: &str| catalogue_pose(catalogue, name, palette);
    let pose = |name: &str| -> Result<(PoseGeom, [u8; 16]), String> {
        let p = geom(name)?;
        Ok((p, boxes(name).bytes(&p)))
    };
    let timing = |mv: &str| -> Result<Vec<u8>, String> {
        let m = catalogue.moves.iter().find(|m| m.name == mv).ok_or_else(|| format!("his catalogue has no {mv} move"))?;
        Ok(m.timing.iter().map(|&t| t.clamp(1, 255) as u8).collect())
    };

    let (stance, stance_boxes) = pose("stance")?;
    let (crouch, crouch_boxes) = pose("crouch")?;

    // The intro (`0x00`, the round's walk-in): he warps in [`ARRIVAL`]
    // pixels in from where the walk-in places him, as far from his edge of
    // the screen as his opponent's walk-in stops from the other, wrapped in
    // his cape, then throws it off in place (the owner, 2026-12-11).
    let t = timing("intro")?;
    let (i1, i1b) = pose("intro-1")?;
    let (i2, i2b) = pose("intro-2")?;
    let intro = {
        let mut s = Stream::new(&mut region, i1, i1.top_on_ground());
        let at = s.hold(i2, i2.top_on_ground(), t[1], i2b, 0, 0);
        s.hold(stance, stance.top_on_ground(), t[2], stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut h = header(&still(i1, t[0], i1b).bytes(), i1.top_on_ground(), 0x80, 0x00, [0; 3], intro);
    // The header's x is added to the walk-in's place once, as he enters
    // (facing left, negated).
    let x = i16::from_be_bytes([h[6], h[7]]) + ARRIVAL;
    h[6..8].copy_from_slice(&x.to_be_bytes());
    put_header(&mut region, base, 0x00, &h);

    // The held postures: still headers, no stream.
    let h = header(&still(stance, 1, stance_boxes).bytes(), stance.top_on_ground(), 0x12, 0x01, [0; 3], 0);
    put_header(&mut region, base, 0x01, &h);
    let block_sound = rom_b(rom, TEMPLATE.move_table() + 4 * 0x30 + 0x10);
    let (block, block_boxes) = pose("block")?;
    let h = header(&still(block, 1, block_boxes).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    for id in [0x05u8, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0; 3], 0);
        put_header(&mut region, base, id, &h);
    }
    let (cblock, cblock_boxes) = pose("crouch-block")?;
    let h = header(&still(cblock, 1, cblock_boxes).bytes(), cblock.top_on_ground(), 0x24, 0x08, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x08, &h);

    // The walks (`0x02` forward, `0x03` back): one stride a step, as the
    // 1987 walk is a step the handler repeats while the stick is held. The
    // forward stride plays his walk as the recipe orders it (4-3-2-1), the
    // back stride the other way.
    let walk_names = catalogue.moves.iter().find(|m| m.name == "walk").map(|m| m.poses.clone()).unwrap_or_default();
    for (id, forward) in [(0x02u8, true), (0x03, false)] {
        let mut names: Vec<&str> = walk_names.iter().map(String::as_str).collect();
        if !forward {
            names.reverse();
        }
        let dx = if forward { walk::SPEED } else { -walk::SPEED };
        let poses = names.iter().map(|n| pose(n)).collect::<Result<Vec<_>, _>>()?;
        let stream = {
            let (p0, _) = poses[0];
            let mut s = Stream::new(&mut region, p0, p0.top_on_ground());
            let mut at = None;
            for &(p, b) in &poses[1..] {
                let a = s.travel(p, p.top_on_ground(), walk::FRAMES, (0, dx), b, 0, 0);
                at.get_or_insert(a);
            }
            s.hold(stance, stance.top_on_ground(), 1, stance_boxes, 0, 0);
            s.end();
            at.expect("a walk has more than one pose")
        };
        let (p0, b0) = poses[0];
        let first = Rec { dx: dx as i8, hold: walk::FRAMES - 1, dur: 0, ..still(p0, 1, b0) };
        let h = header(&first.bytes(), p0.top_on_ground(), 0x92, id, [0; 3], stream);
        put_header(&mut region, base, id, &h);
    }

    // The win (`0x0c`): arms crossed (his warp pose). His recipe's "win"
    // wears the cape he threw off in the intro, so the win shows
    // [`WIN_POSE`] instead (the owner, 2026-12-11). As the 1987 wins, a busy
    // move whose stream ends on the pose (the round's end holds it).
    let (win, win_boxes) = pose(WIN_POSE)?;
    let win_sound = rom_b(rom, TEMPLATE.move_table() + 0x0c * 0x30 + 0x10);
    let win_stream = {
        let mut s = Stream::new(&mut region, win, win.top_on_ground());
        let at = s.hold(win, win.top_on_ground(), 4, win_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(win, 4, win_boxes).bytes(), win.top_on_ground(), 0x80, 0x0c, [win_sound, 0, 0], win_stream);
    put_header(&mut region, base, 0x0c, &h);

    // The standing normals: wind-up from his stance, the strike (active,
    // with Ryu's hit function, whose damage follows the button's strength),
    // back to his stance, as the recipe times them.
    let standing = |region: &mut Region, ids: &[u8], t: &[u8], poses: &[&str], strike: usize, sound: u8, hit_fn: u32| -> Result<(), String> {
        let geoms = poses.iter().map(|n| pose(n)).collect::<Result<Vec<_>, _>>()?;
        let (p0, _) = geoms[0];
        let stream = {
            // From the move's first pose, where its header stands him.
            let mut s = Stream::new(region, p0, p0.top_on_ground());
            let at = s.call(routine::SOUND, sound);
            for (i, &(p, b)) in geoms.iter().enumerate().skip(1) {
                let (flags, hit_fn) = if i == strike { (0xa0, hit_fn) } else { (0, 0) };
                s.hold(p, p.top_on_ground(), t[i], b, flags, hit_fn);
            }
            s.end();
            at
        };
        let (p0, b0) = geoms[0];
        let mut first = still(p0, t[0], b0);
        first.flags = 0x20;
        for &id in ids {
            let h = header(&first.bytes(), p0.top_on_ground(), if p0 == crouch { 0xc4 } else { 0xc2 }, id, [0; 3], stream);
            put_header(region, base, id, &h);
        }
        Ok(())
    };
    standing(&mut region, &[0x0d, 0x0e], &frames::JAB, &["stance", "jab", "stance"], 1, PUNCH_SOUND, hit::LIGHT_PUNCH)?;
    standing(&mut region, &[0x0f], &frames::STRONG, &["stance", "strong-punch", "stance"], 1, PUNCH_SOUND, hit::LIGHT_PUNCH)?;
    standing(&mut region, &[0x10], &frames::FIERCE, &["stance", "fierce-punch", "stance"], 1, PUNCH_SOUND, hit::LIGHT_PUNCH)?;
    standing(&mut region, &[0x14], &frames::SHORT, &["stance", "short-kick", "stance"], 1, KICK_SOUND, hit::LIGHT_KICK)?;
    standing(&mut region, &[0x15], &frames::FORWARD, &["stance", "forward-kick", "stance"], 1, KICK_SOUND, hit::LIGHT_KICK)?;
    standing(
        &mut region,
        &[0x16],
        &frames::ROUNDHOUSE,
        &["stance", "roundhouse-chamber", "roundhouse", "roundhouse-chamber", "stance"],
        2,
        KICK_SOUND,
        hit::LIGHT_KICK,
    )?;
    // The crouching normals: the punches by strength (`0x11..=0x13`, and
    // `0x1c..=0x1e`), the light and medium kicks (`0x17`, which the two
    // strengths share: his short), and the slide (`0x18`).
    standing(&mut region, &[0x11, 0x1c], &frames::CROUCHING_JAB, &["crouch", "crouch-jab", "crouch"], 1, PUNCH_SOUND, hit::CROUCHING_PUNCH)?;
    standing(&mut region, &[0x12, 0x1d], &frames::CROUCHING_STRONG, &["crouch", "crouch-strong", "crouch"], 1, PUNCH_SOUND, hit::CROUCHING_PUNCH)?;
    standing(&mut region, &[0x13, 0x1e], &frames::CROUCHING_FIERCE, &["crouch", "crouch-fierce", "crouch"], 1, PUNCH_SOUND, hit::CROUCHING_PUNCH)?;
    standing(&mut region, &[0x17], &frames::CROUCHING_SHORT, &["crouch", "crouch-short", "crouch"], 1, KICK_SOUND, hit::CROUCHING_KICK)?;
    {
        let t = frames::SLIDE;
        let (sl, slb) = pose("slide")?;
        let stream = {
            let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
            let at = s.call(routine::SOUND, KICK_SOUND);
            s.travel(sl, sl.top_on_ground(), t[1], (0, slide::SPEED), slb, 0xa0, hit::SWEEP);
            s.hold(crouch, crouch.top_on_ground(), t[2], crouch_boxes, 0, 0);
            s.end();
            at
        };
        let mut first = still(crouch, t[0], crouch_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), crouch.top_on_ground(), 0xc4, 0x18, [0; 3], stream);
        put_header(&mut region, base, 0x18, &h);
    }

    // Forward + HP: the Psycho Axe (SF1+), a command normal: the fierce
    // punch's move with its own header, kept out of the table (spec #259).
    {
        let t = frames::PSYCHO_AXE;
        let (windup, windup_boxes) = pose("psycho-axe-windup")?;
        let (axe, axe_boxes) = pose("psycho-axe")?;
        let stream = {
            let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
            let at = s.call(routine::SOUND, PUNCH_SOUND);
            s.hold(windup, windup.top_on_ground(), t[1], windup_boxes, 0, 0);
            s.hold(axe, axe.top_on_ground(), t[2], axe_boxes, 0xa0, hit::LIGHT_PUNCH);
            s.hold(stance, stance.top_on_ground(), t[3], stance_boxes, 0, 0);
            s.end();
            at
        };
        let mut first = still(stance, t[0], stance_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), stance.top_on_ground(), 0xc2, 0x10, [0; 3], stream);
        let at = region.put(&h);
        region.patch(base + command_normals::CommandNormal::BisonPsychoAxe.offset(), &at.to_be_bytes());
    }

    // The Psycho Crusher ([`crusher`]): the wind-up from his stance, the
    // torpedo flying at the opponent, then his stance.
    {
        let (wind, wind_boxes) = pose("crusher-windup")?;
        let (torpedo, torpedo_boxes) = pose("crusher-torpedo")?;
        if (torpedo.rows, torpedo.cols, torpedo.attr & 0x400 != 0) != (TORPEDO_GRID.0, TORPEDO_GRID.1, true) {
            return Err(format!("his torpedo's grid is not {TORPEDO_GRID:?} large cells"));
        }
        // Upside down, its grid raised so the drawing stays where it flies,
        // its boxes turned over with it.
        let grid_h = (i32::from(torpedo.rows) + 1) * torpedo.cell();
        let drawn = boxes("crusher-torpedo");
        if grid_h - drawn.body[3] != TORPEDO_LIFT {
            return Err(format!("his torpedo is drawn {} high in a {grid_h} grid", drawn.body[3]));
        }
        let spun = PoseGeom { attr: torpedo.attr | 0x200, ..torpedo };
        let over = |[x0, y0, x1, y1]: [i32; 4]| [x0, grid_h - y1, x1, grid_h - y0];
        let spun_boxes = PixelBoxes {
            push: over(drawn.push),
            head: over(drawn.head),
            body: over(drawn.body),
            attack: drawn.attack.map(over),
        }
        .bytes(&spun);
        let strengths = [Some(command_normals::CommandNormal::BisonLightCrusher), Some(command_normals::CommandNormal::BisonMediumCrusher), None];
        for (normal, (windup, flight, speed)) in strengths.into_iter().zip(crusher::STRENGTHS) {
            let stream = {
                let mut s = Stream::new(&mut region, wind, wind.top_on_ground());
                let at = s.call(routine::SOUND, PUNCH_SOUND);
                let (mut left, mut upside_down) = (flight, false);
                while left > 0 {
                    let frames = left.min(crusher::SPIN);
                    let (p, b, top) = if upside_down {
                        (spun, spun_boxes, torpedo.top_on_ground() - TORPEDO_LIFT)
                    } else {
                        (torpedo, torpedo_boxes, torpedo.top_on_ground())
                    };
                    s.travel(p, top, frames, (0, speed), b, 0xa0, crusher::HIT);
                    left -= frames;
                    upside_down = !upside_down;
                }
                s.hold(stance, stance.top_on_ground(), crusher::LAND, stance_boxes, 0, 0);
                s.end();
                at
            };
            let mut first = still(wind, windup, wind_boxes);
            first.flags = 0x20;
            let h = header(&first.bytes(), wind.top_on_ground(), 0xc2, 0x1a, [0; 3], stream);
            match normal {
                Some(normal) => {
                    let at = region.put(&h);
                    region.patch(base + normal.offset(), &at.to_be_bytes());
                }
                None => put_header(&mut region, base, 0x1a, &h),
            }
        }
        let command = SpecialSlot { tracker: CHARGE_BACK_FORWARD, kick: false, melee: true, low_in_air: false, score: crusher::SCORE };
        set_special(&mut region, base, 0x1a, command);
    }

    // The Head Press ([`head_press`]), then the Skull Diver a punch in
    // its bounce follows up with ([`skull_diver`]).
    {
        let (apex_top, window);
        let (tuck, tuck_boxes) = pose("jump-tuck")?;
        let (press, press_boxes) = pose("head-press")?;
        // The step a frame that brings `pose` from `top` down to his
        // crouch's centre on the ground in `frames` (the crouch then puts
        // him on it).
        let ground_centre = crouch.top_on_ground() + crouch.half().1;
        let fall = |pose: PoseGeom, top: i32, frames: u8| (ground_centre - (top + pose.half().1)).max(0) / i32::from(frames);
        let stream = {
            let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
            let at = s.hold(crouch, crouch.top_on_ground(), head_press::SQUAT, crouch_boxes, 0, 0);
            let top = s.top + s.pose.half().1 - tuck.half().1;
            s.travel(tuck, top, head_press::LEAP, (-head_press::RISE, head_press::DX), tuck_boxes, 0, 0);
            s.call(routine::SOUND, KICK_SOUND);
            s.strike(press, head_press::STOMP, (head_press::DROP, head_press::DX), press_boxes, 0xa0, head_press::HIT);
            let top = s.top + s.pose.half().1 - tuck.half().1;
            s.travel(tuck, top, head_press::BOUNCE_UP, (-head_press::BOUNCE_RISE, -head_press::BACK), tuck_boxes, 0, 0);
            apex_top = s.top;
            let frames = head_press::FALL_FIRST + head_press::FALL_SECOND;
            let dy = fall(tuck, apex_top, frames);
            let first = s.travel(tuck, apex_top, head_press::FALL_FIRST, (dy, -head_press::BACK), tuck_boxes, 0, 0);
            let top = s.top;
            let second = s.travel(tuck, top, head_press::FALL_SECOND, (dy, -head_press::BACK), tuck_boxes, 0, 0);
            // A fighter's stream pointer names the record after the one
            // shown: the window is while the bounce rises and first falls.
            window = (first, second + 0x20);
            s.hold(crouch, crouch.top_on_ground(), head_press::LAND, crouch_boxes, 0, 0);
            s.hold(stance, stance.top_on_ground(), head_press::SETTLE, stance_boxes, 0, 0);
            s.end();
            at
        };
        let mut first = still(crouch, 1, crouch_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), crouch.top_on_ground(), 0xc2, 0x19, [0; 3], stream);
        put_header(&mut region, base, 0x19, &h);
        let command = SpecialSlot { tracker: CHARGE_DOWN_UP, kick: true, melee: true, low_in_air: false, score: head_press::SCORE };
        set_special(&mut region, base, 0x19, command);

        // The Skull Diver starts from the bounce's top.
        let (diver, diver_boxes) = pose("skull-diver")?;
        let stream = {
            let mut s = Stream::new(&mut region, tuck, apex_top);
            let at = s.travel(tuck, apex_top, skull_diver::UP, (-skull_diver::RISE, skull_diver::DX), tuck_boxes, 0, 0);
            s.call(routine::SOUND, PUNCH_SOUND);
            let top = s.top + s.pose.half().1 - diver.half().1;
            let drop = fall(diver, top, skull_diver::DIVE);
            s.travel(diver, top, skull_diver::DIVE, (drop, skull_diver::DIVE_DX), diver_boxes, 0xa0, skull_diver::HIT);
            s.hold(crouch, crouch.top_on_ground(), skull_diver::LAND, crouch_boxes, 0, 0);
            s.hold(stance, stance.top_on_ground(), skull_diver::SETTLE, stance_boxes, 0, 0);
            s.end();
            at
        };
        let mut first = still(tuck, 1, tuck_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), apex_top, 0xc2, 0x19, [0; 3], stream);
        let at = region.put(&h);
        let normal = command_normals::CommandNormal::BisonSkullDiver;
        region.patch(base + normal.offset(), &at.to_be_bytes());
        region.patch(base + normal.window_offset(), &window.0.to_be_bytes());
        region.patch(base + normal.window_offset() + 4, &window.1.to_be_bytes());
    }

    // The Devil Reverse ([`devil_reverse`]).
    {
        let (tuck, tuck_boxes) = pose("jump-tuck")?;
        let (flip, flip_boxes) = pose("devil-reverse-1")?;
        let (fist, fist_boxes) = pose("devil-reverse-2")?;
        let ground_centre = crouch.top_on_ground() + crouch.half().1;
        let stream = {
            let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
            let at = s.hold(crouch, crouch.top_on_ground(), devil_reverse::SQUAT, crouch_boxes, 0, 0);
            let top = s.top + s.pose.half().1 - tuck.half().1;
            s.travel(tuck, top, devil_reverse::LEAP, (-devil_reverse::RISE, devil_reverse::DX), tuck_boxes, 0, 0);
            s.strike(flip, devil_reverse::FLIP, (-devil_reverse::FLIP_RISE, devil_reverse::DX), flip_boxes, 0, 0);
            s.call(routine::SOUND, PUNCH_SOUND);
            s.strike(fist, devil_reverse::STRIKE, (devil_reverse::DROP, devil_reverse::STRIKE_DX), fist_boxes, 0xa0, devil_reverse::HIT);
            // Tucked, down to his crouch's centre on the ground.
            let top = s.top + s.pose.half().1 - tuck.half().1;
            let drop = (ground_centre - (top + tuck.half().1)).max(0) / i32::from(devil_reverse::FALL);
            s.travel(tuck, top, devil_reverse::FALL, (drop, 0), tuck_boxes, 0, 0);
            s.hold(crouch, crouch.top_on_ground(), devil_reverse::LAND, crouch_boxes, 0, 0);
            s.hold(stance, stance.top_on_ground(), devil_reverse::SETTLE, stance_boxes, 0, 0);
            s.end();
            at
        };
        let mut first = still(crouch, 1, crouch_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), crouch.top_on_ground(), 0xc2, 0x1f, [0; 3], stream);
        put_header(&mut region, base, 0x1f, &h);
        let command = SpecialSlot { tracker: CHARGE_DOWN_UP, kick: false, melee: true, low_in_air: false, score: devil_reverse::SCORE };
        set_special(&mut region, base, 0x1f, command);
    }

    // The Double Knee Press ([`knee_press`]).
    {
        let (first, first_boxes) = pose("knee-press-1")?;
        let (second, second_boxes) = pose("knee-press-2")?;
        let strengths = [Some(command_normals::CommandNormal::BisonLightKneePress), Some(command_normals::CommandNormal::BisonMediumKneePress), None];
        for (normal, speed) in strengths.into_iter().zip(knee_press::SPEEDS) {
            let stream = {
                let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
                let at = s.call(routine::SOUND, KICK_SOUND);
                s.travel(first, first.top_on_ground(), knee_press::FIRST, (0, speed), first_boxes, 0xa0, knee_press::FIRST_HIT);
                s.call(routine::SOUND, KICK_SOUND);
                s.travel(second, second.top_on_ground(), knee_press::SECOND, (0, speed), second_boxes, 0xa0, knee_press::SECOND_HIT);
                s.hold(crouch, crouch.top_on_ground(), knee_press::LAND, crouch_boxes, 0, 0);
                s.hold(stance, stance.top_on_ground(), knee_press::SETTLE, stance_boxes, 0, 0);
                s.end();
                at
            };
            let mut first_rec = still(stance, knee_press::START, stance_boxes);
            first_rec.flags = 0x20;
            let h = header(&first_rec.bytes(), stance.top_on_ground(), 0xc2, 0x1b, [0; 3], stream);
            match normal {
                Some(normal) => {
                    let at = region.put(&h);
                    region.patch(base + normal.offset(), &at.to_be_bytes());
                }
                None => put_header(&mut region, base, 0x1b, &h),
            }
        }
        let command = SpecialSlot { tracker: CHARGE_BACK_FORWARD, kick: true, melee: true, low_in_air: false, score: knee_press::SCORE };
        set_special(&mut region, base, 0x1b, command);
    }

    // His SF1+ extras ([`extras`]).
    {
        use command_normals::CommandNormal as C;
        use extras::*;
        /// The Hadoken's template, whose layout, palette, collision flags,
        /// launch sound and flight frames the Shot's starts from; its hit
        /// and 2P chip entries, whose score and reactions the extras' keep;
        /// its explosion, where a Shot breaks up; and the heavy hit spark
        /// (the Tatsumaki's), where a Blast or Inferno strike lands.
        const HADOKEN: u32 = 0x186dc;
        const HADOKEN_HIT: u32 = 0x4345e;
        const HADOKEN_CHIP: u32 = 0x43466;
        const EXPLOSION: u32 = 0x186fc;
        const SPARK: u32 = 0x186bc;
        /// Where the Shot leaves his hands, and where the Blast and each
        /// Inferno pillar strike: their centres ahead of his centre and
        /// above the ground, and the strikes' half-sizes (the burst's and
        /// pillar's drawings, `bison-psycho-blast.png` and
        /// `bison-psycho-inferno.png` in the move effects).
        const SHOT_AT: (i32, i32) = (56, 66);
        const BLAST_AT: (i32, i32) = (64, 56);
        const BLAST_HALF: (u8, u8) = (22, 20);
        const INFERNO_AT: (i32, i32) = (60, 57);
        const INFERNO_HALF: (u8, u8) = (56, 18);

        let entry = |from: u32, damage: u8| -> [u8; 8] {
            let mut e: [u8; 8] = std::array::from_fn(|i| rom_b(rom, from + i as u32));
            e[1] = damage;
            e
        };
        // An effect's handlers: against a fighter (kind, flags, 0, 0, hit
        // entry, chip entry, impact), and for the Shot an attack box and
        // a projectile (kind, 0, 0, 0, impact), as the Hadoken meets them.
        let handlers = |region: &mut Region, damage: u8, chip: u8, impact: u32, clashes: bool| -> [u32; 3] {
            let hit_entry = region.put(&entry(HADOKEN_HIT, damage));
            let chip_entry = region.put(&entry(HADOKEN_CHIP, chip));
            let hit = region.put(&[ROUTINE_EFFECT_HIT, 0, 0, 0]);
            region.put_l(hit_entry);
            region.put_l(chip_entry);
            region.put_l(impact);
            if !clashes {
                return [hit, 0, 0];
            }
            let vs_attack = region.put(&[ROUTINE_EFFECT_VS_ATTACK, 0, 0, 0]);
            region.put_l(impact);
            let vs_projectile = region.put(&[ROUTINE_EFFECT_VS_PROJECTILE, 0, 0, 0]);
            region.put_l(impact);
            [hit, vs_attack, vs_projectile]
        };
        // A template from the Hadoken's: its tile, its offset from his grid's
        // centre (y, x), its first frame's hold, step and half-sizes, its
        // collision flags, sound, stream and handlers.
        #[allow(clippy::too_many_arguments)]
        let template = |code: u16, at: (i16, i16), hold: u8, dx: u8, half: Option<(u8, u8)>, flags: u8, sound: u8, stream: u32, handlers: [u32; 3]| -> [u8; 0x20] {
            let mut t: [u8; 0x20] = std::array::from_fn(|i| rom_b(rom, HADOKEN + i as u32));
            t[0..2].copy_from_slice(&code.to_be_bytes());
            t[4..6].copy_from_slice(&at.0.to_be_bytes());
            t[6..8].copy_from_slice(&at.1.to_be_bytes());
            t[9] = hold;
            t[0xa] = 0;
            t[0xb] = dx;
            if let Some((h, w)) = half {
                t[0xc] = h;
                t[0xd] = w;
            }
            t[0xe] = flags;
            t[0xf] = sound;
            t[0x10..0x14].copy_from_slice(&stream.to_be_bytes());
            for (i, h) in handlers.iter().enumerate() {
                t[0x14 + 4 * i..0x18 + 4 * i].copy_from_slice(&h.to_be_bytes());
            }
            t
        };
        // A point `(ahead, up)` from his centre on the ground, from the grid
        // centre of `p` (the pose he shows when the effect spawns).
        let offset = |p: &PoseGeom, (ahead, up): (i32, i32)| -> (i16, i16) {
            let centre_y = p.top_on_ground() + p.half().1;
            ((GROUND - up - centre_y) as i16, (ahead - i32::from(p.x_offset())) as i16)
        };
        let spawn = |region: &mut Region, template: u32| -> u32 {
            let at = region.put(&[ROUTINE_PROJECTILE, 0, 0, 0]);
            region.put_l(template);
            at
        };
        let bind = |region: &mut Region, normal: Option<C>, id: u8, h: &[u8; 0x30]| match normal {
            Some(normal) => {
                let at = region.put(h);
                region.patch(base + normal.offset(), &at.to_be_bytes());
            }
            None => put_header(region, base, id, h),
        };
        let header_rec = |p: PoseGeom, frames: u8, boxes: [u8; 16], flags: u8| {
            let mut first = still(p, frames, boxes);
            first.flags = flags;
            first
        };

        // The Psycho Shot: from his stance he winds up, the ball leaves his
        // hands on frame 13 and flies at the strength's speed; one of his
        // is on the screen at a time (the fighter code's rule).
        let (windup, windup_boxes) = pose("psycho-shot-windup")?;
        let (shot, shot_boxes) = pose("psycho-shot")?;
        let flight_rom = rom_l(rom, HADOKEN + 0x10);
        let flags = rom_b(rom, HADOKEN + 0xe);
        let sound = rom_b(rom, HADOKEN + 0xf);
        let strengths = [Some(C::BisonLightPsychoShot), Some(C::BisonMediumPsychoShot), None];
        for (level, normal) in strengths.into_iter().enumerate() {
            let [first, second] = SHOT_STEPS[level];
            // The Hadoken's two flight frames, two frames each at the
            // strength's steps, over and over until it leaves the screen.
            let flight = region.here();
            for (k, step) in [first, second].into_iter().enumerate() {
                let mut f: [u8; 8] = std::array::from_fn(|i| rom_b(rom, flight_rom + 8 * k as u32 + i as u32));
                f[0] = 2;
                f[3] = step;
                region.put(&f);
            }
            region.put(&[0xfe, 0]);
            region.put_l(flight);
            let h = handlers(&mut region, SHOT_DAMAGE[level], SHOT_CHIP[level], EXPLOSION, true);
            let code = u16::from_be_bytes([rom_b(rom, flight_rom + 6), rom_b(rom, flight_rom + 7)]);
            let t = template(code, offset(&windup, SHOT_AT), 2, second, None, flags, sound, flight, h);
            let t = region.put(&t);
            let release = spawn(&mut region, t);
            let stream = {
                let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
                let at = s.hold(windup, windup.top_on_ground(), SHOT_STARTUP - 1 - frames::EXTRA_STANCE, windup_boxes, 0, 0);
                s.call(release, 0);
                s.hold(shot, shot.top_on_ground(), SHOT_HELD[level], shot_boxes, 0, 0);
                s.hold(stance, stance.top_on_ground(), SETTLE, stance_boxes, 0, 0);
                s.end();
                at
            };
            let first = header_rec(stance, frames::EXTRA_STANCE, stance_boxes, 0x20);
            let h = header(&first.bytes(), stance.top_on_ground(), 0xc2, SHOT, [0; 3], stream);
            bind(&mut region, normal, SHOT, &h);
        }

        // The Psycho Blast: a burst at arm's length, active 10 frames.
        let (windup, windup_boxes) = pose("psycho-blast-windup")?;
        let (blast, blast_boxes) = pose("psycho-blast")?;
        let strengths = [Some(C::BisonLightPsychoBlast), Some(C::BisonMediumPsychoBlast), None];
        for (normal, (startup, active, recovery)) in strengths.into_iter().zip(BLAST_FRAMES) {
            let end = region.end();
            let h = handlers(&mut region, BLAST_DAMAGE, BLAST_CHIP, SPARK, false);
            let t = template(BLAST_TILE, offset(&windup, BLAST_AT), active - 1, 0, Some(BLAST_HALF), 0x80, 0, end, h);
            let t = region.put(&t);
            let strike = spawn(&mut region, t);
            let stream = {
                let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
                let at = s.call(routine::SOUND, PUNCH_SOUND);
                s.hold(windup, windup.top_on_ground(), startup - 1 - frames::EXTRA_STANCE, windup_boxes, 0, 0);
                s.call(strike, 0);
                s.hold(blast, blast.top_on_ground(), active + recovery - SETTLE, blast_boxes, 0, 0);
                s.hold(stance, stance.top_on_ground(), SETTLE, stance_boxes, 0, 0);
                s.end();
                at
            };
            let first = header_rec(stance, frames::EXTRA_STANCE, stance_boxes, 0x20);
            let h = header(&first.bytes(), stance.top_on_ground(), 0xc2, BLAST, [0; 3], stream);
            bind(&mut region, normal, BLAST, &h);
        }

        // The Psycho Inferno: his hands raised, a pillar of his flame in
        // front of him for the active frames, one strike after another
        // (each its share of them, the last the rest).
        let (start, start_boxes) = pose("psycho-inferno-start")?;
        let (raised, raised_boxes) = pose("psycho-inferno")?;
        let strengths = [Some(C::BisonLightPsychoInferno), Some(C::BisonMediumPsychoInferno), None];
        for ((normal, (startup, active, recovery)), hits) in strengths.into_iter().zip(INFERNO_FRAMES).zip(INFERNO_HITS) {
            let count = hits.len() as u8;
            let slices: Vec<u8> = (0..count).map(|k| if k + 1 == count { active - (active / count) * (count - 1) } else { active / count }).collect();
            let mut strikes = Vec::new();
            for (k, (&damage, &frames)) in hits.iter().zip(&slices).enumerate() {
                let end = region.end();
                let h = handlers(&mut region, damage, INFERNO_CHIP, SPARK, false);
                // The first spawns from his start pose, the rest from his
                // raised hands.
                let from = if k == 0 { &start } else { &raised };
                let t = template(INFERNO_TILE, offset(from, INFERNO_AT), frames - 1, 0, Some(INFERNO_HALF), 0x80, 0, end, h);
                let t = region.put(&t);
                strikes.push(spawn(&mut region, t));
            }
            let stream = {
                let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
                let at = s.call(routine::SOUND, PUNCH_SOUND);
                s.hold(start, start.top_on_ground(), startup - 1 - frames::EXTRA_STANCE, start_boxes, 0, 0);
                for (&strike, &frames) in strikes.iter().zip(&slices) {
                    s.call(strike, 0);
                    s.hold(raised, raised.top_on_ground(), frames, raised_boxes, 0, 0);
                }
                s.hold(raised, raised.top_on_ground(), recovery - SETTLE, raised_boxes, 0, 0);
                s.hold(stance, stance.top_on_ground(), SETTLE, stance_boxes, 0, 0);
                s.end();
                at
            };
            let first = header_rec(stance, frames::EXTRA_STANCE, stance_boxes, 0x20);
            let h = header(&first.bytes(), stance.top_on_ground(), 0xc2, INFERNO, [0; 3], stream);
            bind(&mut region, normal, INFERNO, &h);
        }

        // The Bison Warp: he vanishes, invincible, moves on frame 12 and
        // shows again, invincible to frame 29, and stands on frame 47.
        let (warp, warp_boxes) = pose("warp")?;
        let warps = [
            (WARP_FORWARD, None, 0u8, -WARP_GAP),
            (WARP_FORWARD, Some(C::BisonKickWarpForward), 0, WARP_GAP),
            (WARP_BACK, None, 1, WARP_HALF_SCREEN),
            (WARP_BACK, Some(C::BisonKickWarpBack), 1, WARP_FULL_SCREEN),
        ];
        for (id, normal, mode, distance) in warps {
            let mv = region.put(&[ROUTINE_BISON_WARP, mode]);
            region.put(&distance.to_be_bytes());
            let shown = WARP_INVINCIBLE - (WARP_MOVES_ON - 1);
            let stream = {
                let mut s = Stream::new(&mut region, warp, warp.top_on_ground());
                let at = s.call(mv, 0);
                s.hold(warp, warp.top_on_ground(), shown, warp_boxes, 0x08, 0);
                s.hold(warp, warp.top_on_ground(), WARP_TOTAL - WARP_INVINCIBLE - SETTLE, warp_boxes, 0, 0);
                s.hold(stance, stance.top_on_ground(), SETTLE, stance_boxes, 0, 0);
                s.end();
                at
            };
            let first = header_rec(warp, WARP_MOVES_ON - 1, warp_boxes, 0x08);
            let h = header(&first.bytes(), warp.top_on_ground(), 0xc2, id, [0; 3], stream);
            bind(&mut region, normal, id, &h);
        }
    }

    // His jumps (`0x09` neutral, `0x0a` forward, `0x0b` back): a crouch to
    // take off and land, rising and falling in his jump-up pose, tucked at
    // the top.
    let (rising, rising_boxes) = (crouch, crouch_boxes);
    let (lift, lift_boxes) = pose("jump-up")?;
    let (tuck, tuck_boxes) = pose("jump-tuck")?;
    let air = Air {
        rom,
        jump_top: tuck,
        top_boxes: tuck_boxes,
        fall: lift,
        fall_boxes: lift_boxes,
        landing: rising,
        landing_boxes: rising_boxes,
        stance,
        stance_boxes,
    };
    let apex = 24;
    let jump_attack = |region: &mut Region, name: &str, hit_fn: u32, step_dx: i32, sound: u8| -> Result<u32, String> {
        let (p, b) = pose(name)?;
        // As the other bank fighters' jump attacks: held at the top, then
        // falling through the strike (2 a frame straight up, 3 on a
        // diagonal) and 4 a frame after it.
        let plan = if step_dx == 0 { [0, 2, 4] } else { [0, 3, 4] };
        air.attack(region, apex, p, b, hit_fn, step_dx, plan, sound)
    };
    let mut rows = [[(0u8, 0u32); 3]; 6];
    for (row, (id, step_dx)) in [(0x20u8, 0), (0x21, 4), (0x22, -4)].into_iter().enumerate() {
        for (level, name) in ["jumping-jab", "jumping-strong", "jumping-punch"].into_iter().enumerate() {
            rows[row][level] = (id, jump_attack(&mut region, name, hit::JUMP_PUNCH, step_dx, PUNCH_SOUND)?);
        }
    }
    for (row, (id, step_dx, heavy)) in
        [(0x23u8, 0, "jumping-heavy-kick"), (0x24, 4, "jumping-kick"), (0x25, -4, "jumping-kick")].into_iter().enumerate()
    {
        for (level, name) in ["jumping-short", "jumping-forward", heavy].into_iter().enumerate() {
            let id = if row == 0 && level == 2 { 0x26 } else { id };
            rows[3 + row][level] = (id, jump_attack(&mut region, name, hit::JUMP_KICK, step_dx, KICK_SOUND)?);
        }
    }
    let landing_centre = air.landing.top_on_ground() + air.landing.half().1;
    let apex_routine = put_apex_record(&mut region, base, landing_centre, rows);
    for (id, step_dx) in [(0x09u8, 0), (0x0a, 4), (0x0b, -4)] {
        let jump_stream = {
            // The take-off squat is on the ground: he is airborne (`RISING`,
            // which lets a jump attack start) only once he lifts off, as the
            // 1987 jumps mark it after their squat.
            let mut s = Stream::new(&mut region, rising, rising.top_on_ground());
            let at = s.hold(rising, rising.top_on_ground(), 3, rising_boxes, 0, 0);
            s.call(routine::RISING, 0);
            s.travel(lift, rising.top_on_ground() + rising.half().1 - lift.half().1, 5, (-8, step_dx), lift_boxes, 0, 0);
            let tuck_top = s.top + s.pose.half().1 - tuck.half().1;
            s.travel(tuck, tuck_top, 5, (-8, step_dx), tuck_boxes, 0, 0);
            s.call(apex_routine, 0xff);
            let apex_top = s.top;
            s.travel(tuck, apex_top, 4, (0, step_dx), tuck_boxes, 0, 0);
            s.travel(tuck, apex_top, 5, (8, step_dx), tuck_boxes, 0, 0);
            s.call(routine::FALLING, 0);
            let fall_top = s.top + s.pose.half().1 - lift.half().1;
            s.travel(lift, fall_top, 5, (8, step_dx), lift_boxes, 0, 0);
            s.hold(rising, rising.top_on_ground(), 1, rising_boxes, 0, 0);
            s.call(routine::LANDING, 0);
            s.hold(rising, rising.top_on_ground(), 3, rising_boxes, 0, 0);
            s.hold(stance, stance.top_on_ground(), 1, stance_boxes, 0, 0);
            s.end();
            at
        };
        let h = header(&still(rising, 1, rising_boxes).bytes(), rising.top_on_ground(), 0x80, id, [0x82, 0x05, 0x19], jump_stream);
        put_header(&mut region, base, id, &h);
    }

    // His throw, his being thrown and getting up from it: the recipe's
    // throw and thrown moves, and his knockdown's last poses as the get-up.
    let mut with_get_up = catalogue.clone();
    if let Some(knockdown) = catalogue.moves.iter().find(|m| m.name == "knockdown") {
        let at = knockdown.poses.iter().position(|p| p == "lying").ok_or("his knockdown has no lying pose")?;
        with_get_up.moves.push(sf_video::art::Move {
            name: "get-up".to_owned(),
            poses: knockdown.poses[at..].to_vec(),
            timing: knockdown.timing[at..].to_vec(),
            note: String::new(),
        });
    }
    let throw = build_throws(rom, &mut region, TEMPLATE, &with_get_up, &|pose| pose)?;
    let reactions = build_reactions(rom, &mut region, &pose)?;
    // His dizzy: the stun styles' sway shows this frame in place of a hit
    // reaction's, from his stance, standing on the ground.
    let dizzy = {
        let (d, b) = pose("dizzy")?;
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(d, d.top_on_ground(), 1, b, 0, 0);
        s.end();
        at
    };
    // The cape leaves his hand as his stance replaces the throw: its centre
    // is where the cape is drawn in the throw pose ([`CAPE_IN_THROW`]),
    // measured from the stance grid's centre.
    let cape = {
        let (throw, _) = pose("intro-2")?;
        let at = |p: &PoseGeom, (x, y): (i32, i32)| (i32::from(p.anchor[0]) + x, i32::from(p.anchor[1]) + y);
        let (cx, cy) = at(&throw, CAPE_IN_THROW);
        let (sx, sy) = at(&stance, stance.half());
        (stance.code, ((cx - sx) as i16, (cy - sy) as i16))
    };
    Ok((region, Entries { throw, reactions, dizzy, cape }))
}

/// One item of a 1987 reaction stream.
#[derive(Clone, Copy, Debug)]
enum Item {
    Frame { hold: u8, dur: u8, code: u16, dy: i8, dx: i8 },
    Call(u32, u8),
    /// Stand the next frame's pose on the ground (where he lands).
    Ground,
    End,
}

/// The host's 1987 pose (by its ROM code) that a reaction frame shows, as
/// his: Sagat's stagger (`0x2e00`), recovery and stance (`0x2c04`,
/// `0x2c00`), crouched (`0x2e06`), airborne (`0x2e0c`) and lying (`0x2e88`)
/// frames. The heavy stagger (`0x32`) and the low knock-out (`0x48`) take his
/// low hit; a crouching reaction (`0x3a..=0x3c`, `0x49`) his crouching hit,
/// rising through his crouch; a knock-out falling (stepping down) his fall.
/// In the air (`airborne`, before he lands) his poses with the ground's
/// shadow painted under their feet would carry it up with him, so the
/// stagger shows his air hit, the crouch his jump tuck and the stance his
/// jump (the owner, 2026-12-11).
fn reaction_pose(id: u8, code: u16, dy: i8, airborne: bool) -> Result<&'static str, String> {
    let crouching = (0x3a..=0x3c).contains(&id) || id == 0x49;
    Ok(match code {
        0x2e00 if airborne => "air-hit",
        0x2e06 if airborne => "jump-tuck",
        0x2c00 | 0x2c04 if airborne => "jump-up",
        0x2e00 if crouching => "crouch",
        0x2e00 if id == 0x32 || id == 0x48 => "hit-low",
        0x2e00 => "hit-high",
        0x2c00 | 0x2c04 => "stance",
        0x2e06 if crouching => "crouch-hit",
        0x2e06 => "crouch",
        0x2e0c if id >= 0x40 && dy > 0 => "fall",
        0x2e0c => "air-hit",
        0x2e88 => "lying",
        _ => return Err(format!("reaction {id:#04x} shows ROM frame {code:#06x}, which has no pose of his")),
    })
}

/// A 1987 reaction stream's items, with [`Item::Ground`] where he lands: before
/// the landing call that follows his airborne frames (whose knock-out load
/// takes the next frame at once), or before the first frame on the ground.
fn reaction_items(rom: &[u8], mut a: u32) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    for _ in 0..32 {
        match rom_b(rom, a) {
            0xff => {
                items.push(Item::Call(rom_l(rom, a + 2), rom_b(rom, a + 1)));
                a += 6;
            }
            0xfd => {
                items.push(Item::End);
                break;
            }
            0xfe => return Err(format!("a reaction stream jumps at {a:#x}")),
            hold => {
                let code = rom_w(rom, a + 2);
                items.push(Item::Frame { hold, dur: rom_b(rom, a + 1), code, dy: rom_b(rom, a + 6) as i8, dx: rom_b(rom, a + 7) as i8 });
                a += 0x20;
            }
        }
    }
    let airborne = |item: &Item| matches!(item, Item::Frame { code: 0x2e0c, .. });
    let mut out = Vec::with_capacity(items.len() + 1);
    let mut in_air = false;
    for (k, item) in items.iter().enumerate() {
        match item {
            Item::Call(routine::LANDING, _) if in_air => {
                out.push(Item::Ground);
                in_air = false;
            }
            Item::Frame { .. } if in_air && !airborne(item) => {
                out.push(Item::Ground);
                in_air = false;
            }
            Item::Frame { .. } => in_air |= airborne(item) && k + 1 < items.len(),
            _ => {}
        }
        out.push(*item);
    }
    Ok(out)
}

/// His hit (`0x30..=0x3c`) and knock-out (`0x40..=0x4a`) reaction tables: his
/// host's 1987 CPU tables, entry for entry (posture, sound), each stream
/// frame for frame (its timing and its knockback), in his poses. A reaction
/// on the ground starts with his pose standing on it; an airborne one keeps
/// the centre he was hit at and falls until he lands, where his next pose
/// stands on the ground. The entries' stream words are offsets in his slot
/// ([`reaction_stream`]).
fn build_reactions(
    rom: &[u8],
    region: &mut Region,
    pose: &dyn Fn(&str) -> Result<(PoseGeom, [u8; 16]), String>,
) -> Result<(u32, u32), String> {
    let (alive_rom, ko_rom) = TEMPLATE.reaction_tables().ok_or("his template has no reaction tables")?;
    let slot = region.base;
    let centre_record = |region: &mut Region, p: &PoseGeom| {
        let centre = (p.top_on_ground() + p.half().1) as u16;
        let [hi, lo] = centre.to_be_bytes();
        region.put(&[ROUTINE_CENTRE_Y, 0, hi, lo])
    };
    let mut entries = Vec::new();
    for (table, count, first) in [(alive_rom, 13u8, 0x30u8), (ko_rom, 11, 0x40)] {
        for k in 0..count {
            let e = table + 4 * u32::from(k);
            let id = first + k;
            let items = reaction_items(rom, u32::from(rom_w(rom, e)))?;
            let grounded = rom_b(rom, e + 2) != 0x89;
            let mut airborne = !grounded;
            let frames: Vec<(PoseGeom, [u8; 16])> = items
                .iter()
                .filter_map(|item| match *item {
                    Item::Frame { code, dy, .. } => Some(reaction_pose(id, code, dy, airborne).and_then(|n| pose(n))),
                    Item::Ground => {
                        airborne = false;
                        None
                    }
                    _ => None,
                })
                .collect::<Result<_, _>>()?;
            let (first_pose, _) = *frames.first().ok_or_else(|| format!("reaction {id:#04x} has no frame"))?;
            // The routine records his landings call, before the stream.
            let mut grounds = Vec::new();
            let mut next = 0;
            for item in &items {
                match item {
                    Item::Frame { .. } => next += 1,
                    Item::Ground => grounds.push(centre_record(region, &frames[next].0)),
                    _ => {}
                }
            }
            let lead = grounded.then(|| centre_record(region, &first_pose));
            let mut s = Stream::new(region, first_pose, if grounded { first_pose.top_on_ground() } else { 0 });
            let start = match lead {
                Some(routine) => s.call(routine, 0),
                None => s.region.here(),
            };
            let (mut frame, mut ground) = (0, 0);
            let mut on_ground = grounded;
            let mut placed = grounded;
            for item in &items {
                match *item {
                    Item::Frame { hold, dur, dy, dx, .. } => {
                        let (p, b) = frames[frame];
                        frame += 1;
                        let rec = |dy: i32, hold: u8| Rec { hold, dur, pose: p, dy: dy as i8, dx, boxes: b, flags: 0x08, x_offset: p.x_offset(), hit: 0 };
                        if !on_ground {
                            // In the air: about the kept centre, stepping as
                            // the 1987 frame does.
                            s.region.put(&rec(i32::from(dy), hold).bytes());
                            s.top = s.top + s.pose.half().1 - p.half().1 + i32::from(dy) * (i32::from(hold) + 1);
                        } else {
                            let offset = if placed { 0 } else { s.offset_to(&p, p.top_on_ground()) };
                            if offset == 0 || hold == 0 {
                                s.region.put(&rec(offset, hold).bytes());
                            } else {
                                s.region.put(&rec(offset, 0).bytes());
                                s.region.put(&rec(0, hold - 1).bytes());
                            }
                            s.top = p.top_on_ground();
                        }
                        s.pose = p;
                        placed = false;
                    }
                    Item::Ground => {
                        s.call(grounds[ground], 0);
                        ground += 1;
                        on_ground = true;
                        placed = true;
                    }
                    Item::Call(r, arg) => {
                        s.call(r, arg);
                    }
                    Item::End => {
                        s.end();
                    }
                }
            }
            let word = start.checked_sub(slot).filter(|&w| w < FIGHTER_SPAN).ok_or("a reaction stream outside his slot")?;
            entries.push([(word >> 8) as u8, word as u8, rom_b(rom, e + 2), rom_b(rom, e + 3)]);
        }
    }
    let alive = region.here();
    for entry in &entries[..13] {
        region.put(entry);
    }
    let ko = region.here();
    for entry in &entries[13..] {
        region.put(entry);
    }
    Ok((alive, ko))
}

/// How far his intro's header moves him in from the walk-in's place: the
/// walk-in places a boss at the screen's edge and walks him in, but he
/// appears where he fights from. Measured: his stance then stands as far
/// in from the left of the screen as Ken's walk-in stops from the right
/// (the first 46 pixels only bring him off the stage's wall).
pub const ARRIVAL: i16 = 113;

/// The centre of the cape he holds up in his throw pose (`intro-2`), in that
/// pose's pixels: where the thrown cape's frames start.
const CAPE_IN_THROW: (i32, i32) = (33, 24);

/// The pose he wins in: without the cape (his recipe's `win` wears it).
pub const WIN_POSE: &str = "warp";

/// His walk: each pose of the stride held [`FRAMES`] frames moving
/// [`SPEED`] pixels a frame.
pub mod walk {
    pub const FRAMES: u8 = 3;
    pub const SPEED: i32 = 2;
}

/// His slide (`0x18`): forward [`SPEED`] pixels a frame while it is out.
pub mod slide {
    pub const SPEED: i32 = 2;
}
