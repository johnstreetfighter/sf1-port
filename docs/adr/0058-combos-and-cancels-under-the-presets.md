---
status: accepted (CT8c, #511)
---

# Combos and cancels under the presets

CT8c plays true combos (ADR-0056) and cancels (ADR-0057) together, as the presets that set them do, with the presets' other fixes on. Definitive Overhaul turns both on, with the balanced roster. Two things of the translation's combo code reach it only through the balanced roster, and the lifted engine lacked both.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **A rule's frame comes after the balanced roster's.** The frame-loads point is split. A frame is loaded (`rules_frame_loads`: the guard rules' boxes, before the balanced roster, as before). Then it is about to show (`rules_frame_shows`: true combos' reaction boxes, the held reaction and the spent attack, after the balanced roster's patch). The translation runs its combo frame last too. Without this, the two CPU jabs the balanced roster makes live (Gen's and Sagat's) would hit again after they had connected. True combos read the frame's hold after the patch. Only reaction frames use it, and the balanced roster changes no reaction frame's hold.
- **The second strike of Joe's low kick into a straight has its own stun** under the balanced roster (19 on hit, 14 guarded, frames past `0x0e76c`), copied from the translation's `balanced_roster::second_hit_stun`. It keys on the ROM's stream. The translation keeps a bank fighter's streams above the ROM's (from `0x100000`), so its Joe built from the bank takes the stun on every strike of the move, not only the second. That looks unintended, but the lifted engine copies it, so the two agree, and the maintainer is asked to rule on it. The parity rests on reading the translation's code; no test plays the translation's built Joe.
- **Cancels have no balanced-roster interplay to port.** No 1987-style code in the translation combines the cancels toggle with the balanced roster.
- **The content inventory's lines for the two rules are ticked where the lifted game has the thing.** That is the ticket's acceptance; cut-over checks every line again. The others stay open, listed for #476 with their reasons.

## Shown

- Lifted tests:
  - The CPU jabs the balanced roster makes live are spent once they connect, with true combos on. The test fails with the old order.
  - On the ROM's stream the second-hit stun is Joe's second strike's alone. A Joe built from the bank takes it as his kick first hits.
  - Under Definitive Overhaul, Ryu's crouching jab cancelled into a Hadoken combos: Ken is still in the jab's hitstun when the Hadoken hits.
- Against the translation: the second-hit stun, for every fighter, move and ROM stream place.
- Side by side, under Definitive Overhaul with every fix it sets:
  - Ryu's jab is cancelled into a Hadoken.
  - His crouching jab cancelled into a Hadoken combos.
  - Probes of 121 cases parted nowhere: one jab or two, gaps of 8 to 12 frames, the command and the press at several timings, crouching jabs.
- The copied proof: 776 of 777 passed, with the one ruled data skip. Its power-on dip-switch test timed out on a machine out of memory. It passed alone in 630 s on these sources before the review's renames, and is to be run again after a reboot.

## Not done

- **No combo of three hits ends in a cancel.** None can with these normals. Ryu's standing jab holds Ken 9 frames, too short for a Hadoken to reach him. His crouching jab holds him 17, but lasts 24 itself, so a second normal cannot combo after it. A combo of two hits takes no scaling, so the events show the combo only by the hit landing at all. The lifted test reads the hitstun.
- **No fight test reaches the CPU's Joe's second strike alone.** A probe of the CPU's Joe against an idle Ryu did not land it, and the read model does not show a fighter's stream. The function's equality with the translation's is the check.
- **The harness plays Ryu and Ken in versus only,** so neither fix is shown side by side against the CPU, nor for the other ten.
- **A guarded cancel is not shown side by side:** the harness shows no moves.
