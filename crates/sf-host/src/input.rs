//! Input routing shim over `cps_host::input` (ADR 0060).

use minifb::Key;
use sf_engine::front::rebind::Press;
use sf_engine::front::settings::Device;
use sf_engine::front::{FrameInputs, MenuKeys, PlayerInputs};

pub use crate::bindings::{MenuBindings, DEFAULT_MENU_KEYS};
use crate::bindings::{to_cps_table, BindingsTable, PadBindings};
use crate::keys::{from_cps_key, to_cps_key, Keyboard};
use crate::pads::PadFrame;

pub use cps_host::input::{claim_note, Source, STEAM_DESKTOP_NOTE, STEAM_VENDOR};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SteamDesktopWatch(cps_host::input::SteamDesktopWatch);

impl SteamDesktopWatch {
    pub fn step(self, pads: &PadFrame, claims: &PadClaims, keys: bool) -> SteamDesktopWatch {
        SteamDesktopWatch(self.0.step(pads, &claims.0, keys))
    }

    pub fn notice(&self) -> bool {
        self.0.notice()
    }

    pub fn take_note(&mut self) -> Option<&'static str> {
        self.0.take_note()
    }
}

fn to_cps_device(device: Device) -> cps_host::input::Device {
    match device {
        Device::Auto => cps_host::input::Device::Auto,
        Device::Keyboard => cps_host::input::Device::Keyboard,
        Device::Pad1 => cps_host::input::Device::Pad1,
        Device::Pad2 => cps_host::input::Device::Pad2,
    }
}

fn from_cps_menu(m: cps_host::input::MenuKeys) -> MenuKeys {
    MenuKeys {
        confirm: m.confirm,
        back: m.back,
        start: m.start,
        tab_left: m.tab_left,
        tab_right: m.tab_right,
        filter: m.filter,
    }
}

fn from_cps_player(p: cps_host::input::PlayerInputs) -> PlayerInputs {
    PlayerInputs {
        directions: p.directions,
        buttons: p.buttons,
    }
}

fn from_cps_frame_inputs(f: cps_host::input::FrameInputs) -> FrameInputs {
    FrameInputs {
        p1: from_cps_player(f.p1),
        p2: from_cps_player(f.p2),
        menu: from_cps_menu(f.menu),
        cabinet: f.cabinet,
        pads: f.pads.map(|opt| opt.map(from_cps_menu)),
        pad_lost: f.pad_lost,
        press: f.press.map(|p| match p {
            cps_host::bindings::Press::Key(k) => Press::Key(k),
            cps_host::bindings::Press::Pad(b) => Press::Pad(b),
        }),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PadClaims(cps_host::input::PadClaims);

impl PadClaims {
    pub fn update(&mut self, devices: [Device; 2], pads: &PadFrame, listening: bool) {
        self.0.update(devices.map(to_cps_device), pads, listening);
    }

    pub fn take_new(&mut self) -> Vec<(usize, usize)> {
        self.0.take_new()
    }

    pub fn holds(&self, n: usize) -> bool {
        self.0.holds(n)
    }
}

pub fn steam_desktop_keys(keyboard: &Keyboard) -> bool {
    cps_host::input::steam_desktop_keys(&keyboard.0)
}

pub fn source(device: Device, side: usize, pads: &PadFrame, claims: &PadClaims) -> Source {
    cps_host::input::source(to_cps_device(device), side, pads, &claims.0)
}

pub fn driving_pads(
    devices: [Device; 2],
    pads: &PadFrame,
    claims: &PadClaims,
) -> [Option<usize>; 2] {
    cps_host::input::driving_pads(devices.map(to_cps_device), pads, &claims.0)
}

pub fn frame_inputs_from(
    table: &BindingsTable,
    devices: [Device; 2],
    pads: &PadFrame,
    claims: &mut PadClaims,
    down: impl Fn(Key) -> bool,
    pressed: Option<Key>,
) -> FrameInputs {
    let cps_table = to_cps_table(table);
    let cps_inputs = cps_host::input::frame_inputs_from(
        &cps_table,
        devices.map(to_cps_device),
        pads,
        &mut claims.0,
        |k| down(from_cps_key(k)),
        pressed.map(to_cps_key),
    );
    from_cps_frame_inputs(cps_inputs)
}

pub fn frame_inputs(
    keyboard: &mut Keyboard,
    table: &BindingsTable,
    devices: [Device; 2],
    pads: &PadFrame,
    claims: &mut PadClaims,
) -> FrameInputs {
    let cps_table = to_cps_table(table);
    let cps_inputs = cps_host::input::frame_inputs(
        &mut keyboard.0,
        &cps_table,
        devices.map(to_cps_device),
        pads,
        &mut claims.0,
    );
    from_cps_frame_inputs(cps_inputs)
}

/// Development launcher pad reader delegating to `cps_host::input::LauncherPads`.
pub struct LauncherPads(cps_host::input::LauncherPads);

impl LauncherPads {
    pub fn open() -> Self {
        LauncherPads(cps_host::input::LauncherPads::open())
    }

    pub fn poll(&mut self, focused: bool) {
        self.0.poll(focused);
    }

    pub fn player(
        &self,
        side: usize,
        keyboard: crate::bindings::Inputs,
        bindings: &PadBindings,
    ) -> crate::bindings::Inputs {
        let cps_kb = cps_host::bindings::Inputs {
            directions: keyboard.directions,
            buttons: keyboard.buttons,
        };
        let cps_pad = cps_host::bindings::PadBindings {
            directions: bindings.directions,
            buttons: bindings.buttons,
        };
        let out = self.0.player(side, cps_kb, &cps_pad);
        crate::bindings::Inputs {
            directions: out.directions,
            buttons: out.buttons,
        }
    }

    pub fn cabinet(&self, keyboard: [bool; 5]) -> [bool; 5] {
        self.0.cabinet(keyboard)
    }
}
