//! The command intake (timer B): new commands from the latch start tunes
//! and effects or run the special commands; the stops; the saved tune.

use super::cost;
use super::layout::{
    global, reg, rom, Channel, EffectSlot, CHANNELS, EFFECT_SLOT_A, EFFECT_SLOT_B,
    EFFECT_SLOT_CLEAR, MUSIC_CHANNELS, SAVED_CHANNELS, TUNE_CLEAR, TUNE_COPY,
};
use super::{MusicBus, MusicCpu, RunsOff, ABSOLUTE_ACCESS};

/// A command table entry with this high byte is a special command.
const SPECIAL: u8 = 0xff;
/// The latch's idle value: commands with bit 7 set are ignored, but this
/// one is taken as the last command, so the same command can come again.
const IDLE: u8 = 0xff;
/// A header's bit 7: an effect, not a tune.
const EFFECT: u8 = 0x80;
/// An effect header's bit 6: slot B.
const SLOT_B: u8 = 0x40;
const PRIORITY: u8 = 0x0f;

impl MusicCpu {
    /// Take a new command from the latch. A command equal to the last one
    /// is ignored, and so is one with bit 7 set, except the idle value 0xff,
    /// which is only recorded. Otherwise its table entry is a special
    /// command, an effect's header, or a tune's: a tune of equal or higher
    /// priority than the current one replaces it (a higher one saves the
    /// current tune first), every channel no effect owns is silenced, and
    /// a lower one goes into the saved slot when it ranks there.
    ///
    /// ROM: audiocpu 0x019d..0x0228 (pass 2)
    pub(super) fn take_command(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::take_command::READ_LAST);
        let command = bus.latch(self.t + ABSOLUTE_ACCESS);
        self.spend(bus, cost::take_command::READ_LATCH);
        if command == self.byte(global::LAST_COMMAND) {
            if command != IDLE {
                observe!(self.repeated_cmd_ignores += 1);
            }
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::take_command::TEST_NUMBER);
        if command & 0x80 != 0 {
            self.spend(bus, cost::take_command::TEST_IDLE);
            if command != IDLE {
                self.spend(bus, cost::RETURN_IF);
                return;
            }
            self.spend(bus, cost::take_command::RECORD_IDLE);
            self.set_byte(global::LAST_COMMAND, command);
            return;
        }
        self.spend(bus, cost::take_command::RECORD);
        self.set_byte(global::LAST_COMMAND, command);
        let offset = command.wrapping_add(command);
        self.spend(bus, cost::take_command::look_up(offset));
        let entry = self.word_le(rom::COMMANDS.wrapping_add(offset as u16));
        self.spend(bus, cost::take_command::TEST_SPECIAL);
        if (entry >> 8) as u8 == SPECIAL {
            self.special_command(bus, entry as u8);
            return;
        }
        let header = self.byte(entry);
        self.spend(bus, cost::take_command::TEST_EFFECT);
        if header & EFFECT != 0 {
            self.start_effect(bus, entry, header);
            return;
        }
        self.spend(bus, cost::take_command::COMPARE_PRIORITY);
        let priority = header & PRIORITY;
        let current = self.byte(global::MUSIC);
        let current_priority = current & PRIORITY;
        if current_priority != priority {
            self.spend(bus, cost::NO_BRANCH);
            let outranks = current_priority < priority;
            #[cfg(feature = "projection")]
            let outranks = outranks != self.fault.swap_priority_comparison;
            if outranks {
                // The new tune outranks the current one, which is saved.
                observe!(self.tune_higher_priority_saves += 1);
                self.spend(bus, cost::take_command::SAVE_CURRENT);
                self.set_byte(global::SAVED, current);
                #[cfg(feature = "projection")]
                let copied = if self.fault.drop_saved_copy {
                    0
                } else {
                    TUNE_COPY
                };
                #[cfg(not(feature = "projection"))]
                let copied = TUNE_COPY;
                self.copy(MUSIC_CHANNELS, SAVED_CHANNELS, copied);
            } else {
                // Into the saved slot, if it ranks there.
                self.spend(bus, cost::take_command::READ_SAVED);
                let saved_priority = self.byte(global::SAVED) & PRIORITY;
                if saved_priority == priority {
                    self.spend(bus, cost::BRANCH);
                } else {
                    self.spend(bus, cost::NO_BRANCH);
                    if saved_priority > priority {
                        self.spend(bus, cost::RETURN_IF);
                        return;
                    }
                    self.spend(bus, cost::NO_RETURN);
                }
                observe!(self.tune_lower_priority_saved_loads += 1);
                self.spend(bus, cost::take_command::LOAD_SAVED);
                self.set_byte(global::SAVED, header);
                self.load_channels(bus, SAVED_CHANNELS, entry);
                return;
            }
        } else {
            observe!(self.tune_equal_priority += 1);
            self.spend(bus, cost::BRANCH);
        }
        // 0x01f8
        self.spend(bus, cost::take_command::LOAD_CURRENT);
        self.set_byte(global::MUSIC, header);
        self.load_channels(bus, MUSIC_CHANNELS, entry);
        // 0x0202: silence every channel no effect owns.
        self.spend(bus, cost::take_command::READ_OWNED);
        let mut owned = self.byte(EFFECT_SLOT_A + EffectSlot::MASK)
            | self.byte(EFFECT_SLOT_B + EffectSlot::MASK);
        for channel in 0..CHANNELS {
            self.spend(bus, cost::take_command::TEST_OWNED);
            if owned & 0x80 == 0 {
                self.spend(bus, cost::take_command::SILENCE);
                self.mute(bus, channel);
                self.spend(bus, cost::CALL);
                self.key_off(bus, channel);
            } else {
                self.spend(bus, cost::BRANCH);
            }
            owned = owned.rotate_left(1);
            self.spend(
                bus,
                cost::take_command::NEXT_CHANNEL + cost::again(channel < 7),
            );
        }
        self.spend(bus, cost::RETURN);
    }

    /// The eight channels from `base` loaded from the tune at `header`:
    /// each one's stream pointer (little-endian pairs after the header
    /// byte), the rest of its record cleared.
    ///
    /// ROM: audiocpu 0x0228..0x0240 (pass 2)
    fn load_channels(&mut self, bus: &mut impl MusicBus, base: u16, header: u16) {
        self.spend(bus, cost::load_channels::ENTER);
        for (k, channel) in Channel::all(base) {
            let stream = self.word_le(header.wrapping_add(1 + 2 * k as u16));
            self.set_word(channel.at(Channel::STREAM), stream);
            self.fill(channel.at(Channel::COUNTDOWN), Channel::SIZE - 2, 0);
            self.spend(bus, cost::load_channels::LOAD_STREAM);
            self.spend(bus, cost::load_channels::CLEAR_RECORD);
            self.spend(bus, cost::load_channels::NEXT_CHANNEL + cost::again(k < 7));
        }
        self.spend(bus, cost::RETURN);
    }

    /// A special command (`which`, the entry's low byte), through the jump
    /// table at 0x02a7. The handler's `ret` returns to the
    /// interrupt, so the intake ends with it. This ROM's command table
    /// selects specials 0 (command 0x00), 1 (0x0c, 0x0e, 0x15, 0x1a,
    /// 0x1d-0x1f, 0x23-0x27) and 4 (0x35, 0x3d, 0x3f); 2, 3, 5 and 6 are
    /// otherwise reached as calls and from opcode 0xf.
    ///
    /// ROM: audiocpu 0x02a5..0x02bb (pass 2)
    fn special_command(&mut self, bus: &mut impl MusicBus, which: u8) {
        self.spend(bus, cost::special_command::ENTER);
        self.table_jump(bus);
        let (a, b) = (EffectSlot(EFFECT_SLOT_A), EffectSlot(EFFECT_SLOT_B));
        match which {
            0 => {
                // Stop everything: the music, then both effect slots.
                self.spend(bus, cost::CALL);
                self.stop_music(bus);
                self.spend(bus, cost::CALL);
                self.stop_effect(bus, b);
                self.stop_effect(bus, a);
            }
            1 => {
                // Stop both effect slots.
                self.spend(bus, cost::CALL);
                self.stop_effect(bus, b);
                self.stop_effect(bus, a);
            }
            2 => self.stop_effect(bus, a),
            3 => self.stop_effect(bus, b),
            4 => self.stop_music(bus),
            5 => self.resume_saved(bus),
            6 => self.discard_saved(bus),
            _ => self.runs_off(RunsOff::SpecialCommand),
        }
    }

    /// Stop one effect slot: its priority cleared; the noise register
    /// cleared when the slot played channel 7 (mask bit 0); the music
    /// restored on every channel the slot owned that the other slot does
    /// not (`kept` = ~mask | the other mask); the slot cleared. Spends
    /// through its `ret`.
    ///
    /// **Quirk** (kept deliberately): for an empty slot `kept` is the other
    /// mask alone, so stopping it restores every free channel.
    ///
    /// ROM: audiocpu 0x02bb..0x032b (pass 2)
    pub(super) fn stop_effect(&mut self, bus: &mut impl MusicBus, slot: EffectSlot) {
        self.spend(bus, cost::stop_effect::ENTER);
        self.set_byte(slot.priority(), 0);
        let mask = self.byte(slot.at(EffectSlot::MASK));
        if mask & 1 != 0 {
            self.spend(bus, cost::stop_effect::CLEAR_NOISE);
            self.chip_write(bus, reg::NOISE, 0x00);
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::stop_effect::TEST_EMPTY);
        let released = if mask == 0 {
            self.spend(bus, cost::BRANCH);
            0
        } else {
            self.spend(bus, cost::stop_effect::INVERT_MASK);
            !mask
        };
        self.spend(bus, cost::stop_effect::TO_RESTORE);
        let kept = released | self.byte(slot.other().at(EffectSlot::MASK));
        self.set_byte(global::OWNED, kept);
        self.restore_music(bus, kept);
        self.spend(bus, cost::stop_effect::CLEAR_SLOT);
        self.fill(slot.0, EFFECT_SLOT_CLEAR, 0);
    }

    /// The music back on every channel whose bit of `kept` is clear (bit 7
    /// for channel 0, rotated per channel; the ownership bits rotate in
    /// step): a channel without a stream is muted (unless an effect is
    /// ending by itself) and keyed off; one with a stream is muted, keyed
    /// off, its patch's voice rewritten (without the LFO block) and its
    /// note keyed on again. Then the four LFO registers are rewritten from
    /// their copies. Spends through its `ret`.
    ///
    /// ROM: audiocpu 0x032b..0x03a4 (pass 2)
    pub(super) fn restore_music(&mut self, bus: &mut impl MusicBus, kept: u8) {
        self.spend(bus, cost::restore_music::ENTER);
        let mut kept = kept;
        for (index, channel) in Channel::all(MUSIC_CHANNELS) {
            self.spend(bus, cost::restore_music::EACH_CHANNEL);
            self.set_byte(global::CHANNEL, index);
            if kept & 0x80 != 0 {
                self.spend(bus, cost::BRANCH);
            } else {
                self.spend(bus, cost::restore_music::TEST_STREAM);
                if !self.has_stream(channel) {
                    self.spend(bus, cost::restore_music::WITHOUT_STREAM);
                    if self.byte(global::EFFECT_ENDING) == 0 {
                        self.spend(bus, cost::CALL);
                        self.mute(bus, index);
                    } else {
                        self.spend(bus, cost::NO_CALL);
                    }
                    self.spend(bus, cost::CALL);
                    self.key_off(bus, index);
                    self.spend(bus, cost::BRANCH);
                } else {
                    self.spend(bus, cost::restore_music::WITH_STREAM);
                    self.mute(bus, index);
                    self.spend(bus, cost::CALL);
                    self.key_off(bus, index);
                    self.spend(bus, cost::restore_music::LOAD_VOICE);
                    let patch = self.word(channel.at(Channel::PATCH));
                    self.load_voice(bus, channel, patch);
                    self.spend(bus, cost::restore_music::TEST_NOTE);
                    if self.byte(channel.at(Channel::NOTE)) != 0 {
                        self.spend(bus, cost::CALL);
                        self.key_on(bus, channel);
                    } else {
                        self.spend(bus, cost::NO_CALL);
                    }
                }
            }
            self.spend(
                bus,
                cost::restore_music::NEXT_CHANNEL + cost::again(index < 7),
            );
            kept = kept.rotate_left(1);
            self.rotate_owned();
        }
        let registers = [
            reg::WAVEFORM,
            reg::LFO_FREQUENCY,
            reg::LFO_DEPTH,
            reg::LFO_DEPTH,
        ];
        for (i, register) in registers.into_iter().enumerate() {
            self.spend(
                bus,
                if i == 0 {
                    cost::restore_music::FIRST_LFO
                } else {
                    cost::restore_music::NEXT_LFO
                },
            );
            let value = self.byte(global::LFO + i as u16);
            self.chip_write(bus, register, value);
        }
        self.spend(bus, cost::RETURN);
    }

    /// Stop the music: the saved tune discarded, then the now empty saved
    /// tune resumed, which clears the current tune and its channels and
    /// silences every channel no effect owns. Effects, their priorities and
    /// the LFO registers are untouched.
    ///
    /// ROM: audiocpu 0x03a4..0x03a7 (pass 2)
    pub(super) fn stop_music(&mut self, bus: &mut impl MusicBus) {
        self.spend(bus, cost::CALL);
        self.discard_saved(bus);
        self.resume_saved(bus);
    }

    /// Discard the saved tune: its header and channels cleared.
    ///
    /// ROM: audiocpu 0x0412..0x0424 (pass 2)
    pub(super) fn discard_saved(&mut self, bus: &mut impl MusicBus) {
        observe!(self.saved_discards += 1);
        self.spend(bus, cost::discard_saved::WHOLE);
        self.set_byte(global::SAVED, 0);
        self.fill(SAVED_CHANNELS, TUNE_CLEAR, 0);
    }

    /// Resume the saved tune (opcode 0xf's target too): its header and
    /// channels copied over the current ones (channel 7's last byte
    /// stays), the saved slot discarded; then the ownership bits from both
    /// effect masks and, per channel no effect owns: mute, key off, and
    /// with a stream the patch loaded in full and the note keyed on. Spends
    /// its `ret`.
    ///
    /// ROM: audiocpu 0x03a7..0x0412 (pass 2)
    pub(super) fn resume_saved(&mut self, bus: &mut impl MusicBus) {
        observe!(self.saved_pops += 1);
        self.spend(bus, cost::resume_saved::COPY_BACK);
        let header = self.byte(global::SAVED);
        self.set_byte(global::MUSIC, header);
        self.copy(SAVED_CHANNELS, MUSIC_CHANNELS, TUNE_COPY);
        self.discard_saved(bus);
        self.spend(bus, cost::resume_saved::READ_OWNED);
        let owned = self.byte(EFFECT_SLOT_A + EffectSlot::MASK)
            | self.byte(EFFECT_SLOT_B + EffectSlot::MASK);
        self.set_byte(global::OWNED, owned);
        for (index, channel) in Channel::all(MUSIC_CHANNELS) {
            self.spend(bus, cost::resume_saved::EACH_CHANNEL);
            self.set_byte(global::CHANNEL, index);
            if self.byte(global::OWNED) & global::OWNS_CURRENT != 0 {
                self.spend(bus, cost::BRANCH);
            } else {
                self.spend(bus, cost::resume_saved::SILENCE);
                self.mute(bus, index);
                self.spend(bus, cost::CALL);
                self.key_off(bus, index);
                self.spend(bus, cost::resume_saved::TEST_STREAM);
                if !self.has_stream(channel) {
                    self.spend(bus, cost::BRANCH);
                } else {
                    self.spend(bus, cost::resume_saved::LOAD_PATCH);
                    let patch = self.word(channel.at(Channel::PATCH));
                    self.load_patch(bus, channel, patch);
                    self.spend(bus, cost::resume_saved::TEST_NOTE);
                    if self.byte(channel.at(Channel::NOTE)) != 0 {
                        self.spend(bus, cost::CALL);
                        self.key_on(bus, channel);
                    } else {
                        self.spend(bus, cost::NO_CALL);
                    }
                }
            }
            self.spend(
                bus,
                cost::resume_saved::NEXT_CHANNEL + cost::again(index < 7),
            );
            self.rotate_owned();
        }
        self.spend(bus, cost::RETURN);
    }

    /// Start a sound effect, whose header (bit 7 set) is at `at`. The slot
    /// by header bit 6, its priority against the header's low nibble: equal
    /// starts the effect, higher is recorded first, lower is ignored. The
    /// slot is cleared and loaded (the mask from the next byte, bit 7 - n
    /// for channel n; the stream after it), the noise register cleared when
    /// the mask has channel 7, and when the mask differs from the slot's
    /// last one, the music restored on every channel whose ownership
    /// changed (the ownership bits are left as they are). The `ret`s return
    /// to the interrupt.
    ///
    /// ROM: audiocpu 0x0240..0x02a5 (pass 2)
    fn start_effect(&mut self, bus: &mut impl MusicBus, at: u16, header: u8) {
        self.spend(bus, cost::start_effect::TEST_SLOT);
        let slot_a = header & SLOT_B == 0;
        let slot = EffectSlot(if slot_a { EFFECT_SLOT_A } else { EFFECT_SLOT_B });
        let priority = header & PRIORITY;
        let current = self.byte(slot.priority());
        self.spend(bus, cost::start_effect::COMPARE_PRIORITY);
        if slot_a {
            self.spend(bus, cost::start_effect::SLOT_A_TEST);
        } else {
            self.spend(bus, cost::branch_if(current == priority));
        }
        if current != priority {
            if current > priority {
                // A running effect outranks it.
                self.spend(bus, cost::RETURN_IF);
                return;
            }
            self.spend(
                bus,
                if slot_a {
                    cost::start_effect::RECORD_PRIORITY_A
                } else {
                    cost::start_effect::RECORD_PRIORITY_B
                },
            );
            self.set_byte(slot.priority(), priority);
        }
        self.spend(bus, cost::start_effect::CLEAR_SLOT);
        let mask = self.byte(at.wrapping_add(1));
        let changed = mask ^ self.byte(slot.at(EffectSlot::MASK));
        self.fill(slot.0, EFFECT_SLOT_CLEAR, 0);
        self.spend(bus, cost::start_effect::LOAD_SLOT);
        self.set_byte(slot.at(EffectSlot::MASK), mask);
        self.set_word(slot.at(EffectSlot::STREAM), at.wrapping_add(2));
        if mask & 1 != 0 {
            self.spend(bus, cost::start_effect::CLEAR_NOISE);
            self.chip_write(bus, reg::NOISE, 0x00);
        } else {
            self.spend(bus, cost::BRANCH);
        }
        self.spend(bus, cost::start_effect::TEST_CHANGED);
        if changed == 0 {
            self.spend(bus, cost::RETURN_IF);
            return;
        }
        self.spend(bus, cost::start_effect::TO_RESTORE);
        self.restore_music(bus, !changed);
    }
}
