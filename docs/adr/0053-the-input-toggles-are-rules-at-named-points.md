---
status: accepted (CT7b, #506); the host passes the match's rules since ADR-0055
---

# The input toggles are rules at named points

CT7b brings three of the translation's input toggles into the rules layer (ADR-0042):
- attacks on the press (`positive_edge_attacks`);
- specials on the release (`negative_edge_specials`);
- lenient commands (`lenient_command_trackers`), with their command window and release grace.

On the lifted engine they were sf1-decomp's optional fixes, checked inside the 1987 routines: the button latch, the input handler and the command trackers. Their kept state was in sf1-decomp's `FixState`.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rules are modules of the layer.** `rules::button_edges` gives a button's strength on its press, and on its release marked for a special. `rules::lenient_commands` follows a command leniently, ends it after its grace, and fires a done special from any direction but up. Their code moved out of `inputs/buttons.rs` and `fighters/options.rs` with its logic unchanged. Its helpers were renamed for what they do: `set_release_mark`, `clear_release_marks`, `forget_released_strengths`. The configuration keeps the fixes' names.
- **Their state is the layer's.** The release marks (`release_marks`, once `neg_edge_latch`) and the commands' release ages (`tracker_release_age`) leave `FixState` (now `FixState.v4`) for `RulesState` (now `RulesState.v2`). Both machines' snapshots save the layer's state, and the gameplay hash takes it (the hash test now changes each field). A rule that is off has its state dropped, as before.
- **The 1987 routines call named points.** Each point is named for what is happening, not for the rule. Where a routine checked a fix, it now calls:
  - **a button's level is read** (`rules_button_read`): the rule may step the latch in place of the original;
  - **a player's strengths are forgotten** (`rules_strengths_forgotten`);
  - **a command is followed for a frame** (`rules_follow_command`), in place of the original if a rule follows it;
  - **a command ends** (`rules_command_ends`), and **a crouched command ends** (`rules_crouched_command_ends`), which a rule may end where the original keeps its stage;
  - **a person's commands have been followed** (`rules_commands_followed`);
  - **a button picks his attack** (`rules_special_for`): the special a rule fires in its place;
  - **a move begins from his walk** (`rules_move_from_walk`);
  - **he has acted** (`rules_has_acted`);
  - **his frame's input is done** (`rules_input_done`).

  The existing point **he can act** (`rules_can_act`) now also forgets a released strength that fires no special, before the recovery buffer acts. The original's own checks stay where they were: it forgets a player's strengths in an attack, and keeps a crouched command's stage.
- **Whether a button fires a done special is the layer's.** Only rules ask it: the recovery buffer, and the forgetting of released strengths. So `special_ready_toward` moved into the layer, with its lenient case.

## Checks

- With lenient commands on, the layer counts a finished Hadoken's frames since the stick was let go, from 1 through its grace, then the command ends. With every fix off it keeps none (`decomp/crates/sf-engine/tests/input_rules.rs`). The fixes' copied tests (`match_config_and_input_fixes`, `command_walk_and_jump_fixes`, `rules_layer`) pass unchanged.
- Fifteen Ryu-against-Ken situations show the rules side by side, and every one plays the same on both engines:
  - Ryu's jab lands at frame 103 with attacks on the press, against 105 without.
  - A Hadoken fired by letting go of a held jab lands with every fix off, as the 1987 game gives strengths on release. With attacks on the press alone it is not fired. With specials on the release too, it lands.
  - A slow Hadoken motion fires only with lenient commands, and not with a command window of 18.
  - A Hadoken let go as the stick leaves forward fires only with lenient commands, and not with no grace.
  - Ken's Shoryuken motion through down-back gives his jab with every fix off, and his Shoryuken with lenient commands.
- Under the presets that set them:
  - Under Classic Competitive, the Hadoken on a held jab's release lands, and Ken's motion through down-back gives his Shoryuken.
  - Under Pure Footsies, which has lenient commands off, the same motion gives his jab.
  - The slow and late Hadokens fire under both presets: with attacks on the press, the jab is pressed inside the 1987 window. So they show lenient commands only with the other fixes off.
  - The window and the grace are shown set over Faithful 1987, which makes the match Custom.
- The copied proof passes with every fix off.
- A situation may now expect no shared event: one written to show that a rule does not fire. ADR-0052 already fails any event a situation does not list, so the check that each situation lists one is dropped.

## Not done

- The host's lifted runs still take every fix off, so the inventory's lines for these toggles stay open. #508 now carries passing the match's chosen rules from the host.
- The rules are shown on Ryu and Ken. The other fighters' commands go through the same points, but are not played side by side.
