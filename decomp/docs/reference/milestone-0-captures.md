# Milestone-0 captures (ticket #15)

The copied engine (#14) checks itself against MAME 0.289 recordings of the 1987 game. This page records which recordings were made for milestone 0, how, what they unlocked, and the comparison list that the removal tickets (#16 to #20) must keep passing.

Everything is driven by [`tools/reference/milestone0.py`](../../tools/reference/milestone0.py). The recordings are large (182 GB in all), so they are made in eight batches: record a batch, run the tests it unlocks, delete it. Only the `boot-a`/`boot-b` (#2) and sound-test (#3) baselines stay on disk. `local/captures` may be a junction to a larger drive; `milestone0.py` checks free space on whichever drive it lands on.

## The milestone-0 comparison list

From `tools/reference`, with MAME 0.289 at `local/mame/mame.exe` and the ROM set at `local/roms/sf`:

```
local/.venv/Scripts/python milestone0.py all --jobs 4 --test-threads 8
```

This must pass after every removal ticket. It records, tests and cleans each batch in order and stops at the first failure, leaving that batch's recordings in place. The largest batch needs about 36 GB on top of the 30 GB floor. Here (16 hardware threads, 15 GB RAM) the batches took about 1.7 hours of recording with four recordings at once and about 45 minutes of tests; `dip_switches` alone takes 9 minutes. `python milestone0.py list` prints the batches; `record`, `test` and `clean <batch>` run one step for one batch. Logs go to `local/milestone0/`.

The list is the test binaries in the table below, run with `cargo nextest run --cargo-profile suite` against their batch (with `cargo test` until 0.37.1). The five toggle binaries also run with `--run-ignored all`, so their 21 ignored capture tests run (22 tests with the one that is not ignored). One test was left out by name until #57 (see "Known failures"). Until #18 and #19 there were six toggle binaries, with `roster_select`, and five skipped tests.

| Batch | Test binaries (`sf-engine` unless noted) | Passed |
| --- | --- | ---: |
| `boot-attract` | `power_on_boot`, `attract_from_794`, `prefight_from_1865`, `start_screen_credits`, `milestone_audit`, `task_scheduler`, `idle_scene`, `ai_tables`, `cpu_scene`; `sf-video`: `frame790`, `frame1500`, `frame2280` | 50 |
| `fight-moves` | `versus_scene`, `crouch_scene`, `jump_scene`, `jump_diagonal_scene`, `punch_scene`, `standing_attacks_scene`, `crouch_attacks_scene`, `jump_attacks_scene`, `specials_scene`, `hadoken_scene`, `ken_attacks_scene`, `retsu_reactions`, `blocks_scene`, `swap_scene`; with `--include-ignored`: `blocking_and_shoto_symmetry_fixes`, `command_walk_and_jump_fixes`, `damage_timer_and_ai_fixes`, `match_config_and_input_fixes`, `snapshots` | 47 + 20 |
| `rounds` | `round_timer`, `round_result`, `round_transition`, `round2_scene`, `cpu_follow_up`, `round_outcomes`, `one_player_breadth_scene`, `one_player_specials_scene`, `one_player_round3` | 28 |
| `match-end` | `cpu_match_win`, `game_over`, `name_entry`, `challenger`, `versus_carry`, `full_2p` | 33 |
| `arcade-1` | `match_win`, `geki`, `travel_map`, `joe`, `mike`, `lee`, `bonus_japan`, `bonus_stage1` | 43 |
| `arcade-2` | `gen`, `birdie`, `eagle`, `adon`, `sagat`, `ending`, `full_1p`, `bonus_stage2`, `bonus_stage3` | 43 |
| `dip-switches` | `dip_switches`, `fixed_fight_dips`, `fixed_fight_slow`, `freeze` | 22 |
| `flip-service` | `flip_screen`, `service_mode` | 15 |

In all: 309 tests passed in #15 (308 since #16 removed one `frame_meter_and_takeover` test, 301 since #18 and #19 removed `roster_select`'s 7, 299 since #56 removed two of the frame meter, 300 since #57 brought back the one left out, 301 since #58's scenario, 304 since #63's three fixes), 0 comparison failures, and no test in these binaries printed a "skipping" message, so every one of them ran its checks against the recordings. The tests cover **gameplay fidelity** (work and object RAM, the task scheduler, CPU decisions, round and match flow), **visual fidelity** (per-frame screen hashes, full-pixel checkpoints, video and palette RAM) and **audio fidelity** (sound-latch values and timing, the music CPU's RAM, the latch taps of the audio probes).

Per binary (passed): `power_on_boot` 7, `attract_from_794` 7, `prefight_from_1865` 4, `start_screen_credits` 11 (12 since #57), `milestone_audit` 5, `task_scheduler` 5, `idle_scene` 2, `ai_tables` 2, `cpu_scene` 3, `frame790`, `frame1500` and `frame2280` 1 each; `versus_scene` 3, `crouch_scene` 3, `jump_scene` 3, `jump_diagonal_scene` 3, `punch_scene` 3, `standing_attacks_scene` 3, `crouch_attacks_scene` 3, `jump_attacks_scene` 3, `specials_scene` 3, `hadoken_scene` 3, `ken_attacks_scene` 5, `retsu_reactions` 4, `blocks_scene` 3, `swap_scene` 4; `blocking_and_shoto_symmetry_fixes` 5, `command_walk_and_jump_fixes` 4, `damage_timer_and_ai_fixes` 5 (7 since #63), `match_config_and_input_fixes` 5, `frame_meter_and_takeover` 4 (3 since #16), `roster_select` 7 (removed in #18 and #19); `round_timer` 2, `round_result` 2, `round_transition` 3, `round2_scene` 2, `cpu_follow_up` 2, `round_outcomes` 5, `one_player_breadth_scene` 4, `one_player_specials_scene` 4, `one_player_round3` 4; `cpu_match_win` 6, `game_over` 8, `name_entry` 7, `challenger` 4, `versus_carry` 7, `full_2p` 1; `match_win` 4, `geki` 6, `travel_map` 4, `joe` 6, `mike` 6, `lee` 5, `bonus_japan` 6, `bonus_stage1` 6 (7 since #63); `gen` 5, `birdie` 5, `eagle` 5, `adon` 5, `sagat` 5, `ending` 5, `full_1p` 1, `bonus_stage2` 6, `bonus_stage3` 6; `dip_switches` 10, `fixed_fight_dips` 3, `fixed_fight_slow` 3, `freeze` 6; `flip_screen` 3, `service_mode` 12.

The `boot-attract` batch was run twice: the first run (before `milestone0.py` passed `--no-fail-fast` and `--skip`) stopped after `start_screen_credits`' known failure, so `task_scheduler` did not run; the second run, recorded afresh with the final script, passed all 49. The other batches ran once.

### Reruns

- **#16** (netplay and replays removed): all eight batches passed again, 308 tests, 0 failed, no skip messages: `boot-attract` 49, `fight-moves` 46 + 29, `rounds` 28, `match-end` 33, `arcade-1` 43, `arcade-2` 43, `dip-switches` 22, `flip-service` 15. `local/captures` was a junction to another drive. The first six batches ran on one drive, which then failed with hardware errors while recording `dip-switches`. The kept baselines were recorded again on a third drive (D:), where `dip-switches` and `flip-service` ran. The new `boot-a`/`boot-b` pass `sf-compare` against each other, and the sound-test recordings pass all 21 `sf-audio-check` tests.
- **#17** (front end removed): all eight batches passed again on D:, with the same 308 tests and counts, 0 failed, no skip messages.
- **#18 and #19** (eras, modes and the expanded roster removed): all eight batches passed again on D:, 301 tests, 0 failed, no skip messages: `boot-attract` 49, `fight-moves` 46 + 22, `rounds` 28, `match-end` 33, `arcade-1` 43, `arcade-2` 43, `dip-switches` 22, `flip-service` 15. The 7 fewer are `roster_select`, deleted with the roster.
- **#20** (`sf-video`'s expanded art removed): all eight batches passed again on D:, with the same 301 tests and counts, 0 failed, no skip messages. `boot-attract`'s 49 include `sf-video`'s three golden frames.
- **#21** (the milestone-0 check, with file I/O moved to `sf-scenario`): all eight batches passed again on fresh recordings on D:, the same 301 tests, 0 failed, no skip messages, in 8,577 s.
- **#47** (the inputs' state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. One test failed first, `frame_meter_and_takeover`'s eight cell colours: it compared the machine's RAM projection with the bytes left in a snapshot's work RAM, where the moved state is dead. It now compares two projections, and `fight-moves` and the batches after it ran again from the start.
- **#48** (the scheduler's state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. `start_screen_credits`' AI-table test failed first on one fixture step: its helper wrote the difficulty's byte raw, where the state no longer is; it now goes through `poke`. The same tests then passed.
- **#49** (the game's, the round's and the ranking's state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#50** (the players' state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. One test failed first, `challenger`'s check of the buy-in: it makes a one-player recording player 2's own game by its mode alone, which left player 2 in a fight without a fighter. It now gives player 2 the one player 1 has, and `match-end` and the batches after it ran again from the start.
- **#51** (the effects' state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. Three toggle tests failed first: they set up an effect by its bytes in the object RAM. They now write it through the types, and all eight batches ran again from the start.
- **#52** (the fighters' state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#53** (the CPU's tables in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#54** (the bonus stages' and the service mode's state in types): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#55** (no RAM left in the game's code): all eight batches passed again on the kept recordings (D:), the same 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#56** (the diagnostic overlay removed): all eight batches passed again on the kept recordings (D:), 299 tests and `state_round_trip` once a batch, 0 failed, no skip messages. The 2 fewer are the frame meter's, deleted with it; `fight-moves` is 46 + 20.
- **#57** (comments and documents that are this project's): all eight batches passed again on the kept recordings (D:), 300 tests and `state_round_trip` once a batch, 0 failed, no skip messages. The one more is the country select test that was left out; `boot-attract` is 50.
- **#58** (the known quirks marked): all eight batches passed again on the kept recordings (D:), 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. The one more is `blocks_scene`'s sf-blocks-06 test; its two recordings (`blocks-06`) were made.
- **#59** (the optional fixes' code lifted): all eight batches passed again on the kept recordings (D:), 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#60** (the last numbers and addresses into types): all eight batches passed again on the kept recordings (D:), 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages. Three negative controls now make their fault in the running game, not in the ROM.
- **#61** (the clock costs and the music program's flow named): all eight batches passed again on the kept recordings (D:), 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#62** (test code out of the products): all eight batches passed again on the kept recordings (D:), 301 tests and `state_round_trip` once a batch, 0 failed, no skip messages.
- **#63** (three more optional fixes): all eight batches passed again on the kept recordings (D:), 304 tests and `state_round_trip` once a batch, 0 failed, no skip messages. The three new tests run the new fixes on and off.
- **#66** (our own YM2151 in place of ymfm): all eight batches passed again on the kept recordings (D:), 304 tests and `state_round_trip` once a batch, 0 failed, no skip messages.

### The ignored capture tests

The 27 tests that #14 ignored (26 since #16 removed `frame_meter_and_takeover`'s replay-takeover test, 21 since #18 and #19 removed `roster_select`'s five, 19 since #56 removed two of the frame meter; the one left there is `snapshots`' now) for missing recordings stay `#[ignore]`, because the recordings are deleted after their batch and a normal `cargo test` would fail on them. Their reason now reads `needs MAME captures <names>; run via tools/reference/milestone0.py`. Under `--include-ignored` with the `fight-moves` batch present, all 21 pass: `blocking_and_shoto_symmetry_fixes` (5), `command_walk_and_jump_fixes` (4), `damage_timer_and_ai_fixes` (5), `frame_meter_and_takeover` (3) and `match_config_and_input_fixes` (4).

### Known failures

None is left out since #57. Until then `milestone0.py` left out one test by name, `start_screen_credits::two_country_select_timeout_and_usa_button_and_opponent_arrays_match_reference`: it passed its comparisons, then read two documents of sf1-port's that were not copied. Those last checks, of a document's wording, are gone. Until #18 and #19, four `roster_select` tests that opened sf1-port's art pack were left out too.

### For the removal tickets (#16 to #20)

A removal ticket that deletes a test binary listed in `BATCHES` (as #18 and #19 did with `roster_select`) removes it from `BATCHES` in the same commit; otherwise `milestone0.py all` stops on the missing binary. Recordings that no remaining test reads can be dropped from their batch then too.

## Recording commands

Every `-run-a`/`-run-b` recording is the scenario run twice with the runner, as sf1-port recorded them (sf1-port `0414fe9`, `docs/reference/mame-baseline.md` and the per-topic documents in `docs/reference/`):

```
local/.venv/Scripts/python run_scenario.py scenarios/<scenario>.json --out local/captures/<name>-run-a
```

The scenario is `sf_<name with - as _>.json`, except `fight` (`sf_fixed_fight_01.json`), `fight-audit` (`sf_fixed_fight_audit_01.json`), `move` (`sf_move_01.json`), `idle` (`sf_idle_scene_01.json`), `crouch` (`sf_crouch_01.json`), `round2` (`sf_round2_01.json`), `round-end` (`sf_round_end_01.json`) and `round-transition` (`sf_round_transition_01.json`). The four other recordings:

| Recording | Command | Source |
| --- | --- | --- |
| `music-03-audio-a` | `run_audio_probe.py scenarios/sf_music_03.json --out local/captures/music-03-audio-a --hook-window 7185 7395` | sf1-port `docs/reference/music-stops.md`, window D |
| `fight-audio-a` | `run_audio_probe.py scenarios/sf_fixed_fight_01.json --out local/captures/fight-audio-a --hook-window 4740 4840` | sf1-port `docs/reference/fight-samples.md` |
| `freeze-audio-probe` | `run_audio_probe.py scenarios/sf_freeze_01.json --out local/captures/freeze-audio-probe --no-wav` | Not documented in sf1-port. `freeze.rs` reads only the latch taps at frame 2561, which every audio-probe run writes. |
| `prefight-no1900-probe` | `run_scenario.py` on `sf_prefight_01.json` with the frame-1900 `start1` press removed (`milestone0.py` writes the derived scenario to `local/milestone0/scenarios/`) | sf1-port `docs/reference/prefight.md` |

`milestone0.py` records up to `--jobs` recordings at once; the per-recording times below are wall times with four at once.

## How the set was chosen

The engine's tests name 264 distinct recordings (262 before `blocks-06`, #58; counting each run; the ticket's estimate of 194 counted scenarios, not runs). `CAPTURES` also defines `fight-run-b` and `round2-run-b`, which no batch records. Every one of them that a 1987-game test reads is recorded, because batching keeps the disk use low enough: covering everything costs time, not disk. The batches group the test binaries by the recordings they share, so each binary has all of its recordings at once:

- `boot-attract`: power-on, the attract loop, title, credit and country-select screens, the pre-fight screens, and the fixed-fight and CPU-fight baselines most other tests start from.
- `fight-moves`: the versus scenes from the checkpoint-2450 fixture (walking, crouching, jumping, every normal, the specials, Ken, Retsu's reactions, blocking, the slot swap), and the recordings the 21 ignored optional-fix tests name. The optional fixes stay in the copy, off, for #7; these tests show the game staying faithful with them off.
- `rounds`: round ends, the timer, round transitions, round 2, KO, double KO, time over and draws, and the one-player fights.
- `match-end`: match end, continue, game over, name entry, a challenger joining, versus carry-over and the full two-player game.
- `arcade-1` and `arcade-2`: arcade progression `win-01` to `win-10` (Retsu to Sagat), the four bonus stages, the travel map, the ending and the full one-player game.
- `dip-switches` and `flip-service`: the DIP switches, freeze, flip screen and service mode, which are part of the 1987 program.

Left out, because they test expanded content that #16 to #20 delete: the `diagnostic_overlay` (sf1-port O1; deleted in #56) and `vs_busts` (FE5, the portrait select) binaries. Every recording they read is in a batch above, but they are not run. They still print "skipping" in a normal test run, as does every binary in the list above, because the recordings are deleted afterwards. No 1987-game test was left without its recordings.

## Disk

- Peak use of `local/captures`: 38.7 GB (`dip-switches` batch, including the 3.4 GB kept baselines), under the 60 GB budget. The other batches peaked at 11 to 34 GB.
- Lowest free space on C: about 63 GB, above the 30 GB floor. The tests' own native captures go to the temp folder and are removed by the tests.
- Before each recording `milestone0.py` estimates, from the scenario's frame and checkpoint counts, whether free space would stay above 30 GB and the captures folder under 60 GB (it measures the folder once per batch and adds each recording's estimated, then actual, size), and stops otherwise.
- Afterwards only `boot-a`, `boot-b` and the eight sound-test recordings remain in the captures folder.
- With `--keep` (since 0.25.0), a cleaned batch's recordings move to a folder beside the captures folder's real path (`<name>-kept`, about 182 GB for all eight batches) instead of being deleted, and the next `record` or `all` takes them back. The recordings are MAME's alone, so a change to the Rust code doesn't need them made again. Beside each one is its key, `<recording>.key`, a hash of its scenario, the capture scripts, its arguments and the MAME program; it is recorded again when that no longer matches. Delete the folder to get the space back.

## Each recording

"Read by" lists the test files that open the recording (all of them, including the two expanded binaries that are not run). Sizes are as written; seconds are wall time with four recordings at once.

### Batch `boot-attract`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `boot-01-run-a` | `sf_boot_01.json` | run_scenario.py | attract_from_794, power_on_boot | 312 | 29 |
| `boot-01-run-b` | `sf_boot_01.json` | run_scenario.py | power_on_boot | 312 | 30 |
| `attract-01-run-a` | `sf_attract_01.json` | run_scenario.py | attract_from_794, power_on_boot | 451 | 43 |
| `attract-01-run-b` | `sf_attract_01.json` | run_scenario.py | attract_from_794 | 451 | 46 |
| `attract-demo-01-run-a` | `sf_attract_demo_01.json` | run_scenario.py | attract_from_794 | 1206 | 116 |
| `attract-demo-01-run-b` | `sf_attract_demo_01.json` | run_scenario.py | attract_from_794 | 1206 | 119 |
| `attract-demosound-off-01-run-a` | `sf_attract_demosound_off_01.json` | run_scenario.py | attract_from_794 | 451 | 43 |
| `attract-demosound-off-01-run-b` | `sf_attract_demosound_off_01.json` | run_scenario.py | attract_from_794 | 451 | 45 |
| `attract-music-off-01-run-a` | `sf_attract_music_off_01.json` | run_scenario.py | attract_from_794 | 451 | 44 |
| `attract-music-off-01-run-b` | `sf_attract_music_off_01.json` | run_scenario.py | attract_from_794 | 451 | 44 |
| `fight-audit-run-a` | `sf_fixed_fight_audit_01.json` | run_scenario.py | cpu_match_win, flip_screen, milestone_audit, power_on_boot, prefight_from_1865 | 1110 | 110 |
| `fight-audit-run-b` | `sf_fixed_fight_audit_01.json` | run_scenario.py | milestone_audit | 1110 | 108 |
| `cpu-01-run-a` | `sf_cpu_01.json` | run_scenario.py | ai_tables, blocking_and_shoto_symmetry_fixes, challenger, cpu_match_win, cpu_scene, damage_timer_and_ai_fixes, game_over, milestone_audit, name_entry, one_player_breadth_scene, one_player_round3, one_player_specials_scene, power_on_boot, prefight_from_1865, start_screen_credits, task_scheduler | 19 | 7 |
| `cpu-01-run-b` | `sf_cpu_01.json` | run_scenario.py | cpu_scene | 19 | 7 |
| `fixed-fight-power-on-01-run-a` | `sf_fixed_fight_power_on_01.json` | run_scenario.py | power_on_boot | 953 | 87 |
| `fixed-fight-power-on-01-run-b` | `sf_fixed_fight_power_on_01.json` | run_scenario.py | power_on_boot | 953 | 87 |
| `rng-inputs-01-run-a` | `sf_rng_inputs_01.json` | run_scenario.py | power_on_boot | 1172 | 109 |
| `rng-inputs-01-run-b` | `sf_rng_inputs_01.json` | run_scenario.py | power_on_boot | 1172 | 111 |
| `prefight-01-run-a` | `sf_prefight_01.json` | run_scenario.py | prefight_from_1865, task_scheduler, vs_busts | 215 | 26 |
| `prefight-01-run-b` | `sf_prefight_01.json` | run_scenario.py | prefight_from_1865 | 215 | 23 |
| `coinage-01-run-a` | `sf_coinage_01.json` | run_scenario.py | dip_switches, start_screen_credits | 435 | 42 |
| `coinage-01-run-b` | `sf_coinage_01.json` | run_scenario.py | dip_switches, start_screen_credits | 435 | 42 |
| `credit-select-01-run-a` | `sf_credit_select_01.json` | run_scenario.py | start_screen_credits | 169 | 20 |
| `credit-select-01-run-b` | `sf_credit_select_01.json` | run_scenario.py | start_screen_credits | 169 | 20 |
| `credits-01-run-a` | `sf_credits_01.json` | run_scenario.py | start_screen_credits | 283 | 28 |
| `credits-01-run-b` | `sf_credits_01.json` | run_scenario.py | start_screen_credits | 283 | 28 |
| `select-usa-01-run-a` | `sf_select_usa_01.json` | run_scenario.py | start_screen_credits | 91 | 11 |
| `select-usa-01-run-b` | `sf_select_usa_01.json` | run_scenario.py | start_screen_credits | 91 | 13 |
| `select4-01-run-a` | `sf_select4_01.json` | run_scenario.py | dip_switches, start_screen_credits | 131 | 17 |
| `select4-01-run-b` | `sf_select4_01.json` | run_scenario.py | start_screen_credits | 131 | 17 |
| `select4-02-run-a` | `sf_select4_02.json` | run_scenario.py | start_screen_credits | 71 | 11 |
| `select4-02-run-b` | `sf_select4_02.json` | run_scenario.py | start_screen_credits | 71 | 10 |
| `start-2p-01-run-a` | `sf_start_2p_01.json` | run_scenario.py | start_screen_credits, vs_busts | 400 | 39 |
| `start-2p-01-run-b` | `sf_start_2p_01.json` | run_scenario.py | start_screen_credits | 400 | 41 |
| `idle-run-a` | `sf_idle_scene_01.json` | run_scenario.py | idle_scene, task_scheduler | 46 | 10 |
| `idle-run-b` | `sf_idle_scene_01.json` | run_scenario.py | idle_scene | 46 | 10 |
| `fight-run-a` | `sf_fixed_fight_01.json` | run_scenario.py | attract_from_794, flip_screen, game_over, milestone_audit, power_on_boot, prefight_from_1865, sf-video frame790/1500/2280, start_screen_credits, task_scheduler | 6 | 12 |
| `move-run-a` | `sf_move_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, command_walk_and_jump_fixes, damage_timer_and_ai_fixes, ken_attacks_scene, match_config_and_input_fixes, snapshots, start_screen_credits, task_scheduler, versus_scene | 378 | 42 |
| `round2-run-a` | `sf_round2_01.json` | run_scenario.py | round_timer, swap_scene, task_scheduler | 85 | 17 |
| `music-03-audio-a` | `sf_music_03.json` | run_audio_probe.py --hook-window 7185 7395 | attract_from_794, cpu_match_win | 163 | 41 |
| `fight-audio-a` | `sf_fixed_fight_01.json` | run_audio_probe.py --hook-window 4740 4840 | milestone_audit | 49 | 19 |
| `prefight-no1900-probe` | `sf_prefight_01.json` | run_scenario.py (derived: no start1 at 1900) | prefight_from_1865 | 215 | 24 |
| **total** | | | | **16.8 GB** | **29 min** |

### Batch `fight-moves`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `move-run-a` | `sf_move_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, command_walk_and_jump_fixes, damage_timer_and_ai_fixes, ken_attacks_scene, match_config_and_input_fixes, snapshots, start_screen_credits, task_scheduler, versus_scene | 378 | 41 |
| `move-run-b` | `sf_move_01.json` | run_scenario.py | versus_scene | 378 | 40 |
| `crouch-run-a` | `sf_crouch_01.json` | run_scenario.py | crouch_scene | 399 | 42 |
| `crouch-run-b` | `sf_crouch_01.json` | run_scenario.py | crouch_scene | 399 | 42 |
| `jump-01-run-a` | `sf_jump_01.json` | run_scenario.py | command_walk_and_jump_fixes, jump_scene | 231 | 27 |
| `jump-01-run-b` | `sf_jump_01.json` | run_scenario.py | jump_scene | 231 | 26 |
| `jump-02-run-a` | `sf_jump_02.json` | run_scenario.py | jump_diagonal_scene | 315 | 34 |
| `jump-02-run-b` | `sf_jump_02.json` | run_scenario.py | jump_diagonal_scene | 315 | 34 |
| `punch-01-run-a` | `sf_punch_01.json` | run_scenario.py | match_config_and_input_fixes, punch_scene | 399 | 42 |
| `punch-01-run-b` | `sf_punch_01.json` | run_scenario.py | punch_scene | 399 | 41 |
| `swap-01-run-a` | `sf_swap_01.json` | run_scenario.py | swap_scene | 210 | 25 |
| `swap-01-run-b` | `sf_swap_01.json` | run_scenario.py | swap_scene | 210 | 25 |
| `normals-01-run-a` | `sf_normals_01.json` | run_scenario.py | standing_attacks_scene | 384 | 39 |
| `normals-01-run-b` | `sf_normals_01.json` | run_scenario.py | standing_attacks_scene | 384 | 40 |
| `normals-02-run-a` | `sf_normals_02.json` | run_scenario.py | standing_attacks_scene | 275 | 30 |
| `normals-02-run-b` | `sf_normals_02.json` | run_scenario.py | standing_attacks_scene | 275 | 32 |
| `normals-03-run-a` | `sf_normals_03.json` | run_scenario.py | standing_attacks_scene | 376 | 38 |
| `normals-03-run-b` | `sf_normals_03.json` | run_scenario.py | standing_attacks_scene | 376 | 38 |
| `normals-04-run-a` | `sf_normals_04.json` | run_scenario.py | command_walk_and_jump_fixes, standing_attacks_scene | 459 | 46 |
| `normals-04-run-b` | `sf_normals_04.json` | run_scenario.py | standing_attacks_scene | 459 | 47 |
| `normals-05-run-a` | `sf_normals_05.json` | run_scenario.py | standing_attacks_scene | 156 | 19 |
| `normals-05-run-b` | `sf_normals_05.json` | run_scenario.py | standing_attacks_scene | 156 | 19 |
| `crouch-attacks-01-run-a` | `sf_crouch_attacks_01.json` | run_scenario.py | crouch_attacks_scene | 472 | 47 |
| `crouch-attacks-01-run-b` | `sf_crouch_attacks_01.json` | run_scenario.py | crouch_attacks_scene | 472 | 48 |
| `crouch-attacks-02-run-a` | `sf_crouch_attacks_02.json` | run_scenario.py | crouch_attacks_scene | 472 | 49 |
| `crouch-attacks-02-run-b` | `sf_crouch_attacks_02.json` | run_scenario.py | crouch_attacks_scene | 472 | 48 |
| `crouch-attacks-03-run-a` | `sf_crouch_attacks_03.json` | run_scenario.py | crouch_attacks_scene | 472 | 47 |
| `crouch-attacks-03-run-b` | `sf_crouch_attacks_03.json` | run_scenario.py | crouch_attacks_scene | 472 | 48 |
| `crouch-attacks-04-run-a` | `sf_crouch_attacks_04.json` | run_scenario.py | crouch_attacks_scene | 374 | 38 |
| `crouch-attacks-04-run-b` | `sf_crouch_attacks_04.json` | run_scenario.py | crouch_attacks_scene | 374 | 39 |
| `crouch-attacks-05-run-a` | `sf_crouch_attacks_05.json` | run_scenario.py | crouch_attacks_scene | 206 | 23 |
| `crouch-attacks-05-run-b` | `sf_crouch_attacks_05.json` | run_scenario.py | crouch_attacks_scene | 206 | 23 |
| `jump-attacks-01-run-a` | `sf_jump_attacks_01.json` | run_scenario.py | command_walk_and_jump_fixes, jump_attacks_scene | 477 | 46 |
| `jump-attacks-01-run-b` | `sf_jump_attacks_01.json` | run_scenario.py | jump_attacks_scene | 477 | 47 |
| `jump-attacks-02-run-a` | `sf_jump_attacks_02.json` | run_scenario.py | jump_attacks_scene | 479 | 49 |
| `jump-attacks-02-run-b` | `sf_jump_attacks_02.json` | run_scenario.py | jump_attacks_scene | 479 | 49 |
| `jump-attacks-03-run-a` | `sf_jump_attacks_03.json` | run_scenario.py | jump_attacks_scene | 319 | 33 |
| `jump-attacks-03-run-b` | `sf_jump_attacks_03.json` | run_scenario.py | jump_attacks_scene | 319 | 33 |
| `jump-attacks-04-run-a` | `sf_jump_attacks_04.json` | run_scenario.py | jump_attacks_scene | 299 | 32 |
| `jump-attacks-04-run-b` | `sf_jump_attacks_04.json` | run_scenario.py | jump_attacks_scene | 299 | 33 |
| `jump-attacks-05-run-a` | `sf_jump_attacks_05.json` | run_scenario.py | jump_attacks_scene | 47 | 10 |
| `jump-attacks-05-run-b` | `sf_jump_attacks_05.json` | run_scenario.py | jump_attacks_scene | 47 | 10 |
| `jump-attacks-06-run-a` | `sf_jump_attacks_06.json` | run_scenario.py | jump_attacks_scene | 47 | 9 |
| `jump-attacks-06-run-b` | `sf_jump_attacks_06.json` | run_scenario.py | jump_attacks_scene | 47 | 10 |
| `jump-attacks-07-run-a` | `sf_jump_attacks_07.json` | run_scenario.py | jump_attacks_scene | 199 | 23 |
| `jump-attacks-07-run-b` | `sf_jump_attacks_07.json` | run_scenario.py | jump_attacks_scene | 199 | 24 |
| `specials-01-run-a` | `sf_specials_01.json` | run_scenario.py | specials_scene | 257 | 28 |
| `specials-01-run-b` | `sf_specials_01.json` | run_scenario.py | specials_scene | 257 | 28 |
| `specials-02-run-a` | `sf_specials_02.json` | run_scenario.py | command_walk_and_jump_fixes, specials_scene | 173 | 22 |
| `specials-02-run-b` | `sf_specials_02.json` | run_scenario.py | specials_scene | 173 | 22 |
| `specials-03-run-a` | `sf_specials_03.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, specials_scene | 282 | 32 |
| `specials-03-run-b` | `sf_specials_03.json` | run_scenario.py | specials_scene | 282 | 30 |
| `specials-04-run-a` | `sf_specials_04.json` | run_scenario.py | specials_scene | 114 | 16 |
| `specials-04-run-b` | `sf_specials_04.json` | run_scenario.py | specials_scene | 114 | 15 |
| `hadoken-01-run-a` | `sf_hadoken_01.json` | run_scenario.py | damage_timer_and_ai_fixes, hadoken_scene | 207 | 26 |
| `hadoken-01-run-b` | `sf_hadoken_01.json` | run_scenario.py | hadoken_scene | 207 | 26 |
| `hadoken-02-run-a` | `sf_hadoken_02.json` | run_scenario.py | hadoken_scene | 215 | 27 |
| `hadoken-02-run-b` | `sf_hadoken_02.json` | run_scenario.py | hadoken_scene | 215 | 26 |
| `hadoken-03-run-a` | `sf_hadoken_03.json` | run_scenario.py | hadoken_scene | 206 | 24 |
| `hadoken-03-run-b` | `sf_hadoken_03.json` | run_scenario.py | hadoken_scene | 206 | 24 |
| `ken-01-run-a` | `sf_ken_01.json` | run_scenario.py | ken_attacks_scene | 358 | 37 |
| `ken-01-run-b` | `sf_ken_01.json` | run_scenario.py | ken_attacks_scene | 358 | 40 |
| `ken-02-run-a` | `sf_ken_02.json` | run_scenario.py | ken_attacks_scene | 463 | 48 |
| `ken-02-run-b` | `sf_ken_02.json` | run_scenario.py | ken_attacks_scene | 463 | 49 |
| `ken-03-run-a` | `sf_ken_03.json` | run_scenario.py | ken_attacks_scene | 614 | 64 |
| `ken-03-run-b` | `sf_ken_03.json` | run_scenario.py | ken_attacks_scene | 614 | 61 |
| `ken-04-run-a` | `sf_ken_04.json` | run_scenario.py | ken_attacks_scene | 282 | 32 |
| `ken-04-run-b` | `sf_ken_04.json` | run_scenario.py | ken_attacks_scene | 282 | 31 |
| `ken-05-run-a` | `sf_ken_05.json` | run_scenario.py | ken_attacks_scene | 273 | 31 |
| `ken-05-run-b` | `sf_ken_05.json` | run_scenario.py | ken_attacks_scene | 273 | 30 |
| `retsu-01-run-a` | `sf_retsu_01.json` | run_scenario.py | retsu_reactions | 425 | 44 |
| `retsu-01-run-b` | `sf_retsu_01.json` | run_scenario.py | retsu_reactions | 425 | 45 |
| `retsu-02-run-a` | `sf_retsu_02.json` | run_scenario.py | retsu_reactions | 427 | 46 |
| `retsu-02-run-b` | `sf_retsu_02.json` | run_scenario.py | retsu_reactions | 427 | 46 |
| `blocks-01-run-a` | `sf_blocks_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, blocks_scene, round_timer | 790 | 80 |
| `blocks-01-run-b` | `sf_blocks_01.json` | run_scenario.py | blocks_scene | 790 | 79 |
| `blocks-02-run-a` | `sf_blocks_02.json` | run_scenario.py | blocks_scene | 517 | 52 |
| `blocks-02-run-b` | `sf_blocks_02.json` | run_scenario.py | blocks_scene | 517 | 52 |
| `blocks-03-run-a` | `sf_blocks_03.json` | run_scenario.py | blocks_scene | 383 | 47 |
| `blocks-03-run-b` | `sf_blocks_03.json` | run_scenario.py | blocks_scene | 383 | 42 |
| `blocks-04-run-a` | `sf_blocks_04.json` | run_scenario.py | blocks_scene | 399 | 44 |
| `blocks-04-run-b` | `sf_blocks_04.json` | run_scenario.py | blocks_scene | 399 | 43 |
| `blocks-05-run-a` | `sf_blocks_05.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, blocks_scene | 63 | 11 |
| `blocks-05-run-b` | `sf_blocks_05.json` | run_scenario.py | blocks_scene | 63 | 11 |
| `blocks-06-run-a` | `sf_blocks_06.json` | run_scenario.py | blocks_scene | 251 | 30 |
| `blocks-06-run-b` | `sf_blocks_06.json` | run_scenario.py | blocks_scene | 251 | 30 |
| `round2-run-a` | `sf_round2_01.json` | run_scenario.py | round_timer, swap_scene, task_scheduler | 85 | 16 |
| `cpu-01-run-a` | `sf_cpu_01.json` | run_scenario.py | ai_tables, blocking_and_shoto_symmetry_fixes, challenger, cpu_match_win, cpu_scene, damage_timer_and_ai_fixes, game_over, milestone_audit, name_entry, one_player_breadth_scene, one_player_round3, one_player_specials_scene, power_on_boot, prefight_from_1865, start_screen_credits, task_scheduler | 19 | 7 |
| `1p-block-01-run-a` | `sf_1p_block_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, one_player_breadth_scene | 131 | 17 |
| `1p-held-01-run-a` | `sf_1p_held_01.json` | run_scenario.py | match_config_and_input_fixes, one_player_breadth_scene | 123 | 16 |
| `doubleko-01-run-a` | `sf_doubleko_01.json` | run_scenario.py | damage_timer_and_ai_fixes, game_over, round_outcomes | 1386 | 125 |
| `round2-02-run-a` | `sf_round2_02.json` | run_scenario.py | cpu_follow_up, cpu_match_win, damage_timer_and_ai_fixes, round2_scene, round_result | 694 | 71 |
| `credits-01-run-a` | `sf_credits_01.json` | run_scenario.py | start_screen_credits | 283 | 28 |
| **total** | | | | **30.5 GB** | **55 min** |

### Batch `rounds`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `round-end-run-a` | `sf_round_end_01.json` | run_scenario.py | round_result, round_timer | 167 | 24 |
| `round-end-run-b` | `sf_round_end_01.json` | run_scenario.py | round_timer | 167 | 23 |
| `round-transition-run-a` | `sf_round_transition_01.json` | run_scenario.py | round_transition | 288 | 34 |
| `round-transition-run-b` | `sf_round_transition_01.json` | run_scenario.py | round_transition | 288 | 34 |
| `round2-02-run-a` | `sf_round2_02.json` | run_scenario.py | cpu_follow_up, cpu_match_win, damage_timer_and_ai_fixes, round2_scene, round_result | 694 | 76 |
| `round2-02-run-b` | `sf_round2_02.json` | run_scenario.py | cpu_follow_up | 694 | 76 |
| `doubleko-01-run-a` | `sf_doubleko_01.json` | run_scenario.py | damage_timer_and_ai_fixes, game_over, round_outcomes | 1386 | 137 |
| `doubleko-01-run-b` | `sf_doubleko_01.json` | run_scenario.py | round_outcomes | 1386 | 138 |
| `timeover-01-run-a` | `sf_timeover_01.json` | run_scenario.py | round_outcomes | 3276 | 327 |
| `timeover-01-run-b` | `sf_timeover_01.json` | run_scenario.py | round_outcomes | 3276 | 326 |
| `1p-block-01-run-a` | `sf_1p_block_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, one_player_breadth_scene | 131 | 18 |
| `1p-block-01-run-b` | `sf_1p_block_01.json` | run_scenario.py | one_player_breadth_scene | 131 | 18 |
| `1p-crouch-01-run-a` | `sf_1p_crouch_01.json` | run_scenario.py | one_player_breadth_scene | 350 | 39 |
| `1p-crouch-01-run-b` | `sf_1p_crouch_01.json` | run_scenario.py | one_player_breadth_scene | 350 | 39 |
| `1p-held-01-run-a` | `sf_1p_held_01.json` | run_scenario.py | match_config_and_input_fixes, one_player_breadth_scene | 123 | 16 |
| `1p-held-01-run-b` | `sf_1p_held_01.json` | run_scenario.py | one_player_breadth_scene | 123 | 17 |
| `1p-jump-01-run-a` | `sf_1p_jump_01.json` | run_scenario.py | one_player_breadth_scene | 239 | 27 |
| `1p-jump-01-run-b` | `sf_1p_jump_01.json` | run_scenario.py | one_player_breadth_scene | 239 | 28 |
| `1p-hadoken-01-run-a` | `sf_1p_hadoken_01.json` | run_scenario.py | one_player_specials_scene | 143 | 19 |
| `1p-hadoken-01-run-b` | `sf_1p_hadoken_01.json` | run_scenario.py | one_player_specials_scene | 143 | 18 |
| `1p-tatsumaki-01-run-a` | `sf_1p_tatsumaki_01.json` | run_scenario.py | one_player_specials_scene | 109 | 15 |
| `1p-tatsumaki-01-run-b` | `sf_1p_tatsumaki_01.json` | run_scenario.py | one_player_specials_scene | 109 | 15 |
| `1p-round3-01-run-a` | `sf_1p_round3_01.json` | run_scenario.py | one_player_round3 | 2174 | 222 |
| `1p-round3-01-run-b` | `sf_1p_round3_01.json` | run_scenario.py | one_player_round3 | 2174 | 220 |
| `1p-draw-01-run-a` | `sf_1p_draw_01.json` | run_scenario.py | one_player_round3 | 2156 | 208 |
| `1p-draw-01-run-b` | `sf_1p_draw_01.json` | run_scenario.py | one_player_round3 | 2156 | 204 |
| `1p-doubleko-01-run-a` | `sf_1p_doubleko_01.json` | run_scenario.py | one_player_round3 | 1631 | 157 |
| `1p-doubleko-01-run-b` | `sf_1p_doubleko_01.json` | run_scenario.py | one_player_round3 | 1631 | 157 |
| `blocks-01-run-a` | `sf_blocks_01.json` | run_scenario.py | blocking_and_shoto_symmetry_fixes, blocks_scene, round_timer | 790 | 77 |
| `round2-run-a` | `sf_round2_01.json` | run_scenario.py | round_timer, swap_scene, task_scheduler | 85 | 16 |
| `cpu-01-run-a` | `sf_cpu_01.json` | run_scenario.py | ai_tables, blocking_and_shoto_symmetry_fixes, challenger, cpu_match_win, cpu_scene, damage_timer_and_ai_fixes, game_over, milestone_audit, name_entry, one_player_breadth_scene, one_player_round3, one_player_specials_scene, power_on_boot, prefight_from_1865, start_screen_credits, task_scheduler | 19 | 7 |
| **total** | | | | **26.6 GB** | **46 min** |

### Batch `match-end`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `match-end-01-run-a` | `sf_match_end_01.json` | run_scenario.py | cpu_match_win, dip_switches, game_over | 551 | 59 |
| `match-end-01-run-b` | `sf_match_end_01.json` | run_scenario.py | cpu_match_win | 551 | 60 |
| `continue-01-run-a` | `sf_continue_01.json` | run_scenario.py | cpu_match_win | 659 | 74 |
| `continue-01-run-b` | `sf_continue_01.json` | run_scenario.py | cpu_match_win | 659 | 74 |
| `doubleko-02-run-a` | `sf_doubleko_02.json` | run_scenario.py | game_over | 177 | 30 |
| `doubleko-02-run-b` | `sf_doubleko_02.json` | run_scenario.py | game_over | 177 | 28 |
| `gameover-credit-01-run-a` | `sf_gameover_credit_01.json` | run_scenario.py | game_over | 548 | 60 |
| `gameover-credit-01-run-b` | `sf_gameover_credit_01.json` | run_scenario.py | game_over | 548 | 60 |
| `name-entry-01-run-a` | `sf_name_entry_01.json` | run_scenario.py | name_entry | 831 | 94 |
| `name-entry-01-run-b` | `sf_name_entry_01.json` | run_scenario.py | name_entry | 831 | 95 |
| `name-entry-02-run-a` | `sf_name_entry_02.json` | run_scenario.py | name_entry | 1555 | 163 |
| `name-entry-02-run-b` | `sf_name_entry_02.json` | run_scenario.py | name_entry | 1555 | 162 |
| `challenger-01-run-a` | `sf_challenger_01.json` | run_scenario.py | challenger, dip_switches | 1304 | 124 |
| `challenger-01-run-b` | `sf_challenger_01.json` | run_scenario.py | challenger | 1304 | 124 |
| `versus-carry-01-run-a` | `sf_versus_carry_01.json` | run_scenario.py | versus_carry | 1601 | 164 |
| `versus-carry-01-run-b` | `sf_versus_carry_01.json` | run_scenario.py | versus_carry | 1601 | 157 |
| `versus-carry-02-run-a` | `sf_versus_carry_02.json` | run_scenario.py | versus_carry | 2506 | 239 |
| `versus-carry-02-run-b` | `sf_versus_carry_02.json` | run_scenario.py | versus_carry | 2506 | 238 |
| `full-2p-01-run-a` | `sf_full_2p_01.json` | run_scenario.py | full_2p | 828 | 112 |
| `full-2p-01-run-b` | `sf_full_2p_01.json` | run_scenario.py | full_2p | 828 | 113 |
| `cpu-01-run-a` | `sf_cpu_01.json` | run_scenario.py | ai_tables, blocking_and_shoto_symmetry_fixes, challenger, cpu_match_win, cpu_scene, damage_timer_and_ai_fixes, game_over, milestone_audit, name_entry, one_player_breadth_scene, one_player_round3, one_player_specials_scene, power_on_boot, prefight_from_1865, start_screen_credits, task_scheduler | 19 | 7 |
| `fight-audit-run-a` | `sf_fixed_fight_audit_01.json` | run_scenario.py | cpu_match_win, flip_screen, milestone_audit, power_on_boot, prefight_from_1865 | 1110 | 104 |
| `music-03-audio-a` | `sf_music_03.json` | run_audio_probe.py --hook-window 7185 7395 | attract_from_794, cpu_match_win | 163 | 40 |
| `round2-02-run-a` | `sf_round2_02.json` | run_scenario.py | cpu_follow_up, cpu_match_win, damage_timer_and_ai_fixes, round2_scene, round_result | 694 | 70 |
| `doubleko-01-run-a` | `sf_doubleko_01.json` | run_scenario.py | damage_timer_and_ai_fixes, game_over, round_outcomes | 1386 | 127 |
| `fight-run-a` | `sf_fixed_fight_01.json` | run_scenario.py | attract_from_794, flip_screen, game_over, milestone_audit, power_on_boot, prefight_from_1865, sf-video frame790/1500/2280, start_screen_credits, task_scheduler | 6 | 11 |
| **total** | | | | **24.5 GB** | **43 min** |

### Batch `arcade-1`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `win-01-run-a` | `sf_win_01.json` | run_scenario.py | match_win, vs_busts | 1618 | 154 |
| `win-01-run-b` | `sf_win_01.json` | run_scenario.py | match_win | 1618 | 153 |
| `win-02-run-a` | `sf_win_02.json` | run_scenario.py | bonus_japan, geki, travel_map, vs_busts | 2032 | 194 |
| `win-02-run-b` | `sf_win_02.json` | run_scenario.py | bonus_japan, geki, travel_map | 2032 | 196 |
| `win-03-run-a` | `sf_win_03.json` | run_scenario.py | joe, vs_busts | 1953 | 201 |
| `win-03-run-b` | `sf_win_03.json` | run_scenario.py | joe | 1953 | 204 |
| `win-04-run-a` | `sf_win_04.json` | run_scenario.py | bonus_stage1, lee, mike, vs_busts | 2356 | 241 |
| `win-04-run-b` | `sf_win_04.json` | run_scenario.py | bonus_stage1, mike | 2356 | 251 |
| `win-05-run-a` | `sf_win_05.json` | run_scenario.py | gen, lee, vs_busts | 1205 | 156 |
| `win-05-run-b` | `sf_win_05.json` | run_scenario.py | lee | 1205 | 154 |
| `bonus-01-run-a` | `sf_bonus_01.json` | run_scenario.py | bonus_japan | 388 | 54 |
| `bonus-01-run-b` | `sf_bonus_01.json` | run_scenario.py | bonus_japan | 388 | 59 |
| `bonus-02-run-a` | `sf_bonus_02.json` | run_scenario.py | bonus_stage1 | 260 | 58 |
| `bonus-02-run-b` | `sf_bonus_02.json` | run_scenario.py | bonus_stage1 | 260 | 58 |
| **total** | | | | **19.6 GB** | **36 min** |

### Batch `arcade-2`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `win-06-run-a` | `sf_win_06.json` | run_scenario.py | birdie, bonus_stage2, gen, vs_busts | 1673 | 196 |
| `win-06-run-b` | `sf_win_06.json` | run_scenario.py | bonus_stage2, gen | 1673 | 199 |
| `win-07-run-a` | `sf_win_07.json` | run_scenario.py | birdie, eagle, vs_busts | 1247 | 172 |
| `win-07-run-b` | `sf_win_07.json` | run_scenario.py | birdie | 1247 | 172 |
| `win-08-run-a` | `sf_win_08.json` | run_scenario.py | adon, bonus_stage3, eagle, vs_busts | 1961 | 232 |
| `win-08-run-b` | `sf_win_08.json` | run_scenario.py | bonus_stage3, eagle | 1961 | 233 |
| `win-09-run-a` | `sf_win_09.json` | run_scenario.py | adon, sagat, vs_busts | 1223 | 182 |
| `win-09-run-b` | `sf_win_09.json` | run_scenario.py | adon | 1223 | 184 |
| `win-10-run-a` | `sf_win_10.json` | run_scenario.py | ending, full_1p, sagat | 2572 | 306 |
| `win-10-run-b` | `sf_win_10.json` | run_scenario.py | ending, sagat | 2572 | 310 |
| `bonus-03-run-a` | `sf_bonus_03.json` | run_scenario.py | bonus_stage2 | 390 | 85 |
| `bonus-03-run-b` | `sf_bonus_03.json` | run_scenario.py | bonus_stage2 | 390 | 85 |
| `bonus-04-run-a` | `sf_bonus_04.json` | run_scenario.py | bonus_stage3 | 293 | 92 |
| `bonus-04-run-b` | `sf_bonus_04.json` | run_scenario.py | bonus_stage3 | 293 | 92 |
| `full-1p-01-run-a` | `sf_full_1p_01.json` | run_scenario.py | full_1p | 348 | 116 |
| `full-1p-01-run-b` | `sf_full_1p_01.json` | run_scenario.py | full_1p | 348 | 116 |
| `win-05-run-a` | `sf_win_05.json` | run_scenario.py | gen, lee, vs_busts | 1205 | 145 |
| **total** | | | | **20.6 GB** | **49 min** |

### Batch `dip-switches`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `attract-music-off-02-run-a` | `sf_attract_music_off_02.json` | run_scenario.py | dip_switches | 778 | 78 |
| `attract-music-off-02-run-b` | `sf_attract_music_off_02.json` | run_scenario.py | dip_switches | 778 | 78 |
| `buyin-01-run-a` | `sf_buyin_01.json` | run_scenario.py | dip_switches | 900 | 89 |
| `buyin-01-run-b` | `sf_buyin_01.json` | run_scenario.py | dip_switches | 900 | 86 |
| `coinage-01-run-a` | `sf_coinage_01.json` | run_scenario.py | dip_switches, start_screen_credits | 435 | 41 |
| `coinage-01-run-b` | `sf_coinage_01.json` | run_scenario.py | dip_switches, start_screen_credits | 435 | 40 |
| `demosound-coin-01-run-a` | `sf_demosound_coin_01.json` | run_scenario.py | dip_switches | 357 | 34 |
| `demosound-coin-01-run-b` | `sf_demosound_coin_01.json` | run_scenario.py | dip_switches | 357 | 33 |
| `demosound-off-02-run-a` | `sf_demosound_off_02.json` | run_scenario.py | dip_switches | 778 | 77 |
| `demosound-off-02-run-b` | `sf_demosound_off_02.json` | run_scenario.py | dip_switches | 778 | 77 |
| `fixed-fight-slow-01-run-a` | `sf_fixed_fight_slow_01.json` | run_scenario.py | dip_switches, fixed_fight_slow | 1455 | 139 |
| `fixed-fight-slow-01-run-b` | `sf_fixed_fight_slow_01.json` | run_scenario.py | dip_switches, fixed_fight_slow | 1455 | 138 |
| `flip-02-run-a` | `sf_flip_02.json` | run_scenario.py | dip_switches | 1434 | 143 |
| `flip-02-run-b` | `sf_flip_02.json` | run_scenario.py | dip_switches | 1434 | 142 |
| `freeze-01-run-a` | `sf_freeze_01.json` | run_scenario.py | dip_switches, freeze | 1493 | 147 |
| `freeze-01-run-b` | `sf_freeze_01.json` | run_scenario.py | dip_switches, freeze | 1493 | 156 |
| `no-continue-01-run-a` | `sf_no_continue_01.json` | run_scenario.py | dip_switches | 1676 | 161 |
| `no-continue-01-run-b` | `sf_no_continue_01.json` | run_scenario.py | dip_switches | 1676 | 161 |
| `select4-03-run-a` | `sf_select4_03.json` | run_scenario.py | dip_switches | 456 | 44 |
| `select4-03-run-b` | `sf_select4_03.json` | run_scenario.py | dip_switches | 456 | 44 |
| `dip-boot-01-run-a` | `sf_dip_boot_01.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-01-run-b` | `sf_dip_boot_01.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-02-run-a` | `sf_dip_boot_02.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-02-run-b` | `sf_dip_boot_02.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-03-run-a` | `sf_dip_boot_03.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-03-run-b` | `sf_dip_boot_03.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-04-run-a` | `sf_dip_boot_04.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-04-run-b` | `sf_dip_boot_04.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-05-run-a` | `sf_dip_boot_05.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-05-run-b` | `sf_dip_boot_05.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-06-run-a` | `sf_dip_boot_06.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-06-run-b` | `sf_dip_boot_06.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-07-run-a` | `sf_dip_boot_07.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-07-run-b` | `sf_dip_boot_07.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-08-run-a` | `sf_dip_boot_08.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-boot-08-run-b` | `sf_dip_boot_08.json` | run_scenario.py | dip_switches | 5 | 1 |
| `dip-smoke-01-run-a` | `sf_dip_smoke_01.json` | run_scenario.py | dip_switches | 8 | 2 |
| `dip-smoke-01-run-b` | `sf_dip_smoke_01.json` | run_scenario.py | dip_switches | 8 | 2 |
| `dip-smoke-02-run-a` | `sf_dip_smoke_02.json` | run_scenario.py | dip_switches | 8 | 2 |
| `dip-smoke-02-run-b` | `sf_dip_smoke_02.json` | run_scenario.py | dip_switches | 8 | 2 |
| `dip-smoke-03-run-a` | `sf_dip_smoke_03.json` | run_scenario.py | dip_switches | 8 | 2 |
| `dip-smoke-03-run-b` | `sf_dip_smoke_03.json` | run_scenario.py | dip_switches | 8 | 2 |
| `fixed-fight-dsw-01-run-a` | `sf_fixed_fight_dsw_01.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1459 | 141 |
| `fixed-fight-dsw-01-run-b` | `sf_fixed_fight_dsw_01.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1459 | 142 |
| `fixed-fight-dsw-02-run-a` | `sf_fixed_fight_dsw_02.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1335 | 129 |
| `fixed-fight-dsw-02-run-b` | `sf_fixed_fight_dsw_02.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1335 | 127 |
| `fixed-fight-dsw-03-run-a` | `sf_fixed_fight_dsw_03.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1291 | 125 |
| `fixed-fight-dsw-03-run-b` | `sf_fixed_fight_dsw_03.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1291 | 125 |
| `fixed-fight-dsw-04-run-a` | `sf_fixed_fight_dsw_04.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1459 | 142 |
| `fixed-fight-dsw-04-run-b` | `sf_fixed_fight_dsw_04.json` | run_scenario.py | dip_switches, fixed_fight_dips | 1459 | 142 |
| `challenger-01-run-a` | `sf_challenger_01.json` | run_scenario.py | challenger, dip_switches | 1304 | 126 |
| `flip-01-run-a` | `sf_flip_01.json` | run_scenario.py | dip_switches, flip_screen | 1110 | 112 |
| `match-end-01-run-a` | `sf_match_end_01.json` | run_scenario.py | cpu_match_win, dip_switches, game_over | 551 | 63 |
| `select4-01-run-a` | `sf_select4_01.json` | run_scenario.py | dip_switches, start_screen_credits | 131 | 16 |
| `freeze-audio-probe` | `sf_freeze_01.json` | run_audio_probe.py --no-wav | freeze | 1417 | 123 |
| **total** | | | | **35.2 GB** | **57 min** |

### Batch `flip-service`

| Capture | Scenario | Tool | Read by | MB | Seconds |
| --- | --- | --- | --- | ---: | ---: |
| `flip-01-run-a` | `sf_flip_01.json` | run_scenario.py | dip_switches, flip_screen | 1110 | 116 |
| `flip-01-run-b` | `sf_flip_01.json` | run_scenario.py | flip_screen | 1110 | 115 |
| `service-01-run-a` | `sf_service_01.json` | run_scenario.py | service_mode | 16 | 6 |
| `service-01-run-b` | `sf_service_01.json` | run_scenario.py | service_mode | 16 | 6 |
| `service-02-run-a` | `sf_service_02.json` | run_scenario.py | service_mode | 954 | 102 |
| `service-02-run-b` | `sf_service_02.json` | run_scenario.py | service_mode | 954 | 104 |
| `service-03a-run-a` | `sf_service_03a.json` | run_scenario.py | service_mode | 908 | 94 |
| `service-03a-run-b` | `sf_service_03a.json` | run_scenario.py | service_mode | 908 | 92 |
| `service-03b-run-a` | `sf_service_03b.json` | run_scenario.py | service_mode | 374 | 39 |
| `service-03b-run-b` | `sf_service_03b.json` | run_scenario.py | service_mode | 374 | 38 |
| `fight-audit-run-a` | `sf_fixed_fight_audit_01.json` | run_scenario.py | cpu_match_win, flip_screen, milestone_audit, power_on_boot, prefight_from_1865 | 1110 | 103 |
| `fight-run-a` | `sf_fixed_fight_01.json` | run_scenario.py | attract_from_794, flip_screen, game_over, milestone_audit, power_on_boot, prefight_from_1865, sf-video frame790/1500/2280, start_screen_credits, task_scheduler | 6 | 11 |
| **total** | | | | **7.8 GB** | **14 min** |

All batches: 182 GB recorded, 5.5 hours of MAME time (four recordings ran at once).
