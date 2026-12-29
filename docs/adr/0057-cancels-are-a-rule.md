---
status: accepted (CT8b, #510)
---

# Cancels are a rule

CT8b brings the translation's cancels (`cancels`) into the lifted engine's rules layer (ADR-0042), after true combos (ADR-0056). With the rule on, a cancelable normal that connects, hit or guarded, opens a short window in which a special's command cuts it short. Definitive Overhaul turns it on, as the translation's preset does.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rule is a module of the layer, `rules::cancels`.** Its state is `CancelWindows` (the frames left and the move that opened the window, per place), held in `RulesState.cancels`. `RulesState` is "RulesState.v6". With the fix off, the state is dropped and each point does nothing. The places are true combos' (`true_combos::place`), so the CPU's never share a person's. Only a person opens a window.
- **Which normals cancel is in the typed fighter data.** `Controls` gains `cancels`, a list of moves and their windows at each strength level ("Controls.v2"; a file without the list reads as none), and `cancel_window` reads it. The loader gives a player's table the rows: Ryu, Ken, and each of the ten built as a player's. The CPU's own tables get none. The rows are the translation's: 12 frames for the standing light punches and kick, the standing medium punch, the crouching light punches and kicks and the crouching medium kick, and the crouching medium punches at the two lower levels only. A move's window belongs to the fighter, so a later fighter can have his own.
- **The fix is `OptionalFixes::cancels`** ("OptionalFixes.v6"), set like the others (`with_cancels`, `set_cancels`, the file key `cancels`). A Custom file that does not name it keeps it off, as the translation's does. True combos and cancels are the fixes brought in after sf1-decomp's, so `config` lists them together: a Custom file keeps each it does not name off.
- **The points:** an attack connects (the window opens); a move begins or ends, or the fighter is hit (it closes); and a new one, before the check whether a player's fighter can act (`rules_input_before_acting`). There the window counts down and closes if the fighter has left the move that opened it. A press whose special's command is done at the stick held starts that special at once. The other button's strength is dropped and the recovery buffer cleared. Any other press does nothing, so a normal never chains into a normal.
- **The stick's direction is dispatched by one routine, `act_toward`,** shared by the 1987 handler and the cancel, so a cancelled special starts as the same press on a free frame would.
- **A special pressed just before contact is kept.** With the recovery input buffer on, a kept press that fired a special as it was made records its stick and the commands done then (`KeptButton.special_press`, "KeptButton.v3"). With no press in the window, the cancel takes it. If it fires none, the latches, the commands and the buffer are put back as they were.
- **The host passes `cancels` through** to the lifted rules. A match that sets it away from its preset is Custom.

## Shown

- Lifted tests:
  - Ryu's jab that connects is cancelled into a Hadoken before it would end. Without the rule no Hadoken starts, and nor does one when the jab misses.
  - Ryu's and Ken's windows are the fighter export's: a played normal has one if and only if the export has it cancelling into a special.
  - The CPU's tables have none, and the ten built as players' have Ryu's.
  - A Custom file keeps each later fix it does not name off.
  - The rule's state is saved and hashed.
- Side by side, the two engines playing the same:
  - Ryu's jab, cancelled into a Hadoken as it hits, with cancels and true combos. The Hadoken does not combo: the jab's 9 frames of hitstun run out three frames before it hits (found in CT8c, ADR-0058).
  - Without cancels the command is lost.
  - A jab that misses opens no window, and nor does a heavy punch that hits.
  - A probe of 92 cases (a walk, guarded or not, or a whiff; the second press on frames 62 to 66; cancels alone, with the recovery buffer, with true combos, and off; a heavy punch; presses after the jab ends) parted nowhere. A press after the jab has ended starts the Hadoken as it would without the rule.

## Not done

- **The translation's later styles' cancels are left out.** Only the 1987 style's reach the lifted engine; they come with the styles. So is how cancels play with the balanced roster, which waits for CT8c, which plays the presets.
- **The harness shows no move,** only damage, guards, hits and the round. A cancel is seen side by side only by the Hadoken's hit, which needs true combos, and a guarded cancel is not shown.
