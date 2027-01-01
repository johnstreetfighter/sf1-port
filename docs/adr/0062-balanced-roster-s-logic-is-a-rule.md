---
status: accepted (CT10b, #517)
---

# Balanced Roster's logic is a rule

CT10a made Balanced Roster's tables each fighter's data (ADR-0061). Its logic stayed where sf1-decomp had it, as checks of `fixes.balanced_roster` in the frame options, the hit options and the walk with the stick to the left. Its one piece of state, whether a Shoryuken or a Tatsumaki has connected, sat in a `FixState` beside the rules. CT10b makes the logic a rule of the layer (ADR-0042), with its state in the rules' state, and compares it side by side with the translation.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rule is a module of the layer, `rules::balance`.** It reads the fighter's data (ADR-0061) and does what the translation's balanced roster does in its code:
  - a move begins as his data has it, and a Shoryuken or a Tatsumaki of his has not connected yet;
  - a frame loads as his data has it, and once a Shoryuken or a Tatsumaki has connected, no frame of it can hit;
  - a Shoryuken can be guarded;
  - a Shoryuken or a Tatsumaki connects, guarded or not, and hits no more;
  - a hit takes his data's damage, a guarded special 1/48 of the health (`GUARDED_SPECIAL_DAMAGE`), a fighter's own projectile guarded the same, and an attack of the CPU's its data's or at most 12;
  - a guarded special chips the same in every country, as the original's does between two players;
  - with the stick to the left, the guard from the walk keeps the commands and buttons, and a walking button gives its own special, as with the stick to the right. The original's two input routines are the stick held right and the stick held left, so this goes by the way a fighter faces, not by the player.
  With the fix off, every point does what the original does.
- **Three parts of the balanced roster answer inside other rules, as in the translation.** Anytime jump attacks time a jump in the air with the holds the fighter's data gives its frames, and ask this rule for them (`hold_in_air`). True combos deal Joe's second strike its own stun, and ask this rule for it (`balanced_second_strike`). So the check of the fix is here for both. Chip death keeps its own check: with the balanced roster on and chip death off, a guarded special's chip cannot knock out (`rules::chip_death`).
- **Its state is `RulesState.rising_special_connected`**, per place ("RulesState.v8"), dropped when the fix is off. It is cleared at every move's start, with the fix on or off, as sf1-decomp and the translation clear it. `FixState`, which held it alone as `dp_connected`, is gone. So are its field in the program, the bus, the fight's and the power-on machine's snapshots and the m68k comparison's bus, and the power-on machine's `fix_state()`. The power-on gameplay digest is "PowerOnGameplay.v10", without it. ADR-0042 names `FixState` beside the rules' state. It no longer exists.
- **The points,** in `rules/mod.rs` and named for what happens in the fight (ADR-0042):
  - **A move begins** (`rules_move_begins`), now called from the move's start itself (`start_header_at`). The frame options' `move_started` is gone.
  - **A frame loads** (`rules_frame_loads`). It runs the guards' boxes, the throw's step, the balanced roster's change, then true combos' over it, the order they had. ADR-0058 split this point, so that true combos' frame came after the balanced roster's patch, which sat between its halves. With the patch now a rule inside the point, the split is not needed. `rules_frame_shows` and the frame options' `frame_loaded` are gone, and true combos' part is `combo_frame_loads` again.
  - **Whether the other guards a Shoryuken** (`rules_guards_shoryuken`).
  - **A Shoryuken or a Tatsumaki connects** (`rules_rising_special_connects`). It is apart from the attack's touching the other (`rules_attack_connects`). A Tatsumaki that passes through a fighter already struck touches him without connecting, and the translation does not count it. Folded into the touch, the Tatsumaki could not hit him again once he recovered.
  - **What a hit takes** from a damage entry (`rules_entry_damage`), from a fighter's own projectile (`rules_own_projectile_damage`) and from an attack of the CPU's (`rules_cpu_damage`). Each is given the original's damage and returns what the rule makes of it.
  - **Whether a guarded special chips the same in every country** (`rules_chips_alike`).
  - **The fighter guards from his walk** (`rules_guard_from_walk`), as the high and low block does: the balanced roster answers there too, as ADR-0054 planned.
  - **A button in the walk with the stick to the left** (`rules_back_special_takes_over`): whether a special fired back, its command done too, takes over the button's own. The original's does.
  The module that held the frame options, `fighters::frame_options`, is gone.
- **The five chip entries take the guard's 1.** The translation also gives its five chip entries 1 with the fix on, whether or not the hit was guarded (`effective_entry_damage`), which ADR-0061 left to compare. Every path that takes a chip entry takes it guarded, in the translation and in the lifted engine alike. With the fix on, the translation then passes the guard along. So the guard's 1 covers them, and the lifted engine keys on the guard alone.
- **Side by side compares the balanced roster under Definitive Overhaul.** Setting `balanced_roster` over the faithful preset makes the translation's preset Custom. Custom with the balanced roster seats an SF1+ style, and the faithful preset has that style's `classic_1987_special_damage` on, which keeps the 1987 damage of the shoto specials and the Tiger Shot. The lifted engine seats no style until CT11, and has no SF1+ switches until CT10d. So the two would part on that switch, not on the balanced roster: the Hadoken takes 20 on the one and 9 on the other. Definitive Overhaul has the switch off. Each damage changed in these situations has a twin with the balanced roster off, which the two engines also play the same. The chip at 1 health has the chip death run as its twin.
- **The Shoryuken's single hit shows side by side on a guard in the corner.** Struck, the Shoryuken lands once with the rule or without it in every setup tried: point blank, against a crouching fighter, as an anti-air against a jump and in the corner, with true combos on and off. Guarded point blank in open ground, it lands once either way too. Guarded in the corner with true combos off, it would land four times without the single hit. With the lifted engine's taken out, Ryu guards it at frames 311, 321, 324 and 330 there, and on the translation at 311 alone. That situation is side by side. True combos spend an attack once it connects (ADR-0056), so with them on it is guarded once either way. The struck case is shown by the paired tests of the balanced roster's shotos, one on each engine: `blocking_and_shoto_symmetry_fixes` in the lifted engine, which needs the MAME captures and runs in the copied proof, and `blocking_and_shoto_symmetry_toggles` in the translation. They put the struck fighter back in front of the Shoryuken on every frame after its first hit. There the 1987 Shoryuken lands at least twice, and the balanced roster's once.

## Shown

- Side by side, thirteen new situations under Definitive Overhaul, the two engines playing the same:
  - Ryu's Hadoken takes the balanced roster's 9, and 20 without it;
  - Ken guarding it takes 1, and 8 without it;
  - Ryu guards Ken's Shoryuken, which without the balanced roster cannot be guarded and takes 20;
  - Ken's Shoryuken hits Ryu for 10, and for 20 without the balanced roster;
  - with true combos off, Ryu in the corner guards Ken's Shoryuken once;
  - with true combos off, Ryu's Tatsumaki chips Ken's guard once, and twice without the balanced roster;
  - Ken at 1 health guards Ryu's Hadokens and takes no more, and with chip death the next one knocks him out and the round ends.
- The negative controls:
  - Disabling the lifted engine's single hit and its Shoryuken guard makes the side-by-side test fail on the guarded Shoryuken (frame 141) and on the Tatsumaki (frame 184).
  - Taking out the Shoryuken's connect makes the side-by-side test fail on Ryu in the corner, who guards again at frames 321, 324 and 330 on the lifted engine alone. It makes the lifted engine's paired test fail too: "balanced_roster caps Shoryuken at strictly 1 hit per uppercut".
- The lifted engine's unit, rules and paired tests pass (92, the MAME-paired ones among them), and so do the text audits (7) and the balanced roster, true combos and side-by-side tests in sf-sameness (15). The power-on hash test sees a connected Shoryuken or Tatsumaki.
- The copied proof with every addition off: 798 of 798 passed, and the one test skipped for missing data is the ruled ledger test.
- The content inventory's BALANCED ROSTER and CHIP DEATH lines are ticked.

## Not done

- **The SF1+ switches,** `classic_1987_special_damage` among them, are CT10d's. Their effects wait on a seated style (CT11).
- **Nothing outside the fight reads the balanced roster yet:** the select screen's ban of P1's Ryu while it is off (the content inventory's ban list), and the inventory's settings rows, BALANCED ROSTER and CHIP DEATH among the TOGGLES. They come with the screens, as the rows of the earlier rules (TRUE COMBOS, CANCELS, THROWS) do.
- **The inventory's `match_config.toml` keys** `balanced_roster` and `chip_death` stay open with the rest of that file's section, none of whose lines is ticked yet. The lifted engine reads both keys by name, and its presets set them as the translation's do.
