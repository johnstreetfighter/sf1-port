---
status: accepted; the first of the seams ADR-0037 opens; amended by SM2 (#456) with moves and boxes; its proof moved onto the check of data against data by CT2 (#470, ADR-0046); the ten's moves named by ADR-0064 (CT10c, #518)
---

# The read model names the fight, and nothing outside the engine reads it by address

The lifted engine keeps the 1987 game's state in named types, and only its `state` module knows where the original kept each part in RAM. But nothing outside the engine could ask it about a fight: the game binary's `--lifted` run only stepped the machine and drew its picture, and every test that looked at a fight read the original's RAM through the proof's projection. Everything we build on the engine needs to read the fight: the session tests of our content, the Fair CPU's percept, the training display, online play's checks. So the first seam is a public read model (SM1, #455; story 23 of #442).

`PowerOnMachine::read()` returns a `ReadModel`, a small `Copy` value made fresh from the state in types each time it is called:

- **Where the game is** (`Place`): attract, start screen, select, fight, between rounds, bonus, continue, name entry, ending, game over and service. It is read from the machine's mode and from where slot 1, the game's flow, sleeps. The engine's own `match_over` reads slot 1 the same way. `Fight` is the round's fight loop and the frame of its KO.
- **The two players in the fight**, in the game's order (P1's side first), each with who they are (P1, P2 or the CPU), the health left in quarters of a cell out of `FULL_HEALTH` (48), the rounds won, the fighter's middle on the screen in pixels, which way they face, and whether they are knocked out.
- **The round** from 1, the round's **TIME** as the game counts it (100 as a round begins), the **winner** of the last round and of the match, and the **camera's** place along the stage. As in the 1987 game, nothing clears the last round's winner: it carries into the next game until a round there is won.

A shared reference is all it takes, so reading it changes nothing. A session test runs one game that reads it every frame beside one that never does, and their gameplay hashes agree on every frame.

The rule: **nothing outside the engine reads the fight by address.** Our crates read it through the read model alone. The only code that still reads the original's RAM is the proof's own: the projection (feature `projection`), which writes the state in the original's layout to compare it with MAME's recordings, and the differential harness's entry (feature `seam`). Both are test-only, and the copied guard tests keep them out of product builds. When the read model cannot answer a question, the answer is to widen the read model, never to read memory.

## Moves and boxes (SM2, #456)

Each player's reading also names the fighter and what they are doing, with the boxes of the frame they show:

- **The fighter** (`TournamentFighter`), one of the twelve, by the move table their player runs: the ROM's tables are all that tells them apart, and `fighters::layout` now names all twelve. SM2 gave Retsu's wrongly; SM3 (#457, ADR-0039) corrected it and checks every route's opponents by name.
- **The move** (`current_move`, a `MoveReading`): its slot in the fighter's table, its strength (1 light to 3 heavy), its name where the read model has one, and which of its frames shows, from 1.
  - The names are the move registry's and the fighter export's: `LP`, `cr.MK`, `SHORYUKEN`, `fj.HK`. Every fighter's shared moves are named as the engine's `Move` constants name them (stance, the walks, guards, crouch, jumps). Ryu's and Ken's own moves are named, and a slot two strengths share names each. The other fighters' own moves had no names yet, and typing the ten, in phase 2 and CT5 (ADR-0041, ADR-0050), named none. Since ADR-0064 (CT10c, #518), the twelve's normals are named alike by slot, but for Eagle's medium and heavy down-forward punches (slot 29), which the SF1+ style names for his two-stick thrust, and each of the ten's specials as his bank module names it.
  - The frame is counted along the move's stream in the ROM, from its header to where the fighter's stream points, following jumps and stepping over the routines it calls, as the export's table walk does. A jump's attack is counted from where the jump's top loaded it. Nothing new is kept in the state: the count is read each time, so the state's schema and the proof do not change. Where a routine sends the stream elsewhere, the frame is `None`. A loop counts again each time round.
- **The boxes** (`Boxes`): the point they are measured from (the middle of the pose, on the screen), the push box's reach each way, the tight and loose hurtboxes and the attack box, each by its middle ahead of and above that point and its half size, and whether the fighter is invulnerable. The attack box is there only while it can hit. `PlayerReading::on_screen` and `push_on_screen` give them as rectangles on the screen, whichever way the fighter faces.

The proof was `crates/sf-host/tests/lifted_moves.rs`; it is now the check of data against data in `crates/sf-sameness` (ADR-0046), whose list of intended differences holds the one listed below. The export (DF8) played each press in the translation's Arcade 1987 style, under Definitive Overhaul. The test plays the same presses in a versus fight, from the export's far place, and reads every frame of every move through the read model alone, 108 moves in all (54 for each fighter). On every frame the read model must name the move as the export does and count its frames from 1.

- **Under Definitive Overhaul's fixes**, as many as the lifted engine carries, every move's boxes, invulnerability and frames agree with the export, with one listed difference. 66 moves agree on every frame. The other 42 are all moves in the air (the jump attacks, the Shoryuken, the hurricane kick), and each ends one game frame sooner, on the frame it lands, where the export shows its last frame once more; every frame before that agrees. The list of intended differences allows this for a move in the air and for nothing else. It does not show why. The lifted engine is the 1987 code, its fights proven frame for frame against recordings of the original, so the frame more is the translation's, whose play the export records; that it holds a landing move's last frame is what the rows show, not a cause traced in the translation's code.
- Where the export's move hit (the fireballs, the hurricane kicks, the forward jump kicks), the hit spends the attack at a frame that hangs on the defender (Ryu there, Ken here) and where they stand, so later frames may have an attack box on one side only; where both have one, it must agree. The attack must still come out on the export's frame, or strike the defender on that frame: a hit on the attack's first live frame spends it before the frame is read, as the 1987 game's forward jump kicks do.
- **In the 1987 game itself**, all fixes off, as `--lifted` plays it, 58 moves agree as they are. The other 50 differ, and each comes to agree once the fixes the test names for it are turned on: `balanced_roster` (cr.HK, the Shoryuken, j.HK, and Ken's MK and forward jump kicks), `anytime_jump_attacks` (the forward jump punches), `positive_edge_attacks` with `interruptible_walk_cycle` and `disable_fireball_slowdown` (the fireball, and for Ken's `balanced_roster` too), and `positive_edge_attacks` with `balanced_roster` (the hurricane kick). The export's presses let go of forward before the 1987 game takes the button, and its fireball's pose lasts as long as the fireball is slowed. The test checks each listed reason: the move differs without its fixes and agrees with them.
- The export calls the push box's last two reaches "back, front". In the ROM's order they are the reach ahead and the reach behind: the engine pushes the fighters apart by them, and that shows which is which. The read model names them by that. The numbers are the same.

## The word "seam"

The lifted engine already has a module and a feature named `seam`: the differential harness's entry, where each translated routine is run from the original's registers. sf1-port's glossary uses "seam" for a named place where the engine is opened on purpose so our content can attach. `decomp/COPIED.md` says sf1-decomp's terms win for the 1987 core, so the harness's `seam` keeps its name, and nothing in the copied code is renamed. Where the two could be confused, write "the harness's seam" (or "the 68000 seam", as COPIED.md does) for that one. A seam on its own always means ours.

## Considered Options

- **Hand out the engine's own state types.** That shows the whole layout of 1987 state, and anything that reads them ties itself to how the lifted engine happens to store a thing. The read model names only what a reader needs, and the engine is free to change underneath it.
- **Keep reading the projection's RAM image outside the engine.** That is the address-reading the move set out to end, and the projection is test-only.
- **A borrowed view with accessor methods** in place of a value. A value is simpler to keep between frames (the `--lifted` run's log compares this frame's with the last), and it costs nothing at this size. With the boxes it is still a small `Copy` value, so SM2 kept it.
- **Keep a frame index in the fighter's state** in place of walking the stream. That changes the state's schema, which the proof reads and writes in the original's layout. A walk of a few dozen entries a read costs nothing that matters.
- **Rename the harness's `seam` to free the word.** That touches copied crates and their guard tests for a naming gain, against COPIED.md's rule that sf1-decomp's terms win in the 1987 core.

## Consequences

- The `--lifted` run logs where the game is, each round and match won, from the read model (`sf_host::lifted::fight_notes`).
- The read model's place comes from slot 1's flow. A new flow state needs a place, and the match over the flow states has no wildcard, so the compiler asks for one.
- Away from the fight a player's reading is whatever the last round or the screens between fights left in the fighters' objects. Readers read it in `Fight` and the screens just after.
- Tests of our content are written against the read model as that content comes over (ADR-0037).
