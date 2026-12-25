# Plan: the game's state in named types

**Status: approved and published as sub-issues of the spec (sf1-decomp #1), #47 to #55. #47 to #55 are done: the method holds ([ADR-0006](adr/0006-state-in-types-projected-to-the-original-layout.md)). The rest of this page is the plan as it was written at 0.37.3.**

## Why

The spec (sf1-decomp #1) wants pass 2 to leave "no registers, flags or raw RAM addresses in game code, and state in named types that follow the game's concepts". The registers and flags are gone. The state is not in types yet: the game program still keeps it as one block of bytes at the original's addresses, and reads fields by offset:

```rust
self.rb(player + player::HEALTH_CELLS)   // now
player.health.cells                      // the goal
```

That was right while the lift ran. [ADR-0002](adr/0002-every-byte-of-code-with-differential-tests.md)'s amendment keeps the RAM layout "until its last reader is lifted", and each pass-2 ticket allowed it. #46 lifted the last reader, so the layout can now go.

## What there is today

Reads and writes of memory through `Bus` in `sf-engine`, counted in the source at 0.37.2 (reads include ROM tables, which stay):

| Module | Accesses |
| --- | --- |
| `flow` | 365 |
| `fighters` | 289 |
| `display` | 191 |
| `overlay.rs` (the diagnostic overlay) | 118 |
| `hits` | 117 |
| `service` | 112 |
| `opponent` | 82 |
| `scheduler` | 79 |
| `fighter.rs` | 45 |
| `inputs` | 37 |
| `seam` (test only) | 110 |

Four things outside the game code depend on the bytes:

- **The MAME comparisons** read the RAM projection, which today copies the bytes: 342 calls in 39 `sf-engine` test files. They don't change.
- **The differential harness** starts both sides from one RAM image, random except for each routine's preconditions, and compares the images after.
- **Checkpoints**: a fight starts from a recording's RAM dump, and some tests change bytes in it first.
- **The renderer** reads the sprite list out of object RAM.

## The design

**State loads from an image and writes back to one.** Each group of state is a Rust type with two test-side functions, `load(&image)` and `project(&mut image)`. The game never calls them. Comparisons, checkpoints and the harness keep speaking bytes, so no scenario test needs rewriting, as the spec requires.

**Three checks hold it:**

1. **Round trip.** For every RAM dump in the recordings, `project(load(dump))` gives back every byte the state owns. This proves that the types can hold every state the recorded game reaches.
2. **MAME.** The frame-by-frame comparisons, unchanged.
3. **The differential harness**, unchanged except at the start: both sides start from `project(load(image))`. A random byte in a field with a fixed set of values then becomes one of those values on both sides, so neither starts from a state the types can't hold.

**Numbers stay numbers.** A field becomes an enum or a reference only if the program's own code writes a fixed set of values to it. The rest keep their integer type, and so keep the harness's full random range. Narrowing a type narrows what the harness tests, so each one needs the code that proves the set, noted beside the type.

**Evidence that it can work.** 67,515 dumps, sampled from all 262 kept recordings:

| Field | Values seen |
| --- | --- |
| A fighter's player and opponent pointers | 0, or one of the three player structures |
| A player's two fighter offsets | 0, or one of the two fighter places |
| A player's input pointer | 0, or one of the two input bytes |
| The round's winner | 0, or one of the three player structures |
| The two saved places of slot 3's task | 0, or 3 and 4 code addresses |
| A task slot's state | 3 of its 5 named states |

The only other values are 0x55 and 0xaa bytes, from the service mode's RAM test, which fills all of RAM with those patterns. The state needs a "RAM test is running" case whose projection is the pattern.

This is a sample, and it covers only recorded play. Ticket 1's round trip covers every dump, and each ticket proves its sets from the code.

**Moving one group at a time.** A ticket moves one group of state out of the byte block and changes everything that uses it. The bytes a moved group used to own stop being readable or writable through `Bus`: in tests, touching one panics. A missed reader then fails at once instead of reading stale bytes.

**What stays as it is:**

- **ROM tables** stay read by address. They are the player's data, decoded when the game runs (user story 30). They get a reader of their own, so a ROM address can't reach RAM.
- **The text layer and the palette** are the board's video memory, and stay as arrays the renderer reads.
- **The music program** keeps its packed layout. A quirk walks its records at addresses that are no record's start, and a stream may read the state itself as events, so separate types could not hold it (`crates/sf-audio/src/music/layout.rs`). The spec gets a sentence saying so.

## Known hard spots

- **The fighters' swap** (0x3b852) copies poses through a buffer, sized by one pose and sometimes by the larger of two, so cells of an older pose can stay behind. The cells have to be a plain array with the same partial copy.
- **The CPU's structure** shares the players' layout but keeps its range roll in +0x16 to +0x1b, and the top-score check reads its score bytes, a kept quirk.
- **RAM offsets inside the ROM.** The continue and the game over read where the credits are from the original's instructions, so that tests can patch them. Those offsets must map to the credits' type.
- **Effects and fighters are also sprites.** The first 8 bytes of each object are what the board draws. The sprite list has to be built from the types for the renderer, without changing a pixel.
- **The optional fixes and the diagnostic overlay** read the same fields, so each ticket converts their uses too.

## Tickets

Each ends with the full suite, all 301 MAME tests, the round trip and the differential tests passing, and a version bump. Labels: `ready-for-agent`. Parent: #1.

### 1. Typed state: the method, proved on the inputs (sf1-decomp #47)

*Blocked by: none.*

The whole method on the smallest group: the coin slots, credits, button latches, the IN1 copy, the coin and auxiliary control copies, and the random state.

- [ ] An ADR records the design above, and ADR-0002 points to it.
- [ ] A map lists every byte of 0xff8000-0xffffff as owned by a group, a stack, or never used. A test checks that no byte has two owners.
- [ ] ROM reads have their own reader, which can't reach RAM.
- [ ] The inputs' state is in types, and `inputs` has no RAM address outside its load and projection.
- [ ] The round trip passes on every dump of the kept recordings, the RAM test's included.
- [ ] The harness starts both sides from the projected image, and a broken copy of an inputs routine still fails.
- [ ] Touching a moved byte through `Bus` panics in tests.

If this ticket shows that the design doesn't hold, stop there and revise the plan before ticket 2.

### 2. Typed state: the scheduler, the vblank's requests and the sound queue (sf1-decomp #48)

*Blocked by: sf1-decomp #47.*

- [ ] The slot table, frame counters, palette request, sound ring and boot settings are in types.
- [ ] Slot 3's two saved places are an enum instead of code addresses.
- [ ] The bytes that the translation does not keep (saved registers, stacks) stay listed as such.

### 3. Typed state: the game, the round and the ranking (sf1-decomp #49)

*Blocked by: sf1-decomp #48.*

- [ ] The game mode, scene, stage, fight, route, round, winner, TIME, tallies, ranking, top score and name entry are in types that follow the glossary.
- [ ] The scene's flags are named, with every combination the program makes.
- [ ] The scroll copies, the camera and the screen event are in types.
- [ ] The tests that patch the ROM's credit offsets still work.

### 4. Typed state: the players (sf1-decomp #50)

*Blocked by: sf1-decomp #49.*

- [ ] P1, P2 and the CPU are `Player` values: health, score, wins, latches and command trackers.
- [ ] Code names a player by an identifier, not by the address of its structure.
- [ ] The CPU's range roll is its own type, and the top-score quirk still holds.

### 5. Typed state: the effects and the sprite list (sf1-decomp #51)

*Blocked by: sf1-decomp #50.*

- [ ] The twelve effect slots are `Effect` values: owner, target, stream, collision, loop.
- [ ] The renderer takes a sprite list built from the types, and the pixel comparisons still match.

### 6. Typed state: the fighters (sf1-decomp #52)

*Blocked by: sf1-decomp #51.* The largest and riskiest ticket: `fighters` and `hits` make 406 accesses between them.

- [ ] Both fighters are `Fighter` values: place, move, posture, boxes, reach, steps, pose cells.
- [ ] The swap keeps its partial copies, with a test for a small pose swapped with a large one.
- [ ] `hits` takes fighters and boxes instead of offsets.
- [ ] The optional fixes and the diagnostic overlay read the types, and their tests pass.

### 7. Typed state: the CPU opponent (sf1-decomp #53)

*Blocked by: sf1-decomp #52.*

- [ ] The tables that the CPU decides by are in types, and so is each kind of record in them.

### 8. Typed state: the service mode, the bonus stages and the ending (sf1-decomp #54)

*Blocked by: sf1-decomp #52.*

- [ ] Each screen of the service mode and each bonus stage keeps its state in a type.
- [ ] The RAM test is a case of the machine's state.

### 9. Typed state: take the byte block out (sf1-decomp #55)

*Blocked by: sf1-decomp #53 and sf1-decomp #54.*

- [ ] `Program::work`, `MachineState::objectram` and `Bus`'s RAM access are gone. Snapshots hold the types.
- [ ] A test scans the game code and fails on any RAM address outside the load and projection code.
- [ ] The README, the projection page, the lift plan and the spec describe the state as it now is, the music program's exception included.
