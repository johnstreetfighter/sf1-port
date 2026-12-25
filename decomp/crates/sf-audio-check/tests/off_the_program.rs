//! The game's own music commands never take the music program off its code
//! ([`RunsOff`]): each tune and effect to its end or round its loop, and
//! each command given while each other one plays. Needs the ROM set only.
//!
//! The music program is run a timer interrupt at a time without the chip's
//! sound, which it never hears: the chip gives it only its timers.

use std::collections::BTreeSet;
use std::path::Path;

use sf_audio::music::{Handled, MusicBus, MusicCpu, RunsOff};

const PROGRAM: &str = "../../tools/reference/local/roms/sf/sf-02.7k";
/// The latch when there is no command.
const IDLE: u8 = 0xff;
/// The commands behind the ROM's command table. A command with bit 7 set is
/// the voice's, which the music program ignores.
const COMMANDS: std::ops::Range<u8> = 0x00..0x40;
/// Timer A's interrupts in a second: (0x400 - 0x358) * 64 clocks each.
const TICKS_PER_SECOND: u32 = 3_579_545 / ((0x400 - 0x358) * 64);

/// The latch, and a chip whose timers have both run out.
struct Latch(u8);

impl MusicBus for Latch {
    fn status(&mut self, _t: u64) -> u8 {
        3
    }
    fn write(&mut self, _t: u64, _port: u8, _data: u8) {}
    fn latch(&mut self, _t: u64) -> u8 {
        self.0
    }
    fn take_nmi(&mut self, _t: u64) -> Option<u64> {
        None
    }
}

struct Music {
    cpu: MusicCpu,
}

impl Music {
    fn power_on(rom: &[u8]) -> Self {
        let mut cpu = MusicCpu::new(rom.to_vec(), vec![0; 0x800]);
        cpu.power_on(&mut Latch(IDLE));
        Music { cpu }
    }

    /// Give `command`, and play for `seconds`.
    fn play(&mut self, command: u8, seconds: u32) {
        self.tick(command);
        self.tick(IDLE);
        for _ in 0..seconds * TICKS_PER_SECOND {
            self.tick(IDLE);
        }
    }

    fn tick(&mut self, latch: u8) {
        let mut bus = Latch(latch);
        if self.cpu.interrupt(&mut bus) != Handled::Restarted {
            self.cpu.reti(&mut bus);
        }
    }
}

fn program() -> Option<Vec<u8>> {
    let rom = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(PROGRAM)).ok();
    if rom.is_none() {
        eprintln!("skipping: no ROM set");
    }
    rom
}

#[test]
fn every_tune_and_effect_stays_in_the_program_to_its_end() {
    let Some(rom) = program() else { return };
    // The longest, the name entry's tune 0x38, takes 96 seconds.
    for command in COMMANDS {
        let mut music = Music::power_on(&rom);
        music.play(command, 120);
        assert!(
            music.cpu.ran_off.is_empty(),
            "command {command:#04x}: {:?}",
            music.cpu.ran_off
        );
    }
}

#[test]
fn every_command_during_every_other_stays_in_the_program() {
    let Some(rom) = program() else { return };
    for first in COMMANDS {
        for second in COMMANDS {
            let mut music = Music::power_on(&rom);
            music.play(first, 1);
            music.play(second, 4);
            let ran_off = &music.cpu.ran_off;
            assert!(
                ran_off.is_empty(),
                "{second:#04x} during {first:#04x}: {ran_off:?}"
            );
        }
    }
}

/// The check can fail: commands past the table's end, which the game never
/// sends, do run off.
#[test]
fn commands_past_the_table_run_off_the_program() {
    let Some(rom) = program() else { return };
    let mut found = BTreeSet::new();
    for command in COMMANDS.end..0x80 {
        let mut music = Music::power_on(&rom);
        music.play(command, 4);
        for &at in &music.cpu.ran_off {
            println!("command {command:#04x}: {at}");
            found.insert(at);
        }
    }
    assert!(found.contains(&RunsOff::EffectOpcode), "{found:?}");
}
