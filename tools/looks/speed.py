"""The speed check for one built-in screen look, beside ARCADE CABINET.

Runs the two measurements the first four looks were judged by (spec #203,
ADR-0010) and reports them against the ship bar:

1. Offscreen GPU time: `time_looks` in sf-host draws the look at true 4:3 on
   a 3200x2000 target, per game frame and per plain present, as
   median / p95 / longest ms.
2. Pacing: `sf-game smoke --look <id>` presents in borderless fullscreen for
   five seconds through ARCADE CABINET and through the look, and reports
   presents and game frames a second and late refreshes.

The ship bar, at 120 Hz: presents within 2.5% of the refresh and 58.5-60.5
game fps. ARCADE CABINET itself sits on the bar (the maintainer accepted it
on 2026-11-05), so a look is judged beside it, run in the same minute.

The smoke run takes the screen for about half a minute. Run it on the 780M
machine, quiet: never beside the suite, a build, MAME or a second copy.

    python tools/looks/speed.py arcade_cabinet_curved
"""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
ARCADE = "arcade_cabinet"


def run(command, env=None):
    print("$ " + " ".join(command), flush=True)
    result = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True,
                            encoding="utf-8", errors="replace", check=False)
    return result.returncode, result.stdout + result.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("look", help="the built-in look's id, as in the built-in table")
    parser.add_argument("--rounds", type=int, default=6, help="time_looks rounds (default 6)")
    parser.add_argument("--skip-gpu", action="store_true", help="only the fullscreen pacing")
    parser.add_argument("--skip-pacing", action="store_true", help="only the offscreen GPU time")
    args = parser.parse_args()

    ids = [ARCADE] if args.look == ARCADE else [ARCADE, args.look]
    report = [f"Speed check: {args.look}, beside ARCADE CABINET"]
    failed = False

    if not args.skip_gpu:
        env = dict(os.environ, SF_LOOK_IDS=",".join(ids), SF_ROUNDS=str(args.rounds))
        code, out = run(["cargo", "test", "-p", "sf-host", "--release", "--lib", "time_looks",
                         "--", "--ignored", "--nocapture"], env)
        lines = [l for l in out.splitlines()
                 if l.startswith(("adapter:", "  game frame", "  plain present")) or re.match(r"^[A-Z].*: load ", l)]
        timed = sum(1 for l in lines if ": load " in l)
        if code or timed != len(ids):
            failed = True
            report.append(f"GPU time: FAILED (exit {code}, {timed} of {len(ids)} looks timed)")
            report.extend(out.splitlines()[-20:])
        else:
            report.append("Offscreen GPU time at 3200x2000, true 4:3 (median / p95 / longest):")
            report.extend("  " + l for l in lines)

    if not args.skip_pacing:
        code, out = run(["cargo", "run", "--release", "-p", "sf-game", "--", "smoke", "--look", args.look])
        pacing = [l.removeprefix("window: ") for l in out.splitlines() if "pacing " in l and "window:" in l]
        # One verdict per look, ARCADE CABINET's first; the sharp picture's
        # and the frame delay's are left out.
        verdicts = [l for l in out.splitlines() if " pacing meets the ship bar" in l and "sharp pacing" not in l]
        report.append("Fullscreen pacing (smoke --look):")
        report.extend("  " + l for l in pacing)
        report.extend("  " + l for l in verdicts)
        if code and not verdicts or len(verdicts) != len(ids):
            failed = True
            report.append(f"  smoke exit {code}, {len(verdicts)} of {len(ids)} looks paced; last lines:")
            report.extend("  " + l for l in out.splitlines()[-15:])
        elif verdicts[-1].startswith("FAIL"):
            failed = True
        elif verdicts[0].startswith("FAIL"):
            report.append("  ARCADE CABINET missed the bar this run: it sits on it, so rerun before judging the look")

    report.append("Result: " + ("NOT at the ship bar, or a step failed: see above" if failed
                                else "holds the ship bar in this run"))
    print("\n".join(report))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
