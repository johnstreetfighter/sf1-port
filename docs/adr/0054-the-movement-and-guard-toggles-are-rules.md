---
status: accepted (CT7c, #507); the host passes the match's rules since ADR-0055; the jump rule takes the bank's given fighters since ADR-0064 (CT10c, #518)
---

# The movement and guard toggles are rules

CT7c brings four of the translation's toggles into the rules layer (ADR-0042):
- walk cancel (`interruptible_walk_cycle`);
- anytime jump attacks (`anytime_jump_attacks`);
- the fast crouch before a jump (`fast_prejump_crouch`);
- the standard high and low block (`standard_high_low_block`).

On the lifted engine they were sf1-decomp's optional fixes, checked inside the 1987 routines: a move's start, a frame's load, the run of a move, the input handler's walk and guard, and the hits' guard.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The rules are modules of the layer.**
  - `rules::walk_cancel` lets a walk be left on any frame, and starts Ryu's and Ken's walk back where he stands.
  - `rules::jump_attacks` begins Ryu's or Ken's jump attack anywhere in the jump, and sends it the rest of the jump's way. With both options on, it shortens his crouch before a jump. Since ADR-0064 it does the same for a fighter given as the bank builds him, along the bank's arc to his own landing.
  - `rules::high_low_block` makes the guard height-true, for P1 and P2 alike. It also keeps Lee's, Birdie's and Adon's standing boxes in their guard, and lets a shuriken be guarded.

  Their code moved from `fighters/options.rs`, `fighters/frame_options.rs`, `fighters/input.rs`, `fighters/moves.rs` and `hits/options.rs` with its logic unchanged. One order changed and does not matter: the fast crouch is now set before the balanced roster's holds, which never touch a jump.
- **Their state is the layer's.** The way an early or late jump attack still has to go (`air_corrections`) leaves `FixState` (now `FixState.v5`) for `RulesState` (now `RulesState.v3`). It is saved and hashed (the hash test changes it). It is dropped when the match's rules are set with the rule off, and cleared as the fighter's way through the air ends, as before. The other three rules keep no state.
- **The 1987 routines call named points.** Where a routine checked one of these fixes, it now calls:
  - **a move begins** (`rules_move_begins`);
  - **a frame of a move is loaded** (`rules_frame_loads`);
  - **a frame of the move runs** (`rules_move_runs`), in place of the original if a rule ran it;
  - **the fighter has moved for the frame** (`rules_fighter_moved`);
  - **his way through the air ends** (`rules_flight_ends`), as he lands, is hit, or his move ends or another begins;
  - **a move ends** (`rules_move_ends`);
  - **whether he may leave his walk** (`rules_walk_may_end`);
  - **he guards from his walk** (`rules_guard_from_walk`): whether his commands and buttons are kept;
  - **whether the other's attack is one to guard from** (`rules_attacked_from`), **whether a rule's guard stops it** (`rules_guard_stops`), **whether he guards against the CPU's** (`rules_guards_against_cpu`), and **whether he guards a shuriken** (`rules_guards_shuriken`). Where a guard point gives an answer (`Some`), it gives one only while its rule is on; otherwise the original's answer stands.
- **The balanced roster stays where it is.** It shares the move's start, the frame's load and the walk's guard with these rules. It is CT7d's, so for now the routines still check it themselves.

## Checks

- With anytime jump attacks on, the layer keeps a way to go for a jump attack pressed early. With every fix off it keeps none (`decomp/crates/sf-engine/tests/movement_rules.rs`). The fixes' copied tests pass unchanged: `command_walk_and_jump_fixes`, `blocking_and_shoto_symmetry_fixes` and `rules_layer`.
- Thirteen Ryu-against-Ken situations show the rules side by side, and every one plays the same on both engines:
  - **Walk cancel:** Ryu's jab pressed at frame 90 in his walk lands at 99 with attacks on the press alone, and at 93 with walk cancel. It also lands at 93 under Classic Competitive.
  - **Anytime jump attacks:** Ken's kick pressed on the way up lands at 131 with every fix off, at the jump's top. With anytime jump attacks it lands at 118, and under Classic Competitive too.
  - **The fast crouch:** Ken's kick pressed late, at 128, lands at 132 with anytime jump attacks. With the fast crouch his jump lands first, and the kick is not made; the same under Classic Competitive.
  - **The high and low block:** Ryu's stick moves from down to back as Ken's jab comes, and Ken's jab hits him at 105 with every fix off, or at 103 with attacks on the press alone. With the high and low block he guards it at 106; under Classic Competitive, at 104. Other Ryu-against-Ken plays probed showed no difference: Ken holding down-back against standing kicks, the sweep against back or down-back, jump-ins against a crouch, and Ryu's Hadoken against Ken holding back.
- The copied proof passes with every fix off.

## Not done

- The host's lifted runs still take every fix off, so the inventory's lines for these toggles stay open (#508).
