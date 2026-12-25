# The differential harness for Z80 routines

Tickets sf1-decomp #9 and sf1-decomp #10, [ADR-0002](../adr/0002-every-byte-of-code-with-differential-tests.md). An original Z80 routine runs in a CPU emulator, and its Rust translation runs from the same synthesized starting state; what each did must match. Recordings only reach the code the game happens to run, so this is how unrun code gets checked, and how pass 1 is held in place.

The game program's 68000 has its own harness, built the same way: [m68k-differential.md](m68k-differential.md).

The harness is the test-only crate `crates/sf-z80-diff`. The emulator is the `z80` crate ([ADR-0004](../adr/0004-z80-oracle-is-the-z80-crate.md) says why); only the harness depends on it, and nothing depends on the harness.

```
cargo nextest run -p sf-z80-diff
```

The routine tests need the ROM set (they run the original program) and skip without it. The harness's own tests, the emulator's timing test and the dependency test need nothing.

## What is compared

For each synthesized state, both sides run the routine from its first instruction to its exit, and the first difference is reported, in this order:

1. **The exit**: where the routine went on. For the ADPCM program that is the idle loop (0x0028), a continuation (the dispatch's `jp (ix)` / `jp (iy)`), or back into the poll (0x0065, from the start).
2. **Port writes**: port, data, and the T-state at which each `out` ends, counted from the routine's first instruction.
3. **Port reads**: port and the T-state at which each `in` ends. The value read is the original's, handed to the translation (see below).
4. **Memory writes.** The ADPCM CPU has no RAM, so the original must write none.
5. **Registers**, 8 bits at a time. Those the translation holds must have its values. Every other register must come out unchanged, except those dead at the exit (with the reason in the code) and R, the refresh counter, which no code of these programs reads.
6. **The bank register** (port 2's latch).
7. **T-states** from the first instruction to the exit, the exit jump included.

A run also fails if some instruction of the routine (by the code map) ran in no state, so a pass means every instruction was compared.

A failure names the routine, the channel, the state's number and seed, the difference, and the whole starting state, for example:

```
Play from channel 0's set, state 0 of seed 24301: first difference: port write 2 differs: the original made out (0x00) = 0x42 ending at T-state 81, the translation out (0x00) = 0x4a ending at T-state 81
  start: A=0x7 F=0xf2 B=0x6e C=0x51 D=0x21 E=0x40 ... IX=0x12b IY=0x46 SP=0xa05f I=0xd8 bank=0x8b
```

## How the starting states are synthesized

- **Registers.** Every register (both sets, IX, IY, SP, I, R) starts from a seeded xorshift generator, so any register a routine reads gets a value, and a failing state can be rebuilt from its seed. Then the routine's **preconditions**, the invariants the program keeps, are applied (`sf_z80_diff::adpcm::synthesize`):
  - The main set's E bit 0 says which channel runs the routine; the states alternate between the two. The other set's E bit 0 is left random: the translation keeps each continuation by channel, not by register set, as the original does (IX is channel 0's, IY channel 1's, whichever set's E bit 0 names them).
  - IX and IY each hold one of their channel's three continuations (poll 0x0046, release, play), and a routine entered by `jp (ix)` / `jp (iy)` finds its own address there. The start is entered from the poll, so it finds the poll's.
  - The start's D is the command, 0x01..0x7f (the poll masks bit 7 and handles 0 itself), and differs from I (the poll checked that).
  - Power-on has no preconditions: every register is random. Its bank register starts at 0, as the translation's power-on sets it; power-on never writes it, and every routine that reads the banked window writes it first.
- **Memory.** The fixed program ROM, 0x0000-0x7fff, is the original's: its code and its tables (the channel, bank and pointer tables at 0x01b1, 0x01f1 and 0x0231). A byte of the banked sample window (0x8000-0xffff) gets a random value the first time the routine reads it, kept for the rest of the run and written into the memory image. The translation then reads the same image, so it sees exactly the bytes the original read. Each state starts again from the original bytes.
- **Ports.** A port read returns a random byte, recorded with the T-state the `in` ends at. The translation's latch is handed the same values in order, and the T-states its reads end at are compared.
- **The bank register** starts random.

## The routines checked

With #10, every code byte of the ADPCM program belongs to one of these, and the ledger shows it all in pass 1 (`cargo run -p sf-ledger`; `tests/ledger.rs` asserts it, and `the_routines_cover_the_whole_program` in `crates/sf-z80-diff/tests/adpcm.rs` checks the ranges against the code map). Each runs over 20,000 states, alternating channels.

| Routine | Original | Translation | Dead at exit, besides F, F' and SP |
| --- | --- | --- | --- |
| Power-on | 0x0000..0x0028 | `SamplesCpu::power_on` | none |
| The idle loop and the interrupt that leaves it | 0x0028..0x002b | `accept_time` | none (only timing is compared) |
| Dispatch: switch sets, count down, go on | 0x0038..0x0046 | `SamplesCpu::switch_voice` | none |
| Poll the latch, then start, play or idle | 0x0046..0x008d | `SamplesCpu::listen`, with `play_or_rest` | none |
| Start a command | 0x008d..0x011e, 0x0161..0x016e | `SamplesCpu::start_sample` | A, on the way back to the poll (0x0065) |
| Release the chip from reset | 0x011e..0x012b, 0x016e..0x017b | `SamplesCpu::release_chip` | none |
| Output one nibble | 0x012b..0x0161, 0x017b..0x01b1 | `SamplesCpu::play_nibble` | none |

The poll runs on into the start or play, so its comparison covers those paths too (as one routine, to the idle loop); the start alone is also compared, to its two exits. The idle loop is checked differently: from random registers at 0x0028 and an interrupt requested at a random T-state, the T-state at which the handler starts must match (`adpcm::check_idle`). The emulator takes the request at the end of the instruction under way; the IM 1 response and its push (to no RAM) are the emulator's.

Dead everywhere:

- **F and F'**: the next instruction of a channel to touch its flags is `dec a` at 0x003b, which writes every flag but carry, and on every path from there carry is written (`rlca`, `cp`, `or`, `add`) before it is read.
- **SP**: the program has no RAM and no stack. SP is a scratch register (`ld sp,hl` at 0x008d, `add hl,sp` at 0x00a2), written before it is read.
- **A on the start's return to the poll**: 0x0069 writes it (`ld a,b`) before anything reads it.

The coverage check found that the ROM address index gave `play` 0x012b..0x01b1, taken from sf1-port's routine table; #9 gave the hold and release ranges to their functions. #10 split the old `interrupt` into the idle-loop timing, `dispatch` and `release`, so each range resolves to the function that translates it, and moved the idle loop (0x0028..0x002b) out of `power_on`.

Since #12 the translation is lifted (pass 2): the functions above work on named voices, steps and costs, not registers ([the lift](../../crates/sf-audio/src/samples.rs)), and the same tests check them. The seam does the mapping between registers and the lifted state. The start's never-taken carry (0x00f8) has no counterpart in the lift.

The translation is reached through `sf_audio::samples::seam`, a module the harness turns on with `sf-audio`'s `seam` feature. It builds the translation's state from the registers the original holds, runs the translated routine, and reports its result in the original's terms. The game and the runner don't use it.

## The unrun code

The MAME recordings run 418 of the program's 420 code bytes. The other two are both in the start:

- **0x0096 `inc h`** can be reached: it is the carry of `add a,l` at 0x0092, which indexes the channel table at 0x01b1 by the command, so it runs for a command of 0x4f or more. The poll gets one from a latch value 0xcf..0xfe (bit 7 set, not 0xff). No recording sends one; whether the music program ever can was not checked. Such a command reads its "channel" from 0x0200..0x022f, which is inside the bank table, so only 0x4f..0x5b (whose byte there is 0) start, on channel 0, and none on channel 1. Their bank entries are read from the pointer table too, and 11 of the 13 have bit 0 set, which moves the voice to chip 1: both voices then drive chip 1. The lift keeps this as a quirk (`Voice::take_bank_entry`). The synthesized states run it, so it is compared.
- **0x00f8 `inc b`** is dead: the carry of `add a,c` at 0x00f4. For a command below 0x10, A is at most 0x1e and C is 0x31; for the banked tables C is 0 and A at most 0x82. The add never carries. It is declared dead in `adpcm::spec`, and the check fails if any state runs it. Its translation keeps the carry for fidelity.

## Showing that it catches faults

A copy of the original with one byte changed must fail, for every routine but the idle loop:

| Routine | Change | Fails on |
| --- | --- | --- |
| Power-on | `ld a,$03` at 0x0012 made `ld a,$04` | A' |
| Dispatch | `bit 0,e` at 0x003e made `bit 1,e` | the exit |
| Poll | `bit 7,a` at 0x0048 made `bit 6,a` | the first port write |
| Start | `cp $1c` at 0x00c1 made `cp $1d` | the first port write's timing |
| Release | `ld a,$02` at 0x0122 made `ld a,$03` | A |
| Play | `and $0f` at 0x0138 made `and $07` | the second port write's data |
| Play | `ld a,$01` at 0x0142 made `ld a,$02` | A |

The harness's own tests check that registers go in and come out unchanged through the emulator, that banked reads are synthesized once and kept while the program ROM stays the original's, and that differences are reported in the order above.

## The music Z80 program

Ticket sf1-decomp #23 extends the harness to the music CPU (`sf_z80_diff::music`, through `sf_audio::music::seam`).

**The memory map.** The program ROM is at 0x0000-0x7fff and is the original's: its code and its tables. RAM is at 0xc000-0xc7ff, and the sound latch is at 0xc800. The YM2151 is at 0xe000 (address port) and 0xe001 (data port), and a read of either gives the status. Any other address reads 0xff, as the translation reads it. A write to any other address is a difference.

**What is compared, in this order:**

1. The exit.
2. Writes outside RAM and the chip.
3. Every chip and latch access in order: status reads, latch reads and chip writes, with the T-state at which each memory cycle starts.
4. The RAM the routine leaves in the state region, 0xc000-0xc5cf (the [RAM projection](ram-projection.md#the-music-z80-program)'s region).
5. The stack above the routine's frame.
6. The registers.
7. SP.
8. The T-states.

**RAM** starts random, then a routine's preconditions are applied, and both sides start from the same image. The comparison is of the image the routine leaves, not of the order of its writes. The harness starts SP inside the stack, 0xc7e0-0xc7fe, with a return address on top that no code sits at. So a routine runs as if called, and it ends when it returns there with SP back above that address. Below SP the stack is not state and is not compared. A change at or above SP is a difference.

**Chip and latch reads** get random values, which are recorded and replayed to the translation in order. A status with bit 7 set means busy, so a random status takes the write routine's wait loop about half the time. The emulator gives only each instruction's total T-states. The access's own T-state is therefore the instruction's start plus its memory cycle's offset for that form, the offsets the translation charges:

- 4 for `ld a,(bc)`, `ld a,(de)`, `ld (bc),a`, `ld (de),a`, `ld r,(hl)` and `ld (hl),r`;
- 7 for `ld (hl),n`;
- 10 for `ld a,(nn)` and `ld (nn),a`.

An access by any other form is reported rather than guessed.

**NMIs** don't arrive while a routine runs. The NMI handler (0x0066) is checked as a routine of its own. The translation takes an NMI after a block, not after an instruction, and only the scenario comparisons check that.

**The oracle.** `tests/emulator_timing.rs` gives every instruction form in the music program's code map a case: 197 forms, 212 cases with both outcomes of each conditional instruction, and `ldir` repeating and last. The documented T-states come from UM0080's tables, written out independently of the emulator. The emulator charges all of them, and a test with the ROM set checks that no form in the code map lacks a case.

**Proved on two routines:**

| Routine | Original | Translation holds | Broken copies |
| --- | --- | --- | --- |
| Chip write | 0x00fc..0x010e: wait while bit 7 of the status is set, then write register A = D | B, C (0xe001 at the exit), and F: `pop af` restores it, then `inc c` leaves only the entry carry | `bit 7,a` made `bit 6,a` (status reads); `ld a,d` made `ld a,e` (the data write); `dec c` made `dec bc`, 2 T-states slower (the writes' timing); the first `pop af` made `pop hl` (registers) |
| NMI | 0x0066..0x0070: the latch copied to 0xc000, AF saved and restored | nothing (every register comes out unchanged) | `ld (0xc000),a` made `ld (0xc001),a` (RAM 0xc000) |

Each is checked over 20,000 states. Both of the write routine's busy-flag paths run: the wait loop taken and not.

The harness's own tests cover:

- a called routine's return, with SP balanced;
- status and latch reads recorded with their cycles;
- an access by an untimed form being reported;
- the state region compared while the stack below SP is not;
- a write above the frame, and writes outside RAM and the chip, reported;
- registers that must be held, unchanged or dead.

### Pass 1: the core and the command intake (#24)

| Routine | Original | Preconditions | Broken copy |
| --- | --- | --- | --- |
| Power-on | 0x0000..0x0009 and 0x0070..0x00fc: RAM cleared, every channel muted and keyed off, the timers stopped and loaded, a delay, then the idle loop with SP 0xc800 | none (300 states: it has one path but the chip's busy loops) | the mute level `ld d,0x7f` made 0x7e (chip writes) |
| Idle loop | 0x0009..0x000c and the interrupt's acceptance: the T-state at which the handler starts, for a request at any T-state up to 200 | none | |
| Handler | 0x0038..0x005b through `reti`: timer A's re-arm, the players and the sequencer when its flag is set, timer B's re-arm and the intake when its flag is set | at first quiet RAM, so the players and the sequencer took their early exits; since #26, random RAM with both their targeted states, the whole interrupt | `bit 1,a` (timer B) made `bit 2,a` |
| Command intake | 0x019d..0x03a7 and 0x0412..0x0424, and the `rst` helpers 0x18, 0x28, 0x30: the latch, music and effect starts by priority, channel loading, the special commands, the effect-slot stops, the re-establishing of the music, the stop of the music, the saved tune's discard | each channel's patch pointer is 0x6b00 + 0x29 x its patch number, a patch inside the ROM (numbers 0-131); everything else random, the latch every value | the priority test `jr c` made `jr nc` (the sound tests' C-NEG fault) |
| Saved tune popped | 0x03a7..0x0412: the saved tune made current, then every free channel muted and keyed off, and with a stream its patch loaded and its note keyed on | as the intake | `ld a,(0xc012)` made `ld a,(0xc013)` (RAM 0xc011) |

Each routine but power-on is checked over 20,000 states. Every register but SP and I is dead at their exits, because they end in the idle loop, directly or through `ei; reti`. The idle loop reads no register, and the handler and the routines it calls are checked from random registers. The intake always discards the saved tune before popping it, so the pop's path for a channel with a stream is checked through the pop on its own. The seam reports an error if the translation reaches a branch it marks untranslated.

**Unrun code ported in this area** (30 bytes that no MAME recording runs, all now checked against the original):

- **0x001c-0x001d**, the `inc h` of `rst 0x18` when the addition carries into the high byte. Commands 0x78-0x7f reach it (the table entry 0x1011 + 2 x command crosses a page).
- **0x025e-0x0273**, an effect started in slot B. The command table has 0x40 entries (commands 0x00-0x3f; the lowest address they point at, 0x1091, is the byte after it), and none of them selects slot B. Commands 0x40-0x7f read their entries from the bytes after the table, and some of those land on bytes that select slot B: 0x47, 0x48, 0x49, 0x51, 0x58, 0x62 and 0x69 on code and data, and 0x7a, 0x7c and 0x7d on unmapped addresses or RAM. The recordings never send those commands.
- **0x0301-0x0308 and 0x030e**, stopping slot B when its effect uses channel 7, and when it is not empty. These are reached by a stop command (0x00 or entry 1's commands) after one of the slot-B starts above.

The special-command jump at 0x02a5 can only take entries 0, 1 and 4, because the command table holds no others. Entries 2, 3, 5 and 6 are entered directly, as calls and from the sequencer.

### Pass 1: the sound-effect players (#25)

| Routine | Original | Preconditions | Broken copies |
| --- | --- | --- | --- |
| Players | 0x0a9b..0x0fb0: both slots' ticks; the countdown, then each channel's slide or its events; the stream's opcodes 0-5, the notes, rests and 0xff; the patch load; the key-on with the players' copy of the operator levels; the end of an effect, which stops its slot and returns past its callers | each effect channel record's patch pointer (+4/+5) is 0x6b00 + 0x29 x its patch number (+3); targeted states, without narrowing: half the slots with their countdown at zero, so their events are read, and an eighth of those with an opcode 4 at the stream pointer and its counter one short | the countdown's `dec hl` made `inc hl` (RAM); opcode 2's `rrca` made `rlca` (the chip); the stream's `inc hl` made `nop` |

It is checked over 20,000 states, from random registers. It returns to the handler, which calls the sequencer next and reads no register between them. The sequencer's ticket (#26) checks it from random registers, so every register but SP and I is taken as dead at the players' exit. Both ways out of opcode 4's loop are run. Random states can run for a long time: an effect stream may read thousands of opcode 0 events in one tick. So the original may run 5,000,000 instructions before it counts as not finishing, and the translation as many T-states as those can take.

**Where a run leaves the program.** A random stream reads random bytes as opcodes, and the original does things with them that are not the program's code as written. The harness stops the original at three such boundaries, and the translation must stop there too, and say which it is (`RunsOff`, in `music.rs`). None of the 64 commands in the command table leads to one, alone or while another plays (`sf-audio-check`, `off_the_program`), and the runner reports it if one ever happens:

- **An opcode past the table.** The opcode table at 0x0e69 has six entries, and opcodes 6-0x7f read their targets from the code after it. The harness stops when the `rst 0x30` at 0x0e68 jumps anywhere but the six entries; the translation stops at 0x0e62. A walk of every stream behind the command table's 27 effects (commands 0x01-0x22) finds opcodes 0, 2, 3, 4 (once, command 0x04, count 1) and 5 only.
- **Data run as code**, at an address that is no instruction of the code map.
- **A stream in the stack's space.** A stream read (0x0a20, 0x0fa6) of RAM from 0xc5d0 up, the unused RAM and the stack. There the original reads its own return addresses, which the translation keeps on the Rust call stack. The translation stops at 0x0a1a or 0x0fa0. The ROM's streams are all in ROM.

A stream that reads the latch (0xc800) or the chip (0xe000, 0xe001) is inside the program: the original reads the latch or the chip's status, and so does the translation. In the check, about 8,000 of the 20,000 states stop at a boundary. The test requires that more than half are compared in full, and that the translation stops at the matching site in the others.

**Dead code:** 0x0c7b-0x0c7c, `ld a,0x7f`, the first clamp of the players' key scaling. 0x0cac returns at most 0x1f (`and 0x1f`) and the nibble added is at most 0x0f, so the sum never carries or reaches 0x80. The Rust clamp is the music's (0x061a), which the sequencer's ticket checks.

**Unrun code ported in this area** (all now checked against the original):

- **0x0aea-0x0afd**, the noise sweep: a slot whose increment (+7) is set, which only opcode 1 sets.
- **0x0e7f-0x0e9b**, opcode 1: the noise register and the sweep. No stream behind the command table uses it. Only a stream from elsewhere would: one the commands from 0x40 up start from other bytes, or a random one.
- **0x0f5e-0x0f6b**, opcode 4's jump. The only opcode 4 in the ROM's streams (command 0x04) has a count of 1, so it never jumps.
- **0x0f98-0x0f9f**, the end of an effect in slot B. Only the commands from 0x40 up select slot B.
- **0x0bb0-0x0bb3**, a note above the top octave folded down: a note plus its patch's transpose at or above 0x61. No note in the ROM's streams reaches it. One folds up (command 0x20, note 0x30, patch 86) through 0x0bb4, which MAME's recordings run.
- **0x0c55-0x0c56**, an operator level clamped to 0x7f, and **0x0c9f-0x0ca2** and **0x0ca9-0x0caa**, the players' key scaling negated and then clamped. They depend on a patch's levels and its key scaling with the channel's note.

### Pass 1: the sequencer (#26)

| Routine | Original | Preconditions | Broken copies |
| --- | --- | --- | --- |
| Sequencer | 0x0424..0x0a08 and 0x0a10..0x0a2a, with 0x0020 (`rst 0x20`) and 0x010e..0x0117, 0x0155..0x019d (the arithmetic): the music's channels and the saved tune's, the count-downs and gates, the event reads (notes, rests, ties, double speed), the sixteen opcodes, the patch loads, the key-ons with their levels and key scaling | each channel's patch pointer as before; 0xc010 clear (the sequencer alone writes it, and clears it before it returns); targeted states: half the channels with their countdown at 0 or 1, half with no tie count, a quarter with their gate about to end, an eighth of those reading a repeat that ends, and three quarters of the streams starting in the state region | a channel's countdown `dec hl` made `inc hl`; the tie's restore `ld (ix+0x0c),a` made `ld (ix+0x0d),a` |
| Handler, whole | 0x0038..0x005b from random RAM: both players and the sequencer as above | the players' and the sequencer's together | |
| Divide, 8-bit | 0x0117..0x0138: A / B, the quotient in H, the remainder in A and D; B = 0 loops forever, on both sides | none; every register compared | `sub b` made `sub c` |
| Ratio, 8-bit | 0x0138..0x0155: D x 256 / B in A, with the last step's flags | none; every register compared | `sub d` made `sub e` |
| Mute unless owned | 0x0a08..0x0a10: like 0x09f8 and 0x0a00, for the mute at 0x009d; owned, it drops its return into IY | none; every register compared, AF' too | `jp 0x009d` made `jp 0x00ae` |

The sequencer and the handler are each checked over 20,000 states. In the sequencer's check about 470 stop where a run leaves the program; the rest are compared in full. The last three routines have no caller: no `call`, jump or table in the ROM names them, and none of the three jump tables (0x02a7, 0x0863, 0x0e69) holds them. They are ported and checked from random registers on their own, and their results, flags included, are compared.

**Opcode 0xa restarts the program.** Its table entry is 0x0000, so the original runs power-on in the middle of a tick, and the CPU ends at the idle loop with SP 0xc800 and no `reti`. The translation runs power-on and unwinds to the idle loop. The handler and the sequencer may end there, and the harness then expects SP 0xc800 and does not check the old frame, which power-on clears.

**Opcode 0xf nested.** The tune's end pops three words, expecting the returns to 0x085e and 0x0468 and the channel loop's BC. Inside a nested read, they pop other words, and the translation follows the original (a deliberate copy of the quirk):

- **Inside a tie** (event 0x2x), they take 0x085e and the tie's frame. The end routine's `ret` then goes on through the frames below: an outer tie restores its count to the channel IX now points at, double speed's second count-down runs on that channel, and then the channel loop goes on to the next channel instead of being left. After the saved tune is popped, IX is 0xc280, past the eight channels, and the loop goes on from there.
- **Directly inside double speed**, they leave the loop's saved BC as the return address. The harness stops there, as below, and the translation stops at 0x09e7.

The test requires that a restart, a tie's end going on with the loop, a tie's end inside a tie, and a tie's end inside double speed each run.

**A return no call made.** The harness keeps the stack words a `call` or `rst` pushed. A return that pops any other word stops the run: it leaves the program's control flow. Testing the return's address instead would not do, because a random loop counter can equal a real return address (B = 4 and C = 0x68 make 0x0468).

**Dead code:** 0x061a-0x061b, the music's first key-scaling clamp, for the same reason as the players' copy: 0x064b returns at most 0x1f.

**Unrun code ported in this area** (all now checked against the original):

- **0x0117-0x0154**, the 8-bit divide and ratio, which have no caller.
- **0x0a08-0x0a0f**, the mute unless owned, which has no caller.
- **0x044a-0x0453**, the saved tune's silent tick: a saved tune keeping time (0xc011 bit 6).
- **0x05f4-0x05f6, 0x061a-0x061c, 0x0648-0x064a**, an operator's level and its key scaling clamped to 0x7f (0x061a is dead).
- **0x088a-0x0895**, opcode 1: a field, with its counter cleared.
- **0x08a3-0x08ba**, opcodes 4 and 5.
- **0x0968-0x096c, 0x0985-0x0989**, opcodes 8 and 0xb, which skip a byte.
- **0x09b3-0x09c8**, the third repeat counter (opcode 0xe).
- **0x09f1-0x09f8**, the saved tune's end (opcode 0xf while it keeps time silently).

### Pass 2: the lift (#27)

The music program is lifted. `crates/sf-audio/src/music.rs` keeps the CPU, its clock and memory, power-on and the interrupts, and the rest is in submodules: `layout` (the RAM globals, the channel, effect slot and effect record fields, the ROM tables, patch fields and chip registers, all named), `chip`, `arithmetic`, `intake`, `effects`, `sequencer` and `levels`. Locals are named for what they hold, not for the registers that held them. The routines the original has twice, the note's fold into range and the operator levels, are one function each, with the copy's tables as a parameter. The T-states stay where they were, spent block by block, with the instructions named in comments.

The seam still runs every function that maps to an original routine, and the harness's 25 music tests pass unchanged. The flags the three routines nothing calls leave are now worked out in the seam alone: the lifted functions return values only.

The scenario comparisons through the projection still match MAME, and the ledger shows all 3,046 music code bytes in pass 2.

## Limits

- Timing is checked to the instruction: the emulator charges the documented T-states for every instruction form the ADPCM program uses (a test checks all 63) and the music program uses (197). An `out`'s write is timed at the instruction's end; a music chip or latch access at its form's memory cycle, as above. The translation's timing inside an instruction (its I/O 4 T-states before the end) is checked against MAME recordings, not here.
- A routine is run from its entry to its exit alone. How the routines chain from one interrupt to the next is held by the exits being compared, and by the sound comparisons against MAME, not by a run across interrupts here.
- Every instruction running is not every path. Random states reach both of the play routine's paths thousands of times; a routine with a rare path (a long comparison chain, say) may need targeted states.

## Adding a routine

The ADPCM program is complete. A music routine needs:

- a `Routine` variant in `sf_audio::music::seam`, with its entry, how its inputs come from the registers, and which registers it holds at its exit;
- a `Spec` in `sf_z80_diff::music`: its own code, the code it may run, its exits, its dead instructions and registers;
- its preconditions in `synthesize`, as loose as the program's own code allows (ADR-0002's amendment);
- a test that runs `check`, and a broken copy that fails.
