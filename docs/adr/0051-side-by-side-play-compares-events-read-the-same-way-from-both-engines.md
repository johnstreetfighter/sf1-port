---
status: accepted (CT6, #474); a situation names a preset and fixes, and its written events are all it shows (CT7a, #505, ADR-0052)
---

# Side-by-side play compares events, read the same way from both engines

The check of data against data (ADR-0046) compares a fighter's records with the translation's export of them. It cannot show what happens when two fighters meet: whether a hit lands, is guarded, how much it takes, who is knocked out and who wins. CT6 has the old engine (the translation) and the lifted engine play the same scripted situations and compares what happens.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **Side by side lives in sf-sameness.** `sf_sameness::side_by_side` runs both engines: the crate already holds both, and the export and its list. Its tests are in `crates/sf-sameness/tests/side_by_side.rs`.
- **A situation is written data.** `docs/reference/side-by-side/situations.json` names each situation's fighters, style, rules, the most frames it plays, each side's presses by frame, and the events it is written to show, each on its frame (stick by the side's own facing at the round's start, and buttons). Neither engine sets a fighter's place, so a situation reaches its places by the presses it scripts from the round's own start. Both engines play Ryu against Ken in the 1987 style under the faithful rules: the old engine's versus fight under the Faithful 1987 preset, and the lifted engine's direct versus start. A situation naming other fighters, styles or rules is refused, by its name.
- **Frames count from the first frame of the fight with P1 in his stance**, on each engine. From there the same presses give the same frames on both.
- **Both engines are read the same way**, from what each shows on a frame: the fighters' health, the move each is in, whether he is knocked out, the sound commands written, and whether the fight goes on (the fight loop, and the knockout's first step, as the lifted read model counts the fight). Neither is read through anything the other lacks. The old engine's guarded-contact flag has no counterpart in the lifted read model, so a guard is read from the sound both engines write on a guarded contact.
- **The events** are damage (a fall in health, by how much), a guard (the guard sound, given to the one side in a guard move), a hit (going into a hit reaction, and which), a knockout, and the round's end (the fight stops, won by the side with more health). The spec's knockdown is read as a knockout: the sweep and the jump kick take their target into the same live reaction, and neither engine shows a fall short of a knockout to read. Each frame's events are compared as a set; an event on one engine alone is a parting, reported with its situation, frame and engine. A situation also fails when both engines do not show an event it is written to show. Since CT11 (ADR-0065), the round's end weighs sub-HP while both sides are seated in a style, as both judges weigh a time over, and each side's sub-HP is compared on every frame besides: a difference in it fails the situation, and no line of the list covers it.
- **Intended partings are written down** in `docs/reference/side-by-side/intended-differences.json`, each with its situation, frame, event as it reads, the engine it is on, and its reason. A parting the list does not cover fails the run, and so does a listed one the run does not find. The list is empty: the Ryu and Ken set plays the same on both.
- **The negative controls** change one engine's presses alone: one takes a press away, one makes a light punch a fierce one.

## Checks

- Eleven situations of Ryu against Ken play the same on both engines, frame for frame, and each shows the events it is written to show:
  - Ryu's jab hits Ken for 2.
  - Ken guards Ryu's jab, and his fierce kick; Ryu guards Ken's jab.
  - Ryu's Hadoken hits Ken for 20 from the round's start. While Ken holds back, it takes 8 and he goes into a hit reaction; no guard sound is written.
  - Ken's Shoryuken hits Ryu for 20, and his jump kick, close in, for 8.
  - Ryu's sweep hits Ken for 6.
  - Ryu's Hadokens knock Ken out and the round ends won by Ryu; Ken's knock Ryu out and it ends won by Ken.
- Across the set each side takes damage, guards, is hit, is knocked out and wins a round.
- With Ryu's jab taken from the lifted engine alone, the run fails, naming Ken's hit and his 2 damage at frame 105 as on the old engine only. With it made a fierce punch there, the run fails, naming the 2 damage on the old engine and the other amount on the lifted one.
- A listed parting covers only its own situation, frame, event and engine. A listed one not found is named, with its reason. A situation with Sagat in it is refused, by name.

## Not done

- Only Ryu and Ken, in the 1987 style under the faithful rules. The lifted engine's direct versus start seats them, and the built ten (ADR-0050) are seated only on a person's side; the old engine plays the ten as players only in its overhaul sessions. Other fighters, styles and rules come as their tickets make both engines play them.
- Places are reached by presses; neither engine sets one. A situation that needs a place no press reaches, such as a corner at the round's start, is not written.
- Whether a 1987 fighter holding back guards a Hadoken is not settled here: both engines show a hit for 8, the same. The events are read from health, moves, knockouts, sounds and the fight's place. Since CT11 (ADR-0065), each side's sub-HP is read too, where he is seated in a style. Positions, the timer, combo counts and the projectiles' own paths are not compared.
- The two engines order some sound commands of a frame differently (two voice commands at the round's start, and at a special's start). The guard sound is unaffected, and the order is not compared.
- The round's end is read when the fight stops. A round won on time is not in the set. Since CT7d (#508) the set has time overs under the faithful rules, and since CT11 (ADR-0065) a seated one. Each is read as the fight stops, before either engine's judge names the winner, so its winner is the one the two engines' looks give, and neither judge's verdict is compared.
