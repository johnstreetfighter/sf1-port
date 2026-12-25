//! What the service mode's screens keep from one frame to the next. The
//! original has it all in the bytes the fighters swap by, which the service
//! mode has no use for.

use crate::canonical::canonical_struct;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// The ports the input screen shows.
pub(super) const PORTS: usize = 8;

/// The state of the screens. The stick's last direction is all of theirs;
/// the character and the sprite test share the colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ServiceScreens {
    pub(crate) input: InputScreen,
    /// The last direction a screen has acted on, so that one push counts
    /// once.
    pub(crate) last_stick: u8,
    pub(crate) colour: u16,
    /// The character test's page.
    pub(crate) characters: u16,
    /// The first sprite's code: a page, and how far into it.
    pub(crate) sprites: u8,
    pub(crate) into_sprites: u8,
    /// The scroll test's two layers.
    pub(crate) foreground: LayerControl,
    pub(crate) background: LayerControl,
}

canonical_struct!(ServiceScreens, "ServiceScreens.v1", {
    input, last_stick, colour, characters, sprites, into_sprites, foreground,
    background,
});

/// The first screen's: the inputs and the sound test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct InputScreen {
    /// The ports as they are shown, once they are.
    pub(crate) ports: Option<[u16; PORTS]>,
    /// The frames since the last look at the stick.
    pub(crate) frames: u8,
    /// Whether up, down and the button were passed over the last time:
    /// each counts every other time.
    pub(crate) up_turned: bool,
    pub(crate) down_turned: bool,
    pub(crate) punch_turned: bool,
    /// The last strengths shown, P1's punch and kick, then P2's.
    pub(crate) strengths: [u8; 4],
}

canonical_struct!(InputScreen, "InputScreen.v1", {
    ports, frames, up_turned, down_turned, punch_turned, strengths,
});

/// A layer in the scroll test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LayerControl {
    /// The frames to its next step.
    pub(crate) wait: u8,
    /// The step to take.
    pub(crate) step: i8,
    /// The direction held, and the looks at it since it last counted.
    pub(crate) held: u8,
    pub(crate) looks: u8,
    /// The colours it has loaded.
    pub(crate) colours: u32,
}

canonical_struct!(LayerControl, "LayerControl.v1", { wait, step, held, looks, colours });

/// The original addresses.
#[cfg(any(test, feature = "projection"))]
mod address {
    /// The ports' text block, which the original makes here: its header,
    /// then a row a port.
    pub(super) const PORTS_BLOCK: u32 = 0xff872c;
    pub(super) const PORT_ROWS: u32 = PORTS_BLOCK + 6;
    pub(super) const PORT_ROW: u32 = 2 * 17;
    pub(super) const UP_TURN: u32 = 0xff8846;
    pub(super) const DOWN_TURN: u32 = 0xff8847;
    pub(super) const FRAMES: u32 = 0xff8848;
    pub(super) const PUNCH_TURN: u32 = 0xff8849;
    pub(super) const LAST_STICK: u32 = 0xff884a;
    pub(super) const CHARACTERS: u32 = 0xff884c;
    pub(super) const COLOUR: u32 = 0xff884e;
    pub(super) const SPRITES: u32 = 0xff8850;
    pub(super) const FOREGROUND: u32 = 0xff8852;
    pub(super) const BACKGROUND: u32 = 0xff885a;
    pub(super) const STRENGTHS: u32 = 0xff8862;
}
#[cfg(any(test, feature = "projection"))]
use address::*;

/// The header of the ports' text block: its place, size and colour.
pub(super) const PORTS_HEADER: [u16; 3] = [0x936, 0x811, 0x9000];
/// The bit of a port a column of its row shows, or the blank between the
/// two bytes.
pub(super) const PORT_COLUMNS: [Option<u8>; 17] = [
    Some(15),
    Some(14),
    Some(13),
    Some(12),
    Some(11),
    Some(10),
    Some(9),
    Some(8),
    None,
    Some(7),
    Some(6),
    Some(5),
    Some(4),
    Some(3),
    Some(2),
    Some(1),
    Some(0),
];

impl ServiceScreens {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let turned = |address| image::byte(work, address) != 0;
        let port = |port: usize| {
            let row = PORT_ROWS + PORT_ROW * port as u32;
            let columns = (row..).step_by(2).zip(PORT_COLUMNS);
            let bits = columns.filter_map(|(at, bit)| Some((image::word(work, at), bit?)));
            bits.fold(0, |port, (tile, bit)| port | (tile & 1) << bit)
        };
        let shown = image::word(work, PORTS_BLOCK) == PORTS_HEADER[0];
        ServiceScreens {
            input: InputScreen {
                ports: shown.then(|| std::array::from_fn(port)),
                frames: image::byte(work, FRAMES),
                up_turned: turned(UP_TURN),
                down_turned: turned(DOWN_TURN),
                punch_turned: turned(PUNCH_TURN),
                strengths: image::bytes(work, STRENGTHS),
            },
            last_stick: image::byte(work, LAST_STICK),
            colour: image::word(work, COLOUR),
            characters: image::word(work, CHARACTERS),
            sprites: image::byte(work, SPRITES),
            into_sprites: image::byte(work, SPRITES + 1),
            foreground: LayerControl::load(work, FOREGROUND),
            background: LayerControl::load(work, BACKGROUND),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        use crate::flow::layout::BLANK;
        let mut word = |address, value: u16| image::set(work, address, &value.to_be_bytes());
        if let Some(ports) = self.input.ports {
            for (at, value) in (PORTS_BLOCK..).step_by(2).zip(PORTS_HEADER) {
                word(at, value);
            }
            for (row, port) in (PORT_ROWS..).step_by(PORT_ROW as usize).zip(ports) {
                for (at, bit) in (row..).step_by(2).zip(PORT_COLUMNS) {
                    word(at, bit.map_or(BLANK, |bit| port >> bit & 1));
                }
            }
        }
        word(CHARACTERS, self.characters);
        word(COLOUR, self.colour);
        let turned = |turned| if turned { 0xff } else { 0 };
        let input = &self.input;
        for (address, byte) in [
            (UP_TURN, turned(input.up_turned)),
            (DOWN_TURN, turned(input.down_turned)),
            (FRAMES, input.frames),
            (PUNCH_TURN, turned(input.punch_turned)),
            (LAST_STICK, self.last_stick),
            (SPRITES, self.sprites),
            (SPRITES + 1, self.into_sprites),
        ] {
            image::set(work, address, &[byte]);
        }
        self.foreground.project(work, FOREGROUND);
        self.background.project(work, BACKGROUND);
        image::set(work, STRENGTHS, &input.strengths);
    }
}

impl LayerControl {
    #[cfg(any(test, feature = "projection"))]
    fn load(work: &[u8], address: u32) -> Self {
        let [wait, step, held, looks] = image::bytes(work, address);
        LayerControl {
            wait,
            step: step as i8,
            held,
            looks,
            colours: image::long(work, address + 4),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    fn project(&self, work: &mut [u8], address: u32) {
        let bytes = [self.wait, self.step as u8, self.held, self.looks];
        image::set(work, address, &bytes);
        image::set(work, address + 4, &self.colours.to_be_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screens_go_back_to_the_bytes_they_came_from() {
        let screens = ServiceScreens {
            input: InputScreen {
                ports: Some([0x8001, 0xfffe, 0, 0xffff, 0x1234, 0x00ff, 0xff00, 0x5a5a]),
                frames: 4,
                up_turned: true,
                down_turned: false,
                punch_turned: true,
                strengths: [1, 5, 9, 4],
            },
            last_stick: 8,
            colour: 0xf,
            characters: 3,
            sprites: 0x3f,
            into_sprites: 0x80,
            foreground: LayerControl {
                wait: 5,
                step: -1,
                held: 2,
                looks: 3,
                colours: 0x1_a268,
            },
            background: LayerControl::default(),
        };
        for screens in [screens, ServiceScreens::default()] {
            let mut work = vec![0; 0x8000];
            screens.project(&mut work);
            assert_eq!(ServiceScreens::load(&work), screens);
        }
    }
}
