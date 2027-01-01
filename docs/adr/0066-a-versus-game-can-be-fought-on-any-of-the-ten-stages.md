---
status: accepted (CT27, #495, part 1)
---

# A versus game can be fought on any of the ten stages

CT27 asks for every stage, fighter palette and tint and the mirror palettes on the lifted engine, so the game looks the same, with a chosen frame of each matching the old engine's picture. It is taken in parts under its number:
- this part: the ten stages, chosen and drawn, and the picture of each against the old engine's;
- the next: each fighter's own palette and the twelve mirror palettes, on the same comparison;
- left to the maintainer: whether the VS screens and the ending views are CT27's or phase 4's, and whether a tint is drawn before a style has one (Not done).

The translation has ten stages, each the home of one of the ten opponents. Each is read from the ROM's tables (`rom_stage`): its places on the two scroll layers, its country's two palettes, and its tune. The test stage is the developer's alone (inventory ruling 2). Its stage select offers the ten in Local and Training, never in Arcade or under Faithful 1987. Its stage gates then read the picked stage in place of the route's at every round's set-up, every palette request and every tune, and skip the country's screen (`picked_stage`, `stage_reset`, `request_country_palette`, `request_stage_palette`, `stage_music`, `country_intro_start`).

The lifted engine drew a stage only as the route gives it. A one-player game meets all ten going up the route, and the copied proof draws them against MAME (`full_1p`). A direct start fights its first fight, so it reached four: Retsu's from Japan, Lee's from China, Joe's from the USA and Birdie's from England.

## Decision

- **`stages::Stage` names the ten**, each by the opponent whose home it is, in the order of the ROM's first route, Japan's, whose tables list them so. Ryu and Ken have no stage.
- **The direct start carries the choice** (`DirectStart::stage`), beside who plays and the country. A start is built with `DirectStart::new(players, country)`, which chooses no stage and takes the boot's random state, and `on(stage)` chooses one.
  - The tests build their starts with `new`, so a later field needs no sweep of them.
  - The host's loaders take the stage with the start.
  - Only a versus game has one: the translation offers a stage for Local and Training, never for a game up the route. A one-player start with a stage is refused.
- **The game keeps it as sf1-port's own state** (`GameState::chosen_stage`, `GameState.v10`), not in `Play`, which holds the original's RAM. The snapshots carry it and the hash tells it apart.
- **It holds while the versus game is played**: in a game, in versus. The attract demo, and a winner's carry-on against the CPU, go up the route's stages, as the 1987 game plays them.
- **It ends with the match it was chosen for.** A won match forgets it (`match_end::part`), so a challenger who joins the winner's carry-on fights on the route's stage, drawn in its own palettes; were it kept, the challenger's versus fight would take the chosen stage's places but keep the route country's foreground palette, which nothing asks for again on that path. A game over forgets it too (`continuation::game_over`), so a game begun later with coins has none. The translation's pick lasts as long as its configuration does; the lifted game has no select to choose again from, so the choice belongs to the one match the direct start begins.
- **Where it is read**: the stage's places at each round's set-up, its country's palettes at every request of them, and its tune each round. The route's tables give them where no stage is chosen, as before. A chosen stage is read at its place in the first route's tables, as the translation's `rom_stage` reads it.
- **A chosen stage skips the country's screen**, as the translation's does. The screen would show the route's country in the chosen stage's colours. The fight's foreground palette, the chosen stage's, is still asked for there, and the screen ends after the frame that loads it.
- **Its tune is the stage's own 1987 tune**, as the translation plays a picked stage outside Faithful 1987. Its later tunes and cues are CT29's (#497).
- **The read model names the stage in a fight** (`ReadModel::stage`, in `Place::Fight`): the chosen one, or the route's for the fight, found by its foreground place in the first route's table, as the translation's `ladder_opponent` finds an opponent.

### The seams the tests sit at

- The lifted engine's direct start, read model and scene (`decomp/crates/sf-engine/tests/stages.rs`): each stage chosen reaches the fight named, with its scroll places, palettes and tune as the translation's pinned table gives them, and holds them into the next round; the route's own stage chosen draws as no stage chosen; a one-player start with a stage is refused. The choice's unit tests sit in `stages.rs`.
- The host's lifted game against the old engine (`crates/sf-host/tests/lifted_stages.rs`): each stage chosen on both, the two pictures at P1's first stance in the fight, and the scene's stage registers and palettes.

## The difference written down

The old engine's versus fight, started from its select with no coin, never draws the score row's three numbers: P1's score, the top score and P2's. Their 24 text cells stay blank, in the picture's rows 8 to 15. The lifted game draws them, as the 1987 game does and as MAME shows it (`versus_scene`, pixel for pixel). The difference is the same on every stage and with no stage chosen on either engine, so it predates CT27 and is not the stage's. The host's check holds it to those cells and rows alone, with no stage chosen as with each of the ten, and finds the old engine's cells blank.

## Shown

- **The engine's tests** (`tests/stages.rs`, 8, and 2 unit tests):
  - each of the ten, chosen for a versus game from Japan, reaches the fight with the read model naming it, the foreground at its place and the camera's, the background within its drift, and its country's two palettes in the palette RAM, all against the pinned table; the next round has them again, and its set-up plays the stage's tune and no other stage's;
  - from each of the four countries, versus and one player, the read model names the route's first stage; a versus game that chooses that stage draws its first fight frame with the same registers, palettes, tiles and sprites as one that chooses none;
  - a snapshot carries the choice, restored whole, and the hash tells two stages apart;
  - a match on Sagat's stage won by P1, a Hadoken landed in each round and each won on time, goes on to a carry-on on the route's stage, drawn in that stage's places and palettes; a challenger who joins it, with a coin and P2's start, fights on the same route stage, drawn the same;
  - a directly started game on Sagat's stage, left idle to its game over and the attract, then begun again with two coins and P2's start, fights on the route's first stage, Retsu's;
  - a one-player start with a stage is refused before the machine powers on;
  - the ten stages' owners are the ten opponents, and Ryu and Ken have none;
  - the choice holds in a versus game alone: not in a one-player game, a carry-on against the CPU or the attract demo; and the game state's hash tells the chosen stage apart.
- **The negative controls**: with the choice never holding, the first test fails at Geki's stage, the first that is not the route's, and the snapshot test fails too. Without the won match's forgetting, the challenger's test fails; without the game over's, the test of a game begun later fails. With each lifted stage compared against the old engine's next one, the host's check fails at the first, on the scroll registers.
- **The copied proof** passed 843 of 843, and the one test skipped for missing data is the ruled ledger test. The host's lifted tests and sameness passed 53 of 53, and the lifted set with the audits 168 of 168.
- **The host's check** (`lifted_stages.rs`, 2): the ten stages, and the route's first with none chosen on either engine, draw as the old engine draws them at P1's first stance, the registers, the palettes, the tiles and the pixels, but for the score row above; and the ten pictures all differ.

## Not done

- **The test stage**: the developer's alone (ruling 2).
- **The stage select**, its RANDOM pick and its previews: phase 4's front end (inventory 1160 to 1166, 1512, 1513). The ten stages' lines stay open for "listed on the stage select" alone.
- **The VS screens and the ending views**: they need map pages the lifted picture does not draw. Whether they are CT27's or phase 4's is the maintainer's to say.
- **Each fighter's palette and the mirror palettes**: the next part.
- **Tints**: no tint is drawn in the 1987 or SF1+ style. Each later style's come with its ticket, and the move effects' with CT28 (#496).
