---
status: accepted; seam 2 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM3, #457)
---

# A fight starts directly, and matches the coin-and-Start path in the state the fight plays from

To reach a fight, the game binary's `--lifted` run and every session test so far fed the lifted engine coin and Start presses through the attract mode and the country select, as the front end's cabinet driver does. Training, online play and the session tests of our content all need to begin at a fight they name, without hidden presses. So the second seam is a direct start (SM3, #457; story 27 of #442).

`PowerOnMachine::start_fight(rom, io, config, &DirectStart)` returns the machine at the fight's first frame, or `None` if it never gets there (the service mode's switch keeps the cabinet out of the attract mode). A `DirectStart` names:

- **Who plays** (`Players`): one player, P1 against the CPU, as P1's start button gives it; or versus, P1 against P2, as P2's start button with two credits gives it.
- **The country** the game starts from (`Country`): Japan, China, the USA or England, as the country select takes it. The 1987 select offers China and England only when the countries switch gives four; a direct start takes any of them.
- **The random state** the game begins with (`RandomState`), or `None` for the one the boot left. `PowerOnMachine::random_state()` gives it from any machine.

The settings are the cabinet's switches (`io`) and the match's rules (`config`), as for a machine powered on.

The 1987 game seats Ryu on P1's side and Ken on P2's, and nobody picks a fighter. So versus is Ryu against Ken, and one player is Ryu against the country's first opponent: Retsu, Lee, Joe or Birdie. `DirectStart::fighters()` names them. Naming any fighter on either side is the fighters-as-data seam's.

## What it does

The machine powers on and boots, with no input held, to the attract mode, where a credit would be taken. There, between two frames, it does what a credit, a start button and the country select leave: slot 2's screen is killed and slot 1 spawned at the start screen's entry, as the credit does; the start screen's set-up runs (the game's mode, no objects, the sound stopped, the text layer cleared) with the mode the button would give; and the select's leave runs with the country's route, which reads the route's opponents and spawns slot 2 for the country's screens. Then the random state is put in, and the machine runs on through the country's screens and the walk-in to the fight's first frame.

The start screen's texts, the select's map, its countdown and its button latches are not set going. Nothing after them reads them before starting them anew. Faults planted while writing it, and not kept as tests, showed that setting them going changes nothing the test compares. No credit is taken, because none was given: the coin-and-Start path ends with none either.

## What it matches (the maintainer's ruling)

A direct start's first fight frame is the coin-and-Start path's in the read model and in the state the fight plays from, and the two play on alike. It is not the coin path's in every bit of the machine's state, which no direct start can be: the random state steps every frame of the attract mode, from the players' inputs, and the screens a direct start skips leave their own traces. So the random state is one of the start's settings, and what the skipped screens leave behind is not compared:

- the frame counts, which nothing reads;
- where the sound queue's ring stands, empty in both;
- the start screen's blink;
- the countdowns of the select, the continue, the name entry and the ranking, each started anew before it is read, while neither game has started one since the first fight frame;
- in versus, slot 3's count, which only a one-player game reads.

The random state goes in as the game begins, not at the fight's first frame, because the CPU has picked its range from it by then. It is the random bytes, slot 7's task, which steps them, and that slot's place in its seven-frame round.

The proof is `decomp/crates/sf-engine/tests/direct_start.rs`, with the leftover rule in `direct::proof`, behind the test-only `projection` feature: the engine library holds no file code, so its ROM-backed tests live outside it. For one player in each of the four countries, two of them under the four-country switch, and for versus in Japan and the USA, it plays the coin-and-Start path and takes the random state as its select is left. A direct start given that state must then show the same read model at the first fight frame. Its gameplay state, with those leftovers set to the coin path's, must have the same canonical hash. The two must then play 2,400 frames of the same inputs with the same read model on every frame, and the same state at the end. Faults planted while writing it, and not kept as tests, failed it: a direct start that ignores the random state, and one that leaves out the credit's spawn of slot 1. `crates/sf-host/tests/lifted_session.rs` starts a fight through the host, which stands at the fight on its first reading, and P1 walks on the host's stick.

A check written for this ticket found a wrong move table in SM2's read model: Retsu's is at `0x16e6c`, not `0x1698c`, so Retsu was read as nobody. `fighters::layout` now has the right one. A test reads every route's ten opponents out of the ROM, and the read model must name them in the route's order.

## Considered Options

- **Every bit of state against the earliest coin path.** Rejected by the maintainer's ruling: it pins the start to one coin path's timing, and the random state and the attract mode's traces would have to be copied in whole, which says nothing about the fight.
- **Build the fight's state from nothing, with no boot.** Rejected: the boot sets up the RAM, the colours, the tasks and the ranking, all of it proven against recordings, and the attract mode is where a credit is taken. The boot to it takes the warning screen's 794 frames.
- **Keep the hidden presses** (the cabinet driver). Rejected: it is what the ticket replaces, and it ties every caller to the attract mode's timing and the select's five seconds.
- **Put the random state in at the fight's first frame.** Rejected: the CPU has picked its range by then. One-player Japan showed it, with a different range at the first fight frame.
- **Refuse China and England when the switch gives two countries.** Not done: a direct start is a seam for our modes, and nothing in the fight depends on the switch once the route is chosen. The doc comment says so.
