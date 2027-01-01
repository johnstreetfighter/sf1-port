---
status: accepted (CT27, #495, part 2)
---

# Each fighter is drawn in his own palette, and a mirror match's second in his mirror

CT27's second part: each fighter's own palette, and the twelve mirror palettes, on the lifted engine, against the old engine. ADR-0066 took the first part, the ten stages.

The 1987 game draws each fighter in the sprite palette his frames name: Ryu 0, Ken 1, Geki 2, Retsu 3, Joe 5, Lee 6, Mike 7, Gen 8, Birdie 9, Eagle 10, Adon 11 and Sagat 12, the row his ROM table's palette word gives (its word at +0x32). Rows 2 and 4 are the fireballs' and 13 the hit sparks'. A fight of one fighter against himself draws the two alike. The translation gives the second side a mirror palette (`mirror.rs`): in versus and Training under any preset but Faithful 1987 with the full cast on, and in Dramatic Battle whatever the preset, each frame it writes the free row 14 with the fighter's committed pens (`art/palettes/`), copies the last pen from his own row, and points those of P2's 24 object entries that are in his row at 14. His cells in another row, such as Geki's flash in row 4, and every effect, keep theirs.

## Decision

- **His own palette is the ROM's, and the read model names it.** The lifted engine already draws each fighter from his frames. The reading gains `palette`: the row his body is drawn in on the frame, the one his pose's first cell names, or the mirror's slot in its stead.
- **The mirror is given by the direct start** (`DirectStart::mirrored`, a `mirror::Mirror`: the source row, the slot and fifteen pens), for a versus game alone; a one-player start with one is refused. The engine does not ask whether the two are the same fighter: the host does, with the translation's gate.
- **The game keeps it as sf1-port's own state** (`GameState::mirror`, `GameState.v11`), so snapshots carry it and the hash tells it apart, and it holds while the versus match it was given for is played (`stages::versus_played`, the gate the chosen stage uses). A won match and a game over forget it, as they forget the chosen stage (ADR-0066).
- **It is put on the scene as the scene is built** (`MachineState::scene`), never in the original's object or palette RAM. The game reads its sprites as the ROM drew them, the RAM image the MAME comparisons read is unchanged, and with no mirror the scene is as it was. Each of P2's 24 cells in the source row is drawn in the slot, and the slot's row holds the pens and the source row's last pen.
- **The host's gate is the translation's for versus** (`lifted::mirror_for`): from the translation's configuration, under any preset but Faithful 1987, with the full cast on and the versus mode chosen, for a versus start whose two sides, seated or the start's own, are the same fighter. The pens are the fighter's committed file (`sf_video::mirror_palette::for_fighter`).
- **Not lifted:** the translation's Training branches, which draw P2 in the mirror in a dummy fight and the CPU when it plays P2's side, and its Dramatic Battle branch, which draws the ally, or the CPU when the two players are the same fighter. Neither mode is on the lifted engine yet.
- **The shipped game cannot play a mirror match yet.** The binary's `--lifted` run powers on to the attract with no select and no seats, so only a direct start with seats reaches one. The twelve mirror lines of the inventory stay open until a screen seats a fighter against himself.

## The seams the tests sit at

- The engine's direct start, read model, scene and snapshot (`decomp/crates/sf-engine/tests/palettes.rs`), each of the twelve from his ROM table, with made-up pens, since the crates have no art.
- The host's gate (`lifted::mirror_for`), and the lifted game against the old engine (`crates/sf-host/tests/lifted_palettes.rs`): the twelve from their ROM tables on both, under Classic Competitive, whose full cast lets the old engine seat them, at both players' first stance, by the sprite palettes in palette RAM and the rows the drawn sprites are in.

## The differences written down

- **Where a fighter stands.** On the lifted engine a seat starts where its table starts; the old engine walks a fighter seated on the side his table does not start from in from that side (`roster_walk_in`, as read from the code; no test here compares where they stand). So the pictures are not compared whole: the palettes and the rows drawn are, which is what this part is about.
- **The free row outside the match.** The old engine writes row 14 once P2 is on the screen and never restores it, so after a mirror match it keeps the mirror's pens until power-on; the lifted game draws the row as the ROM's whenever no mirror is held. Inside the match the lifted scene holds the mirror's pens in row 14 from its first frame, where the old engine writes them once P2 is on the screen. Nothing is drawn in row 14 at those times, so no picture differs, and at the stance the two agree.
- **The last pen cannot be seen.** All sixteen sprite rows of the ROM have the same last pen, 0x0111, so copying it from the source row changes nothing the tests can see; it is copied as the translation does.

## Shown

- **The engine's tests** (`tests/palettes.rs`, 8):
  - each of the twelve, on either side of a versus fight against another, stands in his pinned row, the row his ROM table's palette word names, and the read model names it; cells are drawn in it, and the sprite palettes in palette RAM are the ROM's;
  - each of the twelve against himself with a mirror: P2 reads the slot and P1 his own row; the slot holds the pens and his row's last pen, every other row is as without the mirror, every object that differs from the same frame without it is a cell of his row put in the slot, and both rows are drawn;
  - given Ryu's row with Ken on P1 and Ryu on P2, all of Ryu's drawn cells are in the slot and none is left in his row; with Ryu on P1 and Ken on P2, the sprites are as without it, so the mirror is the second player's alone;
  - P2's Hadoken, under Definitive Overhaul, with a mirror of the fireball row 2, is drawn the same as without one;
  - a snapshot carries the mirror, restored whole, and the hash tells a mirror match from a plain one;
  - a one-player start with a mirror is refused;
  - a directly started mirror match left idle to its game over and the attract, then begun again with two coins and P2's start, fights with the ROM's row 14 and nothing drawn in it;
  - Ryu against himself with a mirror, won by P1 under Definitive Overhaul, then a challenger who joins the carry-on with a coin and P2's start: the challenger's fight has the ROM's row 14 and nothing drawn in it.
- **The engine's negative controls:** with the mirror never put on the scene, and with it put on every object in the source row, the mirror test fails; with it put on P1's cells, the test of the second player's cells fails, though the mirror test does not; without the won match's forgetting, the challenger's test fails; with neither forgetting, the test of a game begun later fails.
- **The host's tests** (`lifted_palettes.rs`, 3):
  - the gate gives each of the twelve his committed mirror, his file's pens from his own row to row 14, and none under Faithful 1987 with the full cast forced on, without the full cast, outside the versus mode, for Ryu against Ken, or for one player; the start's own Ryu against a seated one is a mirror match;
  - each of the twelve, on either side against another, has the old engine's sprite palettes and rows drawn, his own among them and row 14 not;
  - each of the twelve against himself has the old engine's sprite palettes, the mirror's pens in row 14 among them, and its rows drawn, his own and 14.
  - Both engines are first checked to have seated the fighters asked for: the lifted read model names them, and the old engine's two move tables are their ROM tables.
- **The copied proof** passed 851 of 851, and the one test skipped for missing data is the ruled ledger test. The host's lifted tests and sameness passed 56 of 56, and the lifted set with the audits 176 of 176.
- **The host's negative control:** with the gate giving no mirror, the gate test and the mirror match test fail. With the last pen not copied, nothing fails (the third difference above).

## Not done

- The inventory's twelve mirror lines stay open until a screen seats a fighter against himself (phase 4's select); Evil Ryu's colours wait on CT26; M. Bison's and Kage's are rulings 1 and 2; the tints wait on the styles that have them. The list is for #495's note.
