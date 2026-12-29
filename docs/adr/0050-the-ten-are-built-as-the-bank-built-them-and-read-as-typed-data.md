---
status: accepted; Retsu built (CT5b, #500), the other nine to follow (CT5c to CT5e)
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
  - A bank template's handlers are his own rules: a hit that lands his damage entries, and break-ups into his own effects.
  - His reactions are the CPU's records of him, and he has no deeds.
- **A shift is a new own call.** `OwnCall::Shift { down, sound }` moves his grid in the frame it runs, as the bank's pose-origin record did. The jumps' attacks need it to put a strike where its anchor says.
- **His new poses come in as data.** `Poses` names each pose with its grid (first tile, cell size, rows and columns) and its anchor, as the art loader places them. The host is to give them from the art pack (CT5f). The lifted engine's own tests take a copy of them in `tests/fighters/<name>-poses.json`, since the decomp crates have no art. sf-sameness builds them from the shipped recipes and the art pack, and checks that the copy is the same.
- **The era layers are left out.** The bank's SF2, Alpha, ST and later layers, and the throws (an SF1+ rule, CT9), belong to other tickets. The 1987 table has only what the 1987 style plays.

## Checks

- Retsu built, compared with the export's 1987 table in sf-sameness, passes on 29 of its 30 slots. The list of intended differences covers the rest:
  - Slot 46 is the Alpha counter, an era move the bank gives everyone and the 1987 style never starts.
  - Slots 25 and 27 are moves the bank leaves out, which hold his stance here.
- He is no longer in the list's lines for the CPU's tables.
- The check fails when his Kiai Shot's wind-up is a frame longer.
- In the lifted engine, Retsu built on a person's side against the ROM's Ken lands the Kiai Shot from the Hadoken's command for its own damage. It fails with the damage changed by one.
- His jump straight up starts his own jump punch and jump kick. That fails with the apex record ignored.
- The test fighter's shift moves his grid and keeps it there, and fails with the shift off.

## Not done

- Only Retsu. Geki, Joe, Mike, Lee, Gen, Birdie, Eagle, Adon and Sagat follow in CT5c to CT5e, each with any bank record his builder writes that the loader does not know yet. The loader refuses an unknown record, and the build then fails.
- Retsu's moves as played are not compared. The check compares his table, and the table's played moves through the export's frames, but not his jumps' attacks (slots 32 to 38), which only the export's play reaches, nor the Kiai Shot's blast and damage. Ryu's and Ken's moves are played again in the lifted engine and compared with the export's rows; for the ten that waits for the read model to name their moves, which the comparison reads. The tests here show his jump straight up starts his own punch and kick, and the blast lands the damage the builder gives it.
- A template the bank wrote with some handlers of its own and some of the game's is refused at load, where the old port ran both. None of Retsu's mixes them.
- The apex record's landing centre is not read. Only the old port's anytime jump attacks, a later fix, used it.
- The lifted game does not yet seat a built fighter for a player, and does not draw his new poses (CT5f). So the content inventory's lines for Retsu's 1987 style stay open.
