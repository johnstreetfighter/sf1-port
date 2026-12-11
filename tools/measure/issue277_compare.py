"""Measure the SC21 1987/SF1+ grid with two cpu_measure builds and compare them (#277).

Runs each selected grid cell (240 seeds) with the baseline build and the
candidate build, scores both with the SC21 bars from `sc21_common.py`, and
writes `report.md` and `results.json` in the output folder.

The script resumes: a cell whose TSV is already there is scored, not rerun.
Run it from anywhere; cpu_measure runs from the repository root, which must
hold the ROM set and art pack.

Example (Gen's 30 cells, then the whole grid):
    python tools/measure/issue277_compare.py --baseline B.exe --candidate C.exe --out D --fighter gen
    python tools/measure/issue277_compare.py --baseline B.exe --candidate C.exe --out D
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sc21_common import FIGHTERS, REPO, cells, checked_execution_exit, filename, require, sha256, summarize  # noqa: E402

COUNT = 240
# The fifteen SC21 win misses tracked in #277.
ORIGINAL_MISSES = {
    ("geki", "sf1plus", "new", "new", "2/1"), ("geki", "sf1plus", "new", "new", "1/2"),
    ("joe", "arcade1987", "new", "new", "2/3"), ("joe", "sf1plus", "new", "new", "1/2"),
    ("lee", "arcade1987", "old", "new", "3"), ("lee", "arcade1987", "new", "new", "3/4"),
    ("lee", "sf1plus", "new", "new", "3/4"),
    ("gen", "arcade1987", "new", "new", "3/2"), ("gen", "arcade1987", "new", "new", "2/3"),
    ("gen", "sf1plus", "new", "new", "3/2"), ("gen", "sf1plus", "new", "new", "2/3"),
    ("birdie", "arcade1987", "new", "new", "3/2"), ("birdie", "arcade1987", "new", "new", "2/3"),
    ("birdie", "arcade1987", "new", "new", "4/3"), ("birdie", "arcade1987", "new", "new", "3/4"),
}


def run_cell(exe: Path, folder: Path, cell, threads: int):
    path = folder / filename(cell)
    if path.exists():
        return summarize(cell, path, COUNT), sha256(path)
    partial = path.with_suffix(".partial.tsv")
    for stale in (partial, path.with_suffix(".stdout.log")):
        stale.unlink(missing_ok=True)
    fighter, style, p1, p2, levels = cell
    command = [str(exe), str(partial), fighter, style, p1, fighter, style, p2, levels, "1", str(COUNT), str(threads)]
    started = time.monotonic()
    with path.with_suffix(".stdout.log").open("w", encoding="utf-8") as log:
        code = subprocess.run(command, cwd=REPO, stdout=log, stderr=subprocess.STDOUT).returncode
    require(partial.is_file(), f"No TSV output from {exe.name}; see {path.with_suffix('.stdout.log')}")
    summary = summarize(cell, partial, COUNT)
    checked_execution_exit(code, summary["stopped"], path.with_suffix(".stdout.log"))
    partial.rename(path)
    print(f"  {folder.name}: {summary['wins']}-{summary['losses']}-{summary['draws']} {summary['bar']} ({time.monotonic() - started:.0f}s)", flush=True)
    return summary, sha256(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--baseline", required=True, type=Path, help="cpu_measure.exe built from v2.0.0")
    parser.add_argument("--candidate", required=True, type=Path, help="cpu_measure.exe built from the candidate")
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--fighter", action="append", choices=FIGHTERS, help="Only these fighters (repeatable)")
    parser.add_argument("--threads", type=int, default=2)
    args = parser.parse_args()
    exes = {"baseline": args.baseline.resolve(), "candidate": args.candidate.resolve()}
    for exe in exes.values():
        require(exe.is_file(), f"Missing executable: {exe}")
    tasks = [cell for cell in cells("final") if not args.fighter or cell[0] in args.fighter]
    for role in exes:
        (args.out / role).mkdir(parents=True, exist_ok=True)
    rows = []
    for index, cell in enumerate(tasks, 1):
        print(f"[{index}/{len(tasks)}] {' '.join(cell)}", flush=True)
        base, base_sha = run_cell(exes["baseline"], args.out / "baseline", cell, args.threads)
        cand, cand_sha = run_cell(exes["candidate"], args.out / "candidate", cell, args.threads)
        rows.append({"cell": list(cell), "original_miss": cell in ORIGINAL_MISSES,
                     "baseline": {k: base[k] for k in ("wins", "losses", "draws", "stopped", "unfinished", "bar", "idle_pass")},
                     "candidate": {k: cand[k] for k in ("wins", "losses", "draws", "stopped", "unfinished", "bar", "idle_pass")},
                     "raw_identical": base_sha == cand_sha})
    graded = [r for r in rows if r["candidate"]["bar"] != "-"]
    passes = lambda r, who: r[who]["bar"] == "pass"
    repaired = [r for r in graded if not passes(r, "baseline") and passes(r, "candidate")]
    broken = [r for r in graded if passes(r, "baseline") and not passes(r, "candidate")]
    changed_elsewhere = [r for r in rows if r["cell"][0] != "gen" and not r["raw_identical"]]
    stops = sum(r[w]["stopped"] + r[w]["unfinished"] for r in rows for w in ("baseline", "candidate"))
    result = {"exes": {k: {"path": str(v), "sha256": sha256(v)} for k, v in exes.items()},
              "cells": len(rows), "repaired": [r["cell"] for r in repaired], "new_misses": [r["cell"] for r in broken],
              "still_missing": [r["cell"] for r in graded if not passes(r, "candidate")],
              "non_gen_cells_changed": [r["cell"] for r in changed_elsewhere], "stops_or_unfinished": stops, "rows": rows}
    (args.out / "results.json").write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    fmt = lambda cs: ", ".join(" ".join(c) for c in cs) or "none"
    lines = ["# #277 baseline vs candidate", "",
             f"- Cells: {len(rows)} x {COUNT} seeds; stopped or unfinished matches: {stops}",
             f"- Repaired: {fmt(result['repaired'])}",
             f"- New misses: {fmt(result['new_misses'])}",
             f"- Still missing: {fmt(result['still_missing'])}",
             f"- Non-Gen cells whose raw rows differ (should be none): {fmt(result['non_gen_cells_changed'])}", "",
             "| Cell | Baseline W-L-D | Bar | Candidate W-L-D | Bar | Raw identical |", "| --- | --- | --- | --- | --- | --- |"]
    for r in rows:
        b, c = r["baseline"], r["candidate"]
        lines.append(f"| {' '.join(r['cell'])}{' (#277)' if r['original_miss'] else ''} | {b['wins']}-{b['losses']}-{b['draws']} | {b['bar']} "
                     f"| {c['wins']}-{c['losses']}-{c['draws']} | {c['bar']} | {'yes' if r['raw_identical'] else 'no'} |")
    (args.out / "report.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(json.dumps({k: result[k] for k in ("cells", "repaired", "new_misses", "non_gen_cells_changed", "stops_or_unfinished")}), flush=True)


if __name__ == "__main__":
    main()
