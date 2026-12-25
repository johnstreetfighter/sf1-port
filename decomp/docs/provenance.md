# Provenance: the one-time copy from sf1-port

sf1-decomp starts from a one-time copy of sf1-port ([ADR-0001](adr/0001-start-from-sf1-port-translation.md)). Each later ticket copies its part from the **same pinned commit**:

- Repository: the owner's `sf1-port`
- Commit: `0414fe9` ("The infinite check (CA4, #373)")

After the copy, sf1-decomp has no dependency on sf1-port.

## Copied (ticket #2)

| Here | From sf1-port | How |
| --- | --- | --- |
| `crates/sf-compare` | `crates/sf-compare` | Verbatim. |
| `crates/sf-romset` | `crates/sf-video/src/romset.rs`, `crates/sf-host/src/roms.rs`, `crates/sf-host/src/roms/archive.rs` | Adapted. The check now also compares SHA-1, as `sf-compare` does, and uses `crc32fast`. Only the ROM-set check and region assembly, without sf1-port's sprite banks, ROM browser or picker. It loads a folder, `.zip` or `.7z` against the embedded manifest. New: the `sf-romset` command and tests that use a made-up manifest. |
| `tools/reference/` scripts | same | Verbatim: `scenario.py`, `lua_gen.py`, `driver_template.lua`, `run_scenario.py`, `compare_captures.py`, `run_audio_probe.py`, `vblank_paths.py`, `gen_rom_manifest.py`, `rom-manifest.json`, and the tests for the copied scripts. `README.md` was rewritten for this repo. `requirements.txt` is new: it records the Pillow dependency the capture runner needs. |
| `tools/reference/scenarios/` | same | Verbatim, all 137 scenarios. They hold inputs and expected observations only, no ROM data. |
| `docs/reference-verification.md`, `docs/reference/mame-baseline.md` | same | Verbatim, with a note at the top. Their issue numbers and links refer to sf1-port. |

## Copied (ticket #3)

| Here | From sf1-port | How |
| --- | --- | --- |
| `crates/sf-audio/src/samples.rs`, `msm5205.rs`, `opm.rs` | `crates/sf-audio/src/` same names | Verbatim: the ADPCM Z80 program, the MSM5205 model and the YM2151 through `ymfm-sys`. |
| `crates/sf-audio/src/music.rs` | same | Adapted (2,801 lines to 2,217): the music Z80 program without the overhaul's extended tune table (ticket #195, ADR-0009 in sf1-port), its hand-over cell (#199), separate `NativeScore` streams and the extension-only opcode 0x0a ("raw") streams, with their tests. Those paths ran only for a program image longer than 0x8000 bytes or a score the host supplied. `sf-romset` always hands the music CPU exactly the 32 KB `audiocpu` region and nothing supplies a score, so nothing that runs changed: the dead branches were deleted and the 1987 translation was left as it was. |
| `crates/sf-audio/src/check.rs` | same | Adapted (1,324 lines to 571): what the four service sound-test checks need: the latch timeline, the samples-CPU write and DAC comparisons, the chip model fed with the recorded YM2151 writes, and the timed music runs from power-on with the frame-end RAM audit. Removed: reading files (moved to `sf-audio-check`), the live player's latch feed and score queue, the `SF_MUSIC_TRACE` debug printing, the WAV reader and measures, the mixed render, the RAM-fixture music run and diagnostics no kept test uses. The timed chip it held, which the live player runs on, is in `timed_chip.rs` since 0.53.0. |
| `crates/sf-audio/src/lib.rs` | same, plus three constants from `mix.rs` | Adapted: without the WAV writer, the live reader's `forget_read` and the modules not copied. Keeps `YM_ROUTE_GAIN`, `MSM_ROUTE_GAIN` and `MSM_DECODE_DELAY` from `mix.rs` (the hardware's mix gains and decode delay) for the runner's mixer. `NativeLatch`, `push_frame` and `IRQ_LATENCY_MID` are kept for the engine-driven checks in #4. |
| `crates/sf-audio-check` | `crates/sf-audio/src/check.rs` | New test-support crate, so the sound library does no file I/O: `read_taps`, `read_hook` and `read_device_stream` as they were, and the rest of `sf_audio::check` re-exported. New: tests of the readers on made-up files. |
| `crates/sf-audio-check/tests/sound_test.rs`, `sound_test_02.rs`, `sound_test_03.rs`, `sound_test_04.rs` | `crates/sf-audio/tests/` same names | Verbatim except imports, the ROM loading (`sf-romset` in place of `sf-video`'s loader) and one source path. Together they cover the 236 latch writes of the four service sound-test scenarios: every command 0x00..0x3f the sound test plays (effects, special commands, all 21 tunes) and every ADPCM command 0x80..0xbf. |

## Copied (ticket #14)

The "expand" step: the engine, the video library and the relay (whose room codes the engine uses), from the pinned commit and unchanged. Expanded content (eras, roster, netplay, front end, art-pack readers) is deliberately still in them; later tickets (#16 to #20) remove it one subsystem at a time. Nothing was removed or refactored.

| Here | From sf1-port | How |
| --- | --- | --- |
| `crates/sf-engine` | `crates/sf-engine` | Verbatim: `src`, `tests` (except `tests/goldens/`, see below), `examples`, `build.rs`, `route-books`, `Cargo.toml`. Its `sf-video`, `sf-compare` and `sf-relay` path dependencies already resolve to the crates here, so no edit was needed. |
| `crates/sf-video` | `crates/sf-video` | Verbatim, including its own `romset.rs` (not rewired to `sf-romset`), and `src/move_effects/` (57 PNGs compiled in with `include_bytes!`; their own README documents the origin of some, not all). `tests/goldens/` was not copied, see below. |
| `crates/sf-relay` | `crates/sf-relay` | Verbatim, `Cargo.toml` included. The `net` feature is off by default and nothing here turns it on, so the QUIC service, client and the `service` test are never built. The optional QUIC dependencies and the `rcgen` dev-dependency stay in its manifest. |
| `art/palettes/`, `art/facing/`, `art/stages/`, `art/bonus/`, `art/recipes/`, `art/review/` | same paths | Verbatim, 446 KB of JSON that the copied code reads with `include_str!` at build time (the library for palettes, facing and the bonus and stage files; the tests for `recipes` and `review`). They hold colour choices, pose references by ROM code, review notes and one stage recipe. No pixels dumped from the ROM and no Capcom audio. `art/facing/sagat.json` holds one hand-drawn head composite in the ROM's pen numbers (sf1-port's own art edit). |
| `tools/combo_search/intended-loops.json`, `known-loops.json` | same | Verbatim. `tests/infinites.rs` reads them with `include_str!`. The rest of that directory was left behind. |
| `docs/research/*.tsv` (eight files) | same | Verbatim: `ken-super-turbo-air-throw-trajectory`, `ken-super-turbo-jump-normal-streams`, `ken-super-turbo-jump-trajectory`, `ryu-st-turbo2-throw-trajectory`, `sagat-super-turbo-genocide-whiff-trajectory`, `sagat-super-turbo-jump-trajectory`, `sagat-super-turbo-melee-whiff-trajectory` and `sagat-super-turbo-throw-trajectory`. Measurements from the reference recordings that unit tests in `sf-engine` read with `include_str!`. |

### Wiring changes (the only edits)

- Root `Cargo.toml`: `sf-video`, `sf-engine` and `sf-relay` added to `members`; `png = "0.17"` added to `[workspace.dependencies]` (as in sf1-port); `[profile.suite]` copied from sf1-port (`inherits = "dev"`, `opt-level = 2`, `debug = 0`, `incremental = false`). The workspace version stays 0.2.0.
- `.cargo/config.toml` (new): the `suite` alias (`cargo suite`), without sf1-port's nextest aliases.
- `Cargo.lock`: the new crates' dependencies were pinned to the versions in sf1-port's lock with `cargo update --precise`, where the version could be set. The exceptions are `serde`, `serde_core` and `serde_derive` (1.0.230 here, 1.0.229 there: that release has since been yanked) and `png` (0.17.16, as in sf1-port, which also locks a second png 0.18.1 that nothing copied here uses). The other differences are crates only this repository uses.
- Dependencies on sf1-port crates: `sf-engine` and `sf-video` reference `sf-compare`, `sf-video` and `sf-relay` only, all present here. Neither uses `sf-audio`, `sf-host`, `sf-game`, `sf-art`, `sf-openmpt` or `sf-dev` in code (the mentions in comments only). `sf-engine` reads ROMs through `sf_video::romset`, which came with `sf-video`; `sf-romset` is not used by them yet.

### Paths that point at sf1-port-only places

- Build-time `include_str!` targets outside the crates (`art/...`, `docs/research/...`, `tools/combo_search/...`, `tools/reference/rom-manifest.json`): all present now, listed above. `tools/reference/rom-manifest.json` was already here.
- Run-time paths that stay missing: `tools/reference/local/roms/sf` (the ROM set), `tools/reference/local/captures/...` (MAME recordings) and `assets/sf1-port-art` (the art pack). Tests that read them print "skipping" and return early.

### Left behind

- `crates/sf-relay`'s `net` feature code is present in the source but is never compiled here.
- The rest of `art/` (`generations`, `themes`, `pending-*`), the rest of `docs/research` (about 120 files) and the rest of `tools/combo_search`: no copied code reads them at build time.
- `crates/sf-host`, `sf-game`, `sf-art`, `sf-openmpt`, `sf-dev` and `tools/mugen-extract`: not needed by the copied crates.

### Test results (`cargo test --profile suite -p sf-engine -p sf-video -p sf-relay --no-fail-fast`)

Before gating: 2,393 passed, 72 failed, 5 ignored, in 283 test binaries. All 72 failures are missing local files, not wiring: tests that need `assets/sf1-port-art` (the art pack; some fail on the panic "art pack opens", others on a roster the pack would unlock) or the MAME recordings `move-run-a` and `blocks-01-r...` (the checkpoint-2450 fixtures) call `unwrap` or `expect` on a missing path instead of skipping. With the art pack linked in temporarily, six of the failing test files (`front_end_select`, `front_end_local`, `mirror_palettes`, `move_list`, `sagat_facing`, `vs_screens`) passed in full. The failures are in 28 test binaries: the `sf-engine` library (5, World Tour) and the `tests/` files `front_end_title_art`, `front_end_select`, `roster_select`, `damage_timer_and_ai_toggles`, `blocking_and_shoto_symmetry_toggles`, `command_walk_and_jump_toggles`, `match_config_and_input_toggles`, `netplay_torture`, `frame_meter_and_takeover`, `bound_fighter_streams`, `sagat_facing`, `np2_rollback`, `np6_sessions`, `mirror_palettes` and 14 others with one failure each. Tests that skip print "skipping" and pass. The number of those was not counted: the output of passing tests is captured, and 200 source files contain the skip path.

### Ignored tests

The 72 failing tests are gated with `#[ignore = "..."]` and nothing else was changed in them (bodies and assertions untouched). #15 (the MAME recordings) un-ignores the capture ones; #16 to #20 delete the art-pack ones together with the content they test.

- **Needs sf1-port's art pack** (41): fail without `assets/sf1-port-art`, pass with it. Some assert on a roster the pack would unlock.
  - `bound_fighter_streams::a_boss_on_either_side_is_struck_in_his_own_hit_streams`
  - `bound_fighter_streams::ken_on_p1_and_ryu_on_p2_are_struck_in_their_own_hit_streams`
  - `bound_fighter_streams::the_round_one_walk_in_is_the_bound_fighters_own_move_0_on_his_own_side`
  - `front_end_local::local_walk_sagat_against_gen_rematch_and_back_to_the_attract`
  - `front_end_select::a_mirror_match_is_offered_only_where_the_ladder_report_found_it_clean`
  - `front_end_select::greyed_tiles_for_arcade_the_ban_list_and_faithful_1987_are_skipped`
  - `front_end_select::local_shows_both_busts_and_two_cursors_that_move_at_once_share_tiles_lock_and_unlock`
  - `front_end_select::the_busts_and_stances_decode_from_the_rom_face_one_way_and_a_damaged_set_shows_names`
  - `front_end_title_art::a_notice_stands_where_rising_does_and_rising_returns_when_it_clears`
  - `front_end_title_art::pieces_given_to_a_2x_session_change_nothing`
  - `front_end_title_art::rising_stands_the_same_way_under_the_logo_on_both_screens`
  - `front_end_title_art::the_main_menu_draws_the_pieces_clear_of_the_frame_and_the_options`
  - `front_end_title_art::the_main_menu_layout_is_the_proposed_one`
  - `front_end_title_art::the_title_screen_draws_super_and_rising_round_the_logo`
  - `front_end_title_art::without_the_pieces_the_screens_draw_as_before`
  - `mirror_palettes::a_fight_of_two_different_fighters_draws_as_the_rom_does`
  - `mirror_palettes::local_mirrors_of_eleven_fighters_draw_p2_in_the_mirror_and_p1_as_the_rom_does`
  - `move_list::ken_has_the_same_specials_and_a_boss_the_normals_line_only`
  - `netplay_route_books::a_fair_cpu_fight_played_from_its_route_book_stays_in_step_under_rollback`
  - `netplay_torture::eight_frame_network_correction_crosses_the_real_next_round_transition_and_reset`
  - `netplay_torture::four_frame_input_delay_preserves_neutral_bootstrap_and_recovers_adversarial_windows`
  - `netplay_torture::native_dramatic_battle_confirms_all_300_frames_through_loss_in_both_lifebar_modes`
  - `netplay_torture::six_hundred_real_frames_converge_under_120ms_rtt_jitter_loss_duplicates_and_reordering`
  - `np1_snapshots::real_throw_and_last_window_tech_replay_the_catalogue_moves_and_timers`
  - `np2_rollback::late_attacker_inputs_replay_real_combos_cancels_throws_and_last_window_techs`
  - `np2_rollback::late_block_undoes_an_actual_ko_and_only_confirmed_match_end_leaves_the_fight`
  - `np5_roster::all_twelve_online_picks_use_the_approved_bank_and_boss_fights_converge`
  - `np6_sessions::dramatic_custom_styles_and_team_meter_survive_rollback_and_spectating`
  - `np6_sessions::dramatic_host_setup_launches_the_same_fight_for_both_allies_and_late_spectators`
  - `sagat_facing::facing_left_in_a_real_fight_he_is_drawn_whole_with_his_new_head`
  - `sagat_facing::facing_right_every_preset_draws_him_as_the_rom_does`
  - `sagat_facing::the_p1_select_bust_turned_to_face_p2_is_corrected_and_p2s_is_the_roms`
  - `sf-engine lib (front::session::world_tour::tests)::all_eighteen_nodes_launch_the_authored_native_matchup_and_stage`
  - `sf-engine lib (front::session::world_tour::tests)::rival_bout_requires_two_native_round_wins_before_awarding_xp`
  - `sf-engine lib (front::session::world_tour::tests)::survival_carries_native_life_with_the_authored_recovery_and_cap`
  - `sf-engine lib (front::session::world_tour::tests)::thailand_clear_plays_native_message_and_staff_roll_then_returns_to_map`
  - `sf-engine lib (front::session::world_tour::tests)::timed_missions_use_native_time_over_with_opposite_victory_conditions`
  - `stronger_cpu::its_focus_is_answered_at_the_focused_delay_and_anything_else_at_the_slower_one`
  - `vs_screens::local_fights_show_the_picked_pair`
  - `what_if_others::eagle_and_lee_command_normals_come_out_in_every_what_if_style`
  - `world_tour_combat::projectile_defense_halves_gekis_native_recovery_after_the_shuriken_leaves_his_hand`
- **Needs a MAME capture** (27): the checkpoint fixture is missing.
  - `blocks-01-run-a`:
    - `blocking_and_shoto_symmetry_toggles::faithful_1987_preset_preserves_bit_exact_blocking_and_specials_baselines`
  - `cpu-01-run-a`:
    - `damage_timer_and_ai_toggles::fair_cpu_and_sagat_scaling_paired_differential`
    - `roster_select::direct_arcade_ken_needs_no_versus_join`
  - `hadoken-01-run-a`:
    - `damage_timer_and_ai_toggles::faithful_1987_parity_zero_regression_for_o6`
  - `move-run-a`:
    - `blocking_and_shoto_symmetry_toggles::balanced_roster_symmetric_shotos_and_blockable_dp_paired_differential`
    - `blocking_and_shoto_symmetry_toggles::geki_shuriken_and_smoke_attack_deflection_and_sprite_offset_audit`
    - `blocking_and_shoto_symmetry_toggles::lee_birdie_and_adon_omniblock_hurtbox_fix_paired_differential`
    - `blocking_and_shoto_symmetry_toggles::standard_high_low_block_paired_differential_standing_crouching_and_jump_guards`
    - `command_walk_and_jump_toggles::anytime_jump_attacks_paired_differential_ascent_apex_descent_and_prejump`
    - `command_walk_and_jump_toggles::interruptible_walk_cycle_paired_differential_walk_gate_and_back_walk_shift`
    - `command_walk_and_jump_toggles::lenient_command_trackers_paired_differential_motion_window_release_grace_and_dp_shortcuts`
    - `damage_timer_and_ai_toggles::balanced_roster_damage_and_chip_paired_differential`
    - `damage_timer_and_ai_toggles::disable_fireball_slowdown_paired_differential`
    - `damage_timer_and_ai_toggles::real_second_timer_and_draws_paired_differential`
    - `frame_meter_and_takeover::deterministic_snapshot_round_trip_fight_and_power_on_machines`
    - `frame_meter_and_takeover::frame_meter_renders_all_eight_cell_colors_without_mutating_base_frame`
    - `frame_meter_and_takeover::frame_meter_tracks_all_states_and_signed_frame_advantage_across_scenarios`
    - `frame_meter_and_takeover::replay_takeover_branches_p1_and_p2_and_rewinds_bit_identically`
    - `match_config_and_input_toggles::faithful_1987_preset_preserves_zero_mame_diffs`
    - `match_config_and_input_toggles::positive_edge_and_negative_edge_specials_sub_toggle_paired_differential`
    - `match_config_and_input_toggles::positive_edge_attacks_paired_differential_normal_and_255_frame_hold`
    - `match_config_and_input_toggles::recovery_input_buffer_paired_differential_across_attack_hitstun_and_blockstun`
    - `roster_select::each_fighter_can_finish_a_round_on_both_sides`
    - `roster_select::each_fighter_can_move_and_attack_on_both_sides`
    - `roster_select::faithful_roster_leaves_the_original_tables_alone`
    - `roster_select::select_type_and_overhaul_hud_leave_the_faithful_frame_alone`
  - `specials-02-run-a`:
    - `command_walk_and_jump_toggles::faithful_1987_preset_preserves_exact_mame_parity_on_specials_walk_and_jump_baselines`

### sf1-port documents (4)

These four check documents or data that exist only in sf1-port, not anything the 1987 game needs, so they are ignored with their own reasons instead of copying the documents:

- `coverage_ledger::tracked_coverage_ledger_contains_required_sections_and_zero_unnamed_gaps` checks `docs/reference/coverage-ledger.md`. This repository builds its own ledger in #8, which removes the test file (below).
- `full_game_audit::full_game_audit_covers_all_user_stories_decisions_mame_behaviours_and_non_certifications` checks `docs/reference/full-game-audit.md`. #21 checks milestone 0 here.
- `rom_box_audit::the_committed_report_is_current` checks `docs/reference/rom-box-audit.md`, which is expanded tooling.
- `ladder::the_checked_in_league_and_candidates_load_and_can_meet` needs `tools/ladder/`, which is expanded content.

After gating, the 28 affected binaries (the `sf-engine` library and 27 `tests/` files) all pass: 645 passed, 72 ignored. Over the whole copied suite: 2,393 passed before gating, 78 newly ignored (41 art pack, 27 capture, 4 sf1-port documents, 6 golden frames) and the 5 ignores that were already there. The final counts after gating are in the next section. `cargo test -- --ignored` on `front_end_title_art` still fails with the art-pack panic. Tests that return early with "skipping" when a ROM, capture or art pack is missing pass without running their check; 200 source files in the copied crates contain that guard, and their number was not counted.

### Final test run

`cargo test --profile suite --workspace --locked --no-fail-fast -j 4`, run twice on the final staged state (the second with `--nocapture`): 2,460 passed, 0 failed, 83 ignored (the 78 above and the 5 sf1-port already had). The second run printed 730 "skipping" messages, an upper bound on the tests that passed only by returning early because a local file is missing (a test can print more than once). By message: about 400 for sf1-port's art pack (alone or with the ROMs), about 230 for MAME captures, and the rest for named reference captures. #15 records captures, and #16 to #20 delete the art-pack tests, so this number should fall to the capture-only skips by #21.

### Golden frames not copied (6 tests)

`crates/sf-engine/tests/goldens/training_overlay/` (2 PNGs) and `crates/sf-video/tests/goldens/callouts/` and `era_hud/` (135 PNGs) are rendered frames that contain ROM graphics or the ROM's font, so they were left out. The six tests that compare against them (`training_overlay_clearance::the_gauges_sit_directly_above_the_frame_meter_in_training`, four in `callouts`, one in `era_hud`) are ignored with that reason. All six test expanded content that #16 to #20 delete.

### Doubtful content, kept only on the local branch

Some copied expanded-content files contain or derive from Capcom data: Birdie's snack PNGs in `src/move_effects/roster/` (his ROM fist pixels), `crates/sf-engine/src/combo/reaction_boxes.rs` (ROM hit-box bytes), `art/facing/sagat.json` (a composite over his ROM sprite, in ROM pens), the `bison-*` effect sheets (AI images made from Capcom references), and the `docs/research/*super-turbo*.tsv` traces (from another Capcom game). As decided with the owner, #14 to #20 therefore live on a local `milestone-0` branch that is never pushed, and are squashed into `main` once the expanded content is gone (ADR-0001), so `main`'s history never holds them.

### Cargo.lock

Matching sf1-port's lock also moved some dependencies the existing crates already used to sf1-port's (older) versions, for example `clap`, `crc32fast`, `serde_json`, `libc`, `flate2` and `indexmap`. All are the versions sf1-port builds and tests with.

## Removed (ticket #16)

Netplay, rooms, matchmaking, the relay and replays were deleted from the copied crates: 22,914 lines out and 538 in, most of the added lines being the snapshot renames below. The core toggles (`CoreToggles`, `CoreToggleState`) and the match configuration they live in were not changed, apart from three doc comments that named netplay or replay takeover.

### Crates and modules

- `crates/sf-relay`, the whole crate: room codes, relay endpoints, the wire envelope, the room table and the QUIC service behind its `net` feature. It is gone from the workspace `members`, from `sf-engine`'s dependencies and from `Cargo.lock`.
- `sf-engine`'s `netplay` module (`netplay.rs` and `netplay/`: the bus, connection, protocol with its replay codec, and rollback engine) and `replay` module (`replay.rs`, `replay/`).
- Front end: the Online and Replays screens (`front/online.rs`, `front/replays.rs`) and the session code for netplay, replay playback and spectating (`front/session/netplay.rs`, `replay.rs`, `spectator.rs`).

### Code removed from files that stay

- `front/session.rs`: the `Online`, `Replays` and `DramaticGuest` screens; recording, the netplay setup and every `net_*` field; room-code entry and copying; the online art and compatibility hashes; and the online paths in play, pause, after-match and screen input.
- `front/menu.rs`: the REPLAYS and ONLINE menu items, and the pause items TAKEOVER P1/P2, REWIND BOOKMARK and QUIT TO REPLAYS. The main menu is SINGLE PLAYER, MULTI PLAYER, SETTINGS, 1987 and EXIT. Multi Player is LOCAL and Dramatic co-op.
- `front/pause.rs`: the online and replay pause boxes. `front/after_match.rs`: the peers' live votes and the online box layout.
- `front/settings.rs`: the Netplay tab (player tag, input delay, max rollback, wired only, netplay HUD, UDP port, lobby URL, relay), its text entry, and the `InputDelaySetting` and `NetplayHudMode` enums. Settings has five tabs. An old `settings.toml` that still holds those keys loads, and the keys are dropped.
- `front/dramatic_select.rs`: `DramaticGuest` and the remote ally. `front/select.rs`, `front/stage_select.rs` and `stage_select/motion.rs`: the remote picks and the helpers that applied them.
- `front/fight.rs`: `FightLatch`, the theme event a resimulation carried, `FightDips::from_dsw2`, and the replay helpers (`replay_automated_p2`, `replay_fighter_read`, `replay_styles`, `claim_replay_baseline_cpu_pad`, `release_training_pads`). `front/moves.rs`: `replay_entry` and `replay_entry_index`.
- `run.rs`: the replay CPU pad, the replay-takeover Fair CPU and Utility AI pads and the takeover seat. `fighter.rs`: `prepare_replay_baseline_cpu_pad`.
- `data_bank.rs`: `encode_compatibility` (the bank identity sent online). `route_book.rs`: `books_hash` and `books_hash_of`. `version.rs`: the protocol and replay compatibility hashes.
- `sf-video`: `BackgroundBank::compatibility_bytes` and the `shared_part` copies of both banks, which only fed the online art hash. `begin_local` and `has_local` stay: Local and Training still add their screens after the shared part.
- Renamed: `Fight::save_netplay_snapshot` and `restore_netplay_snapshot` are now `save_snapshot` and `restore_snapshot`. Training, the tests and the stage tools use them as save states. Doc comments that described snapshots as rollback or replay state were reworded.

### Tests removed (234)

- 21 `sf-engine` test files: `internet_rooms`, `native_replays`, `netplay_dramatic_protocol`, `netplay_route_books`, `netplay_torture`, `np1_codecs`, `np2_rollback`, `np3_config_hash`, `np3_protocol`, `np3_sessions`, `np4_online`, `np4_settings`, `np5_boxes`, `np5_room_edges`, `np5_roster`, `np5_sessions`, `np6_sessions`, `pad_room_codes`, `relay_setting`, `replay_takeover_fair_cpu` and `rollback`. `np1_snapshots` stays: it tests fight snapshots, not the network.
- Every test in `sf-relay` (32) and in the deleted modules (15 unit tests). The deleted test files held 155.
- Rollback, lobby and takeover tests inside files that stay: one each in `alpha_air_block`, `alpha_counter`, `alpha_super`, `era_cross`, `sf2_native`, `sf4_native`, `sf5_native`, `sfz3_guard`, `classic_competitive_and_balanced_roster`, `kessen_native`, `roster_integration` and `frame_meter_and_takeover`; two in `sf3_native`; three in `dramatic_world_tour_stronger_cpu`; five in `stronger_cpu_sf1`; and unit tests in `data_bank`, `fighter` (the SC21 replay hand-off), `dramatic_select`, `select`, `session` and `version` (32 in all).
- Adjusted, not removed: the menu, pause, settings and Dramatic navigation tests now expect the lists without the online and replay rows. Four tests were renamed to match (`a_reset_flashes_only_changed_displayed_values`, `arcade_text_is_read_at_its_base`, `the_tab_pair_cycles_five_tabs_and_greyed_rows_are_skipped`, `the_pause_boxes_have_nine_training_rows_and_eight_local_rows_with_quit_last`). `data_bank`'s fingerprint test lost the identity hash and keeps its byte count and per-fighter check.
- Of #14's ignored tests, 11 went with this: 10 that needed the art pack (`netplay_route_books` 1, `netplay_torture` 4, `np2_rollback` 2, `np5_roster` 1, `np6_sessions` 2) and the capture test `frame_meter_and_takeover::replay_takeover_branches_p1_and_p2_and_rewinds_bit_identically`. The lists in the #14 section above still name them, as they were then.

### Left in place

- Tests that save a snapshot, step and restore it still call that "rollback" in a few messages and comments. They check that the snapshot is complete, which Training's RESET POSITIONS and the stage tools rely on.
- The milestone-0 capture list loses the takeover test: `frame_meter_and_takeover` has 3 capture tests ([milestone-0 captures](reference/milestone-0-captures.md)).

### Test results

- `cargo test --profile suite --workspace --locked --no-fail-fast -j 4`: 281 binaries, 2,249 passed, 0 failed, 72 ignored. Before #16: 2,460 passed and 83 ignored. The 211 fewer passes and 11 fewer ignored come to 222. That is the 234 removed tests minus 12 `sf-relay` tests behind its `net` feature, which the workspace run never built.
- `cargo check --workspace --all-targets` is clean except one warning that predates this ticket: `local_fight` is never used, in `tests/support/alpha.rs`.
- The milestone-0 comparisons (`milestone0.py all`) pass: 308 tests in the eight batches, 0 failed, no skip messages. That is #15's 309 less the removed takeover test.
- `tools/reference/milestone0.py` now measures free space on the captures folder's drive, not on `local/`, so `local/captures` can be a junction to a larger drive. Here it points at D:. A first attempt on another drive failed partway through `dip-switches` when that drive developed hardware errors. The drive was dropped, the kept `boot-a`/`boot-b` and sound-test baselines were recorded again on D: (13,896 files, as before; `sf-compare` passes boot-a against boot-b and all 21 `sf-audio-check` tests pass), and `dip-switches` and `flip-service` were run there.

## Removed (ticket #17)

sf1-port's front end was deleted from the copied engine: 86,043 lines out and 163 in. Every one of its screens was reached through its Main Menu and the headless game session (`GameSession`), so the session went with the screens. The 1987 game's own screens (attract, service mode, the arcade flow) are the faithful power-on machine's (`run.rs`, `tasks.rs`) and do not go through the front end; none of the milestone-0 test binaries used it. The core toggles and `MatchConfig`, its TOML load and save included, were not changed.

### Modules and files

- `front/`: the game session (`session.rs` and `session/`: theme selection, the World Tour launcher and their unit tests), the Main Menu (`menu.rs`), the Settings screen (`settings.rs`), the tuning screen and saved looks (`tune.rs`), control rebinding (`rebind.rs`), the Jukebox screen (`jukebox.rs`), the ROM browser and the ROM-missing screen (`rom_browser.rs`, `rom_missing.rs`), the Steam Deck notice (`deck_notice.rs`), the title art (`title_art.rs`), the front end's attract and its `1987 CABINET` DIP screen (`attract.rs`, `faithful.rs`), the select screens (`select.rs` and `select/`, `stage_select.rs` and `stage_select/`, `dramatic_select.rs`, `style_card.rs`), the World Tour screen (`world_tour.rs`), the pause box and after-match screen (`pause.rs`, `after_match.rs`), the move list (`moves.rs`) and the drawing helpers (`draw.rs`, `value_motion.rs`).
- `jukebox.rs` (external tracks per stage and fighter) and `user_folder.rs` (the per-user `sf1-port` folder).
- `session_io.rs`: the front end's sound test (`SoundTest`, `SoundEntry`, `sound_test_catalog`, `Playback`) and `host_smoke_line`, which needed the Jukebox. The control schemes in the same file stay.
- `config.rs`: `default_match_config_path`, the only user of the user folder. `MatchConfig::load`, `save` and the TOML round trip stay: the core-toggle tests use them.
- `sf-video`'s `compositor::fallback_text`, the ROM-independent font only the ROM-missing screen drew with.
- Functions only the session called: `Fight::set_satsui_art`, `select_theme`, `seed_utility_cpu`, `start_world_tour_ending`, `try_alpha2_feint` and `try_active`, `MatchTheme::single`, `FightFrame::clear_impacts`, and the machine and fighter halves of the theme, World Tour ending and Alpha 2 feint calls (`run.rs`, `fighter.rs`, `tasks.rs`, `era_fight.rs`).

### Left in place

`front/` keeps the native fight (`fight.rs` and `fight/`), the cabinet driver (`cabinet.rs`), Training's coach and Show (`coach.rs`, `show.rs`, which the fight calls), the ROM sound commands and `PlayerInputs`, now defined in `front/mod.rs`. The eras, styles, expanded modes and roster still use them; they go with #18 and #19. (They did: `PlayerInputs` is now in `run.rs`.)

### Tests removed (1,080)

- 82 `sf-engine` test files and the support file `tests/support/descending_jump_in.rs`. They are the front end's own tests (the `front_end_*`, `jukebox_*`, `menu_music`, `rom_browser`, `user_folder`, `saved_looks`, `tuning_screen`, `crt_look`, `deck_notice`, `move_list`, `style_card`, `pause_*` and `training_*` files, among others) and the files every test of which built its fight through the session.
- In 30 test files that stay, the tests that did the same (through `support/alpha.rs` and `support/select.rs`, whose session helpers went), and the dead helpers and constants left behind. Their headers say so. The unit test `tour_finale_uses_the_selected_shoto_or_boss_ending` in `front/fight/arcade_tests.rs` also went: only the session started a World Tour ending.
- Most of these were tests of the eras, styles and expanded roster (`sf2_native` to `sf6_native`, `alpha_*`, the `*_player` files, `stronger_cpu`, `throws`, `cancels`, `true_combos`), which reached their fights only through the Local or Training select. The engine code they covered stays until #18 and #19 remove it, without those tests.
- 31 of them were ignored tests (art pack or captures), 18 in the deleted files.

### Test results

- `cargo test --profile suite --workspace --locked --no-fail-fast -j 4`: 199 binaries, 1,200 passed, 0 failed, 41 ignored. After #16: 281 binaries, 2,249 passed, 72 ignored.
- `cargo build --workspace --all-targets` gives no warnings; the `local_fight` warning noted under #16 went with its helper.
- `tools/reference/milestone0.py all` (captures on D:): all eight batches passed again, 308 tests, 0 failed, no skip messages: `boot-attract` 49, `fight-moves` 46 + 29, `rounds` 28, `match-end` 33, `arcade-1` 43, `arcade-2` 43, `dip-switches` 22, `flip-service` 15. Attract mode, service mode and the arcade flow match MAME as before.

## Removed (tickets #18 and #19)

sf1-port's eras, styles, expanded modes and expanded roster were deleted from the copied engine in one pass, because they ran through the same fight code: 181,363 lines out and 1,419 in, before this section. Before each feature's branch was removed, the code it ran with the feature off was checked in the copy. That path, the one `MatchConfig::faithful()` takes, is the code that stays. What remains of `sf-engine` plays the 1987 game, with the core toggles beside it. The 1987 fighters and CPU opponents play from the ROM's own tables, exactly as before.

### Modules and files

- **Eras and styles:** `era.rs`, `era_fight.rs` and `era_fight/` (SF2 to SF6, Alpha, SF3 and the what-if styles, the gauges, stun, Super freezes and the era HUD's events), `era_preview.rs`, `alpha.rs` (Gen's Alpha stances), `sf1plus.rs` (SF1+'s rules, ADR-0015), and the era and later-game move code in `fighter/` (the Super Turbo Ryu, Ken and Sagat moves, throws, command normals, Kessen stun, move effects, floor scrolling and the walk pacing).
- **The extended data bank (ADR-0014):** `data_bank.rs` and `data_bank/`, the bosses' player tables and the era banks, with `box_audit.rs` and `box_audit_report.rs` (the ROM box audit, SP3).
- **Expanded modes:** Training (`training.rs`), Dramatic Battle (`dramatic.rs`), World Tour (`world_tour.rs` and `world_tour/`), the O11 and M7 Arcade routes with their win quotes and endings (`arcade.rs`, `bonus_arcade.rs`), the rating ladder (`ladder.rs`), the measuring run (`measure.rs`), the combo searcher (`combo_search.rs`), the route books (`route_book.rs` and `route-books/`) and the move registry (`moves.rs` and `moves/`).
- **Expanded CPUs:** the SP21 Fair CPU on a pad (`fair_cpu.rs` and `fair_cpu/`, with the Dramatic and Player 1 copies of it in `run.rs`) and the Utility CPU (`utility.rs` and `utility/`).
- **The expanded roster:** the twelve-fighter roster, its select and ban lists (`roster.rs`, O7: the bosses as playable fighters and the four-country option), the bonus challengers (`bonus.rs`, `bonus_palette.rs`), Evil Ryu and the Satsui awakening, M. Bison, mirror palettes (`mirror.rs` and `mirror/`) and M.U.G.E.N extraction (`mugen_extract.rs`).
- **The modern rules:** true combos, cancels and throws (`combo/`, SP17 to SP19) and their `CoreToggles` switches `true_combos`, `cancels` and `throws`. They were sf1-port additions, not fixes to the 1987 game, so they went with the expanded content.
- **Presentation and controls:** the theme and music pack (`theme.rs`, ADR-0023), contact presentation events (`impact.rs`), the fight reader (`fight_reader.rs`), per-fighter pad translation (`control.rs`), `session_io.rs` (the O9 Modern and Pneumatic control schemes), and what was left of `front/`: the native fight, the cabinet driver and Training's coach and Show.
- **Presets:** `RulesetPreset` and its bundles (Faithful 1987, Pure Footsies, Classic Competitive, Standard Tournament, Definitive Overhaul and Custom). `MatchConfig` now holds only the core toggles, and its default is the 1987 game, every toggle off. The toggles themselves, their TOML load and save and their tests are unchanged.

### Code removed from files that stay

- `fighter.rs`: every era, bank, boss, Dramatic, Training, World Tour, Evil Ryu, theme and modern-rule branch. The collision judge, damage, reactions, effects, projectile clashes, the input handler, the button latch, the CPU decision and the air helpers are the 1987 routines again, with the core toggles' hooks where they were. The bonus-stage placement (`place_bonus_player`, `0x44174`) was deleted by mistake during the work and restored. Every other deleted function that cites a ROM address was checked, and none was a 1987 routine.
- `tasks.rs`: the World Tour clock and exits, the background-bank palettes and stage gates, the Dramatic and Training round rules, the Satsui awakening, the expanded ending montage, the four-country ladder and the roster HUD. The game flow, round timer, endings and HUD are the ROM's.
- `run.rs`: the Fair CPU, Dramatic and Player 1 CPU state, control-scheme translation, the era and theme getters, the background and data banks, presets and the overhaul render path. The power-on machine's gameplay hash is now `PowerOnGameplay.v4`, without Training or the CPUs.
- `fight.rs`, `overlay.rs`, `config.rs` and `balanced_roster.rs`: their bank, preset, overhaul-compositor, ally and Training parts.

### Kept, and why

- The `balanced_roster` core toggle and `balanced_roster.rs`. The toggle took in the O5 and O6 fixes (#96, #97), the core-toggle tests use it, and it changes only the 1987 tables.
- The O6 toggle `fair_cpu_and_sagat_scaling` and its `cpu_reaction_delay`. It changes the 1987 CPU's own decision and does not use the Fair CPU.
- `MachineState`'s `bg_page` and `fg_page`. They are always 0 now, and they go with `sf-video`'s background bank in #20. (They did.)
- `sf-video` is untouched. Its expanded art (era HUD, VS screens, background bank, compositor and the rest) is #20's. The engine no longer uses its era HUD or background bank.

### Tests removed (687)

- 78 `sf-engine` test files and the support files `tests/support/alpha.rs` and `tests/support/select.rs`: 278 tests. They are the era tests (`sf2_era` to `sf6_era`, `sfz_era`, `flagship_styles`, `what_if_styles`, `kessen_native`, `st_ryu_grounded`), the stronger-CPU tests, the boss-player and roster tests (the `*_player` files, `roster_select`, `roster_integration`, `bonus_*` except the 1987 bonus stages, `evil_ryu_roster`, `bison_*`, `player_tables`, `rom_box_audit`), the expanded modes' tests (Dramatic, World Tour, Training, Show, the ladder, the measuring run, route books, the combo searcher and infinites), and the tests of the extended banks, mirror palettes, modern controls, M.U.G.E.N extraction and the front end's leftovers. 13 of them were ignored.
- 382 unit tests in the deleted modules.
- 27 unit tests in files that stay, all of expanded code: 15 in `fighter.rs` (among them the bank Kiai Shot blast tests), 8 in `run.rs` (the mode-four Fair CPU and modern-control tests, and the Fair CPU part of the gameplay-hash tests), 3 preset tests in `config.rs`, and Balanced roster's second-hit stun test, which needed true combos.
- `match_config_and_input_toggles`'s preset test now checks that the default is the 1987 game and that the TOML round trip still works. `command_walk_and_jump_toggles` turns lenient trackers on by hand where it used Definitive Overhaul. Neither changes what the toggle tests check.
- `roster_select` went from `tools/reference/milestone0.py`'s `fight-moves` batch and its known failures, and from the batch test in `tools/reference/tests/`.

### Test results

- `cargo test --profile suite --workspace --locked --no-fail-fast -j 4`: 121 binaries, 526 passed, 0 failed, 28 ignored. After #17: 199 binaries, 1,200 passed, 41 ignored.
- `cargo build --workspace --all-targets --profile suite` gives no warnings. The capture tooling's 48 Python tests pass.
- `milestone0.py all`: all eight batches passed on D:, 301 tests, 0 failed, no skip messages. The 7 fewer than after #17 are `roster_select`'s, deleted with the roster.

## Removed (ticket #20)

`sf-video` now holds only what draws the 1987 game from the ROM at run time: `decode.rs` (the tile decoders), `palette.rs`, `render.rs` (the screen as MAME's `screen_update` composes it), `romset.rs` (the ROM regions) and `scene.rs` (the machine state the renderer reads).

### Modules and files

- 27 `sf-video` source files: the art and asset packs (`art.rs`, `art_pack.rs`, `art_review.rs`, `asset_pack.rs`), the sprite and background banks (`sprite_bank.rs`, `background_bank.rs`, `stage.rs`, `rom_stages.rs`, ADR-0009), the busts, call-outs and announcer art (`busts.rs`, `callouts.rs`, `announcer.rs`), the ending, VS and stage-preview screens (`ending_screens.rs`, `vs_screens.rs`, `stage_preview.rs`), the era HUDs (`era_hud.rs`, `era_hud/`), the stances, facing art and mirror palettes (`stances.rs`, `facing.rs`, `mirror_palette.rs`), the overhaul compositor (`compositor.rs`) and the move effects (`move_effects.rs`, `move_effects/`).
- 58 other files under `move_effects/`: 57 effect sheets as PNG (Birdie's snack sheets, made from his ROM fist pixels, and the `bison-*` sheets among them) and their README.
- The art pack at the repository root, `art/`: 57 JSON files of palettes, facing composites (`art/facing/sagat.json` among them), stages, bonus art, recipes and review notes.
- The `png` dependency, from the workspace, `sf-video` and `sf-engine`. Nothing reads or writes PNG files any more. `Cargo.lock` loses `png` 0.17.16 and the packages only it pulled in (`adler2`, `bitflags` 1.3.2, `fdeflate`, `miniz_oxide` 0.8.9 and 0.9.1, `simd-adler32`). No other package changes version.

### Code removed from files that stay

- `render.rs`: the text edits, sprite tints, replacement sprite art, screen shake and sprite-pose capture the overhaul presenter used, and the map pages. `render_frame` is the one entry point. Every layer is drawn as before: the background and foreground read the ROM tilemap (page 0 was the only page without a bank), and a sprite code is its own tile (the facing swaps were empty for the ROM's graphics).
- `romset.rs`: `Assets::sprite_swaps`. `scene.rs`: `SceneState::bg_page` and `fg_page`.
- `sf-engine`: `MachineState::bg_page` and `fg_page`, so its canonical tag is now `MachineState.v2`; the `Bus` fields that pointed at them; and the writes that put a layer back on page 0 in `tasks.rs` (the scroll adds at `0x3b674` and `0x3b682`, and the boot screen's reset). `overlay.rs` has its own `Side` and `Rect` types, which it took from `sf-video`'s call-outs.

### Tests removed (136)

- 16 `sf-video` test files, 124 tests (5 of them ignored for the golden frames that were never copied): `art`, `art_pack`, `background_bank`, `busts`, `callouts`, `ending_screens`, `era_hud`, `era_hud_compact`, `era_hud_compact_arts`, `facing`, `facing_swaps`, `mirror_palette`, `overhaul_compositor`, `rom_stages`, `sprite_bank` and `stances`.
- 9 unit tests in the deleted modules.
- 2 tests in `sf-video`'s `render.rs` tests: replacement sprite art with a tint, and screen shake.
- `sf-engine`'s `art_drawing` (1 test). It drew Ryu's poses from the art pack's recipe file. `pose_grid_entries` keeps its unit tests in `fighter.rs`, and the MAME pixel comparisons check how the ROM poses draw.

### Left for #21

- `docs/research/*super-turbo*.tsv` and `ryu-st-turbo2-throw-trajectory.tsv`, traces from another Capcom game. They are not `sf-video`'s, so #21's audit decides them.

### Test results

- `cargo test --profile suite --workspace --locked --no-fail-fast -j 4`: 104 binaries, 395 passed, 0 failed, 23 ignored. After #18 and #19: 121 binaries, 526 passed, 28 ignored.
- `cargo build --workspace --all-targets --profile suite` gives no warnings.
- `milestone0.py all`: all eight batches passed against the MAME recordings on D:, 301 tests, 0 failed, no skip messages, the same counts as after #18 and #19. The `sf-video` golden-frame tests `frame790`, `frame1500` and `frame2280` are among them (in `boot-attract`), so the renderer stays pixel-exact.

## Milestone-0 check (ticket #21)

### Removed

- `tools/combo_search/intended-loops.json` and `known-loops.json`: the infinite-combo check's lists of the expanded styles' loops (Evil Ryu, M. Bison). Their reader, `tests/infinites.rs`, went in #18 and #19.
- `docs/research/*.tsv`, all eight: traces of Ken, Ryu and Sagat in another Capcom game (the file names say "Super Turbo"). Their readers (the data banks for the other games' moves) went in #18 and #19.
- `crates/sf-engine/src/version.rs` and `build.rs`: the titles of sf1-port's planned editions and the Git hash for its Settings header. Nothing reads them.
- Comments that named the front end, the overhaul, Training or M. Bison, reworded to say what the code does in the 1987 game.
- `full_game_audit::full_game_audit_covers_all_user_stories_decisions_mame_behaviours_and_non_certifications`, ignored since #14: it checked sf1-port's full-game audit document against sf1-port's user stories. This ticket's audit replaces it. The file's other test, which reads the local coverage ledger, stays.
- The two citations in `balanced_roster.rs` now say they are sf1-port documents that were not copied.

### The game library has no file or OS code

The capture and comparison tooling moved out of `sf-engine` and `sf-video` into a new crate, `sf-scenario` (test tooling, never part of the game):

- `sf-engine/src/capture.rs` (writing captures), `run.rs` (capture runs, scenario files, RAM comparisons, scratch folders) and `main.rs` (the capture command line, now `sf-scenario`), moved whole.
- `run.rs`'s power-on machine stayed in the engine as `power_on.rs`, without `PowerOnMachine::from_scenario`, which reads a scenario file. `sf-scenario::run` re-exports it, adds `from_scenario` as the `FromScenario` trait, and keeps every other `run` name.
- `FightMachine`'s checkpoint loaders read the capture's dumps from disk. The engine now has `FightMachine::from_checkpoint(CheckpointDumps, program)`, and `sf-scenario::fixture` reads the dumps (`FightFixture` keeps the old constructor names), along with `machine.rs`'s `fixture_latch` and `fixture_dsw`.
- `MatchConfig::load`, `load_or_default` and `save` moved to `sf-scenario::config` (`ConfigFile`). The engine keeps the text format (`from_toml`, `to_toml`).
- `sf-video::romset` assembles regions from bytes (`assemble_assets`, `assemble_program_rom`, `assemble_region`, `check_files`). The folder loaders it had (`load_assets`, `load_program_rom`, `load_region`, `check_set` and the `_from_manifest` forms) moved to `sf-scenario::romset`, which re-exports the rest.
- `sf-engine` now depends on `sf-video` only. `sf-compare`, `clap`, `serde` and `serde_json` left its dependencies, and `crc32fast` and `serde_json` stay for its tests.

The tests stay where they were, with their names unchanged. `sf-engine`'s and `sf-video`'s tests and examples take the tooling as a dev-dependency, and only their imports changed.

### The audit

`crates/sf-scenario/tests/milestone0_audit.rs` runs in every suite:

- `no_expanded_content_names_remain`: 57 names of the expanded content (netplay, rooms, replays, front end, eras, modes, the extra fighters, other games, the art packs), searched case-blind in every file under `crates/`, `docs/` and `tools/` (not `tools/reference/local/`) and the top-level docs. The phrase "Balanced roster", a core toggle, is allowed. The exceptions, each with its reason, are: this document and the captures record (they record the removals), the audit's own list, the glossary's _Avoid_ entry for "front end", the README's 0.2.0 row (the copy left the announcer out), a test comment saying replay takeover went with replays, and a comment's plain-English "dramatic". An exception that stops matching fails the test.
- `no_expanded_content_files_remain`: no `art/` folder and no image or sound files.
- `the_game_library_has_no_file_or_os_code`: `sf-engine`, `sf-video` and `sf-audio`'s sources contain no file, network, environment, process, thread, clock or console code, and they do not depend on `sf-scenario`, `sf-compare` or `clap`.
- `every_core_toggle_is_off_by_default`: the default configuration is the faithful one, all 13 switches are off, and the diagnostic overlay starts off.

### Test results

- `cargo test --profile suite --workspace --locked --no-fail-fast -j 4`: 107 test binaries, 397 passed, 0 failed, 22 ignored, in 60 s (31 s building). Against #20: `sf-engine`'s library lost its 2 `version.rs` tests and the 3 `run.rs` tests that moved to `sf-scenario`, the audit adds 4, `sf-scenario` brings three binaries (library, command line, doc tests) and `sf-engine` lost its command line's, and the removed `full_game_audit` test was one of the ignored ones (23 before).
- The 48 Python tests of the capture tooling pass.
- `cargo build --workspace --all-targets --profile suite` gives no warnings.
- `milestone0.py all` on fresh recordings: all eight batches passed, 301 tests, 0 failed, no skip messages, in 8,577 s (about 2 h 23 min).

## Our own YM2151 (ticket #65)

`crates/sf-audio/src/ym2151.rs` and `ym2151/` are written for this project. What the chip does, and the tables in `ym2151/tables.rs`, come from ymfm (Aaron Giles, BSD-3-Clause), whose licence text is in `crates/sf-audio/LICENSE-ymfm`. The table of the keys' steps is there from David Viens' analysis, with his permission.

Since #66 the game plays through it. sf1-port's `opm.rs`, which plays through ymfm, is now the reference in `crates/sf-ym2151-diff/src/reference.rs`, less what the comparison does not use.

## Copied (ticket #5)

The runner is new code, with these parts adapted from sf1-port's own runner and sound mixer:

| Here | From sf1-port | How |
| --- | --- | --- |
| `crates/sf-runner/src/pacing.rs` | `crates/sf-host/src/pacing.rs` | Adapted: the pacer and its tests, without the present statistics. New: every-*n*th pacing steps one frame more once the game is a whole frame behind the 60 Hz clock, because on a 360 Hz display missed refreshes slowed the game to 59.66 frames a second. |
| `crates/sf-runner/src/window.rs` | `crates/sf-host/src/gpu_window.rs` | Adapted: the wgpu surface, the frame texture and the present modes, with only the sharp picture at a whole-number scale. Without looks, panels, aspects, frame delay or the window icon. `monitor_hz` and its test are verbatim. |
| `crates/sf-runner/src/sound.rs` | `crates/sf-audio/src/mix.rs` (`GameSound`), `crates/sf-host/src/audio.rs` | Adapted: both sound programs mixed as MAME mixes them, the music CPU on its own thread, and the cpal output. Without the announcer, impact accents, extended tunes, scores, volumes or the pre-roll to a fixture frame. New: the output clock runs up to 0.5% fast or slow to stay 40 ms behind the newest frame, and jumps after a long stall. |
| `crates/sf-audio/src/live.rs`, the feed in `check.rs`'s `TimedChip` | `crates/sf-audio/src/check.rs` (`LatchFeed`, `LatchFrame`, `TimedChip::set_feed`, `ensure_known`) | Adapted: a frame now carries all of its latch writes (none while the game is frozen, two when a freeze ends), so a frame with no write still moves the horizon. The library calls the host's feed and starts no thread. `LatchTimeline::forget_read` is restored. |

The runner's tests check that the music CPU fed live, and the runner's threaded mixer, give the same YM2151 output as the batch run from power-on, sample for sample, over 2,400 frames from power-on through the attract, a coin, a start and the country select.

## Not copied

- **Expanded content:** sf1-port's roster, eras, overhaul, netplay, front end, art and audio packs. In `sf-audio` that is `announcer.rs`, `voice_pipeline.rs`, `impact.rs`, `music_pack.rs`, `tunes.rs` and `score.rs`, and the tests `announcer.rs`, `extended_tunes.rs`, `impact_audio.rs`, `native_scores.rs`, `raw_tunes.rs`, `voice_pack_lines.rs` and `voice_pipeline.rs`.
- **Left for later tickets:**
  - `coverage_ledger.py` was left for the coverage ledger (#8). #8 does not copy it: `crates/sf-ledger`, `tools/reference/coverage.py` and `tools/reference/code_map.py` replace it ([code/data split](reference/code-data-split.md)), and `crates/sf-engine/tests/coverage_ledger.rs`, which ran it, is removed. Its routine tables seeded the ROM address index once.
  - The game program goes with #4, and with it the sound tests that run the game engine: `both_chips.rs`, `effect_hit.rs`, `hit_sound.rs` and `latch_timing.rs`.
  - The sound tests that check the ROM's sound against fight and music captures rather than the service sound test: `fight_samples.rs`, `music_phrase.rs`, `music_power_on.rs` and `music_stops.rs`. They need captures this repository has not recorded yet, and `music_phrase.rs` and `music_stops.rs` also need `check.rs`'s RAM-fixture music run, which was left out with them.
- **Not needed:**
  - `search_win.py`, a search tool for winning inputs that is only needed to make new scenarios. It can be copied later if needed.
  - `frame_data.py`, a lookup of published frame data from other Street Fighter titles, used by sf1-port's expanded content.
  - The tests of those three scripts.
  - `sf-audio`'s `mix.rs` (both programs mixed for the launcher's live output, on a thread) and `main.rs` (its command-line tools, which write WAV files). The sound library may not do I/O or start threads; the runner's mixer (#5, above) is built on the constants kept in `lib.rs`.
  - `sf-audio`'s examples (`compare_samples.rs`, `latch_timing.rs`, `music_phase.rs`, `music_power_on.rs`, `native_round2.rs`, `samples_timing.rs`): one-off diagnostic tools from sf1-port's investigations.
