---
status: accepted; the first of phase 3's first list, in docs/design/2026-12-25-decomp-foundation-design.md (CT1, #469)
---

# A fighter is written in a file, and what a behaviour picks is his data

Story 24 of #442 asks for fighters as typed data with the ROM as one loader. ADR-0041 made them plain Rust types and left a file format to phase 3, where every fighter is rebuilt and has to be written in something.

The maintainer ruled three questions (2026-12-28):

- The file is JSON, read and written through serde.
- Ryu's and Ken's files, and any 1987 fighter's, are written from the player's ROM and never committed. Only our own fighters' files are kept in the repository.
- A fighter read from a file is seated as a given fighter is (ADR-0041): the state names his places, not the ROM's addresses. The 1987 game keeps loading its twelve from the ROM, so the projection, the recordings and the copied proof are untouched.

## The file

- A fighter's file is his `FighterData` as JSON, under a format tag: `{ "format": "fighter.v1", "fighter": { … } }`. A file under another tag is refused, so a later format can be read beside this one.
- Names stay names. A move is its number, and a behaviour is its name (`AttackRoutine`, `StreamRoutine`, `EffectRoutine`). A frame is still named by its fighter, its stream and its place among the stream's frames (ADR-0041); in the file it sits in its stream's list of entries.
- The engine reads and writes the text (`FighterData::from_file`, `to_file`). Where a file lives is the host's, since the engine holds no file code.
- A file is checked as it is read. Every place it names (a move's stream, a go-to, a jump's attack, a reaction) and every damage entry it names (a move's, a frame's, a pick's) must be the fighter's, and every reaction and knock-out a damage entry names must be his. A field the format does not have is refused, so a misspelt one is not quietly dropped; a file in the wrong shape is refused with serde's message, which gives the line, the column and the field, not the record. Otherwise it is refused with a message naming the record, such as `move 0: stream 0, entry 9, which is not there`. The fight never meets a place the data lacks from a file.
- The book's digest (ADR-0044) is taken from the data, so a fighter digests the same whether he came from a file or from Rust. A 1987 fighter the ROM loaded and the same fighter read from a file digest apart, because the book also hashes whether a fighter was given.
- The test fighter (SM9) is now kept as a file, `decomp/crates/sf-engine/tests/fighters/tester.json`. A test checks it is the Rust tester, and writes it again with `UPDATE_FIGHTER_FILES=1`.

## A behaviour's picks

Seating Ryu and Ken from files showed what the given fighter of SM9 had not needed. A 1987 attack's behaviour picks its damage entry by the box it touches and the strength, as an address in the ROM's tables. It picks the stream a guarded attack goes back to the same way. A projectile's behaviour picks its damage too. A fighter the ROM loaded turns those addresses into his typed entries through the loader's layout. A given fighter has no layout, so he took the one damage entry his frame names (SM9's ruling), and a guarded attack sent him back to a ROM address.

Decided under the maintainer's word to take the builder's recommendations on technical decisions: what each behaviour picks is the fighter's data.

- `FighterData` gains `attacks` and `effects`: for each attack and projectile behaviour he has, its `Picks`. These are its damage entries, by their place in his damage, and its streams, both in the order the behaviour names them. The ROM loader fills them from the layout.
- A given fighter's damage is the one his picks give the entry the behaviour picks. The behaviour running is asked first, so two behaviours that name one address each keep their own pick; a projectile's hit, which lands after its attack is over, asks his projectiles' behaviours. A guarded attack goes back to the place his picks give its stream. With no pick for a behaviour, as the test fighter has none, the frame's named damage stands, as SM9 ruled.
- The behaviour's own order is the key, not an address in the data. The addresses are the behaviour's constants, as `routines.rs` keeps a routine's address beside its name. Era fighters, which have no ROM addresses, give their behaviours' picks the same way.
- `FighterData.v2` adds the picks to the digest.

## Two faults found on the way

- A jump's top took the attack it loads from the ROM's fighter its routine was written for (`loaded_fighter(Ryu)`), not from the fighter in the seat. A given fighter's jump attack ran from the ROM's streams, which is why SM9 noted a given fighter has no jumps. It now takes the seat's own data.
- The read model named a given fighter none of the twelve, and gave none of his frames. It now names him from his data (`FighterData.fighter`), and counts his frames by walking his typed streams as the ROM's walk does. A move of one frame, which has no stream, shows its first. A jump's attack, which has no header among the moves, counts from the stream its jump's top loads.

## Proof

- Each of the twelve, written to a file and read back, is the data the ROM loader gave.
- A versus fight with Ryu and Ken read from files plays as the ROM's Ryu and Ken do for 3,000 scripted frames, compared by the read model, with hits, specials and jumps' attacks. With the picks switched off it parts at frame 270, where Ken's jumping heavy punch lands.
- Bad files are refused, naming the record: not JSON, another format, a lost go-to, a move past its stream, a damage entry past the damage, and a pick past the damage.

## Not done

- A file cannot check that a behaviour's picks are as many as the behaviour names, since what it names is read from the ROM. A pick list too short makes the lookup fall back to the damage the frame names.
- A guarded projectile's stream is not looked up through the picks: no 1987 projectile sends its fighter's stream anywhere.
- A 1987 fighter whose behaviours name an address the loader's layout lacks no longer loads; the twelve all do.

- The CPU's ten are written to files and read back, but not seated from files in a fight; that is CT5's.
- Projectiles' templates, animations and boxes still read the ROM; ADR-0047 makes them his data. Their behaviours' picks are typed here, because the damage lookup needed them.
- Commands and strength tables are still the 1987 player handler's (CT4).
