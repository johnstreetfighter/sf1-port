# Every byte of code is in scope; unrun code is checked by differential tests

All code in the original programs becomes source, including unrun code that no recording executes. Recordings cannot reach that code, so it is checked by differential tests: a CPU emulator, used only in tests and never in the game, runs the original instructions, and the lifted Rust runs from the same synthesized starting states; the results must match. This is a deliberate exception to "no CPU emulation": the emulator is a test oracle, not part of the product.

## Consequences

The lift runs in two passes. Pass 1 brings every routine, unrun ones included, into translation shape under differential tests. Pass 2 restructures it into idiomatic Rust, checked against MAME recordings through the RAM projection. An index from ROM address to function is kept so the pass-1 tests can follow the code wherever it moves.

## Amendment: what the ADPCM slice taught (#13)

The ADPCM Z80 program went through both passes in tickets #8 to #12 ([docs/lift-plan.md](../lift-plan.md)). Four rules follow from it:

- **The oracle is tested first.** Before an emulator checks any routine, a test checks it against the CPU's documented timing and flags for every instruction form the program uses. The first Z80 emulator failed such a test (ADR-0004).
- **A projection includes its reference.** A projection ticket records the MAME reference it compares against when the captures don't hold it, as #11 recorded the ADPCM CPU's registers.
- **Preconditions are as loose as the code allows.** Synthesized states keep only the invariants the program's own code maintains, not its usual behaviour. A state the program "never reaches" found a real translation bug, and the ROM then showed the program reaches it.
- **For the 68000, pass 2 follows each subsystem's pass 1.** The game program is lifted subsystem by subsystem, in dependency order, each lifted once its pass 1 is done, rather than after the whole program's pass 1. Lifted state that unlifted code still reads keeps its original RAM layout, through the projection's mapping, until its last reader is lifted (all are; [ADR-0006](0006-state-in-types-projected-to-the-original-layout.md) says how it then moves into types). The music Z80 program, being small, keeps the order above: all of pass 1, then pass 2.
