---
status: accepted (CT7d, #508)
---

# The hit, round and CPU toggles are rules, and the host passes the match's rules

CT7d brings the last of the translation's core toggles that the lifted engine has into the rules layer (ADR-0042):
- chip death (`chip_death`);
- no fireball slowdown (`disable_fireball_slowdown`);
- the real-second timer and draws (`real_second_timer_and_draws`);
- the fair CPU (`fair_cpu_and_sagat_scaling`) with its reaction delay (`cpu_reaction_delay`).

It also makes the host pass the match's chosen rules to the lifted game. Until now the host passed every fix off.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rules are modules of the layer.**
  - `rules::chip_death`: with the balanced roster, a guarded special cannot knock out, unless chip death is on.
  - `rules::fireball_slowdown`: the fight slows after a projectile's hit only on a knockout.
  - `rules::real_second_timer`: a unit of the timer is a second, and a tied match plays its last round again.
  - `rules::fair_cpu`: the CPU sees an attack only after the reaction delay, Thailand's two are scaled by the difficulty, and Retsu's kick, which has no guard, can be guarded.

  Their code moved from `hits/options.rs`, `opponent/options.rs` (now gone), `flow/timers.rs`, `flow/outcome.rs`, `fighters/moves.rs` and `fighters/frame_options.rs` with its logic unchanged. One thing changed: an attack's frames are now counted only while the fair CPU is on, since only it reads them. So the fair CPU switched on in the middle of an attack counts it from the switch, not from its start.
- **Their state is the layer's.** The frames a fighter has been in his attack (`attack_frames`, once `human_attack_frames`) leave `FixState` (now `FixState.v6`) for `RulesState` (now `RulesState.v4`). They are saved, hashed (the hash test changes them) and dropped while the rule is off. The copied test that set the old field sets the new one. `FixState` keeps only the balanced roster's `dp_connected`.
- **The 1987 routines call named points.** Where they checked these fixes, they now call:
  - **a fighter's frame runs** (`rules_fighter_runs`);
  - **the CPU is set up for a fight** (`rules_cpu_set_up`);
  - **whether the CPU sees the other's attack** (`rules_cpu_sees_attack`);
  - **whether he guards its attack that has no guard** (`rules_guards_unguarded`);
  - **a guarded special takes health** (`rules_guarded_damage`);
  - **whether the fight slows after a projectile's hit** (`rules_fight_slows`);
  - **the round's timer steps** (`rules_time_step`);
  - **the match is tied after its rounds** (`rules_match_tied`).

  The existing point **a move begins** now also starts the attack's count again.
- **The host passes the match's rules.**
  - `sf_host::lifted::rules_for` turns the translation's configuration into the lifted engine's. It takes the same preset, and sets each fix both engines have to the translation's value through the lifted engine's setters, so a fix set away from its preset makes the match Custom there too. It destructures the translation's toggles whole, so a fix added to both engines later fails to compile until it is passed. The translation's own true combos, cancels and throws have no lifted counterpart. The three fixes only sf1-decomp has stay off.
  - `load`, `load_fight` and `load_fight_seated` take the rules. The game binary's `--lifted` run passes those of the match configuration it loaded. The test that held every fix off now checks three things: each preset reaches the lifted engine as the same preset, a fix changed away from its preset comes through, and it makes the match Custom.
  - The data check and the headless tests pass every fix off, as they did.

## Checks

- With the fair CPU on, the layer counts the frames of P1's jab. With every fix off it counts none (`decomp/crates/sf-engine/tests/hit_round_cpu_rules.rs`). The fixes' copied tests pass: `damage_timer_and_ai_fixes`, with its one field renamed, and `rules_layer`.
- Four Ryu-against-Ken situations show two of the rules side by side, and every one plays the same on both engines:
  - **No fireball slowdown:** Ryu's three Hadokens knock Ken out at 241, against 393 with every fix off. CT7a's situation shows the same under Classic Competitive, at 237.
  - **The real-second timer:** a round with no hit runs out of time in a draw at 1899 with every fix off. With the real-second timer, and under Classic Competitive, it is still running at 2400.
- The host's lifted tests pass with the rules passed in (`lifted_session`, `lifted_rollback`, `lifted_art`).
- The copied proof passes with every fix off.

## Not done

- **The fair CPU and its reaction delay are not shown side by side.** The side-by-side harness plays versus only: it starts both engines with two players, Ryu against Ken. The lifted engine can start a one-player fight, so a situation against the CPU needs the harness to start one on both engines. The copied paired tests cover these two rules.
- **Chip death is not shown side by side.** No preset turns it on, and it acts only with the balanced roster, which only Definitive Overhaul and Custom set. Under the balanced roster a guarded special takes 1 point (`entry_damage`). So a knockout by chip needs the guarding fighter brought to exactly 1 point first, which no situation scripts. The copied paired tests cover it.
- **A tied match's deciding round is not shown side by side.** It needs three drawn rounds, about 18,000 frames under the real-second timer, which no situation scripts. The copied paired tests cover it.
- **The host passes the match's rules once, at load.** The `--lifted` run has no settings menu, so a rule changed there is not passed to a running game. The cabinet's difficulty and round time are its switches, not the match's rules, and the host does not pass them.
- **The inventory's lines are not ticked.** The inventory ticks a line once the lifted game has it, checked at cut-over.
- **The balanced roster is not a rule yet.** It still checks itself in the routines, but the host now passes it as the match's configuration sets it.
