---
status: accepted (CT8a, #509)
---

# True combos are a rule

CT8a brings the translation's true combos (`true_combos`) into the lifted engine's rules layer (ADR-0042). It is the first of the translation's own toggles that sf1-decomp never had. With the rule on, a hit reaction can be hit again for the attack's hitstun, and a guarded attack holds a person's guard for its blockstun. Definitive Overhaul turns it on, as the translation's preset does.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rule is a module of the layer, `rules::true_combos`.** Its state is `Combo` (hitstun, blockstun, a fresh-reaction mark, the hits and what connected, per place), held in `RulesState.combo`. `RulesState` is "RulesState.v5". With the fix off, the rule's state is dropped like every other rule's, and each point does nothing.
- **Both fighters of a fight have places of their own in the rule's state**, as the translation's combo slots have it: P1 is 0, P2 is 1, and the CPU takes the place the person beside him leaves free. The other rules' places let the CPU share P2's, because what they count is a person's only; a combo is the CPU's as much as a person's.
- **The fix is `OptionalFixes::true_combos`** ("OptionalFixes.v5"), set like the others (`with_true_combos`, `set_true_combos`, the file key `true_combos`). A Custom file that does not name it keeps it off, as the translation's does. Custom starts from Definitive Overhaul's fixes, and a file saved before the rule existed must not gain it.
- **The points are named for what happens in the fight:**
  - a frame of the fight's inputs begins (the stun counts down);
  - a player is held in his guard;
  - a fighter's stream comes to an entry that may hold it;
  - his fireball waits to be thrown;
  - an attack connects;
  - it is guarded (a guarded Shoryuken too, under the balanced roster);
  - the struck fighter reacts;
  - what a hit takes of his health;
  - the CPU begins a deed;
  - a fighter is pushed off the stage's end.

  The move-begins, frame-loads and move-ends points that are already there call the rule as well. The frame-loads point now takes the frame's place (`At`): the guard rules still key on the 1987 frame addresses, and the reaction boxes key on them too.
- **The stun table lives in the rule, not in the typed fighter data.** It is copied from the translation's `combo` module: Stun, each fighter's rows, and the scaling. It is a rule's tuning, so it belongs with the rule. The fighter export (`docs/reference/fighter-export`) is its check: a test holds that Ryu's and Ken's stun is the export's.
- **The reaction boxes are copied as the translation keeps them**, keyed by ROM frame address.
- **The read model shows the stun**: `PlayerReading` gains `hitstun` and `blockstun`, 0 with the rule off.
- **The host passes `true_combos` through** to the lifted rules, like the other shared fixes. A match that sets it away from its preset is Custom.

## Shown

- Lifted tests: a jab's reaction can be hit, and lasts exactly the jab's hitstun; a guarded jab holds the guard for its blockstun; Ryu's and Ken's stun is the export's; the two fighters of every mode have places of their own; the rule's state is saved and hashed.
- Against the translation: every fighter's stun, for every move and strength, and the reaction boxes, which the translation's own test measures from what the ROM's reaction frames draw, are the translation's.
- Side by side, with the two engines playing the same: Ryu's second jab, ten frames after his first, combos with true combos and misses without them. A probe of 90 cases (three walk lengths; jab and short kick pairs; gaps of 6 to 14 frames; the rule on and off) showed no parting.

## Not done

- **The translation's ST, alpha, era and balanced-roster interplay is left out.** Those reach the translation's combo code only through styles and eras the lifted engine does not have. Two things wait for CT8c, which plays the presets: the balanced roster's second-hit stun, and the order in which a frame's patch and the combo boxes are applied.
- **Line-ups are not covered.** In a line-up each player has his own place, but the stun counts down only for the two leads, and no test plays a line-up with the rule.
- **The run order is not the same on both engines.** Their random generators start two draws apart (the translation's fight start against the lifted direct start), so in a frame the two may run the fighters in a different order. When a second jab lands on the very frame the reaction ends (8 or 9 frames after the first, from a short walk), the lifted engine runs Ryu first and hits, and the translation runs Ken first and misses. This is so without the rule as well. The side-by-side situations avoid such frames.
