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
