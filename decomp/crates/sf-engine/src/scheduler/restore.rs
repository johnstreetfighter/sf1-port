//! Where a recording's tasks stand: read from the slots, the stacks and the
//! saved registers in a dump of its work RAM.

use super::layout::SLOT_COUNT;
use super::state::address::{SLOT_TABLE, SLOT_SIZE};
use super::state::Mode;
use super::Scheduler;
use crate::display::screens::{Screen, WIPE_COLUMNS};
use crate::flow::{Flow, RankingReturn};
use crate::inputs::coins::CoinSlot;
use crate::inputs::random::Random;
use crate::inputs::state::coin_slot_address;
use crate::state::address::WORK_BASE;
use crate::state::GameState;
use crate::tasks::Task;

impl Scheduler {
    /// Decode the task positions of a fixture's work RAM (0xff8000-based).
    pub fn from_fixture(work: &[u8]) -> Result<Self, String> {
        let untranslated = |slot: u8, resume: u32| {
            Err(format!(
                "task slot {slot} resumes at {resume:#07x}, not translated"
            ))
        };
        let rl = |a: u32| -> u32 {
            let i = (a - WORK_BASE) as usize;
            u32::from_be_bytes([work[i], work[i + 1], work[i + 2], work[i + 3]])
        };
        let rw = |a: u32| -> u16 {
            let i = (a - WORK_BASE) as usize;
            u16::from_be_bytes([work[i], work[i + 1]])
        };
        let game = GameState::load(work);
        let mut tasks = [None; SLOT_COUNT as usize];
        for k in 0..SLOT_COUNT {
            let slot = SLOT_TABLE + k as u32 * SLOT_SIZE;
            let state = work[(slot - WORK_BASE) as usize];
            if state == 0 {
                continue;
            }
            if state != 8 {
                return Err(format!(
                    "task slot {k} is in state {state:#x}, not sleeping"
                ));
            }
            let usp = rl(slot + 8);
            // The sleep wrapper's movem saved D0-D7/A0-A6 (60 bytes); above
            // them the return into the sleep helper, then into the body.
            if rl(usp + 60) != 0x3b5a8 {
                return Err(format!("task slot {k} sleeps outside the sleep helpers"));
            }
            let resume = rl(usp + 64);
            let task = match (k, resume) {
                (0, 0x3f7ac) => Task::Timer,
                (1, 0x3ea3e) => Task::Flow(Flow::RoundStart),
                (1, 0x3eafa) => Task::Flow(Flow::FightLoop),
                (1, 0x3eb28) => Task::Flow(Flow::KoStart),
                (1, 0x3eb62) => Task::Flow(Flow::KoSettle),
                (1, 0x3ec0e) => Task::Flow(Flow::Victory),
                (1, 0x3ec2a) => Task::Flow(Flow::AwaitResult),
                (1, 0x3e59c) => Task::Flow(Flow::StageStart),
                (1, 0x3ea0e) => Task::Flow(Flow::FightShown { left: rw(usp + 68) }),
                (1, 0x3ea30) => Task::Flow(Flow::Intro),
                (1, 0x422e0) => match rl(usp + 68) {
                    0x3e5c2 => Task::Flow(Flow::AwaitCountryScreen),
                    0x3e6ea => Task::Flow(Flow::AwaitOpponentIntro),
                    0x3e6fa => Task::Flow(Flow::AwaitAnnounce { new_opponent: true }),
                    0x3e78c => Task::Flow(Flow::AwaitAnnounce {
                        new_opponent: false,
                    }),
                    0x3ec58 => Task::Flow(Flow::AwaitWipe),
                    0x3ee70 | 0x3eea2 => Task::Flow(Flow::AwaitWinScreen { versus: true }),
                    0x3ee7a | 0x3eeac => Task::Flow(Flow::AwaitMatchWipe { versus: true }),
                    0x3ef68 => Task::Flow(Flow::AwaitWinScreen { versus: false }),
                    0x3ef72 => Task::Flow(Flow::AwaitMatchWipe { versus: false }),
                    0x423fc => Task::Flow(Flow::ChallengerWipe),
                    caller => {
                        return Err(format!(
                            "task slot 1 sleeps in 0x422dc/0x422e0 with caller {caller:#07x}"
                        ))
                    }
                },
                (1, 0x423de) => Task::Flow(Flow::ChallengerHold1),
                (1, 0x423f4) => Task::Flow(Flow::ChallengerHold2),
                (1, 0x42552 | 0x42584) => {
                    let caller = rl(usp + 74);
                    let ret = match caller {
                        0x3eec2 => RankingReturn::VersusCarry,
                        0x3ef1e | 0x3ef50 => RankingReturn::CpuMatchLose,
                        0x3f2e0 => RankingReturn::GameOverP1,
                        0x3f2f0 => RankingReturn::GameOverP2,
                        _ => {
                            return Err(format!(
                                "task slot 1 sleeps in {resume:#07x} with caller {caller:#07x}"
                            ))
                        }
                    };
                    if resume == 0x42552 {
                        Task::Flow(Flow::NameEntryPalette { ret })
                    } else {
                        Task::Flow(Flow::NameEntryLoop { ret })
                    }
                }
                (1, 0x4275c) => {
                    let caller = rl(usp + 68);
                    let ret = match caller {
                        0x3ce54 => RankingReturn::Attract,
                        0x4267a => match rl(usp + 72) {
                            0x3eec2 => RankingReturn::VersusCarry,
                            0x3ef1e | 0x3ef50 => RankingReturn::CpuMatchLose,
                            0x3f2e0 => RankingReturn::GameOverP1,
                            0x3f2f0 => RankingReturn::GameOverP2,
                            ret => {
                                return Err(format!(
                                    "task slot 1 sleeps in 0x4275c/0x4267a with caller {ret:#07x}"
                                ))
                            }
                        },
                        _ => {
                            return Err(format!(
                                "task slot 1 sleeps in 0x4275c with caller {caller:#07x}"
                            ))
                        }
                    };
                    Task::Flow(Flow::RankingMarked { ret })
                }
                (1, 0x3ccec) => Task::Flow(Flow::AttractStart),
                (1, 0x3cd50) => {
                    let (d1, d2, d3, a2) = (rw(usp + 6), rw(usp + 10), rw(usp + 14), rl(usp + 40));
                    if d1 >= 10 || d1.wrapping_add(d2) != 9 || d3 != (d1 << 3) || a2 != 0x3cde0 {
                        return Err(format!(
                            "task slot 1 at 0x3cd50 has invalid loop registers D1={d1} D2={d2} D3={d3:#x} A2={a2:#07x}"
                        ));
                    }
                    Task::Flow(Flow::AttractScroll { step: d1 })
                }
                (1, 0x3cd86) => {
                    let (d1, d2, d3, a2) = (rw(usp + 6), rw(usp + 10), rw(usp + 14), rl(usp + 40));
                    if d1 >= 3 || d1.wrapping_add(d2) != 2 || d3 != (d1 << 3) || a2 != 0x3cdc8 {
                        return Err(format!(
                            "task slot 1 at 0x3cd86 has invalid loop registers D1={d1} D2={d2} D3={d3:#x} A2={a2:#07x}"
                        ));
                    }
                    Task::Flow(Flow::AttractTitleBlock { index: d1 })
                }
                (1, 0x3cda8) => Task::Flow(Flow::AttractLogoHold),
                (1, 0x3b588) => {
                    let caller = rl(usp + 68);
                    if caller != 0x3cdb8 {
                        return Err(format!(
                            "task slot 1 sleeps in 0x3b582/0x3b588 with caller {caller:#07x}, not 0x3cdb8"
                        ));
                    }
                    Task::Flow(Flow::AttractWait300 {
                        second_sleep: false,
                    })
                }
                (1, 0x3cdb8) => Task::Flow(Flow::AttractWait300 { second_sleep: true }),
                (1, 0x42736) => {
                    let caller = rl(usp + 68);
                    if caller != 0x3ce54 {
                        return Err(format!(
                            "task slot 1 sleeps in 0x4268c/0x42736 with caller {caller:#07x}, not 0x3ce54"
                        ));
                    }
                    Task::Flow(Flow::AttractRanking)
                }
                (1, 0x3dfce) => Task::Flow(Flow::StartScreen),
                (1, 0x3e0e6) => Task::Flow(Flow::CountrySelectArm),
                (1, 0x3e110) => Task::Flow(Flow::CountrySelectLoop { first: true }),
                (1, 0x3e13a) => Task::Flow(Flow::CountrySelectLoop { first: false }),
                (1, 0x3e252) => Task::Flow(Flow::CountrySelect4Arm),
                (1, 0x3e27c) => Task::Flow(Flow::CountrySelect4Loop {
                    first: true,
                    column: 0,
                    row: 0,
                }),
                (1, 0x3e32c) => Task::Flow(Flow::CountrySelect4Loop {
                    first: false,
                    column: rw(usp + 26),
                    row: rw(usp + 30),
                }),
                (1, 0x3f04c) => Task::Flow(Flow::ContinuePalette1),
                (1, 0x3f066) => Task::Flow(Flow::ContinuePalette2),
                (1, 0x3f162) => Task::Flow(Flow::ContinueLoop),
                (1, 0x3f172) => Task::Flow(Flow::ContinueAccept),
                (1, 0x436e6) => {
                    let caller = rl(usp + 68);
                    match caller {
                        0x3e5d6 => Task::Flow(Flow::DemoCountryPalette),
                        0x3eeec => Task::Flow(Flow::VersusCarryCountryPalette),
                        0x3f1b2 => Task::Flow(Flow::ContinueCountryPalette),
                        _ => {
                            return Err(format!(
                                "task slot 1 sleeps in 0x436b8/0x436e6 with caller {caller:#07x}"
                            ))
                        }
                    }
                }
                (1, 0x43776) => {
                    let caller = rl(usp + 68);
                    match caller {
                        0x3e704 => Task::Flow(Flow::DemoStagePalette),
                        0x3eee6 => Task::Flow(Flow::VersusCarryStagePalette),
                        0x3f1b8 => Task::Flow(Flow::ContinueStagePalette),
                        _ => {
                            return Err(format!(
                                "task slot 1 sleeps in 0x43748/0x43776 with caller {caller:#07x}"
                            ))
                        }
                    }
                }
                (1, 0x3f26a) => Task::Flow(Flow::GameOverAwaitEvent),
                (2, 0x3f7d6) => Task::Screen(Screen::Poll),
                (2, 0x3f87c) => Task::Screen(Screen::TravelMapSpawn {
                    plane: rl(usp + 36),
                }),
                (2, 0x3f890) => Task::Screen(Screen::TravelMapLoop),
                (2, 0x3f8a0) => Task::Screen(Screen::TravelMapEnd),
                (2, 0x436e6) => {
                    let caller = rl(usp + 68);
                    if caller != 0x3f93c {
                        return Err(format!(
                            "task slot 2 sleeps in 0x436b8/0x436e6 with caller {caller:#07x}, not 0x3f93c"
                        ));
                    }
                    Task::Screen(Screen::CountryIntro {
                        entry: rl(usp + 36),
                        stage: 0,
                    })
                }
                (2, 0x3f95e) => Task::Screen(Screen::CountryIntro {
                    entry: rl(usp + 36),
                    stage: 1,
                }),
                (2, 0x3f964) => Task::Screen(Screen::CountryIntro {
                    entry: rl(usp + 36),
                    stage: 2,
                }),
                (2, 0x3fa46) => Task::Screen(Screen::VersusIntro { stage: 0 }),
                (2, 0x3fa4c) => Task::Screen(Screen::VersusIntro { stage: 1 }),
                (2, 0x43776) => match rl(usp + 68) {
                    0x3fa52 => Task::Screen(Screen::VersusIntro { stage: 2 }),
                    0x3fafa | 0x3fb28 => Task::Screen(Screen::OpponentIntro { stage: 0 }),
                    caller => {
                        return Err(format!(
                            "task slot 2 sleeps in 0x43748/0x43776 with caller {caller:#07x}"
                        ))
                    }
                },
                (2, 0x3fb2e) => Task::Screen(Screen::OpponentIntro { stage: 1 }),
                (2, 0x3fb34) => Task::Screen(Screen::OpponentIntro { stage: 2 }),
                (2, 0x3fbc2) => Task::Screen(Screen::AnnounceCleared),
                (2, 0x3fbf8) => Task::Screen(Screen::AnnounceHeld),
                (2, 0x3fc28) => Task::Screen(Screen::Wipe {
                    // D3's low word counts the columns after this one;
                    // D2 is still at this one, D4 the tile.
                    column: WIPE_COLUMNS - rw(usp + 14),
                    cell: rw(usp + 10).wrapping_sub(2),
                    tile: rw(usp + 18),
                    announce: true,
                }),
                (2, 0x3fc48) => Task::Screen(Screen::AnnounceSound { last: false }),
                (2, 0x3fc58) => Task::Screen(Screen::AnnounceSound { last: true }),
                (2, 0x3ffae) => Task::Screen(Screen::GameOverHeld),
                (3, 0x3f3a2) => {
                    let known = match game.system.mode {
                        Mode::Attract => game.watch.prompt.is_some(),
                        Mode::Game => game.watch.join.is_some(),
                        Mode::Service => true,
                    };
                    if !known {
                        return Err("task slot 3's saved place is not translated".into());
                    }
                    Task::Watch {
                        count: rw(usp + 8 + 2),
                    }
                }
                (7, 0x48270) => Task::Random(Random::Pass),
                (7, 0x4819e) => Task::Random(Random::Coins),
                (7, 0x481e8) => Task::Random(Random::ServiceDebounce),
                (7, 0x48212) => Task::Random(Random::ServiceCooldown),
                (7, 0x4824e) => Task::Random(Random::AttractStarted),
                (7, 0x48344) => {
                    let caller = rl(usp + 68);
                    let (d1, d2, a1) = (rw(usp + 6), rw(usp + 10), rl(usp + 36));
                    let expected_d2 = match d1 {
                        3 => 0x0001,
                        2 => 0x0002,
                        1 => 0x0100,
                        0 => 0x0200,
                        _ => 0,
                    };
                    // The loop counts D1 down from the first slot's 3.
                    let slot = CoinSlot(3u16.wrapping_sub(d1) as u8);
                    if caller != 0x48262
                        || d1 > 3
                        || d2 != expected_d2
                        || a1 != coin_slot_address(slot.0.into())
                    {
                        return Err(format!(
                            "task slot 7 at 0x48344 has invalid pulse frame caller={caller:#07x} D1={d1} D2={d2:#06x} A1={a1:#08x}"
                        ));
                    }
                    Task::Random(Random::Pulse { slot })
                }
                (1, _) => {
                    let Some(at) = Flow::saved_after_country(resume, &Saved { work, usp }) else {
                        return untranslated(k, resume);
                    };
                    Task::Flow(at)
                }
                _ => return untranslated(k, resume),
            };
            tasks[k as usize] = Some(task);
        }
        Ok(Scheduler { tasks })
    }
}

/// What a sleeping task has saved in the original's memory: its registers,
/// and what is on its stack above the sleep's return address.
pub(crate) struct Saved<'a> {
    work: &'a [u8],
    usp: u32,
}

impl Saved<'_> {
    const PUSHED: u32 = 68;

    fn word(&self, offset: u32) -> u16 {
        let i = (self.usp + offset - WORK_BASE) as usize;
        self.work
            .get(i..i + 2)
            .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
    }

    fn long(&self, offset: u32) -> u32 {
        (self.word(offset) as u32) << 16 | self.word(offset + 2) as u32
    }

    /// The low word of a data register.
    pub(crate) fn d(&self, n: u32) -> u16 {
        self.word(4 * n + 2)
    }

    /// An address register.
    pub(crate) fn a(&self, n: u32) -> u32 {
        self.long(32 + 4 * n)
    }

    /// A word or a long the task has pushed, `offset` bytes up.
    pub(crate) fn pushed_word(&self, offset: u32) -> u16 {
        self.word(Self::PUSHED + offset)
    }

    pub(crate) fn pushed_long(&self, offset: u32) -> u32 {
        self.long(Self::PUSHED + offset)
    }
}
