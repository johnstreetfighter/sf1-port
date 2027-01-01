---
status: accepted; the second of phase 3's first list, in docs/design/2026-12-25-decomp-foundation-design.md (CT2, #470); an entry names one or more styles, and the SF1+ style is checked, since ADR-0064 (CT10c, #518)
---

# Data against data is one check, with a written list of intended differences

Story 38 of #442 asks that every fighter we rebuild on the lifted engine be held against the translation's export of him as built (DF8, `docs/reference/fighter-export/`), so that a difference is either fixed or meant. Before this, three tests compared parts of the export, each in its own way: SM2's played moves for Ryu and Ken (in sf-host), and SM7's and SM8's tables for Ryu and Ken and for the CPU's ten (in the engine's tests). Each kept its allowed differences in its own code. Every content ticket after this one needs the same comparison for the fighter it builds.

## The check

`sf_sameness::check(fighter, style, data, played)` compares a fighter, as the lifted engine has him, with the export's style of him, by the style's name (`Arcade1987 / Standard`, its revision and its loadout; a revision alone names several):

- **His table**: each move the export's table walk read, his frames along the move's primary path (their boxes, their ticks, how many) and how the path ends, whether or not the frames differ. The walk is SM7's, now the crate's. A move of his the export's table does not have is a difference too.
- **His moves as played**, when the caller gives them: each move played on the lifted engine and read through the read model alone, game frame by game frame, against the export's play of it. The playing is SM2's, now the crate's (`played`): a versus fight, the export's far place and its presses. The caller plays them, so a ticket can give the check its own fighter's moves under its own rules.

It returns a `Report`: how many moves it compared, every `Difference`, each with the reason of the intended difference that covers it, if one does, and the listed differences it did not find. A difference names the fighter, the style, the move's slot and name, the field (`frames`, `end`, `no-such-move`, `not-in-export`, `played`, `reading`, `never-came-out`, `lands-sooner-in-the-air`, `lands-sooner-on-the-ground`), the frame where they part, and what each side has there, by box name (`tight`, `attack`). It holds no address. A move played keeps every way it differs: a misread does not hide a box that differs. A check fails on any difference no intended one covers, on a listed one it does not find, and on a table of which it compared nothing; `Report::failure` says the first.

## The list

The intended differences are one written list, `docs/reference/fighter-export/intended-differences.json`, kept beside the export. Each entry names a style (one or more, since ADR-0064) and a field, and may name fighters (left out, every one), with its reason. It names its slots one of three ways: one by one (`slots`), each of which must differ; as a set (`any_of`) or from one on (`slots_from`), any of which may differ and one must; or not at all, any slot, one of which must. A listed difference the check does not find is stale, and fails it, so the list says no more than differs, as the CPU test's exact slot lists did. The list is read strictly: an entry with a field it does not have is refused. It starts with the differences the three tests allowed in code, each with the reason their comments gave:

- Ryu's and Ken's moves in the air land a frame sooner than the translation's (SM2).
- The CPU's ten's export tables are the old port's data bank's: slots 4 to 8 its own (Sagat's 4 to 11), 9 to 11 ending at the CPU's follow-up, Geki's slot 12 past his teleport, and the bank's slots from 13 on (SM8).
- New with ends compared where frames differ: where a bank slot holds its own move, its path ends as that move's does (17 slots of the ten, all among those above).

## Decided under the maintainer's word to take the builder's recommendations

- **Its own crate, `crates/sf-sameness`.** The check reads the translation's export and plays through the shipped host's loader, and its played moves use the translation's presses and its Definitive Overhaul rules. None of that belongs in the copied engine, so it is not in `decomp/`. When the translation goes at cut-over, the export stays as the record, and the presses and rules move with it.
- **The list is JSON, beside the export**, as fighter files are (ADR-0045): data a ticket adds to, not code.
- **The old tests moved, not wrapped.** `crates/sf-host/tests/lifted_moves.rs` is gone; its two tests are the crate's `the_check` (under the export's rules) and `the_1987_game` (every fix off, and the fixes that make each changed move the export's). The engine's `ryu_and_ken_agree_with_the_fighter_export` and `the_cpu_s_ten_agree_with_the_fighter_export` are gone from `fighter_data.rs`; the CPU's ten pass the check on their tables, and the tests still hold that the export read the ROM's table for Ryu and Ken and the bank's for the ten.
- **`the_1987_game` allows what the list allows, and names its fixes itself.** Its `changed_by` is not a difference between fighters' data: it says which of our fixes, turned on in the 1987 game, make each changed move the export's, so it stays the test's. Positive edge is among them, though the export's 1987 seat plays without its attacks on the press (ADR-0064).
- **Two negative controls:** Ryu's standing frame with its tight hurtbox moved a pixel fails the check at slot 0, frame 1, `tight`; and Ryu's moves played in the 1987 game, which the export did not play, fail it at the first that differs (20 of his 54 differ, the first his cr.HK's attack box at game frame 10).

## Proof

`cargo nextest run -p sf-sameness` runs 7 tests, all passed, none skipped, with the ROM set present. The copied proof passes with every addition off; its run and `cargo data-skips` are in the handoff.

## Not done

- The 1987 and SF1+ styles are checked, the SF1+ one against the lifted engine with no style seated (ADR-0064), and since CT11 seated in SF1+, which changes nothing the check compares (ADR-0065); the lifted engine plays none of the export's other styles yet. Each content ticket checks its fighter in its style.
- The CPU's ten are checked on their tables in both styles, and since ADR-0064's second part on their SF1+ moves as played, seated directly against Ken. Their 1987 moves as played are not checked. The export played them, but the read model gives Eagle's slot 29 its SF1+ name, and the 1987 seat, which leaves Lee's and Eagle's command normals out, comes with CT11 (#479) (ADR-0050, ADR-0064).
- The export's projectiles and cancels in its played frames are not compared (SM2 left them out too); projectiles are CT3's.
