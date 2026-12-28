---
status: accepted; seam 4 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM7, #461)
---

# Fighters are typed data, and the ROM is one loader of them

The lifted engine read a fighter's moves straight out of the ROM: a header by its address in a move table, each entry of a stream by its address, a damage entry and a reaction's record by theirs. Story 24 of #442 asks for fighters as typed data instead, so that a fighter can come from somewhere other than the ROM (SM9), play on any side (SM10), and be more than two (SM12). SM7 starts with Ryu and Ken. The maintainer ruled the two questions the ticket left open: what names a frame once ROM addresses do not, and how fighter data is stored and loaded ("Your rec", 2026-12-27).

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

As plain Rust types, which a loader fills when the ROM loads. `fighter_data::Book::from_rom` gives Ryu and Ken from their move tables and what those reach: the walk follows each stream through its calls and jumps (the same reach the check at load follows, ADR-0040), the attacks' damage entries, the jumps' attacks, and the records of every reaction any damage entry of any fighter can start. `Program::power_on` loads the book, and the fight carries it beside the ROM. A file format waits for phase 3, when there is content of our own to store.

## The fight reads the typed data

Where a fighter has typed data, the fight reads its headers, stream entries, frames, jumps' attacks, damage and reactions from it, and nothing of those from the ROM. The fighter's state still keeps the original's bytes, as the projection, the checkpoints and the MAME comparisons need them: where the state names a stream entry or a damage entry it has the ROM's address of it. The loader's layout turns that address into the typed entry, as `routines.rs` turns a routine's address into its name, and keeps the bytes a frame has in a routine's place where they name none (`Handler::NeverCalled`). Typed keys in the state are SM13's to settle (snapshots and a hash of all the typed state). The fixes that key on a frame's address (the balanced roster's patches, the guard boxes) keep doing so until the rules layer names its points (SM11).

A fighter with typed data whose state names an address the layout lacks is a gap in the loader. The address is noted as an untranslated branch, which stops every run of the engine there, and the ROM is read. A program region whose Ryu or Ken does not load at all has his move table noted the same way when the program powers on. Where a read cannot note (the jump fixes look ahead along a stream for its landing, and ask where a jump's stream begins), a miss reads the ROM unnoted; the fighter's own frames reach the same places and note them there.

The CPU's fighters still read the ROM; SM8 types all twelve. So do the effects a fighter makes: the Hadoken's template, its animation and its boxes are an effect's records, read as every effect's are. Typing a fighter's projectiles is left to a later ticket. What the player handler reads for every player alike (the commands' directions, the strengths of the normals) and a routine's own tables (the crouching punch's holds, the scores' table, the countries' chip tables) stay in the code, as they belong to no fighter.

## Shown

- `tests/fighter_data.rs`:
  - Ryu and Ken load, with every move.
  - No number in their data is as large as an address of the ROM's tables or code (from 0x10000: a guard on the data's shape, not a proof, as the types hold no address).
  - A versus fight is played with every ROM byte their data came from (20,968 bytes) cleared at its first frame. Both fighters land hits, throw Hadokens and attack at their jumps' tops, and the fight plays as it does with those bytes, frame by frame, with nothing noted. With the same bytes cleared and no typed data, it does not.
  - Every move of both ROM tables agrees with the fighter export (DF8) of the 1987 style: its frames, boxes, ticks and how its path ends. No difference had to be listed.
- The copied proof passes. Its differential harness runs each routine from a state no load made, so it reads the ROM, as the original does, with no typed fighters: the fights above show the typed path.

## Considered Options

- **The state holds typed places.** The fighter's stream would be a place, not an address, and the projection would ask the layout for the address. Every save state, checkpoint and hash would change at once, and the projection has no ROM to ask. SM13 is the seam for typed state, so SM7 keeps the state's bytes.
- **A frame named by a walk along its move.** A walk from the header through its jumps, as the read model counts. Streams are shared and run into each other, so one frame would have many names. A frame's place in its own stream gives it one.
- **A file format now.** Nothing but the ROM gives a fighter yet, so a format would be designed for no content.
- **Only the CPU's fighters left to the ROM by a silent fallback.** A miss for a fighter with typed data would then read the ROM unseen, and "the fight reads only that" could not be shown. It is noted instead.
