---
status: accepted; the first of the seams ADR-0037 opens
---

# The read model names the fight, and nothing outside the engine reads it by address

The lifted engine keeps the 1987 game's state in named types, and only its `state` module knows where the original kept each part in RAM. But nothing outside the engine could ask it about a fight: the game binary's `--lifted` run only stepped the machine and drew its picture, and every test that looked at a fight read the original's RAM through the proof's projection. Everything we build on the engine needs to read the fight: the session tests of our content, the Fair CPU's percept, the training display, online play's checks. So the first seam is a public read model (SM1, #455; story 23 of #442).

`PowerOnMachine::read()` returns a `ReadModel`, a small `Copy` value made fresh from the state in types each time it is called:

- **Where the game is** (`Place`): attract, start screen, select, fight, between rounds, bonus, continue, name entry, ending, game over and service. It is read from the machine's mode and from where slot 1, the game's flow, sleeps. The engine's own `match_over` reads slot 1 the same way. `Fight` is the round's fight loop and the frame of its KO.
- **The two players in the fight**, in the game's order (P1's side first), each with who they are (P1, P2 or the CPU), the health left in quarters of a cell out of `FULL_HEALTH` (48), the rounds won, the fighter's middle on the screen in pixels, which way they face, and whether they are knocked out.
- **The round** from 1, the round's **TIME** as the game counts it (100 as a round begins), the **winner** of the last round and of the match, and the **camera's** place along the stage. As in the 1987 game, nothing clears the last round's winner: it carries into the next game until a round there is won.

A shared reference is all it takes, so reading it changes nothing. A session test runs one game that reads it every frame beside one that never does, and their gameplay hashes agree on every frame.

The rule: **nothing outside the engine reads the fight by address.** Our crates read it through the read model alone. The only code that still reads the original's RAM is the proof's own: the projection (feature `projection`), which writes the state in the original's layout to compare it with MAME's recordings, and the differential harness's entry (feature `seam`). Both are test-only, and the copied guard tests keep them out of product builds. When the read model cannot answer a question, the answer is to widen the read model, never to read memory.

SM2 (#456) adds moves and boxes to the read model.

## The word "seam"

The lifted engine already has a module and a feature named `seam`: the differential harness's entry, where each translated routine is run from the original's registers. sf1-port's glossary uses "seam" for a named place where the engine is opened on purpose so our content can attach. `decomp/COPIED.md` says sf1-decomp's terms win for the 1987 core, so the harness's `seam` keeps its name, and nothing in the copied code is renamed. Where the two could be confused, write "the harness's seam" (or "the 68000 seam", as COPIED.md does) for that one. A seam on its own always means ours.

## Considered Options

- **Hand out the engine's own state types.** That shows the whole layout of 1987 state, and anything that reads them ties itself to how the lifted engine happens to store a thing. The read model names only what a reader needs, and the engine is free to change underneath it.
- **Keep reading the projection's RAM image outside the engine.** That is the address-reading the move set out to end, and the projection is test-only.
- **A borrowed view with accessor methods** in place of a value. A value is simpler to keep between frames (the `--lifted` run's log compares this frame's with the last), and it costs nothing at this size. If it grows heavy with boxes, SM2 may change that.
- **Rename the harness's `seam` to free the word.** That touches copied crates and their guard tests for a naming gain, against COPIED.md's rule that sf1-decomp's terms win in the 1987 core.

## Consequences

- The `--lifted` run logs where the game is, each round and match won, from the read model (`sf_host::lifted::fight_notes`).
- The read model's place comes from slot 1's flow. A new flow state needs a place, and the match over the flow states has no wildcard, so the compiler asks for one.
- Away from the fight a player's reading is whatever the last round or the screens between fights left in the fighters' objects. Readers read it in `Fight` and the screens just after.
- Tests of our content are written against the read model as that content comes over (ADR-0037).
