//! The music sequencer (timer A, after the effects): each tick counts
//! every channel's note down and reads its next events at zero: notes,
//! rests, ties, double speed and sixteen opcodes. Then the saved tune
//! keeps time silently when it should.

use super::cost;
use super::layout::{
    global, patch, reg, rom, Channel, EffectSlot, EFFECT_SLOT_A, EFFECT_SLOT_B, MUSIC_CHANNELS,
    SAVED_CHANNELS,
};
use super::levels::MUSIC_TABLES;
use super::{MusicBus, MusicCpu, RunsOff};

/// How an event read, a channel's tick or a tune's tick ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// Normally.
    Done,
    /// The tune ended (opcode 0xf), and with it its channels' tick:
    /// `audible` unless it was the saved tune, keeping time silently.
    TuneEnd { audible: bool },
    /// The tune ended inside a tie, and what follows a tune's end is done.
    /// The channels' tick goes on after this channel all the same.
    GoOnAt(Channel),
    /// Opcode 0xa: the program restarted (power-on, then the idle loop).
    Reboot,
}

/// Where the channels' tick goes on when the tune ended inside a tie and the
/// saved tune was resumed: past the eight channels.
const PAST_THE_CHANNELS: Channel = Channel(MUSIC_CHANNELS + 8 * Channel::SIZE);

/// An event's high nibble.
const OPCODE: u8 = 0x00;
const TIE: u8 = 0x20;
const DOUBLE_SPEED: u8 = 0x30;
/// A note event's low five bits are its pitch (0: a rest) and its top
/// three its length.
const PITCH: u8 = 0x1f;

/// What the event read does after an opcode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AfterOpcode {
    /// Read the next event.
    ReadOn,
    /// End: opcode 6 played a note.
    NotePlayed,
    /// End the tune (opcode 0xf).
    EndOfTune,
    /// Stop: opcode 0xa restarted the program.
    Restarted,
}

/// The sequencer's opcodes.
mod op {
    pub const LENGTH_UNIT: u8 = 0x0;
    pub const OPCODE_1: u8 = 0x1;
    pub const GATE: u8 = 0x2;
    pub const TRANSPOSE: u8 = 0x3;
    pub const OPCODE_4: u8 = 0x4;
    pub const FLAG: u8 = 0x5;
    pub const NOTE: u8 = 0x6;
    pub const PATCH: u8 = 0x7;
    pub const SKIP_8: u8 = 0x8;
    pub const OUTPUT: u8 = 0x9;
    pub const RESTART: u8 = 0xa;
    pub const SKIP_B: u8 = 0xb;
    pub const REPEAT_FIRST: u8 = 0xc;
    pub const REPEAT_LAST: u8 = 0xe;
}

impl MusicCpu {
    /// One sequencer tick: the tick count advanced, the ownership bits from
    /// both effect masks, the current tune's channels ticked; then, when
    /// the current tune lets the saved one keep time, the saved channels
    /// ticked silently. A tune's end inside the current channels runs its
    /// end routine and goes on to the saved channels' check; inside the
    /// saved channels, the tick ends with it.
    ///
    /// Returns true when opcode 0xa restarted the program: the CPU is then
    /// at the idle loop, with nothing of the handler left to run.
    ///
    /// ROM: audiocpu 0x0424..0x0453 (pass 2)
    pub(super) fn sequencer_tick(&mut self, bus: &mut impl MusicBus) -> bool {
        self.spend(bus, cost::sequencer_tick::ENTER);
        self.update(global::TICKS, |ticks| ticks.wrapping_add(1));
        let owned = self.byte(EFFECT_SLOT_A + EffectSlot::MASK)
            | self.byte(EFFECT_SLOT_B + EffectSlot::MASK);
        self.set_byte(global::OWNED, owned);
        if self.tick_tune(bus, MUSIC_CHANNELS) {
            return true;
        }
        self.spend(bus, cost::sequencer_tick::TEST_SAVED);
        self.set_byte(global::OWNED, 0);
        if self.byte(global::MUSIC) & global::SAVED_KEEPS_TIME == 0 {
            self.spend(bus, cost::RETURN_IF);
            return false;
        }
        self.spend(bus, cost::sequencer_tick::TO_SAVED);
        self.set_byte(global::SILENT, 1);
        if self.tick_tune(bus, SAVED_CHANNELS) {
            return true;
        }
        self.set_byte(global::SILENT, 0);
        false
    }

    /// Tick the eight channels from `base`, then run the end routine a
    /// tune's end left the loop for. True when the program restarted.
    fn tick_tune(&mut self, bus: &mut impl MusicBus, base: u16) -> bool {
        match self.tick_channels(bus, base) {
            Flow::TuneEnd { audible } => self.after_tune(bus, audible),
            Flow::Reboot => return true,
            Flow::Done | Flow::GoOnAt(_) => {}
        }
        false
    }

    /// Tick eight channels from `base` (spends its `ret`): each channel's
    /// tick counter advanced and, with a stream, its tick. A tune's end
    /// abandons the loop: the remaining channels, the loop tail and the
    /// silent flag's clear are skipped.
    ///
    /// ROM: audiocpu 0x0453..0x047c (pass 2)
    fn tick_channels(&mut self, bus: &mut impl MusicBus, base: u16) -> Flow {
        self.spend(bus, cost::tick_channels::ENTER);
        let mut channel = Channel(base);
        for index in 0..8u8 {
            self.spend(bus, cost::tick_channels::EACH_CHANNEL);
            self.set_byte(global::CHANNEL, index);
            self.update(channel.at(Channel::TICKS_SINCE_OPCODE_1), |n| {
                n.wrapping_add(1)
            });
            if self.has_stream(channel) {
                self.spend(bus, cost::CALL);
                match self.channel_tick(bus, channel) {
                    Flow::Done => {}
                    Flow::GoOnAt(at) => channel = at,
                    ended => return ended,
                }
            } else {
                self.spend(bus, cost::NO_CALL);
            }
            channel = channel.next();
            self.rotate_owned();
            self.spend(
                bus,
                cost::tick_channels::NEXT_CHANNEL + cost::again(index < 7),
            );
        }
        self.spend(bus, cost::tick_channels::LEAVE);
        self.set_byte(global::SILENT, 0);
        Flow::Done
    }

    /// A channel's tick: its count-down, twice on odd ticks in double speed
    /// (a tune cannot end in the first of the two, see [`Self::end_tune`]).
    ///
    /// ROM: audiocpu 0x047c..0x048c (pass 2)
    fn channel_tick(&mut self, bus: &mut impl MusicBus, channel: Channel) -> Flow {
        self.spend(bus, cost::channel_tick::TEST_DOUBLE);
        if self.byte(channel.at(Channel::FLAGS)) & Channel::DOUBLE_SPEED == 0 {
            self.spend(bus, cost::BRANCH);
        } else {
            self.spend(bus, cost::channel_tick::TEST_ODD);
            if self.byte(global::TICKS) & 1 == 0 {
                self.spend(bus, cost::BRANCH);
            } else {
                self.spend(bus, cost::channel_tick::COUNT_TWICE);
                match self.count_down(bus, channel, true) {
                    Flow::Done => {}
                    // The second count-down is of the channel the tune's end
                    // left.
                    Flow::GoOnAt(at) => {
                        return match self.count_down(bus, at, false) {
                            Flow::Done => Flow::GoOnAt(at),
                            ended => ended,
                        };
                    }
                    ended => return ended,
                }
            }
        }
        self.count_down(bus, channel, false)
    }

    /// Count the note down; at zero, read the next events (spends the
    /// `ret`). `extra` for the first of double speed's two.
    ///
    /// ROM: audiocpu 0x048c..0x04a7 (pass 2)
    fn count_down(&mut self, bus: &mut impl MusicBus, channel: Channel, extra: bool) -> Flow {
        self.spend(bus, cost::count_down::READ);
        let ticks = self.word(channel.at(Channel::COUNTDOWN));
        if ticks == 0 {
            self.spend(bus, cost::BRANCH);
            return self.next_events(bus, channel, extra);
        }
        self.spend(bus, cost::count_down::COUNT);
        self.set_word(channel.at(Channel::COUNTDOWN), ticks - 1);
        self.gate(bus, channel);
        self.spend(bus, cost::count_down::TEST_ZERO);
        if ticks - 1 != 0 {
            self.spend(bus, cost::RETURN_IF);
            return Flow::Done;
        }
        self.spend(bus, cost::count_down::TO_EVENTS);
        self.next_events(bus, channel, extra)
    }

    /// The gate ends the sound before the note's length: on its last tick
    /// the channel is keyed off (unless a tie is pending, or the tune is
    /// silent).
    ///
    /// ROM: audiocpu 0x04a7..0x04ce (pass 2)
    fn gate(&mut self, bus: &mut impl MusicBus, channel: Channel) {
        self.spend(bus, cost::gate::TEST_TIE);
        if self.byte(channel.at(Channel::TIE)) & Channel::TIE_COUNT != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::gate::READ);
        let ticks = self.word(channel.at(Channel::GATE));
        if ticks == 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::gate::COUNT);
        self.set_word(channel.at(Channel::GATE), ticks - 1);
        if ticks - 1 != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::gate::TEST_SILENT);
        if self.byte(global::SILENT) != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::gate::TO_KEY_OFF);
        let index = self.byte(global::CHANNEL) & 7;
        self.music_key_off(bus, index);
    }

    /// The channel's next stream byte.
    ///
    /// ROM: audiocpu 0x0a1a..0x0a2a (pass 2)
    fn channel_byte(&mut self, bus: &mut impl MusicBus, channel: Channel) -> u8 {
        self.stream_byte(bus, channel.at(Channel::STREAM), RunsOff::TuneStream)
    }

    /// Double speed cleared, then the events read.
    ///
    /// ROM: audiocpu 0x04ce..0x04d2 (pass 2)
    fn next_events(&mut self, bus: &mut impl MusicBus, channel: Channel, extra: bool) -> Flow {
        self.spend(bus, cost::next_events::CLEAR_DOUBLE);
        self.update(channel.at(Channel::FLAGS), |f| f & !Channel::DOUBLE_SPEED);
        self.read_events(bus, channel, extra)
    }

    /// Read events until a note or rest is set (spends the final `ret`), or
    /// until opcode 0xf ends the tune. The count of a tie read on the way is
    /// put back after the note it ties, the last tie's first.
    ///
    /// ROM: audiocpu 0x04d2..0x0508 (pass 2)
    fn read_events(&mut self, bus: &mut impl MusicBus, channel: Channel, extra: bool) -> Flow {
        let mut ties = Vec::new();
        loop {
            self.spend(bus, cost::CALL);
            let event = self.channel_byte(bus, channel);
            self.spend(bus, cost::read_events::TEST_OPCODE);
            match event & 0xf0 {
                OPCODE => {
                    self.spend(bus, cost::CALL);
                    match self.opcode(bus, channel, event) {
                        AfterOpcode::ReadOn => self.spend(bus, cost::JUMP),
                        AfterOpcode::NotePlayed => {
                            self.put_ties_back(bus, channel, ties);
                            return Flow::Done;
                        }
                        AfterOpcode::EndOfTune => {
                            return self.end_tune(bus, channel, ties, extra);
                        }
                        AfterOpcode::Restarted => return Flow::Reboot,
                    }
                }
                TIE => {
                    self.spend(bus, cost::read_events::TIE);
                    self.set_byte(channel.at(Channel::TIE), 0);
                    ties.push(event & Channel::TIE_COUNT);
                }
                DOUBLE_SPEED => {
                    self.spend(bus, cost::read_events::DOUBLE_SPEED);
                    self.update(channel.at(Channel::FLAGS), |f| f | Channel::DOUBLE_SPEED);
                }
                _ => {
                    // A note or rest; a pending tie counts down.
                    self.spend(bus, cost::read_events::TEST_TIE);
                    let tie = self.byte(channel.at(Channel::TIE)) & Channel::TIE_COUNT;
                    if tie != 0 {
                        self.spend(bus, cost::read_events::COUNT_TIE);
                        self.set_byte(channel.at(Channel::TIE), tie - 1);
                    } else {
                        self.spend(bus, cost::BRANCH);
                    }
                    self.spend(bus, cost::read_events::LOAD_LENGTHS);
                    self.note_event(bus, channel, event, rom::LENGTHS);
                    self.put_ties_back(bus, channel, ties);
                    return Flow::Done;
                }
            }
        }
    }

    /// The counts of the ties a read met, put back in the channel's record.
    fn put_ties_back(&mut self, bus: &mut impl MusicBus, channel: Channel, ties: Vec<u8>) {
        for count in ties.into_iter().rev() {
            self.spend(bus, cost::read_events::PUT_TIE_BACK);
            self.set_byte(channel.at(Channel::TIE), count);
        }
    }

    /// A note or rest `event`, its length from the table at `lengths`
    /// (spends the final `ret`). A note is transposed by the channel and
    /// the patch, folded into range and keyed on, unless a tie holds the
    /// sound or the tune is silent; a rest keys off on the same terms.
    ///
    /// ROM: audiocpu 0x0508..0x0551 (pass 2)
    fn note_event(&mut self, bus: &mut impl MusicBus, channel: Channel, event: u8, lengths: u16) {
        self.spend(bus, cost::note_event::ENTER);
        self.set_duration(bus, channel, event, lengths);
        self.spend(bus, cost::note_event::TEST_REST);
        let pitch = event & PITCH;
        if pitch == 0 {
            self.spend(bus, cost::note_event::REST);
            self.set_byte(channel.at(Channel::NOTE), 0);
            if self.byte(global::SILENT) != 0 {
                self.spend(bus, cost::RETURN_IF);
                return;
            }
            self.spend(bus, cost::note_event::TEST_TIE);
            if self.byte(channel.at(Channel::TIE)) & Channel::TIE_COUNT != 0 {
                self.spend(bus, cost::RETURN_IF);
                return;
            }
            self.spend(bus, cost::note_event::TO_KEY_OFF);
            let index = self.byte(global::CHANNEL) & 7;
            self.music_key_off(bus, index);
            return;
        }
        self.spend(bus, cost::note_event::TRANSPOSE);
        let at = self.word(channel.at(Channel::PATCH));
        let note = pitch
            .wrapping_add(self.byte(channel.at(Channel::TRANSPOSE)))
            .wrapping_add(self.byte(at.wrapping_add(patch::TRANSPOSE)));
        let note = self.fold_into_range(bus, note);
        self.spend(bus, cost::note_event::KEEP_NOTE);
        self.set_byte(channel.at(Channel::NOTE), note);
        if self.byte(global::SILENT) != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::note_event::TEST_TIE);
        if self.byte(channel.at(Channel::TIE)) & Channel::TIE_COUNT != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::NO_RETURN);
        self.key_on(bus, channel);
    }

    /// The note's duration (the length unit x the length table's entry for
    /// the event's top three bits) and, with no tie pending, its gate: none
    /// for a rest, else the duration x the gate percentage / 255.
    ///
    /// ROM: audiocpu 0x0801..0x0861 (pass 2)
    fn set_duration(&mut self, bus: &mut impl MusicBus, channel: Channel, event: u8, lengths: u16) {
        self.spend(bus, cost::set_duration::LENGTH_INDEX);
        let length = self.lookup(bus, lengths, (event >> 5) & 7);
        self.spend(bus, cost::set_duration::TO_DURATION);
        let unit = self.byte(channel.at(Channel::LENGTH_UNIT));
        let duration = self.multiply(bus, unit, length);
        self.spend(bus, cost::set_duration::KEEP_DURATION);
        self.set_word(channel.at(Channel::COUNTDOWN), duration);
        if self.byte(channel.at(Channel::TIE)) & Channel::TIE_COUNT != 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::set_duration::TEST_REST);
        if event & PITCH == 0 {
            self.spend(bus, cost::set_duration::NO_GATE);
            self.set_word(channel.at(Channel::GATE), 0);
            return;
        }
        self.spend(bus, cost::set_duration::TO_DIVIDE);
        let (whole, remainder) = self.divide(bus, duration, 0x00ff);
        self.spend(bus, cost::CALL);
        let fraction = self.fraction(bus, remainder, 0x00ff);
        self.spend(bus, cost::set_duration::TO_WHOLE);
        let percent = self.byte(channel.at(Channel::GATE_PERCENT));
        let mut gate = self.multiply(bus, whole as u8, percent);
        self.spend(bus, cost::set_duration::TEST_FRACTION);
        if fraction != 0 {
            self.spend(bus, cost::set_duration::TO_PART);
            let part = self.multiply(bus, percent, fraction);
            self.spend(bus, cost::set_duration::ADD_PART);
            gate = gate.wrapping_add(part >> 8);
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::set_duration::KEEP_GATE);
        self.set_word(channel.at(Channel::GATE), gate);
    }

    /// An opcode (the caller spent `call 0x0861`), through the table at
    /// 0x0863. Returns what the event read does next.
    ///
    /// ROM: audiocpu 0x0861..0x08e4 (pass 2); audiocpu 0x0968..0x09e7 (pass 2)
    fn opcode(&mut self, bus: &mut impl MusicBus, channel: Channel, opcode: u8) -> AfterOpcode {
        self.spend(bus, cost::opcode::ENTER);
        self.table_jump(bus);
        match opcode {
            op::LENGTH_UNIT..=op::OPCODE_4 => {
                // A value for the channel.
                self.spend(bus, cost::CALL);
                let value = self.channel_byte(bus, channel);
                let field = match opcode {
                    op::LENGTH_UNIT => Channel::LENGTH_UNIT,
                    op::OPCODE_1 => Channel::OPCODE_1,
                    op::GATE => Channel::GATE_PERCENT,
                    op::TRANSPOSE => Channel::TRANSPOSE,
                    _ => Channel::OPCODE_4,
                };
                self.set_byte(channel.at(field), value);
                if opcode == op::OPCODE_1 {
                    self.spend(bus, cost::opcode::KEEP_OPCODE_1);
                    self.set_byte(channel.at(Channel::TICKS_SINCE_OPCODE_1), 0);
                } else {
                    self.spend(bus, cost::opcode::KEEP_VALUE);
                }
            }
            op::FLAG => {
                self.spend(bus, cost::CALL);
                let on = self.channel_byte(bus, channel) != 0;
                self.spend(bus, cost::opcode::TEST_VALUE);
                self.spend(
                    bus,
                    if on {
                        cost::opcode::SET_FLAG
                    } else {
                        cost::opcode::CLEAR_FLAG
                    },
                );
                self.update(channel.at(Channel::FLAGS), |f| {
                    if on {
                        f | Channel::OPCODE_5
                    } else {
                        f & !Channel::OPCODE_5
                    }
                });
            }
            op::NOTE => {
                // The next byte is a note, with the second length table;
                // this ends the event read.
                self.spend(bus, cost::opcode::TO_NOTE);
                let event = self.channel_byte(bus, channel);
                self.spend(bus, cost::opcode::PLAY_NOTE);
                self.note_event(bus, channel, event, rom::OPCODE_6_LENGTHS);
                return AfterOpcode::NotePlayed;
            }
            op::PATCH => {
                // Select a patch, and load it unless the tune is silent.
                self.spend(bus, cost::CALL);
                let number = self.channel_byte(bus, channel);
                self.spend(bus, cost::opcode::KEEP_PATCH);
                self.set_byte(channel.at(Channel::PATCH_NUMBER), number);
                if self.byte(global::SILENT) != 0 {
                    self.spend(bus, cost::RETURN_IF);
                } else {
                    self.spend(bus, cost::opcode::TO_PATCH);
                    let at = self
                        .multiply(bus, number, rom::PATCH_SIZE)
                        .wrapping_add(rom::PATCHES);
                    self.spend(bus, cost::opcode::KEEP_PATCH_ADDRESS);
                    self.set_word(channel.at(Channel::PATCH), at);
                    self.load_patch(bus, channel, at);
                }
            }
            op::SKIP_8 | op::SKIP_B => {
                // A byte skipped.
                self.spend(bus, cost::CALL);
                self.channel_byte(bus, channel);
                self.spend(bus, cost::RETURN);
            }
            op::OUTPUT => {
                // The output bits (register 0x20's top two).
                self.spend(bus, cost::CALL);
                let output = self.channel_byte(bus, channel).rotate_right(2);
                self.spend(bus, cost::opcode::OUTPUT);
                let connect = self.update(channel.at(Channel::CONNECT), |c| (c & 0x3f) | output);
                let register = self.byte(global::CHANNEL).wrapping_add(reg::CONNECT);
                self.music_write(bus, register, connect);
                self.spend(bus, cost::RETURN);
            }
            op::REPEAT_FIRST..=op::REPEAT_LAST => {
                // Jump back `count` times through the repeat's counter, then
                // go on; a count of 0 jumps always.
                let counter = channel.at(Channel::REPEATS + (opcode - op::REPEAT_FIRST) as u16);
                self.spend(bus, cost::CALL);
                let count = self.channel_byte(bus, channel);
                self.spend(bus, cost::opcode::TEST_VALUE);
                let mut jump = true;
                if count == 0 {
                    self.spend(bus, cost::BRANCH);
                } else {
                    self.spend(bus, cost::opcode::COUNT_REPEAT);
                    let done = self.update(counter, |n| n.wrapping_add(1));
                    if count.wrapping_add(1) == done {
                        self.spend(bus, cost::opcode::END_REPEAT);
                        self.set_byte(counter, 0);
                        jump = false;
                    } else {
                        self.spend(bus, cost::BRANCH);
                    }
                }
                if jump {
                    // The following little-endian address.
                    self.spend(bus, cost::CALL);
                    let low = self.channel_byte(bus, channel);
                    self.spend(bus, cost::opcode::READ_HIGH);
                    let high = self.channel_byte(bus, channel);
                    self.spend(bus, cost::opcode::KEEP_STREAM);
                    self.set_word(channel.at(Channel::STREAM), u16::from_be_bytes([high, low]));
                } else {
                    // The address skipped.
                    self.spend(bus, cost::opcode::SKIP_ADDRESS);
                    let stream = self.word(channel.at(Channel::STREAM)).wrapping_add(2);
                    self.set_word(channel.at(Channel::STREAM), stream);
                }
            }
            op::RESTART => {
                // **Quirk** (kept deliberately): the table's entry is 0x0000,
                // so the program restarts in the middle of a tick, whose rest
                // is abandoned.
                self.power_on(bus);
                return AfterOpcode::Restarted;
            }
            _ => return AfterOpcode::EndOfTune,
        }
        AfterOpcode::ReadOn
    }

    /// Opcode 0xf, the end of the tune. The rest of its channels are not
    /// ticked, and the saved tune is resumed, or, when it was the saved tune
    /// keeping time silently that ended, discarded ([`Self::after_tune`]).
    ///
    /// **Quirk** (kept deliberately): the original leaves its loop over the
    /// channels by dropping a fixed number of return addresses, right only
    /// when the opcode is read by itself.
    ///
    /// - Inside a tie, what follows a tune's end is done at once, the last
    ///   tie's count is lost, and the channels' tick goes on: after the
    ///   channel the resumed tune's own loop left, past all eight, or after
    ///   the same channel when the saved tune was discarded. The counts of
    ///   the ties before it are put back there.
    /// - In the first count-down of double speed, the original returns to an
    ///   address no call made ([`RunsOff::TuneEnd`]).
    ///
    /// ROM: audiocpu 0x09e7..0x09f8 (pass 2)
    fn end_tune(
        &mut self,
        bus: &mut impl MusicBus,
        channel: Channel,
        mut ties: Vec<u8>,
        extra: bool,
    ) -> Flow {
        self.spend(bus, cost::end_tune::TEST_SILENT);
        let in_tie = ties.pop().is_some();
        if extra && !in_tie {
            self.runs_off(RunsOff::TuneEnd);
            return Flow::Done;
        }
        let audible = self.byte(global::SILENT) == 0;
        if audible {
            self.spend(bus, cost::JUMP);
        } else {
            self.spend(bus, cost::end_tune::SAVED_TUNE);
            self.set_byte(global::SILENT, 0);
        }
        if !in_tie {
            return Flow::TuneEnd { audible };
        }
        self.after_tune(bus, audible);
        let at = if audible { PAST_THE_CHANNELS } else { channel };
        self.put_ties_back(bus, at, ties);
        Flow::GoOnAt(at)
    }

    /// What follows a tune's end: the saved tune resumed after the audible
    /// one's, discarded after its own.
    fn after_tune(&mut self, bus: &mut impl MusicBus, audible: bool) {
        if audible {
            self.resume_saved(bus);
        } else {
            self.discard_saved(bus);
        }
    }

    /// Write the patch at `at` to the current channel: its LFO block when
    /// it has one (each value kept in the LFO copies), then its voice.
    ///
    /// ROM: audiocpu 0x08e4..0x0924 (pass 2)
    pub(super) fn load_patch(&mut self, bus: &mut impl MusicBus, channel: Channel, at: u16) {
        self.spend(bus, cost::load_patch::TEST_LFO);
        let flags = self.byte(at.wrapping_add(patch::FLAGS));
        if flags & patch::HAS_LFO != 0 {
            self.spend(bus, cost::load_patch::WAVEFORM);
            let waveform = (flags >> 5) & 3;
            self.set_byte(global::LFO, waveform);
            self.music_write(bus, reg::WAVEFORM, waveform);
            self.spend(bus, cost::load_patch::LFO_VALUE);
            let frequency = self.byte(at.wrapping_add(patch::LFO));
            self.set_byte(global::LFO + 1, frequency);
            self.music_write(bus, reg::LFO_FREQUENCY, frequency);
            self.spend(bus, cost::load_patch::LFO_PHASE);
            let phase = self.byte(at.wrapping_add(patch::LFO + 1)) | 0x80;
            self.set_byte(global::LFO + 2, phase);
            self.music_write(bus, reg::LFO_DEPTH, phase);
            self.spend(bus, cost::load_patch::LFO_VALUE);
            let amplitude = self.byte(at.wrapping_add(patch::LFO + 2));
            self.set_byte(global::LFO + 3, amplitude);
            self.music_write(bus, reg::LFO_DEPTH, amplitude);
        } else {
            self.spend(bus, cost::load_patch::SKIP_LFO);
        }
        self.load_voice(bus, channel, at);
    }

    /// The patch's voice: the connection register (the channel's output
    /// bits with the patch's feedback and connection), PMS/AMS, then the 20
    /// operator registers. The music's return enters here, without the LFO
    /// block. Spends the `ret`.
    ///
    /// ROM: audiocpu 0x0924..0x0968 (pass 2)
    pub(super) fn load_voice(&mut self, bus: &mut impl MusicBus, channel: Channel, at: u16) {
        self.spend(bus, cost::load_voice::CONNECT);
        let index = self.byte(global::CHANNEL);
        let voice = self.byte(at.wrapping_add(patch::CONNECT));
        let connect = self.update(channel.at(Channel::CONNECT), |c| (c & 0xc0) | voice);
        self.music_write(bus, index.wrapping_add(reg::CONNECT), connect);
        self.spend(bus, cost::load_voice::PMS_AMS);
        let pms_ams = self.byte(at.wrapping_add(patch::PMS_AMS));
        self.music_write(bus, index.wrapping_add(reg::PMS_AMS), pms_ams);
        self.spend(bus, cost::load_voice::TO_OPERATORS);
        let mut register = index.wrapping_add(reg::FIRST_OPERATOR);
        for i in 0..reg::PATCH_OPERATORS {
            self.spend(bus, cost::load_voice::WRITE_OPERATOR);
            let value = self.byte(at.wrapping_add(patch::OPERATORS + i as u16));
            self.music_write(bus, register, value);
            self.spend(bus, cost::load_voice::NEXT_REGISTER);
            register = register.wrapping_add(reg::OPERATOR_STEP);
            if register & 0xf0 == reg::TOTAL_LEVEL {
                self.spend(bus, cost::load_voice::PAST_LEVELS);
                register = register.wrapping_add(reg::PAST_TOTAL_LEVELS);
            } else {
                self.spend(bus, cost::NO_CALL);
            }
            self.spend(bus, cost::load_voice::NEXT_OPERATOR + cost::again(i < 19));
        }
        self.spend(bus, cost::RETURN);
    }

    /// Key on the channel's note: its key code, the operator levels, the
    /// key code and a zero key fraction, key on with the patch's
    /// operators, and the LFO reset when the patch asks for it (spends the
    /// `ret`).
    ///
    /// ROM: audiocpu 0x0551..0x059b (pass 2)
    pub(super) fn key_on(&mut self, bus: &mut impl MusicBus, channel: Channel) {
        self.spend(bus, cost::key_on::ENTER);
        let note = self.byte(channel.at(Channel::NOTE));
        let key_code = self.lookup(bus, rom::KEY_CODES, note);
        self.spend(bus, cost::key_on::KEEP_KEY_CODE);
        self.set_byte(global::KEY_CODE, key_code);
        let at = self.word(channel.at(Channel::PATCH));
        self.operator_levels(bus, at, MUSIC_TABLES);
        self.spend(bus, cost::key_on::KEY_CODE);
        let index = self.byte(global::CHANNEL);
        self.music_write(bus, index.wrapping_add(reg::KEY_CODE), key_code);
        self.spend(bus, cost::key_on::KEY_FRACTION);
        self.music_write(bus, index.wrapping_add(reg::KEY_FRACTION), 0);
        self.spend(bus, cost::key_on::KEY_ON);
        let operators = self.byte(at.wrapping_add(patch::KEY_ON_MASK));
        self.music_write(bus, reg::KEY_ON, index | operators);
        self.spend(bus, cost::key_on::TEST_LFO_RESET);
        if self.byte(at.wrapping_add(patch::FLAGS)) & patch::LFO_RESET == 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::key_on::LFO_RESET);
        self.music_write(bus, reg::LFO_RESET, 0x02);
        self.spend(bus, cost::key_on::LFO_RUN);
        self.music_write(bus, reg::LFO_RESET, 0x00);
        self.spend(bus, cost::RETURN);
    }
}
