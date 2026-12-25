# The code/data split, the coverage ledger and the ROM address index

Ticket sf1-decomp #8. Each original program's ROM is split into code bytes and data bytes. Every code byte has a state in the [coverage ledger](#the-ledger), and every translated routine is found from its ROM address through the [ROM address index](#the-rom-address-index).

```
cargo run -p sf-ledger
```

prints the ledger summary for each program. It reads only committed files, so it needs no ROM set and also runs in the automated builds.

## The files

All of them are under `tools/reference/coverage/` and committed. They hold addresses and lengths, never ROM bytes.

| File | Written by | What it holds |
| --- | --- | --- |
| `executed-<cpu>.txt` | `coverage.py executed` | Every instruction address MAME executed over the 137 pinned scenarios. |
| `code-<cpu>.txt` | `code_map.py` | Every instruction of the program, as its address and length in bytes. Its bytes are the code bytes; every other byte of the program ROM is data. |
| `regions-<cpu>.txt` | `code_map.py` | Every gap between code bytes, from the first code byte to the last, with what it was decided to be and the rule that decided it. |
| `decisions.toml` | by hand | The decisions the rules leave to a person, each with its reason. |

`<cpu>` is MAME's tag: `maincpu` (the 68000 game program, 0x60000 bytes), `audiocpu` (the music Z80 program, 0x8000 bytes) and `audio2` (the ADPCM Z80 program, its first 0x8000 bytes; the rest of that region is samples).

## Executed coverage

`tools/reference/coverage.py probe` runs each scenario in MAME 0.289 with a Lua read tap over each program's ROM. A read at the program counter is an instruction fetch, so each tap records the addresses that started an instruction. This is sf1-port's method from its ticket #51, with the taps widened from the translated routines to the whole ROM, so code outside sf1-port's routine tables is seen too. The 68000 tap skips reads at program counter 0, which are the reset vector fetch, not code. A tap on a spin loop (a wait for vblank, say) is removed once every instruction of the loop has been seen, or the probe would take hours. The per-scenario results go to `tools/reference/local/coverage/` (not committed); `coverage.py executed` merges them.

The last probe ran all 137 scenarios once, 6 at a time, in 29 minutes, with no failures:

| Program | Executed addresses | sf1-port's ledger |
| --- | --- | --- |
| maincpu | 9,289 | 9,287 |
| audiocpu | 1,394 | 1,394 |
| audio2 | 223 | 223 |

Two 68000 addresses more than sf1-port found are executed here. sf1-port's raw probe data is not kept, so which two could not be found out; both are in the index, as every executed address must be.

## How the split is made

`tools/reference/code_map.py` needs the ROM set and MAME's `unidasm` disassembler. It decodes the programs with `unidasm` and writes the code and region files.

1. **Seeds.** The walk starts from each CPU's entry points (the 68000's reset, interrupt and trap vectors; the Z80s' reset and interrupt addresses), from every executed address, and from the entry points in `decisions.toml`.
2. **The walk.** From each seed it decodes instruction after instruction and follows every branch, call and jump whose target is written in the instruction. It stops at a return, an unconditional jump or branch, and an indirect jump. Two more stops come from reading the programs:
   - 68000 `trap #3` ends the running task and never returns, so the bytes after it are not reached from it.
   - The music Z80's `rst $30` jumps through an inline table of addresses right after the `rst` (its handler pops the return address and uses it as the table), so it never returns either. The walk reads the table up to the lowest address it holds and walks each entry.
3. **Jump tables (68000).** Runs of addresses the code refers to, and the `bra` slots after a `jmp (d,PC,Xn)`, are tried as seeds. A try that meets an instruction the CPU cannot execute, or lands inside a known instruction, is rejected and the table stays data. Most entries were already executed; one table slot (0x48c7a) was added this way.
4. **The gaps inside the code.** Each gap between the first and the last code byte is decided by the first rule that fits:
   1. a decision in `decisions.toml`;
   2. the inline table of an `rst $30`: data;
   3. one byte repeated (0xff on these programs): padding, data;
   4. the code refers to an address inside it (a `lea`, a PC-relative read, an absolute address, a Z80 `ld hl,nn`): data;
   5. a run of even addresses inside the program ROM: a table, data, with its entries tried as seeds;
   6. on the 68000, bytes that decode whole, back to back, as valid instructions: unrun code, walked as such;
   7. otherwise data, except that a Z80 gap nothing refers to is left "undecided" until it is decided by hand, because nearly any Z80 bytes decode.

   After rule 5 or 6 finds new code the gaps are scanned again. No gap is left undecided; a Python test fails if one is.

Bytes outside the code, from the start of the ROM to the first instruction and from the last instruction to the end, are data. On the 68000 that is 0x00000..0x3b000 (tables, scripts and the vectors) and 0x492b2..0x60000 (a pointer table, then 0xff padding from 0x49acc).

### Why these rules

- **Rule 6.** On the 68000 most byte strings do not decode whole: data hits invalid opcodes, F-line or A-line words, or an instruction that runs past the gap. The 28 gaps this rule makes code are entry variants beside run code (the fill routines at 0x3b900..0x3b9b4, sleep and score entries), interrupt handlers no recording raised (0x3b2ca..0x3b2e4), a register save (0x3b74e..0x3b77a), and the `bra` after a `trap #3`. Rule 5 comes first because a table of 0x0004xxxx addresses also decodes, as `ori.b`; the two such tables (0x3f8a4..0x3f8e4 and 0x4874e..0x4876a) are data.
- **Rule 4 before rule 6.** A gap the code refers to is read as data by that code, even when it would decode.
- **The Z80s by hand.** Each undecided Z80 gap was read and decided in `decisions.toml`: two ASCII signatures (one per program) are data, and four pieces of the music program are unrun code: two arithmetic subroutines at 0x0117..0x0155 and three stream-handler entries at 0x0985, 0x09b3 and 0x0a08.

### The decisions in `decisions.toml`

- **68000 code after a table.** The code refers to a table, and the rule for that made the whole gap data, with the code at its end. Ticket sf1-decomp #41 found three such pieces: 0x43396 (what an attack does to Geki's shuriken) and 0x434d6 (the end of a projectile no stream makes), both named by effect templates, and 0x3bfe4, a word drawn as eight hex digits, which nothing calls. That added 18 instructions (74 bytes). A search of every data byte of the ROM for a return, a task's end, and a call or jump to a known instruction then found no more. With the two hit functions below the program had 43,882 code bytes.
- **The 68000 hit functions.** A fighter's attack calls its hit function through an address in the move and AI tables, which the walk does not read. Most of the CPU opponents' hit functions never ran in a recording, so the walk could not reach them; their bytes came out as data, "referred to" by the `lea` of the hit-test table each one loads. The translation names all 99 as the keys of `hit_function` in `crates/sf-engine/src/fighter.rs`, so they are seeds. That added 792 instructions (3,384 bytes) of unrun code. Ticket sf1-decomp #41 found two more, 0x45b7e and 0x45b88, by looking in the whole ROM for addresses of that area: Ryu's and Ken's move 0xe names them, a punch no button picks. That added 30 instructions (126 bytes).
- **A table after a call that never returns.** 0x48dd6..0x48dea holds the addresses of the scroll test's five text blocks, which 0x48db4 reads. The `bsr` before it only jumps over it, so the walk went on into the table and took it for five instructions. Ticket sf1-decomp #45 found it because no state could run them. A `data` decision now stops the walk at its start. The program has 43,862 code bytes, 5,414 of them unrun (12.3%).
- **A deliberate crash.** 0x3b28c..0x3b29a, which nothing calls, is `cmpa.l #$c00000,A6; beq 0x3b298; dc.w $ffff; rts`. When A6 is not 0xc00000 the CPU meets the F-line word `$ffff` and traps through the line-F vector, which the program leaves at 0xffffffff. The rules call the gap data, since `$ffff` does not decode; the decision makes it code, with `traps = ["3b296"]` marking the one word that is code although the CPU cannot execute it.
- **The music Z80 and the ADPCM Z80 gaps**, as above.

### What the split cannot see

- **Addresses held in RAM.** The scheduler resumes a task from the address it saved, and the scripts call routines by address after a marker byte. Those addresses are never written in an instruction, so code reached only through them is found only if a recording ran it, a table holds it, or a decision names it. This is the main reason a byte called data could still be code.
- **The 68000's data after a `jmp (A0)`** is reached only through the tables that hold its targets. The tables found by rule 4 are left as data unless their entries were seeds.
- **One task resume address, 0x3fafa**, that `tasks.rs` matches as a caller of 0x43748 falls inside the instruction at 0x3faf8. No call returns there, so that arm cannot match. It came from sf1-port, and nothing in #8 changes it.

## The ledger

The ledger is `crates/sf-ledger`. For each program it counts the code bytes in each state, and splits every count into executed and unrun bytes (the bytes of an executed instruction are executed bytes).

| State | Means |
| --- | --- |
| not started | still sf1-port's translation, or not translated at all |
| pass 1 | in translation shape under differential tests ([ADR-0002](../adr/0002-every-byte-of-code-with-differential-tests.md)) |
| pass 2 | [lifted](../../GLOSSARY.md) |

The state of a code byte is the state written on the index line that holds it. No differential tests exist yet, so every byte is "not started". The ledger also reports which code bytes are in the index at all: those are the bytes some function claims.

At 0.7.0:

| Program | Code bytes | Executed | Unrun | In the index | Not in it |
| --- | --- | --- | --- | --- | --- |
| maincpu | 43,682 | 38,448 | 5,234 (12.0%) | 43,460 | 222 |
| audiocpu | 3,046 | 2,776 | 270 (8.9%) | 3,046 | 0 |
| audio2 | 420 | 418 | 2 (0.5%) | 420 | 0 |

The 222 68000 bytes outside the index were unrun code that no translated function held. Ticket sf1-decomp #30 gave them functions, so at 0.21.0 every code byte of all three programs is in the index, and the ledger's tests check that it stays so. #30 also divided the 68000 program into the eight subsystems of the lift ([the 68000 subsystems](../lift-plan.md#the-68000-subsystems)): `tools/reference/coverage/subsystems-maincpu.txt` holds them as address spans, every index range lies inside one, and the ledger reports each subsystem's code bytes.

## The ROM address index

A `/// ROM:` line in a function's doc comment names the original addresses whose logic the function holds:

```rust
/// ROM: maincpu 0x3b24e..0x3b28c; maincpu 0x3b29a..0x3b2b8
fn apply_yield(...)
```

Each range is `<cpu> 0xSTART..0xEND`, end exclusive, and may end in ` (pass 1)` or ` (pass 2)`; without it the range is "not started". `sf_ledger::Index::load` reads these lines from every `crates/*/src/**/*.rs` and names each one's function (with its `impl` type), file and line. `Index::resolve(cpu, address)` gives the function holding an address. The test tooling and the lift use it to follow a routine wherever its code moves.

The tests in `crates/sf-ledger/tests/ledger.rs` check, without the ROM set:

- the code map is whole instructions inside each program;
- every executed address is in the code map;
- every executed address resolves through the index;
- every index range starts and ends on whole instructions, and no two ranges overlap;
- every code byte is in the index;
- every 68000 index range lies inside one subsystem span, every subsystem has code, and docs/lift-plan.md's subsystem table gives the ledger's counts;
- the summary reports each program, and its states add up to its code bytes.

### How the index was seeded

The first `/// ROM:` lines (346 of them) were made once from sf1-port's routine tables (its `tools/reference/coverage_ledger.py`, which this repository does not copy): 261 68000, 56 music and 5 ADPCM routines, each with its address range and the address its translation cites. Each routine went to the function in `fighter.rs`, `tasks.rs`, `music.rs` or `samples.rs` whose doc comment first names an instruction inside it. A routine holding several such functions was split at their addresses; a routine with none went to the function that cites it. Then:

- 169 ranges were moved onto whole instructions, mostly because sf1-port's end addresses were the last byte rather than the last instruction, and 7 ends were trimmed back from the data that follows a routine's last instruction;
- the 68000 sleep wrappers (0x3b51a..0x3b5aa) were moved from `latch_cycles` and a fixture helper to `Scheduler::apply_yield`, and the boot warning step (0x3c210) from a tooling helper to `boot`;
- the music Z80's `rst` helpers have no function of their own in the translation: 0x0020 is `rst20`, and 0x0018, 0x0028 and 0x0030 are written out where they are used, so they are on `opcode`, the main user.

Two lines were then added by hand, for the `rst` helpers, and two removed, for 346 lines in all. Twelve pairs of functions cite the same first address (for example `vblank` and `vblank_prefix`); the first of each pair holds the range. Later tickets move ranges as they lift code; the tests keep them whole and apart.

## Running it again

With the ROM set and MAME in `tools/reference/local/`:

```
python tools/reference/coverage.py probe --jobs 6
python tools/reference/coverage.py executed
python tools/reference/code_map.py --report <file>
cargo nextest run -p sf-ledger
```

`--report` lists the gaps with the code that refers to them, for deciding new ones. The probe takes about half an hour; don't run the full test suite beside it.
