---
status: accepted; seam 4 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM7, #461; SM8, #462; SM9, #463; SM10, #464); amended by ADR-0045 (CT1, #469): a given fighter's hit and guard take his behaviours' picks, and the read model names him and his frames from his data; the jump fixes take a fighter given as the bank builds him since ADR-0064 (CT10c, #518)
---

# Fighters are typed data, and the ROM is one loader of them

The lifted engine read a fighter's moves straight out of the ROM: a header by its address in a move table, each entry of a stream by its address, a damage entry and a reaction's record by theirs. Story 24 of #442 asks for fighters as typed data instead, so that a fighter can come from somewhere other than the ROM (SM9), play on any side (SM10), and be more than two (SM12). SM7 starts with Ryu and Ken; SM8 adds the CPU's ten; SM9 plays a fighter from outside the ROM; SM10 seats any of them on either side. The maintainer ruled the two questions the ticket left open: what names a frame once ROM addresses do not, and how fighter data is stored and loaded ("Your rec", 2026-12-27).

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

Where a fighter has typed data, the fight reads its headers, stream entries, frames, jumps' attacks, damage and reactions from it, and nothing of those from the ROM. The fighter's state still keeps the original's bytes, as the projection, the checkpoints and the MAME comparisons need them: where the state names a stream entry or a damage entry it has the ROM's address of it. The loader's layout turns that address into the typed entry, as `routines.rs` turns a routine's address into its name, and keeps the bytes a frame or a call has in a routine's place where they name none (`Handler::NeverCalled`): a call of such bytes ends the typed stream, and the fight notes them where it comes to it, as on a tampered ROM. SM9 types the keys (below); snapshots and a hash of all the typed state are SM13's. The fixes that key on a frame's address (the balanced roster's patches, the guard boxes) keep doing so until the rules layer names its points (SM11).

A fighter with typed data whose state names an address the layout lacks is a gap in the loader. The address is noted as an untranslated branch, which stops every run of the engine there, and the ROM is read. A program region one of whose twelve does not load at all has his move table noted the same way when the program powers on. Where a read cannot note (the jump fixes look ahead along a stream for its landing, and ask where a jump's stream begins), a miss reads the ROM unnoted; the fighter's own frames reach the same places and note them there.

The effects a fighter makes still read the ROM: the Hadoken's template, its animation and its boxes are an effect's records, read as every effect's are. Typing a fighter's projectiles is left to a later ticket; ADR-0047 does it. What the player handler reads for every player alike (the commands' directions, the strengths of the normals; ADR-0048 makes them each fighter's) and a routine's own tables (the crouching punch's holds, the scores' table, the countries' chip tables) stay in the code, as they belong to no fighter.

## The CPU's ten (SM8)

A CPU fighter is typed as Ryu and Ken are, from his move table and what it reaches, with three things of his own:

- **Thirteen moves**, the CPU's table's, and no attacks at a jump's top: no stream of his calls one.
- **The CPU's tables give him more.** The records of his reactions and knock-outs are in a table of the CPU's for each opponent of each route; every opponent that is him has the same two, which the loader checks, and a fighter given two different ones does not load. The streams the CPU's deeds go on with (its answers and its attacks, for every country a game can start in) are loaded as his.
- **Joe's crouch** is in his table, but nothing starts it (ADR-0040's check at load leaves it out for the same reason): its stream would be the bytes of another read out of line. The typed header has no stream, and a fight that started it would note it.

The CPU's own tables (its ranges, its choices of moves, its deeds' moves and actions, and how far a player's attacks reach) stay where they are: they are how the CPU fights, not what its fighter is. A deed in the state keeps the address of the stream it goes on with, which the layout turns into the typed entry. The rules layer (SM11) and SM10, where any side plays any fighter, take them up.

## A fighter from outside the ROM (SM9)

A fighter can be given to the book as typed data (`Book::give`), with no ROM bytes of his own. The maintainer ruled the three questions it left open (2026-12-27):

- **Typed keys now.** Where the state names a stream entry, it holds an `At`: the ROM's address, for a fighter the ROM loaded, so the projection, the checkpoints and the MAME comparisons are unchanged; or a place in his streams, for a fighter given from outside it. A place has no address, and the projection writes 0 for it. A player's moves are a `MoveTable` the same way: a ROM table's address, or a given fighter's place in the book. The fixes that key on a 1987 address match none of his.
- **A frame names its damage.** A typed frame or header that can hit names its damage, an entry of the fighter's own damage, beside its attack's behaviour. A given fighter's hit does what it names, whatever entry the routine would pick. The ROM's frames have the entry their routine picks first (the outer box's, at the lightest strength), and a 1987 fighter's hit still takes its entry from the routine, by the box and the strength, as the original does. The fighter's state keeps the damage of the frame shown, which the original has no field for.
- **P1 in versus.** `PowerOnMachine::start_fight_with` starts a fight directly (ADR-0039) with a given fighter on P1's side. It takes the fighter, gives him to a copy of the ROM's book, and P1 runs his moves from the moment the game begins. P2 stays Ken. SM10 widens this to any side and any fighter.

A given fighter reacts to a hit with his own reactions and knock-outs, by the numbers his attacker's damage gives. His attack's behaviour is a routine's (its spark, its height, how it is guarded), and a routine that would send his stream to a ROM address, as the recoiling kicks do, comes to a place he lacks and is noted. The rest of the fight is the ROM's. The read model names none of the twelve for him and leaves his frame unnamed, as his frames are not the ROM's to walk. Where the jump fixes look ahead along his stream (they acted only for Ryu's and Ken's tables; since ADR-0064 they also take a fighter given as the bank builds him, along his own streams), a miss reads the ROM unnoted, as for any fighter. A gap of his is noted as address 0, as his places have no address, so the note says that he has one, not where. A snapshot does not keep the book, so one restored into a machine without his fighter would read the ROM unnoted; snapshots of typed state are SM13's. The canonical tags of the fighter, the player and the spins move to v2, as their encoding changed.

## Any side plays any fighter (SM10)

A fight started directly seats the people's sides as the caller says (`direct::Seat`, `PowerOnMachine::start_fight_with`): either side takes any of the twelve, the same one on both sides included, or a fighter given from outside the ROM. A side the caller leaves out keeps its 1987 fighter. The maintainer ruled the three questions it left open (2026-12-27):

- **The CPU's ten have their 13 moves.** On a person's side, one of the CPU's fighters walks, crouches, guards, jumps and reacts as his table has. A stick or a button that would start a move he does not have starts nothing: a button's press is spent, and he goes on as he was. Joe's crouch, which nothing in 1987 starts, is one he does not have. Where his streams call the CPU's follow-up, which the CPU's own tables choose, he goes on to the move's end. His attacks for a person, the old port's move sets, are phase 3's (story 33).
- **The people's sides.** P1 and P2 in versus, and P1 in one player against the route's CPU. The CPU plays only the fighters its 1987 tables have deeds for; the CPU playing Ryu or Ken waits for the fair CPU (phase 4).
- **The look is left.** A fighter's palette comes with his frames, so a mirror match shows one palette on both sides; mirror palettes are phase 3's (story 36). What is drawn by side stays by side, and names the side: the names over the health bars (PLAYER 1, PLAYER 2 and ENEMY), the P1 and P2 labels and scores, and the round's result texts.

What the fight took by side now follows the fighter: a side reacts to a hit with its own fighter's reactions and knock-outs, and the anytime jump attack fix takes Ken's jump attacks for Ken's table, not for P2. Where a fighter has no typed data, as in the differential harness, the ROM's records are still read by side, as the original keys them.

The Tatsumaki's turns are kept, as the original keeps them, by the routine: one count for Ryu's spin and one for Ken's. The differential harness runs either routine for either side, so keying them by side would change what the original does in its states. In a mirror match of Ryu or of Ken, two Tatsumakis at once share the one count; the rules layer (SM11) can give each side its own.

## Shown

- `tests/fighter_data.rs`:
  - The twelve load, each with every move of his table.
  - No number in their data is as large as an address of the ROM's tables or code (from 0x10000: a guard on the data's shape, not a proof, as the types hold no address).
  - A versus fight is played with every ROM byte their data came from (20,968 bytes) cleared at its first frame. Both fighters land hits, throw Hadokens and attack at their jumps' tops, and the fight plays as it does with those bytes, frame by frame, with nothing noted. With the same bytes cleared and no typed data, it does not.
  - Every move of Ryu's and Ken's ROM tables agrees with the fighter export (DF8) of the 1987 style: its frames, boxes, ticks and how its path ends. No difference had to be listed.
  - A recorded one-player game (`sf-full-1p-01`), in which Ryu beats all ten of the CPU's, plays from power-on through Sagat's fall (39,775 frames) the same, frame by frame, with nothing noted, with every ROM byte the twelve's data came from (93,222 bytes) cleared. With the same bytes cleared and no typed data, it does not.
  - The CPU's ten agree with the fighter export where it shows their 1987 data. The export's 1987 style for them is the old port's table of each as a player's fighter, from its data bank (ADR-0014), whose first 13 slots are the CPU's. The test lists the differences, all of them the bank's: slots 4 to 8 hold the bank's own moves for a player, and for Sagat 4 to 11; the bank copies a stream up to the CPU's follow-up and ends it there, so slots 9 to 11 show the same frames and end differently; the export's walk goes on past Geki's teleport in slot 12, where the typed stream ends at the call that picks where he comes out. The slots from 13 on are the bank's alone.
- `tests/a_fighter_from_outside_the_rom.rs`: a test fighter written there as typed data plays P1's side of a versus fight started directly. Through the read model he walks, lands a punch that takes the damage his frame names from Ken, reels from Ken's punches and is knocked out, which ends the round, with nothing noted on any frame. With his damage left out, the fight notes it.
- `tests/any_side_any_fighter.rs`: each of the twelve is seated on P1's side against Ken and on P2's against Ryu. The read model names him; he walks, is hit, and is knocked out, which ends the round. Ryu against Ryu, each lands a hit on the other, and Sagat against Sagat, each walks. Every button of each of the CPU's ten, pressed standing, crouched and in a jump, starts no attack. In one player, P1 seated with Sagat is beaten by the route's first opponent. SM9's test fighter, seated on P2's side, is knocked out by Ryu. Nothing is noted on any frame.
- The copied proof passes. Its differential harness runs each routine from a state no load made, so it reads the ROM, as the original does, with no typed fighters: the fights above show the typed path.

## Considered Options

- **The state holds only typed places.** Every fighter's stream would be a place, and the projection would ask the layout for the address. Every save state, checkpoint and hash would change at once, and the projection has no ROM to ask. SM7 kept the state's bytes; SM9 keeps them for the ROM's fighters and gives a place only to a fighter from outside it.
- **A made-up address for a given fighter.** His streams would be put at addresses past the ROM, and the state would keep those. It is the address space #442 rules out (ADR-0037).
- **A frame named by a walk along its move.** A walk from the header through its jumps, as the read model counts. Streams are shared and run into each other, so one frame would have many names. A frame's place in its own stream gives it one.
- **A file format now.** Nothing but the ROM gives a fighter yet, so a format would be designed for no content.
- **Only the CPU's fighters left to the ROM by a silent fallback.** A miss for a fighter with typed data would then read the ROM unseen, and "the fight reads only that" could not be shown. It is noted instead.
