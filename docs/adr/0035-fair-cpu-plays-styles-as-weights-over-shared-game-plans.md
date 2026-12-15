# The Fair CPU plays styles as weights over shared game plans

The Fair CPU gains play styles. Each fighter has a home style from his kit and lore, and Local and Training can pick HOME, RUSHDOWN, ZONING, FOOTSIES, TURTLE or GRAPPLER for any fighter. The full design is `docs/design/2026-12-15-cpu-play-styles-design.md` (the maintainer, 2026-12-15).

## The decision

A style is a small set of readable, tunable numbers: range, aggression, risk, projectile and throw bias, patience and pressure. They weight the options and game plans that every fighter in an era style already shares. A style gets plans of its own only where weights can't produce it. Above the style, a round posture outranks it: the life lead, the time left and the round count. Below the style, drift leans toward what works against this opponent. It lasts the match, and how far it may go scales by level, from bounded at Easy to unbounded at Very Hard.

We rejected two other ways:
- **A plan book per style:** separate authored scripts for every style in every era style. It would give the most distinct styles, but at many times the writing and testing, and equal strength would be much harder to reach.
- **Learned styles:** already ruled out by ADR-0026, because they can't be tuned by hand or re-run by the recording checker.

## What changes in earlier decisions

- **Focus (ADR-0026).** A style sets the CPU's default focus: the one event it watches for at its fast delay when no game plan step names one. A step's own focus still wins. No new focus event is added.
- **Superhuman (ADR-0034).** Superhuman plays no style. It stays the machine-perfect ceiling: HOME only, its best option, no deliberate mixing and no drift. Very Hard plays styles with every style in one strength band, even where that holds HOME a little below what its delays allow.
- **Ranked and online CPU matches (ADR-0025).** These are HOME only. A CPU entry stays fighter × level, the matchmaking schema is unchanged, and a weak style can't be farmed for Ranked wins. The style is still recorded in the match settings, so the recording checker replays it.

## Consequences

- Every style, at every level, is tuned by the rating ladder into the strength band of that fighter's HOME. The suite keeps a small check that styles stay distinct and in their band.
- The motion-speed numbers are the maintainer's, set before strength tuning. Very Hard's values are also the combo searcher's line between human-capable and machine-only routes.
- It ships behind the stronger play's developer switch, in one CPU version bump, when the stronger play goes on for everyone.
