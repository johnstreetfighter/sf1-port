# The copy of sf1-decomp v1.2.0

Everything in this folder except this note is sf1-decomp at tag `v1.2.0`, commit `efe8427897c32bbcc492f879fc40dd9709178d1a`. It was exported with `git archive v1.2.0` and copied in by DF3 (#445), as ADR-0037 and the move's design (`docs/design/2026-12-25-decomp-foundation-design.md`) decided. sf1-decomp stays the owner's private project and is not tracked from here. The copy grows in this repository.

Its documents, ADRs (`docs/adr/`, with their own numbers) and glossary (`GLOSSARY.md`) are here as they came. sf1-port's own ADRs are in the repository's `docs/adr/`. Where the two vocabularies differ, sf1-decomp's terms win for the 1987 core, and `CONTEXT.md` holds the rest.

## What was changed, and why

DF3 changed nothing beyond names and paths:

- **Its workspace files are kept as records, not used.** sf1-port's root `Cargo.toml` is the workspace, and a second workspace root here would conflict with it. So sf1-decomp's `Cargo.toml` is renamed `workspace-v1.2.0.toml`, and its `Cargo.lock` is renamed `Cargo-v1.2.0.lock`. The crates are members of the root workspace, and the root `Cargo.lock` resolves them.
- **Four package names clash with the translation's crates.** Until cut-over they are named:

  | Folder | Package |
  |---|---|
  | `crates/sf-engine` | `lifted-engine` |
  | `crates/sf-video` | `lifted-video` |
  | `crates/sf-audio` | `lifted-audio` |
  | `crates/sf-compare` | `lifted-compare` |

  The copied crates that depend on them name them by their plain names through `package =`, so their source is unchanged. The four crates' own tests and examples, and `lifted-compare`'s binary, name their crate `lifted_engine`, `lifted_video` and `lifted_compare`. The guard tests' searches for `sf_engine::projection` and `sf_engine::seam` in other crates' source keep the plain name, because that is what those crates write. `lifted-compare`'s CLI test runs `CARGO_BIN_EXE_lifted-compare`.
- **Version and dependencies.** Each crate's `version.workspace = true` became `version = "1.2.0"`. The root workspace's own version is sf1-port's. `zip` and `sevenz-rust2` were added to the root's workspace dependencies, pinned exactly as before.
- **The lockfile tests** of `sf-z80-diff`, `sf-ym2151-diff` and `sf-m68k-diff` read the root `Cargo.lock` (`../../../../Cargo.lock`).
- **Links to sf1-decomp's own tracker**, which is private, now read as plain text: `sf1-decomp #13`, not a link. `docs/provenance.md` names the owner's `sf1-port` without the account.

## The guards' scope here (DF4, #446)

The copied guard tests read paths relative to their own crates. So their scans of names, file and thread code, RAM addresses, comment labels and the test-only seam and projection already stay inside `decomp/`, and they don't reach sf1-port's own crates. DF4 changed the scope of two checks:

- **`sf-scenario`'s `milestone0_audit`** scans `workspace-v1.2.0.toml` where it scanned `Cargo.toml`. It skips a file it cannot read, so after DF3 it had quietly stopped scanning the manifest.
- **The lockfile tests of `sf-z80-diff`, `sf-ym2151-diff` and `sf-m68k-diff`** check the copied crates and every package they reach, not the whole lockfile. The lockfile also holds the translation's crates, and its `sf-audio` builds ymfm, which the lifted engine never reaches. The product names they check are `lifted-audio`, `lifted-engine` and `lifted-video`.

Inside that scope no guard is weaker. Each plant below was made in a lifted crate, failed its guard, and was taken out again:
- an expanded-content name;
- a `std::fs` call;
- a RAM address in game code;
- a mention of the 68000 seam in `lifted-video`'s source;
- `ymfm-sys` as a dependency of `lifted-audio`.

## Tests that skip for missing data

The copied tests look for the ROM set and the MAME recordings under `decomp/tools/reference/local/`, which `decomp/.gitignore` keeps out of git. A test that finds them missing prints a line starting `skipping:` and returns, so nextest counts it as a pass. `cargo data-skips` (`tools/data-skips`) reads the two passes' JUnit files and prints how many tests did that, by package. `--list` names each one and its reason, and `--deny` exits with a failure if any skipped. With no data here, 458 of the copied crates' 656 tests skip. The 21 `#[ignore]`d tests, which need captures that `tools/reference/milestone0.py` makes, are nextest's own skips.

## The run with the recordings (DF5, #447)

On the maintainer's desktop, `decomp/tools/reference/local/` is made of links to sf1-decomp's own data, so nothing is copied:
- `roms` and `coverage` are junctions to sf1-decomp's `tools/reference/local/roms` and `coverage`.
- `captures` is a real folder that holds one junction per capture, to `D:\sf1-decomp-captures-kept` (264 captures) and `D:\sf1-decomp-captures` (the boot and sound-test captures, 10). The 264 64-byte `.key` files are copied into it.

The folder holds junctions, so it must never be removed with a forced or recursive delete. That would follow the junctions and delete the recordings. Unlink each junction first.

On `bfbd8dc`, all 674 copied tests ran, the 21 `#[ignore]`d ones included (`--run-ignored all`). All 674 passed, 0 failed, and nextest skipped none. One test skipped for missing data: `full_game_audit`'s `local_ledger_json_confirms_zero_untranslated_and_complete_note_dispositions`. It reads `local/coverage/ledger.json`, which only sf1-port's translation-era `tools/reference/coverage_ledger.py` writes. sf1-decomp never had that script, and the maintainer ruled the test a leftover. So `cargo data-skips --deny` fails on that one test until a later ticket settles it.

## Code from the runner taken into the host (DF6, #448)

`sf-runner` stays as copied, for its own tests; it is not the shipped host. Three pieces of it now also live in `crates/sf-host`, for the game's `--lifted` run:
- `pacing.rs`'s catch-up: once every-*n*th pacing falls a whole frame behind the 60 Hz clock, the next present steps one frame more. It is in sf-host's shared pacer, so the shipped game has it too (the maintainer's ruling).
- `sound.rs` is `sf-host/src/lifted_sound.rs`, with only the crate paths and the program name in two messages changed. The shipped game's own sound path (`sf-host/src/audio.rs`) is untouched.
- `game.rs` is adapted as `sf-host/src/lifted.rs`: it takes the host's `FrameInputs` and returns the shipped picture path's `Frame`. It always runs the faithful match configuration, so the optional fixes stay off.

## The three optional fixes only sf1-decomp has

The three are: a knock-out on the last tick of TIME counts, shurikens are aimed, and bonus blocks pay in full. They are off, as every optional fix is by default (`OptionalFixes::faithful()`). Nothing in the shipped game reaches them. `sf-runner`, the only place a player could switch them on, is not sf1-port's host, and the `--lifted` run has no switch for them.

## The seams (phase 2 of #442)

Phase 2 opens the lifted engine at named seams, each with its own sf1-port ADR, and each shown not to change the 1987 game. What each one adds to the copy:

- **The read model** (SM1, #455; ADR-0038): `sf-engine/src/read.rs`, and `PowerOnMachine::read()` in `power_on.rs`. It reads the state in types and changes nothing. `Fighter::middle` in `fighters/pose.rs` is now `pub(crate)` for it. The engine's own `seam` module and feature, the differential harness's entry, keep their name.
- **Named behaviours** (SM4, #458; ADR-0040): `sf-engine/src/routines.rs` is new, and has the addresses of the frames' attack routines and the effects' collision routines, each by name. `Fighter::hit_function` in `fighters/state.rs` and the effect's `on_target`, `on_attack` and `on_projectile` in `display/state.rs` hold `Handler`s, made from the bytes as they are read. `attack` and `strike` in `hits/attacks.rs`, `effect_hits` and `effect_against_projectile` in `hits/projectiles.rs`, and the balanced roster's CPU damage table dispatch on the names, with no arm for an address they do not know; a call with bytes no name maps is noted as an untranslated branch by `Bus::routine`, as an unknown address was before. Nothing that plays the 1987 ROM changed.
- **The CPU's ten typed** (SM8, #462; ADR-0041): `fighter_data` loads all twelve fighters; a CPU fighter's records of reactions and the streams of the CPU's deeds come from the CPU's tables (`opponent::cpu_fighter`), and Joe's unstarted crouch has no stream. A CPU fighter's reactions, his attacks' damage and his shurikens' damage are read from his typed data. A stream call whose bytes name no routine ends the typed stream, and the layout keeps the bytes, so a fight notes them where it comes to the call (the tampered ROMs of the scene tests). `TournamentFighter::ALL` is new, and `FighterData::jump_attacks` is an `Option`. Nothing that plays the 1987 ROM changed.
- **A fighter from outside the ROM** (SM9, #463; ADR-0041): the state's stream entries, the spins' frames and the resumes are an `At` (a ROM address or a typed place), and a player's moves a `MoveTable` (a ROM table or a fighter given to the book). The twelve keep their addresses, so the projection, the checkpoints and the recordings are unchanged; a place projects as 0. A typed frame or header names its damage, and the loader fills it for the twelve from the entry their routine picks first; the fight takes a given fighter's damage from it and a 1987 fighter's from the routine, as before. `Book::give` and `PowerOnMachine::start_fight_with` put a given fighter on P1's side of a direct start. `FighterData` has a name and an optional `TournamentFighter`. Nothing that plays the 1987 ROM changed.
- **Any side, any fighter** (SM10, #464; ADR-0041): `direct::Seat` and `PowerOnMachine::start_fight_with` seat the people's sides with any of the twelve or a given fighter. A person's reactions come from his own fighter's typed data, and the anytime jump attack fix picks Ken's by the table; the ROM's records are still read by side where a fighter has no typed data. A person's stick or button that picks a move his fighter does not have starts nothing (`start_own`, `pick_attack`), and on a person's side the CPU's follow-up goes on to the move's end. Nothing that plays the 1987 ROM changed.
- **The rules layer** (SM11, #465; ADR-0042): a `rules` module the engine calls at named points, with its own state (`RulesState`) in the program, the bus and both machines' snapshots. sf1-decomp's `recovery_input_buffer` fix moved into it (`rules::recovery_buffer`), out of `FixState`, under the same switch and window; a kept press is now forgotten when a round's fight begins. The harness's bus (`sf-m68k-diff`) lends it an empty state. Nothing that plays the 1987 ROM changed.
- **A fight of more than two** (SM12, #466; ADR-0043): a line-up in the game's state seats a third fighter (`FighterSlot::Third`, `Fighters.third`), unprojected. With no line-up every new path is skipped. Changed in the copy: in a line-up the CPU's player has its own place in the options' and rules' state (`Bus::place_of`, which replaces `PlayerId::slot`), and without one it shares P2's as before; `swap_places` takes the two fighters it swaps; `cpu_decide` runs for a given player (`decide_for`); the read model gives three players, the third none in 1987's fight.
- **Snapshots and the hash** (SM13, #467; ADR-0044): the program holds its book as a `SharedBook`, the book and its digest, taken once. Changed in the copy: `PowerOnSnapshot` and `FightSnapshot` keep the book, and a restore puts it back; the gameplay hash takes the digest (`PowerOnGameplay.v9`); `FighterData` and the types under it, and `BTreeMap`, have canonical encodings. Every hash value changes; no test pins one.
- **Typed fighters** (SM7, #461; ADR-0041): `fighter_data` is new: Ryu and Ken as typed data, and `fighter_data::rom`, which loads them from the ROM with a layout of where each thing is there. `Program` and `Bus` carry the loaded `Book`. `fighters/data.rs` gives the fight a fighter's header, stream entry, frame and damage entry from the typed data where it has some, and from the ROM for the others; `take_header` and `take_frame` take typed values; the stream calls are given their byte; the jump's top and a hit's reaction read the typed attacks and records. `routines` is public, for the typed fighter's names. `PowerOnMachine` has `clear_rom` and `set_book` under `projection`, for the proof. The differential harness runs with no typed fighters. Nothing that plays the 1987 ROM changed.
- **Named outputs** (SM6, #460; ADR-0040): `routines.rs` has `OutputRoutine`. `switch_on` in `service/outputs.rs` dispatches on it, made from the entry's bytes by `Bus::routine`, where an address it did not know had been `unreachable!`; `routines` there gives the entries for the check at load. Nothing that plays the 1987 ROM changed.
- **Named stream and animation calls, and the check at load** (SM5, #459; ADR-0040): `routines.rs` has `StreamRoutine` and `AnimationRoutine` too. `stream_call` in `fighters/calls.rs` and `call_from_stream` in `display/effects.rs` dispatch on them, made from the entry's bytes by `Bus::routine` in `fighters/moves.rs` and `next_effect_frame`; `frames_to_landing` in `fighters/options.rs` asks for the landing's call by name. `sf-engine/src/known.rs` is new: it walks the ROM for what its records call. For it, `calls::reach` (with `teleport_place`, which `teleport` now uses) and `attacks::reach` say where each routine goes, and `opponent/tables.rs`, `flow/mod.rs`, `flow/continuation.rs`, `display/intros.rs`, `hits/projectiles.rs` and `balanced_roster.rs` give the deeds' streams, the move tables, the effects' templates and the frames made to hit. `projectiles::reach` and `HitReach` (in `hits/`) say where each hit goes, with the damage entries it takes (`guarded_entries`), and `hits/damage.rs` gives their reactions' streams (`record_of` and `record_stream`, which `react` now uses). `Normal`'s `by_strength` flag is now a count of `strengths` (2 for the crouching kick, 3 for the crouching punch and the jumps). `opponent/tables.rs` gives the moves the CPU can start (`moves_started`), and `cpu_follow_up` and `show_effect` use `past_the_end` and `game_over_entry`. `Rom::long`, the header's and an effect template's offsets, the moves in a table, `END_SIZE` and `ROUTES` are named constants. Nothing that plays the 1987 ROM changed.
- **A direct start** (SM3, #457; ADR-0039): `sf-engine/src/direct.rs`, and `PowerOnMachine::start_fight` and `random_state` in `power_on.rs`. `flow::start_directly` does what a credit, a start button and the country select leave; for it `flow/start.rs` splits the start screen's set-up out of `open` as `set_up`, `flow/select.rs` gains `leave_directly`, and the scheduler gains `sleep_task`. `fighters/layout.rs` corrects Retsu's move table to `0x16e6c`, and `TournamentFighter::of_moves` in `read.rs` is `pub(crate)` for the check of every route's opponents. `direct::proof` (feature `projection`) gives the tests in `tests/direct_start.rs` what the comparison leaves out, and `PowerOnSnapshot::encode_gameplay` is open to that feature too. Nothing that plays from a coin changed.
- **Moves and boxes** (SM2, #456; ADR-0038 amended): the read model names the fighter, the move and its frame, and the boxes. `fighters/layout.rs` now names all twelve move tables, and `fighters/frame_options.rs` and `fighters/moves.rs` take theirs from there. `fighters/calls.rs` gives the jump attacks' streams (`JumpAttacks::of_moves` and `streams`), and the `calls` module is `pub(crate)` for it; `streams` and `jump_top` find an attack's entry and its stream by the same two helpers, `JumpAttacks::entry` and `stream`, which do the arithmetic `jump_top` did. Nothing that plays changed.

## The content (phase 3 of #442)

Phase 3 rebuilds the game's content on the seams. What it changed in the copy:

- **Fighter files** (CT1, #469; ADR-0045): `fighter_data::file` reads and writes a fighter's typed data as JSON (`fighter.v1`), checked as it is read; the engine gains `serde` and `serde_json` as dependencies. Changed in the copy: `FighterData` gains `attacks` and `effects`, each behaviour's picks (`FighterData.v2`); a given fighter's damage and guarded-attack stream come from his picks; a jump's top takes its attack from the seat's own fighter, not the routine's (`loaded_fighter` is gone); the read model names a given fighter from his data and walks his typed streams for his frame; `SharedBook::digest` is public. The value types, `TournamentFighter`, the routines and `Sprite` derive serde's traits, and the routines `PartialOrd` and `Ord`; `Handler::named` is visible in the crate; the typed data refuses fields it does not have.
- **Data against data** (CT2, #470; ADR-0046): the export comparisons of the twelve's tables (`ryu_and_ken_agree_with_the_fighter_export`, `the_cpu_s_ten_agree_with_the_fighter_export`) leave the engine's `tests/fighter_data.rs` for the check in `crates/sf-sameness`, with the export's differences in its written list. Nothing in the engine's code changed.
- **A fighter's effects are typed** (CT3, #471; ADR-0047): a fighter's effect templates and their animations load as his data (`FighterData::templates`, `animations`), and the effect runner (`display/effects.rs`) reads them, falling back to the ROM's bytes for the game's own effects. An effect's stream and loop start are `EffectAt`, the ROM's address for a fighter the ROM loaded, so the projection and the recordings are unchanged; `Effect.v2` hashes it. The check at load walks the typed effects. The read model gains the projectiles in the air.
