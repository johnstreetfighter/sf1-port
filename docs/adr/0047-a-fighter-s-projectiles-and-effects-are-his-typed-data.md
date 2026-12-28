---
status: accepted; the third of phase 3's first list, in docs/design/2026-12-25-decomp-foundation-design.md (CT3, #471)
---

# A fighter's projectiles and effects are his typed data

ADR-0041 made a fighter's moves, streams and damage typed and left his projectiles to the ROM. ADR-0045 typed what a projectile's behaviour picks, because the damage lookup needed it, and noted that the templates, the animations and the boxes still read the ROM. A fighter from outside the ROM could not throw anything of his own.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## The data

- `FighterData` gains `templates`, his effects by name, and `animations`, the entries they go through. `FighterData.v3` adds both to the digest.
- An effect is named, not addressed: `EffectName` is Hadoken, TigerShot, SilentEffect, Smoke, SteepShuriken, MiddleShuriken, FlatShuriken, Explosion and SpentShuriken. Each names the 1987 template the fighters' behaviours spawn (`EffectName::OF_1987`). The names are plain, so they are a JSON map's keys in a file. A fighter's own effects (ADR-0049) add `Own(n)`, and a file writes every name as a string.
- An `EffectTemplate` holds what the ROM's 32 bytes do: the sprite, its first frames, steps and box, what it collides with, its sound, its animation's place, and the routine for each thing it collides with.
- An animation's entries are a frame (`EffectFrame`), a call to a named `AnimationRoutine` with its parameter, a go-to a place, and the end. A place is an animation and an entry, as a move's place is a stream and an entry.
- The ROM loader loads every template a fighter's behaviours spawn, and every one those become when they hit: a Hadoken and a Tiger Shot become the explosion, a shuriken the spent one (`hits::effect_becomes`). Their bytes join the book's sources, so a fight with them cleared shows the fight reads the typed data.
- Where two animations run through the same bytes, each has its own copy, and the layout keeps the first place for an address.

## What stays the ROM's

- The game's own effects: hit sparks, the map's plane, the game over's pictures, the breaking blocks, the ranking's cursor and letters. They are no fighter's.
- The ranking's two calls (`MoveCursor`, `ChooseLetter`) read and return addresses in the ROM, so a fighter's animation that calls one does not load, and a file with one is refused.
- An effect's state keeps where it is as `EffectAt`: the ROM's address for an effect of a fighter the ROM loaded, so the projection, the recordings and the copied proof are untouched, or a place in a given fighter's animations. `Effect.v2` hashes it.

## How the fight takes it

- Spawning an effect, the template is the typed one of that name of the fighter whose effect it is. A given fighter without one of that name takes the ROM's bytes; for a fighter the ROM loaded without it, any loaded fighter's with that template is taken, and otherwise the ROM's bytes. A transform keeps the fighter whose effect it was, so a given fighter's Hadoken becomes his own explosion where his file has one.
- Each entry is read from the typed data whose effect it is, and from the ROM's bytes only where none is. A call whose bytes name no routine keeps its bytes in the layout, so the fight notes it as it always has.
- Where a ROM template names no routine for something it does not collide with, its bytes there are kept in the state, as the original has them.
- The original's quirks stay for the ROM: a go-to's target and a loop's start are taken as frames whatever they are, and a call right after a loop's start comes round again. A given fighter's animation cannot have either: a file whose go-to, or whose loop's start, is not a frame is refused.
- The read model gains each projectile in the air: whose it is, where its centre is and its box (`ReadModel::projectiles`).

## The checks

- The check at load (`known::check`) walks a fighter's effects as the fight takes them, through the typed loader. A template's routine no name maps is refused by its template's address; an animation's call by its entry's. A fighter's template the typed loader cannot load is refused by its template, as that fighter would not load.
- A file is checked as it is read: each template's animation is there, a template that collides with something has a routine for it, each animation ends or jumps, a go-to and a loop's start are frames, and no call is the ranking's.

## Proof

- Every 1987 fighter who throws loads his effects by name: Ryu and Ken the Hadoken and the explosion, Sagat the Tiger Shot and the explosion, Geki the smoke, his three shurikens and the spent one. No other fighter's streams start one.
- Ryu and Ken throw Hadokens for 1,200 frames with the effects' ROM bytes cleared, and the fight hashes as it does with them; each player's projectile is read moving. With the runner made to read the ROM's bytes, this and ADR-0041's fights with the ROM's data cleared fail.
- The test fighter's own fireball, with its own box and step, travels to Ken, hits him and becomes its explosion.
- A ROM whose Hadoken names no routine for its target is refused at load, by the template.
- Bad files are refused: a go-to that is not to a frame, a loop that does not start at one, a template that hits and does nothing, and a lost animation.

## Not done

- The cleared-bytes fight here is Ryu's and Ken's. Sagat's and Geki's effects are cleared in ADR-0041's one-player game from the recording, which does not show that either throws.
- The mutation proof, the runner made to read the ROM's bytes, was run by hand; no test keeps it.
- That the test fighter's fireball is what hits Ken is read from his health falling while it flies; its explosion is not read, as the read model shows only effects that hit.

- No 1987 fighter's animation uses the silent effect's template; it stays the ROM's.
- A given fighter's effects take the 1987 names. A new kind of projectile with no 1987 template has no name to be spawned by; that is the content tickets'.
