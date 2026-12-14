//! The game's per-frame logical inputs: each side from the keyboard or its
//! pad (the Controls tab's `P1 DEVICE` and `P2 DEVICE`), the cabinet keys,
//! the menu keys, the pads' menu buttons, the pads lost on the frame, and
//! the key or pad button first pressed (for the rebind walk). Esc is
//! always back; it is never bound.

use minifb::Key;
use sf_engine::front::rebind::Press;
use sf_engine::front::settings::Device;
use sf_engine::front::{FrameInputs, MenuKeys, PlayerInputs};

pub use crate::bindings::{MenuBindings, DEFAULT_MENU_KEYS};
use crate::bindings::{key_to_name, BindingsTable, PadBindings};
use crate::keys::Keyboard;
use crate::pads::{PadButton, PadFrame, PadState};

/// What drives a side this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Keyboard,
    /// A numbered pad (0 is `PAD 1`).
    Pad(usize),
    /// The side's pad is lost, or has not been seen: the side idles. The
    /// keyboard never takes over on its own.
    Idle,
}

/// Which pad each side has claimed under `AUTO`. A pad claims a side when its
/// input changes (a button goes down, the d-pad or the stick moves past its
/// deadzone), not when it connects. The first frame a pad is seen, and the
/// first after it reconnects, is its baseline: what is already held then (a
/// virtual pad's axis at an extreme, a held button) never claims, until it is
/// released and pressed again. The first pad pressed is P1's, the next different
/// one P2's. A claimed pad that is lost idles its side until a pad is pressed
/// again; the keyboard never takes over on its own.
///
/// This is host-side routing only: replays, netplay and rollback see the
/// player inputs it yields, never the claims. It lives for the session of the
/// program (leaving a fight or going back to the menu keeps it) and is not
/// saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PadClaims {
    sides: [Claim; 2],
    /// The sides whose claimed pad was lost on this frame.
    lost_now: [bool; 2],
    /// Each pad's input on the last frame, or `None` before its baseline.
    last: [Option<PadState>; 2],
    /// The side each physical pad (by its backend id) first claimed, for the
    /// run. Its next fresh press goes back to that side when it is `AUTO`
    /// and open, so a pad keeps its side through a lost cable, a pad that
    /// comes back under the other number, or the setting scrolled away and
    /// back.
    home: Vec<(usize, usize)>,
    /// The claims made since the last [`Self::take_new`]: (side, pad number).
    fresh: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Claim {
    /// Nothing has claimed the side: the keyboard drives it.
    #[default]
    Unclaimed,
    Pad(usize),
    /// The claimed pad was lost: the side idles.
    Lost,
}

/// The pad number a fixed device names.
fn fixed_pad(device: Device) -> Option<usize> {
    match device {
        Device::Pad1 => Some(0),
        Device::Pad2 => Some(1),
        Device::Keyboard | Device::Auto => None,
    }
}

impl PadClaims {
    /// One frame's claims. Under `AUTO`, a pad whose input changes claims a
    /// side: its own (the one it first claimed) when that is `AUTO` and
    /// open, else the first side that is `AUTO` and unclaimed or lost; pads
    /// are taken in number order. A pad that holds the other side moves to
    /// its own only when that is unclaimed. A fixed setting wins: a side set
    /// to `PAD n` keeps that pad, and an `AUTO` claim on it is dropped, so a
    /// pad never drives both sides. Nothing is claimed when `listening` is
    /// false (the window has no focus), but a loss always counts. A side set
    /// to a fixed device forgets its claim.
    pub fn update(&mut self, devices: [Device; 2], pads: &PadFrame, listening: bool) {
        self.lost_now = [false; 2];
        let rose: [bool; 2] = std::array::from_fn(|n| {
            if pads.lost[n] {
                self.last[n] = None;
            }
            let before = std::mem::replace(&mut self.last[n], pads.pads[n]);
            matches!((pads.pads[n], before), (Some(now), Some(before)) if now.rose_from(&before))
        });
        for side in 0..2 {
            match self.sides[side] {
                _ if devices[side] != Device::Auto => self.sides[side] = Claim::Unclaimed,
                Claim::Pad(n) if pads.lost[n] => {
                    self.sides[side] = Claim::Lost;
                    self.lost_now[side] = true;
                }
                Claim::Pad(n) if (0..2).any(|other| fixed_pad(devices[other]) == Some(n)) => self.sides[side] = Claim::Unclaimed,
                _ => {}
            }
        }
        if !listening {
            return;
        }
        for n in 0..2 {
            if !rose[n] || (0..2).any(|side| fixed_pad(devices[side]) == Some(n)) {
                continue;
            }
            let id = pads.ids[n].unwrap_or(n);
            let holds = (0..2).find(|&side| self.sides[side] == Claim::Pad(n));
            let home = self.home.iter().find(|(pad, _)| *pad == id).map(|&(_, side)| side);
            let open = |side: usize, lost_too: bool| {
                devices[side] == Device::Auto && (self.sides[side] == Claim::Unclaimed || (lost_too && self.sides[side] == Claim::Lost))
            };
            let target = match (holds, home) {
                (Some(held), Some(home)) if home != held && open(home, false) => Some(home),
                (Some(_), _) => None,
                (None, Some(home)) if open(home, true) => Some(home),
                (None, _) => (0..2).find(|&side| open(side, true)),
            };
            if let Some(side) = target {
                if let Some(held) = holds {
                    self.sides[held] = Claim::Unclaimed;
                }
                self.sides[side] = Claim::Pad(n);
                self.fresh.push((side, n));
                if home.is_none() {
                    self.home.push((id, side));
                }
            }
        }
    }

    /// The claims made since the last call: (side, pad number), for the log.
    pub fn take_new(&mut self) -> Vec<(usize, usize)> {
        std::mem::take(&mut self.fresh)
    }
}

impl PadClaims {
    /// Whether pad number `n` holds a side under `AUTO`.
    pub fn holds(&self, n: usize) -> bool {
        self.sides.contains(&Claim::Pad(n))
    }
}

/// The USB vendor id of Steam's virtual pads (the Steam Virtual Gamepad).
pub const STEAM_VENDOR: u16 = 0x28de;

/// The log line when [`SteamDesktopWatch`] first notices Steam's Desktop
/// action set.
pub const STEAM_DESKTOP_NOTE: &str =
    "the Steam Virtual Gamepad sends nothing while keys arrive: Steam's Desktop action set?";

/// Whether Steam's Desktop action set seems to drive the controls (ticket
/// #357). On a Steam Deck that set turns the built-in controls into keys
/// (the d-pad sends arrows, A sends Enter) and the Steam Virtual Gamepad
/// sends nothing. The notice is up while a Steam pad is connected, no Steam
/// pad has sent input since the start, and arrows or Enter have arrived. A
/// Steam pad's first press clears it for the run.
///
/// [`Self::step`] is pure: the next watch from this one, the frame's pads,
/// the claims (updated for the frame) and whether arrows or Enter are down.
/// As with the claims, what a pad holds on the first frame it is seen is its
/// baseline and does not count as input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SteamDesktopWatch {
    /// Each pad's input on the last frame, or `None` before its baseline.
    last: [Option<PadState>; 2],
    /// A Steam pad has sent input since the start.
    steam_sent: bool,
    /// Arrows or Enter have arrived since the start.
    keys_seen: bool,
    /// The notice, as of the last step.
    notice: bool,
    /// The log has had [`STEAM_DESKTOP_NOTE`].
    noted: bool,
}

impl SteamDesktopWatch {
    /// The watch after one frame.
    pub fn step(self, pads: &PadFrame, claims: &PadClaims, keys: bool) -> SteamDesktopWatch {
        let steam = |n: usize| pads.pads[n].is_some() && pads.vendors[n] == Some(STEAM_VENDOR);
        let mut next = self;
        let mut sent = false;
        for n in 0..2 {
            let before = if pads.lost[n] { None } else { self.last[n] };
            next.last[n] = pads.pads[n];
            let rose = matches!((pads.pads[n], before), (Some(now), Some(before)) if now.rose_from(&before));
            sent |= steam(n) && (rose || claims.holds(n));
        }
        next.steam_sent |= sent;
        next.keys_seen |= keys;
        next.notice = (0..2).any(steam) && !next.steam_sent && next.keys_seen;
        next
    }

    /// Whether the notice is up.
    pub fn notice(&self) -> bool {
        self.notice
    }

    /// The log line, the first time the notice is up in the run; `None`
    /// before that and ever after.
    pub fn take_note(&mut self) -> Option<&'static str> {
        (self.notice && !self.noted).then(|| {
            self.noted = true;
            STEAM_DESKTOP_NOTE
        })
    }
}

/// Whether the window has focus and a key Steam's Desktop action set sends
/// for a Deck's d-pad or A (an arrow, Enter) is down.
pub fn steam_desktop_keys(keyboard: &Keyboard) -> bool {
    keyboard.has_focus() && [Key::Up, Key::Down, Key::Left, Key::Right, Key::Enter].into_iter().any(|k| keyboard.is_down(k))
}

/// The log line for a claim: `P1 claimed by PAD 2: <name>`.
pub fn claim_note(side: usize, pad: usize, name: &str) -> String {
    format!("P{} claimed by PAD {}: {name}", side + 1, pad + 1)
}

/// Whether `side`'s pad was lost on this frame.
fn side_pad_lost(device: Device, side: usize, pads: &PadFrame, claims: &PadClaims) -> bool {
    match device {
        Device::Keyboard => false,
        Device::Auto => claims.lost_now[side],
        fixed => fixed_pad(fixed).is_some_and(|n| pads.lost[n]),
    }
}

/// What drives `side` this frame. `claims` is up to date for the frame
/// ([`PadClaims::update`]).
pub fn source(device: Device, side: usize, pads: &PadFrame, claims: &PadClaims) -> Source {
    let pad = |n: usize| if pads.pads[n].is_some() { Source::Pad(n) } else { Source::Idle };
    match device {
        Device::Keyboard => Source::Keyboard,
        Device::Auto => match claims.sides[side] {
            Claim::Unclaimed => Source::Keyboard,
            Claim::Pad(n) => pad(n),
            Claim::Lost => Source::Idle,
        },
        fixed => pad(fixed_pad(fixed).expect("a fixed pad")),
    }
}

/// The pad number driving each side this frame, if any (for the Controls
/// tab's pad names).
pub fn driving_pads(devices: [Device; 2], pads: &PadFrame, claims: &PadClaims) -> [Option<usize>; 2] {
    std::array::from_fn(|side| match source(devices[side], side, pads, claims) {
        Source::Pad(n) => Some(n),
        Source::Keyboard | Source::Idle => None,
    })
}

fn pad_player(pad: &PadState, bindings: &PadBindings) -> PlayerInputs {
    PlayerInputs {
        directions: std::array::from_fn(|i| pad.down(bindings.directions[i]) || pad.stick[i]),
        buttons: bindings.buttons.map(|b| pad.down(b)),
    }
}

fn pad_menu(pad: &PadState, buttons: &[PadButton; 5], filter: Option<PadButton>) -> MenuKeys {
    let [confirm, back, start, tab_left, tab_right] = buttons.map(|b| pad.down(b));
    MenuKeys {
        confirm,
        back,
        start,
        tab_left,
        tab_right,
        filter: filter.is_some_and(|b| pad.down(b)),
    }
}

/// One frame's inputs when `down` tells which keys are held, `pressed` is
/// the key first pressed this frame, `pads` is the pads' frame and `claims`
/// the pads' claims on the sides (updated here). A pad
/// side's Options is also its cabinet Start and its Share its coin, so the
/// 1987 cabinet plays from the pads.
pub fn frame_inputs_from(
    table: &BindingsTable,
    devices: [Device; 2],
    pads: &PadFrame,
    claims: &mut PadClaims,
    down: impl Fn(Key) -> bool,
    pressed: Option<Key>,
) -> FrameInputs {
    claims.update(devices, pads, true);
    let keys = [&table.p1, &table.p2];
    let pad_bindings = [&table.p1_pad, &table.p2_pad];
    let mut inputs = FrameInputs {
        menu: MenuKeys {
            confirm: down(table.menu.confirm),
            back: down(table.menu.back) || down(Key::Escape),
            start: down(table.menu.start),
            tab_left: down(table.menu.tab_left),
            tab_right: down(table.menu.tab_right),
            filter: table.menu.filter.is_some_and(&down),
        },
        cabinet: table.cabinet_inputs(&down),
        ..FrameInputs::default()
    };
    for side in 0..2 {
        let player = match source(devices[side], side, pads, claims) {
            Source::Keyboard => {
                let i = keys[side].inputs(&down);
                PlayerInputs {
                    directions: i.directions,
                    buttons: i.buttons,
                }
            }
            Source::Pad(n) => {
                let pad = pads.pads[n].expect("a connected pad");
                inputs.pads[side] = Some(pad_menu(&pad, &table.menu_pad, table.filter_pad));
                inputs.cabinet[2 + side] |= pad.down(PadButton::Options);
                inputs.cabinet[side] |= pad.down(PadButton::Share);
                pad_player(&pad, pad_bindings[side])
            }
            Source::Idle => PlayerInputs::default(),
        };
        if side == 0 {
            inputs.p1 = player;
        } else {
            inputs.p2 = player;
        }
        inputs.pad_lost[side] = side_pad_lost(devices[side], side, pads, claims);
    }
    inputs.press = match (pressed.and_then(|k| key_to_name(k).ok()), pads.pressed) {
        (Some(key), _) => Some(Press::Key(key)),
        (None, Some(b)) => Some(Press::Pad(b.name())),
        (None, None) => None,
    };
    inputs
}

/// One frame's inputs from the game window's keyboard and the pads.
/// Nothing is held while the window is not focused, but a pad lost still
/// counts.
pub fn frame_inputs(
    keyboard: &mut Keyboard,
    table: &BindingsTable,
    devices: [Device; 2],
    pads: &PadFrame,
    claims: &mut PadClaims,
) -> FrameInputs {
    if !keyboard.has_focus() {
        claims.update(devices, pads, false);
        return FrameInputs {
            pad_lost: std::array::from_fn(|side| side_pad_lost(devices[side], side, pads, claims)),
            ..FrameInputs::default()
        };
    }
    let pressed = keyboard.take_pressed();
    frame_inputs_from(table, devices, pads, claims, |k| keyboard.is_down(k), pressed)
}

/// The development launcher's pads. Once a frame, `PAD 1`'s inputs are
/// added to P1's keyboard inputs and `PAD 2`'s to P2's, through each
/// side's pad bindings. A pad's Options is its side's start and its Share
/// its coin, so every subcommand plays from the pads unchanged. Pads seen
/// or lost are printed.
pub struct LauncherPads {
    reader: crate::pads::PadReader,
    frame: PadFrame,
}

impl LauncherPads {
    pub fn open() -> Self {
        let mut reader = crate::pads::PadReader::open();
        for note in reader.take_notes() {
            println!("pads: {note}");
        }
        LauncherPads {
            reader,
            frame: PadFrame::default(),
        }
    }

    /// Read the pads for this frame; nothing is held while the window is
    /// not focused.
    pub fn poll(&mut self, focused: bool) {
        self.frame = self.reader.poll();
        for note in self.reader.take_notes() {
            println!("pads: {note}");
        }
        if !focused {
            self.frame.pads = [None; 2];
        }
    }

    /// `keyboard` with side `side`'s pad added.
    pub fn player(&self, side: usize, keyboard: crate::bindings::Inputs, bindings: &PadBindings) -> crate::bindings::Inputs {
        let Some(pad) = self.frame.pads[side] else {
            return keyboard;
        };
        let p = pad_player(&pad, bindings);
        crate::bindings::Inputs {
            directions: std::array::from_fn(|i| keyboard.directions[i] || p.directions[i]),
            buttons: std::array::from_fn(|i| keyboard.buttons[i] || p.buttons[i]),
        }
    }

    /// The cabinet switches with each pad's Share (coin) and Options
    /// (start) added.
    pub fn cabinet(&self, mut keyboard: [bool; 5]) -> [bool; 5] {
        for (side, pad) in self.frame.pads.iter().enumerate() {
            if let Some(pad) = pad {
                keyboard[side] |= pad.down(PadButton::Share);
                keyboard[2 + side] |= pad.down(PadButton::Options);
            }
        }
        keyboard
    }
}
