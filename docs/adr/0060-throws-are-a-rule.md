---
status: accepted (CT9b, #513)
---

# Throws are a rule

CT9b brings the translation's generic throw and its tech (`throws`) into the lifted engine's rules layer (ADR-0042). It plays the throw moves CT9a put in each fighter's data (ADR-0059). With the rule on, forward or back with a heavy punch or kick, close to an opponent who can be thrown, throws him. He can tech it in its first frames, and otherwise he is slammed down and gets up. Definitive Overhaul turns it on, as the translation's preset does.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rule is a module of the layer, `rules::throws`.** Its state is `ThrowState`: per place, the tech window's frames left, the throw invulnerability's frames left, and whether the throw on him crosses over ("ThrowState.v1"). It is held in `RulesState.throws` ("RulesState.v7"). The places are true combos'. With the fix off, the state is dropped and every point does nothing.
- **The numbers are the translation's:**
  - the range is 48 pixels, middle to middle;
  - the grab sets the two 32 apart;
  - the tech window is 7 frames, counted from 8 so that the first frame counts, and the tech pushes them 28 apart;
  - the slam deals 6, and the throw invulnerability after getting up lasts 13 frames.
  Ryu, Ken, Geki, Joe, Lee and Eagle carry the one thrown over to their other side, and so does every throw made with back held. Then the one thrown travels 4 pixels a step and passes through the thrower's body.
- **The points,** in `rules/mod.rs` and named for what happens in the fight (ADR-0042):
  - **The walk, before its buttons pick an attack** (`rules_walk_attack`). The translation reads the heavy latch before its dispatch takes it, and so does the rule. A press whose special is ready, punch's or kick's, throws nothing. Out of range, or against one who cannot be thrown, the walk goes on to the 1987 heavy attack.
  - **Before the check whether a player's fighter can act** (`rules_input_before_acting`). Here the tech is taken, ahead of a cancel, because the one thrown is in a move.
  - **The fight's inputs begin** (`rules_inputs_begin`). The two windows count down.
  - **A fighter's own call** (`rules_own_call`): the throw's three. The arc turns both for a crossing throw without moving either. The slam scores the thrower's points, deals the damage, and knocks out a fighter it leaves with no health. The getting up leaves a knocked-out fighter down.
  - **A frame loads** (`rules_frame_loads`). The arc's step becomes the crossing speed.
  - **Whether a frame is drawn the other way** (`rules_frame_mirrored`). A frame of the throw the art draws turned away is mirrored, as the translation's bank marks it.
  - **Whether two pass through each other's bodies** (`rules_bodies_pass`). The push apart is skipped while one is carried over.
  - **A move ends** (`rules_move_ends`). The getting up gives the throw invulnerability.
- **A throw's move begins from its header** (`start_header_at`), the path `start_move_at` now takes too, because the move's table does not hold a throw's moves.
- **There is no corner push-out.** The translation pushes a thrower out of the corner only under its later styles, never with `throws` alone, so the 1987 style has none.
- **The fix is `OptionalFixes::throws`** ("OptionalFixes.v7"), set like the others: `with_throws`, `set_throws` and the file key `throws`. A Custom file that does not name it keeps it off, as the translation's does. The presets set it as the translation's do: on in Definitive Overhaul and Custom, and off in the others.
- **The host passes `throws` through.** In a fight it seats with the art (`load_fight_seated`), Ryu and Ken throw as the art draws them, through `PowerOnMachine::start_fight_drawn`. A fighter the art does not draw keeps the throw his ROM poses make. A game started without the art (`load`, `load_fight`) has the ROM-pose throws. The `--lifted` game starts through `load`, and draws from the ROM's tiles alone, so the art's poses could not show in it.
- **Side by side, the old engine is given its data bank** (ROM poses alone) when a situation has throws on, because its throws live there. The lifted engine's ROM throws are that bank's, data against data (ADR-0059).

## Shown

- Lifted tests (`tests/throws.rs`):
  - Close, forward and a heavy punch throws Ken, the slam takes 6, and he gets up and stands.
  - Without the rule the same press is the heavy punch, and out of range it is the heavy punch with the rule on.
  - A tech in the window ends both moves with Ken unhurt; one after the window is too late.
  - Ken cannot be thrown as he rises, and can be 20 frames after; with no throw invulnerability the first half fails.
  - Throw after throw, the slams knock Ken out, and he stays down.
  - The presets set the fix as the translation's.
  - The rule's state is saved and hashed.
- Side by side, the two engines playing the same, eight new situations:
  - the throw by heavy punch and by heavy kick;
  - the tech, and the tech too late;
  - the press out of range, which is the 1987 heavy punch;
  - the press without throws;
  - Definitive Overhaul's throw;
  - Classic Competitive's heavy punch.
  A probe of other press frames under Definitive Overhaul and the faithful game parted nowhere.
- The host test: with throws on, Ryu throws Ken with his art's throw, whose own poses show. The ROM-pose throw shows none of them.
- The copied proof: 791 of 791 passed, with the one ruled data skip.
- The content inventory's generic throw, tech and `throws` lines are ticked.

## Not done

- **A person cannot throw the CPU's ten yet.** The ten as the ROM has them carry no throw (ADR-0059), so against them the press is the heavy attack. The translation throws them through its bank. Giving their CPU tables a throw is a later ticket's.
- **The CPU never throws,** as in the translation's 1987 style. Its later styles' CPU throws come with them.
- Throws of the later styles, Super Turbo's and the partnered throws, come with those styles.
- The gameplay hash and digest change again (the versions moved).

## Amendment (CT9c, #514): one target in a line-up

In a line-up (ADR-0043) each fighter's opponent is the nearest one standing on the other side, chosen each frame. A throw carries the one thrown past the thrower, and so could bring someone else nearer to either of them partway through. The slam would then score for him, and the arc would turn him.

- **A throw holds its two to each other.** At the grab, in a line-up, each becomes the other's opponent. While a fighter is in his own throw's move, throwing or thrown, his opponent is not chosen again (`rules_opponent_held`, a new point, asked by a line-up's choice of opponents), and a projectile of his that lands on someone else leaves it his. The tech, the arc, the slam and its points therefore go to the pair alone.
- **The one carried over passes through every body,** as in a fight of two, so the arc pushes no one standing by.
- A throw's frames cannot hit (ADR-0059's bank gives them no hit), so the throw hits no one in the line-up's tries.
- Nothing is saved for it: the hold is read from the moves and the opponents the state already keeps.

Shown by a lifted test of two fights of three (`tests/throws.rs`). In one, a fighter on the thrower's side stands where the one thrown lands. In the other, two stand on the other side and Ryu throws the nearer. In both, only the one grabbed is slammed, for 6, every slam scores for the thrower, and the other fighter is never in the throw nor hurt while it lasts. Run without the hold, the first fight fails: its slam scores for the fighter standing by.

The copied proof: 792 of 792 passed, with the one ruled data skip.

Not shown by a test: a projectile landing on someone else while its owner is held. That path, through `effect_against_any`, is checked only by reading the code.
