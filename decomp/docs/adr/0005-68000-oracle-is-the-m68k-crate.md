# The 68000 test oracle is the `m68k` crate

The differential harness for the 68000 game program (ADR-0002) will run the original routines in the `m68k` crate (MIT, pure Rust, [docs.rs](https://docs.rs/crate/m68k/latest)), pinned to an exact version, inside a test-only crate that nothing else depends on, as the `z80` crate is kept for the Z80s (ADR-0004).

The harness compares cycle counts as well as registers, flags and memory, so the oracle must time instructions exactly. `m68k`'s page claims that its cycle and bus-access totals match all 261,894 cases of the SingleStepTests 68000 suite, which was generated independently of any emulator under test here. It is actively maintained (0.19.0, December 2026).

The choice was made in #13's plan ([docs/lift-plan.md](../lift-plan.md)) on those claims, not yet on a test of our own. ADR-0004's lesson is that an oracle's own claims are not enough: the harness ticket first tests the crate against the 68000's documented cycle counts and flag results for every instruction form the game program uses. If it fails, this ADR is amended with what failed and the fallback below is tested the same way.

#28's test ([m68k-differential.md](../reference/m68k-differential.md#the-emulator-checked-first)) found no failure: `m68k` 0.19.0 leaves the manual's registers, flags, memory writes and cycles for all 298 forms, and its divides, which the program does not use, are within the manual's worst cases. (They are not within the 10% best-to-worst spread the manual also claims; that is left to the first translated divide.) The fallback was not tested.

## Considered Options

- **r68k** (MIT, 0.2.2, January 2026): 68000 only, a port of Musashi, checked against Musashi with QuickCheck. The fallback: its validation is against another emulator, and it has had no release since January 2026.
- **Musashi or Moira through C/C++ bindings**: well proven, but a C toolchain in the test build for every platform the automated builds run on, where both candidates above are pure Rust.
