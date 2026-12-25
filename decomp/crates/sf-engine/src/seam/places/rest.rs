//! Where the bonus stages, the ending and the service mode sleep.

use super::*;
use crate::fighter::P1_STRUCT;
use crate::flow::breaking::{Breaking, BreakingStage};
use crate::flow::ending::Ending;
use crate::flow::timing::{self, Timing, TimingStage};
use crate::scheduler::layout::BOOT_PALETTES;
use crate::service::input::InputTest;
use crate::service::item::{Test, TestItem};
use crate::service::menu::Menu;
use crate::service::outputs::{OutputStep, OUTPUT_COUNT};
use crate::service::ram_test::RamErrors;
use crate::service::scroll::ScrollStep;

const TEXT_LAYER: u32 = 0x80_0000;
const PALETTE: u32 = 0xb0_0000;
const A0: usize = 8;

/// The wind-up's pictures that are held.
const WIND_UPS: [u8; 2] = [1, 2];

/// The ending's scenes, by the country the game started in; and the staff
/// roll's blocks.
const SCENES: u32 = 0x44c1c;
const STAFF: u32 = 0x44f5c;
const STAFF_DELAY: u16 = 2;

/// The place of one of the flow's sleeps in the bonus stages and the
/// ending.
pub(super) fn flow_place(bus: &Bus, flow: &Flow) -> Option<Place> {
    Some(match *flow {
        Flow::Timing(stage, at) => timing_place(bus, stage, at),
        Flow::Breaking(stage, at) => breaking_place(stage, at),
        Flow::Ending(ref at) => ending_place(bus, at),
        _ => return None,
    })
}

fn timing_place(bus: &Bus, stage: TimingStage, at: Timing) -> Place {
    let place = Place::at(at.resume(stage));
    // The text layer's and the player's addresses, which the stage keeps
    // in registers from the meter to the end of the cheers.
    let puncher = bus.game.bonus.puncher.map_or(0, PlayerId::structure);
    let kept = |place: Place| place.long(A2, TEXT_LAYER).long(A3, puncher);
    match at {
        Timing::Palette => place,
        Timing::PromptGone { left } | Timing::PromptShown { left } => place.word(1, left),
        Timing::MeterReady => kept(place),
        Timing::Meter { next } => {
            let (code, count) = stage.meter_code(next);
            let place = kept(place).push_long(code);
            match count {
                Some(count) => place.push_word(count),
                None => place,
            }
        }
        Timing::WindUp { next } => kept(place)
            .long(A0, timing::wind_up_register(next))
            .struck(),
        Timing::Breaking { frame, left } => kept(place).long(A1, frame).word(2, left).struck(),
        Timing::Broken | Timing::Posed => kept(place).struck(),
        Timing::CheerDown { left } | Timing::CheerUp { left } => kept(place).word(2, left).struck(),
        Timing::Counted
        | Timing::CountedOn
        | Timing::Missed
        | Timing::Laugh { .. }
        | Timing::LaughedOut => place.struck(),
    }
}

fn breaking_place(stage: BreakingStage, at: Breaking) -> Place {
    let place = Place::at(at.resume(stage));
    match at {
        Breaking::PromptGone { left } | Breaking::PromptShown { left } => place.word(1, left),
        Breaking::Rest { left } => place.push_word(left),
        _ => place,
    }
}

fn ending_place(bus: &Bus, at: &Ending) -> Place {
    let place = Place::at(at.resume());
    match *at {
        // The first scene is chosen by a byte loaded into D5, but read as a
        // word: the byte above it must be clear, which nothing here sees to.
        Ending::Dark => place.given(5, 0xff00, 0),
        Ending::Scene {
            scene,
            second,
            card,
        } => {
            let scene = scene as u16;
            let place = place
                .word(1, scene)
                .word(2, 4 - scene)
                .word(4, !second as u16)
                .word(5, 4 * card as u16);
            let country = bus.game.play.route as u32;
            if second {
                place.reads(0, 0xff00, vec![0])
            } else {
                place
                    .word(3, 4 * scene)
                    .long(A2, bus.rl(SCENES + 4 * country))
            }
        }
        Ending::Message { ref writer } => typing(writer, 0x44b72),
        Ending::StaffHeading => place.long(A2, STAFF),
        Ending::Staff { block, ref writer } => {
            let mut place = typing(writer, 0x44bd4).long(A2, STAFF + 4 * block as u32);
            // The caller's D1 and D4, of its D0-D4/A0-A1 and return.
            let saved = place.stack.len() - 32;
            for (n, v) in [(1, 7 - block as u16), (4, STAFF_DELAY)] {
                let low = saved + 4 * n + 2;
                place.stack[low..low + 2].copy_from_slice(&v.to_be_bytes().map(Some));
            }
            place
        }
        Ending::StaffHeld { block } => place
            .word(1, 7 - block as u16)
            .word(4, STAFF_DELAY)
            .long(A2, STAFF + 4 * block as u32),
        _ => place,
    }
}

/// The place of one of the service mode's sleeps.
pub(super) fn service_place(task: &Task) -> Option<Place> {
    /// Where each palette's upload returns to.
    const UPLOADED: [u32; 4] = [0x48412, 0x48422, 0x48432, 0x48442];
    let screen = |resume| Place::at(resume).long(A1, TEXT_LAYER);
    let palette = |resume, ret| screen(resume).push_long(ret);
    // The scroll test calls the code it goes on with, over a table, which
    // never returns.
    let scroll = |place: Place| place.push_long(0x48dd6);
    Some(match *task {
        Task::ServiceInput(at) => match at {
            InputTest::Opened { .. } => return None,
            InputTest::Palette { palette, errors } => {
                let (from, to) = BOOT_PALETTES[palette as usize];
                Place::at(at.resume())
                    .long(A1, PALETTE)
                    .long(7, ram_errors_register(errors))
                    .push_low_word(to as u16)
                    .push_long(from)
                    .push_long(UPLOADED[palette as usize])
            }
            InputTest::PaletteAgain { palette, errors } => {
                let (from, to) = BOOT_PALETTES[palette as usize];
                Place::at(at.resume())
                    .long(A1, PALETTE)
                    .long(7, ram_errors_register(errors))
                    .word(1, to as u16)
                    .long(A0, from)
                    .push_long(UPLOADED[palette as usize])
            }
            InputTest::Loop { sound } => screen(at.resume()).word(7, sound as u16),
        },
        Task::ServiceMenu(at) => {
            let place = Place::at(at.resume());
            match at {
                Menu::Opened => return None,
                Menu::Shown { item } | Menu::Back { item } => place.word(7, item as u16),
                Menu::Hidden { item } => place.word(7, item as u16).word(2, 4 * item as u16),
                Menu::InTest { item } => place.or(0x487f6).word(7, item as u16),
            }
        }
        Task::ServiceItem(at) => match at {
            TestItem::Opened(_) => return None,
            TestItem::Still(_) => Place::at(at.resume()),
            TestItem::Characters => screen(at.resume()).or(0x48b04),
            TestItem::Sprites => screen(at.resume()),
            TestItem::Scroll(step) => scroll(match step {
                ScrollStep::ForegroundPalette => palette(at.resume(), 0x48e6a),
                ScrollStep::Ready => palette(at.resume(), 0x48e8c),
                ScrollStep::Loop => {
                    return Some(
                        scroll(screen(0x48ff0)).or_place(scroll(palette(0x490a2, 0x48fb6))),
                    )
                }
                ScrollStep::BackgroundNext => palette(at.resume(), 0x48f0c),
            }),
            TestItem::Outputs(step) => match step {
                OutputStep::ForegroundPalette => palette(at.resume(), 0x4916a),
                OutputStep::Ready => palette(at.resume(), 0x49174),
                OutputStep::Off { output } => {
                    screen(at.resume()).word(1, OUTPUT_BYTES * output as u16)
                }
                OutputStep::On { output } => {
                    screen(at.resume()).word(1, OUTPUT_BYTES * output as u16 + 4)
                }
            },
        },
        _ => return None,
    })
}

/// How far the output test's register goes for each output.
const OUTPUT_BYTES: u16 = 6;

/// The RAM test's result as the original's D7 has it: a word for each part
/// of the memory, the text layer's in the upper half.
pub(in crate::seam) fn ram_errors_register(errors: RamErrors) -> u32 {
    (errors.text as u32) << 16 | errors.work as u32
}

fn named(flows: Vec<Flow>) -> Vec<(String, At)> {
    let name = |f| (format!("{f:?}"), At(Task::Flow(f)));
    flows.into_iter().map(name).collect()
}

/// Every place the timing stages sleep.
pub fn timing_places(bus: &Bus) -> Vec<(String, At)> {
    let mut all = Vec::new();
    for stage in [TimingStage::First, TimingStage::Second] {
        let mut steps = vec![
            Timing::Palette,
            Timing::MeterReady,
            Timing::Broken,
            Timing::Posed,
            Timing::Counted,
            Timing::CountedOn,
            Timing::Missed,
            Timing::LaughedOut,
        ];
        steps.extend((0..4).map(|left| Timing::PromptGone { left }));
        steps.extend((0..5).map(|left| Timing::PromptShown { left }));
        steps.extend((0..=12).map(|next| Timing::Meter { next }));
        steps.extend(WIND_UPS.map(|next| Timing::WindUp { next }));
        for (first, count) in stage.breakings(bus) {
            steps.extend((0..=count).map(|done| Timing::Breaking {
                frame: first + timing::BREAKING_FRAME * (done as u32 + 1),
                left: count - done,
            }));
        }
        steps.extend((0..3).map(|laughed| Timing::Laugh { laughed }));
        for left in [0, 1, 14] {
            steps.extend([Timing::CheerDown { left }, Timing::CheerUp { left }]);
        }
        all.extend(steps.into_iter().map(|at| Flow::Timing(stage, at)));
    }
    named(all)
}

/// Every place the ending sleeps.
pub fn ending_places(bus: &Bus) -> Vec<(String, At)> {
    let mut all = vec![
        Ending::Dark,
        Ending::MessageDark,
        Ending::MessageHeld,
        Ending::MessageGone,
        Ending::StaffDark,
        Ending::StaffHeading,
        Ending::LastWords,
    ];
    for scene in 0..5 {
        for second in [false, true] {
            all.extend((0..10).map(|card| Ending::Scene {
                scene,
                second,
                card,
            }));
        }
    }
    let message = written(bus, 0x44d60, 5).into_iter();
    all.extend(message.map(|writer| Ending::Message { writer }));
    for block in 0..8 {
        all.push(Ending::StaffHeld { block });
        let names = bus.rl(STAFF + 4 * block as u32);
        let states = written(bus, names, STAFF_DELAY as u8).into_iter();
        all.extend(states.map(|writer| Ending::Staff { block, writer }));
    }
    named(all.into_iter().map(Flow::Ending).collect())
}

/// Every place the service mode sleeps, with its slot.
pub fn service_places() -> Vec<(u8, At)> {
    let mut all = Vec::new();
    for palette in 0..4 {
        for (work, text) in [(false, false), (true, false), (false, true), (true, true)] {
            let errors = RamErrors { work, text };
            all.push(Task::ServiceInput(InputTest::Palette { palette, errors }));
            all.push(Task::ServiceInput(InputTest::PaletteAgain {
                palette,
                errors,
            }));
        }
    }
    all.extend([0, 1, 0x7f, 0xff].map(|sound| Task::ServiceInput(InputTest::Loop { sound })));
    for item in 0..7 {
        let menu = [
            Menu::Shown { item },
            Menu::Hidden { item },
            Menu::InTest { item },
            Menu::Back { item },
        ];
        all.extend(menu.map(Task::ServiceMenu));
    }
    let mut items = vec![
        TestItem::Still(Test::Crosshatch),
        TestItem::Still(Test::ColourBars),
        TestItem::Still(Test::CharacterColours),
        TestItem::Characters,
        TestItem::Sprites,
        TestItem::Scroll(ScrollStep::ForegroundPalette),
        TestItem::Scroll(ScrollStep::Ready),
        TestItem::Scroll(ScrollStep::Loop),
        TestItem::Scroll(ScrollStep::BackgroundNext),
        TestItem::Outputs(OutputStep::ForegroundPalette),
        TestItem::Outputs(OutputStep::Ready),
    ];
    for output in 0..OUTPUT_COUNT {
        items.push(TestItem::Outputs(OutputStep::Off { output }));
        items.push(TestItem::Outputs(OutputStep::On { output }));
    }
    all.extend(items.into_iter().map(Task::ServiceItem));
    let slot = |task: &Task| match task {
        Task::ServiceInput(_) => 0,
        Task::ServiceMenu(_) => 1,
        _ => 2,
    };
    all.into_iter().map(|t| (slot(&t), At(t))).collect()
}

/// The service mode's tasks, by their slots and entries.
pub const SERVICE_ENTRIES: [(u8, u32); 9] = [
    (0, 0x483f8),
    (1, 0x48644),
    (2, 0x487f8),
    (2, 0x48858),
    (2, 0x488f8),
    (2, 0x48990),
    (2, 0x48b6a),
    (2, 0x48da4),
    (2, 0x490f8),
];

/// The players' structures.
pub const PLAYERS: [u32; 2] = [P1_STRUCT, P2_STRUCT];

impl At {
    /// Whether the breaking stage goes on.
    pub fn in_breaking_stage(&self) -> bool {
        matches!(self.0, Task::Flow(Flow::Breaking(..)))
    }
}
