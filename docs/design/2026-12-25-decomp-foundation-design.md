# Moving sf1-port onto the sf1-decomp foundation

Date: 2026-12-25. Status: accepted (ADR-0037).

## Intent

sf1-port's engine is a routine-by-routine translation of the 1987 programs. It keeps the original's memory as raw bytes, and all of the port's own content is built into it: new fighters are bytes in the 1987 formats at made-up addresses, and about 600 of our rule checks sit inside the translated routines. That foundation has cost us: fights that stop on an unhandled routine address (#270, #433), stack overflows in debug builds (#191), 256 MiB thread stacks for whole-match runs, state and checksums kept in step by hand, and fields that are bare offsets.

sf1-decomp is the owner's separate, private project. It took the same translation at commit `0414fe9`, removed everything that is not the 1987 game, and lifted it into named Rust types, checked against the original code byte for byte. It is at v1.2.0 (`efe8427`), which the owner expects to be final.

The owner wants sf1-port rebuilt on that foundation so those pitfalls stop.

## What the owner decided (2026-12-25)

1. **The content must be the same; how it is built is free.** Every fighter, move, mode and rule the game has today is there afterwards. Frames need not match, formats need not be kept, and a full reimplementation is acceptable.
2. **Move first, freeze content.** No new content lands on the old engine. 2.0.x stays the released game, patched only if needed. Wave 1 and everything after it is built once, on the new foundation.
3. **Copy the source in.** sf1-decomp stays private and unchanged. Its v1.2.0 source is copied into sf1-port's public repository and grows there. sf1-port takes no dependency on sf1-decomp.
4. **One engine, widened at named seams** (approach B below).
5. **One design, five phases, tickets for phase 1 only.**

## Goals

- The whole game as it stands on `main` at the freeze (after the parked work lands) runs on the lifted engine.
- The 1987 game stays provably the 1987 game: with every addition off, the copied differential and MAME checks pass in sf1-port.
- Our content attaches through a small number of named, typed places, not through checks spread inside 1987 routines.
- Nothing outside the engine reads the fight by memory address.
- The 1987 sound no longer needs ymfm's C++ bridge in product builds (true of the v1.2.0 sound library). The game as shipped still builds libopenmpt (C and C++) for the Jukebox's tracker modules; that is content and stays.

## Non-goals

- Frame-identical fights with 2.0.x. The copy already fixes 21 translation defects that sf1-port still has.
- Keeping old replays or play between old and new builds. Both are already tied to the exact build.
- Keeping the Fair CPU's route books, pinned digests and gate results. They are measurements of the old engine and are made again later, after the move and the reworks that follow it.
- Changing sf1-decomp, or keeping sf1-port in step with it afterwards.
- New content, or the planned reworks (#280, #360, #436), inside this move. They follow it.

## Anti-goals

- A second fight engine beside the 1987 one.
- The old entanglement in new types: our rules pasted back inside the judge and the hit reaction.
- A rebuilt memory bus or made-up address space so old code can run unchanged.
- A cut-over that loses a fighter, move, mode or rule without anyone noticing.

## Constraints

- The lifted engine is closed today: one public type that starts at reset, private state, two fighter slots, Ryu and Ken fixed by side, and behaviour chosen by original code address in closed tables.
- sf1-decomp's guard tests forbid 57 of our content names, image and sound files, and file or thread code. They come over with their scope narrowed to the 1987 core.
- Four crate names clash (`sf-engine`, `sf-video`, `sf-audio`, `sf-compare`), and one workspace cannot hold two of a name.
- The lifted sound cannot be saved or restored, and our extended tunes reuse a music opcode (0x0a) and a command range (0x40 to 0x7f) that the lifted program now gives their 1987 meaning.
- Checking is slow and local: a 45-minute suite, 15 GB of RAM, a 48 GB MAME recording set that exists on one machine, and no test CI.
- Other sessions share the checkout; `play-styles` holds one unreviewed commit (`54fd8f0`).
- sf1-port has no licence file; the copied chip code carries `LICENSE-ymfm`.

## Approaches

**A. Weave the content back into the lifted routines**, as typed checks like the copy's optional fixes. Least new design and the fastest route to parity, but it rebuilds the entanglement, and a two-fighter engine still has to be bent for twelve fighters and Dramatic Battle.

**B. Widen the lifted engine at named seams (chosen).** One engine. Fighters become typed data with the ROM as one loader. Behaviours become named variants in place of code addresses. Our rules run as a layer called at named points. A public read model serves everything that looks at the fight. The 1987 game is one configuration, proven by the copied checks. More design up front, and every widening must keep the 1987 proof passing.

**C. Two engines.** The copied engine stays closed for the cabinet and Faithful 1987, and a new engine runs the expanded game. Cleanest code, largest rewrite, and two implementations to keep alike. ADR-0014 turned down a separate data-driven fighter engine.

The owner chose B: it is the one approach where "the content is the same" and "the 1987 game is still the 1987 game" are checked on the same engine.

## Phases

Each phase ends in something that runs. The old engine stays buildable until phase 5, so 2.0.x can be patched and old and new can be run side by side.

1. **Foundation in place.** The v1.2.0 crates are copied into sf1-port beside the old ones. The 1987 game runs from them in our own host (`sf-game` with `sf-host`). The copied guard, differential and MAME tests pass here, with their scans narrowed.
2. **Seams.** A public read model; fighters as typed data; named behaviours; a rules layer at named points; a start in a fight without the hidden coin-and-Start drive; more than two fighters; snapshots and a hash fit for rollback. Each is shown not to change the 1987 game.
3. **Content.** The twelve fighters, era styles and gauges, combo, cancel and throw rules, stages, palettes, and the sound additions (extended tunes, native scores, announcer).
4. **Systems.** Front end and modes, Training, Dramatic Battle, World Tour, the Fair CPU, rollback, netplay, replays, and the developer tools.
5. **Cut-over.** The old engine and its tests are deleted and public text is corrected. Wave 1 is then finished on the new foundation and released as 3.0.0.

The Fair CPU does not gate cut-over. Its code comes over in phase 4 and must play on the new engine, but its strength is not measured, and its route books, digests and win gates are not redone, until after the era styles, the timings and hitboxes (#360) and the character reworks (#280) have been done on the new foundation. Until then the CPU may play weaker than it does today where it leans on route books searched on the old engine; the gate tests that measure strength are parked, not deleted.

## How "the content is the same" is checked

There is no stored bit-exact record of the expanded game, so sameness is checked three ways:

- **An inventory** written in phase 1 from the old code: every fighter, move, rule, mode, screen, setting and file. Cut-over needs each line ticked or dropped by the owner's word.
- **Data against data.** The old engine gains a test-only export of each fighter as built (moves, frames, boxes, damage, timings). The new typed data must match it, apart from a list of intended differences.
- **Side-by-side play.** Old and new builds run the same scripted inputs for chosen situations, compared by what happens (hit, block, damage, knockdown), not frame by frame.

## Decided after the builder's review (2026-12-25)

- **Everything is frozen.** Once the parked work has landed, no other work goes into sf1-port until cut-over: no content, no Fair CPU tickets, no matchmaking, no native-build work. The move has every file to itself. A 2.0.x patch from a release branch is the one exception.
- **All of sf1-decomp may be published.** Source, the diff harness crates, its documents (provenance, lift plan, reference notes, ADRs, glossary) and its tools all come over, so the guard tests arrive intact. Its ADRs go in a folder of their own to keep sf1-port's numbering.
- **The proof data is on the owner's desktop.** sf1-decomp's recordings and coverage ledger live there. The phase 1 proof run happens in a session on the desktop, and counts only if no test is skipped for missing data.
- **After the move, the order is:** era styles, then timings and hitboxes, then character reworks, and only then the Fair CPU.

## Decided in the grilling (2026-12-25)

- **The move is built on `main`**, with the old engine left in place beside the new until cut-over. There is no long-lived branch.
- **Landing the parked work.** PS12 (`54fd8f0`), PS8 (`ps8-home-styles-held`), #368 (`very-hard-368`, 18 commits, 123 behind) and `wip/277` are each reviewed and brought onto `main` in turn, then one full suite run covers them together before the push. PS8 lands with the SC gate cells it moves marked as parked.
- **The three fixes only sf1-decomp has** (knockout before time over, aimed shurikens, bonus blocks pay in full) come over switched off and hidden from players. Showing them is a later decision.
- **The old tests go with the old engine.** Only tests that guard our content are rewritten, against the read model, as that content comes over. The 1987 fidelity tests are replaced by the copied proof.
- **The 1987 promise is about behaviour.** Faithful 1987 and the cabinet play as the original program does, proven against its code, including the 21 places where that differs from 2.0.x. Public text is reworded at cut-over.
- **The owner signs off the content inventory once**, at the end of phase 1, before content is rebuilt against it.
- **Open issues written for the old data bank stay open**, under one label that says they wait on the move, and are rewritten only when their stream restarts.

The decision is recorded in ADR-0037; the terms (lifted engine, seam, read model, content inventory, freeze, cut-over) are in CONTEXT.md.

## Calls made in writing this (mine, not the owner's)

- The copied crates take distinct package names until cut-over, then take the plain names.
- The copy keeps sf1-decomp's rule that the engine, picture and sound libraries hold no file, clock or thread code. The old engine's file code (user folder, settings, version identity) moves to the host side.
- The shipped host stays `sf-game` with `sf-host`. `sf-runner` is not adopted, but its pacing catch-up for high-refresh displays is.
- Where the 21 fixes change 1987 behaviour, the new engine takes the fixed behaviour.
- The one fix the port has and the copy lacks (the recovery-buffer clear between rounds, `747488d`) is checked against the original before it is kept.
- Players' `settings.toml`, `bindings.toml`, `match_config.toml` and `world_tour.toml`, the `sf1-port` folder, the `sf-game` name and flags, and the relay protocol stay as they are.
- The decomp's vocabulary wins for the 1987 core (Optional fix, Lift, Projection); CONTEXT.md keeps the rest.
- ADRs 0002, 0004, 0013 to 0019 and 0028 are superseded by new ADRs as each seam is designed; the policy ADRs stand.

## Also decided by the owner (2026-12-25)

- **Version and edition.** There is no release at bare cut-over. The first release on the new foundation is 3.0.0, with Wave 1 finished on it. ADR-0022 gains a note saying so.
- **Parked work lands before the freeze.** `54fd8f0` on `play-styles`, `ps8-home-styles-held`, `very-hard-368` and `wip/277` are each reviewed and landed on `main`, so the freeze point moves from `1b43511` to wherever `main` stands once they are in. The inventory and the data export are taken from that commit. *(As reviewed under DF1, #443; the owner's rulings, 2026-12-25:)*
  - PS12 landed as plumbing. #398's strength check is not built, and #398 stays open.
  - PS8 landed with the gates it moves parked, recorded in the play-styles design.
  - `very-hard-368` stays as the record and is not merged. #368 was split on 2026-12-15: its fixes for 12/17 are already on `main`, and the 15/24 retune is PS13's (#399).
  - `wip/277` is parked as a patch file with a note in `docs/planning/parked/`, with nothing wired in.
  - **The freeze is `178b531`.** The inventory and the data export are taken from it. The two-pass suite ran on it: everything passed except 27 capture-only tests and the shader-copy path test, as the handoff records.
- **Licence.** sf1-port gets an MIT licence file, added in phase 1 with the copied source. It covers the project's own code. `LICENSE-ymfm` stays beside the chip code, and the vendored screen-look shaders keep their own terms (mostly GPL v2 or later), which the notices must say.

## The order of phase 2 (the owner's ruling, 2026-12-26)

The seams are designed in this order, each with its own ADR and each shown not to change the 1987 game (DF10, #452, posted on #442):

1. The read model.
2. A start in a fight.
3. Named behaviours.
4. Fighters as typed data, on any side.
5. The rules layer at named points. Its first rule is DF9's: a press kept by the recovery buffer is forgotten when a round begins.
6. More than two fighters.
7. Snapshots and a hash fit for rollback, with sound that follows a restore.

Seams 2 and 3 share nothing, so they may be designed in parallel once the read model is in place. The others go in order, because each one needs what the seams before it settle.

Each seam's ADR, as built (SM1 to SM13):

1. The read model: ADR-0038.
2. A start in a fight: ADR-0039.
3. Named behaviours: ADR-0040.
4. Fighters as typed data, on any side: ADR-0041.
5. The rules layer at named points: ADR-0042.
6. More than two fighters: ADR-0043.
7. Snapshots and a hash fit for rollback: ADR-0044.

They supersede ADRs 0002, 0004, 0013 to 0019 and 0028 for the lifted engine; each of those says by which. The old engine keeps them until cut-over.

## Left to the builder

- The exact shape of each seam, designed one at a time in phase 2 with its own ADR.
- How typed fighter data is stored and loaded, and what names a frame once ROM addresses do not.
- How sound follows a snapshot restore, and where the extended tunes sit in the lifted music program.
- Which of the old tests are rewritten against the read model, and which go with the old engine.
- The order of work inside each phase.
