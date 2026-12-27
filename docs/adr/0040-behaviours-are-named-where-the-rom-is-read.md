---
status: accepted; seam 3 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM4, #458; SM5, #459; SM6, #460)
---

# Behaviours are named where the ROM is read, and the engine dispatches on the name

The ROM's records name the original's routines by their code address: a frame names the hit function its attack runs, and an effect's template names what it does where it touches a fighter, an attack or another projectile. The lifted engine read those addresses into its state and matched on them in closed tables. An address a table did not have fell through to a note of it, and the fight went on without the routine (#270, #433). Content of our own cannot be given a behaviour that way, and nothing but a run tells a table is incomplete. So the third seam names the behaviours (SM4, #458; story 25 of #442). This ADR sets the pattern that the stream and animation routines (SM5) and the service mode's outputs (SM6) follow.

## The pattern

- **A family is an enum of names.** Each family of routines is an enum with one variant per routine of the original: `AttackRoutine` (a frame's hit function, 101 of them), `EffectRoutine` (an effect against a fighter or its attack, 12) and `MeetingRoutine` (a projectile against another, 1); and, from SM5, `StreamRoutine` (what an entry of a move's stream calls, 21) and `AnimationRoutine` (what an entry of an effect's animation calls, 6); and, from SM6, `OutputRoutine` (what an entry of the service mode's output test switches its output on with, 6).
- **One mapping has the addresses.** The address of each name is in `routines.rs` and nowhere else in the engine, each name with one address and each address with one name, as its unit test checks. The ROM's provenance comments (`ROM: maincpu ...`) and the 68k differential tests, which run the original's own code, still give addresses: they describe the original, and the engine does not read them.
- **An address becomes a name where the record's bytes are read.** A fighter's state holds `Handler<AttackRoutine>` and an effect's holds `Handler<EffectRoutine>` and `Handler<MeetingRoutine>`. `Handler::of(address)` makes the name as the frame or template is taken. Writing the state back to the original's bytes, for the projection, gives the address back. A stream's call is read as it runs and nothing keeps it, so its name is made there.
- **The engine dispatches on the name.** What each routine does is a `match` on the name with no fallback arm, so a variant with no behaviour does not compile. The balanced roster's damage table is keyed by name too.
- **Unused bytes are kept as they are.** A record that never calls its routine holds whatever bytes the ROM has there: a frame that cannot hit, mostly 0 but also 8, 0xfd00 or the next record's bytes; or an effect that collides with nothing. Those are `Handler::NeverCalled(bytes)`, so the state's bytes stay the original's, as the MAME comparisons need. The checksum encodes a handler by its address, as it encoded the field before, so the gameplay hash is unchanged.
- **A call no name maps is a ROM the engine does not know.** The engine calls a record's routine through `Bus::routine`, which gives the name or, for bytes no name maps, notes them as an untranslated branch and does nothing. That note is the engine's existing error for code it does not have: every run of the engine stops on it and names the address, and the copied tests that patch a frame to an unknown routine rely on it. The 1987 ROM has no such call, as the copied proof shows over every recording.

The name is made where the bytes are read, not where the routine is called, because a record's bytes can be read without ever being called. The balanced roster's frame patches can also make a frame able to hit after it is taken (Gen's and Sagat's dormant jabs). So whether a record calls its routine is known only at the call. The note is the only path left for an address no name maps. The dispatch itself has no arm for one.

## The names

Ryu's and Ken's attack routines are named by their moves: for example `RyuLightPunch`, `KenShoryuken`, `RyuHeavyKickLater` (the heavy kick's second hitting frame) and `RyuJumpKickAcross` (the forward and back jumps' kick). The CPU's fighters' moves have no names yet, so their routines are named by fighter and number in the ROM's order, `Geki1` to `Sagat6`. The maintainer ruled them named by fighter and move slot. The ROM showed that all of a fighter's attacks are in the stream of one move (slot 8, 4 or 0xc), so the slot tells them apart no more than the fighter does. The balanced roster's damage table keeps the research's names of 39 of them ("Retsu's jab"), beside the variant. Phase 3 can rename them all by move.

## The CPU's follow-ups and the outputs (SM6)

SM6 was to name the CPU's follow-ups. After SM5 the engine matches nothing of the CPU's by address: its follow-up at the end of a move is the stream call `StreamRoutine::CpuFollowUp`, its decision each frame runs by the game's mode, and its tables hold data and streams, which the check at load walks. The one table of the ROM's still read by address was the service mode's output test, whose entries name the routine that switches each output on. The maintainer rescoped SM6 to it. With it, no record of the ROM's that the engine reads names a routine but by a name.

## Checked when the ROM loads (SM5)

The ruling for this seam was that a ROM with an address no name maps is refused when it loads, before any fight: walk every frame of every move table and every effect template. Walking the move tables' streams from their headers reaches only 35 of the 101 attack routines, and none of the CPU's: those frames are reached only through the stream routines that load a stream partway through a move. So the check came with SM5, whose names say where every stream goes.

`known::check(rom)` walks what a fight and the screens around it can run:

- every move of Ryu's and Ken's tables and of each CPU fighter's, as the routes name them;
- the streams the calls go on with (the jumps' attacks, Geki's places, the CPU's deeds, every row of every opponent for every country a game can start in, an attack's recoil when guarded);
- the reactions and knock-outs of every damage entry a reached hit can take, for every fighter's records;
- every effect those make, and the screens' and the projectiles' effects, with their animations and the broken blocks';
- each output of the service mode's output test (from SM6).

Each stream routine, attack routine and effect routine says where it goes, beside the code that runs it (`calls::reach`, `attacks::reach`, `projectiles::reach`). An attack's entries by strength are counted in the attack table: the crouching kick has two, its third strength being the sweep, where a flag had said only that they go by strength. A frame names its attack routine only where it can hit, by the ROM's flags or the balanced roster's patches; an effect names its routines only for what it collides with. The check gives each record that calls bytes no name maps, or what it reached. The host's loader (`sf_host::lifted`) refuses a ROM set it does not know, before any fight, with a message that names those records.

- **One header is left out.** Joe's crouch (move 5) has a stream that begins six bytes before his move 4's, so its frames are that stream's bytes read out of line, one with the flag of a frame that can hit and no routine. Walking it would refuse the 1987 ROM. Only a player's stick starts a crouch, and the CPU starts a move only from its tables of moves and of moves when hit, none of Joe's choosing it. The check leaves that one header out (`UNUSED_HEADER`) only while that holds: a ROM whose table gives Joe the crouch has it walked, and is refused, as a test shows.
- **Four names are not reached.** `Birdie7`, whose three frames no stream reaches; `EndsUnnamed`, which no template names; and `SilentEffect` and the `Ends` of its template, which no stream calls. The ROM-backed test pins those four.
- **The engine's constructors do not check.** The copied tamper tests run a ROM patched to an unknown routine and expect the run to stop at the call, so the refusal is the game's loader's. A run of such a ROM still notes the call, as above.
