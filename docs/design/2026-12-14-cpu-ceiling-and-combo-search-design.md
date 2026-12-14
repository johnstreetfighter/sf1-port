# The CPU's ceiling and automated combo discovery

Date: 2026-12-14. Status: **approved by the maintainer, 2026-12-14.** Decided in conversation with the maintainer the same day. Calls marked *(Claude's call)* are mine.

## Intent

The maintainer wants two things, with equal priority:
1. **The Fair CPU as strong as it can be, while staying fair.**
2. **Automated discovery of combos and setups,** which today are found by hand with brute-force timing grids. For example, #355's trials took hours, and Bison's special links stayed an open question.

The engine suits both. It is deterministic, any fight moment can be saved and restored instantly (rollback netplay needs this), and fights run headless far faster than real time.

Research: `docs/research/2026-12-14-cpu-and-combo-discovery-gemini.md` and `docs/research/2026-12-14-human-reaction-times-gemini.md`. Both were spot-checked: every cited repository exists, and the reaction figures agree with Claude's own search.

## Goals, non-goals, anti-goals

**Goals**
- A measured answer to "is this CPU stronger?" for every change.
- Combo and setup routes found automatically for every fighter and style, proposed to the maintainer as trials.
- A stronger CPU at every level through better decisions, not faster reactions.
- A new top level, **Superhuman**.

**Non-goals**
- A learned neural policy (approach C below). It's held in reserve.
- Reading inputs, or any state a player couldn't see.
- Online changes: the CPU doesn't play netplay. Its determinism still matters for replays and tests.

**Anti-goals,** which would make the work a failure even if it's stronger:
- A CPU that wins by reacting faster than its level allows.
- Trials full of routes nobody would play.
- A CPU that stops feeling human below Superhuman.

## Fairness and levels (decided)

| Level | Watching for it | Anything else |
|---|---|---|
| Easy | 27 | 32 |
| Normal | 19 | 24 |
| Hard | 15 | 20 |
| Very Hard | **15** (was 12) | **24** (was 17) |
| **Superhuman** (new) | the floor | the floor |

The figures are 60 Hz frames, from the event reaching the CPU's view to its input taking effect.
- **Very Hard** becomes the very best a human can do. It ships in **2.0.2** (#368), after its win gates are re-measured.
- **Hard stays at 15** (the maintainer).
- **Superhuman** may react no earlier than **the first frame the opponent's move is drawn.** It sees that frame, and its input lands on the next. It never reacts to a button press before the animation shows, and keeps every other fairness rule: screen-only, no input reading.
  - It sits on the same DIFFICULTY row after Very Hard, as **SUPERHUMAN**, in every mode with a CPU.
  - It ships in 3.0.

## Approaches

| | Approach | Trade-off |
|---|---|---|
| **A** | **Search and tuning, offline.** A rating ladder, a combo searcher, and tuning of the Fair CPU's numbers by evolutionary search against a league. | Cheapest. Runs on this PC at no cloud cost, and the CPU stays rule-based, so it's exactly the same everywhere. The ceiling is the rule-based CPU's structure. |
| **B** | **Look-ahead at runtime for the top levels.** Very Hard and Superhuman search a few tactics ahead using the engine's save and restore, on the delayed view they may see. | A big tactical jump that adapts to balance changes on its own. 2 to 4 weeks of work, and it must fit a frame's time budget. |
| **C** | **A learned policy.** A small network trained by self-play on a rented GPU, run in fixed-point maths. | The highest ceiling, but 1 to 2 months of work and the most risk: strange habits, retraining when movesets change, keeping it in sync across machines. |

**Chosen (the maintainer): A, then B.** C is held in reserve, used only if the rating ladder shows A and B hitting a ceiling.

**Budget:** up to $50 of rented cloud compute (the maintainer), priced before each run. A and B are expected to need none.

## The parts

### 1. The rating ladder (first)
- A headless tool plays CPU versions against each other: whole matches, every fighter pairing that matters, every style in scope, each side both ways round. It rates them by Elo or similar, with confidence intervals.
- A frozen **league** of past versions, plus deliberately aggressive and defensive variants, keeps tuning from overfitting to one opponent.
- The existing SC win gates stay. The ladder is the measuring stick beside them.

### 2. The combo searcher
- **Start:** any saved moment where a hit lands: a starter normal or special at a given distance, meter and corner position.
- **Search:** branch only where the frame data allows an action: cancel windows, link timings, buffer windows. A frame-data pass prunes impossible branches first; then each branch is run in the real engine from the saved moment.
- **Keep:** branches that hold the opponent in hitstun, or that end in a knockdown and a useful setup.
- **Score:** by damage, meter, carry and how hard the route is to execute (the number of tight links). Easier routes are preferred at equal payoff *(Claude's call)*.
- **Archive:** diverse finds are kept by starter, meter, corner and knockdown or reset type, so resets, setups and safe jumps are found too, not only the most damaging route.
- **Output per fighter and style:** proposed trial routes on a **review page the maintainer approves** (the maintainer). Approved routes become trials. The same finds feed the CPU's punish and combo choices.
- **Uses:**
  - checking each era style's real-game routes still work after reboxing (ADR-0033);
  - catching unintended infinites in the suite *(Claude's call)*.

### 3. Tuning the Fair CPU's numbers
- The CPU's tunable numbers are exposed: spacing bands, poke and jump rates, risk thresholds, throw and shimmy odds, meter use and anti-air commitment.
- Evolutionary search (CMA-ES, or a small population) tunes them against the league, through the ladder, at each level's real reaction delays.
- Each level and style gets its own tuned set where they differ.
- The results go into the CPU as plain data. The runtime stays rule-based and deterministic.

### 4. Look-ahead for Very Hard and Superhuman (after 1–3)
- At decision points, the CPU tries a handful of its own tactics (poke, anti-air, pressure, back off, throw, wait). Each is played forward a short horizon from a copy of the state as its delayed view shows it, with the opponent modelled from his habits so far.
- Fixed iteration counts and a fixed random seed keep it deterministic.
- The amount of work is sized to keep frames on time on the slowest supported machine (see "Settled after the builder check").
- Only these two levels use it, so lower levels keep their human feel.

## Settled after the builder check

**The maintainer's decisions (2026-12-14):**
- **Look-ahead stays fair by scrubbing hidden state.** The copy starts from the state the CPU's delayed view shows. Everything a player couldn't see is replaced with guesses from the opponent's habits so far: his input buffer, charge timers, command trackers and any other hidden internals. Tests prove no hidden value leaks into a decision: two states that differ only in hidden values give the same decision.
- **Tuning makes even steps.** Very Hard and Superhuman are tuned as strong as their delays allow. Easy, Normal and Hard are tuned to target strengths, so each level is a clear, even step up from the one below, and the SC win gates still hold.
- **Superhuman is machine-perfect** apart from its fairness:
  - no failed inputs;
  - no motion-input cost beyond what the game itself requires;
  - it always picks the best option it knows.

  It stays screen-only and never reads inputs.

**Claude's calls:**
- **Look-ahead is a fixed amount of work,** never stopped by the clock, so it's deterministic everywhere. The amount is sized so the slowest supported machine, the Steam Deck, holds 60 fps in a fight between two look-ahead CPUs.
- **"The first frame the move is drawn"** means the first frame the game presents with the move's sprite. The builder measures any lag between the move starting in the engine and its sprite appearing, and counts from the sprite.
- **A change is "stronger"** when the ladder rates it above the current version with 95% confidence, over the standard pairing set: each fighter against a fixed spread of opponents, in the styles in scope. The builder sets match counts to reach that confidence.
- **SF1-style routes** go through the same review page. They serve combo trials only, since the 1987 ROM CPU plays Faithful 1987.
- **An unintended infinite fails the suite.** A loop the maintainer has marked as intended is listed and passes.

## Order

1. Ladder.
2. Combo searcher. Its trial proposals go to the maintainer as they come.
3. Tuning.
4. Look-ahead.

#368 (Very Hard 15 / 24) ships on its own in 2.0.2. Superhuman's level lands with part 3 or 4 in 3.0 *(Claude's call)*.

## Left to the builder

- The rating maths.
- The search's data structures and pruning.
- Which tuner to use.
- The archive's keys.
- How the opponent is modelled for look-ahead.

All within the determinism and fairness rules above.
