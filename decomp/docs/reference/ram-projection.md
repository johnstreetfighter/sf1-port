# The RAM projection

Ticket sf1-decomp #11, [ADR-0002](../adr/0002-every-byte-of-code-with-differential-tests.md). The RAM projection is a test-only view: it writes the translation's state back into the original program's layout, so a comparison with MAME reads that layout and never the translation's own fields. Pass 2 can then restructure the state into named types; as long as the projection is rewritten to match, the comparisons keep working unchanged.

## The contract, for every program

A program's projection must:

1. **Produce every byte the comparisons read, in the original's layout.** For a program with work RAM that means the work-RAM bytes at their original addresses. For a program without RAM it means the CPU registers that carry state between interrupts. A byte the translation doesn't hold is either derived from what it does hold or left out, with the reason written down (dead, or not state).
2. **Be taken where the original's state is well defined.** That means a point the original reaches at a known time, where its own registers and RAM can be recorded from MAME: for example, an interrupt's first instruction or the end of a frame. The translation is projected at the same point.
3. **Be reachable only from test code.** The projection sits behind a cargo feature (`projection` in `sf-audio` and in `sf-engine`). Only test-support crates turn it on, nothing in the product depends on those crates, and the product crates build on their own without it. `crates/sf-audio-check/tests/projection_is_test_only.rs` and `crates/sf-engine/tests/projection_is_test_only.rs` check the first two of these, and the automated builds check the third.
4. **Be compared against a MAME recording of the same layout**, with the first difference reported by its point (interrupt or frame) and by register or address.

## The ADPCM Z80 program

The ADPCM program has no RAM. Its state is the Z80's registers and the bank latch (port 2), so that is its projection: `sf_audio::samples::projection::Projection`, taken with `SamplesCpu::project` or `SamplesSound::project`.

| Field | Original | How the translation projects it |
| --- | --- | --- |
| `machine.main` | A, B, C, D, E, H, L of the register set in use | The `Voice` the last interrupt switched to: A its wait, BC its bytes left, D its last request, E its flags (packed as the original packs them), HL its read address |
| `machine.alt` | A', B', C', D', E', H', L' | The other voice, the same way |
| `machine.ix`, `machine.iy` | Chip 0's and chip 1's continuation | The address of each chip's next `Step` (0x0046 listen; 0x011e / 0x016e release; 0x012b / 0x017b play) |
| `machine.i` | I, the last sample accepted | `SamplesCpu::last_accepted` |
| `bank` | Port 2's latch, the window at 0x8000 | `SamplesCpu::bank` |

Left out, and why:

- **F and F'** are dead between interrupts: `dec a` at 0x003b writes every flag but carry, and carry is written before it is read on every path ([z80-differential.md](z80-differential.md#the-routines-checked)).
- **SP** is not state. The program has no stack: the handler never returns, so each interrupt's IM 1 response pushes onto no RAM and SP drifts down by 2 per interrupt, and the start uses SP as scratch.
- **R** is the refresh counter, which the program never reads.
- **PC, the interrupt mode and the interrupt flip-flops** are the same at every point where the projection is taken.

**Where it is taken:** at the start of an interrupt, when the handler's first opcode (0x0038) is fetched. That is after the IM 1 response and before `ex af,af'; exx`. The registers then hold what the last service left. The translation is projected after interrupt k−1 and before interrupt k, where interrupt k is requested at k / 8000 s.

**The reference:** `run_audio_probe.py --samples-state N` records the registers at every Nth interrupt to `samples_state.tsv`. The four service sound-test captures are recorded with N = 5, which is odd, so the rows alternate between the two channels' sets. That makes 1,799,705 rows across the four runs. The bank isn't a CPU register: `sf_audio_check::read_samples_state` takes it from the last port 2 write logged before each row, and before any write it is 0. The register tap leaves the run unchanged. Every other file of the eight recordings made with it is byte-identical to the recordings made without it. The one exception is one `hook_index.tsv`, which lists the same rows with two devices in the other order (Lua's table order varies from run to run); its streams are identical.

**The comparison:** `sf_audio::check::compare_projection` runs the translation from power-on with the recorded latch and compares the projection at every recorded row. `crates/sf-audio-check/tests/samples_state.rs` runs it on all four runs and checks that the two recordings of each run agree. It also changes one register of one row and checks that the comparison fails at that interrupt, naming the register.

The port-write and DAC comparisons (`sound_test_04.rs`) compare outputs, not state, so they don't read the translation's state and needed no change.

Since #12 the program is lifted: the state is named voices and steps, and the projection is where it turns back into registers. The comparisons didn't change and still match at every row.

## The music Z80 program

Ticket sf1-decomp #22. The music program keeps its state in work RAM, so its projection is that RAM: `sf_audio::music::projection::Projection`, taken with `MusicCpu::project`.

| Field | Original | How the translation projects it |
| --- | --- | --- |
| `ram` | RAM 0xc000-0xc5cf: the globals from 0xc000, the eight channels at 0xc100 and their saved copy at 0xc300, the two effect slots at 0xc500 and 0xc580 with their channel records | The lift (#27) keeps its state in these same bytes, through named record handles (`sf_audio::music::layout`), so the projection copies them. Separate structs were ruled out by the program itself: after a tune ends inside a tie, the channel loop walks records at 0xc280, 0xc2b0 and 0xc2e0, which overlap the saved tune's, and a stream pointer can run into RAM and read the state as events. |

Left out, and why:

- **0xc5d0-0xc7ff** is the stack, which grows down from 0xc800, plus bytes the program never addresses. The stack is not state: in the idle loop SP is back at 0xc800, so what lies below it is never read again. `crates/sf-audio-check/tests/music_state.rs` checks all 840 music RAM dumps of the eight sound-test captures. Past 0xc5d0, only stack bytes are ever set, the deepest at 0xc7de. `MusicCpu::project` checks that the translation never writes past the state region.
- **The registers.** The idle loop at 0x0009 (`ei; jr 0x0009`) uses none. The NMI (0x0066) saves and restores AF, and the timer handler (0x0038) starts by loading BC. The translation keeps no register between interrupts, and its writes and RAM match MAME's, which is evidence but not proof that the original keeps none either. Pass 1's differential tests (#24 to #26) prove it routine by routine: they give each routine random registers at entry, so a routine that read a register it hadn't loaded would differ.

**Where it is taken:** at the end of each checkpoint frame F, the instant (F + 1) / 60 s, which is when the reference dumps RAM. The translation's idle loop stops there and resumes, and the CPU is counted idle when it stopped within 16 T-states of the instant (`music_ram_at_frame_ends`). Only idle checkpoints are compared in full: at the others the reference may be mid-handler.

**The reference:** the captures' `ram_{frame:06}_music.bin` dumps already hold this layout, so no new recording was needed. `sf_audio_check::read_music_state` reads a dump's state region.

**The comparison:** sound tests 01 to 03 compare the projection with the reference at every idle checkpoint, through `sf_audio_check::music_state_differences`, which names each differing address. Sound test 03's two broken copies (C-NEG) still fail it, at 82 and 55 idle checkpoints. `music_state.rs` also changes one channel byte of a dump and checks that the comparison names that address and only that address.

## The 68000 game program

Ticket sf1-decomp #29. The original keeps its state in work RAM and object RAM, so its projection is that RAM. The engine keeps it in types, which write themselves back to that layout ([ADR-0006](../adr/0006-state-in-types-projected-to-the-original-layout.md)): `sf_engine::projection::Projection`. It is taken with `project()` on `FightMachine` (the versus and one-player machines), on `PowerOnMachine`, and on `fighter::Program` for the tests that run one translated routine on a dump.

| Field | Original | How the translation projects it |
| --- | --- | --- |
| `work` | Work RAM, 0xff8000-0xffdfff | Each type writes its own bytes back at their original addresses, into an image of zeros. |
| `object` | Object RAM, 0xffe000-0xffffff: the sprite list, the fighters' entities and the effect slots | The same: the effects and the fighters write their objects back. The renderer takes a list of sprites made from the types. |

`Projection::image` is the whole 0xff8000-0xffffff range, which is what the reference's `ram_{frame:06}_work.bin` dumps hold. `byte`, `word` and `long` read it by original address.

**The test-only gate.** The projection is behind `sf-engine`'s `projection` feature. Only `sf-scenario`, the test tooling, turns it on, and no product crate depends on `sf-scenario`. The raw accessors the comparisons used before (`work_ram`, `object_ram`, `work_image`) are gone, so no test can read the translation's RAM any other way. `crates/sf-engine/tests/projection_is_test_only.rs` checks the manifests and that every `project` item in `sf-engine` is behind the feature, and nothing else holds the RAM since #55. `crates/sf-engine/tests/no_ram_addresses.rs` scans the game's code for RAM addresses. The automated builds build `sf-audio`, `sf-engine` and the runner without test features. The sound side's check (`crates/sf-audio-check/tests/projection_is_test_only.rs`) now looks for the sound projection's own module names, since the word "projection" alone now also names this one.

Left out, and why: nothing is left out of the projection itself, which holds all 32 KB. What the comparisons leave out is set by the tables of RAM the translated routines own, in `sf-scenario` (`VERSUS_RAM_REGIONS`, `CPU_RAM_REGIONS`, and the task slots' state and sleep bytes). Between them lie bytes the translation does not hold:

- **The task slots' saved registers**, in the sixteen 16-byte slot headers at 0xff8006-0xff8105. A sleep (`trap #2`, 0x3b25a) stores the task's SR, PC and USP in its slot header at +2, +4 and +8. The translation keeps each task's place as a Rust continuation (`tasks::Scheduler`), so no type holds SR and USP, and +4 has a new task's entry address, which the sleep in the original writes over. Only each slot's state and sleep bytes (+0 and +1) are compared.
- **The stacks**, 0xff8106-0xff8631. The translation has no 68000 stack.
- **The bytes nobody uses.** The projection has 0 there. `state/map.rs` lists them, and the round trip checks that they are 0 in every recording's dump.

The bytes left out are listed by the tables, not by the projection, so a comparison that read the whole image would differ there. The tests that take the whole image (`dip_switches`, `full_1p` and others) then compare only the owned addresses. Two compare more. `power_on_boot` compares all of work RAM at frame 0, where the translation has run from power-on and so holds every byte. `attract_from_794` compares the owned addresses plus everything outside the slot headers and the stacks.

**Where it is taken:** at the end of a frame, after `step()`. That is where the reference dumps RAM (`frame_done`).

**The reference:** the captures' `ram_{frame:06}_work.bin` dumps already hold 0xff8000-0xffffff, so no new recording was needed. The native captures (`sf-scenario capture-*`) still write no work RAM (`ram_crc` is `-`), and the comparator skips it. Their RAM checks are the owned-region comparisons above.

**The comparison:** every engine scenario test, and `sf-scenario`'s `compare_*_ram` and `*_work_image`, read RAM through the projection. `versus_carry.rs` changes one byte of a reference dump and checks that the owned-region comparison names that address (0xffc050, the CPU reaction table pointers).
