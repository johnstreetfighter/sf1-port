---
status: accepted; the first part of CT5, the CPU's ten as full player fighters (CT5a, #499)
---

# A fighter's own calls and effects do what the bank's routines did

The translation builds the CPU's ten as player fighters in its extended data bank (ADR-0014). Their streams call *routine records* there: byte records the bank's own code reads, since the 1987 routines hard-code Ryu's projectile and Geki's choices. The lifted engine has no bank. CT5 (#473) was split so that the typed capabilities come first (this ticket), then a builder and Retsu (CT5b, #500), then the other nine (CT5c to CT5e, #501 to #503), and the art the new poses need on the lifted game's screen (CT5f, #504).

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## The bank's records, and what each became

| The bank's record | Typed |
|---|---|
| `ROUTINE_PROJECTILE` (sound, template) | `OwnCall::Spawn { effect, sound }`, a stream entry |
| `ROUTINE_PROJECTILE_BY_STRENGTH` (sound, three templates) | `OwnCall::SpawnByStrength { effects, sound }` |
| `ROUTINE_TELEPORT` (gap) | `OwnCall::Teleport { gap }` |
| `ROUTINE_EFFECT_HIT` (flags, hit entry, chip entry, impact) | `OnTarget::Lands { hit, chip, becomes, ends_hold }` on a template |
| `ROUTINE_EFFECT_ROM_HIT` (ROM handler, score entry) | `OnTarget::Scores { routine, score }` |
| `ROUTINE_EFFECT_VS_ATTACK` (impact) | `OnAttack::BreaksUp(name)` |
| `ROUTINE_EFFECT_VS_PROJECTILE` (impact) | `OnProjectile::BreaksUp(name)` |
| `ROUTINE_JUMP_APEX` (landing height, tables) | nothing new: a given fighter's jump top already reads his own jump attacks (ADR-0048). The landing height serves only the anytime jump attacks, a fix |

## The data

- A stream entry may be `Entry::Own(OwnCall)`: a call of the fighter's own, which no ROM routine makes. It is followed as a call is.
- An effect may be one of the fighter's own, `EffectName::Own(n)`. A file writes every effect name as a string (`"Hadoken"`, `"Own(0)"`), so a map of templates by name stays a JSON object.
- A template's three handlers are typed: `OnTarget`, `OnAttack` and `OnProjectile`, each either the game's routine (`Rom`) or the fighter's own rule. A template the ROM loads has only `Rom` ones.
- Damage an own rule lands, and the points it scores, are entries of the fighter's damage, by place, as a frame names its damage.
- `FighterData.v5`, `EffectTemplate.v2`, `EffectName.v2` and `Entry.v2` in the digest; the effect state keeps what its template's own rules are, `Effect.v3`.
- The read model's player reading gains the player's `score`.

## How the fight takes them

- A spawn starts the effect as the Hadoken's routine does, at the attack box, with the sound first; by strength, the attack's strength picks light, medium or heavy.
- The teleport moves the fighter, as he is, to the gap in front of the other fighter on his own side, and the stream goes on to its next entry, as the bank's did: the frame's step, the push apart and the screen's edges then apply as to any step.
- An own projectile that lands does as the Hadoken's hit does, but becomes its own effect, lands its own entries (the chip one on a guard), cuts its thrower's hold short only if it says so, and never slows the fight. Guarded under `balanced_roster` it takes 1, as every guarded special does with that fix.
- `Scores` runs the game's routine, and when that put the target into a hit's move, its thrower scores the entry's points: the 1987 CPU's projectiles never score.
- `BreaksUp` against an attack box follows the Hadoken's rule (nothing in versus; otherwise the stage table decides), into its own effect, with the thrower's hold left alone. Against a projectile, both end and this one becomes its own.

## The checks

- A file is refused if an own call names an effect he does not have, if an own rule becomes one he does not have, or if it lands or scores a damage entry he does not have.

## Proof

- The test fighter's own blast flies at its own size, lands his own damage, and breaks up into his own frames; guarded, it takes his chip. Two blasts that meet break up, and neither fighter is hit.
- His button's strength picks one of three projectiles of his own, light to heavy, each its own size.
- He comes out of his teleport the gap in front of Ken.
- A shuriken's ROM hit scores nothing; with `Scores` it scores for him.
- With guarded blasts made to take the full hit, and an own blast's meeting ignored, the guarded and the meeting tests fail. That check was run by hand, and no test keeps it.
- Bad files are refused: a spawn of a missing effect, a break-up into a missing one, and a hit past his damage. The blaster's file reads back.

## Not done

- A blast against an attack box breaks up only on the later stages of a one-player game, as the Hadoken does. The rule is the Hadoken's own, shared, but no test seats an own projectile there.
- How each special of the ten is guarded and scores: the bank's special slots (lands by its own hit, low in the air, a score entry) are left to CT5c, where Geki's Teleport Strike first needs them. Retsu's (CT5b) is the Hadoken's.
- The ten need no command the 1987 handler lacks: every special of theirs is a three-direction motion (CT4). The charges are M. Bison's, in a later phase.
