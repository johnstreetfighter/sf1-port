---
status: accepted (CT10d, #519)
---

# The SF1+ rules are configuration beside the fixes

The translation keeps four SF1+ rules beside its core toggles (`Sf1PlusRules`):
- the 1987 damage of the shoto specials and the Tiger Shot;
- the attack inputs kept while the fight is frozen;
- untechable SF2 throws;
- corner throw loops.

Each acts only on a fighter seated in a style. The lifted engine seats none until CT11. CT10d brings the four rules into the lifted configuration, so that a match carries them to the styles that come later.

Since CT11 (ADR-0065), the lifted engine seats each fighter in a style where the translation does. The four rules still change nothing of its game: what a seat changes in play beyond sub-HP waits on the maintainer's word, and the two differences below stand until then.

The translation does seat a style already. Under Definitive Overhaul, and under Custom with the balanced roster, it seats each fighter in the SF1+ style: in its game by default, and in side-by-side play, which never sets the styles (ADR-0062). Two of the rules act on that seat, so the two engines differ there until CT11:
- **With the 1987 damage on,** the SF1+ seat keeps it under the balanced roster (ADR-0062). Definitive Overhaul has it off, so side-by-side play compares the balanced roster under that preset.
- **With corner throw loops off,** as every preset has them, and throws on, as under Definitive Overhaul, the thrower is pushed 28 pixels away when the thrown fighter gets up in the corner within 48 pixels of the thrower (`separate_corner_throw`). The lifted engine has no corner push-out (ADR-0060). Side-by-side play does not show it, because no situation throws in the corner.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rules are their own struct, `sf1plus::Sf1PlusRules`, beside the fixes** in `MatchConfig` (`preset`, `fixes`, `sf1plus`), as in the translation, with the translation's field names. They are not optional fixes of the 1987 game. "All off is the 1987 game" holds for the fixes alone, and Faithful 1987 has the 1987 damage on.
- **The presets set them as the translation's do.** That means the 1987 damage under Faithful 1987 alone, the inputs made while the fight is frozen kept under every other preset, and both throw rules off under all. Choosing a preset sets them, and choosing Custom keeps them. They never make a match Custom: the translation's `sync_preset` compares the toggles alone, and the lifted engine's compares the fixes alone.
- **They are not set by a fix's name.** The translation's `set_field_by_name` does not take them. Side-by-side play sets a situation's fixes through each engine's own (ADR-0052), so the two engines stay alike there.
- **The file keeps them under `[sf1plus]`,** after `[fixes]`, with the translation's keys and switch values.
  - A file reads what it writes, and a file naming none of them has its preset's.
  - The file is refused for a key under `[sf1plus]` that is not an SF1+ rule, the preset among them as in the translation. It is also refused for a bad value, a key named twice, or an SF1+ rule among the fixes.
  - The preset still comes before every other key (ADR-0052), and the error now says so in those words.
- **The hash carries them.** They are encoded after the fixes as `Sf1PlusRules.v1`, the translation's schema name, and the match configuration's tag is `MatchConfig.v6`. The power-on gameplay digest takes the match configuration as before, so its own tag stays `PowerOnGameplay.v10`. Its hash test sees an SF1+ rule.
- **The host passes them.** `rules_for` copies the translation's four rules as they are and leaves the preset as the toggles made it. It destructures them whole, so a new rule fails to compile until the host passes it.
- **Two audits count the fixes' section alone.** Both stop at `[sf1plus]`:
  - the decomp audit's count of the default file's switches, 19 and all off;
  - the runner's check that the file names exactly its fixes.
  The decomp audit also checks that the default's SF1+ rules have the 1987 damage on and nothing else.
- **The lifted engine's docs describe the rules without naming later games,** as the decomp audit asks. The SF2 family is "the second game's styles" there.
- **The tests sit at three places:** the lifted configuration's public API (the preset tests), the power-on hash test, and the host's `rules_for` (its session test).

## What each rule waits on

With no style seated, none of the four changes the lifted engine's game. Each effect comes with a style:

| Rule | Its effect in the translation | Waits on |
|---|---|---|
| `classic_1987_special_damage` | With the balanced roster on, a fighter seated in any style keeps the 1987 damage of the shoto specials and the Tiger Shot (`effective_entry_damage`). The 1987 style keeps it with the rule off too. | A seated style, CT11 (#479) |
| `disable_freeze_input_lockout` | The attack inputs made while the fight is frozen are kept (`era_freeze_tick`). A Super freezes it, and so do the SFZ Custom Combo, the SF3 parry, SF5's V-Trigger and Crush Counter, a hit caught by Ryu's SF5 counters (MIND'S EYE, THRUST STRIKE and his V-Trigger follow-up), and SF6's perfect parry. | The first freeze, the SF2 family's Super on Ryu, CT12 (#480). Each family's Supers and own freezes come with its tickets after that: the Custom Combo from CT14 (#482), the parry from CT16 (#484), SF5's from CT20 (#488) and SF6's from CT22 (#490). |
| `untechable_sf2_throws` | A throw by Ryu, Ken or Sagat seated in the SF2 family opens no tech window (`sf2_state`); the other fighters' SF2 styles keep theirs. In Training, the throw tech drill is not offered against a Player 2 whose moves are the SF2 family's, SF KESSEN's included, while the rule is on (`drill_available`). | Ryu's SF2 family, CT12 (#480); Ken's and Sagat's, CT13 (#481); Ryu's under SF KESSEN, which plays the SF2 family's moves and is built for him alone, CT24 (#492); the drill, Training in phase 4 |
| `allow_corner_throw_loops` | With throws on, after a throw by a fighter seated in the SF1+ style or the SF2 family, the thrower is not pushed away when the thrown fighter gets up in the corner (`separate_corner_throw`). | The SF1+ style's push-out, CT11 (#479), which the translation already seats (above). The SF2 family's comes with each fighter's SF2 styles: Ryu's, CT12 (#480); Ken's and Sagat's, CT13 (#481); the other nine's, which are what-if styles, with CT13 or the what-if styles, CT25 (#493); Ryu's under SF KESSEN, CT24 (#492). |

## Shown

- **The preset tests:**
  - each preset sets the SF1+ rules as a literal table has them, taken from the content inventory's lines;
  - choosing a preset resets them, and Custom keeps them;
  - one changed away from its preset leaves the preset as it is;
  - no fix's name sets any of the four;
  - the file reads what it writes and takes, for every preset, the preset's values for the rules it does not name;
  - the file is refused, at the line that is wrong, for each refusal above, a preset under `[sf1plus]` among them.
- **The power-on hash test** sees an SF1+ rule.
- **The host test:**
  - each named preset's rules come through equal to the lifted engine's same preset, the SF1+ rules among them, so the two engines' presets agree;
  - a changed SF1+ rule comes through and leaves the preset as it is;
  - the games the host loads, from reset and started directly, keep the rules as chosen, whole: a Custom match with an SF1+ rule no preset sets, and Definitive Overhaul with SF1+ rules away from it, which stays Definitive Overhaul.
- The lifted engine's unit, rules, preset and paired tests pass (93, the MAME-paired ones among them), and so do the runner's tests (30), sf-scenario's text audits and unit tests (10) and the host's session tests (8, with the ROM set there).
- The copied proof with every addition off: 802 of 802 passed, and the one test skipped for missing data is the ruled ledger test.

## Not done

- **The two engines differ where the translation seats the SF1+ style** (above): the corner push-out after a throw, and with the 1987 damage on, that damage. Both are CT11's, which seats the style.
- **The inventory's SF1+ rule lines stay open,** each until the style its effect waits on (above): the 1987 damage (CT11), the inputs kept in a freeze (CT12 and after), the untechable throws (CT12, CT13, CT24 and Training) and the corner throw loops (CT11, CT12, CT13, CT24 and CT25). So does the throw line that names the untechable rule ("A throw is untechable against an SF1-style victim, or an SF2 throw with the untechable rule on"), on CT11, CT12, CT13 and CT24.
- **The inventory's `match_config.toml` keys for the four rules** stay open with the rest of that file's section, none of whose lines is ticked yet. The player's file is read by the translation's configuration, and the host passes the rules from it.
- **The inventory's line on what choosing a preset resets stays open.** It lists the toggles, roster options, SF1+ rules, gauge mode, comeback scaling, raw Drive Rush and the Modern penalty. The lifted engine resets the fixes and the SF1+ rules, and has none of the rest yet (ADR-0052).
