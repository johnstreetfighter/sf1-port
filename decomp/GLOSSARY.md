# sf1-decomp

Readable, portable Rust source for the 1987 arcade Street Fighter, recovered from the original programs and held to the same fidelity bar as sf1-port.

## Language

**Original programs**:
The three programs on the reference version's ROMs: the 68000 game program, the music Z80 program, and the ADPCM Z80 program.
_Avoid_: the ROM (that also holds graphics and samples), firmware

**Sound chips**:
The YM2151 FM synthesizer and the two MSM5205 ADPCM decoders, which the sound programs drive. Both are modelled in this project's own Rust, not recovered as source: the original has no code for them.
_Avoid_: sound programs (those are the Z80 code)

**Translation**:
sf1-port's routine-by-routine Rust rendering of the original programs, each routine traceable to its ROM addresses and still shaped like the original machine.
_Avoid_: decomp, source

**Lift**:
To turn translated code into readable source while keeping it behaviourally identical.
_Avoid_: rewrite, refactor (too loose)

**Lifted**:
Code that reads as idiomatic Rust a developer would write from scratch: no registers, flags or raw RAM addresses, with game state in named types.
_Avoid_: decompiled (too weak), cleaned up

**Runner**:
The thin native program that plays the game from the source: window, input, audio and ROM-set loading, nothing more.
_Avoid_: front end, port, cabinet

**Unrun code**:
Code in the original programs that no recording has executed, whether reachable or dead. It is in scope.
_Avoid_: dead code (only part of it is dead)

**Pass 1** / **Pass 2**:
The two states a code byte moves through after its translation: pass 1 is translation shape under differential tests, pass 2 is lifted ([ADR-0002](docs/adr/0002-every-byte-of-code-with-differential-tests.md)). A byte in neither is "not started".

**Differential test**:
A test that runs an original routine in a CPU emulator and its Rust counterpart from the same synthesized starting state, and requires the same registers, writes and timing. The emulator is a test oracle, never part of the game.
_Avoid_: emulation (the game emulates no CPU)

**Coverage ledger**:
The count, per original program, of its code bytes in each state (not started, pass 1, pass 2), each split into executed and unrun bytes. `cargo run -p sf-ledger` prints it.
_Avoid_: coverage report (that is the executed addresses alone)

**ROM address index**:
The map from an original routine's ROM addresses to the function that holds its logic, written as `/// ROM:` lines on the functions.
_Avoid_: symbol table, labels

**Quirk**:
Original behaviour that looks like a bug or oddity but is part of the game and is kept exactly.
_Avoid_: bug (when it is kept)

**Optional fix**:
A change to a quirk that a player can turn on; off by default, and the faithful game is what fidelity is judged on.
_Avoid_: mod, improvement, toggle

**RAM projection**:
A test-only view that writes the lifted game state back into the original work-RAM layout so it can be compared byte for byte with the comparison baseline. For a program without RAM, such as the ADPCM Z80 program, the layout is the registers that carry its state between interrupts ([contract](docs/reference/ram-projection.md)).
_Avoid_: RAM mirror, compatibility layer

**Reference version**:
US set 1 of the original game with six-button controls (MAME set `sf`), against which fidelity is judged.
_Avoid_: any arcade version

**Comparison baseline**:
The pinned MAME version running the verified reference ROMs, used to compare sf1-decomp with the original game.
_Avoid_: unquestionable hardware truth

**Gameplay fidelity**:
Agreement with the reference version's game state, outcomes and timing, frame by frame, under the same inputs and starting state.
_Avoid_: looks close enough

**Visual fidelity**:
Exact agreement with the original game pixels before display scaling.

**Audio fidelity**:
Agreement with the original sound events, timing, pitch and character, without requiring byte-identical output audio.
