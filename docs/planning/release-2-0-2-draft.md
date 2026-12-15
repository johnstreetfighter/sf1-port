# Release 2.0.2: draft plan and notes

Status: **published 2026-12-14.** Tag `v2.0.2` on `9b821e1`: `37caa14` (20 commits on `v2.0.1`) plus a comment-only commit that names the maintainer as main does. The Windows ZIP was published by the workflow; the Linux archive came from a manual Linux release run on the tag and was attached by hand. As with 2.0.1, the version bump stays on the release branch, not main. Full suite at baseline on 2026-12-14: 2,555 parallel and 171 serial, with no capture test skipped. `c2b699a`'s test part is left out because it depends on 3.0 code. Like 2.0.1, it's a patch branch, `release/2.0.2`, cut from `v2.0.1` with only these fixes cherry-picked. Main also carries unreleased 3.0 work that a patch must not include.

## What's in it

| Item | Commits on main | Notes |
|---|---|---|
| FILL aspect (#352) | `849c122`, `b3e7475` | |
| #354 guard | `6a94269`, `e9bbe50` | `e9bbe50` fixes the guard's notion of "a person"; without it, Dramatic Battle bosses stop. `c2b699a` adds the select test and data-bank comments; only its test part fits a patch, so check whether it applies. |
| Birdie's SF5 fixes (#278, #279) | `932bc5f`, `0651901`, `b445690`, `ec4b642`, `a7a612d` | Gameplay change in SF5 style. |
| Steam Deck: QUICKSTART note | `7ac2778` | |
| Score only in 1P Arcade (#358) | to build | No tally or HUD score outside a 1P Arcade run, in every preset. |
| Main menu music (#359) | to build | The bonus stage music on the main menu; a mode's music never carries into it. |
| Steam Deck: in-game notice (#357) | `3990b13`, `bd63c57` on main (`efdee05`, `b6b542c` on `deck-notice-357`) | Checked by hand on a Deck, 2026-12-14. |

**Moved to 2.0.3 (the maintainer, 2026-12-14):** the reaction table (#368): Easy 27/32, Normal 19/29, Hard 15/26, Very Hard 15/24. About 25 stronger-CPU gates move at the new delays, and they get settled first.

**Not in 2.0.2 (decided 2026-12-14):** the Fair CPU work for #277 on `wip/277` (`f6fddc4`). It was parked unreviewed and untested, and moves to a later release, to be reviewed and measured on its own.

## Steps (once approved)

1. Cut `release/2.0.2` from `v2.0.1` and cherry-pick the commits above, in order. Stop and report any conflict. The #357 commits were made on main's newer front end, so they may need adjusting.
2. Bump the workspace version to 2.0.2.
3. Run the full suite on the branch.
4. With the maintainer's yes, tag `v2.0.2` and push it. The tag starts the Windows and Linux release workflows and publishes a public release.
5. Run **Linux release** by hand on `v2.0.2`, check its verified archive, and attach it and its `.sha256` to the release (the maintainer, 2026-12-14; from the next release a tag publishes it, #385).
6. Merge the version bump back into main, or note why not.

## Draft release notes

> **Street Fighter: The World Tournament — Anniversary Edition 2.0.2**
>
> **Video**
> - New **FILL** choice under Video → ASPECT. Fullscreen 4:3 fills the screen's full height, instead of the largest whole-number scale. On a 1080p screen that removes the black bars above and below the picture.
>
> **Steam Deck and Linux**
> - **A Linux download is now available,** for desktop Linux and the Steam Deck: `sf1-port-v2.0.2-linux-x86_64.tar.gz`, with a checksum, built and launch-tested on Ubuntu 22.04.
> - The Linux package's quick start now explains Steam's action sets. The Deck's built-in controls must use the **Gamepad** action set. Under the Desktop set, the menus move but nothing works in a fight.
> - On Linux, if the Steam Deck's controls are on the Desktop action set, the game now says so on screen and explains how to switch. The notice clears as soon as the controller works.
>
> **Score**
> - Score now belongs only to single-player Arcade runs. Online, Versus, Training, Dramatic Battle and World Tour no longer count a bonus after each round or show score on screen. Without the tally, the time between rounds is about 8 seconds shorter in every other mode.
>
> **Music**
> - The main menu and the Online lobby now play bonus stage music. A new MENU row on the Jukebox picks the tune: the power stage's (the default), the break-the-objects stage's, or the two in turn.
> - Music from a fight or another mode no longer carries over into the menus.
>
> **Birdie (SF5 style)**
> - The EX Hanging Chain now hits where the chain is drawn.
> - Break Time leaves its food in play. Eating the banana drops a peel that trips an opponent who walks onto it. Drinking from the can sends it rolling forward. Both are mid hits that can be blocked.
>
> **Stability**
> - An internal safeguard stops a move that a fighter's move table doesn't hold from starting. No menu setting could reach the crash it prevents.
>
> As with every release, online play needs both players on the same version, and replays recorded in an earlier version don't open in 2.0.2.
