//! The fighter export (DF8, #450; spec #442): each fighter as the
//! translation builds him, in every era style he has, in a neutral form that
//! the rebuilt typed data of phase 3 is compared with.
//!
//! **Made by a test, never by the game.** `tests/fighter_export.rs` writes
//! `docs/reference/fighter-export/<fighter>.json` from this module
//! (`UPDATE_FIGHTER_EXPORT=1`) or checks the committed files still match.
//! Nothing in a fight calls it.
//!
//! **Two sources, compared** (the maintainer's ruling on DF8):
//!
//! - **Played**: the style's fight is started as the combo searcher starts
//!   one ([`combo_search::opening`]: a Training fight under Definitive
//!   Overhaul, the meters filled once, Ryu as a standing dummy). From two
//!   places (touching, and stepped back for a jump), every press the
//!   searcher knows is entered ([`combo_search::actions`], with jumps and
//!   jumping motions added), and each frame the attacker is drawn in a move
//!   is read off the machine: the move, its frame's boxes and flags as the
//!   fighter object holds them, its projectiles' boxes, whether its cancel
//!   window is open, and what the hit did to the dummy (damage, hitstun,
//!   stun). From the first frame a move's cancel window is open, a press for
//!   each other move found is tried, and the moves that come out are what it
//!   cancels into.
//! - **Table**: the move table the style's fight reads, walked as data
//!   ([`box_audit::walk_stream`]): the fighter's 1987 player table in the
//!   data bank (or his ROM table when he has none), each slot replaced by
//!   the style family's own header where the bank holds one
//!   ([`DataBank::era_move_header`]). Frames are taken along the primary
//!   playback path.
//!
//! The two are compared slot by slot ([`Disagreement`]): a move only one of
//! them shows, or one whose frames differ. The translation chooses many
//! moves in code (by revision, loadout, distance or state), so a
//! disagreement is a finding to read, not a fault.
//!
//! **Neutral.** Moves are named (the move registry's name where it has
//! one, otherwise the press that brought it out) and carry their slot
//! number and strength; frames carry boxes in pixels about the fighter's
//! grid centre. No bank, ROM, routine or tile address appears.
//!
//! **What it cannot show** is written beside the files
//! (`docs/reference/fighter-export/README.md`): behaviour that lives in
//! code rather than data, which side-by-side play has to cover.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::box_audit::{self, BoxSpec, FrameRecord, PathEnd};
use crate::combo_search::{self, Meter, Subject};
use crate::data_bank::{self, DataBank, DATA_BANK_BASE, DATA_BANK_END, PLAYER_MOVES};
use crate::era::{EraFamily, Loadout, Revision, StylePick};
use crate::fighter::P1_STRUCT;
use crate::roster::{RosterFighter, TournamentFighter};
use crate::route_book::{self, bodies, health, Action, Pad, Reach, Stance, DOWN, LEFT, RIGHT, UP};
use crate::run::PowerOnMachine;

/// Frames a press is followed for after its pads end.
const FOLLOW: usize = 240;
/// Frames a charge is held before its release.
const CHARGE_HOLD: usize = 60;
/// The first move ID that is an action, not stance, walk, crouch, guard or jump.
const FIRST_ACTION: u8 = 0x0c;
/// How long the attacker must stand free before a capture ends.
const SETTLED: usize = 6;
/// The tick the game shows a move's last frame past its time: the frame
/// on which it reads the stream's end and puts the fighter back in stance
/// still shows the last frame. Seen on every whiffed normal and special
/// that ends in a plain end (DF8's probe of Ryu in ST); the comparison
/// allows exactly this.
const END_TICK: u32 = 1;

/// A box as the frame gives it: centre `dx`, `-dy` from the grid centre,
/// half sizes `hw` and `hh`, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(from = "(i8, i8, u8, u8)", into = "(i8, i8, u8, u8)")]
pub struct Rect {
    pub dx: i8,
    pub dy: i8,
    pub hw: u8,
    pub hh: u8,
}

impl From<(i8, i8, u8, u8)> for Rect {
    fn from((dx, dy, hw, hh): (i8, i8, u8, u8)) -> Self {
        Rect { dx, dy, hw, hh }
    }
}

impl From<Rect> for (i8, i8, u8, u8) {
    fn from(r: Rect) -> Self {
        (r.dx, r.dy, r.hw, r.hh)
    }
}

impl From<BoxSpec> for Rect {
    fn from(b: BoxSpec) -> Self {
        Rect {
            dx: b.dx,
            dy: b.dy,
            hw: b.hw,
            hh: b.hh,
        }
    }
}

/// A projectile's hit box, its centre from the attacker's centre (facing
/// right), in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(from = "(i32, i32, i32, i32)", into = "(i32, i32, i32, i32)")]
pub struct ProjectileBox {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl From<(i32, i32, i32, i32)> for ProjectileBox {
    fn from((x, y, w, h): (i32, i32, i32, i32)) -> Self {
        ProjectileBox { x, y, w, h }
    }
}

impl From<ProjectileBox> for (i32, i32, i32, i32) {
    fn from(b: ProjectileBox) -> Self {
        (b.x, b.y, b.w, b.h)
    }
}

/// One frame's boxes and flags, as a frame record or the fighter object holds them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Frame {
    /// Game frames (60 a second) the frame is shown.
    pub ticks: u32,
    /// Pushbox halves: top, bottom, back, front.
    pub push: [u8; 4],
    /// The tight hurtbox (the one an attack must reach).
    #[serde(rename = "tight")]
    pub hurt_tight: Rect,
    /// The loose hurtbox.
    #[serde(rename = "loose")]
    pub hurt_loose: Rect,
    /// The attack box, when it is live.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub attack: Option<Rect>,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub invulnerable: bool,
    /// Played only: projectiles of the attacker out on this frame.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub projectiles: Vec<ProjectileBox>,
    /// Played only: the attacker's cancel window is open.
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub cancel: bool,
}

impl Frame {
    fn of(rec: &FrameRecord, ticks: u32) -> Frame {
        Frame {
            ticks,
            push: rec.push,
            hurt_tight: rec.tight.into(),
            hurt_loose: rec.loose.into(),
            attack: rec.attack_active().then(|| rec.attack.into()),
            invulnerable: rec.invulnerable(),
            projectiles: Vec::new(),
            cancel: false,
        }
    }

    /// The same boxes and flags, whatever the ticks.
    fn same_shape(&self, other: &Frame) -> bool {
        Frame {
            ticks: 0,
            ..self.clone()
        } == Frame {
            ticks: 0,
            ..other.clone()
        }
    }

    /// The boxes a frame record holds, for comparing a played frame with a table one.
    fn boxes(&self) -> Frame {
        Frame {
            ticks: self.ticks,
            projectiles: Vec::new(),
            cancel: false,
            ..self.clone()
        }
    }
}

/// When a move is live, in game frames from its first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timings {
    /// The frame its attack (or first projectile) is first live, from 1;
    /// none for a move that never attacks.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub startup: Option<u32>,
    /// Frames the attack box is live.
    pub active: u32,
    /// Frames from the last live one to the move's end.
    pub recovery: u32,
    pub total: u32,
}

impl Timings {
    fn of(frames: &[Frame]) -> Timings {
        let mut tick = 0;
        let (mut startup, mut last, mut active) = (None, 0, 0);
        for f in frames {
            for _ in 0..f.ticks {
                tick += 1;
                if f.attack.is_some() || !f.projectiles.is_empty() {
                    startup.get_or_insert(tick);
                    last = tick;
                }
                if f.attack.is_some() {
                    active += 1;
                }
            }
        }
        Timings {
            startup,
            active,
            recovery: if startup.is_some() { tick - last } else { 0 },
            total: tick,
        }
    }
}

/// What a played move did to the dummy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnHit {
    /// Health taken, in the style's units.
    pub damage: u16,
    /// The longest hitstun the dummy was put in, in frames.
    pub hitstun: u8,
    /// Stun built towards a dizzy (only SF KESSEN deals it).
    pub dizzy: u8,
    pub hits: u8,
    /// Frames the attacker was held in the contact freeze (left out of its frames).
    pub hitstop: u16,
}

/// What a played move did to the dummy guarding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnBlock {
    /// Health the guard still lost.
    pub chip: u16,
    /// The longest blockstun the dummy was put in, in frames.
    pub blockstun: u8,
    /// Frames the attacker was held in the contact freeze (left out of its frames).
    pub hitstop: u16,
}

/// A move as the game played it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayedMove {
    pub name: String,
    pub slot: u8,
    /// 1 light, 2 medium, 3 heavy, as the combo trials read it.
    pub strength: u8,
    /// The presses that brought it out, and from where (`close`, `far`).
    pub inputs: Vec<String>,
    pub frames: Vec<Frame>,
    pub timings: Timings,
    /// What its hit did, when it hit the dummy.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub on_hit: Option<OnHit>,
    /// What it did to the dummy guarding (standing, or crouching when a
    /// standing guard did not stop it), from close.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub on_block: Option<OnBlock>,
    /// The moves a press in its first open cancel window brings out.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub cancels_into: Vec<String>,
}

/// A move as the table holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableMove {
    pub name: String,
    pub slot: u8,
    /// Where the slot's header came from: `player table`, `ROM table`, or
    /// the era family's own (`SF2`, `SFZ`, ...).
    pub from: String,
    pub frames: Vec<Frame>,
    pub timings: Timings,
    /// How the stream's primary path ends (`end`, `loop`, `CPU follow-up`,
    /// `routine`); the frames after a routine are chosen in code.
    pub ends: String,
    /// The played move that shows these frames (its name and strength);
    /// they are not repeated here.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub same_as_played: Option<String>,
}

/// Where the two sources disagree for one slot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disagreement {
    pub slot: u8,
    pub name: String,
    /// `only played`, `only in table`, or `frames differ`.
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub detail: String,
}

/// One era style of one fighter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleExport {
    pub style: String,
    pub revision: String,
    pub loadout: String,
    pub played: Vec<PlayedMove>,
    pub table: Vec<TableMove>,
    pub disagreements: Vec<Disagreement>,
    /// Anything the export could not do for this style, and why.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub notes: Vec<String>,
}

/// One fighter in every style he has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FighterExport {
    pub fighter: String,
    pub styles: Vec<StyleExport>,
}

/// A fighter as the committed file holds him. Styles share most of their
/// moves, and moves most of their frames, so each distinct move and each
/// distinct run of frames is written once and named; a style lists the
/// moves it has by those names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FighterFile {
    pub fighter: String,
    /// What the export cannot show, and how to read it.
    pub about: String,
    pub styles: Vec<StyleFile>,
    /// Every distinct played move, by name.
    pub moves: BTreeMap<String, MoveFile>,
    /// Every distinct run of frames, by name.
    pub frames: BTreeMap<String, FramesFile>,
}

/// One style in the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleFile {
    pub style: String,
    pub revision: String,
    pub loadout: String,
    /// The moves played in this style, by their names in [`FighterFile::moves`].
    pub played: Vec<String>,
    pub table: Vec<TableFile>,
    pub disagreements: Vec<Disagreement>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub notes: Vec<String>,
}

/// A played move in the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveFile {
    pub name: String,
    pub slot: u8,
    pub strength: u8,
    pub inputs: Vec<String>,
    /// Its frames, by name in [`FighterFile::frames`].
    pub frames: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub on_hit: Option<OnHit>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub on_block: Option<OnBlock>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub cancels_into: Vec<String>,
}

/// A table move in the file: its frames by name, or, in `same_as_played`,
/// a play by its name in the file's moves: the style's first play of the
/// name and strength of the play that showed the frames, which need not be
/// that play itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableFile {
    pub name: String,
    pub slot: u8,
    pub from: String,
    pub ends: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub frames: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub same_as_played: Option<String>,
}

/// A run of frames in the file, with its timings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FramesFile {
    pub timings: Timings,
    pub frames: Vec<Frame>,
}

/// Names things by what they are, a number after the name only when two
/// different things would share it.
struct Namer<T: PartialEq> {
    taken: BTreeMap<String, Vec<T>>,
}

impl<T: PartialEq> Namer<T> {
    fn new() -> Self {
        Namer {
            taken: BTreeMap::new(),
        }
    }

    /// The name of `thing`, called `base`; a new name if it is new.
    fn name(&mut self, base: &str, thing: T) -> (String, bool) {
        let list = self.taken.entry(base.to_owned()).or_default();
        let (k, new) = match list.iter().position(|t| *t == thing) {
            Some(k) => (k, false),
            None => {
                list.push(thing);
                (list.len() - 1, true)
            }
        };
        (
            if k == 0 {
                base.to_owned()
            } else {
                format!("{base} ({})", k + 1)
            },
            new,
        )
    }
}

/// Where the file says what the export cannot show.
pub const ABOUT: &str = "Made by crates/sf-host/tests/fighter_export.rs, never by the game. \
    docs/reference/fighter-export/README.md says how it is made and what it cannot show.";

/// The export in its committed form: moves and frames written once each.
pub fn file(export: &FighterExport) -> FighterFile {
    let mut frames_named: Namer<Vec<Frame>> = Namer::new();
    let mut moves_named: Namer<MoveFile> = Namer::new();
    let mut moves = BTreeMap::new();
    let mut frames = BTreeMap::new();
    let mut frames_id = |base: &str, run: &[Frame], frames: &mut BTreeMap<String, FramesFile>| {
        let (id, new) = frames_named.name(base, run.to_vec());
        if new {
            frames.insert(
                id.clone(),
                FramesFile {
                    timings: Timings::of(run),
                    frames: run.to_vec(),
                },
            );
        }
        id
    };
    let mut styles = Vec::new();
    for style in &export.styles {
        let mut played = Vec::new();
        let mut ids: Vec<(String, String)> = Vec::new();
        for mv in &style.played {
            let base = format!("{} s{}", mv.name, mv.strength);
            let run = frames_id(&base, &mv.frames, &mut frames);
            let entry = MoveFile {
                name: mv.name.clone(),
                slot: mv.slot,
                strength: mv.strength,
                inputs: mv.inputs.clone(),
                frames: run,
                on_hit: mv.on_hit,
                on_block: mv.on_block,
                cancels_into: mv.cancels_into.clone(),
            };
            let (id, new) = moves_named.name(&base, entry.clone());
            if new {
                moves.insert(id.clone(), entry);
            }
            ids.push((base, id.clone()));
            played.push(id);
        }
        let table = style
            .table
            .iter()
            .map(|t| TableFile {
                name: t.name.clone(),
                slot: t.slot,
                from: t.from.clone(),
                ends: t.ends.clone(),
                frames: (!t.frames.is_empty())
                    .then(|| frames_id(&format!("{} (table)", t.name), &t.frames, &mut frames)),
                same_as_played: t.same_as_played.as_ref().map(|base| {
                    ids.iter()
                        .find(|(b, _)| b == base)
                        .map_or_else(|| base.clone(), |(_, id)| id.clone())
                }),
            })
            .collect();
        styles.push(StyleFile {
            style: style.style.clone(),
            revision: style.revision.clone(),
            loadout: style.loadout.clone(),
            played,
            table,
            disagreements: style.disagreements.clone(),
            notes: style.notes.clone(),
        });
    }
    FighterFile {
        fighter: export.fighter.clone(),
        about: ABOUT.to_owned(),
        styles,
        moves,
        frames,
    }
}

/// The program ROM with the data bank laid over it, as the bus reads both:
/// the box audit's walker reads streams by address from it.
pub fn program_image(rom: &[u8], bank: &DataBank) -> Vec<u8> {
    let mut program = rom.to_vec();
    program.resize((DATA_BANK_END + 1) as usize, 0xff);
    for at in DATA_BANK_BASE..=DATA_BANK_END {
        program[at as usize] = bank.rb(at);
    }
    program
}

/// Every style `fighter` can be picked in (the what-if styles too), in the
/// combo searcher's order.
pub fn styles(fighter: TournamentFighter) -> Vec<(Revision, Loadout)> {
    combo_search::styles()
        .into_iter()
        .filter(|(f, _)| *f == RosterFighter::Tournament(fighter))
        .map(|(_, style)| style)
        .collect()
}

/// A style as the export names it: `SF2 ST / Standard`.
pub fn style_name((revision, loadout): (Revision, Loadout)) -> String {
    format!("{revision:?} / {loadout:?}")
}

/// Export `fighter` in every style, each on a thread of its own.
pub fn export_fighter(
    rom: &[u8],
    bank: Arc<DataBank>,
    fighter: TournamentFighter,
    threads: usize,
) -> FighterExport {
    let program = program_image(rom, &bank);
    let styles = styles(fighter);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<StyleExport>>> =
        styles.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, styles.len().max(1)) {
            // A whole fight is deep in the translated program's calls.
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, || loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&style) = styles.get(i) else { break };
                    *out[i].lock().unwrap() =
                        Some(export_style(rom, &program, bank.clone(), fighter, style));
                })
                .expect("an export thread starts");
        }
    });
    FighterExport {
        fighter: fighter.name().to_owned(),
        styles: out
            .into_iter()
            .map(|s| s.into_inner().unwrap().expect("every style is exported"))
            .collect(),
    }
}

/// One style: both sources and where they disagree.
pub fn export_style(
    rom: &[u8],
    program: &[u8],
    bank: Arc<DataBank>,
    fighter: TournamentFighter,
    style: (Revision, Loadout),
) -> StyleExport {
    let mut notes = Vec::new();
    let subject = Subject {
        program_rom: rom,
        data: bank.clone(),
        fighter: fighter.into(),
        style,
        defender: Subject::DEFENDER,
        plant: None,
    };
    let (played, names) = match play(&subject) {
        Ok(played) => played,
        Err(why) => {
            notes.push(format!("not played: {why}"));
            (Vec::new(), BTreeMap::new())
        }
    };
    let table = walk_table(program, &bank, fighter, style, &names);
    let mut table = table;
    let disagreements = compare(&played, &mut table);
    StyleExport {
        style: style_name(style),
        revision: format!("{:?}", style.0),
        loadout: format!("{:?}", style.1),
        played,
        table,
        disagreements,
        notes,
    }
}

// ---------------------------------------------------------------- played

/// One frame read off the machine.
#[derive(Clone, Debug)]
struct Sample {
    slot: u8,
    strength: u8,
    frame: Frame,
    health: u16,
    hitstun: u8,
    blockstun: u8,
    stun: u8,
    hits: u8,
    free: bool,
    /// The attacker is held in the contact freeze (hitstop).
    frozen: bool,
    /// His attack connected on this frame.
    connected: bool,
}

fn sample(m: &PowerOnMachine) -> Sample {
    let t = m.diagnostic_telemetry();
    let e = usize::from(t.p1.entity_offset);
    let objects = &m.state.objectram;
    let record = FrameRecord::from_header(&objects[e..e + 0x30], 0);
    let mut frame = record.as_ref().map_or_else(
        || Frame {
            ticks: 1,
            push: [0; 4],
            hurt_tight: Rect {
                dx: 0,
                dy: 0,
                hw: 0,
                hh: 0,
            },
            hurt_loose: Rect {
                dx: 0,
                dy: 0,
                hw: 0,
                hh: 0,
            },
            attack: None,
            invulnerable: false,
            projectiles: Vec::new(),
            cancel: false,
        },
        |rec| {
            let mut f = Frame::of(rec, 1);
            // The hit that lands clears the live bit on its own frame.
            if t.p1.attack_connected_this_frame && f.attack.is_none() {
                f.attack = Some(rec.attack.into());
            }
            f
        },
    );
    let facing = if t.p1.facing_left { -1 } else { 1 };
    frame.projectiles = t
        .projectiles
        .iter()
        .filter(|p| p.owner_struct == P1_STRUCT)
        .map(|p| {
            let b = &p.hitbox;
            ProjectileBox {
                x: ((b.left + b.right) / 2 - t.p1.center_x) * facing,
                y: (b.top + b.bottom) / 2 - t.p1.center_y,
                w: b.right - b.left,
                h: b.bottom - b.top,
            }
        })
        .collect();
    frame.projectiles.sort();
    let state = m.toggle_state();
    frame.cancel = state.cancel.window[0] != 0;
    Sample {
        slot: t.p1.move_id,
        strength: crate::combo::level(objects[e + 0x34]),
        frame,
        health: health(m),
        hitstun: state.combo.hitstun[1],
        blockstun: state.combo.blockstun[1],
        stun: m.era_fighters()[1].stun(),
        hits: state.combo.hits[1],
        free: bodies(m)[0].free(),
        frozen: state.combo.contact_freeze[0] != 0,
        connected: t.p1.attack_connected_this_frame,
    }
}

/// The pads of `action`, a charge's hold first.
fn script(action: &Action) -> Vec<Pad> {
    let lead = std::iter::repeat_n(
        (action.hold, 0),
        if action.hold != 0 { CHARGE_HOLD } else { 0 },
    );
    lead.chain(action.pads.iter().copied()).collect()
}

/// One move of a capture: its frames run-length by boxes, and what it did.
#[derive(Clone)]
struct Segment {
    slot: u8,
    strength: u8,
    frames: Vec<Frame>,
    on_hit: Option<OnHit>,
    on_block: Option<OnBlock>,
    /// Frames held in the contact freeze.
    freeze: u16,
    /// The frame of the capture it started on.
    start: usize,
    /// The machine on the first frame its cancel window was open, and the
    /// frames the window had left.
    window: Option<(PowerOnMachine, usize)>,
}

/// Enter `action` from `base` and follow the attacker until he stands free
/// again: each move he is drawn in.
fn capture(base: &PowerOnMachine, action: &Action, foe: Pad, keep_window: bool) -> Vec<Segment> {
    let mut m = base.clone();
    let pads = script(action);
    let start = sample(&m);
    let (mut health, mut stun, mut hits) = (start.health, start.stun, start.hits);
    let mut out: Vec<Segment> = Vec::new();
    let mut settled = 0;
    for i in 0..pads.len() + FOLLOW {
        let pad = pads.get(i).copied().unwrap_or((0, 0));
        route_book::tick(&mut m, pad, foe);
        let s = sample(&m);
        if s.slot >= FIRST_ACTION {
            let new = out.last().is_none_or(|seg| seg.slot != s.slot);
            if new {
                out.push(Segment {
                    slot: s.slot,
                    strength: s.strength,
                    frames: Vec::new(),
                    on_hit: None,
                    on_block: None,
                    freeze: 0,
                    start: i,
                    window: None,
                });
            }
            let seg = out.last_mut().unwrap();
            if s.frozen && !(s.connected && seg.frames.last().is_none_or(|f| f.attack.is_none())) {
                seg.freeze += 1;
            } else {
                match seg.frames.last_mut() {
                    Some(last) if last.same_shape(&s.frame) => last.ticks += 1,
                    _ => seg.frames.push(s.frame.clone()),
                }
            }
            if keep_window && s.frame.cancel && seg.window.is_none() {
                seg.window = Some((m.clone(), usize::from(m.toggle_state().cancel.window[0])));
            }
            let dealt = health.saturating_sub(s.health);
            if s.blockstun > 0 {
                let block = seg.on_block.get_or_insert_with(OnBlock::default);
                block.chip += dealt;
                block.blockstun = block.blockstun.max(s.blockstun);
            } else if dealt > 0 || s.hits != hits || s.hitstun > 0 || s.stun > stun {
                let hit = seg.on_hit.get_or_insert_with(OnHit::default);
                hit.damage += dealt;
                hit.hitstun = hit.hitstun.max(s.hitstun);
                hit.dizzy = hit.dizzy.saturating_add(s.stun.saturating_sub(stun));
                if s.hits != hits && s.hits != 0 {
                    hit.hits = hit.hits.saturating_add(1);
                }
            }
        }
        health = s.health;
        stun = s.stun;
        hits = s.hits;
        if i >= pads.len() {
            settled = if s.free && s.slot < FIRST_ACTION {
                settled + 1
            } else {
                0
            };
            if settled >= SETTLED {
                break;
            }
        }
    }
    for seg in &mut out {
        if let Some(hit) = &mut seg.on_hit {
            hit.hitstop = seg.freeze;
        } else if let Some(block) = &mut seg.on_block {
            block.hitstop = seg.freeze;
        }
    }
    out
}

/// The presses the export enters: the combo searcher's ground presses,
/// each jump with each button, and each motion entered in a forward jump.
fn presses() -> Vec<Action> {
    let mut out = combo_search::actions();
    const BUTTONS: [&str; 6] = ["LP", "MP", "HP", "LK", "MK", "HK"];
    for (name, stick) in [("j.", UP), ("fj.", UP | RIGHT), ("bj.", UP | LEFT)] {
        for (i, button) in BUTTONS.iter().enumerate() {
            let mut pads = vec![(stick, 0); 3];
            pads.extend(std::iter::repeat_n((0, 0), 10));
            pads.extend([(0, 1 << i), (0, 1 << i), (0, 0)]);
            out.push(Action {
                name: format!("{name}{button}"),
                pads,
                hold: 0,
            });
        }
    }
    let motions: Vec<Action> = route_book::ground_actions()
        .into_iter()
        .filter(|a| {
            a.hold == 0
                && a.name.contains('+')
                && a.name.chars().next().is_some_and(|c| c.is_ascii_digit())
        })
        .collect();
    for motion in motions {
        let mut pads = vec![(UP | RIGHT, 0); 3];
        pads.extend(std::iter::repeat_n((0, 0), 6));
        pads.extend(motion.pads);
        out.push(Action {
            name: format!("fj.{}", motion.name),
            pads,
            hold: 0,
        });
    }
    out
}

/// The moves the style's fight lists, by the slot each produces.
fn registry_names(m: &PowerOnMachine, fighter: TournamentFighter) -> BTreeMap<u8, String> {
    let era = &m.era_fighters()[0];
    let banked = m
        .data_bank()
        .is_some_and(|bank| bank.table(fighter).is_some());
    let preset = m.match_config().preset;
    let mut names = BTreeMap::new();
    for entry in crate::moves::live_move_list(fighter, preset, banked, era) {
        names
            .entry(entry.produces)
            .or_insert_with(|| entry.name.to_owned());
    }
    names
}

/// Where a capture's move is played to again: the place, the press, and
/// which move of the capture it is.
type Origin = (usize, usize, usize);

/// How plain a press is, plainest first: no charge, no one-frame motion,
/// fewest keys.
fn plainness(press: &str) -> (bool, bool, usize, String) {
    (
        press.contains('['),
        press.contains(" 1f"),
        press.len(),
        press.to_owned(),
    )
}

/// The played moves of a style, and the names it gives each slot.
fn play(subject: &Subject) -> Result<(Vec<PlayedMove>, BTreeMap<u8, String>), String> {
    let RosterFighter::Tournament(fighter) = subject.fighter else {
        return Err("not a tournament fighter".into());
    };
    let close = combo_search::opening(subject, Stance::Standing, Meter::Full)?;
    let far = route_book::from_opening(&close, Reach::JumpIn, Stance::Standing)?;
    let registry = registry_names(&close, fighter);
    let presses = presses();
    // Keyed by slot, strength and frames: two presses that give the same
    // move are one move with two inputs.
    // Each move keeps where its cancel window was first seen open (the
    // place, the press and which move of the capture), to be played to again.
    let mut moves: Vec<(PlayedMove, Option<Origin>)> = Vec::new();
    let mut representative: BTreeMap<u8, Action> = BTreeMap::new();
    let bases = [("close", &close), ("far", &far)];
    for (b, &(place, base)) in bases.iter().enumerate() {
        for (a, action) in presses.iter().enumerate() {
            let ground = !action.name.contains("j.");
            if place == "close" && !ground {
                continue;
            }
            for (k, seg) in capture(base, action, (Stance::Standing.stick(), 0), false)
                .into_iter()
                .enumerate()
            {
                let origin = seg.frames.iter().any(|f| f.cancel).then_some((b, a, k));
                let plain_jump = action.name.contains("j.") && !action.name.contains('+')
                    || action.name.starts_with("[2]8+");
                let name = registry
                    .get(&seg.slot)
                    .filter(|_| !plain_jump)
                    .cloned()
                    .unwrap_or_else(|| {
                        if k == 0 {
                            action.name.clone()
                        } else {
                            format!("{} (follow-up {k})", action.name)
                        }
                    });
                let input = format!("{} ({place})", action.name);
                if k == 0 {
                    representative
                        .entry(seg.slot)
                        .or_insert_with(|| action.clone());
                }
                let found = moves.iter_mut().find(|(mv, _)| {
                    mv.slot == seg.slot && mv.strength == seg.strength && mv.frames == seg.frames
                });
                match found {
                    Some((mv, window)) => {
                        if !mv.inputs.contains(&input) {
                            mv.inputs.push(input);
                        }
                        if mv.on_hit.is_none() {
                            mv.on_hit = seg.on_hit;
                        }
                        if window.is_none() {
                            *window = origin;
                        }
                    }
                    None => {
                        let timings = Timings::of(&seg.frames);
                        moves.push((
                            PlayedMove {
                                name,
                                slot: seg.slot,
                                strength: seg.strength,
                                inputs: vec![input],
                                frames: seg.frames,
                                timings,
                                on_hit: seg.on_hit,
                                on_block: None,
                                cancels_into: Vec::new(),
                            },
                            origin,
                        ));
                    }
                }
            }
        }
    }
    // Guarded: each close ground press again, the dummy holding back
    // (standing, then crouching when that did not stop it). What it did is
    // the close move's on_block.
    for action in presses.iter().filter(|a| !a.name.contains("j.")) {
        let input = format!("{} (close)", action.name);
        for guard in [RIGHT, RIGHT | DOWN] {
            let Some(seg) = capture(&close, action, (guard, 0), false)
                .into_iter()
                .next()
            else {
                break;
            };
            let Some(block) = seg.on_block else { continue };
            if let Some((mv, _)) = moves.iter_mut().find(|(mv, _)| {
                mv.slot == seg.slot && mv.strength == seg.strength && mv.inputs.contains(&input)
            }) {
                mv.on_block.get_or_insert(block);
            }
            break;
        }
    }
    // A move the registry does not name is named by its plainest input, and
    // keeps only the plainest input from each place (a failed motion that
    // falls back on the normal is the normal's input too).
    for (mv, _) in &mut moves {
        let press = |i: &String| i.split(" (").next().unwrap_or(i).to_owned();
        if !registry.get(&mv.slot).is_some_and(|n| *n == mv.name) {
            if let Some(best) = mv.inputs.iter().map(press).min_by_key(|i| plainness(i)) {
                mv.name = best;
            }
        }
        let mut kept: Vec<String> = Vec::new();
        for place in ["(close)", "(far)"] {
            if let Some(best) = mv
                .inputs
                .iter()
                .filter(|i| i.ends_with(place))
                .min_by_key(|i| plainness(&press(i)))
            {
                kept.push(best.clone());
            }
        }
        mv.inputs = kept;
    }
    // Cancels: from each move's first open window, a press for each other
    // move found.
    let names: BTreeMap<u8, String> = moves
        .iter()
        .map(|(mv, _)| (mv.slot, mv.name.clone()))
        .collect();
    for (mv, origin) in &mut moves {
        let Some((b, a, k)) = *origin else { continue };
        let Some((window, open)) =
            capture(bases[b].1, &presses[a], (Stance::Standing.stick(), 0), true)
                .into_iter()
                .nth(k)
                .and_then(|seg| seg.window)
        else {
            continue;
        };
        let mut into: Vec<String> = Vec::new();
        for (&slot, action) in &representative {
            if slot == mv.slot {
                continue;
            }
            // A cancel starts while the window is open, not after the move.
            let first = capture(&window, action, (Stance::Standing.stick(), 0), false)
                .into_iter()
                .find(|seg| seg.slot != mv.slot)
                .filter(|seg| seg.start < open);
            if let Some(seg) = first.filter(|seg| seg.slot == slot) {
                let name = names
                    .get(&seg.slot)
                    .cloned()
                    .unwrap_or_else(|| action.name.clone());
                if !into.contains(&name) {
                    into.push(name);
                }
            }
        }
        into.sort();
        mv.cancels_into = into;
    }
    let mut played: Vec<PlayedMove> = moves.into_iter().map(|(mv, _)| mv).collect();
    played.sort_by(|a, b| (a.slot, a.strength, &a.inputs).cmp(&(b.slot, b.strength, &b.inputs)));
    let mut all_names = registry;
    for mv in &played {
        all_names.entry(mv.slot).or_insert_with(|| mv.name.clone());
    }
    Ok((played, all_names))
}

// ----------------------------------------------------------------- table

fn read_long(program: &[u8], at: u32) -> u32 {
    let at = at as usize;
    program
        .get(at..at + 4)
        .map_or(0, |b| u32::from_be_bytes(b.try_into().unwrap()))
}

fn family_label(family: EraFamily) -> &'static str {
    match family {
        EraFamily::Sf2 => "SF2",
        EraFamily::SfZ => "SFZ",
        EraFamily::Sf3 => "SF3",
        EraFamily::Sf4 => "SF4",
        EraFamily::Sf5 => "SF5",
        EraFamily::Sf6 => "SF6",
        _ => "player table",
    }
}

fn end_label(end: PathEnd) -> &'static str {
    match end {
        PathEnd::End => "end",
        PathEnd::FollowUp => "CPU follow-up",
        PathEnd::Dispatch => "routine",
        PathEnd::Loop => "loop",
        PathEnd::Cap => "step cap",
        PathEnd::Broken => "broken frame",
    }
}

/// A header and its stream, along the primary path, merged where a frame
/// shows the same boxes as the one before.
fn table_frames(program: &[u8], header: u32, stream: u32) -> Option<(Vec<Frame>, PathEnd)> {
    let first = FrameRecord::from_header(program, header)?;
    let (records, end) = if stream == 0 {
        (vec![(first.clone(), first.ticks())], PathEnd::End)
    } else {
        let walk = box_audit::walk_stream(program, Some(first), stream);
        (
            walk.path
                .iter()
                .map(|&i| (walk.frames[i].clone(), walk.frames[i].ticks()))
                .collect(),
            walk.end,
        )
    };
    let mut frames: Vec<Frame> = Vec::new();
    for (rec, ticks) in records {
        let f = Frame::of(&rec, ticks);
        match frames.last_mut() {
            Some(last) if last.same_shape(&f) => last.ticks += ticks,
            _ => frames.push(f),
        }
    }
    Some((frames, end))
}

/// The style's move table walked as data.
fn walk_table(
    program: &[u8],
    bank: &DataBank,
    fighter: TournamentFighter,
    style: (Revision, Loadout),
    names: &BTreeMap<u8, String>,
) -> Vec<TableMove> {
    let family = StylePick::for_revision(style.0, style.1).family;
    let mut out = Vec::new();
    let named = |slot: u8| {
        names
            .get(&slot)
            .cloned()
            .unwrap_or_else(|| format!("slot {slot}"))
    };
    if let Some(table) = bank.table(fighter) {
        for slot in 0..PLAYER_MOVES {
            let era = bank
                .era_move_header(fighter, family, slot)
                .filter(|_| !DataBank::era_slot_holds_frame(fighter, family, slot));
            let (header, from) = match era {
                Some(h) => (h, family_label(family)),
                None => match data_bank::move_header(|a| read_long(program, a), table, slot) {
                    Some(h) => (h, "player table"),
                    None => continue,
                },
            };
            let stream = read_long(program, header + 0x2c);
            if let Some((frames, end)) = table_frames(program, header, stream) {
                let timings = Timings::of(&frames);
                out.push(TableMove {
                    name: named(slot),
                    slot,
                    from: from.to_owned(),
                    frames,
                    timings,
                    ends: end_label(end).to_owned(),
                    same_as_played: None,
                });
            }
        }
    } else {
        // Ryu's and Ken's ROM tables, each slot replaced by the family's own
        // header where the bank holds one (their era moves live in the bank).
        let mut slots: BTreeMap<u8, (u32, u32, &str)> = BTreeMap::new();
        for entry in box_audit::fighter_moves(program, fighter) {
            if let (Some(slot), Some(header)) = (entry.slot, entry.header) {
                slots.insert(slot, (header, entry.stream, "ROM table"));
            }
        }
        for slot in 0..PLAYER_MOVES {
            let era = bank
                .era_move_header(fighter, family, slot)
                .filter(|_| !DataBank::era_slot_holds_frame(fighter, family, slot));
            if let Some(header) = era {
                slots.insert(
                    slot,
                    (
                        header,
                        read_long(program, header + 0x2c),
                        family_label(family),
                    ),
                );
            }
        }
        for (slot, (header, stream, from)) in slots {
            if let Some((frames, end)) = table_frames(program, header, stream) {
                let timings = Timings::of(&frames);
                out.push(TableMove {
                    name: named(slot),
                    slot,
                    from: from.to_owned(),
                    frames,
                    timings,
                    ends: end_label(end).to_owned(),
                    same_as_played: None,
                });
            }
        }
    }
    out
}

// --------------------------------------------------------------- compare

/// Where the played moves and the table disagree, slot by slot: a slot only
/// one shows, or a table move none of whose played versions shows its
/// frames. A table move a played one shows is marked so, and its frames are
/// left to the played move's.
fn compare(played: &[PlayedMove], table: &mut [TableMove]) -> Vec<Disagreement> {
    let mut out = Vec::new();
    let mut slots: Vec<u8> = played
        .iter()
        .map(|m| m.slot)
        .chain(table.iter().map(|m| m.slot))
        .filter(|&s| s >= FIRST_ACTION)
        .collect();
    slots.sort_unstable();
    slots.dedup();
    let ticks = |frames: &[Frame]| {
        frames
            .iter()
            .map(|f| f.ticks.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    for slot in slots {
        let plays: Vec<&PlayedMove> = played.iter().filter(|m| m.slot == slot).collect();
        let tab = table.iter_mut().find(|m| m.slot == slot);
        match (plays.first(), tab) {
            (Some(p), None) => out.push(Disagreement {
                slot,
                name: p.name.clone(),
                kind: "only played".into(),
                detail: String::new(),
            }),
            (None, Some(t)) => out.push(Disagreement {
                slot,
                name: t.name.clone(),
                kind: "only in table".into(),
                detail: format!("table path ends: {}", t.ends),
            }),
            (Some(_), Some(t)) => {
                let want: Vec<Frame> = t.frames.iter().map(Frame::boxes).collect();
                let open = t.ends != "end";
                let matching = plays
                    .iter()
                    .find(|p| agrees(&merge(p.frames.iter().map(Frame::boxes)), &want, open));
                if let Some(p) = matching {
                    t.same_as_played = Some(format!("{} s{}", p.name, p.strength));
                    t.frames.clear();
                } else {
                    // A whiff shows the frames a hit cuts short.
                    let p = plays
                        .iter()
                        .find(|p| p.on_hit.is_none())
                        .unwrap_or(&plays[0]);
                    let got = merge(p.frames.iter().map(Frame::boxes));
                    let at = got
                        .iter()
                        .zip(&want)
                        .position(|(a, b)| !a.same_shape(b))
                        .unwrap_or(got.len().min(want.len()));
                    out.push(Disagreement {
                        slot,
                        name: t.name.clone(),
                        kind: "frames differ".into(),
                        detail: format!(
                            "first different boxes at frame {} (path ends: {}); played ticks [{}], table ticks [{}]{}",
                            at + 1,
                            t.ends,
                            ticks(&got),
                            ticks(&want),
                            if p.on_hit.is_some() { "; only played hitting, and a hit spends the attack, so the played frames split at the contact" } else { "" }
                        ),
                    });
                }
            }
            (None, None) => {}
        }
    }
    out
}

/// A played move shows a table move: the same boxes frame by frame for the
/// same ticks, except that the game shows a stream's last frame one tick
/// longer than its time ([`END_TICK`]). A table path that ends in a loop or
/// a routine shows only its start, so the played move need only begin with
/// it, its last frame held at least as long.
fn agrees(got: &[Frame], want: &[Frame], open: bool) -> bool {
    if want.is_empty() || got.len() < want.len() || (!open && got.len() != want.len()) {
        return false;
    }
    let last = want.len() - 1;
    got.iter().zip(want).enumerate().all(|(i, (g, w))| {
        g.same_shape(w)
            && match (i == last, open) {
                (true, true) => g.ticks >= w.ticks,
                (true, false) => g.ticks == w.ticks + END_TICK,
                _ => g.ticks == w.ticks,
            }
    })
}

fn merge(frames: impl Iterator<Item = Frame>) -> Vec<Frame> {
    let mut out: Vec<Frame> = Vec::new();
    for f in frames {
        match out.last_mut() {
            Some(last) if last.same_shape(&f) => last.ticks += f.ticks,
            _ => out.push(f),
        }
    }
    out
}

/// The export as the committed files hold it: JSON, indented, with any value
/// whose one-line form fits in 140 columns kept on one line (a frame, a box,
/// a list of inputs), so a change reads as a changed line.
pub fn to_json(export: &FighterExport) -> String {
    let value = serde_json::to_value(file(export)).expect("the export serializes");
    let mut out = String::new();
    write_value(&mut out, &value, 0);
    out.push('\n');
    out
}

fn write_value(out: &mut String, value: &serde_json::Value, indent: usize) {
    use serde_json::Value;
    let flat = value.to_string();
    if flat.len() + 2 * indent <= 140 {
        out.push_str(&flat);
        return;
    }
    let pad = "  ".repeat(indent + 1);
    match value {
        Value::Array(items) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                out.push_str(&pad);
                write_value(out, item, indent + 1);
                out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
            }
            out.push_str(&"  ".repeat(indent));
            out.push(']');
        }
        Value::Object(map) => {
            out.push_str("{\n");
            for (i, (key, item)) in map.iter().enumerate() {
                out.push_str(&pad);
                out.push_str(&Value::String(key.clone()).to_string());
                out.push_str(": ");
                write_value(out, item, indent + 1);
                out.push_str(if i + 1 < map.len() { ",\n" } else { "\n" });
            }
            out.push_str(&"  ".repeat(indent));
            out.push('}');
        }
        _ => out.push_str(&flat),
    }
}
