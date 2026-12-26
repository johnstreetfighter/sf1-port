# The recovery buffer between rounds

DF9 (#451, spec #442). After the lifted engine was copied in, the
translation gained a clear of the recovery input buffer at the start of each
round (`747488d`, in `round_hud`, `crates/sf-engine/src/tasks.rs`). The
lifted engine has no such clear. This note says which is right against the
original program.

## What the original does

The original has no recovery buffer. In 1987 a button is held in two
places: the four button latches the vblank keeps, and each player's punch
and kick strengths at the start of the player structure (`+0` and `+1`).
The input handler's tail (`0x4050c`) drops the strengths while the fighter
is in an attack, so a press made in an attack is lost. One made while he is
hit is kept and comes out once he is free.

Between rounds, the round's fight begins at **`0x3ea3e..0x3ea66`** (the
lifted engine's `flow::round::begin`). Before the first frame of the fight
it:

- clears the four button latches through **`0x3b6c6..0x3b72a`**
  (`inputs::buttons::reset_latches`);
- clears both players' punch and kick strengths.

So nothing pressed before a round reaches its fight. The round's set-up
before it (`0x3e78c..0x3e81c`, the HUD and the fighters' starting moves)
does not touch them.

## How it was checked

With the copied differential harness, against the original program:

- `sf-m68k-diff`'s `every_step_of_the_flow_matches` (`tests/flow.rs`) runs
  the original's flow task from every place it sleeps, the round start at
  `0x3ea3e` among them. It runs the task from 200 states built from real
  games, against the lifted engine's, and compares all of work and object
  RAM, the latches and strengths included. It passed on 2026-12-25 with the
  ROM set and sf1-decomp's recordings present, and nothing was skipped.
- `sf-m68k-diff`'s `tests/inputs.rs` checks the latch reset at `0x3b6c6` on
  its own, from 3,000 random states
  (`the_control_outputs_and_the_latch_reset_match`, passed on 2026-12-25).

## The finding

**The lifted engine matches the original, and the clear is ours.** The
recovery buffer exists only with the recovery input buffer switched on: O3
in the translation (`CoreToggles::recovery_input_buffer`), and
`OptionalFixes::recovery_input_buffer` in the lifted engine. It is off in
Faithful 1987 and in the lifted engine's default. With it off, both engines
play the original's rule, which the harness holds.

**The rule to bring across in phase 2**, through the seam that keeps the
rules layer's state, not as a 1987 fix: a press kept by the recovery buffer
is forgotten when a round begins, as the original forgets its latches and
strengths at `0x3ea3e`. The translation clears it a little earlier, in the
round's set-up (`0x3e78c`). Either place gives the same fight, because the
buffer neither ages nor fires before the fight begins.

**For sf1-decomp's maintainer**, noted from reading only, not run: in the
lifted engine the optional fix's buffer (`FixState::recovery_buffer`) is
cleared only for a fighter who is knocked out (`fighters/input.rs`), and
whenever the fix is off or its window is 0 (`fighters/options.rs`).
`keep_button` does not age a kept press while the fighter stands in a pose,
such as the winner's victory. So with the fix on, a press the winner made as
the round ended may wait out the screens between rounds and fire on the next
round's first frame. That is the case `747488d` closed in the translation. It
is a gap in the fix, not a fault against the original. No 1987 fault was
found, so nothing in `decomp/` is changed.
