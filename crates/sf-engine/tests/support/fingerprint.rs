//! The fingerprint harness (PS3, `#389`; spec `#386`, ADR-0035): what a
//! Fair CPU's play looks like over many spars, counted from the frames.
//!
//! Each spar is a match on [`sf_engine::measure::sparring_machine`], a
//! Local fight: Player 2 is the Fair CPU being measured, playing its
//! fighter and era style at the given level in the play style given (its
//! side's CPU STYLE row), the stronger play unless the spars say not, and Player 1's pad is the scripted sparring partner
//! below, the same partner the SC tests use. A spar ends with its match or
//! after `frames`; the next starts from a new seed. Everything is counted
//! from the frames as the CPU itself is shown them ([`perceive`]), on
//! frames of a live round only.
//!
//! The counts, for the CPU:
//! - **distance:** the sum of the gap between the two fighters' centres,
//!   so `distance / live_frames` is the average;
//! - **jumps:** jumps begun (the pre-jump crouch first drawn);
//! - **throws:** throws begun (the 1987 throw move first drawn; an era
//!   style's command throw drawn as a special is not counted here);
//! - **command_throws:** its era style's command throws that caught him
//!   (its side's command-throw damage first pending), PS5's (`#391`);
//! - **projectiles:** its own projectiles that appeared on screen;
//! - **pokes:** ground normals begun (an attack in a normal move, not in
//!   the air), each new normal counted;
//! - **guard_frames:** frames drawn in the standing or crouching guard;
//! - **blocked:** its normals (moves `0x0d..=0x18`) the opponent was drawn
//!   guarding during, once a normal (since PS5, `#391`: a guarded special
//!   is no longer counted, as what follows one is seldom a choice);
//! - **pressed_on:** of those, the ones after which it began another
//!   attack, a throw or a command throw within [`PRESS_WINDOW`] frames of
//!   the blocked normal ending, which is its pressure after a blocked
//!   attack;
//! - **advancing / backing:** frames its fighter, free and on the ground,
//!   moved toward the opponent or away from him;
//! - **postured:** frames a round posture held for it (PS2, `#388`);
//! - **resting:** frames its fighter, free and on the ground, had begun
//!   no attack, throw or jump and not walked toward the opponent for more
//!   than [`REST_AFTER`] frames (a rest, standing or walking back), PS5's
//!   (`#391`);
//! - **old_blocked / old_pressed_on:** blocked and pressed_on as counted
//!   before PS5: any attack guarded, a new attack after it (for the
//!   record of the change);
//! - **own_plans:** each of the play styles' own game plans it took up
//!   ([`sf_engine::fair_cpu::FairCpu::own_plan`]), by index;
//! - **long_pokes:** of its pokes, those begun with the fighters' centres
//!   at least [`LONG_POKE`] apart, PS6's (`#392`);
//! - **anti_airs / anti_airs_landed:** the opponent's jumps it answered,
//!   once a jump: an attack begun fresh (not a chain or cancel of one
//!   already going) on the ground, within [`ANSWER_REACH`] of him, while
//!   he was off the ground (not in his pre-jump crouch), and not a
//!   projectile; and of those, the ones that struck him while he was off
//!   the ground, PS6's (`#392`, as the PS6 review corrected them);
//! - **foe_jumps:** jumps the opponent began, counted as its own are,
//!   PS6's;
//! - **punish_tries / punishes:** attacks begun the same way within
//!   [`ANSWER_REACH`] while the opponent, on the ground, was recovering
//!   from an attack whose attack box had come and gone (a whiff, or one it
//!   guarded), and of those, the ones that struck him, PS6's;
//! - **whiff_punish_tries / whiff_punishes:** of those punishes, the ones
//!   into the recovery of an attack that whiffed: whose attack box, while
//!   it was out, never reached the near edge of the CPU's hurtbox, and
//!   during which the CPU was never drawn in a hit reaction (a guard pose
//!   alone is no meeting: it is drawn as soon as an attack is near); and
//!   of those, the ones that struck him, PS7's (`#393`).
//!
//! An answer is credited with a hit only when he goes into a hit reaction
//! after the frame it began, while it is still going and none of its
//! projectiles is on screen (or was the frame before), so a projectile
//! thrown earlier is not taken for it. (Its own attack box flag is not
//! read: for most era fighters it does not show.)
//!
//! A staged spar ([`fingerprint_staged`]) sets its first round's clock,
//! life bars and round lamps once the round's fight loop runs, holds them
//! there if the stage is held, and counts that round only.
//!
//! These are approximations read once a frame, like the measuring run's.

#![allow(dead_code)]

use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::combo::throw::THROW_MOVE;
use sf_engine::data_bank::DataBank;
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, GuessPoint, MixKind, Percept, PlayStyle, STYLE_PLAN_SLOTS};
use sf_engine::measure::{sparring_machine, MeasureSpec};
use sf_engine::roster::TournamentFighter;
use sf_engine::run::PowerOnMachine;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::callouts::Side;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 11] = [
    include_str!("../../../../art/recipes/ryu.json"),
    include_str!("../../../../art/recipes/retsu.json"),
    include_str!("../../../../art/recipes/geki.json"),
    include_str!("../../../../art/recipes/joe.json"),
    include_str!("../../../../art/recipes/mike.json"),
    include_str!("../../../../art/recipes/lee.json"),
    include_str!("../../../../art/recipes/gen.json"),
    include_str!("../../../../art/recipes/birdie.json"),
    include_str!("../../../../art/recipes/eagle.json"),
    include_str!("../../../../art/recipes/adon.json"),
    include_str!("../../../../art/recipes/sagat.json"),
];
const REVIEWS: [&str; 11] = [
    include_str!("../../../../art/review/ryu.json"),
    include_str!("../../../../art/review/retsu.json"),
    include_str!("../../../../art/review/geki.json"),
    include_str!("../../../../art/review/joe.json"),
    include_str!("../../../../art/review/mike.json"),
    include_str!("../../../../art/review/lee.json"),
    include_str!("../../../../art/review/gen.json"),
    include_str!("../../../../art/review/birdie.json"),
    include_str!("../../../../art/review/eagle.json"),
    include_str!("../../../../art/review/adon.json"),
    include_str!("../../../../art/review/sagat.json"),
];

/// Frames free with nothing begun and no step toward him after which it
/// is resting: half a second.
pub const REST_AFTER: u32 = 30;

/// Frames after a blocked attack ends within which a new attack counts as
/// pressing on.
pub const PRESS_WINDOW: u32 = 40;

/// The centre-to-centre distance from which a poke is a long one (PS6,
/// `#392`): past every fighter's crouching short and jab, so only the
/// normals that reach far start from there.
pub const LONG_POKE: u16 = 70;

/// The moves of a jump, its pre-jump crouch included ([`Body::jumping`]'s).
pub const JUMP_MOVES: std::ops::RangeInclusive<u8> = 9..=0xb;

/// How near him, from its centre to the near edge of his hurtbox (as the
/// CPU's own gap is reckoned), an attack begun counts as an answer (PS6
/// review): a little past the farthest normal the CPUs learn to reach
/// (Birdie's SF6 standing medium punch, 88).
pub const ANSWER_REACH: i16 = 92;

const R: u8 = 1;
const L: u8 = 2;
const D: u8 = 4;
const U: u8 = 8;
const HP: u8 = 4;
const HK: u8 = 32;

/// The spars to play: the CPU's fighter, era style (revision and loadout)
/// and play style (`None`: no style, the numbers the styles weigh against,
/// PS8 `#394`), its opponent's fighter (the partner's pad plays him),
/// the level (1 Easy to 4 Very Difficult), whether it plays the stronger
/// game, how many spars and the most frames of each, and the first seed.
#[derive(Clone, Copy, Debug)]
pub struct Spars {
    pub fighter: TournamentFighter,
    pub opponent: TournamentFighter,
    pub revision: Revision,
    pub loadout: Loadout,
    pub style: Option<PlayStyle>,
    pub level: u8,
    pub stronger: bool,
    pub spars: u32,
    pub frames: u32,
    pub seed: u64,
    /// Whether its Fair CPU drifts (PS9, `#395`), as in play; a test that
    /// measures one skill or style against a scripted partner may hold it
    /// ([`Self::drift_held`]).
    pub drift: bool,
}

impl Spars {
    /// `spars` mirrors of `fighter` in `revision`'s `loadout` at `level`,
    /// HOME and the stronger game, up to 3,000 frames each, from seed 1.
    pub fn mirror(fighter: TournamentFighter, (revision, loadout): (Revision, Loadout), level: u8, spars: u32) -> Self {
        Spars {
            fighter,
            opponent: fighter,
            revision,
            loadout,
            style: Some(PlayStyle::Home),
            level,
            stronger: true,
            spars,
            frames: 3_000,
            seed: 1,
            drift: true,
        }
    }

    /// The same spars with the CPU held from drifting (PS9, `#395`;
    /// `PowerOnMachine::hold_fair_cpu_drift`, a test seam).
    pub fn drift_held(self) -> Self {
        Spars { drift: false, ..self }
    }

    /// The same spars in `style`.
    pub fn in_style(self, style: PlayStyle) -> Self {
        Spars { style: Some(style), ..self }
    }

    /// The same spars in no style: the stronger play's neutral numbers
    /// (`StyleNumbers::NEUTRAL`), which HOME played before PS8 (`#394`).
    pub fn unstyled(self) -> Self {
        Spars { style: None, ..self }
    }
}

/// What the spars showed of the CPU. See the module docs for each count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fingerprint {
    pub spars: u32,
    pub live_frames: u32,
    pub distance: u64,
    pub jumps: u32,
    pub throws: u32,
    /// Its era style's command throws that caught him (PS5, `#391`).
    pub command_throws: u32,
    pub projectiles: u32,
    pub pokes: u32,
    pub guard_frames: u32,
    pub blocked: u32,
    pub pressed_on: u32,
    /// Frames its fighter, free and on the ground, moved toward the
    /// opponent (walking in, dashing) or away from him (PS2, `#388`).
    pub advancing: u32,
    pub backing: u32,
    /// Frames free on the ground in a rest (PS5, `#391`).
    pub resting: u32,
    /// Blocked attacks and pressing on as counted before PS5 (`#391`).
    pub old_blocked: u32,
    pub old_pressed_on: u32,
    /// Each of the styles' own plans it took up, by index (PS5, `#391`).
    pub own_plans: [u32; STYLE_PLAN_SLOTS],
    /// Pokes begun from [`LONG_POKE`] or farther (PS6, `#392`).
    pub long_pokes: u32,
    /// Attacks begun on the ground against a jump, and those that hit
    /// (PS6, `#392`).
    pub anti_airs: u32,
    pub anti_airs_landed: u32,
    /// Jumps the opponent began (PS6, `#392`): what its anti-airs answer.
    pub foe_jumps: u32,
    /// Attacks begun into his recovery from an attack whose box had come
    /// and gone, and those that hit (PS6, `#392`).
    pub punish_tries: u32,
    pub punishes: u32,
    /// Of those, the punishes of an attack that whiffed, and those that hit
    /// (PS7, `#393`).
    pub whiff_punish_tries: u32,
    pub whiff_punishes: u32,
    /// Live frames on which the CPU had taken a round posture on its last
    /// decision (PS2, `#388`; [`sf_engine::fair_cpu::FairCpu::last_posture`]):
    /// the posture it played, read from the frame its reaction delay showed.
    pub postured: u32,
    /// Rounds the CPU's side ended with more health than the partner's.
    pub rounds_won: u32,
    pub rounds: u32,
    /// A hash of every pad the CPU's side took, in order: two runs with the
    /// same digest played the same.
    pub digest: u64,
}

impl Fingerprint {
    /// Average gap between the fighters' centres on live frames.
    pub fn average_distance(&self) -> f64 {
        self.distance as f64 / f64::from(self.live_frames.max(1))
    }

    /// `count` per minute (3,600 frames) of live round.
    pub fn per_minute(&self, count: u32) -> f64 {
        f64::from(count) * 3_600.0 / f64::from(self.live_frames.max(1))
    }

    /// Percent of live frames spent guarding.
    pub fn guarding(&self) -> f64 {
        f64::from(self.guard_frames) * 100.0 / f64::from(self.live_frames.max(1))
    }

    /// Percent of live frames it walked or dashed in, and backed off.
    pub fn advance(&self) -> f64 {
        f64::from(self.advancing) * 100.0 / f64::from(self.live_frames.max(1))
    }

    pub fn back_off(&self) -> f64 {
        f64::from(self.backing) * 100.0 / f64::from(self.live_frames.max(1))
    }

    /// Its throws and command throws together, per minute of live round.
    pub fn grabs_per_minute(&self) -> f64 {
        self.per_minute(self.throws + self.command_throws)
    }

    /// Percent of blocked attacks it pressed on after.
    pub fn pressure(&self) -> f64 {
        f64::from(self.pressed_on) * 100.0 / f64::from(self.blocked.max(1))
    }

    /// The same, as counted before PS5 (`#391`).
    pub fn old_pressure(&self) -> f64 {
        f64::from(self.old_pressed_on) * 100.0 / f64::from(self.old_blocked.max(1))
    }

    /// Percent of live frames resting.
    pub fn rest(&self) -> f64 {
        f64::from(self.resting) * 100.0 / f64::from(self.live_frames.max(1))
    }

    /// Its projectiles and long pokes together, per minute of live round:
    /// how much it holds him out with (PS6, `#392`).
    pub fn zoning_per_minute(&self) -> f64 {
        self.per_minute(self.projectiles + self.long_pokes)
    }

    /// How many times it took up the styles' own plan named `name`.
    pub fn own_plan(&self, name: &str) -> u32 {
        (0..STYLE_PLAN_SLOTS)
            .filter(|&at| sf_engine::fair_cpu::FairCpu::own_plan_name(at).is_some_and(|(_, own)| own == name))
            .map(|at| self.own_plans[at])
            .sum()
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "spars {} live {} avg-dist {:.1} jumps/min {:.2} throws/min {:.2} command-throws/min {:.2} shots/min {:.2} pokes/min {:.2} guard% {:.1} \
             pressure% {:.1} ({}/{}) old-pressure% {:.1} ({}/{}) in% {:.1} back% {:.1} rest% {:.1} long-pokes/min {:.2} anti-airs {} ({} hit, of {} jumps) \
             punishes {} ({} hit) whiff-punishes {} ({} hit) postured {} rounds {}/{} digest {:016x}",
            self.spars,
            self.live_frames,
            self.average_distance(),
            self.per_minute(self.jumps),
            self.per_minute(self.throws),
            self.per_minute(self.command_throws),
            self.per_minute(self.projectiles),
            self.per_minute(self.pokes),
            self.guarding(),
            self.pressure(),
            self.pressed_on,
            self.blocked,
            self.old_pressure(),
            self.old_pressed_on,
            self.old_blocked,
            self.advance(),
            self.back_off(),
            self.rest(),
            self.per_minute(self.long_pokes),
            self.anti_airs,
            self.anti_airs_landed,
            self.foe_jumps,
            self.punish_tries,
            self.punishes,
            self.whiff_punish_tries,
            self.whiff_punishes,
            self.postured,
            self.rounds_won,
            self.rounds,
            self.digest,
        )
    }
}

/// The ROM set, its program ROM and the data bank with the cast's player
/// tables.
pub struct Data {
    pub assets: Assets,
    pub rom: Arc<Vec<u8>>,
    pub bank: Arc<DataBank>,
}

/// The local data, loaded once.
pub fn data() -> Option<&'static Data> {
    static DATA: OnceLock<Option<Data>> = OnceLock::new();
    DATA.get_or_init(|| {
        if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
            eprintln!("skipping: local ROM set or art pack not present");
            return None;
        }
        let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
        let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
        let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) })
            .expect("the art loads");
        let bank = Arc::new(DataBank::build(&assets.maincpu, &art.catalogues));
        let rom = Arc::new(assets.maincpu.clone());
        Some(Data { assets, rom, bank })
    })
    .as_ref()
}

/// A whole match is deep in the translated program's calls.
pub fn deep<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(256 << 20).spawn(f).unwrap().join().unwrap()
}

/// One spar's machine: Player 2 the Fair CPU in its style, Player 1's pad
/// the partner's.
pub fn sparring(spars: &Spars, seed: u64) -> Option<PowerOnMachine> {
    let data = data()?;
    let spec = MeasureSpec {
        fighters: [spars.opponent, spars.fighter],
        styles: [(spars.revision, spars.loadout); 2],
        difficulty: [spars.level; 2],
        seed,
        stronger: [false, spars.stronger],
    };
    let mut machine = sparring_machine(&data.rom, Some(data.bank.clone()), &spec).expect("the fight starts");
    match spars.style {
        Some(style) => machine.match_config_mut().cpu_styles[1] = style,
        None => machine.force_cpu_style(1, Some(None)),
    }
    if !spars.drift {
        machine.hold_fair_cpu_drift();
    }
    Some(machine)
}

fn toward(v: &Percept) -> u8 {
    // `v` is the CPU's view: Player 1 is its `foe`.
    if v.foe.x >= v.me.x { L } else { R }
}

fn away(v: &Percept) -> u8 {
    R + L - toward(v)
}

/// The partner's pad: a few hundred frames each of walking in, standing,
/// guarding low, sweeping, whiffing heavy punches, jumping in, a
/// projectile motion and backing off (the SC tests' sparring pad).
pub fn partner_pad(i: u32, v: &Percept) -> (u8, u8) {
    let t = i % 300;
    match (i / 300) % 8 {
        0 => (toward(v), 0),
        1 => (0, 0),
        2 => (D | away(v), 0),
        3 => if t % 40 < 3 { (D, HK) } else { (toward(v), 0) },
        4 => if t % 45 < 3 { (0, HP) } else { (0, 0) },
        5 => match t % 70 {
            0..=2 => (U | toward(v), 0),
            24..=26 => (0, HK),
            _ => (0, 0),
        },
        6 => match t % 70 {
            0..=2 => (D, 0),
            3..=5 => (D | toward(v), 0),
            6..=9 => (toward(v), HP),
            _ => (0, 0),
        },
        _ => (away(v), 0),
    }
}

/// How near the CPU, centre to centre, the stuffing partner sweeps (PS9,
/// `#395`): about the reach of a sweep, so it seldom whiffs one.
pub const STUFF_GAP: i16 = 72;

/// A partner who beats going in (PS9, `#395`): he crouch-guards where he
/// stands, sweeps the CPU as it comes within [`STUFF_GAP`], and swings a
/// crouching heavy punch up at it when it jumps near him. He never comes
/// in, so holding him out costs the CPU nothing.
pub fn stuffing_pad(i: u32, v: &Percept) -> (u8, u8) {
    let gap = (v.foe.x - v.me.x).abs();
    if v.me.jumping() && gap < 110 {
        if i % 6 < 2 { (D, HP) } else { (D, 0) }
    } else if gap <= STUFF_GAP && v.me.present && !v.foe.attacking() {
        if i % 6 < 2 { (D, HK) } else { (D, 0) }
    } else {
        (D | away(v), 0)
    }
}

/// A partner who beats holding him out (PS9, `#395`): from a jump's reach
/// he jumps in at the CPU with a heavy kick, and from farther he walks in;
/// up close he crouch-guards. So a CPU that keeps him out is jumped on.
pub fn jumping_pad(i: u32, v: &Percept) -> (u8, u8) {
    let gap = (v.foe.x - v.me.x).abs();
    if v.foe.jumping() {
        // In the air: the heavy kick on the way down.
        if i % 4 < 2 { (0, HK) } else { (0, 0) }
    } else if gap < 70 {
        (D | away(v), 0)
    } else if gap < 150 {
        if i % 8 < 3 { (U | toward(v), 0) } else { (0, 0) }
    } else {
        (toward(v), 0)
    }
}

/// What an attack it began was, watched for a hit (PS6, `#392`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    AntiAir,
    Punish,
}

/// An answer being watched to its end: what it is, whether it struck him,
/// and whether a projectile came of it before it did (then it is no
/// answer the counts take).
#[derive(Clone, Copy, Debug)]
struct Watched {
    kind: Answer,
    hit: bool,
    shot: bool,
    /// A punish of an attack that whiffed (PS7, `#393`).
    whiff: bool,
}

/// From `v.me`'s centre to the near edge of `v.foe`'s hurtbox.
fn gap(v: &Percept) -> i16 {
    if v.foe.x > v.me.x { v.foe.hurt.0 - v.me.x } else { v.me.x - v.foe.hurt.1 }
}

/// The other way: `v.foe`'s attack box is out and its front reaches the
/// near edge of `v.me`'s hurtbox (PS7, `#393`).
fn foe_box_reaches(v: &Percept) -> bool {
    v.foe.active && if v.me.x >= v.foe.x { v.foe.front >= v.me.hurt.0 } else { v.foe.front <= v.me.hurt.1 }
}

pub fn step(m: &mut PowerOnMachine, (dirs, buttons): (u8, u8)) {
    m.set_p1_direction(dirs & R != 0, dirs & L != 0, dirs & D != 0, dirs & U != 0);
    m.set_p1_buttons(std::array::from_fn(|i| buttons & (1 << i) != 0));
    m.step();
}

/// The counts over `spars`, with `setup` applied to each spar's machine
/// before its first frame (to pick a style, say). `None` without the local
/// ROM set and art pack. Call it on a deep stack ([`deep`]).
pub fn fingerprint_with(spars: &Spars, setup: impl Fn(&mut PowerOnMachine)) -> Option<Fingerprint> {
    fingerprint_from(spars, setup, None)
}

/// The seconds the round's clock shows on `m`.
pub fn clock(m: &PowerOnMachine) -> u16 {
    m.clock()
}

/// A round set up as the round posture tests set one (PS2, `#388`): when
/// the first round goes live, the clock shows `clock` and the CPU's and
/// the partner's life bars hold `cpu` and `partner` points of 48, and the
/// CPU has won `cpu_rounds` rounds (one makes this round one that can
/// decide the match). A held stage is set again every frame of the round,
/// so neither life nor the clock moves: the round is fought in that state
/// throughout, whatever lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub clock: u8,
    pub cpu: u16,
    pub partner: u16,
    pub cpu_rounds: u8,
    pub held: bool,
}

/// The counts over `spars`, each spar's first round set up as `stage`
/// once it is live and counted from the first frame the CPU decides from a
/// view of the stage (its reaction delay later) to that round's end, with each
/// spar's Fair CPU salted for sample `salt_from` onward (one salt a spar).
pub fn fingerprint_staged(spars: &Spars, stage: Stage, salt_from: u64) -> Option<Fingerprint> {
    fingerprint_from(spars, |_| {}, Some((stage, salt_from)))
}

/// Set the clock and both life bars on `m` (an era style's fight keeps
/// its life in finer units; the bars follow them).
pub fn set_stage(m: &mut PowerOnMachine, stage: Stage) {
    let mut snap = m.save_snapshot();
    stage_snapshot(&mut snap, stage);
    m.restore_snapshot(&snap);
}

/// [set_stage] on a machine's snapshot.
pub fn stage_snapshot(snap: &mut sf_engine::run::PowerOnSnapshot, stage: Stage) {
    use sf_engine::fighter::{P1_STRUCT, P2_STRUCT, WORK_BASE};
    use sf_engine::tasks::TIME_DIGITS;
    let time = (TIME_DIGITS - WORK_BASE) as usize;
    snap.work[time..time + 3].copy_from_slice(&[stage.clock / 100, stage.clock / 10 % 10, stage.clock % 10]);
    // Player 1 is the partner, Player 2 the CPU.
    for (side, (ps, points)) in [(P1_STRUCT, stage.partner), (P2_STRUCT, stage.cpu)].into_iter().enumerate() {
        let points = points.min(48) as u8;
        let cells = points.saturating_sub(1) / 4;
        let at = (ps - WORK_BASE) as usize;
        snap.work[at] = points - cells * 4;
        snap.work[at + 1] = cells;
        let era = &mut snap.toggle_state.era.fighters[side];
        if era.max_sub_hp != 0 {
            era.sub_hp = (u32::from(era.max_sub_hp) * u32::from(points) / 48) as u16;
        }
    }
    // Rounds won sit at `+8` of the player's struct (the round lamps).
    snap.work[(P2_STRUCT + 8 - WORK_BASE) as usize] = stage.cpu_rounds;
}

fn fingerprint_from(spars: &Spars, setup: impl Fn(&mut PowerOnMachine), staged: Option<(Stage, u64)>) -> Option<Fingerprint> {
    let mut print = Fingerprint { digest: 0xcbf2_9ce4_8422_2325, ..Fingerprint::default() };
    for n in 0..spars.spars {
        let mut m = sparring(spars, spars.seed + u64::from(n) * 1_000)?;
        setup(&mut m);
        if let Some((_, salt_from)) = staged {
            // As `spans::salted` salts a start: never salt 0, play's own.
            m.seat_fair_cpu();
            m.salt_fair_cpus(salt_from + u64::from(n) + 1);
        }
        let mut set = false;
        // The frame the stage was set on: the CPU sees it from the next.
        let mut staged_on = 0;
        print.spars += 1;
        let mut was: Option<Percept> = None;
        // The attack being watched: whether it was blocked; and the frames
        // since a blocked attack ended, while waiting for the next.
        let mut blocked_now = false;
        let mut since_blocked: Option<u32> = None;
        let mut live = false;
        let mut health = (0, 0);
        let mut grabbed = false;
        let mut old_blocked_now = false;
        let mut old_since: Option<u32> = None;
        let mut own_run: Option<(usize, Option<u32>)> = None;
        // The frames since it last attacked, threw, jumped or walked in.
        let mut idle = 0u32;
        // His current attack has shown its attack box; and the CPU's attack
        // being watched as an anti-air or a punish, until it ends, with
        // whether it has hit him yet (PS6, `#392`).
        let mut foe_box_shown = false;
        // His current attack has met the CPU: its box reached its hurtbox,
        // or the CPU was drawn in a hit reaction during it (PS7, `#393`):
        // not a whiff. A guard pose alone is not a meeting (it is drawn as
        // soon as an attack is near), as the CPU's own judge has it.
        let mut foe_met = false;
        let mut answer: Option<Watched> = None;
        // Where he stands when on the ground, so his pre-jump crouch is not
        // taken for the air; whether his jump has been answered.
        let mut foe_ground_y = 0i16;
        let mut jump_answered = false;
        for i in 0..spars.frames {
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            step(&mut m, partner_pad(i, &v));
            if let Some((dirs, buttons)) = m.fair_cpu_pad() {
                let bits = dirs.iter().chain(buttons.iter()).fold(0u64, |acc, &b| acc << 1 | u64::from(b));
                print.digest = (print.digest ^ bits).wrapping_mul(0x100_0000_01b3);
            }
            if let Some((stage, _)) = staged.filter(|(stage, _)| set && stage.held) {
                set_stage(&mut m, stage);
            }
            if let Some((stage, _)) = staged.filter(|_| !set) {
                // The round is set up once its fight loop runs (the CPU
                // has seen it begin): the clock is reloaded by then.
                if m.fair_cpu().is_some_and(|cpu| cpu.last_view().fighting) {
                    set_stage(&mut m, stage);
                    set = true;
                    staged_on = m.state.frame;
                }
                continue;
            }
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            if v.fighting != live {
                if !v.fighting && live {
                    print.rounds += 1;
                    print.rounds_won += u32::from(health.0 > health.1);
                    if set {
                        // A staged spar counts its staged round only.
                        break;
                    }
                }
                live = v.fighting;
                was = None;
                blocked_now = false;
                since_blocked = None;
                old_blocked_now = false;
                old_since = None;
                idle = 0;
                foe_box_shown = false;
                foe_met = false;
                answer = None;
                jump_answered = false;
            }
            if !v.fighting {
                if m.match_over() {
                    break;
                }
                continue;
            }
            // A staged round counts from the first frame the CPU decides
            // from a view of the stage: until its reaction delay has gone
            // by, it still sees the round as it was before (PS2, `#388`).
            if set && !m.fair_cpu().is_some_and(|cpu| cpu.last_view().frame > staged_on) {
                continue;
            }
            health = (v.me.health, v.foe.health);
            print.live_frames += 1;
            if m.fair_cpu().is_some_and(|cpu| cpu.last_posture().acts()) {
                print.postured += 1;
            }
            print.distance += u64::from((v.foe.x - v.me.x).unsigned_abs());
            print.guard_frames += u32::from(v.me.guarding());
            let before = was.unwrap_or(v);
            let new_move = was.is_none() || before.me.move_id != v.me.move_id;
            let attack_began = v.me.attacking() && (!before.me.attacking() || new_move) && was.is_some();
            if was.is_some() && JUMP_MOVES.contains(&v.me.move_id) && !before.me.jumping() {
                print.jumps += 1;
            }
            let threw = new_move && was.is_some() && v.me.move_id == THROW_MOVE;
            print.throws += u32::from(threw);
            let grabbing = m.era_fighters()[1].command_throw_pending();
            let grabbed_now = was.is_some() && grabbing && !grabbed;
            print.command_throws += u32::from(grabbed_now);
            grabbed = grabbing;
            if was.is_some() && v.my_shot && !before.my_shot {
                print.projectiles += 1;
            }
            if attack_began && v.me.normal() && !v.me.jumping() {
                print.pokes += 1;
                print.long_pokes += u32::from((v.foe.x - v.me.x).unsigned_abs() >= LONG_POKE);
            }
            // Anti-airs and punishes (PS6, `#392`): an attack begun fresh on
            // the ground within reach, against his jump in the air (once a
            // jump), or into his recovery from an attack whose box had come
            // and gone; watched to its end for a hit of its own.
            let foe_new_move = was.is_none() || before.foe.move_id != v.foe.move_id;
            if was.is_some() && JUMP_MOVES.contains(&v.foe.move_id) && !before.foe.jumping() {
                print.foe_jumps += 1;
                jump_answered = false;
            }
            if !v.foe.jumping() {
                foe_ground_y = v.foe.y;
            }
            let airborne = |p: &Percept| p.foe.jumping() && p.foe.y != foe_ground_y;
            if !v.foe.attacking() || foe_new_move {
                foe_box_shown = false;
                foe_met = false;
            }
            let recovering = v.foe.attacking() && !v.foe.active && !v.foe.jumping() && foe_box_shown;
            let whiffed = recovering && !foe_met;
            foe_box_shown |= v.foe.attacking() && v.foe.active;
            if v.foe.attacking() {
                foe_met |= foe_box_reaches(&v) || v.me.reacting();
            }
            if let Some(watched) = answer.as_mut() {
                let struck = v.foe.reacting() && !before.foe.reacting();
                let its_own = v.me.attacking() && !v.my_shot && !before.my_shot;
                if struck && its_own && !watched.shot && (watched.kind == Answer::Punish || airborne(&before)) {
                    watched.hit = true;
                }
                if v.my_shot && !before.my_shot && !watched.hit {
                    watched.shot = true;
                }
                if !v.me.attacking() || watched.hit {
                    let Watched { kind, hit, shot, whiff } = *watched;
                    answer = None;
                    if !shot {
                        match kind {
                            Answer::AntiAir => {
                                jump_answered = true;
                                print.anti_airs += 1;
                                print.anti_airs_landed += u32::from(hit);
                            }
                            Answer::Punish => {
                                print.punish_tries += 1;
                                print.punishes += u32::from(hit);
                                print.whiff_punish_tries += u32::from(whiff);
                                print.whiff_punishes += u32::from(whiff && hit);
                            }
                        }
                    }
                }
            }
            // A new answer is watched from the frame after it began.
            let fresh = attack_began && !before.me.attacking();
            if fresh && !before.me.jumping() && !v.me.jumping() && gap(&v) <= ANSWER_REACH {
                let kind = if airborne(&v) && !jump_answered {
                    Some(Answer::AntiAir)
                } else if recovering {
                    Some(Answer::Punish)
                } else {
                    None
                };
                let whiff = kind == Some(Answer::Punish) && whiffed;
                answer = kind.map(|kind| Watched { kind, hit: false, shot: false, whiff });
            }
            // Its own ground movement, free and on its feet.
            let on_feet = was.is_some() && v.me.free() && before.me.free();
            let advanced = on_feet && v.me.x != before.me.x && (v.me.x - before.me.x).signum() == (v.foe.x - v.me.x).signum();
            if on_feet && v.me.x != before.me.x {
                if advanced {
                    print.advancing += 1;
                } else {
                    print.backing += 1;
                }
            }
            let busy = attack_began || threw || grabbed_now || advanced || (was.is_some() && v.me.jumping() && !before.me.jumping());
            idle = if busy { 0 } else { idle + 1 };
            print.resting += u32::from(on_feet && idle > REST_AFTER);
            // The styles' own plans it takes up.
            let cpu = m.fair_cpu();
            let run = cpu.and_then(|cpu| cpu.own_plan().map(|at| (at, cpu.game_plan_began())));
            if let Some((at, _)) = run.filter(|&run| Some(run) != own_run) {
                print.own_plans[at] += 1;
            }
            own_run = run;
            // Pressure as counted before PS5.
            if attack_began {
                if old_since.take().is_some() {
                    print.old_pressed_on += 1;
                }
                old_blocked_now = false;
            }
            if v.me.attacking() && v.foe.guarding() && !old_blocked_now {
                old_blocked_now = true;
                print.old_blocked += 1;
            }
            if old_blocked_now && !v.me.attacking() {
                old_blocked_now = false;
                old_since = Some(0);
            } else if let Some(n) = old_since.as_mut() {
                *n += 1;
                if *n > PRESS_WINDOW {
                    old_since = None;
                }
            }
            // Pressure after a blocked attack.
            if attack_began || threw || grabbed_now {
                if since_blocked.take().is_some() {
                    print.pressed_on += 1;
                }
                blocked_now = false;
            }
            if v.me.attacking() && v.me.normal() && v.foe.guarding() && !blocked_now {
                blocked_now = true;
                print.blocked += 1;
            }
            if blocked_now && !v.me.attacking() {
                blocked_now = false;
                since_blocked = Some(0);
            } else if let Some(n) = since_blocked.as_mut() {
                *n += 1;
                if *n > PRESS_WINDOW {
                    since_blocked = None;
                }
            }
            was = Some(v);
        }
    }
    Some(print)
}

/// The counts over `spars` as the match settings stand.
pub fn fingerprint(spars: &Spars) -> Option<Fingerprint> {
    fingerprint_with(spars, |_| {})
}

/// What the CPU chose at its guessing points over some spars (PS1,
/// `#387`): for each kind of guessing point ([`GuessPoint::ALL`]'s order),
/// each spar's choices in order, read from its own-choice memory as it
/// grows (a hold it notes for a moment, then commits in its place, is that
/// moment's one choice), each with whether it was exempt: of a kind his
/// habits said he keeps losing to there, which its mixing does not lean
/// away from (the maintainer's ruling, "exploit until he adapts").
///
/// [`Guesses::share`], [`Guesses::repeats`] and [`Guesses::excess_repeats`]
/// read every choice. The free readings ([`Guesses::free_excess`],
/// [`Guesses::excess_between_free`]) leave the exploit's repeats out, by
/// the maintainer's ruling "exclude exploit repeats"; the mixing report
/// prints them.
#[derive(Clone, Debug, Default)]
pub struct Guesses {
    pub choices: [Vec<Vec<(MixKind, bool)>>; 3],
}

/// A pair of choices in a row: the one before, then the one after.
type Pair<'a> = &'a [(MixKind, bool)];

impl Guesses {
    fn at(&self, point: GuessPoint) -> &[Vec<(MixKind, bool)>] {
        &self.choices[GuessPoint::ALL.iter().position(|&p| p == point).unwrap()]
    }

    /// Choices made at `point`, all spars together, free and exempt.
    pub fn made(&self, point: GuessPoint) -> usize {
        self.at(point).iter().map(Vec::len).sum()
    }

    /// Choices at `point` that `counts`, of `kind` if given.
    fn count(&self, point: GuessPoint, kind: Option<MixKind>, counts: impl Fn(bool) -> bool) -> usize {
        let of = |c: &&(MixKind, bool)| counts(c.1) && kind.is_none_or(|kind| c.0 == kind);
        self.at(point).iter().map(|spar| spar.iter().filter(of).count()).sum()
    }

    /// Free choices made at `point` (not exempt), all spars together.
    pub fn free(&self, point: GuessPoint) -> usize {
        self.count(point, None, |exempt| !exempt)
    }

    /// Free choices of `kind` made at `point`.
    pub fn free_of(&self, point: GuessPoint, kind: MixKind) -> usize {
        self.count(point, Some(kind), |exempt| !exempt)
    }

    /// Exempt choices made at `point`: the exploit's.
    pub fn exempt(&self, point: GuessPoint) -> usize {
        self.count(point, None, |exempt| exempt)
    }

    /// Percent of the choices at `point` that were `kind`.
    pub fn share(&self, point: GuessPoint, kind: MixKind) -> f64 {
        self.count(point, Some(kind), |_| true) as f64 * 100.0 / self.made(point).max(1) as f64
    }

    /// Percent of the free choices at `point` that were `kind`.
    pub fn free_share(&self, point: GuessPoint, kind: MixKind) -> f64 {
        self.free_of(point, kind) as f64 * 100.0 / self.free(point).max(1) as f64
    }

    /// Percent of the choices at `point` that repeated the one before it
    /// in the same spar.
    pub fn repeats(&self, point: GuessPoint) -> f64 {
        self.repeats_where(point, |_| true)
    }

    /// Percent of the pairs in a row at `point` that `counts` that repeat.
    fn repeats_where(&self, point: GuessPoint, counts: impl Fn(Pair) -> bool) -> f64 {
        let (same, pairs) = self.at(point).iter().fold((0, 0), |(same, pairs), spar| {
            let counted = spar.windows(2).filter(|w| counts(w));
            counted.fold((same, pairs), |(same, pairs), w| (same + usize::from(w[0].0 == w[1].0), pairs + 1))
        });
        same as f64 * 100.0 / pairs.max(1) as f64
    }

    /// How often each kind followed each ([`MixKind::ALL`]'s order, the
    /// one before first) at `point`, within a spar: `[free, exempt]` by
    /// whether the follower was free.
    pub fn transitions(&self, point: GuessPoint) -> [[[usize; 3]; 3]; 2] {
        let mut counts = [[[0; 3]; 3]; 2];
        for spar in self.at(point) {
            for pair in spar.windows(2) {
                counts[usize::from(pair[1].1)][pair[0].0 as usize][pair[1].0 as usize] += 1;
            }
        }
        counts
    }

    /// Points by which [`Guesses::repeats`] at `point` exceeds the repeats
    /// independent draws at its own observed shares would give (the sum of
    /// each kind's share squared): how much more often than its mix alone
    /// explains it does what it just did. A choice made at a 75/25 mix
    /// repeats about 62% of the time with no habit at all.
    pub fn excess_repeats(&self, point: GuessPoint) -> f64 {
        let chance: f64 = MixKind::ALL.iter().map(|&kind| (self.share(point, kind) / 100.0).powi(2)).sum();
        self.repeats(point) - chance * 100.0
    }

    /// [`Guesses::excess_repeats`] over free choices, by the maintainer's
    /// ruling "exclude exploit repeats": a pair in a row counts only where
    /// its second choice was free, and the chance baseline reads the free
    /// choices' shares.
    pub fn free_excess(&self, point: GuessPoint) -> f64 {
        self.free_repeats_where(point, |pair| !pair[1].1)
    }

    /// [`Guesses::free_excess`] over the pairs both of whose choices were
    /// free: an exempt choice before a free one is left out too.
    pub fn excess_between_free(&self, point: GuessPoint) -> f64 {
        self.free_repeats_where(point, |pair| !pair[0].1 && !pair[1].1)
    }

    fn free_repeats_where(&self, point: GuessPoint, counts: impl Fn(Pair) -> bool) -> f64 {
        let chance: f64 = MixKind::ALL.iter().map(|&kind| (self.free_share(point, kind) / 100.0).powi(2)).sum();
        self.repeats_where(point, counts) - chance * 100.0
    }

    /// The choices of `other` added to these.
    pub fn extend(&mut self, other: Guesses) {
        for (into, from) in self.choices.iter_mut().zip(other.choices) {
            into.extend(from);
        }
    }
}

impl std::fmt::Display for Guesses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for point in GuessPoint::ALL {
            write!(
                f,
                "{point:?}: {} made ({} free, {} exempt), repeats {:.1}% (excess {:+.1}, free {:+.1}),",
                self.made(point),
                self.free(point),
                self.exempt(point),
                self.repeats(point),
                self.excess_repeats(point),
                self.free_excess(point)
            )?;
            for kind in MixKind::ALL {
                write!(f, " {kind:?} {:.1}%", self.share(point, kind))?;
            }
            write!(f, "; ")?;
        }
        Ok(())
    }
}

/// What the CPU chose at its guessing points over `spars`. `None` without
/// the local ROM set and art pack. Call it on a deep stack ([`deep`]).
pub fn guesses(spars: &Spars) -> Option<Guesses> {
    let mut guesses = Guesses::default();
    for n in 0..spars.spars {
        let mut m = sparring(spars, spars.seed + u64::from(n) * 1_000)?;
        let mut made = [0u16; 3];
        for list in guesses.choices.iter_mut() {
            list.push(Vec::new());
        }
        for i in 0..spars.frames {
            let v = perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P2);
            step(&mut m, partner_pad(i, &v));
            let own = m.fair_cpu().map(|cpu| cpu.own_choices()).unwrap_or_default();
            for (at, point) in GuessPoint::ALL.into_iter().enumerate() {
                let now = own.made(point);
                if now < made[at] {
                    // A new match: the memory starts again.
                    made[at] = 0;
                }
                let spar = guesses.choices[at].last_mut().unwrap();
                let last = own.last(point).map(|kind| (kind, own.last_exempt(point)));
                if now > made[at] {
                    spar.push(last.expect("a choice made"));
                    made[at] = now;
                } else if now > 0 && now == made[at] {
                    // A hold noted for the moment, then a commitment there
                    // in its place: one choice, the last.
                    if let (Some(noted), Some(last)) = (spar.last_mut(), last) {
                        *noted = last;
                    }
                }
            }
            if m.match_over() {
                break;
            }
        }
    }
    Some(guesses)
}
