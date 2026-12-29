---
status: accepted; Retsu built (CT5b, #500), Geki, Joe and Mike (CT5c, #501), Lee, Gen and Birdie (CT5d, #502), and Eagle, Adon and Sagat (CT5e, #503)
---

# The ten are built as the bank built them, and read as typed data

The translation makes each of the CPU's ten a 1987 player fighter in its extended data bank (ADR-0014). A builder for each fighter writes a move table of 64 headers into the fighter's slot, along with its streams, frame records, damage entries, effect templates and routine records. It reuses ROM frames and streams where his moves keep them, and draws new poses from his art recipe. The translation's export (DF8) recorded what those tables play, and the data-against-data check (ADR-0046) compares a fighter's typed data with it frame by frame. So the lifted engine must make the same tables.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The builders are ported as they are.** The lifted engine has copies of the bank's shared helpers that the 1987 tables use: records, poses, boxes, streams, the jumps' tops and the apex record. It also has each fighter's builder, in `fighter_data/bank/`. At load they write the same bytes, in the bank's layout, into a scratch beside the ROM. Rewriting them to give typed data directly would have meant deriving again about 4,300 lines of tuned numbers. Copying them keeps the numbers the same by construction, and the check shows it.
- **They are not fighter files.** ADR-0045 keeps a 1987 fighter's file out of the repository, and each of the ten keeps ROM streams and frames, so each is built from the player's ROM at load.
- **The scratch is read by the loader that reads the ROM.** `build_player(rom, fighter, poses)` writes the table, puts the scratch after the ROM's bytes, and reads it with the ROM-table loader (ADR-0041) in a bank mode. The scratch is then dropped, so nothing in a fight reads the bank's layout. The result is typed data with places and no addresses, for `Book::give`. The bank mode differs from the ROM's in these ways:
  - The table is 64 header pointers, up to the last move it has. A slot the table leaves out holds his stance, and no command starts it.
  - A call into the bank reads its routine record as one of his own (ADR-0049): a spawn, a spawn by strength, a teleport, or a shift. The jump's apex record is the top of a jump, which runs his own jump attacks.
  - The apex record's strength tables and streams are his jump attacks.
  - The special slots' records are his commands, with the 1987 motions of the trackers they name. A charge is refused, since no 1987 handler has one.
  - A bank template's handlers are his own rules: a hit that lands his damage entries, the game's hit scoring as another entry (`OnTarget::Scores`), and break-ups into his own effects. A handler the bank did not write is the game's routine, so a template may have some of each, as Geki's stars do.
  - His reactions are the CPU's records of him, and he has no deeds.
- **A shift is a new own call.** `OwnCall::Shift { down, sound }` moves his grid in the frame it runs, as the bank's pose-origin record did. The jumps' attacks need it to put a strike where its anchor says.
- **His new poses come in as data.** `Poses` names each pose with its grid (first tile, cell size, rows and columns) and its anchor, as the art loader places them. The host is to give them from the art pack (CT5f). The lifted engine's own tests take a copy of them in `tests/fighters/<name>-poses.json`, since the decomp crates have no art. sf-sameness builds them from the shipped recipes and the art pack, and checks that the copy is the same.
- **The era layers are left out.** The bank's SF2, Alpha, ST and later layers, the throws (an SF1+ rule, CT9) and Lee's and Eagle's command normals (Lee's knee-up and dive kicks, Eagle's two-stick and dive thrusts, SF1+ only), belong to other tickets. Sagat's builder writes later moves among his 1987 ones (his Tiger Shots' later timings, the Tiger Uppercut and the Tiger Genocide); his copy leaves them out. The 1987 table has only what the 1987 style plays.

## Checks

- Retsu built, compared with the export's 1987 table in sf-sameness, passes on 29 of its 30 slots. The list of intended differences covers the rest:
  - Slot 46 is the Alpha counter, an era move the bank gives everyone and the 1987 style never starts.
  - Slots 25 and 27 are moves the bank leaves out, which hold his stance here.
- Geki, Joe and Mike built pass on the export's table too, apart from the Alpha counter and the one special slot each leaves out (Geki 25, Joe 26, Mike 27).
- Lee, Gen and Birdie built pass too. Lee leaves out slot 25, Gen 27 and Birdie 25. The bank's Alpha layer for Gen (slots 31 and 37 to 47 but 46) and for Birdie (41, 42, 44 and 45) writes into the same table, and those are listed beside the Alpha counter. The built check counts the listed later-era slots, pinned for each fighter (1, or 12 for Gen and 5 for Birdie).
- Eagle, Adon and Sagat built pass too. Eagle leaves out slot 25 and Adon 26. The bank's Alpha layer writes slots 31, 41, 42, 44, 45 and 47 for Eagle, 41, 42, 44 and 45 for Adon, and 42, 43 and 47 for Sagat, whose own builder writes 31 and 41 (his Tiger Uppercut and Tiger Genocide), and those are listed. Pinned: Eagle 7, Adon 5, Sagat 6.
- With all ten built, the list's lines for the CPU's tables, and the test of them, are gone; each built fighter's table is still checked to be the bank's player table. The list's own tests use Gen's lines.
- The check fails when his Kiai Shot's wind-up is a frame longer.
- In the lifted engine, Retsu built on a person's side against the ROM's Ken lands the Kiai Shot from the Hadoken's command for its own damage. It fails with the damage changed by one.
- His jump straight up starts his own jump punch and jump kick. That fails with the apex record ignored.
- The test fighter's shift moves his grid and keeps it there, and fails with the shift off.
- Built on a person's side, Geki's Shuriken throws a star that lands and scores as the Hadoken. It fails with the star's hit read as the game's alone, which scores nothing. Joe's Dynamite Straight, from 40 pixels in, and Mike's Bison Rush land. So do Lee's Zesshouohken, Gen's Gekiro from 40 pixels in, and Birdie's Bull Head from where the fight starts, with forward held on: his ROM walk rises for its first frames, and the 1987 rules begin no move until it falls, so a command let go of sooner is dropped. Mike and Lee, whose walks do not rise that long, need no such hold. Eagle's Manchester Black lands, and Sagat's High Tiger Shot flies, lands and scores, from where the fight starts. Adon's Rising Jaguar lands from 40 pixels in with down-forward held on to frame 24; let go of at frame 16, he walks and jabs. Whether his walk rises as Birdie's does is not checked.

## Not done

- The built fighters' moves as played are not compared. The check compares each one's table, and the table's played moves through the export's frames, but not their jumps' attacks (slots 32 to 38), which only the export's play reaches, nor their specials' damage and projectiles. Ryu's and Ken's moves are played again in the lifted engine and compared with the export's rows; for the ten that waits for the read model to name their moves, which the comparison reads. The tests here show Retsu's jump straight up starts his own punch and kick, and each built fighter's special lands.
- Points are not compared, and the built fighters score each hit by its own damage entry, as every 1987 hit does. The old port scored a special that strikes for itself (Joe's and Mike's, Geki's Teleport Strike) by its slot's score entry, and may score a bank fighter's normals by Ryu's entries; that is not checked here. Geki's stars score by their record, as the old port's do.
- A special slot's other two flags are not read. Lands by its own hit only names the move for the old port's fight reader and fair CPU. Guarded crouching in the air is set only on Birdie's Bull Head; the old port reads it only with the standard high-low block fix on, so the 1987 rules play it the same.
- Each test plays one special: Geki's Teleport Strike, Joe's Rolling Sobat, Mike's Iron Upper, Lee's Double Kick, Gen's Hyakurenko, Birdie's Bull Horn, Eagle's St. Andrew's Green, Adon's Jaguar Kick, and Sagat's Low Tiger Shot and Tiger Knee are built and load, but no test plays them.
- The apex record's landing centre is not read. Only the old port's anytime jump attacks, a later fix, used it.
- The lifted game does not yet seat a built fighter for a player, and does not draw his new poses (CT5f). So the content inventory's lines for their 1987 styles stay open.
