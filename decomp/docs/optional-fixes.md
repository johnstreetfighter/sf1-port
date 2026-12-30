# Optional fixes

Ten of the optional fixes are sf1-port's core toggles (its tickets O3 to O6), copied with the engine; `true_combos`, `cancels` and `throws` are three more of them, brought in later (#509, #510, #513); the last three below are this project's own (#63). Each one changes a **quirk** of the 1987 game: something the arcade game does that players today often call a bug or an unfair rule. All are off by default. With all of them off, the game is the faithful 1987 game, matching MAME 0.289.

A player switches fixes on in the `[fixes]` section of the runner's config file (`sf-runner.toml`), or for one run with `--fix`:

```
sf-runner --fix positive_edge_attacks --fix recovery_input_buffer
sf-runner --fix lenient_command_trackers --fix command_tracker_window=24
sf-runner --fix balanced_roster=false
```

`--fix NAME` switches a fix on; `--fix NAME=VALUE` sets a fix (`true` or `false`) or one of its settings (a number of frames). The flags apply after the config file, so `NAME=false` switches off a fix the file has on. When any fix is on, the runner says which at start-up. A sub-fix works only with the fix it belongs to; switching it on alone is refused.

The names are the engine's own (`sf_engine::config::OptionalFixes`). The tests named under each fix run it on and off from the same inputs, and the ones marked *MAME* also check that with it off the fight matches a MAME recording. They are `#[ignore]`d because they need the `fight-moves` recordings; `tools/reference/milestone0.py` records them and runs the tests ([milestone-0 captures](reference/milestone-0-captures.md)).

## Input

### `positive_edge_attacks`

**Quirk:** a normal or special attack comes out when its button is let go, not when it is pressed, and holding a button for 255 frames saturates its counter and locks out the release.

**Fix:** attacks come out on the frame the button is pressed, and a long hold never locks anything out.

- `negative_edge_specials` (sub-fix): special moves also come out on the release, as well as on the press.

Tests: `match_config_and_input_fixes`: `positive_edge_attacks_paired_differential_normal_and_255_frame_hold`, `positive_edge_and_negative_edge_specials_sub_fix_paired_differential` (MAME).

### `recovery_input_buffer`

**Quirk:** an attack pressed while the fighter is still in its own attack is thrown away. One pressed after being hit is not: the game keeps it, however early it was, and it comes out on the first frame the fighter can act (`sf-blocks-06` shows both on the original). By the same rule it is kept through the recovery from a guarded special; other guards have none, and a guarding fighter can attack at once.

**Fix:** a normal or special attack pressed in the last few frames of the fighter's own attack is kept, and comes out on the first frame it can act. The same few frames then hold after a hit and a guarded special too, where the original keeps a press from any frame. (`positive_edge_attacks` alone loses those presses; with this fix as well, the last few frames' are kept.)

- `recovery_buffer_window`: those last frames, 0 to 30 (default 4).

Tests: `match_config_and_input_fixes`: `recovery_input_buffer_paired_differential_across_attack_hitstun_and_blockstun` (MAME).

### `lenient_command_trackers`

**Quirk:** the Hadoken, Shoryuken and Tatsumaki motions must be finished within 18 frames (a slower motion gives a plain punch or kick), a finished motion is forgotten on the first frame its last direction is let go, and the Shoryuken accepts no shortcut.

**Fix:** a longer motion window, a grace period after letting go of the last direction, and the Shoryuken shortcuts down-forward, down, down-forward and down-forward, down-back, down-forward.

- `command_tracker_window`: the motion window, 1 to 60 frames (default 28).
- `command_release_grace`: the grace period, 0 to 30 frames (default 8).

Tests: `command_walk_and_jump_fixes`: `lenient_command_trackers_paired_differential_motion_window_release_grace_and_dp_shortcuts` (MAME).

## Movement

### `interruptible_walk_cycle`

**Quirk:** on the walk cycle's gated frames, special moves, attacks, blocks, crouches and jumps cannot start: a button waits up to 9 frames for the walk to let go, and a direction held for less is missed; and the first frame of a back walk shifts the fighter 16 pixels backward, so a point-blank back + kick misses.

**Fix:** any walk frame can be interrupted at once, and there is no 16-pixel shift.

Tests: `command_walk_and_jump_fixes`: `interruptible_walk_cycle_paired_differential_walk_gate_and_back_walk_shift` (MAME).

### `anytime_jump_attacks`

**Quirk:** a jump attack can only be started in a narrow window around the top of the jump.

**Fix:** neutral and directional jump attacks can be started rising, at the top or falling, up to 4 frames before landing.

- `fast_prejump_crouch` (sub-fix): the crouch before a jump takes 4 frames instead of 9.

Tests: `command_walk_and_jump_fixes`: `anytime_jump_attacks_paired_differential_ascent_apex_descent_and_prejump` (MAME).

## Defence

### `standard_high_low_block`

**Quirk:** guarding is unreliable. Holding back against a low attack walks backward instead of guarding; holding down-back against a standing attack stays crouched and is hit; holding down-back against a jumping attack enters crouching guard and is hit anyway (the `blocks-05` recording shows this); once a fireball's thrower recovers, holding back no longer guards against the fireball still in flight; Retsu's low kick hits through crouching guard; and Lee, Birdie and Adon lose part of their hurtbox while guarding, so clean hits on them miss (the "omniblock"). A guard with the stick to the left also forgets the special motions made, where one to the right keeps them: a fighter that faces left can guard and answer with a Tatsumaki, and one that faces right gets a plain kick. It goes by the side, not by the player.

**Fix:** back always gives standing guard and down-back crouching guard, the same on both sides. Standing guard stops standing and jumping attacks and is hit by low ones; crouching guard stops low and standing attacks and is hit by jumping ones; both work against a fireball in flight. Lee, Birdie and Adon keep their full hurtboxes while guarding.

Tests: `blocking_and_shoto_symmetry_fixes`: `standard_high_low_block_paired_differential_standing_crouching_and_jump_guards`, `lee_birdie_and_adon_omniblock_hurtbox_fix_paired_differential` (MAME).

## Balance

### `balanced_roster`

**Quirk:** the 1987 numbers are uneven. The Shoryuken cannot be blocked, hits a guarding opponent, and can hit several times at point-blank range; both shotos stay invulnerable while it falls and lands, but Ken's lacks Ryu's first-frame invulnerability. Ken is slower than Ryu elsewhere too: his standing medium kick takes 50 frames to Ryu's 45, and his Hadoken recovers 12 frames later. When both the Hadoken and Tatsumaki motions are done, one of the game's two input routines (`input_left`) turns forward + punch into a Tatsumaki where the other gives a Hadoken. Out of a 48-point life bar, the Hadoken, Shoryuken and Tatsumaki do 20 points a hit and Sagat's Tiger Shot 30. Chip damage on a blocked special depends on the stage: 8 points on the first two, 4 on the next two, none in Thailand.

**Fix:** a tuning layer that evens out the fighters with numbers only. The Shoryuken can be blocked, hits once, gives Ken the first-frame invulnerability and is open to a hit while falling and landing; Ryu and Ken share frame data; forward + punch gives a Hadoken in both input routines. The Hadoken and Tatsumaki do 9 points, the Shoryuken and Tiger Shot 10, and the CPU's heavy melee hits at most 12. Chip damage is 1 point on every stage, and a chip leaves the defender at least one point.

- `chip_death` (sub-fix): chip damage can knock out.

Tests: `blocking_and_shoto_symmetry_fixes`: `balanced_roster_symmetric_shotos_and_blockable_dp_paired_differential` (MAME); `damage_timer_and_ai_fixes`: `balanced_roster_damage_and_chip_paired_differential` (MAME, including `chip_death` at one point).

### `disable_fireball_slowdown`

**Quirk:** an unblocked fireball that hits puts the whole game into slow motion for a while, even when it does not end the round.

**Fix:** no slow motion for a fireball that does not end the round; the winning knockout keeps it.

Tests: `damage_timer_and_ai_fixes`: `disable_fireball_slowdown_paired_differential` (MAME).

### `true_combos`

**Quirk:** a hit reaction cannot be hit. It runs its whole stream, invulnerable, so no attack can follow while it lasts, and a guard has no blockstun: a guarded attack holds nobody.

**Fix:** a hit reaction can be hit for the attack's hitstun, from each fighter's stun table, and then ends; a guarded attack holds a person's guard for its blockstun. Combos that follow a hit within its hitstun connect. This fix comes from sf1-port, not from the original.

Tests: `true_combos` (on the engine), and sf1-port's side-by-side situations.

### `cancels`

**Quirk:** a button pressed in an attack is lost, so nothing starts until the move ends, though the special's motion can be made during it.

**Fix:** when a light normal, a standing medium punch or a crouching medium connects, hit or guarded, it opens a window of 12 frames in which a special's command cuts the normal short. A whiff opens nothing, and a normal never chains into a normal. The window of each move is in the fighter's data. This fix comes from sf1-port, not from the original.

Tests: `cancels` (on the engine), and sf1-port's side-by-side situations.

### `throws`

**Quirk:** the 1987 game has no throws: forward or back with a heavy punch or kick is the heavy attack, however close the opponent is.

**Fix:** forward or back with a heavy punch or kick within 48 pixels of an opponent who can be thrown throws him. In the first 7 frames he can tech it with the same press, and both are pushed apart unhurt. Otherwise he is slammed down for 6, which can end the round, and for 13 frames after he gets up he cannot be thrown. Each fighter's throw is in his data. Out of range, the heavy attack comes out as in 1987. This fix comes from sf1-port, not from the original.

Tests: `throws` (on the engine), and sf1-port's side-by-side situations.

## Rounds and the CPU

### `real_second_timer_and_draws`

**Quirk:** the round timer ticks every 19 frames, about three times a second, and a match tied at one round each that ends round 3 in a draw is a game over for both players.

**Fix:** the timer ticks every 60 frames, once a real second, and that tie goes to a sudden-death decider round with both fighters at full health.

Tests: `damage_timer_and_ai_fixes`: `real_second_timer_and_draws_paired_differential` (MAME).

### `fair_cpu_and_sagat_scaling`

**Quirk:** the CPU reads the player's attack on the frame it starts and reacts at once; one of Retsu's kicks hits through crouching guard; and Sagat plays the same at all four difficulty settings.

**Fix:** the CPU reacts only once the attack has been visible for a few frames, Retsu's kick can be blocked, and Sagat and Adon get harder with each difficulty setting.

- `cpu_reaction_delay`: the CPU's wait, 0 to 30 frames (default 8).

Tests: `damage_timer_and_ai_fixes`: `fair_cpu_and_sagat_scaling_paired_differential` (MAME).

### `knockout_before_time_over`

**Quirk:** on the last tick of TIME the game looks at the clock before the fighters, so a knock-out in that frame is shown as TIME OVER. The winner is the same, as the one knocked out has no health left.

**Fix:** it is a knock-out, or a double one.

Tests: `damage_timer_and_ai_fixes`: `knockout_before_time_over_paired_differential`.

### `aimed_shurikens`

**Quirk:** Geki has three shurikens, a steep one, a flatter one and the flattest, and two distances to choose by (88 and 132 pixels). The comparison is the wrong way round: he throws the steepest from afar, where it often comes down short, the flattest from near, and never the second.

**Fix:** the steepest is for near, the second for between, the flattest for afar. This makes him harder: in 240 random games the share of throws that reached the opponent went from 51% to 85% beyond 176 pixels, and from 69% to 85% in all. (Near his end he throws all three at once, as before.)

Tests: `damage_timer_and_ai_fixes`: `aimed_shurikens_paired_differential`.

## Bonus stages

### `bonus_blocks_pay_in_full`

**Quirk:** the two stages of blocks show the points won at their end, up to 5,000 in the first and 8,000 in the second, but the player's score gets only one stack's 3,000. (The two stages of power and timing pay what they show.)

**Fix:** the score gets all the points shown.

Tests: `bonus_stage1`: `bonus_blocks_pay_in_full_paired_differential`.

## Quirks without a fix

The lift found more quirks than these fixes change. [Quirks](quirks.md) lists them, for the owner to choose new fixes from.

## All off

With every fix off the game is the 1987 game. Every scenario comparison against MAME runs with the fixes off, as the engine's default. Four tests also check it directly: `faithful_1987_preset_preserves_zero_mame_diffs`, `faithful_1987_preset_preserves_exact_mame_parity_on_specials_walk_and_jump_baselines`, `faithful_1987_preset_preserves_bit_exact_blocking_and_specials_baselines` and `faithful_1987_parity_zero_regression_for_o6` compare a fight with every fix off against the MAME recordings. In the runner, `the_game_plays_with_the_fixes_it_was_given` checks that a game started with every fix off steps exactly like the engine's own power-on machine.

## Adding a fix

A quirk found later becomes a fix the same way: a switch in `OptionalFixes`, off by default and checked where the engine's code takes the 1987 path; an entry in the runner's `fixes` list and its config file; a test that runs it on and off; and a section here naming the quirk.
