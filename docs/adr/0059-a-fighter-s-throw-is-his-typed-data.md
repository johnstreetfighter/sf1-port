---
status: accepted (CT9a, #512)
---

# A fighter's throw is his typed data

The throws rule (CT9b) needs each fighter's throw: the move he throws with, and the move he plays when he is thrown, which ends with his getting up. The 1987 game has no throws, so the ROM has neither. The translation builds both for every fighter into its data bank. The bank fighters' come from their art. Ryu's and Ken's come from the art when it is given, and from their ROM poses alone otherwise. The being-thrown stream calls three routines of the bank's own: the arc, the slam and the getting up. CT9a puts all of that on the lifted engine as data. Nothing in the fight starts a throw yet.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The throw is a field of the fighter's data.** `FighterData::throws` holds the two headers and the throw's frames drawn turned away. Their streams are named `Throw` and `Thrown`, and the calls are `OwnCall::ThrowArc`, `ThrowSlam` and `ThrowGetUp`. The move numbers are the translation's (`0x27` and `0x3e`). The field is left out of a fighter file when he has no throw, so earlier files still read. The digest now covers the field, so every fight's gameplay hash differs from one taken before this change; hashes are compared only between machines of one build, and nothing keeps an old one.
- **Built by the translation's own writer, read by the lifted loader.** `fighter_data/bank/throws.rs` copies `write_throw_pair` and its two builders. The throw is written into the fighter's slot of the bank, beside the ROM, and the loader reads it in the same pass as his moves, after his moves, jumps and reactions, so none of their places moves. Being the same bytes is what makes the data the translation's, and the check below holds it.
- **Ryu and Ken keep the ROM's addresses.** The ROM loads them as before, with their throws in their slots of the bank, as the translation keeps them. They are at the start of the slot, where the translation's come after its later moves; the check compares them without their addresses. A throw that does not build leaves him without one, as the translation does. The fight will keep a thrower's place in his throw the way it keeps his place in any move. The bytes the typed fighters were read from (`Book::sources`) leave the scratch out.
- **The art's throw moves come from the host.** The engine takes them as `ThrowMoves`, each move's poses by name and the frames each shows for, beside the poses. `sf_host::lifted::throw_moves` reads them from the art's catalogue. The ten built for a player's side need them (`build_player` takes them). Ryu and Ken take them through `Book::from_rom_with_art`, and from the ROM alone through `Book::from_rom`.
- **The three calls do nothing yet.** Only a fighter being thrown calls them, and nothing throws him. The throws rule gives them their work.

## Shown

- Lifted tests: each of the ten built as a player's has a throw whose being-thrown stream calls the arc, the slam and the getting up, in order, and his file reads back the same. Ryu and Ken as the ROM has them have the throw the ROM's poses make, and the CPU's ten as the ROM has them have none. A fighter whose poses lack a pose his throw names is not built, and the pose is named.
- Data against data (`crates/sf-sameness/tests/throws.rs`): for each of the twelve, the translation's bank, read by the lifted loader, gives the same throw as the lifted builder: both headers, the turned-away frames, and every entry of both streams. This holds for Ryu and Ken drawn by the art and from the ROM alone. A negative control fails it: Retsu's being thrown with its first pose in the air held a frame less.
- The copied proof: 783 of 783 passed, with the one ruled data skip.
- The lifted engine's copies of the ten's throw moves (`tests/fighters/*-throw.json`) are the art's, held by sf-sameness as their poses are.

## Not done

- Nothing starts a throw: the input, the tech, the slam's damage, the getting up and the throw invulnerability are CT9b's, and the one target in a line-up is CT9c's.
- The host does not yet give Ryu and Ken their art's throws in a fight. CT9b does that where the host first needs them.
- Throws of the later styles are left out: Super Turbo's, the Raging Demon, Evil Ryu's, and the partnered throws of a line-up. They come with the era styles.
