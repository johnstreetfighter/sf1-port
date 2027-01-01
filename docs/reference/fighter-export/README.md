# The fighter export

DF8 (#450, spec #442). Each of the twelve fighters as the translation builds
him, in every era style he can be picked in (the what-if styles too), one
file each: `ryu.json`, `ken.json`, … `sagat.json`. Phase 3 compares the
rebuilt typed data with these files.

**Made by a test, never by the game.** `crates/sf-host/tests/fighter_export.rs`
builds them with `sf_engine::fighter_export`, from the ROM set and the data
bank the shipped game builds (the art pack and the recipes and reviews the
game embeds). It fails when a file no longer matches what the translation
builds. To write them afresh, read the change and then run:

```
UPDATE_FIGHTER_EXPORT=1 cargo test --release -p sf-host --test fighter_export
```

The test also exports two styles twice from fresh machines and checks the
runs agree, and checks no file holds an address: no `0x` or `$` hex, no field
named for an address, and no number as large as one. Without the ROM set or
the art pack it prints `skipping:` and passes. It takes about 45 seconds
optimized.

## How it is made

Two sources, compared (the maintainer's ruling on DF8):

- **Played.** The style's fight is started as the combo searcher starts one:
  a Training fight under Definitive Overhaul, both meters filled once, Ryu as a standing dummy
  (in the attacker's style where Ryu has it, otherwise in SF6). From two places, *close* (walked in
  until touching) and *far* (stepped back about 70 pixels for a jump), every
  press the combo searcher knows is entered: the normals with each
  direction, every motion and charge at each strength (and at one frame a
  step), the jumps with each button, and each motion in a forward jump.
  Each frame the attacker is in a move (any move from 0x0c on: not stance,
  walking, crouching, guarding or the jump itself), the frame his fighter
  object holds is read: its boxes, its flags, his projectiles' boxes, and
  whether his cancel window is open. What the hit did to the dummy is read
  too. Every close ground press is entered again with the dummy guarding,
  standing and then crouching when standing did not stop it. From the first
  frame a move's cancel window is open, a press for each other move found is
  tried, and the moves that start before the window closes are what it
  cancels into.
- **Table.** The move table the style's fight reads, walked as data: the
  fighter's 1987 player table in the data bank (Ryu and Ken: their ROM
  table), with each slot replaced by the style family's own header where the
  bank holds one. Frames are followed along the stream's primary path.

## How to read a file

- `styles`: one entry per style (`revision` and `loadout`, as
  `sf_engine::era` names them). `played` lists the moves played in it, by
  name; `table` lists what the table walk found per slot; `disagreements`
  says where the two differ.
- `moves`: every distinct played move, written once.
  - `name`: the move registry's name (`SHORYUKEN`) where it has one,
    otherwise the plainest press that brought it out (`cr.MK`, `fj.HP`,
    `[4]6+HP` for a charge).
  - `slot`: the move's number on the table. `strength` is 1 light, 2 medium
    or 3 heavy.
  - `inputs`: the plainest press that brought it out from each place.
  - When two different moves would share a name, the later ones are
    numbered: `LP s1 (2)` is the light punch as it played another time,
    usually far where `LP s1` was close, or whiffing where it hit. A
    style's numbered play may be an earlier style's: a play the same as one
    already named keeps that name.
- `frames`: every distinct run of frames, written once, named after the
  first move that showed it (`(table)` for runs only the table walk found).
  Each run has its `timings`:
  - `startup`: the frame its attack or first projectile is first live,
    counted from 1.
  - `active`: the frames its attack box is live.
  - `recovery`: the frames from the last live one to its end.
  - `total`: its length.
- A frame lists:
  - `ticks`: game frames at 60 a second.
  - `push`: the pushbox's top, bottom, back and front.
  - `tight` and `loose`: the hurtboxes, each `[dx, dy, hw, hh]`, with the
    centre `dx` in front of the fighter and `dy` up from his grid centre,
    and half its width and height, in pixels.
  - `attack`: the attack box, only while it is live.
  - `invulnerable`.
  - `projectiles`: each projectile's hit box `[x, y, w, h]` from the
    attacker's centre, facing right.
  - `cancel`: the cancel window is open.
- `on_hit` and `on_block`: what the move did to the dummy, from where it
  first hit or was guarded.
  - `damage` and `chip`: health taken, in the style's units.
  - `hitstun` and `blockstun`: frames, as the era combo rules set them.
    `hitstun` 0 is a hit that leaves the 1987 reaction as it was: a
    knockdown, a projectile, or a style with no hitstun rule.
  - `hits`: the hits counted.
  - `dizzy`: stun towards a dizzy; only `SF KESSEN` deals it.
  - `hitstop`: the frames the attacker was held in the contact freeze. They
    are left out of his frames, so a move's `total` is its length without
    hitstop.
- `cancels_into`: the moves a press in its first open window brings out.

### Reading the disagreements

- `only played`: a move the game played that the table walk has no slot for.
  These are moves started by code or from tables the walk does not read: the
  jump attacks Ryu and Ken take from their apex tables, close normals chosen
  by distance, era specials and supers started in code, and the throws.
- `only in table`: a slot the game never played from the presses tried.
  Examples are stance and turn slots, moves only the CPU starts, and moves
  that need a state the run did not reach.
- `frames differ`: the played move's boxes or ticks are not the table's. The
  detail gives the first frame whose boxes differ and the ticks of both
  sides. A table move a played one shows is marked `same_as_played` instead:
  it names the style's first play of that move's name and strength,
  whichever of its plays showed the frames.
  Two differences are allowed, not reported:
  - The game shows a stream's last frame one tick longer than its time,
    because the frame on which it reads the end still shows the last frame.
    The comparison accepts exactly one tick more there.
  - A path that ends in a loop, a routine or a CPU follow-up shows only its
    start, so the played move need only begin with it.

  A move that was only played hitting is compared as it played. A hit spends
  the attack, so its frames split at the contact, and the detail says so.
  Those are not faults.

## What it cannot show

Behaviour that lives in code rather than data shows here only as far as
these presses, from these two places, against a standing or guarding Ryu,
bring it out. Side-by-side play has to cover the rest:

- **Choices made in code.** Which variant a press gives at other distances,
  in other states, or against other fighters. Examples are close and far
  normals at in-between ranges, crossups, moves against a crouching or
  airborne defender, and moves that need meter, awakening or a dizzy.
- **What a hit does beyond these numbers.** Knockdowns, launches, juggles,
  wall bounces, counter-hits, damage scaling in a combo, meter gain, and the
  1987 reactions. The table walk leaves damage out, because hit functions are
  routines, not data.
- **Projectiles over time.** Their speed, lifetime and travel appear only as
  the box each frame. A projectile out after the attacker recovers is not
  followed.
- **Cancels past the first window.** Chains, super cancels, and cancels into
  moves the presses did not bring out.
- **Input rules.** Leniency, buffers, charge times, negative edge and
  simultaneous presses. The presses here are entered exactly.
- **Run-time changes to frames.** A box or flag that code changes while a
  move plays shows only as a `frames differ` against the table. The export
  records it but does not explain it.
- **Branches.** The table walk takes a stream's primary path. Frames behind
  a routine's other targets, a loop's exits or a CPU follow-up are chosen in
  code.
- **What is not here.** The other presets: every fight here is under
  Definitive Overhaul, so Classic Competitive and Pure Footsies are not
  played, and Faithful 1987 now plays on the lifted engine (DF6). Also
  missing are the CPU's own moves and behaviour, M. Bison and the other
  challengers, and the throws' full sequences after the grab.
