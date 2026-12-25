//! The two sound-effect players (timer A, before the sequencer): each slot
//! plays a stream on the channels of its mask, with slides, noise and its
//! own copy of the patch load and the key-on.

use super::cost;
use super::layout::{
    global, patch, reg, rom, EffectRecord, EffectSlot, CHIP_ADDRESS, CHIP_DATA, EFFECT_SLOT_A,
    EFFECT_SLOT_B, LATCH, STACK_SPACE,
};
use super::levels::EFFECT_TABLES;
use super::{MusicBus, MusicCpu, RunsOff, INDIRECT_ACCESS};

/// The effect stream's opcodes (bytes below 0x80).
mod op {
    pub const COUNTDOWN: u8 = 0;
    pub const NOISE: u8 = 1;
    pub const OUTPUT: u8 = 2;
    pub const PATCH: u8 = 3;
    pub const JUMP: u8 = 4;
    pub const END: u8 = 5;
}

/// A stream byte above 0x80 is a note, 0x80 a rest, 0xff a new slide step.
const REST: u8 = 0x80;
const SLIDE_ONLY: u8 = 0xff;

impl MusicCpu {
    /// Both slots' ticks: slot A by `call` (an effect ending there returns
    /// to the slot-B check), then slot B by fall-through (its `ret`s are the
    /// routine's). An empty slot is skipped.
    ///
    /// ROM: audiocpu 0x0a9b..0x0ab9 (pass 2)
    pub(super) fn effects_tick(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::effects_tick::TEST_SLOT);
        if self.byte(EFFECT_SLOT_A + EffectSlot::MASK) != 0 {
            self.spend(bus, cost::effects_tick::SLOT_A);
            self.effect_tick(bus, EffectSlot(EFFECT_SLOT_A));
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::effects_tick::TEST_SLOT);
        if self.byte(EFFECT_SLOT_B + EffectSlot::MASK) != 0 {
            self.spend(bus, cost::NO_RETURN);
            self.effect_tick(bus, EffectSlot(EFFECT_SLOT_B));
        } else {
            self.spend(bus, cost::RETURN_IF);
        }
    }

    /// One slot's tick. A running countdown is decremented and every
    /// channel of the mask slides, then the noise frequency advances by its
    /// step when it has one; a zero countdown reads each channel's events
    /// instead. Channels run 7 down to 0 (the effect channel global), the
    /// mask rotating right per channel (eight rotations restore it). Spends
    /// through the `ret`; an effect's end abandons the loop.
    ///
    /// ROM: audiocpu 0x0ab9..0x0afe (pass 2)
    fn effect_tick(&mut self, bus: &mut impl MusicBus, slot: EffectSlot) {
        self.spend(bus, cost::effect_tick::READ_COUNT);
        let countdown = self.word(slot.at(EffectSlot::COUNTDOWN));
        if countdown == 0 {
            self.spend(bus, cost::effect_tick::TO_EVENTS);
            for k in 0..8u8 {
                let channel = 7 - k;
                self.spend(bus, cost::effect_tick::EACH_CHANNEL);
                self.set_byte(global::EFFECT_CHANNEL, channel);
                if self.byte(slot.at(EffectSlot::MASK)) & 1 != 0 {
                    self.spend(bus, cost::CALL);
                    if self.effect_events(bus, slot, slot.record(k), channel) {
                        return;
                    }
                } else {
                    self.spend(bus, cost::NO_CALL);
                }
                self.spend(bus, cost::effect_tick::NEXT_CHANNEL + cost::again(k < 7));
                self.update(slot.at(EffectSlot::MASK), |mask| mask.rotate_right(1));
            }
            self.spend(bus, cost::RETURN);
            return;
        }
        self.spend(bus, cost::effect_tick::COUNT);
        self.set_word(slot.at(EffectSlot::COUNTDOWN), countdown - 1);
        for k in 0..8u8 {
            let channel = 7 - k;
            self.spend(bus, cost::effect_tick::EACH_CHANNEL);
            self.set_byte(global::EFFECT_CHANNEL, channel);
            if self.byte(slot.at(EffectSlot::MASK)) & 1 != 0 {
                self.spend(bus, cost::CALL);
                self.slide(bus, slot.record(k), channel);
            } else {
                self.spend(bus, cost::NO_CALL);
            }
            self.spend(bus, cost::effect_tick::NEXT_CHANNEL + cost::again(k < 7));
            self.update(slot.at(EffectSlot::MASK), |mask| mask.rotate_right(1));
        }
        self.spend(bus, cost::effect_tick::TEST_NOISE);
        let step = self.byte(slot.at(EffectSlot::NOISE_STEP));
        if step == 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::effect_tick::STEP_NOISE);
        let noise = self.update(slot.at(EffectSlot::NOISE), |noise| noise.wrapping_add(step));
        self.chip_write(bus, reg::NOISE, 0x80 | (noise.rotate_right(3) & 0x1f));
        self.spend(bus, cost::RETURN);
    }

    /// One channel's slide step: the signed step added to note.fraction; a
    /// changed note re-keys it (without a key-off); then the key fraction
    /// register = the fraction.
    ///
    /// ROM: audiocpu 0x0afe..0x0b49 (pass 2)
    fn slide(&mut self, bus: &mut impl MusicBus, record: EffectRecord, channel: u8) {
        self.spend(bus, cost::slide::READ_STEP);
        let step = self.byte(record.at(EffectRecord::SLIDE));
        if step == 0 {
            self.spend(bus, cost::RETURN_IF);
            observe!(self.zero_slides += 1);
            observe!(self.zero_slide_commands |= command_bit(self.byte(global::LAST_COMMAND)));
            return;
        }
        self.spend(bus, cost::slide::READ_PITCH);
        let pitch = self.word(record.at(EffectRecord::NOTE));
        let step = if step & 0x80 != 0 {
            self.spend(bus, cost::slide::DOWNWARD);
            step as i8 as i16 as u16
        } else {
            self.spend(bus, cost::BRANCH);
            step as u16
        };
        self.spend(bus, cost::slide::ADD_STEP);
        let [note, fraction] = pitch.wrapping_add(step).to_be_bytes();
        self.set_byte(record.at(EffectRecord::FRACTION), fraction);
        if note != self.byte(record.at(EffectRecord::NOTE)) {
            self.spend(bus, cost::slide::NEW_NOTE);
            self.set_byte(record.at(EffectRecord::NOTE), note);
            self.effect_key_on(bus, record, channel);
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::slide::KEY_FRACTION);
        let fraction = self.byte(record.at(EffectRecord::FRACTION));
        self.chip_write(bus, reg::KEY_FRACTION + channel, fraction);
        self.spend(bus, cost::RETURN);
    }

    /// One channel's events: stream bytes until a note (then its slide
    /// step), a rest (then a discarded byte) or a new slide step alone.
    /// Bytes below 0x80 are opcodes, read in a loop. True when the effect
    /// ended. Spends the final `ret`.
    ///
    /// ROM: audiocpu 0x0b49..0x0b9f (pass 2)
    fn effect_events(
        &mut self,
        bus: &mut impl MusicBus,
        slot: EffectSlot,
        record: EffectRecord,
        channel: u8,
    ) -> bool {
        loop {
            self.spend(bus, cost::CALL);
            let event = self.effect_byte(bus, slot);
            self.spend(bus, cost::effect_events::TEST_OPCODE);
            if event & 0x80 == 0 {
                self.spend(bus, cost::CALL);
                self.table_jump(bus);
                if self.effect_opcode(bus, slot, record, channel, event) {
                    return true;
                }
                self.spend(bus, cost::effect_events::AFTER_OPCODE);
                continue;
            }
            self.spend(bus, cost::effect_events::TEST_SLIDE);
            if event == SLIDE_ONLY {
                self.spend(bus, cost::effect_events::SLIDE);
                let step = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_events::KEEP_SLIDE);
                self.set_byte(record.at(EffectRecord::SLIDE), step);
                return false;
            }
            self.spend(bus, cost::effect_events::TO_KEY_OFF);
            self.key_off(bus, channel);
            self.spend(bus, cost::effect_events::TEST_REST);
            if event == REST {
                self.spend(bus, cost::effect_events::REST);
                self.set_byte(record.at(EffectRecord::NOTE), 0);
                self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_events::REST_FRACTION);
                self.set_byte(record.at(EffectRecord::FRACTION), 0);
                self.set_byte(record.at(EffectRecord::SLIDE), 0);
                self.chip_write(bus, reg::KEY_FRACTION + channel, 0);
                self.spend(bus, cost::RETURN);
                return false;
            }
            // A note.
            self.spend(bus, cost::effect_events::NOTE);
            self.set_byte(record.at(EffectRecord::NOTE), event & 0x7f);
            let step = self.effect_byte(bus, slot);
            self.spend(bus, cost::effect_events::NOTE_FRACTION);
            self.set_byte(record.at(EffectRecord::SLIDE), step);
            self.set_byte(record.at(EffectRecord::FRACTION), 0);
            self.chip_write(bus, reg::KEY_FRACTION + channel, 0);
            self.spend(bus, cost::CALL);
            self.effect_load_patch(bus, record, channel);
            self.effect_key_on(bus, record, channel);
            return false;
        }
    }

    /// The effect opcodes (the caller spent the table jump): a countdown
    /// (0x00nn: its high byte is the opcode byte itself), the noise
    /// register and its step, the output bits, the next note's patch, a
    /// jump (count 0) or a loop `count` times, and the end: three pops, the
    /// ending flag set around the slot's stop, the `ret` to the slot-B check
    /// (slot A) or the interrupt (slot B). True when the effect ended.
    /// Opcode bytes 6-0x7f jump through code bytes in the original
    /// ([`RunsOff::EffectOpcode`]).
    ///
    /// ROM: audiocpu 0x0e62..0x0ebc (pass 2); audiocpu 0x0f5e..0x0fa0 (pass 2)
    fn effect_opcode(
        &mut self,
        bus: &mut impl MusicBus,
        slot: EffectSlot,
        record: EffectRecord,
        channel: u8,
        opcode: u8,
    ) -> bool {
        match opcode {
            op::COUNTDOWN => {
                // The high byte is stored before the stream read, which a
                // stream in RAM can see. The caller spends the `ret`.
                self.spend(bus, cost::effect_opcode::KEEP_COUNT_HIGH);
                self.set_byte(slot.at(EffectSlot::COUNTDOWN), opcode);
                let ticks = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::KEEP_VALUE);
                self.set_byte(slot.at(EffectSlot::COUNTDOWN + 1), ticks);
            }
            op::NOISE => {
                self.spend(bus, cost::CALL);
                let noise = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::TEST_NOISE);
                if noise != 0xff {
                    self.spend(bus, cost::effect_opcode::NOISE);
                    self.chip_write(bus, reg::NOISE, noise);
                    self.spend(bus, cost::effect_opcode::KEEP_NOISE);
                    self.set_byte(slot.at(EffectSlot::NOISE), (noise & 0x1f) << 3);
                } else {
                    self.spend(bus, cost::BRANCH);
                }
                self.spend(bus, cost::CALL);
                let step = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::KEEP_VALUE);
                self.set_byte(slot.at(EffectSlot::NOISE_STEP), step);
            }
            op::OUTPUT => {
                self.spend(bus, cost::CALL);
                let output = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::OUTPUT);
                let connect = self.update(record.at(EffectRecord::CONNECT), |connect| {
                    (connect & 0x3f) | output.rotate_right(2)
                });
                self.chip_write(bus, reg::CONNECT + channel, connect);
            }
            op::PATCH => {
                self.spend(bus, cost::CALL);
                let number = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::KEEP_VALUE);
                self.set_byte(record.at(EffectRecord::PATCH_NUMBER), number);
            }
            op::JUMP => {
                self.spend(bus, cost::CALL);
                let count = self.effect_byte(bus, slot);
                self.spend(bus, cost::effect_opcode::TEST_COUNT);
                let jump = if count == 0 {
                    self.spend(bus, cost::BRANCH);
                    true
                } else {
                    self.spend(bus, cost::effect_opcode::COUNT_LOOP);
                    let done = self.update(slot.at(EffectSlot::LOOP), |n| n.wrapping_add(1));
                    if done != count {
                        self.spend(bus, cost::BRANCH);
                        true
                    } else {
                        self.spend(bus, cost::effect_opcode::END_LOOP);
                        self.set_byte(slot.at(EffectSlot::LOOP), 0);
                        false
                    }
                };
                if jump {
                    self.spend(bus, cost::CALL);
                    let low = self.effect_byte(bus, slot);
                    self.spend(bus, cost::effect_opcode::READ_HIGH);
                    let high = self.effect_byte(bus, slot);
                    self.spend(bus, cost::effect_opcode::KEEP_STREAM);
                    self.set_word(slot.at(EffectSlot::STREAM), u16::from_be_bytes([high, low]));
                } else {
                    // The address skipped.
                    self.spend(bus, cost::effect_opcode::SKIP_ADDRESS);
                    let stream = self.word(slot.at(EffectSlot::STREAM)).wrapping_add(2);
                    self.set_word(slot.at(EffectSlot::STREAM), stream);
                }
            }
            op::END => {
                self.spend(bus, cost::effect_opcode::END);
                self.set_byte(global::EFFECT_ENDING, 1);
                self.spend(bus, cost::branch_if(slot.0 != EFFECT_SLOT_A) + cost::CALL);
                self.stop_effect(bus, slot);
                self.spend(bus, cost::effect_opcode::LEAVE_END);
                self.set_byte(global::EFFECT_ENDING, 0);
                return true;
            }
            _ => {
                self.runs_off(RunsOff::EffectOpcode);
                return true;
            }
        }
        false
    }

    /// The slot's next stream byte.
    ///
    /// ROM: audiocpu 0x0fa0..0x0fb0 (pass 2)
    fn effect_byte(&mut self, bus: &mut impl MusicBus, slot: EffectSlot) -> u8 {
        self.stream_byte(bus, slot.at(EffectSlot::STREAM), RunsOff::EffectStream)
    }

    /// The shared body of the two stream reads: the byte at the pointer at
    /// `pointer`, and the pointer advanced. The pointer reads the
    /// whole memory map: the ROM's streams are in ROM, but a pointer that
    /// runs on reads the latch and the chip's status as stream bytes, as
    /// the original does. A pointer into the stack's space would read the
    /// original's own return addresses, which the translation keeps on
    /// the Rust call stack: the original runs off its program (`in_stack`).
    pub(super) fn stream_byte(
        &mut self,
        bus: &mut impl MusicBus,
        pointer: u16,
        in_stack: RunsOff,
    ) -> u8 {
        self.spend(bus, cost::stream_byte::READ_POINTER);
        let at = self.word(pointer);
        if (STACK_SPACE..LATCH).contains(&at) {
            self.runs_off(in_stack);
        }
        let value = match at {
            LATCH => bus.latch(self.t + INDIRECT_ACCESS),
            CHIP_ADDRESS | CHIP_DATA => bus.status(self.t + INDIRECT_ACCESS),
            _ => self.byte(at),
        };
        self.spend(bus, cost::stream_byte::READ);
        self.set_word(pointer, at.wrapping_add(1));
        value
    }

    /// Load the record's patch into the channel: its pointer kept in the
    /// record; the LFO block, when the patch has one, written directly
    /// (without the copies the music keeps); the connection register = the
    /// record's output bits with the patch's feedback and connection, then
    /// PMS/AMS and the 20 operator registers. All writes direct. Spends its
    /// `ret`.
    ///
    /// ROM: audiocpu 0x0ebc..0x0f5e (pass 2)
    fn effect_load_patch(&mut self, bus: &mut impl MusicBus, record: EffectRecord, channel: u8) {
        self.spend(bus, cost::effect_load_patch::ENTER);
        let number = self.byte(record.at(EffectRecord::PATCH_NUMBER));
        let at = self
            .multiply(bus, number, rom::PATCH_SIZE)
            .wrapping_add(rom::PATCHES);
        self.spend(bus, cost::effect_load_patch::TEST_LFO);
        self.set_word(record.at(EffectRecord::PATCH), at);
        let flags = self.byte(at.wrapping_add(patch::FLAGS));
        if flags & patch::HAS_LFO != 0 {
            self.spend(bus, cost::effect_load_patch::WAVEFORM);
            self.chip_write(bus, reg::WAVEFORM, (flags >> 5) & 3);
            self.spend(bus, cost::effect_load_patch::LFO_VALUE);
            let frequency = self.byte(at.wrapping_add(patch::LFO));
            self.chip_write(bus, reg::LFO_FREQUENCY, frequency);
            self.spend(bus, cost::effect_load_patch::LFO_PHASE);
            let phase = self.byte(at.wrapping_add(patch::LFO + 1)) | 0x80;
            self.chip_write(bus, reg::LFO_DEPTH, phase);
            self.spend(bus, cost::effect_load_patch::LFO_VALUE);
            let amplitude = self.byte(at.wrapping_add(patch::LFO + 2));
            self.chip_write(bus, reg::LFO_DEPTH, amplitude);
        } else {
            self.spend(bus, cost::effect_load_patch::SKIP_LFO);
        }
        self.spend(bus, cost::effect_load_patch::CONNECT);
        let voice = self.byte(at.wrapping_add(patch::CONNECT)) & 0x3f;
        let connect = self.update(record.at(EffectRecord::CONNECT), |c| (c & 0xc0) | voice);
        self.chip_write(bus, reg::CONNECT + channel, connect);
        self.spend(bus, cost::effect_load_patch::PMS_AMS);
        let pms_ams = self.byte(at.wrapping_add(patch::PMS_AMS));
        self.chip_write(bus, reg::PMS_AMS + channel, pms_ams);
        self.spend(bus, cost::effect_load_patch::TO_OPERATORS);
        let mut register = reg::FIRST_OPERATOR + channel;
        for i in 0..reg::PATCH_OPERATORS {
            self.spend(bus, cost::effect_load_patch::WRITE_OPERATOR);
            let value = self.byte(at.wrapping_add(patch::OPERATORS + i as u16));
            self.chip_write(bus, register, value);
            self.spend(bus, cost::effect_load_patch::NEXT_REGISTER);
            register = register.wrapping_add(reg::OPERATOR_STEP);
            if i == 3 {
                // Past the total levels.
                self.spend(bus, cost::effect_load_patch::PAST_LEVELS);
                register = register.wrapping_add(reg::PAST_TOTAL_LEVELS);
            } else {
                self.spend(bus, cost::NO_CALL);
            }
            self.spend(
                bus,
                cost::effect_load_patch::NEXT_OPERATOR + cost::again(i < 19),
            );
        }
        self.spend(bus, cost::RETURN);
    }

    /// Key the record's note on: transposed by the patch and folded into
    /// 0x00..0x60 by octaves, the key code from the player's
    /// table, the four operator levels (the music's computation with direct
    /// writes and the player's copies of the tables), the key code
    /// register, key on with the patch's operators, and the LFO reset when
    /// the patch asks for it. No key fraction write. Spends its `ret`.
    ///
    /// **Quirk** (kept deliberately): the folded note replaces the
    /// record's, so each re-key of a slide transposes the note again.
    ///
    /// ROM: audiocpu 0x0b9f..0x0d62 (pass 2)
    pub(super) fn effect_key_on(
        &mut self,
        bus: &mut impl MusicBus,
        record: EffectRecord,
        channel: u8,
    ) {
        self.spend(bus, cost::effect_key_on::TRANSPOSE);
        let at = self.word(record.at(EffectRecord::PATCH));
        let note = self
            .byte(record.at(EffectRecord::NOTE))
            .wrapping_add(self.byte(at.wrapping_add(patch::TRANSPOSE)));
        let note = self.fold_into_range(bus, note);
        self.spend(bus, cost::effect_key_on::KEEP_NOTE);
        self.set_byte(record.at(EffectRecord::NOTE), note);
        let key_code = self.lookup(bus, rom::EFFECT_KEY_CODES, note);
        self.spend(bus, cost::effect_key_on::KEEP_KEY_CODE);
        self.set_byte(global::KEY_CODE, key_code);
        self.operator_levels(bus, at, EFFECT_TABLES);
        self.spend(bus, cost::effect_key_on::KEY_CODE);
        self.chip_write(bus, reg::KEY_CODE + channel, key_code);
        self.spend(bus, cost::effect_key_on::KEY_ON);
        let operators = self.byte(at.wrapping_add(patch::KEY_ON_MASK));
        self.chip_write(bus, reg::KEY_ON, channel | operators);
        self.spend(bus, cost::effect_key_on::TEST_LFO_RESET);
        if self.byte(at.wrapping_add(patch::FLAGS)) & patch::LFO_RESET == 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::effect_key_on::LFO_RESET);
        self.chip_write(bus, reg::LFO_RESET, 0x02);
        self.spend(bus, cost::effect_key_on::LFO_RUN);
        self.chip_write(bus, reg::LFO_RESET, 0x00);
        self.spend(bus, cost::RETURN);
    }

    /// A transposed note folded into 0x00..=0x60 by octaves: up from a
    /// negative value, down from one past 0x60.
    /// The music and the effects player each have a copy.
    pub(super) fn fold_into_range(&mut self, bus: &mut impl MusicBus, note: u8) -> u8 {
        let mut note = note;
        if (note as i8) < 0 {
            loop {
                self.spend(bus, cost::fold_into_range::OCTAVE_UP);
                note = note.wrapping_add(0x0c);
                if (note as i8) >= 0 {
                    return note;
                }
            }
        }
        loop {
            self.spend(bus, cost::fold_into_range::TEST_TOP);
            if note < 0x61 {
                self.spend(bus, cost::BRANCH);
                return note;
            }
            self.spend(bus, cost::fold_into_range::OCTAVE_DOWN);
            note -= 0x0c;
        }
    }
}

/// A command's bit in [`super::MusicObservations::zero_slide_commands`]:
/// none for the idle command.
#[cfg(feature = "projection")]
fn command_bit(command: u8) -> u64 {
    1u64.checked_shl(command.into()).unwrap_or(0)
}
