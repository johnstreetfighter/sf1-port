//! The service mode's tests (slot 2), each a task the menu starts and ends.

use super::outputs::OutputStep;
use super::scroll::ScrollStep;
use super::{characters, outputs, patterns, scroll, sprites};
use crate::fighter::Bus;
use crate::tasks::{Io, Yield};

/// Where slot 2 sleeps in the service mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TestItem {
    /// The task is new.
    Opened(Test),
    /// A test that only shows its screen.
    Still(Test),
    Characters,
    Sprites,
    Scroll(ScrollStep),
    Outputs(OutputStep),
}

/// The seven tests, in the menu's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Test {
    Crosshatch,
    ColourBars,
    CharacterColours,
    Characters,
    Sprites,
    Scroll,
    Outputs,
}

crate::canonical::canonical_enum!(TestItem, "TestItem.v1";
    Opened(test) => 0,
    Still(test) => 1,
    Characters => 2,
    Sprites => 3,
    Scroll(step) => 4,
    Outputs(step) => 5,
);

crate::canonical::canonical_enum!(Test, "Test.v1";
    Crosshatch => 0,
    ColourBars => 1,
    CharacterColours => 2,
    Characters => 3,
    Sprites => 4,
    Scroll => 5,
    Outputs => 6,
);

impl Test {
    const ALL: [Test; 7] = [
        Test::Crosshatch,
        Test::ColourBars,
        Test::CharacterColours,
        Test::Characters,
        Test::Sprites,
        Test::Scroll,
        Test::Outputs,
    ];

    /// The test's entry in the original.
    fn entry(self) -> u32 {
        match self {
            Test::Crosshatch => 0x487f8,
            Test::ColourBars => 0x488f8,
            Test::CharacterColours => 0x48858,
            Test::Characters => 0x48990,
            Test::Sprites => 0x48b6a,
            Test::Scroll => 0x48da4,
            Test::Outputs => 0x490f8,
        }
    }
}

/// The frames a still screen's loop sleeps for, over and over.
const STILL_FRAMES: u8 = 18;

pub(super) fn entered(entry: u32) -> Option<TestItem> {
    let test = Test::ALL.into_iter().find(|t| t.entry() == entry)?;
    Some(TestItem::Opened(test))
}

/// From one sleep to the next.
pub(crate) fn step(bus: &mut Bus, io: &Io, from: TestItem) -> (TestItem, Yield) {
    match from {
        TestItem::Opened(test) => open(bus, test),
        TestItem::Still(_) => (from, Yield::Sleep(STILL_FRAMES)),
        TestItem::Characters => {
            characters::frame(bus, io);
            (from, Yield::Sleep(1))
        }
        TestItem::Sprites => {
            sprites::frame(bus, io);
            (from, Yield::Sleep(1))
        }
        TestItem::Scroll(step) => {
            let next = scroll::step(bus, io, step);
            (TestItem::Scroll(next), Yield::Sleep(1))
        }
        TestItem::Outputs(step) => {
            let (next, frames) = outputs::step(bus, step);
            (TestItem::Outputs(next), Yield::Sleep(frames))
        }
    }
}

fn open(bus: &mut Bus, test: Test) -> (TestItem, Yield) {
    let still = (TestItem::Still(test), Yield::Sleep(STILL_FRAMES));
    match test {
        Test::Crosshatch => {
            patterns::draw_crosshatch(bus);
            still
        }
        Test::ColourBars => {
            patterns::draw_colour_bars(bus);
            still
        }
        Test::CharacterColours => {
            patterns::draw_character_colours(bus);
            still
        }
        Test::Characters => {
            characters::open(bus);
            (TestItem::Characters, Yield::Sleep(1))
        }
        Test::Sprites => {
            sprites::open(bus);
            (TestItem::Sprites, Yield::Sleep(1))
        }
        Test::Scroll => {
            let next = scroll::open(bus);
            (TestItem::Scroll(next), Yield::Sleep(1))
        }
        Test::Outputs => {
            let next = outputs::open(bus);
            (TestItem::Outputs(next), Yield::Sleep(1))
        }
    }
}

impl TestItem {
    /// Where the original goes on from this sleep. A scroll test's loop has
    /// two such places; this is where both lead.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self) -> u32 {
        match self {
            TestItem::Opened(test) => test.entry(),
            TestItem::Still(Test::ColourBars) => 0x4898e,
            TestItem::Still(Test::CharacterColours) => 0x488e6,
            TestItem::Still(_) => 0x48856,
            TestItem::Characters => 0x48a40,
            TestItem::Sprites => 0x48c1e,
            TestItem::Scroll(ScrollStep::Loop) => 0x48e96,
            TestItem::Scroll(ScrollStep::Ready) => 0x490a2,
            TestItem::Scroll(_) => 0x49086,
            TestItem::Outputs(OutputStep::ForegroundPalette) => 0x49086,
            TestItem::Outputs(OutputStep::Ready) => 0x490a2,
            TestItem::Outputs(OutputStep::Off { .. }) => 0x491d0,
            TestItem::Outputs(OutputStep::On { .. }) => 0x491e2,
        }
    }
}
