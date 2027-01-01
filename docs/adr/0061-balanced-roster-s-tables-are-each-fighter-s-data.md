---
status: accepted (CT10a, #516)
---

# Balanced Roster's tables are each fighter's data

The lifted engine inherited Balanced Roster (`balanced_roster`) as one of sf1-decomp's optional fixes. Its tables were global, named by where the 1987 ROM has a frame, a move table or a damage entry, and the fight looked each one up by address as a move began or a frame loaded. A fighter built for a player's side has no 1987 move table, so it took none of the changes to its moves. The translation's bank Joe and Geki do take them. CT10a makes the tables each fighter's typed data (ADR-0050).

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **`FighterData` gains `balanced: Balanced`** ("FighterData.v7", with "Balanced.v1" and its parts in the digest). It holds what the balanced roster changes of him:
  - `starts`: his moves as each begins (`MoveStart`: a hold, safe from hits, the inner and outer boxes), by move.
  - `frames`: his frames as each loads (`FrameChange`: the three boxes, the body's front, a hold, flags gained, losing its safety, and whether a jump's time in the air takes its hold), by his own place for the frame.
  - `damage`: the health a hit takes from a damage entry of his, by the entry's index among his.
  - `cpu_hits`: the health his attack takes as the CPU's, inner box and any other, by the attack's behaviour.
  - `second_strike`: the move whose second strike has its own stun, and the frame it comes after, or none for every frame.
  A fighter file may carry it. A file without it keeps the default, which changes nothing.
- **The loader gives each fighter his own** from `balanced_roster`'s tables, which keep naming the 1987 frames and entries by address:
  - each of his frames, and each damage entry of his, that the tables name, by his place or index for it;
  - each of his attacks' behaviours the CPU table names;
  - the move starts by fighter: Ken's, to match Ryu's, from the ROM's table only, and Joe's guard and Geki's walk forward from the ROM's table or the one built for a player's side, as the translation's bank fighters take them;
  - Joe's second strike, after the first strike's last frame on the ROM's stream. A Joe built for a player's side runs that stream too, so his first strike now keeps its own stun, as the translation's bank Joe's does. It had the second strike's on every frame of the move.
- **Ken's holds and the Shoryukens' falls join the tables.** The translation writes them in its code, `apply_shoto_frame_symmetry`, and they were in the lifted engine's code as well. Each frame now has one change, the patch's merged with these, in the order the translation applies them: Ken's hold first, then the patch's.
- **The fight reads the fighter's data** in place of the tables: as a move begins, as a frame loads (by the frame's place), for a jump's time in the air, for a hit's damage (by the entry's index), for the CPU's damage, and for the second strike's stun. With the fix off it reads none of it. A fighter with no typed data, which no fight of the twelve or of a built fighter has, takes nothing from the balanced roster. A hit takes its damage from the attacker's own entries, so a fighter made to fire another's projectile, which only a test does, keeps that entry's 1987 damage. The translation sets it by the entry, whoever fires it.
- **A built fighter takes every change his frames reach.** Where a stream of his runs the ROM's frames, as the built Joe's kick into a straight does, those frames take their patches, as the translation's bank fighters' do. Before, a built fighter took none.
- **The translation names what its code wrote inline**, so the check can read it: `ken_even_hold`, `shoryuken_fall`, `ken_move_start`, `special_damage` and `GEKI_WALK_TIGHT` in its `balanced_roster`, which its fighter code now calls. It plays as before.
- **The book can say where the ROM has a fighter's place and damage entry** (`Book::rom_address`, `Book::damage_address`), and an attack's behaviour its address (`AttackRoutine::rom_address`), so the check can compare data against the translation's tables.
- **Logic stays where it is for CT10b:** the chip of 1, the CPU's cap of 12, the single-hit Shoryuken and Tatsumaki, the Shoryuken that can be guarded, and the P1 and P2 likeness. The translation also gives five chip entries 1 whether or not the hit was guarded (`effective_entry_damage`); that is CT10b's to compare.

## Shown

- `crates/sf-sameness/tests/balanced_roster.rs`, the lifted engine's data against the translation's tables:
  - Every frame of the twelve fighters' takes the translation's change of it: its patch, Ken's hold and a Shoryuken's fall, merged, and a frame the translation does not change has none. Every patch in the translation's table is some fighter's, and the one frame whose hold a jump's time in the air takes is Ken's forward jump kick's.
  - The CPU damage of every attack the fighters have is the translation's. The translation's is a function, with no list of its own, so this is checked for those attacks only.
  - Ryu's and Ken's light attacks and specials, and Sagat's Tiger Shot, take the translation's damage, and no other entry is changed.
  - Joe's second strike is the translation's, and no one else has one.
  - Ken's standing medium kick and Shoryuken begin with the translation's hold and safety, and no one else's move does.
  - Joe's guard and Geki's walk forward begin with the translation's boxes, as the ROM has the two and as each is built for a player's side. The built Joe's second strike comes after his first.
  - The built Sagat's Tiger Shot takes its damage, and the light attacks he is built with from Ryu's entries take theirs.
  - A Ken hold changed in the lifted engine's table makes the check fail.
- `decomp/crates/sf-engine/tests/the_ten.rs`: the built Joe's kick into a straight, close in, keeps its first strike's stun (it had the second strike's, which CT8c's test took for the translation's), and from 108 px its trimmed straight misses where the 1987 one hits.
- `decomp/crates/sf-engine/tests/damage_timer_and_ai_fixes.rs`: Ryu made to fire Sagat's Tiger Shot keeps its 1987 damage with the fix on.
- The copied proof ran 798 tests with every addition off: 796 passed and only the ruled skip was missing data. The two that failed, the built Joe's stun and Ryu's fired Tiger Shot, are the tests changed above, which pass, with the rest of their files and the text audits. The translation's balanced roster, damage and Shoryuken tests passed after it named its literals (148).
