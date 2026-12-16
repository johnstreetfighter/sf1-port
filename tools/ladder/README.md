# The CPU rating ladder (CA1, #370)

Fair CPU versions play each other headless, with no window, and are rated. A
change to the CPU counts as stronger only when the ratings show it. The
code is in `crates/sf-engine/src/ladder.rs`; the command is the
`cpu_ladder` example.

```
cargo run -p sf-host --release --example cpu_ladder -- <out.txt> <rounds> <seed> <threads> [--compare <candidate> <current>] <version.json or folder>...
```

For example, to rate a candidate against the league:

```
cargo run -p sf-host --release --example cpu_ladder -- ladder.txt 10 2026 16 --compare very-hard-368 very-hard tools/ladder/league tools/ladder/candidates/very-hard-368.json
```

It needs the local ROM set and the art pack, as `cpu_measure` does. The
report goes to `<out.txt>` and is printed. Every match's result goes to
`<out>.tsv`, and the art pack's loading notes go to `<out>.log`. The same
seed gives the same report on any number of threads.

## The standard pairing set

The fixed set every rating uses (the maintainer's choice, 2026-12-15):

- **Style:** SF1+, the standard loadout, for both sides.
- **Fighters:** all 12, each against each of the other 11, so 132 ordered
  pairs. A fighter is met from both sides of the screen.
- **Both ways round:** every pairing is played twice with one seed, each
  version on Player 1's side once.
- **A round:** that, for every two versions, is 264 matches a pair. `<rounds>`
  sets how many rounds are played, each with seeds of its own.

## Ratings and "stronger"

- **Model:** Bradley–Terry, fitted by maximum likelihood.
- **Scoring:** a win counts 1, a draw or a match not ended a half.
- **Scale:** Elo (400 points: ten to one), with the first version named at
  0. Each rating carries a standard error.
- **Prior:** one drawn match between every two versions keeps a clean sweep
  finite.
- **Stronger** (the maintainer's choice, 2026-12-15): the candidate's rating
  minus the current one has a one-sided 95% lower bound above zero
  (z > 1.645). `--compare` prints the verdict.

The standard errors treat every match as independent. The two matches of a
pairing share a seed, so they understate the uncertainty a little.

## Adding a version

A version is a JSON file:

```json
{
  "name": "very-hard-aggressive",
  "level": 4,
  "delays": [12, 17],
  "stronger": true,
  "knobs": { "wait": 2, "poke": 54 },
  "note": "what it is, for the report"
}
```

- `level`: 1 Easy to 4 Very Difficult. The knobs start from that level's
  shipped table (`Tuning::of`, CA5 #374).
- `delays`: the focused and unfocused reaction delays, in frames. Leave it
  out to use the level's current ones. A frozen version names them, so it
  keeps playing the same when the level's delays change.
- `stronger`: the stronger play (spec #192, the default) or the old one
  (`false`). The old play can meet only versions at its own level; the
  measuring run refuses any other pairing, and so does the ladder.
- `knobs`: any knob from `sf_engine::fair_cpu::KNOBS` by name, each inside
  its range. Knobs not named keep the shipped values, so a version freezes
  only the numbers it names. To freeze a whole version against later
  changes to a shipped table, name every knob that differs from that table.

Put a league version in `league/`. A folder gives its files in name order,
and the first is the 0 the others are rated from. Put a candidate in
`candidates/`, or anywhere else, and name it on the command line. The
`the_checked_in_league_and_candidates_load_and_can_meet` test (in
`crates/sf-engine/tests/ladder.rs`) checks that every file here loads and
that the versions can all meet.

## The league

| file | version |
|---|---|
| `10-very-hard.json` | shipped Very Difficult, the stronger play, 12/17: the 0 |
| `20-very-hard-old.json` | frozen: Very Difficult's old play, before spec #192 |
| `30-very-hard-aggressive.json` | walks in, pokes, throws and jumps in more |
| `40-very-hard-defensive.json` | waits, backs off and guards more |

## First rating (2026-12-15)

The league plus `candidates/very-hard-368.json`: #368's Very Difficult
delays (15/24) with today's couplings and knobs. That is the planned
change to the delays alone; the branch itself also reworks the couplings.

Run: 10 rounds, seed 2026, 26,400 matches, 72 s on 16 threads, no draws.

| version | rating | ±se | score |
|---|---:|---:|---:|
| very-hard-defensive | +7.9 | 4.4 | 59.3% |
| very-hard | 0.0 | 0.0 | 57.9% |
| very-hard-aggressive | −0.9 | 4.4 | 57.8% |
| very-hard-368 | −68.1 | 4.4 | 46.2% |
| very-hard-old | −173.7 | 4.6 | 28.8% |

very-hard-368 against very-hard: −68.1 ± 4.4, one-sided 95% lower bound
−75.3, so it is not stronger. This is the result #368 aims for: slower
reactions make a weaker, fairer Very Difficult. The candidate scored
40.3% against today's Very Difficult and 65.0% against the old play.

## Tuning one fighter (CA6, #375)

The tuner (`sf_engine::tuner`, the `cpu_tune` example) moves all 120 of
CA5's knobs by CMA-ES. Each candidate plays one fighter against a fixed
field playing the other 11, both ways round, all of a generation on the
same seeds. The result is written as a version, as ladder data: the
shipped tables do not change (the maintainer, 2026-12-15; PS13 tunes the
cast after the art and box reworks).

```
cargo run -p sf-host --release --example cpu_tune -- <out-folder> <name> <start.json> <field.json> <fighter> <generations> <rounds> <seed> <threads> [--target <elo> --pull <elo>] [--sigma <s>] [--lambda <n>]
```

- **Very Hard** is tuned as strong as it can be: the highest rating against
  the field.
- **Normal and Hard** are tuned to a target rating against the field, plus
  `--pull` Elo for each whole range the knobs move on average (root mean
  square) from the level's shipped values (the maintainer, 2026-12-16).
  The targets put Easy (untuned, the floor), Normal, Hard and the tuned
  Very Hard on even steps.
- A candidate outside a knob's range plays the nearest value inside it and
  costs 1,000 Elo for each whole range, squared, it was out.

To rate a tuning on seeds of its own, give `cpu_ladder` the subject and the
field:

```
cargo run -p sf-host --release --example cpu_ladder -- ryu.txt 40 424242 14 --subject Ryu --field field-very-hard-368 --compare ryu-very-hard-tuned very-hard-368 tools/ladder/tuned/ryu
```

`tuned/<fighter>/` holds a fighter's field, his untuned levels and his
tuned ones; the field is named apart from the levels so they can meet.

### Ryu, SF1+, at #368's delays (2026-12-16)

The field is today's Very Hard at #368's 15/24. Each level plays at #368's
delays: Easy 27/32, Normal 19/29, Hard 15/26, Very Hard 15/24.

- **Very Hard:** 300 generations of 36 candidates, 88 matches each (seed
  3751), about 52 minutes on 12 threads.
- **Normal and Hard:** 150 generations each, side by side on 8 threads
  each, about 45 minutes, `--pull 100`. Their targets were even thirds from
  Easy (−331.5) to the tuned Very Hard (+504.0) in the first held-out
  rating (seed 90017, 30 rounds): Normal −53, Hard +225.5.

Held-out rating, seed 424242, 40 rounds (880 matches a version):

| version | rating | ±se | score |
|---|---:|---:|---:|
| ryu-very-hard-tuned | +439.4 | 22.3 | 93.0% |
| ryu-hard-tuned | +220.9 | 14.1 | 78.3% |
| very-hard-368 | +37.8 | 11.7 | 55.5% |
| field-very-hard-368 | 0.0 | 0.0 | 48.8% |
| hard-368 | −6.2 | 11.7 | 49.1% |
| ryu-normal-tuned | −76.4 | 12.0 | 39.1% |
| normal-368 | −155.3 | 12.9 | 28.9% |
| easy-368 | −306.8 | 16.5 | 14.3% |

- **Very Hard is stronger:** ryu-very-hard-tuned against very-hard-368,
  +401.6 ± 25.2, one-sided 95% lower bound +360.1. It holds against other
  fields: against the league's shipped, aggressive and defensive Very
  Hard (12/17), it beats the untuned Ryu by +309, +320 and +302 (±21).
  Its biggest moves: execution, decision quality and anticipation at 100,
  less pick noise, shorter walks, more use of what has worked.
- **The steps are not yet even:** Easy to Normal 230.4, Normal to Hard
  297.3, Hard to Very Hard 218.5. The targets came from the first, noisier
  Very Hard rating (+504), and Normal landed 23 below its target. The
  untuned levels' steps, for comparison: 151.5, 149.1, 44.0.
- **The pull was weak:** Normal and Hard each moved about 0.2 of a range
  on average (root mean square) from their shipped values, a cost of
  20 Elo, less than one candidate's noise (88 matches, about ±40 Elo).

**Next (the maintainer, 2026-12-16: refine once):** retarget Normal and
Hard from both held-out ratings pooled, then continue each search from its
tuned version with twice the matches a candidate, and rate again. See
`docs/session-handoff.md`.
