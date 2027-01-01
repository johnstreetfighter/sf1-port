---
status: accepted; the tables and Ryu's and Ken's moves as played (CT10c, #518), the ten's moves as played and Lee's and Eagle's command normals to follow
---

# The SF1+ style is checked against the lifted engine with no style seated

CT10c asks that every fighter's SF1+ records, his tables and the moves he plays, be checked against the translation's export (DF8) through the data-against-data check (ADR-0046), with the balanced roster on, for all twelve, apart from the written list. It also asks that Lee's and Eagle's SF1+ command normals be built.

The export recorded its SF1+ style (`Sf1Plus / Standard`) as it recorded its 1987 style. Each fighter played in a Training fight from the translation's Definitive Overhaul, with the balanced roster on, against a Ryu dummy, seated in the style (`combo_search::opening`).

The lifted engine seats no style until CT11 (ADR-0063). With no seat, the translation plays positive edge, true combos, cancels and throws as configured, and so does its SF1+ seat (`era_offense_flag`). Its 1987 seat turns off true combos, cancels, throws and positive edge's attacks on the press. It leaves positive edge's other half, the strengths forgotten in recovery or stun (`input_tail`), to the configuration. The SF1+ seat also changes other things:
- health is kept in sub-HP;
- a throw can be teched with a light punch and kick together, as well as with a heavy button and a direction (`try_throw_tech`, every seat but the 1987 one);
- after a throw, the thrower is pushed away when the thrown fighter gets up in the corner (ADR-0063);
- the 1987 damage applies with that rule on (ADR-0063).

None of these shows in the check's fields. The check compares frames, boxes, ticks, how a path ends, the read model's name and frame count, and landing, but never damage, health, tech inputs or places.

The export's SF1+ table is its 1987 table, with the same slots, sources, ends and frames. Two names differ: Gen's slot 39 and Eagle's slot 29. So do the plays the tables name. A table move whose frames a play showed has a `same_as_played`. It names, by the play's name in the export, the style's first play of that move's name and strength, whichever of those plays showed the frames. Ryu's SF1+ jab names `LP s1 (3)`, his close jab that hit, where his far jab showed the frames. The export numbers a play whose name a different play already has, in the same style or an earlier one, and a play the same as one already named keeps that name: Ryu's SF1+ far jab is the 1987 style's `LP s1 (2)`. So a later style's table can name a numbered play, and the 1987 style's, the first, names no numbered one.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The SF1+ style's records are checked against the lifted engine as it plays with no style seated.** The check names the style `SF1PLUS`, beside `STYLE`.
- **A table move the export found played is read through the play its `same_as_played` names.** That play gives a move's name and a strength. One of the style's own plays of that name and strength must show the table's frames. Before, the check matched the play's name in the export against every style's plays, and no numbered one could match. The 1987 table names no numbered play, and it still passes, now against the 1987 style's plays alone.
- **A list entry names its styles, one or more** (`styles`, in place of `style`):
  - The thirteen table entries name both styles, since the SF1+ table is the 1987 one. The five about the later eras' moves now say that neither style starts them; the other eight hold for both styles as written.
  - Gen's entry adds what the export played under three of those slots' numbers: his jump attacks in 37 and 38, and the SF1+ throw in 39. These are not the table's moves there, as the export's own walk found.
  - The landing entry names both styles too, since Ryu's and Ken's SF1+ moves in the air land a game frame sooner, as their 1987 ones do.
- **The SF1+ style's moves are played under `played::sf1plus_style_rules()`.** That is the translation's Definitive Overhaul as the host passes it (`rules_for`). The SF1+ seat keeps its positive edge, true combos, cancels and throws. The names say "style" because "the SF1+ rules" are already the four of ADR-0063.
- **The 1987 style's rules are the SF1+ style's with four switches off** (`played::arcade1987_style_rules()`; before, `export_rules`, built by hand from the translation's toggles): true combos, cancels, throws and positive edge. Positive edge was on before. The 1987 seat turns off the first three and only positive edge's attacks on the press, and the lifted engine has one switch for the whole of positive edge, so neither setting is the seat exactly; off is the nearer.
- **A probe played each style with positive edge on and off.** The 1987 style passes either way: its forward jump kicks hit, and a hit may spend the attack on either side. The SF1+ style fails with positive edge off, alone or with the other three. Its three forward jump kicks pressed plainly whiff in the export, their attack out from game frame 7 to 14. With positive edge off, the lifted engine's begin two frames later in the jump, on the release as the 1987 game's do, and strike the defender on game frame 12, which spends the attack. So the SF1+ style's rules keep positive edge, as its seat does.
- **An entry that names no style is refused** when the list is read, as one with a field the list does not have is.
- **The tests sit at the check's public API** (`check`, `played::versus`, `played::compare_far`, `played::sf1plus_style_rules` and the list's reading), through `crates/sf-sameness/tests/the_check.rs`.

## Shown

- `the_twelve_in_sf1plus_pass_the_check_on_their_tables`: each of the twelve passes on the export's SF1+ table. Ryu and Ken are checked as the ROM has them, and the ten as the bank builds them. Each compares as many moves as in the 1987 style.
- `ryu_and_ken_in_sf1plus_pass_the_check`: 31 table moves and 57 far moves each. The three forward jump kicks pressed plainly, which whiff in the SF1+ export where they hit in the 1987 one, are among them; those a motion enters hit in both. The one listed difference is the landing.
- `a_changed_move_the_export_found_played_fails_the_check`: Ryu's jab with a hurtbox moved a pixel shows none of the style's plays of it, in either style, and the check names the play its `same_as_played` names.
- `a_move_the_export_found_played_is_matched_in_its_own_style_s_plays`: Ryu's jab in the Super Turbo style names a jab of that style that shows other frames, so it differs there, though the 1987 style's jab shows it.
- Each of those two was run against a check that passes every such move, and failed; the second was also run against one that matches them in every style's plays, and failed.
- `the_list_covers_only_what_it_names`: an entry covers each style it names, and no other. `an_entry_that_names_no_style_is_refused`: the list is read strictly.
- The sameness tests pass (31), none skipped, with the ROM set there.

## Not done

- **The ten's moves as played**, in either style:
  - the read model names none of their own moves (`move_name`);
  - the check plays only Ryu against Ken (`versus`, `side`);
  - the lifted anytime jump attacks admit only Ryu's and Ken's ROM tables, where the translation's admit the bank's.
- **Lee's and Eagle's command normals.**
- **The SF1+ throw** (`b+HK s1`, slot 39), which every fighter's SF1+ style plays and the 1987 style never does, is compared by neither part of the check. The export played it close only, Geki's far too, and the check plays far moves alone; no SF1+ table but Gen's, which is listed, has its slot. Its data is held against the translation's bank (`crates/sf-sameness/tests/throws.rs`, ADR-0059). Geki's far throw comes with the ten's moves as played.
- **The inventory's per-fighter SF1+ lines**, which wait on the ten's moves as played and the command normals.
- **The SF1+ seat's tech with a light punch and kick** waits on CT11 (#479), with the seat, as the corner push-out and the 1987 damage do (ADR-0063).
