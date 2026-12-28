---
status: accepted; seam 4 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM7, #461; SM8, #462)
---

# Fighters are typed data, and the ROM is one loader of them

The lifted engine read a fighter's moves straight out of the ROM: a header by its address in a move table, each entry of a stream by its address, a damage entry and a reaction's record by theirs. Story 24 of #442 asks for fighters as typed data instead, so that a fighter can come from somewhere other than the ROM (SM9), play on any side (SM10), and be more than two (SM12). SM7 starts with Ryu and Ken; SM8 adds the CPU's ten. The maintainer ruled the two questions the ticket left open: what names a frame once ROM addresses do not, and how fighter data is stored and loaded ("Your rec", 2026-12-27).

## The typed fighter

`lifted_engine::fighter_data::FighterData` is a fighter as names and numbers:

- **Moves.** A header for each move, by the move's number: the first frame's pose and boxes, the move's state, action, sounds and steps, the attack's behaviour (an `AttackRoutine`, ADR-0040) where its bytes name one, and the place its stream begins.
- **Streams.** Each stream is a list of entries: a frame (its pose, holds and repeats, steps, boxes and flags, and its attack's behaviour), a call of a `StreamRoutine` with its byte, a jump to another place, or the end. A stream is named for what begins it: a move (`StreamName::Move`), a jump's attack, a reaction or a knock-out, or a place a call or a jump goes on at in no stream begun before it.
- **The attacks at a jump's top.** For each way to jump and each button, the strengths that pick an attack, its move and its stream.
- **Damage.** What its attacks and its projectiles do where they land: the points, the health taken, and the reaction the fighter hit goes into in each posture.
- **Reactions and knock-outs.** The moves a hit starts in it, by the number a damage entry gives: the stream, the action and the sound.

Nothing in it is an address of the original's: a place is a stream and an entry's index in it, and a test checks that no number in the data is as large as an address, as the fighter export's test does (DF8).

## What names a frame

A frame is named by its fighter, its stream, and its place among the stream's frames, counted from 1 (`FrameName`). Most streams are a move's, so a frame of Ryu's crouching kick is *Ryu, move 24, frame 3*. The read model already counts a move's frames from 1 (ADR-0038); its walk follows the stream's jumps, where a frame name is a frame's place in its own stream.

## How fighter data is stored and loaded

As plain Rust types, which a loader fills when the ROM loads. `fighter_data::Book::from_rom` gives the twelve from their move tables and what those reach: the walk follows each stream through its calls and jumps (the same reach the check at load follows, ADR-0040), the attacks' damage entries, the jumps' attacks, and the records of every reaction any damage entry of any fighter can start. `Program::power_on` loads the book, and the fight carries it beside the ROM. A file format waits for phase 3, when there is content of our own to store.

## The fight reads the typed data

Where a fighter has typed data, the fight reads its headers, stream entries, frames, jumps' attacks, damage and reactions from it, and nothing of those from the ROM. The fighter's state still keeps the original's bytes, as the projection, the checkpoints and the MAME comparisons need them: where the state names a stream entry or a damage entry it has the ROM's address of it. The loader's layout turns that address into the typed entry, as `routines.rs` turns a routine's address into its name, and keeps the bytes a frame or a call has in a routine's place where they name none (`Handler::NeverCalled`): a call of such bytes ends the typed stream, and the fight notes them where it comes to it, as on a tampered ROM. Typed keys in the state are SM13's to settle (snapshots and a hash of all the typed state). The fixes that key on a frame's address (the balanced roster's patches, the guard boxes) keep doing so until the rules layer names its points (SM11).

A fighter with typed data whose state names an address the layout lacks is a gap in the loader. The address is noted as an untranslated branch, which stops every run of the engine there, and the ROM is read. A program region one of whose twelve does not load at all has his move table noted the same way when the program powers on. Where a read cannot note (the jump fixes look ahead along a stream for its landing, and ask where a jump's stream begins), a miss reads the ROM unnoted; the fighter's own frames reach the same places and note them there.

The effects a fighter makes still read the ROM: the Hadoken's template, its animation and its boxes are an effect's records, read as every effect's are. Typing a fighter's projectiles is left to a later ticket. What the player handler reads for every player alike (the commands' directions, the strengths of the normals) and a routine's own tables (the crouching punch's holds, the scores' table, the countries' chip tables) stay in the code, as they belong to no fighter.

## The CPU's ten (SM8)

A CPU fighter is typed as Ryu and Ken are, from his move table and what it reaches, with three things of his own:

- **Thirteen moves**, the CPU's table's, and no attacks at a jump's top: no stream of his calls one.
- **The CPU's tables give him more.** The records of his reactions and knock-outs are in a table of the CPU's for each opponent of each route; every opponent that is him has the same two, which the loader checks, and a fighter given two different ones does not load. The streams the CPU's deeds go on with (its answers and its attacks, for every country a game can start in) are loaded as his.
- **Joe's crouch** is in his table, but nothing starts it (ADR-0040's check at load leaves it out for the same reason): its stream would be the bytes of another read out of line. The typed header has no stream, and a fight that started it would note it.

The CPU's own tables (its ranges, its choices of moves, its deeds' moves and actions, and how far a player's attacks reach) stay where they are: they are how the CPU fights, not what its fighter is. A deed in the state keeps the address of the stream it goes on with, which the layout turns into the typed entry. The rules layer (SM11) and SM10, where any side plays any fighter, take them up.

## Shown

- `tests/fighter_data.rs`:
  - The twelve load, each with every move of his table.
  - No number in their data is as large as an address of the ROM's tables or code (from 0x10000: a guard on the data's shape, not a proof, as the types hold no address).
  - A versus fight is played with every ROM byte their data came from (20,968 bytes) cleared at its first frame. Both fighters land hits, throw Hadokens and attack at their jumps' tops, and the fight plays as it does with those bytes, frame by frame, with nothing noted. With the same bytes cleared and no typed data, it does not.
  - Every move of Ryu's and Ken's ROM tables agrees with the fighter export (DF8) of the 1987 style: its frames, boxes, ticks and how its path ends. No difference had to be listed.
  - A recorded one-player game (`sf-full-1p-01`), in which Ryu beats all ten of the CPU's, plays from power-on through Sagat's fall (39,775 frames) the same, frame by frame, with nothing noted, with every ROM byte the twelve's data came from (93,222 bytes) cleared. With the same bytes cleared and no typed data, it does not.
  - The CPU's ten agree with the fighter export where it shows their 1987 data. The export's 1987 style for them is the old port's table of each as a player's fighter, from its data bank (ADR-0014), whose first 13 slots are the CPU's. The test lists the differences, all of them the bank's: slots 4 to 8 hold the bank's own moves for a player, and for Sagat 4 to 11; the bank copies a stream up to the CPU's follow-up and ends it there, so slots 9 to 11 show the same frames and end differently; the export's walk goes on past Geki's teleport in slot 12, where the typed stream ends at the call that picks where he comes out. The slots from 13 on are the bank's alone.
- The copied proof passes. Its differential harness runs each routine from a state no load made, so it reads the ROM, as the original does, with no typed fighters: the fights above show the typed path.

## Considered Options

- **The state holds typed places.** The fighter's stream would be a place, not an address, and the projection would ask the layout for the address. Every save state, checkpoint and hash would change at once, and the projection has no ROM to ask. SM13 is the seam for typed state, so SM7 keeps the state's bytes.
- **A frame named by a walk along its move.** A walk from the header through its jumps, as the read model counts. Streams are shared and run into each other, so one frame would have many names. A frame's place in its own stream gives it one.
- **A file format now.** Nothing but the ROM gives a fighter yet, so a format would be designed for no content.
- **Only the CPU's fighters left to the ROM by a silent fallback.** A miss for a fighter with typed data would then read the ROM unseen, and "the fight reads only that" could not be shown. It is noted instead.
