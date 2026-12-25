---
status: accepted; supersedes the mechanism of ADR-0002, ADR-0004, ADR-0013 to ADR-0019 and ADR-0028 as each seam is designed; amends ADR-0022
---

# The game is re-founded on the lifted sf1-decomp engine, widened at named seams

The engine was a routine-by-routine translation of the 1987 programs with all of our content built into it: new fighters as bytes in the 1987 formats at made-up addresses, and our rules as checks inside the translated routines. That cost us fights stopping on unhandled routine addresses, very deep stacks, hand-kept state and checksums, and fields that were bare offsets. On 2026-12-25 the owner decided to copy the source of sf1-decomp v1.2.0 (the same 1987 game lifted into named types and proven against the original code) into this repository and rebuild the game on it. The content must stay the same; frames, formats and the Fair CPU's measurements need not.

One engine is kept. Its closed 1987 shapes are opened on purpose at a small number of named seams (fighters as typed data, behaviours as named variants, a rules layer at named points, a public read model, more than two fighters), and the 1987 game remains one configuration of it, held by the copied differential and MAME checks.

## Considered Options

- **Weave the content back into the lifted routines** as typed checks. Fastest to parity, but it rebuilds the entanglement we are leaving.
- **Two engines**: the copy closed for the 1987 game and a new engine for everything else. Largest rewrite, and two fight implementations drift apart. ADR-0014 had already turned down a separate fighter engine.
- **Depend on sf1-decomp** as a pinned git dependency. It is private and its own rules forbid our content and extension points; the owner keeps it as an untouched reference.

## Consequences

- Faithful 1987 and the cabinet are a promise about behaviour, proven against the original code. In 21 small places that is not how 2.0.x played.
- All other work in the repository is frozen until cut-over, apart from 2.0.x patches from a release branch. The work is done on `main` with the old engine left in place beside the new.
- Replays and online play do not carry across the move; both were already tied to the exact build.
- The Fair CPU's code comes over, but its strength is not measured again, and its route books and gates are not redone, until after the era styles, timings and hitboxes, and character reworks have been done on the new foundation.
- The old engine's tests go with it. Only tests that guard our content are rewritten.
- There is no release at cut-over. The first release on the new foundation is 3.0.0, with roster wave 1 finished on it.
- The repository gains an MIT licence for its own code. The lifted source, its proof harnesses and its documents become public here.
