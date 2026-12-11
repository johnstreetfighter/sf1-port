# #277 Gen-only candidate: desktop run sheet

Branch `issue-277-gen-candidate`, cut from `v2.0.0`, versioned 2.0.1.

## What the candidate changes

Three rules in `crates/sf-engine/src/fair_cpu.rs`, for Gen alone and only with `--stronger-cpu` (`gen_plan_rate`, `gen_repeat_score`, `gen_close_advance_score`):

- Classic (1987) Gen at Difficult takes a game plan one time in ten instead of every time.
- Classic Gen at Difficult does not take again at once a plan that has not worked (-32 to its score).
- SF1+ Gen at Difficult scores a close-range advance plan at 60, so his close normals and routes stay competitive with it.

Every other fighter, and Gen without `--stronger-cpu`, plays exactly as in 2.0.0.

## Why only these

The rules come from the 27 Nov trial "tactical beta 2", which also changed shared code and Lee's and Birdie's plans. Its screen repaired three of Gen's four #277 cells with no new Gen misses, but its Lee and Birdie parts added five new misses. The shared fixes alone, measured earlier, also cost Lee and Birdie cells. So this candidate keeps only Gen's rules.

The trial measured Gen's rules together with the shared fixes. This branch has the rules without the shared fixes, so whether they still repair his cells is what this run answers.

## Run it

Each step runs from the repository root, which needs the ROM set and art pack as for the suite. Run nothing else heavy alongside it.

1. Get the branch:

```powershell
git fetch origin; git switch issue-277-gen-candidate
```

2. Build the baseline measuring tool from `v2.0.0`, in its own worktree:

```powershell
git worktree add ..\sf1-port-v200 v2.0.0
```

```powershell
cargo build --profile suite -p sf-host --example cpu_measure --locked --manifest-path ..\sf1-port-v200\Cargo.toml --target-dir target\issue277-gen\build-baseline
```

3. Build the candidate's:

```powershell
cargo build --profile suite -p sf-host --example cpu_measure --locked --target-dir target\issue277-gen\build-candidate
```

4. Gen's 30 cells, both builds (a few minutes):

```powershell
python tools\measure\issue277_compare.py --baseline target\issue277-gen\build-baseline\suite\examples\cpu_measure.exe --candidate target\issue277-gen\build-candidate\suite\examples\cpu_measure.exe --out target\issue277-gen\gen --fighter gen
```

   It prints the repaired cells and new misses, and writes `target\issue277-gen\gen\report.md`. Stop here if nothing is repaired or anything new misses.

5. The whole 360-cell grid (reuses step 4's cells; under an hour):

```powershell
python tools\measure\issue277_compare.py --baseline target\issue277-gen\build-baseline\suite\examples\cpu_measure.exe --candidate target\issue277-gen\build-candidate\suite\examples\cpu_measure.exe --out target\issue277-gen\all
```

   "Non-Gen cells whose raw rows differ" must be none: that shows no other fighter changed.

6. The full suite, one pass after the other (about 45 minutes):

```powershell
cargo suite-parallel
```

```powershell
cargo suite-serial
```

7. Remove the baseline worktree:

```powershell
git worktree remove ..\sf1-port-v200
```

Send back the summary lines of both `report.md` files and the two suite results. If they hold, 2.0.1 ships with Gen's repairs and #277 stays open for the other cells.

## Not covered

- The 434 SC21 compatibility controls are not rerun. They check old-against-old play against 1.5.32, which these rules cannot reach; step 5's old-against-old cells and raw-identity check cover the same ground against 2.0.0.
- The native Arcade pacing observation in #277 is not addressed.
