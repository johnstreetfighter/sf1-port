# Spec check

The project at 0.46.0 against the 38 user stories of the spec (sf1-decomp #1), made on 2026-12-24 to see what is left before 1.0.

**Result: 28 stories are met, 8 are met in part, 1 is not met, and 1 is a stretch goal for after completion.** What is left is readability, leftovers of the copy from sf1-port, and playing on real hardware (#5). The check found no place where the game plays differently from the original.

**Since then**, #56 to #62 have closed the gaps below (0.47.0 to 0.53.0). The table is kept up to date: 37 stories are met, the last of them by the play tests of #5 (0.55.0), and the stretch goal was left for later. That is 1.0.0. The stretch goal, our own sound chips (#64), is met since 1.2.0.

How it was made: the ledger, the dependencies, the tests and the last MAME run (301 tests, 0 failed, and the full suite, 625 passed, both on #55's code) were read, not run again. Three reviewers who had not written the code read it for readability, each a part, and none read every file. Their counts are from text searches. The files not read are listed at the end.

## The stories

| # | Story | Result | Evidence, or what is missing |
| ---: | --- | --- | --- |
| 1 | The whole logic readable without 68000 or Z80 | Met | Every part reads as Rust: the optional fixes' code (G3) since 0.50.0, and the music program (G4) since 0.52.0. The overlay (G1) is gone. |
| 2 | Idiomatic Rust, state in named types | Met | Every group of state is in types, a fighter's state, action and move and the CPU's tables (G5) since 0.51.0. |
| 3 | A native program that plays like the arcade | Met | `sf-runner`; the MAME comparisons, a full one-player and a full two-player game from power-on included. |
| 4 | Point the runner at a ROM set | Met | Folder, `.zip` or `.7z`. |
| 5 | A clear message for a bad ROM set | Met | Missing, wrong-size and wrong-checksum files are named. An unreadable file is called missing. |
| 6 | Windows build | Met | Built on every push, and played with keys and, on 0.54.0, a real gamepad (#5). |
| 7 | Linux build | Met | Built, tested and started on every push, and played on 0.54.1 on a Steam Deck (#5). |
| 8 | No OS code in the game library | Met | None in `sf-engine`, `sf-audio` or `sf-video`. `sf-romset` reads the player's files, and has no public way in for a set already in memory, which a web runner would want. |
| 9 | Controls in a config file | Met | Keys for each player, and the pad's buttons. The left stick is fixed. |
| 10 | Optional fixes by config or flag | Met | `[fixes]` and `--fix`. |
| 11 | Fixes off by default | Met | `every_optional_fix_is_off_by_default`. |
| 12 | Every quirk kept, and marked as deliberate | Met | Since 0.49.0 the optional-fixes page's quirks are marked where they happen too, and a test looks for each fix's name there. |
| 13 | State matches MAME on every frame | Met | The eight batches of `milestone0.py`. |
| 14 | Pixel-exact picture | Met | Screen hashes and full-pixel checkpoints in the same batches; whole-number scaling in the runner. |
| 15 | Sound events, timing and pitch | Met | Every chip write, its clock and the samples in the four service sound tests; the latch in the game's scenarios. |
| 16 | All three programs recovered | Met | 43,862, 3,046 and 420 code bytes, all in pass 2. |
| 17 | Unrun code recovered too | Met | 5,414, 270 and 2 unrun bytes, all in pass 2. |
| 18 | Unrun code checked by differential tests | Met | `sf-m68k-diff` and `sf-z80-diff`. |
| 19 | CPU emulators only in tests | Met | `z80` and `m68k` are dependencies of the two harnesses alone, and a test in each guards it. |
| 20 | ROM address index | Met | Every code byte resolves to a function. |
| 21 | Coverage ledger | Met | `cargo run -p sf-ledger`. |
| 22 | RAM projection in tests only | Met | Behind features the products never turn on, and tests guard it. Since 0.53.0 so is the code that starts from a recording (G6). |
| 23 | The first mismatch is reported | Met | The scenario comparisons and both harnesses name the first difference. |
| 24 | sf1-port's core toggles as fixes | Met | All of them. |
| 25 | New quirks recorded, and offered as fixes where worth it | Met | Recorded in comments, and listed for the owner in [Quirks](quirks.md) since 0.49.0. Three became fixes in 0.54.0. |
| 26 | Faithful with every fix off | Met | Four tests against MAME, and every scenario runs with the fixes off. |
| 27 | A test for each fix | Met | Named on the optional-fixes page. |
| 28 | Types follow the game's concepts | Met | The fighter's numbers (G5), the last exception, are types since 0.51.0. |
| 29 | No speculative APIs or formats | Met | None found. |
| 30 | Assets decoded from the ROM at run time | Met | `sf-video` and `sf-audio`. No Capcom data is tracked. |
| 31 | Milestone 0 before any lifting | Met | #14 to #21. |
| 32 | The ADPCM program first | Met | #8 to #12. |
| 33 | Then the music program, then the game | Met | The lift plan's order. |
| 34 | Automated builds on Windows and Linux | Met | Passing on v0.46.0. They have no ROM set, so the comparisons run locally only. |
| 35 | Free of sf1-port's expanded content | Met | The diagnostic overlay (G1), the last of it, went in 0.47.0. |
| 36 | The glossary's words everywhere | Met | "Untranslated" was put right in 0.48.0, and "toggle", for an optional fix, in 0.50.0. |
| 37 | Our own sound chips | Met | Since 1.2.0 (#64). The YM2151 gives ymfm's samples, and so MAME's; the MSM5205 was this project's Rust already. ymfm is in one test crate. |
| 38 | The sf1-port commit recorded | Met | `0414fe9`, in [provenance](provenance.md). |

## The gaps

**G1. The diagnostic overlay is still here.** `overlay.rs` (1,774 lines) draws hitboxes, input history and a frame meter. It is not part of the 1987 game and is no optional fix, and the spec leaves such tools out. The runner calls it for every picture but has no way to switch it on. It was never lifted: it tells moves apart by number and reads ROM records by hand.

**G2. The best-known quirks are not marked.** The page describes them, but the code that makes them happen does not say it is deliberate. Two of the page's statements also need checking: that the two players guard differently, and that attacks pressed in hitstun and blockstun are thrown away.

**G3. The optional fixes' code was never lifted.** It has the original's register names (50 lines in `fighters/options.rs` and `opponent/options.rs`, and 11 in `fighter.rs`) and picks frames out by bare ROM address.

**G4. The music program needs the Z80 to follow.** 454 calls spend clocks, many as sums with no names, where `samples.rs` names its costs. Some control flow stands for the original's stack. The approved exception covers the layout of its state, not these. The 68000 side has about 42 such sums in the vblank and the inputs.

**G5. Numbers and addresses that should be types.** A fighter's state, action, move and flags are bytes, compared in places with unexplained values. The CPU's tables are copied to a buffer laid out by RAM addresses and then read into types; `no_ram_addresses` misses it because it leaves out the files the constants are in. The next stage and the meter's level are chosen by comparing original code addresses.

**G6. Test code in the product.** Starting from a recording (`scheduler/restore.rs` and what uses it), the comparisons in `sf-audio/src/check.rs`, and the music program's fault injection are compiled into the libraries.

**G7. Comments and documents from sf1-port.** The crate's front page describes early test scenes and links to documents that were never copied; about 30 such documents are named in the source and tests. Many ticket numbers are sf1-port's, and some read as this project's. One is in the config text the engine writes. The branches marked "untranslated" in the music code are, by their comments, places where the original would run off into data or its own stack, not missing code; that wording should say so, a test should show the game never gets there, and the runner should report it if it does. One test, `two_country_select_timeout_and_usa_button_and_opponent_arrays_match_reference`, passes its comparisons and then fails on the wording of two of the missing documents, so it is left out of the MAME run.

**G8. New quirks were never offered as fixes.** The lift marked some 75, and the owner has not been asked which, if any, should become optional fixes.

## Tickets

Published as #56 to #62, in this order, each a release of its own; #5 was done last, in 0.55.0.

1. sf1-decomp #56 **Take the diagnostic overlay out** (G1; done in 0.47.0, which meets story 35). Done when `overlay.rs`, what calls it and its own tests are gone, `frame_meter_and_takeover`'s checks of the game itself are kept, and the MAME run passes.
2. sf1-decomp #57 **Comments and documents that are this project's** (G7; done in 0.48.0). Done when no source or test names a document that is not here or an sf1-port ticket, the crate's front page describes the crate, the music program's off-the-rails branches are named as that and reported by the runner, and the left-out test is back in the MAME run.
3. sf1-decomp #58 **Mark the known quirks** (G2, G8; done in 0.49.0, which meets stories 12 and 25). Done when each quirk on the optional-fixes page is marked where it happens, the page's two doubtful statements are settled against the original, and the owner has a list of the other quirks to choose new fixes from.
4. sf1-decomp #59 **Lift the optional fixes' code** (G3; done in 0.50.0, which meets story 36 too). Done when it has no register names or bare frame addresses, and each fix's test passes unchanged.
5. sf1-decomp #60 **The last numbers and addresses into types** (G5; done in 0.51.0). Done when a fighter's state, action, move and flags are types, the CPU's tables are read straight into theirs, and `no_ram_addresses` covers the use of those constants.
6. sf1-decomp #61 **Name the clock costs and the music program's flow** (G4; done in 0.52.0). Done when each cost is named in one place for each program, the music's control flow reads without the original's stack, and every chip write keeps its clock.
7. sf1-decomp #62 **Test code out of the products** (G6; done in 0.53.0). Done when starting from a recording, the sound comparisons and the fault injection are behind test-only features or in test crates.

## Not read

By the reviewers: `seam/` and the projections; parts of `flow/` (ranking, ending, continuation, attract, select, round, timers, bonus, numbers, objects), of `service/`, `inputs/` and `scheduler/`; the drawing half of `overlay.rs`; `sf-video`'s `decode.rs` and `palette.rs`. These were only searched. The test crates were not judged for readability.
