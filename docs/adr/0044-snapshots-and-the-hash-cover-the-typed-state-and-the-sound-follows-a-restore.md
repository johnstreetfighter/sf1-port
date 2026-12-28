---
status: accepted; seam 7 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM13, #467)
---

# Snapshots and the hash cover the typed state, and the sound follows a restore

Story 30 of #442 asks for snapshots and a hash fit for rollback. The lifted machine already saved and restored its 1987 state and had a gameplay hash. SM9 to SM12 added state, and all of it was in the game's state except the typed fighters. The rules layer's state (`RulesState.v1`), the third fighter (`Fighters.v2`) and the line-up (`Lineup.v1`, in `GameState.v9`) were already saved and hashed. The book of typed fighters (ADR-0041), with any fighter given from outside the ROM, was in neither. A snapshot restored into another machine played that machine's fighters: a given fighter's moves are a place in the book (`MoveTable::Given`), so they named another fighter, or none, and the hash did not see it. The sound had no part in a restore at all.

The maintainer ruled the two questions this left (2026-12-28):

- The book is shared, not copied, and the hash takes a digest of it.
- The sound follows a restore by being given the frames it has not yet played again from the replay. It is not saved with the snapshot.

## The book

The program holds the book as a `SharedBook`: the book, shared by reference between a machine and its snapshots, and its digest. The digest is taken once, wherever a book is made: from the ROM at power-on, when a start seats a given fighter, or when the projection's proofs set one. It covers every fighter's typed data, the ROM's and those given, in their order, and the tables that did not load (`FighterData.v1` and the types under it, `Book.v1`). It does not cover the ROM's layout of a fighter, which is the ROM's. Two books are equal when they are the same book, or when their fighters, and the ROM's layout of them, agree.

A snapshot (`PowerOnSnapshot`, `FightSnapshot`) keeps the book it was saved with. A restore puts it back, so a snapshot restored into another machine plays the fighters it was saved with. The gameplay hash takes the digest (`SharedBook.v1`, in `PowerOnGameplay.v9`), so two machines whose fighters differ in any number hash apart. The book is never walked when a frame is hashed.

The program ROM is still neither saved nor hashed: a machine is restored with the ROM it was made with. A snapshot from a machine on another ROM is not supported.

## The sound

The engine's sound is the sound latch's writes, one frame at a time (`LatchFrame`). The latch's state and its queue are in the game's state, and so are saved, restored and hashed; each frame's writes are not hashed, since they follow from the state. The sound machine (the music CPU and its YM2151, the samples CPU) is the host's, on its own thread, and it only goes forward.

The host gives the game's frames to the sound through a `LatchHold` (`sf_host::lifted_sound`):

- A frame waits a set number of frames behind the newest before the sound hears it.
- A restore drops the waiting frames after the frame restored to, because the replay makes them again.
- A replayed frame the sound has already heard is not heard twice: what came out of the speakers stays.

The sound therefore hears each frame once, in order. When a restore goes back no further than the hold, it hears exactly the frames of the run that was replayed. The shipped rollback engine also keeps the sound from repeating in a replay, with a latch put off until the fight is presented (`FightLatch`). The hold adds that many frames of delay to the sound. The `--lifted` run does not roll back yet, and its sound does not go through a hold.

`LiftedGame` saves and restores (`save_snapshot`, `restore_snapshot`) and gives the gameplay hash.

## Not done

- `FightMachine`, the machine started from a recorded fixture, saves and restores the book too but has no gameplay hash, as before.
- Rollback itself (a session that predicts, restores and replays) is phase 4's, with netplay.

## Shown

- `decomp/crates/sf-engine/tests/restore_and_replay.rs`: a fight of three, with the recovery buffer on and the test fighter of SM9 on P2's side. It lands hits, plays sound, and the rule keeps a press. It is saved, played on, restored and replayed with the same inputs. The replay matches the unbroken run frame for frame, through the read model, the hash, the latch's writes and the presses the rule keeps. That holds restored into its own machine, and restored into another one, a 1987 fight of two with no rule and no given fighter. Nothing is noted.
- The same file: two machines started alike hash the same, and go on hashing the same as they play. A start that differs only in one damage number of the given fighter hashes apart, and so do a different third fighter and the rule off. Before the book was in the snapshot and the hash, the first and the restore into another machine failed.
- `power_on.rs`'s hash test: the book and a third fighter each change the hash, and the live and saved encodings agree.
- `crates/sf-host/tests/lifted_rollback.rs`: a one-player fight is saved, played on, restored and replayed, with the sound behind a hold of 8 frames. It is restored once from 4 frames on and once from 48. Each time, the frames the sound hears are the unbroken run's, each once and in order. The test fails if a restore keeps the waiting frames. A unit test of `LatchHold` shows a replay that differs: the frames already heard stay, and the unheard ones are the replay's.
- The 1987 fight is unchanged: the copied proof passes, with no test skipped for missing data.
