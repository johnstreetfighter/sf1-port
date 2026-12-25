#!/usr/bin/env python3
"""Executed coverage of the three original programs, from MAME (ticket #8).

    python tools/reference/coverage.py probe [--jobs N] [--scenario ID ...]
    python tools/reference/coverage.py executed

`probe` runs every pinned scenario in `tools/reference/scenarios/` in MAME
0.289 with a Lua tap on each program's ROM that records every instruction
address the CPU runs, and writes one TSV per scenario to
`tools/reference/local/coverage/` (local, not committed). `executed` merges
them into `tools/reference/coverage/executed-<cpu>.txt`, which are committed:
one address per line, the instructions some recording has executed. The
ledger (`cargo run -p sf-ledger`) reads them.

The method is sf1-port's (its ticket #51), with the taps widened from the
code ranges sf1-port knew to each program's whole ROM, so that code run
anywhere is seen:

- 68000: every read of the program ROM (0x00000..0x5ffff) records the
  current instruction's address. An instruction always fetches its opcode
  from the ROM, so each one is recorded; operand and data reads record the
  same instruction again.
  Address 0 is left out: the reset reads the vectors there before any
  instruction runs.
- Z80s: an opcode fetch is a read at the current address, so a read at
  offset == PC records it. The music Z80's ROM is 0x0000..0x7fff; the ADPCM
  Z80's tap covers its whole space, the banked samples included.

The main loop and the Z80 idle loops run millions of times; each one's tap
is removed once every instruction of that loop has been recorded (sf1-port's
"spin" taps), which changes nothing recorded.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import pathlib
import subprocess
import sys

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "tools" / "reference"))
from lua_gen import generate_cfg  # noqa: E402
from run_scenario import BASELINE_OPTIONS  # noqa: E402
from scenario import DIP_FIELDS, Scenario, compute_input_events, load_scenario  # noqa: E402

SCENARIOS_DIR = REPO_ROOT / "tools" / "reference" / "scenarios"
LOCAL_DIR = REPO_ROOT / "tools" / "reference" / "local"
PROBE_DIR = LOCAL_DIR / "coverage"
MAME_DIR = LOCAL_DIR / "mame"
MAME_EXE = MAME_DIR / "mame.exe"
ROMS_DIR = LOCAL_DIR / "roms"
EXECUTED_DIR = REPO_ROOT / "tools" / "reference" / "coverage"

CPUS = ("maincpu", "audiocpu", "audio2")

# (cpu, tap start, tap end): the reads that are recorded.
TAPS = {
    "maincpu": (0x00000, 0x5FFFF),
    "audiocpu": (0x0000, 0x7FFF),
    "audio2": (0x0000, 0xFFFF),
}

# Loops run every frame: (cpu, first, last, the loop's instruction addresses).
SPINS = [
    ("maincpu", 0x3B19A, 0x3B1D5, [
        0x3B19A, 0x3B19E, 0x3B1A4, 0x3B1A6, 0x3B1AC, 0x3B1B0, 0x3B1B6, 0x3B1BA,
        0x3B1C0, 0x3B1C4, 0x3B1CA, 0x3B1CE, 0x3B1D0, 0x3B1D2,
    ]),
    ("audiocpu", 0x0009, 0x000B, [0x0009, 0x000A]),
    ("audio2", 0x0028, 0x002B, [0x0028, 0x002A]),
    ("audio2", 0x0038, 0x004B, [
        0x0038, 0x0039, 0x003B, 0x003D, 0x0041, 0x0043, 0x0044, 0x0045,
        0x0046, 0x0047, 0x004A,
    ]),
    ("audio2", 0x0065, 0x008C, [
        0x0065, 0x0066, 0x0068, 0x0069, 0x006B, 0x006F, 0x0071, 0x0074,
        0x0075, 0x0076, 0x0077, 0x0079, 0x007B, 0x007C, 0x007F, 0x0080,
        0x0082, 0x0083, 0x0084, 0x0085, 0x0087, 0x0088, 0x0089, 0x008A,
        0x008B, 0x008C,
    ]),
]


def tap_ranges(cpu: str) -> list[tuple[int, int, list[int] | None]]:
    """The cpu's tap split around its spin loops: (first, last, spin or None)."""
    lo, hi = TAPS[cpu]
    spins = sorted((a, b, pcs) for c, a, b, pcs in SPINS if c == cpu)
    out: list[tuple[int, int, list[int] | None]] = []
    at = lo
    for a, b, pcs in spins:
        if at < a:
            out.append((at, a - 1, None))
        out.append((a, b, pcs))
        at = b + 1
    if at <= hi:
        out.append((at, hi, None))
    return out


def _lua_taps(cpu: str, var: str) -> str:
    lines = []
    # The 68000 records the current instruction on any ROM read; a Z80 only
    # on the opcode fetch itself.
    # The 68000's reads of its reset vectors come with the current address
    # still 0, which holds the stack pointer and is never code.
    cond = "pc ~= 0" if cpu == "maincpu" else "offset == pc"
    for i, (a, b, spin) in enumerate(tap_ranges(cpu)):
        name = f"cov_{cpu}_{i}"
        if spin is None:
            lines.append(
                f'KEEP[#KEEP + 1] = {var}_mem:install_read_tap(0x{a:x}, 0x{b:x}, "{name}", function(offset, data, mask)\n'
                f"  local pc = {var}_pc.value\n"
                f"  if {cond} and seen.{cpu}[pc] == nil then seen.{cpu}[pc] = frame end\n"
                f"end)"
            )
        else:
            pcs = "{" + ", ".join(f"0x{p:x}" for p in spin) + "}"
            lines.append(
                f"do\n"
                f"  local spin = {pcs}\n"
                f"  local tap = nil\n"
                f'  tap = {var}_mem:install_read_tap(0x{a:x}, 0x{b:x}, "{name}", function(offset, data, mask)\n'
                f"    local pc = {var}_pc.value\n"
                f"    if {cond} and seen.{cpu}[pc] == nil then\n"
                f"      seen.{cpu}[pc] = frame\n"
                f"      if tap ~= nil and all_seen(seen.{cpu}, spin) then tap:remove(); tap = nil end\n"
                f"    end\n"
                f"  end)\n"
                f"  KEEP[#KEEP + 1] = tap\n"
                f"end"
            )
    return "\n".join(lines)


def build_lua(s: Scenario, out_tsv: pathlib.Path) -> str:
    events = ",\n  ".join(
        f'{{frame={int(e["frame"])}, port={json.dumps(e["port"])}, mask=0x{int(e["mask"]):04x}, state={int(e["state"])}}}'
        for e in compute_input_events(s)
    )
    dips = []
    previous = {"DSW1": s.dsw1, "DSW2": s.dsw2}
    for change in s.dip_changes:
        fields = []
        for spec in DIP_FIELDS:
            old = previous[spec.port]
            new = change.dsw1 if spec.port == "DSW1" else change.dsw2
            if (old & spec.mask) != (new & spec.mask):
                fields.append(f"{{port={json.dumps(spec.port)}, mask=0x{spec.mask:04x}, value=0x{new & spec.mask:04x}}}")
        dips.append(f"{{frame={change.frame}, changes={{" + ", ".join(fields) + "}}")
        previous = {"DSW1": change.dsw1, "DSW2": change.dsw2}
    return f"""
local frames_target = {int(s.duration_frames)}
local out_path = {json.dumps(str(out_tsv.resolve()))}
local input_events = {{
  {events}
}}
local dip_changes = {{
  {",\n  ".join(dips)}
}}
local frame = 0
local seen = {{maincpu = {{}}, audiocpu = {{}}, audio2 = {{}}}}
local function all_seen(t, list)
  for i = 1, #list do if t[list[i]] == nil then return false end end
  return true
end
local devices = manager.machine.devices
local m_mem = devices[":maincpu"].spaces["program"]
local a_mem = devices[":audiocpu"].spaces["program"]
local a2_mem = devices[":audio2"].spaces["program"]
local m_pc = devices[":maincpu"].state["CURPC"]
local a_pc = devices[":audiocpu"].state["CURPC"]
local a2_pc = devices[":audio2"].state["CURPC"]
_G.KEEP = {{}}
local KEEP = _G.KEEP
{_lua_taps("maincpu", "m")}
{_lua_taps("audiocpu", "a")}
{_lua_taps("audio2", "a2")}

local ports = {{}}
for k, v in pairs(manager.machine.ioport.ports) do ports[k] = v end
local function find_field(tag, mask)
  local p = ports[":" .. tag]
  if not p then return nil end
  for _, f in pairs(p.fields) do if f.mask == mask then return f end end
  return nil
end
local next_dip = 1
local next_event = 1
emu.register_frame_done(function()
  local _ = #KEEP
  if frame >= frames_target then
    local f = assert(io.open(out_path, "wb"))
    f:write("cpu\\tpc\\tfirst_frame\\n")
    for _, cpu in ipairs({{"maincpu", "audiocpu", "audio2"}}) do
      local pcs = {{}}
      for k, _ in pairs(seen[cpu]) do pcs[#pcs + 1] = k end
      table.sort(pcs)
      for _, pc in ipairs(pcs) do f:write(string.format("%s\\t0x%05x\\t%d\\n", cpu, pc, seen[cpu][pc])) end
    end
    f:close()
    manager.machine:exit()
    return
  end
  while next_dip <= #dip_changes and dip_changes[next_dip].frame <= frame do
    for _, c in ipairs(dip_changes[next_dip].changes) do assert(find_field(c.port, c.mask)).user_value = c.value end
    next_dip = next_dip + 1
  end
  while next_event <= #input_events and input_events[next_event].frame <= frame do
    local ev = input_events[next_event]
    local fld = find_field(ev.port, ev.mask)
    if fld then if ev.state == 1 then fld:set_value(1) else fld:clear_value() end end
    next_event = next_event + 1
  end
  frame = frame + 1
end)
"""


def probe_one(path: pathlib.Path) -> tuple[str, str | None]:
    s = load_scenario(path)
    out = PROBE_DIR / f"{s.scenario_id}.tsv"
    part = out.with_suffix(".part")
    lua = PROBE_DIR / f"_{s.scenario_id}.lua"
    cfg = PROBE_DIR / f"_cfg_{s.scenario_id}"
    cfg.mkdir(parents=True, exist_ok=True)
    opts = list(BASELINE_OPTIONS)
    if s.dipswitches_explicit:
        opts = [o for o in opts if o != "-noreadconfig"]
        (cfg / f"{s.machine_set}.cfg").write_text(generate_cfg(s), encoding="utf-8")
    lua.write_text(build_lua(s, part), encoding="utf-8")
    try:
        res = subprocess.run(
            [str(MAME_EXE.resolve()), s.machine_set, "-rompath", str(ROMS_DIR.resolve()), *opts,
             "-cfg_directory", str(cfg.resolve()), "-autoboot_delay", "0", "-autoboot_script", str(lua.resolve())],
            cwd=str(MAME_DIR), capture_output=True, text=True,
        )
        if res.returncode != 0 or not part.exists():
            return s.scenario_id, f"rc={res.returncode}: {res.stderr[-400:]}"
        part.replace(out)
        return s.scenario_id, None
    finally:
        lua.unlink(missing_ok=True)
        for f in cfg.glob("*"):
            f.unlink()
        cfg.rmdir()


def probe(jobs: int, only: list[str]) -> int:
    PROBE_DIR.mkdir(parents=True, exist_ok=True)
    paths = sorted(SCENARIOS_DIR.glob("*.json"))
    if only:
        paths = [p for p in paths if load_scenario(p).scenario_id in only]
    todo = [p for p in paths if not (PROBE_DIR / f"{load_scenario(p).scenario_id}.tsv").exists()]
    print(f"[probe] {len(paths)} scenarios, {len(todo)} to run, {jobs} at once", flush=True)
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as ex:
        for done, (sid, err) in enumerate(ex.map(probe_one, todo), 1):
            if err:
                failed += 1
                print(f"[probe] {sid}: FAILED {err}", flush=True)
            else:
                print(f"[probe] {done}/{len(todo)} {sid}", flush=True)
    return 1 if failed else 0


def read_probe(path: pathlib.Path) -> dict[str, set[int]]:
    pcs: dict[str, set[int]] = {c: set() for c in CPUS}
    for line in path.read_text(encoding="utf-8").splitlines()[1:]:
        cpu, pc, _ = line.split("\t")
        pcs[cpu].add(int(pc, 16))
    return pcs


def executed() -> int:
    paths = sorted(SCENARIOS_DIR.glob("*.json"))
    union: dict[str, set[int]] = {c: set() for c in CPUS}
    missing = []
    for p in paths:
        sid = load_scenario(p).scenario_id
        tsv = PROBE_DIR / f"{sid}.tsv"
        if not tsv.exists():
            missing.append(sid)
            continue
        for cpu, pcs in read_probe(tsv).items():
            union[cpu] |= pcs
    if missing:
        print(f"[executed] {len(missing)} scenarios not probed: {' '.join(missing)}")
        return 1
    EXECUTED_DIR.mkdir(parents=True, exist_ok=True)
    width = {"maincpu": 5, "audiocpu": 4, "audio2": 4}
    for cpu in CPUS:
        out = EXECUTED_DIR / f"executed-{cpu}.txt"
        header = (
            f"# {cpu}: every instruction address executed by the {len(paths)} pinned scenarios in MAME 0.289,\n"
            f"# written by tools/reference/coverage.py executed. {len(union[cpu])} addresses.\n"
        )
        out.write_text(header + "".join(f"{pc:0{width[cpu]}x}\n" for pc in sorted(union[cpu])), encoding="utf-8", newline="\n")
        print(f"[executed] {cpu}: {len(union[cpu])} addresses -> {out.relative_to(REPO_ROOT)}")
    return 0


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=["probe", "executed"])
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--scenario", action="append", default=[])
    a = ap.parse_args(argv)
    if a.command == "probe":
        return probe(a.jobs, a.scenario)
    return executed()


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
