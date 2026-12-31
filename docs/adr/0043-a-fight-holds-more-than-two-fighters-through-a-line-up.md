---
status: accepted; seam 6 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM12, #466)
---

# A fight holds more than two fighters through a line-up

The 1987 fight has two fighters, each the other's opponent for the whole round. Story 28 of #442 asks for a fight that can hold more, so that Dramatic Battle has a place. The maintainer ruled the four questions the ticket left open (2026-12-28):

- Any player can be on any side, and the CPU can drive more than one fighter.
- A fighter's opponent is the nearest one standing on the other side, chosen each frame.
- An attack can hit any fighter on the other side, never one on its own side. A move that only ever takes one target, such as a throw or a grab, keeps one.
- A side is out of the round when all its fighters are down. At time over, the side with more health in total wins. The third fighter has no health bar or name on the screen yet; the read model gives his state.

## The line-up

A fight of three is started with `PowerOnMachine::start_lineup`. Each of the three players, P1, P2 and the CPU, is an `Entrant`: a fighter seated as SM10 seats one (`Seat`), a `Side`, and a `Driver`, a person or the CPU. The CPU drives its own player, and each side has one fighter at least. The game underneath is a versus game, and the country gives the CPU's tables.

The three players are the original's three structures: in 1987 a versus fight leaves the CPU's empty, and a one-player fight leaves P2's. The engine keeps the line-up in the game's state (`GameState.lineup`, `Lineup.v1`, hashed in `GameState.v9`), so snapshots save it with the rest. Without a line-up nothing reads it, and the fight is the 1987 one, which the copied proof holds.

The third fighter has a third place, `FighterSlot::Third` (`FighterSlot.v2`), in an object the original never uses (offset 0x1000, where the translation's Dramatic Battle had it, ADR-0016). It is kept beside the two (`Fighters.third`, `Fighters.v2`) and drawn after them, in the half of the sprite list the original leaves empty. Nothing projects it into an image of the original's RAM: the recordings, the MAME comparisons and the differential harness only ever see 1987's two.

P1's fighter takes the first place, P2's the second and the CPU's the third. In a line-up each player keeps his own state for the options and the rules (`Bus::place_of`), since P2 and the CPU fight at once; without one the CPU shares P2's, as sf1-decomp has it.

## A round of three

- **Places.** A table's walk in goes to its own side's place, so a line-up's fighters start standing: each side's first at the side's place, the next 60 pixels behind.
- **The HUD.** The first player of each side, his side's lead, has the side's health bar, name and round markers. P1 and P2 keep their scores. The others' damage is taken but not drawn.
- **Opponents.** Before the fighters run, each one's opponent becomes the nearest fighter on the other side still standing. The engine sets it where the 1987 routines look for it, the fighter's opponent and his player's other fighter, so facing, the CPU's choices, pushes and reactions keep working unchanged. The fighters run in the players' order.
- **Drivers.** A person's fighter takes his stick, as in 1987. One the CPU drives takes the CPU's decision when free, from the country's tables. A person's fighter the CPU drives uses his own range roll in the CPU's place for that frame. He does not begin a move his table lacks, and he has no follow-up at a move's end: those are a person's side's in the original.
- **Hits.** A frame that can hit is tried against each fighter on the other side, the nearest first, and hits each it touches; then it can hit no more, as in 1987. A projectile hits the first fighter on the other side it touches. A side's own fighters push only the other side's, so they pass through each other and cannot hurt each other. The 1987 hit routines have no move that throws or holds its target. One that does takes its opponent alone: the throw, a rule since CT9b, grabs the walker's opponent, cannot hit, and holds the two to each other until it is over (ADR-0060).
- **The camera** follows the two leads, as it follows the two in 1987; the others' requests to scroll are dropped.
- **The round's end.** A side is out when all its fighters are down, which ends the round as a knock-out does; both out at once is a double knock-out. The winning side's lead wins the round, each player on the side counts the win, and those still standing take the victory pose. At time over the sides' total health is compared. The match is counted by the leads' wins.

## The rules layer

The named points (ADR-0042) are called for each fighter a person drives, P1's and P2's at once in a fight of three, and the knock-out point for those the CPU drives too. The points about what a fighter can do with his stick and buttons are a person's, so a fighter the CPU drives does not reach them. The recovery buffer keeps each person's press in his own place.

## Not done

- A health bar and name for the third fighter, and the walk in, are phase 3, with the rest of Dramatic Battle's look.
- After a line-up's match is won, the 1987 versus flow goes on from the winning lead. The screens between matches for a line-up are phase 3.
- The CPU drives a person's fighter with the country's tables, by move number. Each fighter's own CPU tables are phase 3.
- The read model gives three players at most, one for each of the original's structures. A fourth would need a fourth structure.

## Shown

- `decomp/crates/sf-engine/tests/two_against_one.rs`, through the read model, with nothing noted on any frame:
  - Ryu (P1) and Ken (P2, driven by the CPU) against Retsu: all three are read, the pair starts on the left, the CPU drives Ken as well as Retsu, Retsu is hit and the round ends, and the winning side counts the win for each of its players.
  - Not tested here: the nearest opponent chosen as fighters cross, one frame hitting two fighters, a projectile in a line-up, time over and a double knock-out in a line-up.
  - Ken punches from behind Ryu, his partner, with the punch's box on Ryu's body: Ryu takes no damage. The test fails if a strike reaches a fighter's own side.
  - With Ken knocked out and Ryu still standing, the round goes on: TIME runs and nobody has won it.
  - With the recovery buffer on, P1's and P2's kicks pressed in their punches both come out on their first free frames.
- The 1987 fight is unchanged with the line-up seam in place: the copied proof passes, with no test skipped for missing data.
