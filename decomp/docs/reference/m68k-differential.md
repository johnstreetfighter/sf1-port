# The differential harness for the 68000 game program

Ticket sf1-decomp #28, [ADR-0002](../adr/0002-every-byte-of-code-with-differential-tests.md), [ADR-0005](../adr/0005-68000-oracle-is-the-m68k-crate.md). It is the Z80 harness's counterpart ([z80-differential.md](z80-differential.md)) for the game program. An original 68000 routine runs in a CPU emulator, and its Rust translation in `sf-engine` runs from the same synthesized state; what each did must match. It is how the game program's lift (tickets #29 to #46) will be held in place, unrun code included.

The harness is the test-only crate `crates/sf-m68k-diff`. The emulator is the `m68k` crate (0.19.0, pinned). Only the harness depends on it, and nothing depends on the harness: `tests/dependencies.rs` reads `Cargo.lock` and checks both, so the game, the sound library, the ROM loader and the runner never build it.

```
cargo nextest run -p sf-m68k-diff
```

The emulator test and the dependency test need nothing. The decoder test, the exit tests and the routine tests run the original program, so they need the ROM set and skip without it.

## The emulator, checked first

ADR-0005 chose `m68k` on the condition that it matches the 68000's documented cycle counts and flag results for every instruction form the game program uses. `tests/emulator.rs` checks that condition, and `m68k` passes it. ADR-0005 stands, and `r68k` was not needed.

- **The forms.** `sf_m68k_diff::isa` decodes every instruction in the game program's code map (`tools/reference/coverage/code-maincpu.txt`: 10,564 instructions), and `tests/decode.rs` checks that each decodes at its code-map length. A form is what decides an instruction's cycles and flags. That is its operation, size and addressing modes, plus the operand values the manual times separately: a branch's displacement size, an immediate shift count, and the number of registers `movem` moves. The program has 298 forms. `tests/support/forms.rs` holds one encoding of each, the first instance by address. The decoder test fails if the program has a form the table lacks, or if the table has one the program doesn't use. `PRINT_CASES=1` prints the table's rows.
- **The reference.** `tests/support/reference.rs` is a 68000 for one instruction, written from the M68000 User's Manual. It takes results and flags from each instruction's page in section 4, and cycles from section 8's tables: 8-1 (effective-address times), 8-2 and 8-3 (`move`), 8-4 (the standard instructions, with `mulu`'s 38+2n), 8-5 (immediates), 8-6 (single operand), 8-7 (shifts, 6+2n and 8+2n), 8-9 (branches and `dbcc`: taken, not taken, expired), 8-10 (`jmp`, `jsr`, `lea`, and `movem` at 8+4n and 12+8n), 8-11 (`addx`, `cmpm`), 8-12 (miscellaneous) and 8-14 (`trap` and line 1111, 34). Each instruction's own fetches are in its time. Every figure the reference uses was checked against the manual's text (NXP's MC68000UM.pdf), and it refuses forms whose figure it doesn't hold, such as `addq` to an address register, which the program doesn't use.
- **The runs.** Each form runs from 400 random starts in `m68k` and in the reference. The data registers lean to edge values. The address registers point into RAM, and the CCR is random. Memory is seeded noise, a quarter of it 0x00, 0x7f, 0x80 or 0xff. An index register is kept even where the access through it is a word or long, as the program's own indexes are. Both must leave the same registers (both stack pointers and SR included), PC, memory writes and cycles. A difference fails the test, naming the form, the trial and the start.
- **The divides.** The program has no `divu` or `divs`, but the lift plan asks for them. `m68k_divides_within_the_manual` checks 4,000 of each. The result and flags must be section 4's (an overflow keeps the dividend and sets V). The cycles must be within table 8-4's worst cases, 140 and 158. The manual also says the best case is within 10% of the worst. `m68k` is not: `divu 0x7f6a46b9 / 0xffff`, with no overflow, takes 92 cycles. That claim is left untested, because the program has no divide. Whoever first translates one should settle the divide's exact timing then. A divide by zero must take its exception in 38 cycles (table 8-14).
- **It can fail.** Three faults were planted in the reference one at a time: `d(An,Xn)`'s long time 14 made 16, `asl`'s overflow rule removed, and `addq` leaving X alone. They made 14, 4 and 11 forms fail. A reference that can't tell those apart from `m68k` would pass them all.

What this does not check: the order of bus cycles within an instruction (only the writes it leaves), interrupt and address-error processing, and wait states. The manual's figures, which `m68k` follows, assume none, and so does the engine's own cycle accounting (`tasks::vblank_frame`).

## What is compared

For each synthesized state, both sides run the routine from its entry to its exit. The first difference is reported, in this order (`sf_m68k_diff::first_difference`):

1. **The exit.** It returned to the harness's call (`rts`, or `rte` for a handler entered as an interrupt), or stopped at a `trap #n` (the address and n), or ran into the vblank (the address of the instruction it would have run next), or left the ranges it was confined to (`Entry::within`: the address it went to, a call's return address pushed).
2. **The registers**: D0-D7, A0-A6, both stack pointers, SR. The translation's `Regs` start as the state's, and it sets the ones the original leaves changed. Every other register must come out unchanged, except those a routine declares dead at its exit, with the reason. `"CCR"` declares the flags alone dead.
3. **The RAM**, 0xff8000-0xffffff (work and object RAM), as the image the routine leaves. The one exception is the routine's own stack frame: from the lowest its stack pointer went up to the pointer it was called with, the harness's return address included. The original uses those bytes and the translation does not.
4. **The text layer** (0x800000-0x800fff) and **the palette** (0xb00000-0xb007ff), as images.
5. **The output registers** (0xc00010-0xc0001f), as the machine state holds them: the original's last write to each word against the translation's value. The engine's view holds the coin control, the two scrolls and gfxctrl (with `flip_screen`, which must stay gfxctrl bit 2). The other words reach the translation through `Translation::outputs`.
6. **The cycles**, from the routine's first instruction to its exit. Every run counts the original's. A translation that counts its own returns them, and they are compared. One that doesn't returns `None`.

A run also fails on an access off the map, on an exception the original takes, and if the translation notes an untranslated branch (`fighter::Bus::note`). `sf_m68k_diff::coverage` fails if some instruction of the routine's ranges (by the code map) ran in no state. So a pass means every instruction was compared.

A failure names the routine, the state's number and seed, the difference and the starting registers, for example:

```
queue_sound_unfiltered state 11 (seed 0x5eed): first difference: RAM 0xff8661 differs: original 0x00, translation 0x1e
  start Regs { d: [6c2f0026, ff, 80, 0, 80000000, ff, 4fa7c223, 66bd658a], a: [...], ssp: b1d4104d, usp: ffbf28, sr: 1b }
```

## The memory map

The board's, as MAME's `sfus_map` has it:

| Range | What | Access |
| --- | --- | --- |
| 0x000000-0x05ffff | the program ROM, the original's bytes | read; a write is a fault |
| 0x800000-0x800fff | the text layer | read and write |
| 0xb00000-0xb007ff | the palette | read and write |
| 0xc00000-0xc0000f | the input ports (DSW1 at 0xc00008) | read. A state can give a word's successive reads (`State::reads`), for a port a routine polls until it changes. |
| 0xc00010-0xc0001f | the output registers | write. A read is a fault, except the read a `clr` makes and discards: a word read that the same instruction writes. A byte write drives its half of the word. |
| 0xff8000-0xffdfff | the work RAM | read and write |
| 0xffe000-0xffffff | the object RAM | read and write |

Anything else is a fault. On the translation side the same images are handed to `fighter::Bus`, whose `dsw1` is the state's 0xc00008.

## Stacks and exits

The 68000 has two stack pointers, and the game uses both: the vblank and the traps run on the supervisor stack, the tasks on their user stacks. A state sets SSP, USP and SR, so a routine runs in the mode its callers use. The harness's call pushes the return address, a sentinel in the ROM's padding (0x05fff0), onto the active stack. A routine entered as an interrupt (`Entry::handler`, which sets `interrupt`) gets SR and the sentinel on the supervisor stack, in supervisor mode with trace off, and returns with `rte`, back to the mode it interrupted.

A routine can also be entered part way (`Entry::resume(at, depth)`): the sentinel goes `depth` bytes above the stack pointer, where the routine's own pushes end, as for a task that goes on after a sleep with its saved registers below its return address. And a run can be confined to ranges (`Entry::within`): when the original's PC leaves them, the run stops there. A routine that calls into another subsystem stops at the call, its return address pushed, and the callee is checked in its own subsystem's pass.

A task can be run through a whole step of its own (`Entry::task(at, depth)`, since #35): like a resume, but `trap #0` and `trap #1`, its spawns and kills, are taken through the program's handlers and do not end the run. What those handlers leave on the supervisor stack is not compared.

The exits are the points where the original stops being a plain call:

- **`trap #n`.** A task sleeps with `trap #2`, which the program reaches through 0x3b24e: it saves D0-D7/A0-A6, then `trap #2` at 0x3b252 (the frame count in D0). A task ends with `trap #3`. The harness stops at the `trap` before it is taken and reports the trap, its address, and the state at that point. The scheduler's side of the trap is its own routine.
- **The vblank.** A routine can be given the cycle at which the vblank arrives (`Entry::vblank_after`). At each instruction boundary at or past it, if SR's mask is below the vblank's level (MAME raises IRQ1), the run stops with the address of the next instruction. That is how a task overruns its frame. A vblank that falls inside the routine's last instruction is taken after the return, in the caller, so the routine still returns.

`tests/exits.rs` checks these on the original program. The 6-frame sleep wrapper at 0x3b532, run from user mode, stops at 0x3b252, with its fifteen registers on the user stack, the supervisor stack untouched, and the manual's 166 cycles. The vblank stops the sound queue part way through when the mask is open and never at mask 7. 0x3b246, entered as an interrupt, returns through `rte` in 36 cycles. An access off the map fails the run.

## How the starting states are synthesized

Every register, all 32 KB of RAM, the text layer, the palette, the input ports and the output registers start random from a seeded generator, so anything a routine reads has a value, and a failing state can be rebuilt from its seed. The data registers lean to edge values, and trace is always off. Then the routine's **preconditions**, the invariants the program keeps, are applied. Both sides start from that one image.

## The routine checked

The proof is one leaf routine: the sound queue, 0x3b7c8..0x3b828 (`tests/sound_queue.rs`). It reads DSW1 through A6, its RAM through A5 and its saved registers off the stack, and calls nothing. It has two entries:

| Entry | Original | Translation | Dead at exit |
| --- | --- | --- | --- |
| With the DIP-switch filters | 0x3b7c8 | `fighter::Bus::queue_sound` | CCR (the flags of the restored D1; no caller's) |
| Without them | 0x3b802 | `fighter::Bus::queue_sound_unfiltered` | CCR |

The preconditions: A5 is 0xff8000 and A6 0xc00000. The write index (0xff8660) is an even offset into the 16-word ring. The stack is in work RAM, clear of the queue, in either mode. Half the commands are in or near the range the attract-music filter drops (0x28..=0x3e), and half the states have the demo flag (0xff8003) at 0. Each entry runs 5,000 states. Together they run every instruction of 0x3b7c8..0x3b828, and the translation matches in all of them.

**Broken copies.** As in the Z80 harness, a test patches one byte of the original and checks the first difference it reports:

| Patch | First difference |
| --- | --- |
| 0x3b817 `cmpi.w #$20,D1` made `#$1e`: the ring wraps a slot early | RAM 0xff8661 (the write index) |
| 0x3b7d2 `andi.w #$200,D1` made `#$400`: the filter reads the wrong DIP switch | RAM 0xff8661 |
| 0x3b824 `move.l (A7)+,D1` made `move.l (A7)+,D2`: the saved D1 goes to D2 | D1 |

## The game's RAM since #55

The engine has no RAM: its state is in types ([ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)). A synthesized state still starts as an image of the RAM. The game's part of it is loaded into the types, and what is left goes with the registers, in `seam/memory.rs`: the stacks, the registers a sleeping task has saved, what trap #4 and the fault handler record, and numbers in memory that no type holds. After the run the types are written over that image, and the whole of it is compared as before. A test build panics if a routine of the engine reads or writes a RAM address.

The fill of a run of words (0x3b9bc) is tried on the text layer, the only place the game fills by address; its fills of RAM are assignments in types. The tables, streams and texts that tests make up, which stand for ROM data, are in a window past the ROM's end (0x60000) that both sides read; they were in RAM before.

## Pass 1: the scheduler, vblank and power-on (#31)

Every code byte of the scheduler subsystem is now in pass 1: 1,588 bytes, 206 of them unrun by any recording, all checked against the original.

**The seam.** The engine keeps no 68000 registers: its tasks hold their places as continuations, and its routines take and return values. `sf-engine`'s test-only `seam` feature adds `sf_engine::seam`, which runs one routine from the original's registers and memory, like the Z80 harness's seam. The engine's product code does what reaches memory and the ports. The seam keeps the registers the original leaves: the stack pointers and the pushes on them (into work RAM, as the original's go), the values left in registers, and the flags. Only `sf-m68k-diff` turns the feature on, and `crates/sf-engine/tests/seam_is_test_only.rs` checks that. The harness's own entry (its call, interrupt frame or part-way frame) is made again on the translation's side (`tests/routines/mod.rs`), so the routines' returns find what the original's find.

| Routine | Original | Preconditions | Broken copy |
| --- | --- | --- | --- |
| Slot helpers | 0x3b2b8..0x3b2ca | the current slot (0xff8001) one of the 16 | |
| Trap callers | 0x3b20a, 0x3b230, 0x3b24e, 0x3b29a, to their traps; 0x3b210, 0x3b236, 0x3b254, their returns; 0x3b29c, the spin after `trap #3` | either mode, the stack in work RAM | |
| Trap handlers | #0 0x3b216, #1 0x3b23c, #2 0x3b25a, #3 0x3b29e, entered as the trap enters them | a task's frame (user mode); D0.w a slot for #0 and #1 | |
| Scheduler | 0x3b19a..0x3b20a, to the task it enters or the vblank; its cycles counted | supervisor mode, interrupts open, its stack 0xff8222; the slots in the states the program gives them, a new slot's entry and a sleeper's PC code addresses; one ready, or (with the vblank) half idle | `andi.b #3,D3` made `#1` (the exit) |
| Sleeps | 0x3b24e, 0x3b51a..0x3b5c8: the wrappers, the counted loops and their counts, the speed sleep | a task | |
| Fills | 0x3b900..0x3b930 | the words in work RAM; 0x3b900's count (its caller's D1) below 64 | |
| Boot set-up | 0x3b77a..0x3b7c8 (with the display's layer pulses and the sound queue it calls) | the queue's write index an even offset | |
| Supervisor routines | 0x3b28c..0x3b29a, 0x3b2ca..0x3b2e4, 0x3b72a..0x3b77a | A6 the I/O base; each handler's frame; 0x3b2de's saved frame and 0x3b74e's saved stack in work RAM | |
| Vblank | 0x3b052 entered as the interrupt, through `rte`: the coin debounce and button latches it calls, the palette load and its repeat, the Freeze spin, the skip on the system port's bit 7, the sound pop, the sleep countdown | below | `move.b #$2,(A2,D0.w)` made `#$1` (RAM 0xff8026, a woken slot) |
| Reset | 0x3b000..0x3b052, from each place it goes on after a call: to decode_coinage (0x3b2e4), the RAM test (0x4834e), boot_init, slot 0's spawn, the scheduler | supervisor mode, mask 7, the reset vector's stack (0xff81a2); the self-test switch either way | |
| Boot task | 0x3c0c4..0x3c296, from each of its 20 places after a call or a sleep, to the next call outside the scheduler, sleep, spawn, or the timer task (0x3f4de) | a task, its stack its own; D0.w's high byte clear (the routines before each place load D0.w); in the warning loops, D2.w a block count (0 to 3) and A1 that block's table entry | `lsr.b #5,D0` made `#4` (RAM 0xff8f28, the difficulty); `clr.w ($16,A6)` made `tst.w` (a read of the output register) |

The vblank's preconditions: the base registers and mask 1; the supervisor stack in work RAM; the slots in the program's states, a sleeper's count often about to run out; the four button-latch structures as the latches leave them; the sound queue's read index even; a palette request's source in the ROM and its offset at most 0x600; both coin lockouts off (MAME's coin handler acts on them, the board here does not, and the engine applies them in its own vblank); and the Freeze switch off and the system port's bit 6 high once their scripted reads run out, so the handler ends. A third of the states script a few reads of each, so the spin and the repeat run. The translation's waiting reads count no cycles; the repeat leaves gfxctrl and the palette as one pass does.

**Unrun code ported in this area.** The palette repeat, 0x3b378..0x3b38c, runs when the system port's bit 6 reads low after a palette load. MAME holds that bit high (an input it does not name), so no recording reaches it. The rest is dead, reached by nothing in the ROM (no call, branch, vector or pointer):

- 0x3b28c..0x3b29a, the A6 check that ends in a deliberate F-line crash. Its F-line word, 0x3b296, is never run: the exception takes it.
- 0x3b29c, the spin after `trap #3`: the handler goes to the scheduler and never returns there.
- 0x3b2ca..0x3b2e4, the frame count, the fault record and its resume: no vector names them.
- 0x3b54a..0x3b552 and 0x3b55a..0x3b562, the 18- and 30-frame sleep wrappers.
- 0x3b58a..0x3b5a2, the counted sleeps (D0.w times 6 or 60 frames).
- 0x3b72a..0x3b77a, trap #4 and its way back: the vector is set, and the program has no `trap #4`.
- 0x3b900..0x3b904, 0x3b90c..0x3b914 and 0x3b91c..0x3b928, three entries of the fill family.

**Report sites.** The scheduler's three (`Scheduler::run`) are translated. A running slot with no task is one that halted, which reported its own untranslated code; it is no longer reported again at 0x3b1d6. A new slot's entry is read from the slot (+4), as 0x3b1f0 reads it, so an untranslated entry reports itself. A woken sleeper with no task reports where its body called the sleep. The vblank's palette repeat and its skip on bit 7, which the engine had not translated, are now translated.

## Pass 2: the scheduler, vblank and power-on (#32)

The subsystem is lifted into its own module, `crates/sf-engine/src/scheduler/`, out of `tasks.rs` and `fighter.rs`:

| File | What |
| --- | --- |
| `mod.rs` | `Scheduler` and its run, and `Slot`, a handle on one slot of the table: its state, sleep count and entry, spawn, kill and sleep |
| `state.rs` | the state: the frame counts, the mode, the slot table, the vblank's requests, the sound queue, and the settings the boot takes from the DIP switches (#48) |
| `layout.rs` | the ROM tables, the task entries it spawns, and the RAM not in types: the supervisor routines' records, and the tables the boot copies |
| `vblank.rs` | the vblank's steps and frame, its cycle costs as named constants |
| `boot.rs` | the reset path and slot 0's boot task: the palette loads, the DIP settings, the table copies and the warning screen |
| `sound.rs` | the sound queue (`Bus::queue_sound`, `queue_sound_unfiltered`, `pop_sound`) |
| `supervisor.rs` | the routines no recording reaches, as what they do to memory |

At #32 the state stayed in work RAM in the original's layout. Since #48 it is in types ([ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)), and slot 3's two saved places (`flow/watch.rs`) are enums instead of code addresses.

The product code has no 68000 registers or flags left. The register file (`Regs`), its stacks and the flag results moved from `supervisor.rs` into the seam (`crates/sf-engine/src/seam/regs.rs`), which works out for each routine what the original leaves in the registers. The supervisor routines take and return values: the frame an exception stacked, the stack pointer they keep. `tasks.rs` re-exports `Scheduler`, `slot_address`, the vblank's types and the reset, so the rest of the engine and the other crates name them as before.

Two quirks are kept, each with a comment saying so. `Slot::address_of`, the slot address 0x3b2be works out, shifts the slot number within a word and adds it sign-extended, so a number from 0x800 up would land outside the table; no caller passes one. And the sound queue's write does not check for a full ring, so a seventeenth command waiting overwrites the oldest.

The 28 differential tests of `sf-m68k-diff` pass unchanged. The ledger shows all 1,588 scheduler code bytes in pass 2.

## Pass 1: the inputs, coins, DIP settings and random state (#33)

Every code byte of the inputs subsystem is now in pass 1: 1,362 bytes, 58 of them unrun by any recording, all checked against the original in `tests/inputs.rs`. Its seam is `crates/sf-engine/src/seam/inputs.rs`.

| Routine | Original | Preconditions | Broken copy |
| --- | --- | --- | --- |
| Button latches | 0x3b05a..0x3b0cc and 0x3b3ae..0x3b51a, to the vblank's next step; their cycles compared | the scene and game mode mostly the values it tests; each latch structure as the latches leave it | `lsr.w #4,D0` made `#5` (the cycles) |
| IN1 copy | 0x3b10a..0x3b12c | | |
| Coin debounce | 0x3b31a..0x3b362; its cycles compared | A1 one of the four coin structures, D0.w one input's bit, any press count | |
| Coinage decode | 0x3b2e4..0x3b31a | | `andi.w #$7,D0` made `#$3` (slot 1's coinage word) |
| Control outputs | 0x3b654..0x3b674, 0x3b6a2..0x3b6c6 | | |
| Latch reset | 0x3b6c6..0x3b72a | | |
| Decimal count-up | 0x3bb5c..0x3bb74, any bytes; 0x3bb34..0x3bb48, any count | the number in work RAM; for the counted one, digits 0 to 9 | |
| Coin slot | 0x4827c..0x48326 | the credits two digits, the sound queue's write index even, any coin structure | |
| Slot 7's task | 0x4813e..0x4834e, from its entry and the eight places it goes on after a sleep or a trap, to its next trap | a task on its own stack (0xff8622); the credits and queue as above; the input byte's pointer in RAM or ROM; in a pulse, the loop's count, mask and structure in step | `addi.b #$f,D0` made `#$e` (RAM 0xff8e51, the random state); `cmpi.w #$9` on the credits made `#$8` |

The registers are compared at every exit, except that the button latches, the IN1 copy and the coin debounce declare D0, D1, A0, A1 and the flags dead: the vblank handler restores them.

The seam runs slot 7's task in the parts the original's traps cut it into. So that the engine's own task (`Random::run`) is checked and not only its parts, the seam also runs it from the same place and requires the same memory, sleep and resume point.

**What the tests changed.** The coin slot (`coin_slot_step` then, `CoinSlot::count_coin` since #34) skipped a coin whose credits (+3 of its structure) were negative; the original counts them unsigned, until the credits reach 9. The game never gets there, because the coinage table's counts are 1 to 9, which the test checks. The translation now does what the original does.

**Unrun code in this area.** How each could be reached is read from the code; none of it has been tried in MAME.

- 0x3b0a0..0x3b0a4, no latches in a fight scene whose game mode is not 1, 2 or 4. The program writes only 1, 2 and 4, so it needs the fight scene with the mode still 0 from the RAM clear, which nothing sets up.
- 0x3b35a..0x3b35c, a coin input held for more than 100 frames.
- 0x3b41e..0x3b426 and 0x3b4d4..0x3b4dc, a stronger button of the same kind pressed while a weaker one is held.
- 0x482b2..0x482b4, a coin waiting in one slot when the other has just brought the credits to 9.
- 0x482c0..0x482ca, that coin still waiting in slot 1 when a start takes the credits below 9 again, before a slot with none waiting has switched the coins back on.
- 0x3bb34..0x3bb48 is dead: no call, branch or pointer reaches the counted count-up.
- 0x3bb70..0x3bb74, the count-up's carry, is dead: apart from 0x3bb34, only the credits use it, and they stop at 9.

**Report sites.** The subsystem has none left: no routine in it reports an untranslated address.

## Pass 2: the inputs, coins, DIP settings and random state (#34)

The subsystem is lifted into its own module, `crates/sf-engine/src/inputs/`, out of `tasks.rs` and `fighter.rs`:

| File | What |
| --- | --- |
| `layout.rs` | the subsystem's ROM tables |
| `state.rs` | since #47, its state in types: the coin slots, the credits, the two control words, IN1's copy, the button latches and the random state, with their load from the original's layout and their projection to it |
| `buttons.rs` | `ButtonLatch`, one player's punches or kicks: its place in the ports and in RAM, its frame, its cycles; the scene's choice of latches; the IN1 copy; the reset |
| `coins.rs` | `CoinSlot`: the debounce and its cycles, the coins counted into credits, the coin counter's pulse; the service credit; the coinage decode |
| `outputs.rs` | the coin and the auxiliary control |
| `decimal.rs` | the count-up of a decimal number |
| `random.rs` | the random state's step and `Random`, slot 7's task |

#34 left the state in work RAM in the original's layout, for the unlifted subsystems. Since #47 it is in types ([ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)), and the harness starts both sides from what the types hold. `Random::Pulse` now holds its coin slot where it held the original's D1, D2 and A1, so its checksum tag is `Random.v2`.

Five quirks are kept, each with a comment saying so:

- A coin held for one frame counts. The original seems to ask for two, but it compares the word of the held frames and the pending coins with 2, not the byte.
- Light and medium held together read as heavy: the two bits make 3.
- A coin slot's award is a signed byte counted as an unsigned word, so a negative one would run to the credit limit. No coinage setting has one.
- The decimal count-up does not know where its number starts, so all 9s would carry into the byte before it. The credits stop at 9.
- The counted count-up, which nothing calls, takes 0 as 256.

The differential tests pass unchanged. The ledger shows all 1,362 inputs code bytes in pass 2.

## Pass 1: the game flow (#35)

Every code byte of the game flow subsystem is now in pass 1: 8,308 bytes, 102 of them unrun by any recording, all checked against the original in `tests/flow.rs`: the attract mode, the start screen and the country select, the round's start, fight and end, the match's end, the continue and the game over, the ranking and the name entry, the round timer, and the watch for a second player.

**A task checked a step at a time.** Most of this subsystem is one task, slot 1's, which sleeps in 142 places. The engine keeps a place as a continuation (`Flow`); the original keeps it as a program counter and saved registers on the task's stack. `sf_engine::seam::places` gives, for each continuation, where the original stands: its resume address, the registers the task still reads, and what it has pushed. `tests/routines/steps.rs` then runs one step from each place:

1. It builds the sleep's frame on the task's stack from the place, with every register the task does not read random, and starts the original at 0x3b254, just woken.
2. The original runs, every routine it calls included, to its next `trap #2`. A spawn or a kill on the way (`trap #0`, `trap #1`) goes through the program's own handlers (`Entry::task`).
3. The engine runs the same step with its own task code, not a copy of it.
4. The memory, the text layer, the palettes, the output registers and the frames slept must match. The original must also stand at the place the engine's next continuation names, its registers and stack included.

So a step also runs code of other subsystems (the fighters, the display). That code is compared here, but it is not counted: its own pass covers it.

The starting memory is random within what the program keeps in range, or a frame of a game the engine plays from power-on with random inputs (one player, two, and P2 alone against the CPU). The steps that run the fight itself only start from such a frame. All of the flow's code runs in these steps except one instruction, declared dead.

| Routine | Original | States | Broken copy |
| --- | --- | --- | --- |
| Slot 1's task | 0x3ccae..0x3ce54, 0x3dec2..0x3f374, 0x42332..0x427e2: its two entries, its 142 places, and the 6 last sleeps of the bonus stages, which come back to it | 200 each | `move.w #$82,-(A7)` made `#$81` (the place) |
| Name-entry cursor | 0x427e2..0x429f2, called by the effect stream, followed through 60 name entries of up to 80 steps each | | |
| Round timer, slot 0 | 0x3f4de..0x3f7b0 | 6,000 | `cmpi.b #$12` on its frames made `#$11` |
| Challenger watch, slot 3 | 0x3f374..0x3f4de | 6,200 | `ble` on the buy-in made `blt` |
| Clears | 0x3b930..0x3b96c, 0x3b9bc..0x3b9f0 | 2,000 for each entry | |
| Byte compares, top score | 0x3baf6..0x3bb34, 0x3ba84..0x3bac2 | 2,000 for each entry, 4,000 | the "above" return, `#$8` made `#$6` (the exit) |
| Decimal count-downs | 0x3bb74..0x3bb98, 0x3bb48..0x3bb5c | 2,000 for each entry | |

**What the tests changed.** Three translations differed from the original:

- The round timer counted a second when its frame count was at or past the limit; the original only when it is equal. The count starts below the limit and goes up by one, so no game shows it.
- The top score skipped the CPU's structure; the original does not check whose score it is.
- The demo's round start waited while the scene mode's event bit was set; the original goes straight on (0x3e712).

**Unrun code in this area.** How each could be reached is read from the code; none of it has been tried in MAME.

- 0x3ba9e..0x3baa2: a player's score exactly equal to the top score.
- 0x3ed16..0x3ed1c: a double knock-out in the attract mode's demo fight.
- 0x3ede2..0x3ede8: the demo fight's time running out with both fighters' health equal.
- 0x42450..0x42454 and 0x42468..0x42470: a final score exactly equal to one in the ranking. It goes in below it, or nowhere when it equals the tenth.
- 0x42866..0x42870 and 0x428a4..0x428b2: the name entry's cursor moved down off the last row, or right off the last column.
- 0x3b930..0x3b934 and 0x3b944..0x3b964 are dead: the clears of 12, 16, 32 and 64 words and of the caller's count, which nothing calls.
- 0x3bb06..0x3bb0e is dead: the 15-byte compare, which nothing calls.
- 0x3cd76..0x3cd7c is dead: a title block's sound. The three blocks at 0x3cdc8 have none, which the test checks.

**Report sites.** No code of the subsystem is left untranslated. The reports that remain are for values the program never stores: another continuation in the watch's two, and a sixth country in the bonus table at 0x3efb0.

## Pass 2: the game flow (#36)

The subsystem is lifted into idiomatic Rust in `crates/sf-engine/src/flow/`, out of `tasks.rs` and `fighter.rs`:

| Module | What it holds |
| --- | --- |
| `mod.rs` | `Flow`, the places slot 1 sleeps in; its step from one to the next; the wait for slot 2's screens |
| `layout.rs` | the RAM fields, ROM tables, texts, palettes and sounds, by name |
| `attract.rs` | the title, the logo, the ranking and the demo |
| `start.rs`, `select.rs` | the start screen; the select of two or four countries |
| `stage.rs` | a country, the players' places, the next opponent, a round's set-up |
| `round.rs`, `outcome.rs` | the fight's loop and the challenger; knock-outs, time over, who wins the round |
| `match_end.rs`, `continuation.rs` | where the game goes after a match; the continue and the game over |
| `ranking.rs` | the place in the ranking, the name entry and its cursor, the table |
| `timers.rs` | slot 0's timers: TIME, and `Countdown`, the four in seconds and hundredths |
| `watch.rs` | slot 3: INSERT COIN, and the watch for a second player |
| `objects.rs`, `numbers.rs` | clearing objects; the compares, the count-downs and the top score |

A step takes a place and returns the next one with its sleep, so no function changes the task behind its caller's back. The three copies of the round's set-up, one for each game mode, are one function, and so are the two country selects' openings.

At #35 the state stayed in work RAM in the original's layout. Since #49 it is in types (`state.rs`, `timers.rs`; [ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)). The bonus stages' and the ending's places are still in `Flow`, under their old names; their code stays in `tasks.rs` until its own subsystem is lifted (#46). The values in `Flow` are the same, so its checksums are too.

Known quirks are kept, each with a comment saying so:

- TIME steps only when its frame count equals the limit. One past it would go round through 255.
- The round's end looks at TIME before the knock-out, so a knock-out on the last tick is judged by health.
- With no two wins in three rounds and as many each, nobody wins the match: a one-player game is lost, a versus game is over for both.
- The country select's countdown has two start bits, and any other bit beside the select's makes it the bonus stages' ten seconds.
- The countdowns go on counting passes after they have run out.
- A second player's start button alone starts a two-player game.
- The select of two countries compares the whole input byte, so a direction does nothing while a button is held; and it erases another heading than its own, a row lower, which leaves the upper half of its own.
- The new ranking entry's blink erases more cells than the entry has.
- The limits on continuing and on joining compare signed bytes.
- The top score is checked for the CPU's side too.
- The decimal count-down does not know where its number starts, and the counted one takes 0 as 256.

The differential tests pass unchanged. The ledger shows all 8,308 game flow code bytes in pass 2.

## Pass 1: the display (#37)

Every code byte of the display subsystem is now in pass 1: 5,490 bytes, 448 of them unrun by any recording, all checked against the original in `tests/display.rs`: the screen events, the text blocks and digits, the decimal arithmetic, the palette load, the scroll and layer registers, the effects and the camera.

The screen events are slot 2's task. The test asks for each of the events 2 to 11 and follows it a step at a time, as in #35, from the poll that takes it to the poll after it: both sides run each step, and the original must sleep where the engine's continuation stands (`seam::places`). The typewriters are followed the same way, from cell to cell. The rest are routines, called.

| Routine | Original | States | Broken copy |
| --- | --- | --- | --- |
| Screen events, slot 2 | 0x3f7b0..0x402ee | events 2, 3, 4 and 11 followed 192 times each, the others 24 | `addi.w #$80` in the wipe made `#$82` (the text layer) |
| Text blocks, single cells and 2 x 2, written, typed and erased | 0x3bb98..0x3bdce | 2,000 for each entry, 300 blocks typed at each typewriter | |
| Digits, hex digits | 0x3bdce..0x3bed2, 0x3bffc..0x3c034, 0x422ec..0x42332 | 2,000 for each entry | |
| Round markers, health bars, the announcement's blank | 0x3bed2..0x3bf5a, 0x422ba..0x422d0 | 2,000 each | |
| Decimal sum, difference, test for 0, binary to decimal | 0x3ba0e..0x3ba84, 0x3bac2..0x3baf6, 0x3bf5a..0x3bfbc | 2,000 for each entry | a carried digit's `#$a` made `#9` |
| Byte clears | 0x3b96c..0x3b9bc | 2,000 for each entry | |
| Palette load, layers, scroll | 0x3b5f8..0x3b654, 0x3b674..0x3b6a2 | 2,000 for each entry and each place it wakes | |
| Stage set-up, palettes and drift, an event asked for | 0x422d0..0x422ec, 0x436b8..0x436e8, 0x43748..0x43778, 0x437d8..0x4384a, 0x438ea..0x4392c | 2,000 each | |
| Effects | 0x42d22..0x42d6e, 0x42dd2..0x430b6, 0x43234..0x43348 | 2,000 for each routine, their streams synthesized, with every kind of entry | `move.w #$b` made `#$a` (the last slot) |
| Camera | 0x4392c..0x43b56 | 10,000, and 2,000 for its room | `subi.w #$180` made `#$181` (the scroll) |

The effects are checked with their collisions off; the collisions are the hits' (#41).

**What the tests and the reading changed.**

- The palette load's repeat, while the system port's bit 6 is low, is translated in the boot and the service screen, which reported it.
- The CPU's score is added to and drawn like a player's. The translation skipped both; the original does not check whose score it is. The sum (0x3b9f0) is the hits' code, but the drawing reads it, so it is corrected and checked here.
- After a call in an effect's stream, the original goes on in one of three ways, by the call: at the next entry whatever it is, at an entry that is not a call, or at a frame. The translation had one. No stream in the ROM shows the difference.
- The 2 x 2 text writer has its typewriter entry, and the effect handler at 0x4333a is translated. Neither is used.

**Unrun code in this area.** How each could be reached is read from the code and the ROM's data; none of it has been tried in MAME.

- 0x3b602..0x3b61c: the palette load again, if the system port's bit 6 reads low. MAME's port has nothing on it and reads it high.
- 0x3bf60..0x3bf62: a round's winner with no health left, whose vitality is then 0.
- 0x42e26..0x42e2a, 0x42f26..0x42f2a, 0x42f7a..0x42f7e and 0x43066..0x43068: an effect asked for with all 12 slots in use.
- 0x42f06..0x42f18: an effect turned into a small one. 0x42fa4..0x42fa8 and 0x42fb4..0x42fc0: a small effect spawned flipped, or with an owner to hit.
- 0x4391a..0x4392c: the stage's drift going round, 2,560 frames after the stage was set up.
- 0x439d4..0x439ea, 0x439fe..0x43a0e, 0x43a1c..0x43a34 and 0x43a4a..0x43a58: both fighters asking for a scroll the same way in one frame, by the same amount or the first by more.
- 0x43ada..0x43ae2 and 0x43b2c..0x43b34: a scroll cut short because it would put the fighter who stays behind over the edge of the screen, facing one way or the other.
- 0x43a7c..0x43a84 is dead: a scroll below 0, tested by taking 0 away, which never borrows. It is declared dead in the test.
- 0x3b97c..0x3b9b4 is dead: the clears of 7 to 19 bytes, which nothing calls.
- 0x3ba4a..0x3ba84 and 0x3bac2..0x3bada are dead: the decimal difference, and the tests of 16, 8 and 5 digits for 0. Nothing calls them.
- 0x3bc36..0x3bc3e and 0x3bcd2..0x3bcdc are dead: the 2 x 2 typewriter, which nothing calls.
- 0x3bc8c..0x3bcaa, 0x3bcf0..0x3bcfa and 0x3bd88..0x3bd90 are dead with this ROM's data: a 2 x 2 block with more than one row, or written with more than one blank running. All 12 blocks the callers name have one row, and the ones written have no longer run.
- 0x3bdce..0x3bde6 and 0x3bea8..0x3beb4 are dead: blanked digits, 8 and 4 of them, which nothing calls.
- 0x4333a..0x43348 is dead: an effect's collision handler that no template names.

**Report sites.** No code of the subsystem is left untranslated. Two reports remain, for values the ROM never has: an event outside 2 to 11, whose place in the table at 0x3f7d8 is 0, and an effect stream's call to a routine other than the six it names.

## Pass 2: the display (#38)

The subsystem is lifted into idiomatic Rust in `crates/sf-engine/src/display/`, out of `tasks.rs` and `fighter.rs`:

| Module | What it holds |
| --- | --- |
| `layers.rs` | the two scrolls and the graphics control, through their copies in RAM; the palette loads; the stage's place and drift |
| `text.rs` | the text layer, text blocks and their typewriter, hex digits |
| `decimal.rs` | decimal numbers: sum, difference, from binary, test for 0; drawing them |
| `hud.rs` | the scores, names, credits and TIME, the health bars and round markers, the tally's numbers |
| `screens.rs` | `Screen`, the places slot 2 sleeps in; its step from one to the next; the wipes, the announcement, the draw, the slow motion, GAME OVER |
| `intros.rs`, `results.rs` | the map, the country and the next opponent; who won the round, the tally, the match's cards |
| `effects.rs` | the effect objects, their fields by name, and their streams |
| `camera.rs` | the camera, and the room it leaves the fighters |

One writer types both sizes of letters. The camera's six cases are one: it takes the greater of two requests the same way, and the difference goes to the other fighter. An effect's collisions stay in `fighter.rs` with the hits (#41).

At #38 the state stayed in RAM in the original's layout. Since #49 the scrolls' copies, the camera and slot 2's event are in types, and since #51 the effects (`state.rs`; [ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)). The values in `Screen` and `TextWriter` are the same, so their checksums are too.

Known quirks are kept, each with a comment saying so:

- A winner's vitality counts one point too many in the tally, unless its lowest four bits are 0: the table's row for them has no shift, and the count is made one less only after a shift.
- The camera's test for the stage's start takes 0 away and never stops it; a place before the start stops it as one past the end.
- The room to the left is measured from where the scroll would take the fighter, to the right from where the fighter's own request does.
- The drift steps only when its frame count is exactly 4.
- The search for another projectile does not go round after the last slot in its first step, and looks into the fighter's objects.
- An effect stream goes on after a call in one of three ways, by the call.
- The CPU has a score, summed and drawn like a player's.
- The tally draws TIME twice, the first time only when it is not 0.

**The start from a recording.** Each step's test now also reads the place back from the original's work RAM, as the engine does for a recording it starts from (`Scheduler::from_fixture`). In the middle of an announcement's wipe it read another register for the column, and a fixed tile; that is corrected.

The other differential tests pass unchanged, and one more state is tried: the CPU's win of a match. The ledger shows all 5,490 display code bytes in pass 2.

## Limits

- The translation's cycles are compared only where it counts them. Most of `sf-engine` doesn't yet. Pass 1 of each ticket decides what a routine's translation reports.
- The exits stop the original at the trap or the vblank. What the scheduler or the vblank handler then does is a routine of its own, checked on its own.
- The states are random under the preconditions. A precondition that is too narrow hides a path, and the coverage check finds that only when the path's instructions never run.
- The bus cycles' order and the intermediate values of a read-modify-write are not compared, only what each side leaves.

## Adding a routine

1. Find the routine's ranges in the code map, its entry and how it ends (`rts`, `rte`, a trap, the vblank).
2. Write its preconditions from the program's invariants (the base registers, the indexes it keeps in range, the stack and the mode), each with its reason.
3. Write the translation side: a closure that takes `Translation` (the registers, the engine's view, the output words), runs the translation and returns its exit and its cycles if it counts them.
4. Declare the registers dead at its exit, with their reasons.
5. Run `sf_m68k_diff::check` over enough states, then `coverage` over its ranges, and add a broken copy for each kind of difference the routine can make.

## Pass 1: the fighters (#39)

Every code byte of the fighters subsystem is now in pass 1: 6,296 bytes, 170 of them unrun by any recording, all checked against the original in `tests/fighters.rs`.

| Routine | Original | States | Broken copy |
| --- | --- | --- | --- |
| A frame of both fighters: their order, a move's frames, what its stream calls, the poses, the swap of their objects | 0x429f2..0x42d22, 0x3b828..0x3b900, 0x43b6a..0x43bda, 0x442e2..0x4451a, 0x452e0..0x45630, 0x4594c..0x45af0 | 40,000 | a held attack's `ori.b #$40` made `#$20` (the fighter's state) |
| Input handler, command trackers | 0x402f8..0x40bd4 | 60,000 | the trackers' `#$12` frames made `#$11` (the player) |
| The strength tables | 0x40b72..0x40bd4 | 2,000 for each button | |
| Start of a move, the fighters placed for a round | 0x44114..0x44174, 0x441b0..0x442e2 | 2,000 for each entry | |
| Centres, clamps, pushing apart, facing | 0x43bda..0x43e82, 0x43fa8..0x44114 | 2,000 for each entry | `subi.w #$180` made `#$181` (the fighter's place) |

The streams are synthesized in RAM, with every kind of entry and every routine a stream calls in this subsystem; a jump's attack goes on in the ROM's own frames. The hits (#41) and the CPU's follow-up (#43) are kept out: no fighter that attacks meets one that can be hit. All the registers the input handler touches are restored; the fight's frame leaves D1, which one caller reads.

**What the tests and the reading changed.**

- The pushing apart compares signed words, as the original does. The translation took the sign of the difference, which is not the same for fighters 32,768 pixels or more apart. No fight gets there.
- A command tracker is given up at exactly 18 frames, not at 18 or more. Its count never passes 18.

**One deliberate addition.** A pose with the attribute 0x200 is drawn upside down, its rows taken from the bottom up. The original has no such case and would draw the rows as they come. `no_pose_is_upside_down_or_too_big` walks the ROM's move headers, jump attacks and CPU records, over 1,300 frames, and finds none with it, so the states leave it out. Since #52 it also checks that none has more than the 24 cells a fighter's place holds.

**Unrun code in this area.** How each could be reached is read from the code and the ROM's data; none of it has been tried in MAME.

- 0x4048a..0x4049a: a fighter who turns by the stick, in the scenes 0x40 and 0xc0, turning to the right.
- 0x40844..0x4084e and 0x40858..0x40862: a crouching fighter turning because the other has passed over, to the left or the right.
- 0x42c92..0x42ca0: a kick held through a jump, given back to the player as the jump ends.
- 0x43c46..0x43c4e: a fighter thrown by a hit over the top of the screen.
- 0x45320..0x45324, 0x4535a..0x45362, 0x453f6..0x453fa and 0x45430..0x45438: at a jump's apex, an attack held too weak for its table (Ryu's and Ken's).
- 0x454ae..0x454c6: the effect 0x1871c without its sound.
- 0x45624..0x45630: a light crouching punch, which has no extra hold.
- 0x4594c..0x4596e: Geki vanishing in smoke.
- 0x45982..0x45986: Geki's throw with TIME at exactly 5. 0x459ea..0x459f4: his throw from under 88 pixels away.
- 0x45a58..0x45a5c: Geki's teleport to the third of its places.

## Pass 2: the fighters (#40)

The subsystem is lifted into idiomatic Rust in `crates/sf-engine/src/fighters/`, out of `fighter.rs`:

| Module | What it holds |
| --- | --- |
| `state.rs` | since #52, the two fighters, their boxes and the buffer of their swap |
| `layout.rs` | the values a fighter's fields take, by name; a move's header, its stream's entries and frames |
| `input.rs` | what the stick and the buttons make a fighter do; the attract mode's recorded input |
| `commands.rs` | the three specials' commands and their trackers; the move a button's strength picks |
| `moves.rs` | the start of a move, a frame of the fight, the end of a move |
| `calls.rs` | what a move's stream calls: postures, sounds, the top of a jump, projectiles, the spins |
| `pose.rs` | the cells a pose is drawn with, its centre, its turning round, the swap of the two fighters' places |
| `place.rs` | the pushing apart, and the edges of the screen |
| `options.rs` | what the optional fixes change of the input; none of it is the original's |

Right and left are one case, forward or back, and so are the three ways to jump, and the punch and the kick. The original has the code once for each, and a copy of the strength tables for each direction. The CPU's follow-up (0x45630) stays in `fighter.rs` with the CPU (#43), and the hits with theirs (#41).

At #40 the fields stayed in object RAM in the original's layout. Since #50 the players, with their trackers, are in types (`player.rs`), and since #52 the fighters (`state.rs`; [ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)).

Known quirks are kept, each with a comment saying so:

- The pushing apart adds the upper body's reach up and the lower one's reach down, and takes the other fighter to face the other way.
- The guard with the stick to the left ends the commands and the pressed buttons; to the right it does not.
- With the stick to the left, a Hadoken becomes the Tatsumaki if that command is done too.
- After a Shoryuken its tracker keeps its stage, until the stick leaves down-forward.
- An impossible direction (left and right at once) reads past the commands' table of directions.
- A kick at the top of a jump clears the player's punch, not its own latch.
- With the stick let go, a move goes on to its end if either of its number's two lowest bits is set. The end of a move looks for a jump by three bits of its number.
- Geki never throws the second of his shurikens alone.
- The recorded input's strengths go to P1, whichever player it is read for.

The end of a round no longer runs the input of a CPU that has Ryu's moves: the original runs it for no CPU, and the feature that gave the CPU those moves went in milestone 0. The commands' trackers are always in the player's own structure.

The differential tests pass unchanged. The ledger shows all 6,296 fighters code bytes in pass 2.

## Pass 1: the hits (#41)

Every code byte of the hits subsystem is now in pass 1: 10,758 bytes, 4,194 of them unrun by any recording, all checked against the original in `tests/hits.rs`.

| Routine | Original | States | Broken copy |
| --- | --- | --- | --- |
| A fighter's attack: the two boxes, the frame's hit function, the score, the damage, the reaction | 0x43e82..0x43fa8, 0x45af0..0x4813e, 0x3b9f0..0x3ba0e, 0x3c034..0x3c0a6, 0x4451a..0x44860 | 400 for each of the 101 hit functions | a light punch's guard, `cmpi.b #$4` made `#$5`; the CPU's reaction, `subi.w #$30` made `#$31` |
| An effect's collisions and their handlers | 0x42d6e..0x42dd2, 0x430b6..0x43234, 0x43348..0x436b8 | 20,000 | a guarded Hadoken, `andi.b #$20` made `#$10` |
| The health as a number | 0x3c0b0..0x3c0c4 | 2,000 | |

The attacks are entered at the box test, as the fight enters them, so each hit function is run from there. The effects are entered at their frame (0x42d22), with the handlers in the places the ROM's templates have them.

**What the tests changed.** Each of the first two was put back for a run, and the tests failed on it.

- Geki's shuriken goes through a fighter who is down. The translation looked at Geki, not at the fighter it reaches.
- The boxes are compared signed, as the original does. The translation took the sign of the difference, which is not the same for fighters 32,768 pixels or more apart. No fight gets there.
- Two of the effects' handlers, 0x43396 and 0x434d6, were translated but had been taken for data, and so had 0x3bfe4 in the display, which nothing calls and which was not translated. It is now, and `tests/display.rs` checks it.
- Two hit functions were missing, 0x45b7e and 0x45b88, and the split between code and data had them as data ([the decisions](code-data-split.md#the-decisions-in-decisionstoml)). They are the hits of a standing punch that Ryu and Ken both have whole, as their move 0xe. The strength tables go from the light punch (0xd) to the medium (0xf), and never pick it.

**Unrun code in this area.** How each could be reached is read from the code and the ROM's data; none of it has been tried in MAME.

- Of the 101 hit functions 39 have never been run. 35 are of attacks in the CPU's decision tables (0x1cce6 to 0x37d64), so each takes that opponent, and the attack landing: one of Geki's, three of Mike's, seven of Joe's, six of Lee's, six of Gen's, three of Birdie's, four of Eagle's, two of Adon's and three of Sagat's.
- 0x463ae is the later part of Ryu's light or medium kick in a jump straight up (the frame at 0x183c), landing after the kick's first part has missed. Ken's has been run.
- 0x47838 is a jump kick of Birdie's that no table names: its frames (0x117fe..0x1199f) are left over. 0x45b7e and 0x45b88 need move 0xe, which nothing picks.
- In hit functions that have run: the guard against each attack, the strengths above 3 of a crouching punch (0x45d3a, 0x45d58), and the depths of a hit that no recording had.
- 0x43396: an attack that meets Geki's shuriken, or his smoke. 0x434d6: a projectile of template 0x1871c, which no stream makes.
- 0x43216: two projectiles that meet, the other one the higher. 0x434ac..0x434ca: a Hadoken ended by the CPU's attack, in the last three countries.

## Pass 2: the hits (#42)

The subsystem is lifted into idiomatic Rust in `crates/sf-engine/src/hits/`, out of `fighter.rs`:

| Module | What it holds |
| --- | --- |
| `boxes.rs` | a fighter's three boxes and a projectile's, and the three ways the original compares two |
| `attacks.rs` | the 101 hit functions as a table of four shapes with their constants: the spark, the damage entries, the guard that stops the attack |
| `damage.rs` | a damage entry, the points, the health and its bar, the move the fighter hit goes into |
| `projectiles.rs` | what an effect touches, and what the shurikens, the Hadoken, the Tiger Shot and the bonus stage's blocks do then |
| `options.rs` | what the optional fixes change of the hits; with none on, the original's rules |

A hit in the inner box always has the entry after the outer box's, for the CPU's attacks as well as the players', so the table names one address where `fighter.rs` had two. Since #52 the hits take fighters and boxes, not offsets in the object RAM.

Known quirks are kept, each with a comment saying so:

- Two fighters 32,768 or more apart would touch, as their places are compared signed. A projectile's are not signed, and two projectiles' sizes are added as bytes.
- Two edges on the same line touch for an attack, and do not for a projectile.
- Geki's shuriken has no guard, and one of Retsu's kicks has none.
- A projectile meets the target's attack box whether its frame can hit or not.
- Past the last country a guarded special's entry would be 255 bytes on, which is no entry.
- Of the bonus stages' blocks only the second stack's points go to the score; the others' are shown and never paid (corrected in #63: this said that the second counts twice).
- A player's stream word is signed and the CPU's is not.
- If the pose's hold is over when the fighter is hit, it is the steps left that are cut to two.
- What the fighter was doing when it was hit is written down, and nothing reads it.

The differential tests pass unchanged. The ledger shows all 10,758 hits code bytes in pass 2.

## Pass 1: the CPU opponent (#43)

Every code byte of the opponent subsystem is now in pass 1: 1,624 bytes, 46 of them unrun by any recording, all checked against the original in `tests/opponent.rs`.

| Routine | Original | States | Broken copy |
| --- | --- | --- | --- |
| The decision each frame: the turn, the wait, the range, the move | 0x40bd4..0x40d30 | 8,000 | too close, the next move, `move.w #$1` made `#$2` |
| The end of a stream: the wait, the reaction to an attack, the attack in range, another range | 0x45630..0x4594c | 20,000 | the reaction's roll, `cmpi.b #$20` made `#$21` |
| The CPU's moves, and the tables it decides by | 0x44860..0x44a40 | 1,000 and 2,000 | the later routes' moves, `addi.w #$c0` made `#$c2` |

The translation was right in every state; nothing in it changed but one routine cut in two, as the original has it.

The decision reads its tables by a word of which it loads only the low byte. The tests leave the byte above it clear. That was not read from the code: it is so in every recording, as the CPU would otherwise take its moves from other memory and the comparisons with MAME would fail.

**Unrun code in this area.** How each could be reached is read from the code; none of it has been tried in MAME.

- 0x40c24..0x40c3c: the CPU stands facing right, and the player is on its left again.
- 0x40c68..0x40c6e: the CPU is down for good, and its last move is over.
- 0x44916 and 0x449c4: the tables of a game started in the USA, or in the country numbered 3 of the four-country select; the first of the two above the lowest difficulty only.
- Dead: 0x456a0, which the branch before it goes round, and 0x44a08, a branch after a return.

## Pass 2: the CPU opponent (#44)

The subsystem is lifted into idiomatic Rust in `crates/sf-engine/src/opponent/`, out of `fighter.rs`:

| Module | What it holds |
| --- | --- |
| `mod.rs` | the decision of a free fighter, and what it goes on to at a move's end: an attack, an answer to an attack, another range |
| `tables.rs` | the tables it decides by, by name, and where each is copied from |
| `state.rs` | since #53, those tables in types, with a type for each kind of record |
| `options.rs` | what the optional fixes change; none of it is the original's |

The original computes each table's row on its own, by shifts, a multiplication and a count. They all come to the same: the difficulty, and four rows further on for a game started in the USA or the country after it.

Known quirks are kept, each with a comment saying so:

- On the lowest difficulty a game started in the USA has the other route's moves by distance.
- The frames the CPU stands before a decision are counted in the byte that is also the height of the inner box.
- When it is to look whether the player is in its range, it compares only the distance's low byte, but the whole of it when it is to attack.

`fighter.rs` now has the original's memory as the engine sees it, and what the optional fixes change of a fighter's boxes and frames.

The differential tests pass unchanged. The ledger shows all 1,624 opponent code bytes in pass 2.

## Pass 1: the rest (#45)

Every code byte of the rest is now in pass 1: 8,402 bytes, 166 of them unrun by any recording. With it all 43,862 code bytes of the game program are checked against the original. The tests are in `tests/rest.rs`; the places the tasks sleep at are in `seam/places/rest.rs`.

| Tasks | Original | States | Broken copy |
| --- | --- | --- | --- |
| The timing stages, both copies | 0x40d30..0x4159e, 0x41a02..0x41f5e | 200 of each place | the power meter's last pictures, `move.w #$4` made `#$3` |
| The breaking stages, both copies | 0x41740..0x41a02, 0x41fe6..0x422ba, 0x44174..0x441b0 | 24 stages followed from the match before them, up to 400 steps each | |
| The ending: scenes, message, staff roll | 0x44a40..0x44c1c | 100 of each place, 8 of each letter typed | the message's sound, `#$d` made `#$c` |
| The attract mode's demo, its start and its ends | 0x3ce54..0x3cebc | 200 of each place around it | |
| The service mode's screens | 0x3b5c8..0x3b5f8, 0x483f8..0x492b2 | 20 of each entry, 300 of each place | the menu's last item, `cmpi.b #$7` made `#$6` |
| The RAM test, from the reset's jump | 0x3b02a..0x3b030, 0x4834e..0x483f8 | 3 whole, 2,000 of a word that fails | |

**What the tests found.**

- The timing stages add the winnings to the player's score without asking whether a game goes on. The translation asked, and added nothing in the attract mode. The stages only come in a game, so no recording could show it.
- 0x48dd6..0x48dea was in the code map as code. It is the scroll test's table of five text blocks: the `bsr` before it only jumps over it, and its return address is never used. A decision by hand makes it data ([code/data split](code-data-split.md)).
- A comment had the RAM test's two results the wrong way round: the work RAM's mark is the one drawn at 0x8006be.

**Taken as given.** These were not read from the code of the routine; the tests start with them.

- The ending chooses its first scene by a word of which it loads only the low byte. The tests leave the byte above it clear.
- The auxiliary control's port has what its copy in work RAM has. The engine keeps only the copy, as the board does nothing with the port.

**A word left behind.** A punch that lands while the power meter counts its last pictures leaves the count on the task's stack until the task ends. Nothing reads it. The engine keeps no stack, so the tests allow the word there and require nothing of it.

**Report sites.** No code is left untranslated. The one report that remains here is for a meter step the program never stores.

**Unrun code in this area.** How each could be reached is read from the code; none of it has been tried in MAME.

- 0x40d4c, 0x41508, 0x41776, 0x418c4, 0x41974, 0x41a1e, 0x4201c, 0x4217c, 0x4222c, 0x44192 and 0x44b52: the second player's side of a bonus stage or of the ending's message, for a game won by player 2 alone.
- 0x41072: a punch while the power meter is in its first or second part, whose wind-up takes more than one step.
- 0x41d6e and 0x41d84: enough strength in the second timing stage to look past the first result.
- 0x4192e and 0x421e6: more broken in a breaking stage than its full score.
- 0x48382, 0x48462 and 0x48472: a RAM word that fails the service mode's test, and the mark drawn for it. The engine's RAM never fails, so the harness enters the first of them directly.
- Dead: 0x48c7a, the sprite test's slot for two directions held at once. The compares before the jump let only one through.

## Pass 2: the rest (#46)

The last subsystem is lifted into idiomatic Rust, out of `tasks.rs`. The bonus stages, the ending and the demo are part of slot 1's flow, in `crates/sf-engine/src/flow/`; the service mode is a module of its own, `crates/sf-engine/src/service/`:

| Module | What it holds |
| --- | --- |
| `flow/timing.rs` | the timing stages: the power meter, the punch, what breaks, the watchers |
| `flow/breaking.rs` | the breaking stages: ten seconds against stacks of blocks |
| `flow/bonus.rs` | what the two kinds share: the winnings, the player, the way out |
| `flow/ending.rs` | the ending's scenes, its message and the staff roll |
| `flow/attract.rs` | the demo's start and its end, beside the rest of the attract mode |
| `service/ram_test.rs` | the RAM test, before the scheduler runs, and the time it takes |
| `service/input.rs`, `menu.rs` | the first screen (inputs, strengths, sounds) and the menu |
| `service/item.rs` | the seven tests, with `patterns.rs`, `characters.rs`, `sprites.rs`, `scroll.rs` and `outputs.rs` |
| `flow/state.rs`, `service/state.rs` | since #54, the bonus stages' and the service screens' state in types |

`tasks.rs` keeps what the scheduler needs of a task: which one an entry starts, how it runs, and how a recording's memory gives its place.

- Each stage, the ending and each service task has an enum of the places it sleeps in, whose values say what is left to do: the blinks left, the meter's next level, the output in turn. They held registers before.
- The original has the code of both kinds of bonus stage twice. Here each is once, over the tables that differ.
- The original keeps the meter's next step as a code address. The meter has thirteen levels, so the place has the level; the addresses remain in one table, for the restarts the ROM gives as addresses and for a recording's memory.
- The scroll test's two layers are one routine over a layer's addresses. So are the character and the sprite test's stick and colour.
- The RAM test's result says which memory failed, in place of the two halves of a register. The seam still gives the register. The patterns it fills the RAM with are no state of the game: the engine shows no frame while it runs, and the projection tells a recording's image taken then from a game's (`WorkRam`).

Known quirks are kept, each with a comment saying so:

- A breaking stage ends early on exactly the points there are. More would let it run on.
- In the sound test, a direction held counts every other look, and on the look that is passed over the button does not count.
- The sprite test takes five steps through a page, and the fifth shows what the next page's first does.
- The scroll test's last number on the side is a line too high.

`Flow`'s places in the bonus stages and the ending have other names and tags, so its checksums there differ from those of 0.36.0. They are compared within a run only, never stored.

The differential tests pass with the same states; only the names of the places changed in them. The ledger shows all 8,402 bytes of the rest in pass 2, and with them all 43,862 code bytes of the game program: none is in pass 1, none is not started.
