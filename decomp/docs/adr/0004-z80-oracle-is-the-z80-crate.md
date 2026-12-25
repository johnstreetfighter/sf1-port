# The Z80 test oracle is the `z80` crate

The differential harness (ADR-0002) runs original Z80 routines in the `z80` crate (kirjavascript's, MIT, version 2.0.0 pinned), inside the test-only `sf-z80-diff` crate. Only that crate depends on it, and nothing depends on that crate; a test reads the lockfile to keep it so.

The harness compares T-states as well as registers, port writes and memory writes, so the oracle must time instructions exactly. The `z80` crate's own tests run ZEXDOC and ZEXALL to their exact expected cycle totals, and it was checked against VisualZ80. Here it charges the documented T-states for every instruction form in the ADPCM program, which a test checks without the ROM set. It has no dependencies.

## Considered Options

- **iz80** (BSD-3-Clause, the most used): tried first. It executes every instruction correctly (it passes ZEXALL), but its timing is per instruction and often wrong: a `jr cc` not taken costs 8 T-states instead of 7, a `jp cc` 7 instead of 10, and IX/IY instructions miss their prefix (`ld ix,nn` 10 instead of 14). The harness's first run against it reported the translation 1 T-state off, and the fault was iz80's.
- **rustzx-z80** (MIT): timings checked against FUSE and models the hidden WZ register, but its last release was in March 2023.
- **A timing table of our own beside iz80**: no outside oracle for time, only a second table written here.

## Consequences

The `z80` crate exposes PC, SP, IX, IY, I and R but not the other registers, so the harness loads and reads them by running `pop` and `push` scripts (with `exx` and `ex af,af'` for the alternate set) before and after the routine. Its memory reads go through `&self`, so the harness's bus keeps its state in a `RefCell`.
