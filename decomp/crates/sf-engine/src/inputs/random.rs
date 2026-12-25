//! Slot 7's task: the random state, the coins, the service switch, the
//! attract mode's start on a credit, and the coin counters, over and over.
//! One round takes 7 frames when nothing happens.

use super::coins::{credits_full, service_credit, CoinSlot};
use super::layout::START_SCREEN_ENTRY;
use super::outputs::{coin_control_off, COINS_ON};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::flow::state::GameMode;
use crate::scheduler::state::Mode;
use crate::scheduler::Scheduler;
use crate::tasks::{Io, Yield};

/// The system port's service switch (active low).
const SERVICE_OFF: u16 = 0x04;
/// What each byte's step adds to the running sum.
const INCREMENTS: [u8; 8] = [3, 3, 5, 7, 9, 11, 13, 15];

/// The frames the task sleeps: after a step of the random state, while the
/// service switch settles, after its credit, for a coin counter's pulse,
/// and at the end of a round.
const STEP_SLEEP: u8 = 1;
const SERVICE_DEBOUNCE: u8 = 6;
const SERVICE_COOLDOWN: u8 = 30;
const COUNTER_PULSE: u8 = 6;
const ROUND_SLEEP: u8 = 6;
/// The frame the start screen's task gets before the round goes on.
const START_SLEEP: u8 = 1;

/// The slots of the attract mode's screen events and of the game flow.
const SCREEN_SLOT: u8 = 2;
const FLOW_SLOT: u8 = 1;

/// Where slot 7's task goes on after its sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Random {
    /// 0x48270: a new round, from the random state's step.
    Pass,
    /// 0x4819e: the coins, a frame after the step.
    Coins,
    /// 0x481e8: the service switch has had time to settle.
    ServiceDebounce,
    /// 0x48212: the service credit's cooldown is over.
    ServiceCooldown,
    /// 0x4824e: the start screen's task has started.
    AttractStarted,
    /// 0x48344: this slot's coin counter's pulse ends.
    Pulse { slot: CoinSlot },
}

impl crate::canonical::Canonical for CoinSlot {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        self.0.encode(out);
    }
}

crate::canonical::canonical_enum!(Random, "Random.v2";
    Pass => 0,
    Coins => 1,
    ServiceDebounce => 2,
    ServiceCooldown => 3,
    AttractStarted => 4,
    Pulse { slot } => 5,
);

/// Step the random state: each byte takes the running sum of the bytes
/// before it, itself and its increment. The sum starts from a player's
/// input byte (active low), so the players' inputs are what makes it
/// random: player 1's against the CPU, player 2's in every other mode.
///
/// ROM: maincpu 0x4813e..0x4819e (pass 2)
pub(crate) fn step_random(bus: &mut Bus) {
    let player = if bus.game.play.mode == GameMode::P1VsCpu {
        PlayerId::P1
    } else {
        PlayerId::P2
    };
    let mut sum = !bus.input_byte(bus.player(player).stick);
    for (byte, increment) in bus.game.inputs.random.0.iter_mut().zip(INCREMENTS) {
        sum = sum.wrapping_add(*byte).wrapping_add(increment);
        *byte = sum;
    }
}

/// Whether a credit in the attract mode starts the start screen. If so the
/// difficulty is set back to its DIP setting.
///
/// ROM: maincpu 0x48212..0x4822e (pass 2)
pub(crate) fn credit_starts(bus: &mut Bus) -> bool {
    let starts = bus.game.system.mode == Mode::Attract && bus.game.inputs.credits.number() != 0;
    if starts {
        bus.game.settings.difficulty = bus.game.settings.difficulty_switch;
    }
    starts
}

impl Random {
    /// Run the task from where it stands to its next sleep.
    ///
    /// ROM: maincpu 0x4819e..0x481f4 (pass 2); maincpu 0x4820c..0x48212 (pass 2)
    pub(crate) fn run(&mut self, scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Yield {
        let service_pressed = io.system & SERVICE_OFF == 0;
        match *self {
            Random::Pass => {
                step_random(bus);
                self.sleep(STEP_SLEEP, Random::Coins)
            }
            Random::Coins => {
                for slot in CoinSlot::all() {
                    slot.count_coin(bus);
                }
                if credits_full(bus) {
                    coin_control_off(bus, COINS_ON);
                } else if service_pressed {
                    return self.sleep(SERVICE_DEBOUNCE, Random::ServiceDebounce);
                }
                self.start_on_credit(scheduler, bus)
            }
            Random::ServiceDebounce if service_pressed => {
                service_credit(bus);
                self.sleep(SERVICE_COOLDOWN, Random::ServiceCooldown)
            }
            Random::ServiceDebounce | Random::ServiceCooldown => {
                self.start_on_credit(scheduler, bus)
            }
            Random::AttractStarted => self.pulse_counters(bus, Some(CoinSlot::FIRST)),
            Random::Pulse { slot } => {
                slot.end_counter_pulse(bus);
                self.pulse_counters(bus, slot.next())
            }
        }
    }

    fn sleep(&mut self, frames: u8, then: Random) -> Yield {
        *self = then;
        Yield::Sleep(frames)
    }

    /// In the attract mode, a credit replaces the attract's tasks with the
    /// start screen's. Then the coin counters.
    ///
    /// ROM: maincpu 0x4822e..0x4824e (pass 2)
    fn start_on_credit(&mut self, scheduler: &mut Scheduler, bus: &mut Bus) -> Yield {
        if credit_starts(bus) {
            scheduler.kill(bus, SCREEN_SLOT);
            scheduler.spawn(bus, FLOW_SLOT, START_SCREEN_ENTRY);
            return self.sleep(START_SLEEP, Random::AttractStarted);
        }
        self.pulse_counters(bus, Some(CoinSlot::FIRST))
    }

    /// Pulse the coin counters owed a pulse, one at a time, from the slot
    /// `from` on; past the last the round ends.
    ///
    /// ROM: maincpu 0x4824e..0x48274 (pass 2)
    fn pulse_counters(&mut self, bus: &mut Bus, from: Option<CoinSlot>) -> Yield {
        let mut next = from;
        while let Some(slot) = next {
            if slot.start_counter_pulse(bus) {
                return self.sleep(COUNTER_PULSE, Random::Pulse { slot });
            }
            next = slot.next();
        }
        self.sleep(ROUND_SLEEP, Random::Pass)
    }
}
