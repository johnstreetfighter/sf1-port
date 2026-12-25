# Plan for the music Z80 and 68000 lifts

Ticket sf1-decomp #13. This page records what the ADPCM proving slice taught (tickets #8 to #12) and breaks the two remaining lifts into tickets. The breakdown was approved and published as sub-issues of sf1-decomp #1, #22 to #46, with their blocking edges on GitHub.

## Lessons from the ADPCM slice

### Time

Wall-clock time from the previous ticket's commit, on 2026-12-21:

| Ticket | What | Time | Of which |
| --- | --- | --- | --- |
| #8 | Coverage ledger and ROM address index (all three programs) | 75 min | the code/data walk of the 68000 program |
| #9 | Z80 differential harness, proved on one routine | 22 min | an emulator switch (below) |
| #10 | ADPCM pass 1, every routine (420 code bytes) | 18 min | |
| #11 | RAM projection for the ADPCM program | 51 min | 37 min re-recording the eight sound-test captures |
| #12 | ADPCM pass 2, the lift | 19 min | |

The ADPCM program is small (420 code bytes, no RAM). The music program has 3,046 code bytes and 2 KiB of RAM; the 68000 program has 43,862 code bytes, 12% of them unrun. Scaled by code bytes alone, music is about 7 and the 68000 about 100 ADPCM slices. The harness and the projection are paid once per CPU, so the routine work is the part that scales.

### Failure modes, and what caught them

- **The oracle itself can be wrong.** The first Z80 emulator (iz80) mistimed five instruction forms. A test of the emulator against the documented T-states, written before trusting it, caught that, and the harness moved to the `z80` crate ([ADR-0004](adr/0004-z80-oracle-is-the-z80-crate.md)). The 68000 oracle needs the same check before its first routine.
- **The ROM address index inherited wrong ranges.** sf1-port's routine table gave the play routine channel 1's hold and release code. The harness's "every instruction ran" check found it.
- **A real translation bug, found only by loose states.** The translation kept each channel's continuation by register set; the original keeps it by channel (IX for chip 0, IY for chip 1). States the program "never reaches" exposed it, and then the ROM showed the program does reach them: a high sample number can move a voice to the other chip. Preconditions should be as loose as the program's own code allows, not as tight as its usual behaviour.
- **Random program tables test nothing.** Lazily synthesized memory has to keep the fixed ROM's tables as they are; only data the routine could receive from outside (banked samples, RAM, ports) may be random.
- **Dead registers depend on the exit.** One list per routine was too coarse; the start routine's A is dead only on its way back into the poll.
- **Tooling.** `cargo fmt --all` reformats about 50 files the repo has never formatted, so only the files a ticket touches get formatted. A test that listed directories depended on the platform's order and failed only on Linux. A `git add` that failed silently on a removed path left the identity audit reading an empty diff; the audit now runs on the staged diff after a check that it is not empty.

### Harness gaps the next programs hit

- **Memory.** The ADPCM program has no RAM, so the comparison of memory writes has only ever checked that there are none. The music program and the 68000 write RAM, including their stacks, which the translations don't model. The comparison should be of the RAM each routine leaves, with the stack below the stack pointer declared as not state, rather than of the write sequence.
- **Chip reads.** The ADPCM latch read is a plain value, replayed to the translation. The music program polls the YM2151's busy flag, which depends on time since the last write; the harness must replay each status read, and the timing of the polls is part of the comparison.
- **Interrupts inside routines.** Each ADPCM routine runs with interrupts off. The music program takes NMIs between blocks, and the 68000's tasks sleep mid-routine (trap #2) and resume a frame later. A routine's exits must include those points.
- **References need recordings.** The projection needed a new MAME recording of state the captures did not hold. Each projection ticket should expect a recording step, sized in advance.
- **Comparisons are cheap.** 1.8 million projected interrupts compare in about 6 s, and 20,000 differential states a routine in well under a second. Coverage, not run time, decides how many states are needed.

## The 68000 differential emulator

The candidates in Rust, as their own pages describe them on 2026-12-21:

| Crate | Version | Licence | Scope | Validation it claims |
| --- | --- | --- | --- | --- |
| [`m68k`](https://docs.rs/crate/m68k/latest) | 0.19.0 (2026-12-16) | MIT | 68000 to 68060; pure Rust | SingleStepTests' 68000 suite: "all 261,894 cases" match their fixtures' cycle and bus-access totals |
| [`r68k`](https://docs.rs/crate/r68k/latest) | 0.2.2 (2026-01-28) | MIT | 68000 only; a port of Musashi | Compared against Musashi with QuickCheck |

**Chosen: `m68k`** ([ADR-0005](adr/0005-68000-oracle-is-the-m68k-crate.md)), pinned to an exact version. Its claimed validation is against fixtures generated from real-hardware-faithful tests, not against another emulator, and it is maintained. Before any routine is checked with it, the harness ticket tests it the way #9 tested the Z80 crate: every instruction form the game program uses, against the documented cycle counts and flag results, including the cases the 68000 manual gives separately (the shift and multiply timings, `divs`/`divu`, the address modes' extra cycles). If it fails, `r68k` is the fallback, under the same test.

## Ticket breakdown

Each ticket ends in something that runs and is checked. "Pass 1" means every routine of the area, unrun ones included, in translation shape under differential tests, with the unrun routines listed with how they are reached or marked dead. "Pass 2" means lifted, with the projection comparisons and the kept differential tests still matching.

### Music Z80

1. **Music RAM projection.** sf1-decomp #22. The music program's state (its RAM, 0xc000-0xc7ff, and the registers that carry state between interrupts, if any) through a test-only projection; the frame-end RAM comparison of the sound tests reads it instead of the translation's RAM. Records the reference if the captures lack any of it.
2. **Z80 harness: RAM and the YM2151.** sf1-decomp #23. The music CPU's memory map in the harness (ROM, RAM, latch, chip ports); RAM compared as the image each routine leaves, the stack excluded; YM2151 status reads replayed with their times; NMIs as exits. Proved on the chip write routine (0x00fc), both busy paths, with a broken copy.
3. **Music pass 1: core and command intake.** sf1-decomp #24. Boot, the interrupt and its timer re-arms, the NMI's latch copy, the command intake, the special commands, stops, and the saved-tune copy.
4. **Music pass 1: sound-effect players.** sf1-decomp #25. The two players and their opcodes, slides and patch loads.
5. **Music pass 1: sequencer.** sf1-decomp #26. The channel ticks, event reading, notes and durations, the arithmetic helpers, patch loading and key-on. The ledger then shows the music program 100% in pass 1.
6. **Music pass 2.** sf1-decomp #27. The lift, all of it in one ticket if the proving slice's pace holds; split at the sequencer if it does not.

### 68000

1. **68000 differential harness.** sf1-decomp #28. ADR-0005 and the emulator test above; a test-only crate like `sf-z80-diff`; the game's memory map (program ROM, work and object RAM, the text layer, I/O); supervisor and user stacks; trap #2 sleeps and the vblank as exits. Proved on one leaf routine with a broken copy.
2. **68000 RAM projection.** sf1-decomp #29. The checkpoint comparisons read work and object RAM (0xff8000-0xffffff) through the projection instead of the engine's bus.
3. **Index the rest and map the subsystems.** sf1-decomp #30. Put the 222 code bytes not yet in the index under functions, and tag every index range with one of the subsystems below, with a byte count for each, so each pass-1 ticket's scope is fixed before it starts. Done: [the 68000 subsystems](#the-68000-subsystems).
4. **Pass 1 and pass 2 by subsystem, in dependency order.** Two tickets per subsystem, pass 1 then pass 2. Each pass-1 ticket also brings its subsystem's untranslated report sites into translation. A subsystem's pass 1 waits for the one before's pass 1; its pass 2 waits for its own pass 1, the one before's pass 2, and the projection:
   1. the task scheduler, vblank and power-on, which everything runs under (pass 1 sf1-decomp #31, pass 2 sf1-decomp #32);
   2. inputs, coins, DIP settings and the random state (task 7) (pass 1 sf1-decomp #33, pass 2 sf1-decomp #34);
   3. game flow: attract, the start screen, round start and end, continue and game over (pass 1 sf1-decomp #35, pass 2 sf1-decomp #36);
   4. the display: the text layer, screen events, the background scroll and the sprite list (pass 1 sf1-decomp #37, pass 2 sf1-decomp #38);
   5. fighters: movement, moves and frame records (pass 1 sf1-decomp #39, pass 2 sf1-decomp #40);
   6. hits: collision, damage, blocking and stun (pass 1 sf1-decomp #41, pass 2 sf1-decomp #42);
   7. the CPU opponent (pass 1 sf1-decomp #43, pass 2 sf1-decomp #44);
   8. the rest: bonus stages, the demo, the ending, the service mode, and any unrun code left (pass 1 sf1-decomp #45, pass 2 sf1-decomp #46).

### The 68000 subsystems

Ticket sf1-decomp #30. Every 68000 code byte is now in the ROM address index, and every index range belongs to one of the eight subsystems, through the span map `tools/reference/coverage/subsystems-maincpu.txt`. The ledger (`cargo run -p sf-ledger`) reports each subsystem's bytes, and `crates/sf-ledger/tests/ledger.rs` checks that every index range lies inside one span and that this table gives the ledger's counts. At 0.21.0 all of it was not started; at 0.22.0 the scheduler was in pass 1 (#31), and three spans had moved (below); at 0.23.0 the scheduler was in pass 2 (#32); at 0.24.0 the inputs were in pass 1 (#33); at 0.25.0 they were in pass 2 (#34); at 0.26.0 the game flow was in pass 1 (#35); at 0.27.0 it was in pass 2 (#36); at 0.28.0 the display was in pass 1 (#37); at 0.29.0 it was in pass 2 (#38); at 0.37.0 the rest is in pass 2 (#46), and with it all of the program; at 0.36.0 it was in pass 1 (#45), and all of the program in pass 1 or 2; at 0.35.0 the CPU opponent is in pass 2 (#44); at 0.34.0 it was in pass 1 (#43); at 0.33.0 the hits were in pass 2 (#42); at 0.32.0 they were in pass 1 (#41), with 200 code bytes the split had called data; at 0.31.0 the fighters were in pass 2 (#40); at 0.30.0 they were in pass 1 (#39), and ten bytes at 0x402ee, the end of a screen, moved from their span to the display's:

| # | Subsystem | What | Pass 1 | Pass 2 | Code bytes | Executed | Unrun |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `scheduler` | the task scheduler, vblank and power-on | sf1-decomp #31, done | sf1-decomp #32, done | 1,588 | 1,382 | 206 |
| 2 | `inputs` | inputs, coins, DIP settings and the random state | sf1-decomp #33, done | sf1-decomp #34, done | 1,362 | 1,304 | 58 |
| 3 | `flow` | game flow | sf1-decomp #35, done | sf1-decomp #36, done | 8,308 | 8,206 | 102 |
| 4 | `display` | the display | sf1-decomp #37, done | sf1-decomp #38, done | 5,524 | 5,052 | 472 |
| 5 | `fighters` | fighters | sf1-decomp #39, done | sf1-decomp #40, done | 6,296 | 6,126 | 170 |
| 6 | `hits` | hits | sf1-decomp #41, done | sf1-decomp #42, done | 10,758 | 6,564 | 4,194 |
| 7 | `opponent` | the CPU opponent | sf1-decomp #43, done | sf1-decomp #44, done | 1,624 | 1,578 | 46 |
| 8 | `rest` | the rest | sf1-decomp #45, done | sf1-decomp #46, done | 8,402 | 8,236 | 166 |

Hits is the largest and holds most of the unrun code: 3,864 of its 4,194 unrun bytes are in the frame hit functions at 0x46492..0x4812e, the copies of the hit shapes that the attacks' frames name (`attack` in `hits/attacks.rs`).

**The 222 bytes put in the index.** Six runs, none of them run by any recording, now have functions of their own. They are translations, not yet under differential tests; their subsystem's pass 1 puts them there.

| Bytes | What | Function | Subsystem |
| --- | --- | --- | --- |
| 0x3b28c..0x3b29a | an A6 check nothing calls, ending in a deliberate F-line crash | `scheduler::supervisor::io_base_check` | scheduler |
| 0x3b2ca..0x3b2e4 | three exception handlers no vector names: a frame count, a fault record that waits forever, and its resume | `scheduler::supervisor::count_frame`, `record_fault`, `resume_fault` | scheduler |
| 0x3b72a..0x3b77a | trap #4 (its vector is set; no code runs it): go on at the caller in supervisor mode, and the way back | `scheduler::supervisor::enter_supervisor`, `leave_supervisor` | scheduler |
| 0x3ba4a..0x3ba84 | an 8-digit decimal subtract, the mirror of `decimal_add` | `decimal::subtract` | display |
| 0x3bac2..0x3bada | the 16-, 8- and 5-digit entries of the all-zero test whose 4-digit entry the vitality tally uses | `decimal::is_zero` | display |
| 0x3bb34..0x3bb48 | count a decimal number up n times, the twin of the round timer's countdown | `inputs::decimal::count_up_times` | inputs |

**The spans #31 moved.** Three edges were in the wrong place, found by checking the routines whole:

- 0x3b38c..0x3b3ae, the vblank's palette copy and its repeat, went from inputs to the scheduler. It is the vblank's own code, between the palette request and the button latches at 0x3b3ae.
- 0x3b930..0x3b934, the clear family's entry (`bra 0x3b964`), went from the scheduler to game flow, with the clears it enters.
- 0x3ccae..0x3ccc2, slot 1's entry (`Flow::AttractJoin`, which spawns slot 3), went from the scheduler to game flow. `start_warning_block` had held 0x3c230..0x3ccc2, the boot's tail, its data and this entry; it now holds 0x3c230..0x3c242, the boot holds 0x3c242..0x3c296, and the data after it goes with the span.

One existing range was wrong: `decimal_down` held 0x3bb74..0x3bba0, but 0x3bb98..0x3bba0 is the typewriter's entry into the text-block writer, so it is now `TextWriter::new`'s.

**How each range was placed.** A range goes to the subsystem whose work it does. A shared helper that none of the subsystems names goes to the earliest subsystem, in the order above, whose code calls it, from the program's own calls and branches. Entries that share one body go together. A dead entry goes with the routine it shares a body with or mirrors. So the fills go to the scheduler (the boot's sound-queue fill), the word and object clears and the byte compares to game flow, the byte clears and the decimal add to the display (the round-result tally), the count-up to inputs (the coin slots' credits), and the countdown to game flow (the round timer).

**Changes to the split**, where the list above did not say:

- The display also has the palette (the uploads and the requests), the layer enables and the scroll registers, the camera, and the effect objects: the sprite-list entries other than the fighters (hit sparks, projectiles in flight, the game-over and name-entry effects, the travel map's plane). Everything the screen-event task (slot 2) runs is the display's, including the round-result tallies, the travel map, the country and opponent intros and the match result.
- Hits has the effects' collision tests and the projectiles' collision handlers, the landed-hit sequence, damage and health, the hit judgement, the reactions and the frame hit functions.
- Inputs is the ports, the button latches, the coin slots, the coin and auxiliary control outputs, the coinage decode and the random-state task. The player's input handler, which turns commands into moves (and chooses blocks), is the fighters'.
- The scheduler has the sound queue: the vblank sends from it and the boot is the first to fill it.
- The rest has the service mode's RAM test (reached from reset when the self-test DIP is on) and the attract demo's start and end. The demo's input playback stays inside the input handler, with the fighters.

### Method

Recorded as an amendment to [ADR-0002](adr/0002-every-byte-of-code-with-differential-tests.md):

- The oracle is tested against the CPU's documented timing and flags before it checks any routine.
- A projection ticket includes recording its MAME reference when the captures lack it.
- Preconditions for synthesized states come from what the program's own code can produce, not from its usual behaviour.
- For the 68000, each subsystem is lifted right after its own pass 1, in dependency order. Lifted state that unlifted code still reads keeps its RAM layout until its last reader is lifted. With the lift done, #47 to #55 moved all of it into named types ([plan](typed-state-plan.md)). The music program's state stays in its packed RAM layout, through named records: they overlap, and its streams can run into RAM. The music program keeps all of pass 1 before pass 2.
