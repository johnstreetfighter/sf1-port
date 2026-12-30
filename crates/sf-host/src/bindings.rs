//! Remappable keyboard and pad bindings delegating parsing, validation,
//! serialization, and rebinding to `cps_host::bindings` (ADR 0060).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use minifb::{Key, Window};
use sf_engine::front::rebind::{Bind, Binds};
use sf_engine::tasks::Io;

use crate::keys::{from_cps_key, to_cps_key};
use crate::pads::PadButton;

/// One player's logical inputs for a frame: directions (right, left, down,
/// up) and the six attack buttons (LP, MP, HP, LK, MK, HK).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    pub directions: [bool; 4],
    pub buttons: [bool; 6],
}

/// A player's key bindings, in the order of [`Inputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub directions: [Key; 4],
    pub buttons: [Key; 6],
}

pub const P1_KEYS: Bindings = Bindings {
    directions: [Key::Right, Key::Left, Key::Down, Key::Up],
    buttons: [Key::A, Key::S, Key::D, Key::Z, Key::X, Key::C],
};

pub const P2_KEYS: Bindings = Bindings {
    directions: [Key::H, Key::F, Key::G, Key::T],
    buttons: [Key::U, Key::I, Key::O, Key::J, Key::K, Key::L],
};

impl Bindings {
    pub fn read(&self, window: &mut Window) -> Inputs {
        if !window.is_active() {
            return Inputs::default();
        }
        self.inputs(|k| window.is_key_down(k))
    }

    pub fn inputs(&self, down: impl Fn(Key) -> bool) -> Inputs {
        Inputs {
            directions: self.directions.map(&down),
            buttons: self.buttons.map(&down),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CabinetBindings {
    pub coin1: Key,
    pub coin2: Key,
    pub start1: Key,
    pub start2: Key,
    pub service1: Key,
}

pub const DEFAULT_CABINET_KEYS: CabinetBindings = CabinetBindings {
    coin1: Key::Key5,
    coin2: Key::Key6,
    start1: Key::Key1,
    start2: Key::Key2,
    service1: Key::Key9,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuBindings {
    pub confirm: Key,
    pub back: Key,
    pub start: Key,
    pub tab_left: Key,
    pub tab_right: Key,
    pub filter: Option<Key>,
}

pub const DEFAULT_MENU_KEYS: MenuBindings = MenuBindings {
    confirm: Key::Enter,
    back: Key::Backspace,
    start: Key::Space,
    tab_left: Key::Q,
    tab_right: Key::E,
    filter: Some(Key::Tab),
};

impl MenuBindings {
    pub fn all(&self) -> [Key; 5] {
        [
            self.confirm,
            self.back,
            self.start,
            self.tab_left,
            self.tab_right,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadBindings {
    pub directions: [PadButton; 4],
    pub buttons: [PadButton; 6],
}

pub const CLASSIC_PAD: PadBindings = PadBindings {
    directions: [
        PadButton::DpadRight,
        PadButton::DpadLeft,
        PadButton::DpadDown,
        PadButton::DpadUp,
    ],
    buttons: [
        PadButton::Square,
        PadButton::Triangle,
        PadButton::R1,
        PadButton::Cross,
        PadButton::Circle,
        PadButton::R2,
    ],
};

pub const DEFAULT_MENU_PAD: [PadButton; 5] = [
    PadButton::Cross,
    PadButton::Circle,
    PadButton::Options,
    PadButton::L1,
    PadButton::R1,
];
pub const DEFAULT_FILTER_PAD: PadButton = PadButton::Triangle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingsTable {
    pub p1: Bindings,
    pub p2: Bindings,
    pub cabinet: CabinetBindings,
    pub menu: MenuBindings,
    pub p1_pad: PadBindings,
    pub p2_pad: PadBindings,
    pub menu_pad: [PadButton; 5],
    pub filter_pad: Option<PadButton>,
}

pub const DEFAULT_BINDINGS: BindingsTable = BindingsTable {
    p1: P1_KEYS,
    p2: P2_KEYS,
    cabinet: DEFAULT_CABINET_KEYS,
    menu: DEFAULT_MENU_KEYS,
    p1_pad: CLASSIC_PAD,
    p2_pad: CLASSIC_PAD,
    menu_pad: DEFAULT_MENU_PAD,
    filter_pad: Some(DEFAULT_FILTER_PAD),
};

impl Default for BindingsTable {
    fn default() -> Self {
        DEFAULT_BINDINGS
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogicalInput {
    P1Right,
    P1Left,
    P1Down,
    P1Up,
    P1Button1,
    P1Button2,
    P1Button3,
    P1Button4,
    P1Button5,
    P1Button6,
    P2Right,
    P2Left,
    P2Down,
    P2Up,
    P2Button1,
    P2Button2,
    P2Button3,
    P2Button4,
    P2Button5,
    P2Button6,
    Coin1,
    Coin2,
    Start1,
    Start2,
    Service1,
}

impl LogicalInput {
    pub const ALL: [LogicalInput; 25] = [
        LogicalInput::P1Right,
        LogicalInput::P1Left,
        LogicalInput::P1Down,
        LogicalInput::P1Up,
        LogicalInput::P1Button1,
        LogicalInput::P1Button2,
        LogicalInput::P1Button3,
        LogicalInput::P1Button4,
        LogicalInput::P1Button5,
        LogicalInput::P1Button6,
        LogicalInput::P2Right,
        LogicalInput::P2Left,
        LogicalInput::P2Down,
        LogicalInput::P2Up,
        LogicalInput::P2Button1,
        LogicalInput::P2Button2,
        LogicalInput::P2Button3,
        LogicalInput::P2Button4,
        LogicalInput::P2Button5,
        LogicalInput::P2Button6,
        LogicalInput::Coin1,
        LogicalInput::Coin2,
        LogicalInput::Start1,
        LogicalInput::Start2,
        LogicalInput::Service1,
    ];

    fn to_cps(self) -> cps_host::bindings::LogicalInput {
        use cps_host::bindings::LogicalInput as C;
        match self {
            LogicalInput::P1Right => C::P1Right,
            LogicalInput::P1Left => C::P1Left,
            LogicalInput::P1Down => C::P1Down,
            LogicalInput::P1Up => C::P1Up,
            LogicalInput::P1Button1 => C::P1Button1,
            LogicalInput::P1Button2 => C::P1Button2,
            LogicalInput::P1Button3 => C::P1Button3,
            LogicalInput::P1Button4 => C::P1Button4,
            LogicalInput::P1Button5 => C::P1Button5,
            LogicalInput::P1Button6 => C::P1Button6,
            LogicalInput::P2Right => C::P2Right,
            LogicalInput::P2Left => C::P2Left,
            LogicalInput::P2Down => C::P2Down,
            LogicalInput::P2Up => C::P2Up,
            LogicalInput::P2Button1 => C::P2Button1,
            LogicalInput::P2Button2 => C::P2Button2,
            LogicalInput::P2Button3 => C::P2Button3,
            LogicalInput::P2Button4 => C::P2Button4,
            LogicalInput::P2Button5 => C::P2Button5,
            LogicalInput::P2Button6 => C::P2Button6,
            LogicalInput::Coin1 => C::Coin1,
            LogicalInput::Coin2 => C::Coin2,
            LogicalInput::Start1 => C::Start1,
            LogicalInput::Start2 => C::Start2,
            LogicalInput::Service1 => C::Service1,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            LogicalInput::P1Right => "p1_right",
            LogicalInput::P1Left => "p1_left",
            LogicalInput::P1Down => "p1_down",
            LogicalInput::P1Up => "p1_up",
            LogicalInput::P1Button1 => "p1_button1",
            LogicalInput::P1Button2 => "p1_button2",
            LogicalInput::P1Button3 => "p1_button3",
            LogicalInput::P1Button4 => "p1_button4",
            LogicalInput::P1Button5 => "p1_button5",
            LogicalInput::P1Button6 => "p1_button6",
            LogicalInput::P2Right => "p2_right",
            LogicalInput::P2Left => "p2_left",
            LogicalInput::P2Down => "p2_down",
            LogicalInput::P2Up => "p2_up",
            LogicalInput::P2Button1 => "p2_button1",
            LogicalInput::P2Button2 => "p2_button2",
            LogicalInput::P2Button3 => "p2_button3",
            LogicalInput::P2Button4 => "p2_button4",
            LogicalInput::P2Button5 => "p2_button5",
            LogicalInput::P2Button6 => "p2_button6",
            LogicalInput::Coin1 => "coin1",
            LogicalInput::Coin2 => "coin2",
            LogicalInput::Start1 => "start1",
            LogicalInput::Start2 => "start2",
            LogicalInput::Service1 => "service1",
        }
    }

    pub fn from_name(s: &str) -> Result<Self, String> {
        let trimmed = s.trim();
        for input in Self::ALL {
            if input.name() == trimmed {
                return Ok(input);
            }
        }
        Err(format!("unknown logical input '{trimmed}'"))
    }
}

pub(crate) fn to_cps_table(t: &BindingsTable) -> cps_host::bindings::BindingsTable {
    cps_host::bindings::BindingsTable {
        p1: cps_host::bindings::Bindings {
            directions: t.p1.directions.map(to_cps_key),
            buttons: t.p1.buttons.map(to_cps_key),
        },
        p2: cps_host::bindings::Bindings {
            directions: t.p2.directions.map(to_cps_key),
            buttons: t.p2.buttons.map(to_cps_key),
        },
        cabinet: cps_host::bindings::CabinetBindings {
            coin1: to_cps_key(t.cabinet.coin1),
            coin2: to_cps_key(t.cabinet.coin2),
            start1: to_cps_key(t.cabinet.start1),
            start2: to_cps_key(t.cabinet.start2),
            service1: to_cps_key(t.cabinet.service1),
        },
        menu: cps_host::bindings::MenuBindings {
            confirm: to_cps_key(t.menu.confirm),
            back: to_cps_key(t.menu.back),
            start: to_cps_key(t.menu.start),
            tab_left: to_cps_key(t.menu.tab_left),
            tab_right: to_cps_key(t.menu.tab_right),
            filter: t.menu.filter.map(to_cps_key),
        },
        p1_pad: cps_host::bindings::PadBindings {
            directions: t.p1_pad.directions,
            buttons: t.p1_pad.buttons,
        },
        p2_pad: cps_host::bindings::PadBindings {
            directions: t.p2_pad.directions,
            buttons: t.p2_pad.buttons,
        },
        menu_pad: t.menu_pad,
        filter_pad: t.filter_pad,
    }
}

fn from_cps_table(t: cps_host::bindings::BindingsTable) -> BindingsTable {
    BindingsTable {
        p1: Bindings {
            directions: t.p1.directions.map(from_cps_key),
            buttons: t.p1.buttons.map(from_cps_key),
        },
        p2: Bindings {
            directions: t.p2.directions.map(from_cps_key),
            buttons: t.p2.buttons.map(from_cps_key),
        },
        cabinet: CabinetBindings {
            coin1: from_cps_key(t.cabinet.coin1),
            coin2: from_cps_key(t.cabinet.coin2),
            start1: from_cps_key(t.cabinet.start1),
            start2: from_cps_key(t.cabinet.start2),
            service1: from_cps_key(t.cabinet.service1),
        },
        menu: MenuBindings {
            confirm: from_cps_key(t.menu.confirm),
            back: from_cps_key(t.menu.back),
            start: from_cps_key(t.menu.start),
            tab_left: from_cps_key(t.menu.tab_left),
            tab_right: from_cps_key(t.menu.tab_right),
            filter: t.menu.filter.map(from_cps_key),
        },
        p1_pad: PadBindings {
            directions: t.p1_pad.directions,
            buttons: t.p1_pad.buttons,
        },
        p2_pad: PadBindings {
            directions: t.p2_pad.directions,
            buttons: t.p2_pad.buttons,
        },
        menu_pad: t.menu_pad,
        filter_pad: t.filter_pad,
    }
}

pub fn key_names() -> impl Iterator<Item = &'static str> {
    cps_host::bindings::key_names()
}

pub fn key_to_name(key: Key) -> Result<&'static str, String> {
    cps_host::bindings::key_to_name(to_cps_key(key))
}

pub fn name_to_key(name: &str) -> Result<Key, String> {
    cps_host::bindings::name_to_key(name).map(from_cps_key)
}

pub fn default_bindings_path() -> PathBuf {
    sf_engine::user_folder::app_dir().join("bindings.toml")
}

impl BindingsTable {
    pub fn key(&self, input: LogicalInput) -> Key {
        from_cps_key(to_cps_table(self).key(input.to_cps()))
    }

    pub fn entries(&self) -> [(LogicalInput, Key); 25] {
        LogicalInput::ALL.map(|input| (input, self.key(input)))
    }

    pub fn validate(&self) -> Result<(), String> {
        to_cps_table(self).validate()
    }

    pub fn rebind(&mut self, input: LogicalInput, key: Key) -> Result<(), String> {
        let mut cps = to_cps_table(self);
        cps.rebind(input.to_cps(), to_cps_key(key))?;
        *self = from_cps_table(cps);
        Ok(())
    }

    pub fn rebind_and_save(
        &mut self,
        path: &Path,
        input: LogicalInput,
        key: Key,
    ) -> Result<(), String> {
        self.rebind(input, key)?;
        self.save(path)
    }

    pub fn to_toml(&self) -> String {
        to_cps_table(self).to_toml_with_header(
            "# sf1-port keyboard and pad bindings (Esc is fixed to quit)\n",
        )
    }

    pub fn binds(&self) -> Binds {
        let b = to_cps_table(self).binds();
        let map_bind = |x: cps_host::bindings::Bind| Bind {
            key: x.key,
            pad: x.pad,
        };
        Binds {
            p1: b.p1.map(map_bind),
            p2: b.p2.map(map_bind),
            menu: b.menu.map(map_bind),
            cabinet: b.cabinet,
        }
    }

    pub fn with_binds(&self, binds: &Binds) -> Result<Self, String> {
        let map_bind = |x: Bind| cps_host::bindings::Bind {
            key: x.key,
            pad: x.pad,
        };
        let cps_binds = cps_host::bindings::Binds {
            p1: binds.p1.map(map_bind),
            p2: binds.p2.map(map_bind),
            menu: binds.menu.map(map_bind),
            cabinet: binds.cabinet,
        };
        to_cps_table(self).with_binds(&cps_binds).map(from_cps_table)
    }

    pub fn from_toml(text: &str) -> Result<Self, String> {
        cps_host::bindings::BindingsTable::from_toml(text).map(from_cps_table)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        cps_host::bindings::BindingsTable::load(path).map(from_cps_table)
    }

    pub fn load_or_default(path: &Path) -> (Self, Option<String>) {
        let (table, diag) = cps_host::bindings::BindingsTable::load_or_default(path);
        (from_cps_table(table), diag)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        to_cps_table(self).save(path)
    }

    pub fn cabinet_inputs(&self, down: impl Fn(Key) -> bool) -> [bool; 5] {
        to_cps_table(self).cabinet_inputs(|k| down(from_cps_key(k)))
    }

    pub fn read_cabinet(&self, window: &mut Window) -> [bool; 5] {
        if !window.is_active() {
            return [false; 5];
        }
        self.cabinet_inputs(|k| window.is_key_down(k))
    }

    pub fn io(&self, dsw1: u16, dsw2: u16, down: impl Fn(Key) -> bool) -> Io {
        let p1 = self.p1.inputs(&down);
        let p2 = self.p2.inputs(&down);
        let [coin1, coin2, start1, start2, service1] = self.cabinet_inputs(&down);

        let mut in1: u16 = 0xffff;
        for (bit, held) in p1.directions.into_iter().enumerate() {
            if held {
                in1 &= !(1 << bit);
            }
        }
        for (bit, b) in [(4, 0), (5, 1), (6, 3), (7, 4)] {
            if p1.buttons[b] {
                in1 &= !(1 << bit);
            }
        }
        for (bit, held) in p2.directions.into_iter().enumerate() {
            if held {
                in1 &= !(1 << (8 + bit));
            }
        }
        for (bit, b) in [(12, 0), (13, 1), (14, 3), (15, 4)] {
            if p2.buttons[b] {
                in1 &= !(1 << bit);
            }
        }

        let mut in0: u16 = 0xffff;
        if coin1 {
            in0 &= !(1 << 0);
        }
        if coin2 {
            in0 &= !(1 << 1);
        }
        if p1.buttons[5] {
            in0 &= !(1 << 2);
        }
        if p2.buttons[5] {
            in0 &= !(1 << 8);
        }
        if p1.buttons[2] {
            in0 &= !(1 << 9);
        }
        if p2.buttons[2] {
            in0 &= !(1 << 10);
        }

        let mut system: u16 = 0xffff;
        if start1 {
            system &= !(1 << 0);
        }
        if start2 {
            system &= !(1 << 1);
        }
        if service1 {
            system &= !(1 << 2);
        }

        Io {
            in0,
            in1,
            system,
            dsw1,
            dsw2,
            ..Io::idle()
        }
    }

    pub fn summary(&self) -> String {
        let fmt_keys = |keys: &[Key]| -> String {
            keys.iter()
                .map(|&k| key_to_name(k).unwrap_or("?"))
                .collect::<Vec<_>>()
                .join("/")
        };
        format!(
            "P1 dir={} btn={}, P2 dir={} btn={}, cabinet coin1={} coin2={} start1={} start2={} service1={}",
            fmt_keys(&self.p1.directions),
            fmt_keys(&self.p1.buttons),
            fmt_keys(&self.p2.directions),
            fmt_keys(&self.p2.buttons),
            key_to_name(self.cabinet.coin1).unwrap_or("?"),
            key_to_name(self.cabinet.coin2).unwrap_or("?"),
            key_to_name(self.cabinet.start1).unwrap_or("?"),
            key_to_name(self.cabinet.start2).unwrap_or("?"),
            key_to_name(self.cabinet.service1).unwrap_or("?"),
        )
    }

    pub fn round_trip_logical_frame(&self, held: &[bool; 25]) -> (Inputs, Inputs, [bool; 5]) {
        let mut down_keys = BTreeSet::new();
        for (idx, input) in LogicalInput::ALL.into_iter().enumerate() {
            if held[idx] {
                down_keys.insert(self.key(input) as u32);
            }
        }
        let down = |k: Key| down_keys.contains(&(k as u32));
        (
            self.p1.inputs(down),
            self.p2.inputs(down),
            self.cabinet_inputs(down),
        )
    }
}
