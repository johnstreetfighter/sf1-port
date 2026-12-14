# Release 2.0.1: draft plan and notes

Status: **tagged.** The maintainer approved shipping the controller fix alone; `v2.0.1` was tagged on `release/2.0.1` at `51a056b` and pushed on 2026-12-13. #354 goes in a later patch.

## What's in it

Main has 106 commits since v2.0.0, most of them unreleased 3.0 work: the roster widening, the new select screen, and Evil Ryu and Bison hidden behind `RELEASED_WAVES = 0`. A patch should not carry that. The plan is a release branch cut from `v2.0.0`, with only the fixes cherry-picked onto it.

**Proposed contents:**
- **#343, the controller fix:** `f624867`, `fc4e736`, `d6749ae`, `95a133d`.
- **Decided (2026-12-13): the controller fix alone.** Birdie's SF5 fixes, #278 and #279, go in 2.0.2 with #277.
- *(Not in 2.0.1)* Birdie's SF5 fixes, #278 and #279. The Hanging Chain hits where it's drawn, and Break Time leaves the peel and can:
  - `932bc5f`, `0651901`, `b445690`, `ec4b642`, `a7a612d`.
  - They change SF5-style gameplay, so replays and online play are only compatible between players on the same version, as with any gameplay patch.

**Moved to 2.0.2:** the Fair CPU work on `wip/277` (unreviewed and untested), and Birdie's #278 and #279.

**Also for 2.0.2 (decided 2026-12-13):** the #354 guard (a human-played Sagat on a CPU table stops the engine; not reachable from the menus), and FILL (#352: `849c122`, `b3e7475`), cut from `release/2.0.1` the same way.

**Also for 2.0.2 (decided 2026-12-14):** the Steam Deck note in the Linux QUICKSTART (`7ac2778`: the built-in controls need Steam's Gamepad action set), and #357, an in-game notice when the Desktop action set is driving the controls.

## Steps (once approved)

1. Cut `release/2.0.1` from `v2.0.0` and cherry-pick the commits above. Check each applies cleanly; stop and report any conflict.
2. Bump the workspace version to 2.0.1.
3. Run the full suite on the branch.
4. With the maintainer's yes, tag `v2.0.1` on the branch and push it. The tag starts the Windows and Linux release workflows, and publishes a public release.
5. Merge the version bump back into main, or note why not.

## Draft release notes

> **Street Fighter: The World Tournament — Anniversary Edition 2.0.1**
>
> **Controllers**
> - With a device set to AUTO (the default), a controller now takes a player only when you first press something on it. A virtual controller (vJoy, Steam or DS4Windows virtual pads) or a device that never sends input can no longer silently take Player 1 and lock out the keyboard. Thanks to the player who reported it (#336).
> - Each controller keeps its player for the session, including after a disconnect.
> - A side set to a specific pad (PAD 1 or PAD 2) always wins over AUTO, so one pad never drives both players.
> - Settings → Controls now shows the name of the controller driving each side.
>
> As with every release, online play needs both players on the same version, and replays recorded in 2.0.0 don't open in 2.0.1. Gameplay is unchanged.

*(Checked 2026-12-13: `protocol_version_hash` and `replay_compatibility_hash` both hash the version and commit, so this holds for any new build, even one with no gameplay change.)*

## Branch status (2026-12-13)

- `release/2.0.1` at `51a056b`, cut from `v2.0.0` (58ae305); the four #343 commits applied cleanly, plus the version bump. Not pushed, not tagged.
- Full suite on the branch: `suite-parallel` 2520 passed, 3 skipped; `suite-serial` 166 passed, 1 skipped.
- **#354 is in v2.0.0's engine, but players can't reach it (corrected 2026-12-14):** driven directly with no art pack, a human-played Sagat stops the engine at frame 545, branch 0x44506. Without the pack the select screen greys every boss out (ADR-0014), so no menu reaches that setup. The "known issue" line was removed from the 2.0.1 release notes. The guard that fixes it goes into 2.0.2 as hardening.
