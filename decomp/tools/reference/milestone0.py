"""Milestone-0 captures (ticket #15): record the MAME 0.289 captures the
copied engine's 1987 comparisons read, run the tests they unlock, and delete
them again, one batch at a time so the disk is never filled.

    python milestone0.py list
    python milestone0.py record <batch> [--jobs N]
    python milestone0.py test <batch> [--test-threads N]
    python milestone0.py clean <batch> [--keep]
    python milestone0.py all [--from <batch>] [--jobs N] [--test-threads N] [--keep]

Run it from this folder with the local interpreter (local/.venv). `all`
records, tests and cleans each batch in turn and stops at the first failure,
leaving that batch's captures in place. Before every recording it checks that
free space on the captures folder's drive stays above DISK_FLOOR (local/captures
may be a junction to a larger drive) and that the captures folder stays under
CAPTURE_BUDGET. With --keep, cleaning a batch moves its captures to a folder
beside the captures folder (its real path plus "-kept", about 182 GB for all
batches), and recording a batch takes them back from there while the scenario,
the capture scripts and MAME are the ones that made them. Logs go to local/milestone0/. The chosen captures, their
commands and results are documented in docs/reference/milestone-0-captures.md.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
SCENARIOS = HERE / "scenarios"
LOCAL = HERE / "local"
CAPTURE_ROOT = LOCAL / "captures"
# The files besides the scenario that decide what a recording holds.
CAPTURE_SCRIPTS = ("run_scenario.py", "run_audio_probe.py", "scenario.py", "lua_gen.py",
                   "driver_template.lua", "rom-manifest.json")
WORK = LOCAL / "milestone0"
DERIVED = WORK / "scenarios"

GB = 1024**3
DISK_FLOOR = 30 * GB
CAPTURE_BUDGET = 60 * GB
# The kept #2/#3 baselines (boot and sound test) take about 3.3 GB.
KEPT_BYTES_ALLOWANCE = 4 * GB
KEEP = frozenset(
    ["boot-a", "boot-b"]
    + [f"sound-test-0{n}-audio-{r}" for n in range(1, 5) for r in "ab"]
)

# Size model, measured on the boot and sound-test captures: one full
# checkpoint (pixels as RGBA and PNG plus the four RAM dumps) is about
# 390-420 KB; a frames.tsv row about 25 bytes; an audio probe adds the latch
# and chip taps and the WAV per frame, and the hooked device streams per
# frame of the hook window.
CHECKPOINT_BYTES = 430_000
FRAME_BYTES = 40
TAP_FRAME_BYTES = 3_200
WAV_FRAME_BYTES = 3_200
AUDIO_FRAME_BYTES = TAP_FRAME_BYTES + WAV_FRAME_BYTES
HOOK_FRAME_BYTES = 60_000


@dataclass(frozen=True)
class Capture:
    name: str
    scenario: str  # file name in scenarios/
    tool: str = "scenario"  # "scenario" (run_scenario.py) or "audio" (run_audio_probe.py)
    args: tuple[str, ...] = ()  # extra arguments for run_audio_probe.py
    drop_input: tuple[int, str] | None = None  # (frame, press) removed in a derived scenario
    source: str = ""  # where the recording command is documented


@dataclass(frozen=True)
class TestRun:
    package: str
    binaries: tuple[str, ...]
    include_ignored: bool = False


@dataclass(frozen=True)
class Batch:
    name: str
    why: str
    captures: tuple[str, ...]
    tests: tuple[TestRun, ...] = field(default=())


# --- the captures -----------------------------------------------------------

# Capture base names whose scenario file is not sf_<base>.json.
SHORT_NAMES = {
    "fight": "sf_fixed_fight_01.json",
    "fight-audit": "sf_fixed_fight_audit_01.json",
    "move": "sf_move_01.json",
    "idle": "sf_idle_scene_01.json",
    "crouch": "sf_crouch_01.json",
    "round2": "sf_round2_01.json",
    "round-end": "sf_round_end_01.json",
    "round-transition": "sf_round_transition_01.json",
}

DATA_BASES = [
    "boot-01", "attract-01", "attract-demo-01", "attract-demosound-off-01",
    "attract-music-off-01", "attract-music-off-02", "fight", "fight-audit",
    "cpu-01", "fixed-fight-power-on-01", "rng-inputs-01", "prefight-01",
    "coinage-01", "credit-select-01", "credits-01", "select-usa-01",
    "select4-01", "select4-02", "select4-03", "start-2p-01", "idle", "move",
    "crouch", "jump-01", "jump-02", "punch-01", "swap-01", "round2",
    "round-end", "round-transition", "round2-02", "doubleko-01", "doubleko-02",
    "timeover-01", "match-end-01", "continue-01", "gameover-credit-01",
    "no-continue-01", "name-entry-01", "name-entry-02", "challenger-01",
    "versus-carry-01", "versus-carry-02", "full-1p-01", "full-2p-01",
    "buyin-01", "demosound-coin-01", "demosound-off-02", "fixed-fight-slow-01",
    "freeze-01", "flip-01", "flip-02",
]
DATA_BASES += [f"normals-{n:02}" for n in range(1, 6)]
DATA_BASES += [f"crouch-attacks-{n:02}" for n in range(1, 6)]
DATA_BASES += [f"jump-attacks-{n:02}" for n in range(1, 8)]
DATA_BASES += [f"specials-{n:02}" for n in range(1, 5)]
DATA_BASES += [f"hadoken-{n:02}" for n in range(1, 4)]
DATA_BASES += [f"ken-{n:02}" for n in range(1, 6)]
DATA_BASES += [f"retsu-{n:02}" for n in range(1, 3)]
DATA_BASES += [f"blocks-{n:02}" for n in range(1, 7)]
DATA_BASES += [f"win-{n:02}" for n in range(1, 11)]
DATA_BASES += [f"bonus-{n:02}" for n in range(1, 5)]
DATA_BASES += [f"dip-boot-{n:02}" for n in range(1, 9)]
DATA_BASES += [f"dip-smoke-{n:02}" for n in range(1, 4)]
DATA_BASES += [f"fixed-fight-dsw-{n:02}" for n in range(1, 5)]
DATA_BASES += [f"service-{n}" for n in ("01", "02", "03a", "03b")]
DATA_BASES += [f"1p-{k}-01" for k in ("block", "crouch", "held", "jump", "hadoken",
                                      "tatsumaki", "round3", "draw", "doubleko")]


def _scenario_file(base: str) -> str:
    return SHORT_NAMES.get(base, "sf_" + base.replace("-", "_") + ".json")


def _build_captures() -> dict[str, Capture]:
    caps: dict[str, Capture] = {}
    for base in DATA_BASES:
        for run in "ab":
            name = f"{base}-run-{run}"
            caps[name] = Capture(name, _scenario_file(base),
                                 source="run_scenario.py (sf1-port docs/reference/mame-baseline.md)")
    caps["music-03-audio-a"] = Capture(
        "music-03-audio-a", "sf_music_03.json", tool="audio",
        args=("--hook-window", "7185", "7395"),
        source="sf1-port docs/reference/music-stops.md (window D)")
    caps["fight-audio-a"] = Capture(
        "fight-audio-a", "sf_fixed_fight_01.json", tool="audio",
        args=("--hook-window", "4740", "4840"),
        source="sf1-port docs/reference/fight-samples.md")
    caps["freeze-audio-probe"] = Capture(
        "freeze-audio-probe", "sf_freeze_01.json", tool="audio", args=("--no-wav",),
        source="not documented in sf1-port; freeze.md uses only its latch taps, which every run_audio_probe.py run writes")
    caps["prefight-no1900-probe"] = Capture(
        "prefight-no1900-probe", "sf_prefight_01.json", drop_input=(1900, "start1"),
        source="sf1-port docs/reference/prefight.md (sf-prefight-01 without the frame-1900 start1 press)")
    return caps


CAPTURES = _build_captures()


def ab(*bases: str) -> tuple[str, ...]:
    return tuple(f"{b}-run-{r}" for b in bases for r in "ab")


def series(prefix: str, count: int) -> tuple[str, ...]:
    return ab(*(f"{prefix}-{n:02}" for n in range(1, count + 1)))


def engine(*binaries: str, include_ignored: bool = False) -> TestRun:
    return TestRun("sf-engine", binaries, include_ignored)


# --- the batches ------------------------------------------------------------

BATCHES: tuple[Batch, ...] = (
    Batch(
        "boot-attract",
        "Power-on, attract loop, title and credit screens, country select and "
        "the pre-fight screens of the fixed fight, with the fixed-fight and "
        "CPU-fight baselines most other tests start from.",
        ab("boot-01", "attract-01", "attract-demo-01", "attract-demosound-off-01",
           "attract-music-off-01", "fight-audit", "cpu-01", "fixed-fight-power-on-01",
           "rng-inputs-01", "prefight-01", "coinage-01", "credit-select-01",
           "credits-01", "select-usa-01", "select4-01", "select4-02", "start-2p-01",
           "idle")
        + ("fight-run-a", "move-run-a", "round2-run-a", "music-03-audio-a",
           "fight-audio-a", "prefight-no1900-probe"),
        (engine("power_on_boot", "attract_from_794", "prefight_from_1865",
                "start_screen_credits", "milestone_audit", "task_scheduler",
                "idle_scene", "ai_tables", "cpu_scene"),
         TestRun("sf-video", ("frame790", "frame1500", "frame2280"))),
    ),
    Batch(
        "fight-moves",
        "The versus fight scenes from the checkpoint-2450 fixture: walking, "
        "crouching, jumping, every standing, crouching and jumping normal, the "
        "specials, Ken, Retsu's reactions, blocking and the slot swap; and the "
        "21 ignored optional-fix tests, which compare the optional fixes turned off "
        "against these captures.",
        ab("move", "crouch", "jump-01", "jump-02", "punch-01", "swap-01")
        + series("normals", 5) + series("crouch-attacks", 5)
        + series("jump-attacks", 7) + series("specials", 4) + series("hadoken", 3)
        + series("ken", 5) + series("retsu", 2) + series("blocks", 6)
        + ("round2-run-a", "cpu-01-run-a", "1p-block-01-run-a", "1p-held-01-run-a",
           "doubleko-01-run-a", "round2-02-run-a", "credits-01-run-a"),
        (engine("versus_scene", "crouch_scene", "jump_scene", "jump_diagonal_scene",
                "punch_scene", "standing_attacks_scene", "crouch_attacks_scene",
                "jump_attacks_scene", "specials_scene", "hadoken_scene",
                "ken_attacks_scene", "retsu_reactions", "blocks_scene", "swap_scene"),
         engine("blocking_and_shoto_symmetry_fixes", "command_walk_and_jump_fixes",
                "damage_timer_and_ai_fixes", "match_config_and_input_fixes",
                "snapshots", include_ignored=True)),
    ),
    Batch(
        "rounds",
        "Round ends, the round timer, round transitions and round 2, KO, "
        "double KO, time over and draws, and the one-player fights against "
        "the CPU (breadth, specials, round 3).",
        ab("round-end", "round-transition", "round2-02", "doubleko-01", "timeover-01",
           "1p-block-01", "1p-crouch-01", "1p-held-01", "1p-jump-01", "1p-hadoken-01",
           "1p-tatsumaki-01", "1p-round3-01", "1p-draw-01", "1p-doubleko-01")
        + ("blocks-01-run-a", "round2-run-a", "cpu-01-run-a"),
        (engine("round_timer", "round_result", "round_transition", "round2_scene",
                "cpu_follow_up", "round_outcomes", "one_player_breadth_scene",
                "one_player_specials_scene", "one_player_round3"),),
    ),
    Batch(
        "match-end",
        "Match end, continue, game over, name entry, a challenger joining, "
        "two-player versus carry-over and the full two-player game.",
        ab("match-end-01", "continue-01", "doubleko-02", "gameover-credit-01",
           "name-entry-01", "name-entry-02", "challenger-01", "versus-carry-01",
           "versus-carry-02", "full-2p-01")
        + ("cpu-01-run-a", "fight-audit-run-a", "music-03-audio-a", "round2-02-run-a",
           "doubleko-01-run-a", "fight-run-a"),
        (engine("cpu_match_win", "game_over", "name_entry", "challenger",
                "versus_carry", "full_2p"),),
    ),
    Batch(
        "arcade-1",
        "Arcade progression, first half: Retsu, Geki, Joe, Mike and Lee, the "
        "first two bonus stages and the travel map.",
        ab("win-01", "win-02", "win-03", "win-04", "win-05", "bonus-01", "bonus-02"),
        (engine("match_win", "geki", "travel_map", "joe", "mike", "lee",
                "bonus_japan", "bonus_stage1"),),
    ),
    Batch(
        "arcade-2",
        "Arcade progression, second half: Gen, Birdie, Eagle, Adon and Sagat, "
        "the last two bonus stages, the ending and the full one-player game.",
        ab("win-06", "win-07", "win-08", "win-09", "win-10", "bonus-03", "bonus-04",
           "full-1p-01")
        + ("win-05-run-a",),
        (engine("gen", "birdie", "eagle", "adon", "sagat", "ending", "full_1p",
                "bonus_stage2", "bonus_stage3"),),
    ),
    Batch(
        "dip-switches",
        "The DIP switches: boot with each setting, coinage, demo sound, "
        "attract music, buy-in, continue, difficulty and game speed in the "
        "fixed fight, the freeze switch and flip screen as switches.",
        ab("attract-music-off-02", "buyin-01", "coinage-01", "demosound-coin-01",
           "demosound-off-02", "fixed-fight-slow-01", "flip-02", "freeze-01",
           "no-continue-01", "select4-03")
        + series("dip-boot", 8) + series("dip-smoke", 3) + series("fixed-fight-dsw", 4)
        + ("challenger-01-run-a", "flip-01-run-a", "match-end-01-run-a",
           "select4-01-run-a", "freeze-audio-probe"),
        (engine("dip_switches", "fixed_fight_dips", "fixed_fight_slow", "freeze"),),
    ),
    Batch(
        "flip-service",
        "The flipped screen through a whole fight, and service mode.",
        ab("flip-01", "service-01", "service-02", "service-03a", "service-03b")
        + ("fight-audit-run-a", "fight-run-a"),
        (engine("flip_screen", "service_mode"),),
    ),
)


# After its tests, every batch: the state's round trip over its recordings
# (docs/adr/0006-state-in-types-projected-to-the-original-layout.md).
ROUND_TRIP = engine("state_round_trip")


def batch(name: str) -> Batch:
    for b in BATCHES:
        if b.name == name:
            return b
    raise KeyError(name)


# --- pure helpers -----------------------------------------------------------

def derive_scenario(data: dict, drop_frame: int, drop_press: str) -> dict:
    """A copy of a scenario without the input pressed at drop_frame."""
    out = copy.deepcopy(data)
    kept = [e for e in out["inputs"] if not (e["frame"] == drop_frame and e["press"] == drop_press)]
    if len(kept) != len(out["inputs"]) - 1:
        raise ValueError(f"no single {drop_press} press at frame {drop_frame}")
    out["inputs"] = kept
    return out


def scenario_path(cap: Capture, derived: Path = DERIVED) -> Path:
    if cap.drop_input:
        return derived / f"{cap.name}.json"
    return SCENARIOS / cap.scenario


def record_command(cap: Capture, python: str = sys.executable,
                   captures: Path = CAPTURE_ROOT, derived: Path = DERIVED) -> list[str]:
    script = "run_audio_probe.py" if cap.tool == "audio" else "run_scenario.py"
    return [python, str(HERE / script), str(scenario_path(cap, derived)),
            "--out", str(captures / cap.name), *cap.args]


def test_commands(b: Batch, test_threads: int | None = None) -> list[list[str]]:
    cmds = []
    for run in (*b.tests, ROUND_TRIP):
        cmd = ["cargo", "nextest", "run", "--cargo-profile", "suite", "--build-jobs", "4",
               "--color", "never", "--success-output", "immediate", "-p", run.package]
        for binary in run.binaries:
            cmd += ["--test", binary]
        if run.include_ignored:
            cmd += ["--run-ignored", "all"]
        if test_threads:
            cmd += ["--test-threads", str(test_threads)]
        cmds.append(cmd)
    return cmds


def estimate_bytes(cap: Capture, scenario: dict) -> int:
    frames = scenario["duration_frames"]
    checkpoints = len(scenario.get("observations", {}).get("checkpoints", []))
    size = checkpoints * CHECKPOINT_BYTES + frames * FRAME_BYTES
    if cap.tool == "audio":
        size += frames * (TAP_FRAME_BYTES if "--no-wav" in cap.args else AUDIO_FRAME_BYTES)
        if "--hook-window" in cap.args:
            i = cap.args.index("--hook-window")
            f0, f1 = int(cap.args[i + 1]), int(cap.args[i + 2])
            size += (f1 - f0 + 1) * HOOK_FRAME_BYTES
    return size


def estimate_capture(cap: Capture) -> int:
    data = json.loads((SCENARIOS / cap.scenario).read_text(encoding="utf-8"))
    return estimate_bytes(cap, data)


def disk_check(free: int, used: int, need: int,
               floor: int = DISK_FLOOR, budget: int = CAPTURE_BUDGET) -> str | None:
    """None when recording `need` more bytes keeps free space above the floor
    and the captures folder within the budget, else the reason it does not."""
    if free - need < floor:
        return (f"free space would fall to {(free - need) / GB:.1f} GB, "
                f"under the {floor / GB:.0f} GB floor")
    if used + need > budget:
        return (f"captures would reach {(used + need) / GB:.1f} GB, "
                f"over the {budget / GB:.0f} GB budget")
    return None


@dataclass
class Summary:
    passed: int = 0
    failed: int = 0
    ignored: int = 0
    skips: list[str] = field(default_factory=list)
    binaries: dict[str, tuple[int, int]] = field(default_factory=dict)  # passed, failed


# nextest's line for a finished test: its result, the time, its place in the
# run, the package (and binary, for one in tests/), and the test's name.
FINISHED = re.compile(r"^\s+(PASS|FAIL|ABORT|SIGNAL|TIMEOUT|LEAK)\S* \[[^]]*\] \([^)]*\) (\S+) ")
SUMMARY = re.compile(r"^\s+Summary \[")
SKIPPED = re.compile(r"(\d+) skipped")


def summarize(log: str) -> Summary:
    """Count nextest's results."""
    s = Summary()
    current = "?"
    for line in log.splitlines():
        if SUMMARY.match(line):
            # The failures are listed again after it.
            m = SKIPPED.search(line)
            s.ignored = int(m.group(1)) if m else 0
            break
        m = FINISHED.match(line)
        if m:
            current = m.group(2).split("::")[-1]
            passed = m.group(1) in ("PASS", "LEAK")
            p, f = s.binaries.get(current, (0, 0))
            s.binaries[current] = (p + passed, f + (not passed))
            s.passed += passed
            s.failed += not passed
        elif "skipping" in line.lower():
            s.skips.append(f"{current}: {line.strip()}")
    return s


# --- side effects -----------------------------------------------------------

def dir_bytes(path: Path) -> int:
    total = 0
    try:
        entries = list(os.scandir(path))
    except FileNotFoundError:
        return 0
    for e in entries:
        if e.is_dir(follow_symlinks=False):
            total += dir_bytes(Path(e.path))
        elif e.is_file(follow_symlinks=False):
            total += e.stat(follow_symlinks=False).st_size
    return total


def present(cap: Capture) -> bool:
    d = CAPTURE_ROOT / cap.name
    done = "summary.json" if cap.tool == "scenario" else "audio_taps.tsv"
    return (d / "frames.tsv").is_file() and (d / "meta.tsv").is_file() and (d / done).is_file()


def log_row(file: str, *cells) -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    path = WORK / file
    stamp = datetime.now(timezone.utc).isoformat(timespec="seconds")
    with path.open("a", encoding="utf-8") as f:
        f.write("\t".join([stamp, *(str(c) for c in cells)]) + "\n")


def recording_key(cap: Capture) -> str:
    """A hash of what decides a recording: its scenario, the capture scripts
    (line endings aside), its arguments and the MAME program."""
    data = json.loads((SCENARIOS / cap.scenario).read_text(encoding="utf-8"))
    if cap.drop_input:
        data = derive_scenario(data, *cap.drop_input)
    h = hashlib.sha256(json.dumps([cap.tool, cap.args, data], sort_keys=True).encode())
    for name in CAPTURE_SCRIPTS:
        h.update((HERE / name).read_bytes().replace(b"\r\n", b"\n"))
    mame = LOCAL / "mame" / "mame.exe"
    if mame.is_file():
        st = mame.stat()
        h.update(f"{st.st_size} {st.st_mtime_ns}".encode())
    return h.hexdigest()


def kept_root() -> Path:
    """Beside the captures folder itself, so that moves stay on its drive."""
    real = CAPTURE_ROOT.resolve()
    return real.with_name(real.name + "-kept")


def key_file(folder: Path) -> Path:
    """What made a capture (recording_key): beside its folder, not in it, since
    the tests count and compare the files a recording has."""
    return folder.with_name(folder.name + ".key")


def has_key(folder: Path, key: str) -> bool:
    path = key_file(folder)
    return path.is_file() and path.read_text(encoding="utf-8") == key


def restore(cap: Capture) -> bool:
    """Take a kept capture back, if what made it has not changed."""
    kept, out = kept_root() / cap.name, CAPTURE_ROOT / cap.name
    if not kept.is_dir() or not has_key(kept, recording_key(cap)):
        return False
    if out.exists():
        shutil.rmtree(out)
    kept.rename(out)
    key_file(kept).replace(key_file(out))
    return present(cap)


def keep(cap: Capture) -> bool:
    """Move a capture to the kept folder. One without a key (made before
    keys were written) is not kept."""
    out, kept = CAPTURE_ROOT / cap.name, kept_root() / cap.name
    if not present(cap) or not key_file(out).is_file():
        return False
    kept.parent.mkdir(exist_ok=True)
    if kept.exists():
        shutil.rmtree(kept)
    out.rename(kept)
    key_file(out).replace(key_file(kept))
    return True


class Disk:
    """Free space and captures-folder use, with in-flight recordings reserved.
    The folder is measured once; finished recordings are added as they land
    (walking hundreds of thousands of files per recording is far too slow)."""

    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.reserved = 0
        self.used = dir_bytes(CAPTURE_ROOT)
        self.peak = self.used

    def reserve(self, need: int) -> str | None:
        with self.lock:
            free = shutil.disk_usage(CAPTURE_ROOT).free - self.reserved
            reason = disk_check(free, self.used + self.reserved, need)
            if reason is None:
                self.reserved += need
            return reason

    def release(self, need: int, actual: int) -> None:
        with self.lock:
            self.reserved -= need
            self.used += actual
            self.peak = max(self.peak, self.used)


def record_one(cap: Capture, disk: Disk, batch_name: str) -> bool:
    need = estimate_capture(cap)
    reason = disk.reserve(need)
    if reason:
        print(f"[record] {cap.name}: not recorded: {reason}", flush=True)
        return False
    actual = 0
    try:
        if cap.drop_input:
            DERIVED.mkdir(parents=True, exist_ok=True)
            data = json.loads((SCENARIOS / cap.scenario).read_text(encoding="utf-8"))
            frame, press = cap.drop_input
            scenario_path(cap).write_text(json.dumps(derive_scenario(data, frame, press), indent=1),
                                          encoding="utf-8")
        out = CAPTURE_ROOT / cap.name
        if out.exists():
            shutil.rmtree(out)
        key_file(out).unlink(missing_ok=True)
        key = recording_key(cap)
        cmd = record_command(cap)
        print(f"[record] {cap.name}: {' '.join(cmd[1:])}", flush=True)
        started = time.monotonic()
        proc = subprocess.run(cmd, cwd=HERE, capture_output=True, text=True)
        seconds = time.monotonic() - started
        if proc.returncode != 0 or not present(cap):
            (WORK / f"{cap.name}.record.log").write_text(proc.stdout + proc.stderr, encoding="utf-8")
            print(f"[record] {cap.name}: FAILED (exit {proc.returncode:#x}); see local/milestone0/{cap.name}.record.log",
                  flush=True)
            shutil.rmtree(out, ignore_errors=True)
            return False
        key_file(out).write_text(key, encoding="utf-8")
        size = actual = dir_bytes(out)
        free = shutil.disk_usage(CAPTURE_ROOT).free
        log_row("record.tsv", batch_name, cap.name, size, f"{seconds:.1f}", need, free)
        print(f"[record] {cap.name}: {size / 1e6:.0f} MB in {seconds:.0f} s; {free / GB:.1f} GB free",
              flush=True)
        return True
    finally:
        disk.release(need, actual)


def record(b: Batch, jobs: int = 1) -> int:
    todo = [CAPTURES[n] for n in b.captures if not present(CAPTURES[n])]
    restored = [c.name for c in todo if restore(c)]
    if restored:
        print(f"[record] batch {b.name}: {len(restored)} kept captures taken back", flush=True)
        todo = [c for c in todo if c.name not in restored]
    disk = Disk()
    need = sum(estimate_capture(c) for c in todo)
    reason = disk_check(shutil.disk_usage(CAPTURE_ROOT).free, dir_bytes(CAPTURE_ROOT), need)
    if reason:
        print(f"[record] batch {b.name} ({need / GB:.1f} GB to record): {reason}")
        return 2
    print(f"[record] batch {b.name}: {len(todo)} captures to record, about {need / GB:.1f} GB", flush=True)
    started = time.monotonic()
    with ThreadPoolExecutor(max_workers=max(1, jobs)) as pool:
        results = list(pool.map(lambda c: record_one(c, disk, b.name), todo))
    total = disk.used
    log_row("batches.tsv", b.name, "record", f"{time.monotonic() - started:.0f}", disk.peak, total)
    print(f"[record] batch {b.name}: captures folder {total / GB:.1f} GB, peak {disk.peak / GB:.1f} GB", flush=True)
    return 0 if all(results) else 1


def test(b: Batch, test_threads: int | None = None) -> int:
    WORK.mkdir(parents=True, exist_ok=True)
    missing = [n for n in b.captures if not present(CAPTURES[n])]
    if missing:
        print(f"[test] batch {b.name}: captures missing: {', '.join(missing)}")
        return 2
    status = 0
    for i, cmd in enumerate(test_commands(b, test_threads)):
        log_path = WORK / f"{b.name}-test-{i}.log"
        print(f"[test] {' '.join(cmd)}  (log: local/milestone0/{log_path.name})", flush=True)
        started = time.monotonic()
        with log_path.open("w", encoding="utf-8", errors="replace") as log:
            proc = subprocess.run(cmd, cwd=REPO, stdout=log, stderr=subprocess.STDOUT)
        seconds = time.monotonic() - started
        s = summarize(log_path.read_text(encoding="utf-8", errors="replace"))
        for binary, (p, f) in sorted(s.binaries.items()):
            print(f"[test]   {binary}: {p} passed, {f} failed")
        for line in s.skips:
            print(f"[test]   SKIP {line}")
        print(f"[test] {s.passed} passed, {s.failed} failed, {s.ignored} ignored, "
              f"{len(s.skips)} skip messages, exit {proc.returncode}, {seconds:.0f} s", flush=True)
        log_row("tests.tsv", b.name, i, s.passed, s.failed, s.ignored, len(s.skips),
                proc.returncode, f"{seconds:.0f}")
        if proc.returncode != 0 or s.failed:
            status = 1
    return status


def clean(b: Batch, keep_captures: bool = False) -> int:
    for name in b.captures:
        if name in KEEP:
            continue
        if keep_captures and keep(CAPTURES[name]):
            continue
        d = CAPTURE_ROOT / name
        if d.exists():
            shutil.rmtree(d)
        key_file(d).unlink(missing_ok=True)
    done = f"kept in {kept_root()}" if keep_captures else "removed"
    print(f"[clean] batch {b.name}: {done}; captures folder {dir_bytes(CAPTURE_ROOT) / GB:.1f} GB, "
          f"{shutil.disk_usage(CAPTURE_ROOT).free / GB:.1f} GB free")
    return 0


def list_batches() -> int:
    for b in BATCHES:
        size = sum(estimate_capture(CAPTURES[n]) for n in b.captures)
        print(f"{b.name}: {len(b.captures)} captures, about {size / GB:.1f} GB")
        print(f"  {b.why}")
        print(f"  captures: {' '.join(b.captures)}")
        for run in (*b.tests, ROUND_TRIP):
            extra = " (with --include-ignored)" if run.include_ignored else ""
            print(f"  tests: -p {run.package} {' '.join(run.binaries)}{extra}")
    return 0


def run_all(start: str | None, jobs: int, test_threads: int | None,
            keep_captures: bool = False) -> int:
    names = [b.name for b in BATCHES]
    first = names.index(start) if start else 0
    for b in BATCHES[first:]:
        print(f"=== batch {b.name}", flush=True)
        if record(b, jobs):
            print(f"stopped: recording batch {b.name} failed")
            return 1
        if test(b, test_threads):
            print(f"stopped: tests of batch {b.name} failed; its captures are left in place")
            return 1
        clean(b, keep_captures)
    return 0


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=["list", "record", "test", "clean", "all"])
    ap.add_argument("batch", nargs="?")
    ap.add_argument("--from", dest="start", help="with all: start at this batch")
    ap.add_argument("--jobs", type=int, default=1, help="MAME recordings at once (default 1)")
    ap.add_argument("--test-threads", type=int, help="passed to the test binaries")
    ap.add_argument("--keep", action="store_true",
                    help="with clean or all: keep the captures for later runs instead of deleting them")
    a = ap.parse_args(argv)
    if a.command == "list":
        return list_batches()
    if a.command == "all":
        return run_all(a.start, a.jobs, a.test_threads, a.keep)
    if not a.batch:
        ap.error(f"{a.command} needs a batch: {', '.join(b.name for b in BATCHES)}")
    b = batch(a.batch)
    if a.command == "record":
        return record(b, a.jobs)
    if a.command == "test":
        return test(b, a.test_threads)
    return clean(b, a.keep)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
