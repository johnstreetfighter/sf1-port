# The original twelve, reworked (3.1)

Status: design, from a brainstorm with the maintainer on 2026-12-11. Not yet approved.

## Intent

Bonus Challengers Wave 1 (spec #26) is being drawn with Nano Banana 3 on OpenArt, and the results (M. Bison, Evil Ryu, Kage) are better than anything earlier in the project. The maintainer wants the original twelve tournament fighters brought up to that standard, and given every move they are missing across the era styles, so that the cast the game was built on is no longer the weakest-drawn and thinnest part of it.

Two parts, both in scope:

1. **Art.** Every pose of the twelve that is not his own 1987 ROM frame is redrawn to the Wave 1 standard: the reused and pieced ROM stand-ins listed on `docs/planning/art-upgrades.md`, and also every pose PixelLab drew in the art pipeline (AP1-AP26) and the era-style art (ES1-ES13), approved at the time. The fighters' own ROM frames stay as the ROM drew them, so new drawings must sit beside them in one animation without a visible change of style.
2. **Moves.** Each fighter gets the moves he is missing in every era style up to Street Fighter 6, and in SF KESSEN, with the art, boxes and CPU play those moves need.

It ships as **3.1**, after Wave 1 ships as 3.0 (ADR-0022: a minor version adds to the edition, Super Street Fighter: Rising, without renaming it).

## Goals

- All twelve drawn to one standard: no reused or pieced ROM poses left standing in for other poses under the overhaul presets, and every new drawing matched to the fighter's own ROM frames it plays beside.
- Each fighter's look stays his 1987 look: palette, proportions, costume and face.
- Each fighter's moves are complete in every era style:
  - **Ryu, Ken, Sagat, Birdie, Gen, Adon:** their actual move lists in each game they appear in, up to SF6, per revision (SF2 WW, CE, HF, Super and ST each get their own list; SFZ3's modes, SF4's Ultras and SF5's V-Skills and V-Triggers likewise), with frame data and properties matched to the real game to the standard of the #138 Super Turbo Ryu audit. Their numbers follow the real game, not the 1987-tuned numbers moves the ROM lacks use today. In an era where one of them never appeared, he gets a designed what-if kit, as Eagle does.
  - **Eagle:** his Capcom vs. SNK 2 moves as the canonical base, with the rest designed.
  - **Retsu, Geki, Joe, Mike, Lee:** fuller what-if kits, designed with the maintainer.
  - **Everyone:** SF KESSEN kits.
- Evenness is judged by the roles each fighter covers in each era (an anti-air, a way past projectiles, a reversal, a mix-up, mobility, and the roles that era's system adds), not by move counts (grilling, 2026-12-11).
- The cast ends up roughly even in what each fighter has (normals, command normals, specials, supers and each era's system moves), where that makes sense for the character. A grappler may have fewer specials if his throws make up for it; nobody gets a projectile just to match Ryu.
- A new move is done only when the stronger Fair CPU uses it: a test shows the CPU using each new move in the right situation, and the fighter's existing win and idle gates still pass in every style he changed.
- New moves may go into every style, SF1+ included. Each fighter's sitting re-measures his route books and win rates in the styles he changed, and those results become his new baseline.
- SF1+ gains only moves of the 1987 kind (normals, specials and throws), evening each fighter out to a Ryu-sized kit; later-era moves go only into their own era styles (grilling, 2026-12-11).
- A canonical move uses its real game's numbers in its own era style; a move added to SF1+ uses 1987 character values (grilling, 2026-12-11).
- New drawings are **referenced poses** (ADR-0030).

## Non-goals

- **Faithful 1987 does not change.** It keeps the ROM's own sprites and Capcom's CPU. The new art and moves live under the overhaul presets, where the earlier art already lives.
- **No 1987 move's play changes.** Moves the 1987 game has keep the ROM's hit and hurt boxes (see Boxes).
- No new fighters, stages or modes; the bonus challenger waves are separate.
- No deadline. This is not rushed to fit a date.

## Anti-goals (failure even if it technically works)

- A fighter whose new art drifts away from his 1987 look, toward whichever game a move came from.
- An uneven cast: one fighter with a full modern kit next to another left with a handful of specials, without a character reason.
- A move a player can do that the CPU never does.
- Measured results (stronger CPU, route books, balance, netplay) disturbed by an art change. Move changes are allowed to change them, through the re-measuring above.

## Constraints

- **Art sources (needs a new ADR).** ADR-0006 limits the twelve to their own 1987 ROM frames as sources. This project loosens that for them, as for the new characters (decision of 2026-12-11):
  - Official Capcom sprites and art may be fed to Nano Banana as **pose** references; fan sources are a fallback where no official reference exists.
  - The fighter's own ROM frames and palette still set his **look**.
  - A fan source guides a pose only; no fan pixels enter the art pack without that artist's permission, as ADR-0029 did for Falchion22 (confirmed in grilling).
  - Recorded as ADR-0030.
- **Tool and spend.** Nano Banana 3, through the Antigravity CLI on the maintainer's Google AI Ultra allowance from 2026-12-12 (`tools/nb3/agy_round.py`), with OpenArt as the fallback. PixelLab is to be cancelled near its 27 December 2026 renewal and that money moved to OpenArt. Credits are not the limit, but every generation round gets a credit estimate first, and each round is recorded in the art ledger, as the Wave 1 sessions do.
- **Review.** The maintainer approves every pose on the review page, with the fighter's boxes drawn over it, as today.
- **Memory.** This machine has 15 GB of RAM: no full suite beside MAME, another suite or another session's build (AGENTS.md).

## Boxes

- **Moves the 1987 game has** keep the ROM frame's boxes exactly. The drawing is fitted to the boxes, not the reverse. At review, a redraw that reaches well past its attack box or sits well outside its hurt box is redrawn; small differences are accepted. Refitting a particular move's boxes to its art is a separate decision with its own measuring, raised only if the maintainer asks.
- **Moves already built since 1987** (SF1+ crouching and jumping normals, blocks and throws; the ES1-ES13 era and what-if moves; the KESSEN moves) keep their existing boxes too, by the same rule: the redraw is fitted to them, so nothing measured moves. This supersedes the SF1+ design's line that a ROM move shown with a new pose gets new boxes (`docs/design/2026-11-07-sf1plus-on-the-real-engine-design.md`). Art is fitted to the ROM boxes, not to any preset's rebalanced ones.
- **Moves new in this project** get boxes from the new art and that revision's real frame data.
- **One drawing per move.** A move shared by several eras is drawn once, after its best-known version. Era differences are carried by how the drawing is animated (its x and y placement, timing and speed per revision), not by separate drawings, unless a difference cannot be shown that way.

## Approaches considered

- **A. One fighter at a time, start to finish.** Each fighter is finished whole and the standard shows early, but kits are designed one by one, so evenness across the cast is hard to hold.
- **B. In layers across the cast:** redraw everything first, then design moves, then build them era by era. The redraw is low risk, but new moves arrive last and each fighter's art is done in two sittings, which risks drift in his look.
- **C. Design the cast together, then build one fighter at a time. Chosen by the maintainer.** All twelve kits are designed on paper first, with an evenness check across the cast; then each fighter goes through his whole redraw, new moves, boxes and CPU in one sitting, as Bison and Kage were done. Evenness is settled before drawing, and each fighter's look is set once. The cost is a large design phase with no art to show.

## How it is built (C)

### Phase 1: the cast design (no art, no code)

A move matrix for all twelve fighters by era style (1987/SF1+, the SF2 revisions, the SFZ revisions, the SF3 revisions, the SF4 revisions, the SF5 revisions, SF6, SF KESSEN). For each fighter and style it lists what he has today and what he gains, in each category: normals, command normals, specials, supers, and that era's system moves (for example parries, Focus, V-Skills and V-Triggers, Drive moves, KESSEN's stocks).

- The canonical six take their real lists. Where a real move duplicates one the fighter already has here, the existing one stands.
- Eagle and the five SF1-only fighters' what-if kits are designed with the maintainer, fighter by fighter, using the AskUserQuestion dialog, after which the whole cast is checked side by side for evenness.
- The matrix also lists every existing pose of each fighter, so the redraw is fully counted.

- For the five SF1-only fighters and Eagle, each existing what-if kit is the starting point: extended where it works, redesigned where the cast comparison shows it falls short.
- Phase 1's output is a **kit sheet** for each fighter in each era style, marking real moves, designed moves and the **kit roles** each covers, plus one cast comparison by kit role. Order: research agents first gather the six canonical fighters' real per-revision lists; then the five SF1-only fighters, Eagle and the gap eras are designed with the maintainer; the cast comparison comes last (grilling, 2026-12-11).
- Phase 1 also takes stock of open tickets covering the same ground (confirmed in grilling):
  - #172 (refining the existing fighters' era sprites after Wave 1) is absorbed by this project.
  - The era moveset fidelity audits (#138, #148-#150) are absorbed into the per-revision real-data matching.
  - Open SF KESSEN tickets (spec #217: Ken #230, Sagat #232, the playtest #233) finish under their own spec first, and the matrix builds on them.
  - SC24 (#216), switching the stronger CPU on, stays its own decision.

The design phase ends with the maintainer approving the matrix. It becomes the spec, and tickets are cut per fighter from it.

### Phase 2: one fighter at a time

For each fighter, in an order agreed at the end of Phase 1:

1. Plan his poses against references and estimate the credits per round.
2. Redraw every existing pose to the standard, fitted to the ROM boxes.
3. Draw his new moves' poses.
4. Build his new moves in the engine for each era style, with boxes from art and frame data.
5. Teach the stronger Fair CPU to use them.
6. Test: art loads, ROM-box moves play unchanged, the new moves work in each style, and the CPU uses them.

3.1.0 ships with the first finished fighter; each later fighter ships as a 3.1.x patch once his sitting passes the suite and his gates. 3.1 is complete when all twelve are (grilling, 2026-12-11).

## Decided by the maintainer

- Both parts: the redraw and the missing moves (2026-12-11).
- Credits are not a constraint; PixelLab cancelled near 27 December, funds moved to OpenArt.
- The five SF1-only fighters get fuller what-if kits designed together. All fighters should be near each other in what they have, where it makes sense.
- Keep each fighter's 1987 look; follow official references for the poses.
- Redraw every existing pose, the approved PixelLab work included.
- 1987 moves keep the ROM boxes.
- Ships as 3.1 after Wave 1 ships as 3.0.
- Approach C.
- The fighters' own ROM frames are kept; everything else is redrawn.
- Moves built since 1987 keep their boxes; art is fitted to them.
- The six canonical fighters' lists are per revision, with real frame data.
- One drawing per move; era differences come from how it is animated.
- Official Capcom references as pose inputs, with fan sources as a fallback.
- New moves in every style, SF1+ included, with each fighter re-measured and re-baselined.
- CPU bar: a test shows each new move used in the right situation, and the fighter's win and idle gates still pass.

- Confirmed in grilling: Faithful 1987 untouched; a credit estimate before each round; art fitted to the ROM boxes rather than Balanced roster's; designed what-if kits for the canonical six in eras they never appeared in.

## Left to the builder

- The order of fighters in Phase 2 (propose one at the end of Phase 1).
- How the move matrix is laid out, and where it lives in `docs/`.
- Which reference images back each pose, within the art-source ADR.
- Batch sizes per generation round.
