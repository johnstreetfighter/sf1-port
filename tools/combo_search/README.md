# The combo searcher (CA2, #371)

Finds a fighter's combos in one style by trying every press at every timing
from saved moments, in the real engine. The code is
`crates/sf-engine/src/combo_search.rs`; the command is the `combo_search`
example of `sf-host`.

```
cargo run --release -p sf-host --example combo_search -- <out.json> <fighter> <style> [threads] [nodes]
```

- `fighter`: any roster fighter, the bonus challengers (`evil-ryu`, `bison`) too.
- `style`: an era style, such as `sf1plus`.
- `threads`: moments searched at once (each on its own 256 MB stack).
- `nodes`: states kept going on from after each press (60 by default).

It writes `<out.json>`, every route with its steps, windows, payoff, timings
and label, and `<out>.txt`, the same as a report: each moment's routes, best
first, how many branches it ran and how many the frame-data pass pruned,
and each follow-up press's runs and carries.

## The human model

`human-model.json` holds the limits that make a route human-capable. A route
past any of them is labelled machine-only, with the reasons. The maintainer
set them to an elite human on 2026-12-15 (#371): only the physical floor is
machine-only. Change the numbers here, not in code.

## Run times

Measured 2026-12-15 on the development machine, 16 threads, SF1+, default budget:

| Fighter | Routes | Time |
|---|---|---|
| M. Bison | 1,947 | 788 s |
| Evil Ryu | 1,843 | 1,138 s |

Every route in both runs is human-capable under the elite model.

## The infinite check (CA4, #373)

The searcher also notices a loop: a run of presses that brings the fight
back to a state it was in before them, with no meter spent on net. Here
"state" means the same moves, the same distance and wall distance, and the
same hitstun; health, combo count and absolute position are ignored. A
cycle counts as an infinite once it is replayed ten more times in the real
engine and keeps comboing. This is the maintainer's definition from
2026-12-15.

The check (`crates/sf-engine/tests/infinites.rs`) searches every fighter
in every style he can be played in: 308 pairs, 304 tournament and 4 bonus.
It runs in the corner against a standing and a crouching defender, at a
small budget. It fails on any loop that is neither in `intended-loops.json`
nor in `known-loops.json`, and names the fighter, the style and the route,
such as `Ryu in Sf1Plus/Standard: 214+LP 1f, then repeat LP (ground corner
standing meter) loops on moves [(0d, 01)]`. It also fails on a search the
engine panics in, and on a fighter who draws no move, so the check can't
pass for a fighter it never really searched.

- `intended-loops.json`: loops the maintainer marks as intended. Add one
  only on the maintainer's word. Cycles are `[move id, strength]` in
  decimal; the check prints them in hex.
- `known-loops.json`: loops found that are not intended, listed so the
  check fails only on a new loop while the maintainer reviews them. An
  intended one moves to `intended-loops.json`; the rest are fixed and
  taken off. The first full check, on 2026-12-15, found 207; all were
  fixed under #373, and the list has been empty since the rerun of
  2026-12-16, which found none.

The full check takes about two hours (7,103 s on 8 threads, 2026-12-15).
The suite therefore skips it; run it by name:

    cargo test --profile suite -p sf-engine --test infinites -- --ignored --nocapture

In the suite, a test plants an infinite (it keeps the defender in hitstun
and pulls the attacker back in) and checks that the check names it.

The sweep runs every pair from every moment at a bigger budget, for hours,
and writes every loop found for the maintainer to review, the new ones
first:

    cargo run -p sf-host --release --example infinite_sweep -- <out.txt> [threads=12] [nodes=30]
