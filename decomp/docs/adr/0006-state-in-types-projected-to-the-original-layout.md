# The game's state is in named types, projected to the original's layout for the checks

The game program's state moved out of one block of bytes at the original's addresses into named Rust types, one group at a time ([docs/typed-state-plan.md](../typed-state-plan.md), #47 to #55). Every check still speaks the original's bytes. Each group has two functions: `load` reads it from an image of the original's RAM, and `project` writes it back to one. The MAME comparisons, the starts from a recording and the differential harness go through them; the game does not.

What holds the types to the original:

- **The round trip.** Loading and projecting gives back every byte a group owns, for every RAM dump of every kept recording (408,285 of them at #47). `milestone0.py` runs it over each batch's recordings, after the batch's tests.
- **The harness starts both sides from the types.** A synthesized state goes through `load` and `project` before the original runs, so a random byte that the types have no value for never tells the two sides apart.
- **The game's code can't name the original's RAM.** Through `Bus` it panics in every test build, and a test scans the source for its addresses.
- **A map gives every byte one owner**: a group, a stack, or nobody. A test checks it, and the round trip checks that nobody's bytes are 0 in every dump. One range has two owners that never meet, the fighters' swap buffer and the service mode's state. The map names it as such.

A field narrows from a number to a `bool` or an enum only where the original's code writes a fixed set of values, and the type says which code that is. A narrower type narrows what the harness tries.

ROM data stays read by address, through `Rom`, which can only reach the ROM.

## Considered Options

- **Typed views over the byte block** (an accessor per field, the bytes kept): the least work, and no projection to write, but the state would still be the original's layout with names on it, and every address would stay reachable from everywhere.
- **All the groups in one change**: no time with the state in two places, but nothing could be checked until the end.

## Consequences

From #47 to #54 the state was in two places: the types that had moved, and the block. Since #55 there is no block. What the original has in RAM and the engine has not (the stacks, a sleeping task's registers) is with the harness's registers, in `seam/memory.rs`. The code that starts from a recording reads the tasks' places out of its stacks, in `scheduler/restore.rs`.

The music program is the exception. Its state stays in its packed RAM layout, through named records, because its records overlap and its streams can run into RAM ([the RAM projection](../reference/ram-projection.md#the-music-z80-program)).

The service mode's RAM test fills all of RAM with patterns, which is no state of the game. `WorkRam` tells such an image from a game's.
