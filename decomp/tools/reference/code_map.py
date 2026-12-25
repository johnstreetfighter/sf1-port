#!/usr/bin/env python3
"""Split each original program into code bytes and data bytes (ticket #8).

    python tools/reference/code_map.py [--report PATH]

Needs the ROM set in `tools/reference/local/roms/sf/` and MAME's `unidasm`
beside `mame.exe` in `tools/reference/local/mame/`. Writes, all committed:

- `tools/reference/coverage/code-<cpu>.txt`: one line per instruction, its
  address and length in bytes. Every byte of a listed instruction is a code
  byte; every other byte of the program ROM is data.
- `tools/reference/coverage/regions-<cpu>.txt`: every gap between code
  bytes, from the first code byte to the last, with the rule that decided it.

How the split is made (docs/reference/code-data-split.md says why):

1. Seeds: the CPU's entry points (the 68000's reset, interrupt and trap
   vectors; a Z80's reset address and its interrupt entries), every executed
   address in `tools/reference/coverage/executed-<cpu>.txt`, and the entry
   points decided by hand in `tools/reference/coverage/decisions.toml`.
2. From each seed the walk decodes instruction after instruction and follows
   every branch, call and jump whose target is written in the instruction.
   It stops at a return, an unconditional jump or branch, an indirect jump,
   a 68000 `trap #3` (it ends the running task) and the music Z80's
   `rst $30` (an inline jump table follows it, whose entries are walked).
3. Jump tables: 68000 runs of addresses read by the code, and the `bra`
   slots after a `jmp (d,PC,Xn)`, are tried as seeds; a try that meets an
   instruction the CPU cannot execute, or lands inside known code, is
   rejected and the table stays data.
4. Each gap left inside the code is decided by the first rule that fits:
   a decision in decisions.toml; the inline table of an `rst $30`; one
   repeated byte (padding); something the code refers to (data); a run of
   ROM addresses (a table: data, its entries tried as seeds); on the 68000,
   bytes that decode whole as valid instructions (unrun code); otherwise
   data. A Z80 gap nothing refers to is left "undecided" until decided by
   hand, since nearly any Z80 bytes decode.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
LOCAL = REPO_ROOT / "tools" / "reference" / "local"
ROMS = LOCAL / "roms" / "sf"
UNIDASM = LOCAL / "mame" / "unidasm.exe"
OUT = REPO_ROOT / "tools" / "reference" / "coverage"
DECISIONS = OUT / "decisions.toml"
MANIFEST = REPO_ROOT / "tools" / "reference" / "rom-manifest.json"

CPUS = ("maincpu", "audiocpu", "audio2")
ARCH = {"maincpu": "m68000", "audiocpu": "z80", "audio2": "z80"}
# The part of each region the CPU sees as program ROM.
SPAN = {"maincpu": (0x00000, 0x60000), "audiocpu": (0x0000, 0x8000), "audio2": (0x0000, 0x8000)}
WIDTH = {"maincpu": 5, "audiocpu": 4, "audio2": 4}
# The music Z80's `rst $30` handler (0x0030: pop hl; rst $28; ex de,hl;
# jp (hl)) jumps through a table of little-endian addresses that follows the
# `rst` itself, indexed by A: the `rst` never returns. The table runs from the
# byte after the `rst` up to the lowest address an entry points to.
INLINE_TABLE_RST = {"audiocpu": "$30"}


def program_images() -> dict[str, bytes]:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    sizes = {"maincpu": 0x60000, "audiocpu": 0x8000, "audio2": 0x40000}
    images = {cpu: bytearray(size) for cpu, size in sizes.items()}
    for e in manifest["entries"]:
        cpu = e["region"]
        if cpu not in images:
            continue
        data = (ROMS / e["name"]).read_bytes()
        buf = images[cpu]
        if cpu == "maincpu":
            base, lane = e["offset"] & ~1, e["offset"] & 1
            buf[base + lane : base + lane + 2 * len(data) : 2] = data
        else:
            buf[e["offset"] : e["offset"] + len(data)] = data
    return {cpu: bytes(b) for cpu, b in images.items()}


@dataclass
class Insn:
    addr: int
    size: int
    mnemonic: str
    operands: str


LINE = re.compile(r"^\s*([0-9a-f]+): ((?:[0-9a-f]{2,4} )+)\s*(\S+)\s*(.*)$")


class Decoder:
    """unidasm, run from an address forward; every instruction it decodes is
    the true decode at its own address, so all are kept."""

    def __init__(self, cpu: str, image_path: pathlib.Path, limit: int) -> None:
        self.cpu, self.path, self.limit = cpu, image_path, limit
        self.cache: dict[int, Insn] = {}
        self.calls = 0

    def at(self, addr: int) -> Insn | None:
        if addr in self.cache:
            return self.cache[addr]
        if not 0 <= addr < self.limit:
            return None
        count = min(0x200, self.limit - addr)
        self.calls += 1
        out = subprocess.run(
            [str(UNIDASM), str(self.path), "-arch", ARCH[self.cpu], "-skip", str(addr),
             "-basepc", hex(addr), "-count", str(count)],
            capture_output=True, text=True, check=True,
        ).stdout
        for line in out.splitlines():
            m = LINE.match(line)
            if not m:
                continue
            a = int(m.group(1), 16)
            raw = m.group(2).split()
            size = sum(len(w) // 2 for w in raw)
            if a + size > self.limit:
                break
            self.cache.setdefault(a, Insn(a, size, m.group(3), m.group(4).strip()))
        return self.cache.get(addr)


HEX = r"\$([0-9a-fA-F]+)"


@dataclass
class Flow:
    targets: list[int]
    falls_through: bool
    indirect: bool = False
    invalid: bool = False
    data_refs: tuple[int, ...] = ()
    pointers: tuple[int, ...] = ()


BCC_68K = {"bhi", "bls", "bcc", "bcs", "bne", "beq", "bvc", "bvs", "bpl", "bmi", "bge", "blt", "bgt", "ble"}


def flow_68k(i: Insn) -> Flow:
    m, ops = i.mnemonic, i.operands
    if m in ("dc.w", "illegal") or "INVALID" in ops or m.startswith(("p", "f", "linea", "linef")) and m not in ("pea",):
        return Flow([], False, invalid=True)
    refs: list[int] = []
    for d in re.finditer(r"\(" + HEX + r",PC\)", ops):  # ($abs,PC)
        refs.append(int(d.group(1), 16))
    for d in re.finditer(r"\(" + HEX + r",PC,[DA]\d\.[wl]\)", ops):  # ($disp,PC,Xn): base is the extension word's address + disp
        disp = int(d.group(1), 16)
        disp = disp - 0x100 if disp >= 0x80 else disp
        refs.append(i.addr + 2 + disp)
    absolute = [int(x, 16) for x in re.findall(HEX + r"\.[lw]\b", ops)]
    pointers = tuple(int(x, 16) for x in re.findall(r"#" + HEX, ops) if m in ("move.l", "movea.l", "pea", "lea") and int(x, 16) < 0x60000)
    if m in ("rts", "rte", "rtr"):
        return Flow([], False)
    if m == "trap":
        return Flow([], ops != "#$3")
    if m in ("jmp", "jsr"):
        direct = absolute + [r for r in refs if "PC," not in ops]
        if direct:
            return Flow(direct, m == "jsr")
        return Flow([], m == "jsr", indirect=True, data_refs=tuple(refs))
    if m in ("bra", "bsr") or m in BCC_68K or (m.startswith("db") and m != "dbg"):
        t = [int(x, 16) for x in re.findall(HEX, ops)][-1:]
        return Flow(t, m != "bra")
    if m == "pea" and absolute:
        pointers = pointers + tuple(absolute)
    data = tuple(refs) + tuple(a for a in absolute if a < 0x60000)
    return Flow([], True, data_refs=data, pointers=pointers)


def flow_z80(i: Insn) -> Flow:
    m, ops = i.mnemonic, i.operands
    target = [int(x, 16) for x in re.findall(HEX, ops)]
    cond = "," in ops
    if m in ("reti", "retn"):
        return Flow([], False)
    if m == "ret":
        return Flow([], bool(ops))
    if m == "jp":
        if "(" in ops:
            return Flow([], False, indirect=True)
        return Flow(target[-1:], cond)
    if m == "jr":
        return Flow(target[-1:], cond)
    if m in ("djnz", "call", "rst"):
        return Flow(target[-1:], True)
    pointers: tuple[int, ...] = ()
    data: tuple[int, ...] = ()
    if m == "ld" and target:
        t = target[-1]
        if t < 0x8000:
            if re.search(r"\(" + HEX + r"\)", ops):
                data = (t,)
            elif re.match(r"(hl|de|bc|ix|iy|sp),", ops):
                pointers = (t,)
    return Flow([], True, data_refs=data, pointers=pointers)


FLOW = {"maincpu": flow_68k, "audiocpu": flow_z80, "audio2": flow_z80}


def vector_seeds(cpu: str, image: bytes) -> dict[int, str]:
    seeds: dict[int, str] = {}
    if cpu == "maincpu":
        names = {1: "reset", **{24 + n: f"autovector {n}" for n in range(1, 8)}, **{32 + n: f"trap #{n}" for n in range(16)}}
        for n in range(64):
            v = int.from_bytes(image[4 * n : 4 * n + 4], "big")
            if v < 0x60000 and v % 2 == 0 and n > 0:
                seeds[v] = names.get(n, f"vector {n}")
    else:
        seeds[0x0000] = "reset"
    return seeds


def read_executed(cpu: str) -> set[int]:
    p = OUT / f"executed-{cpu}.txt"
    if not p.exists():
        return set()
    return {int(l, 16) for l in p.read_text(encoding="utf-8").splitlines() if l and not l.startswith("#")}


def read_decisions() -> dict:
    if not DECISIONS.exists():
        return {}
    return tomllib.loads(DECISIONS.read_text(encoding="utf-8"))


@dataclass
class Map:
    insns: dict[int, Insn]
    owner: dict[int, int]  # byte -> instruction start
    invalid: list[tuple[int, int]]  # (address, seed)
    overlaps: list[tuple[int, int]]
    indirect: list[int]
    data_refs: set[int]
    pointers: dict[int, list[int]]  # pointer value -> instructions that load it
    seeds: dict[int, str]
    tables: list[tuple[int, int, list[int]]]  # (start, end, entries) of inline jump tables
    rejected: dict[int, str]  # table entries whose trial walk failed
    regions: dict[tuple[int, int], tuple[str, str]]  # the gaps inside the code: kind and the rule


def inline_table(image: bytes, at: int, limit: int) -> tuple[list[int], int]:
    """The entries of the table at `at` and the address after it."""
    entries: list[int] = []
    end = limit
    pos = at
    while pos + 2 <= end:
        t = image[pos] | image[pos + 1] << 8
        if not at < t < limit:
            break
        entries.append(t)
        end = min(end, t)
        pos += 2
    return entries, pos


class Walk:
    """The code found so far, and the walk that extends it."""

    def __init__(self, cpu: str, dec: Decoder, image: bytes) -> None:
        self.cpu, self.dec, self.image, self.flow = cpu, dec, image, FLOW[cpu]
        self.insns: dict[int, Insn] = {}
        self.owner: dict[int, int] = {}
        self.invalid: list[tuple[int, int]] = []
        self.overlaps: list[tuple[int, int]] = []
        self.indirect: list[int] = []
        self.tables: list[tuple[int, int, list[int]]] = []
        self.data_refs: set[int] = set()
        self.pointers: dict[int, list[int]] = {}
        # Words decided by hand to be code that traps on purpose (an F-line
        # opcode the program uses as a deliberate crash): kept as code bytes,
        # and the walk does not go past them.
        self.traps: set[int] = set()
        # Ranges decided by hand to be data: the walk does not go into them.
        self.data: list[tuple[int, int, str]] = []

    def run(self, seed: int, trial: bool = False) -> bool:
        """Walk from `seed`. A trial keeps what it finds only if it meets no
        invalid instruction and decodes nothing across a known instruction."""
        insns: dict[int, Insn] = {}
        owner: dict[int, int] = {}
        found: list[tuple[Insn, Flow]] = []
        tables: list[tuple[int, int, list[int]]] = []
        stack = [seed]
        while stack:
            a = stack.pop()
            if a in self.insns or a in insns or any(s <= a < e for s, e, _ in self.data):
                continue
            i = self.dec.at(a)
            f = self.flow(i) if i else Flow([], False, invalid=True)
            table: list[int] = []
            if i and i.mnemonic == "rst" and INLINE_TABLE_RST.get(self.cpu) == i.operands:
                table, after = inline_table(self.image, a + i.size, self.dec.limit)
                f = Flow([], False, indirect=True)
                tables.append((a + i.size, after, table))
            if f.invalid and a in self.traps:
                f = Flow([], False)
            if f.invalid:
                if trial:
                    return False
                self.invalid.append((a, seed))
                continue
            clash = [b for b in range(a, a + i.size) if b in self.owner or b in owner]
            if clash:
                if trial:
                    return False
                self.overlaps.append((a, self.owner.get(clash[0], owner.get(clash[0], -1))))
                continue
            insns[a] = i
            for b in range(a, a + i.size):
                owner[b] = a
            found.append((i, f))
            if f.falls_through:
                stack.append(a + i.size)
            stack.extend(t for t in f.targets + table if t < self.dec.limit)
        self.insns.update(insns)
        self.owner.update(owner)
        self.tables += tables
        for i, f in found:
            if f.indirect:
                self.indirect.append(i.addr)
            self.data_refs.update(f.data_refs)
            for p in f.pointers:
                self.pointers.setdefault(p, []).append(i.addr)
        return True

    def table_seeds(self, executed: set[int]) -> dict[int, str]:
        """Entry points read from the 68000's jump tables: a run of longwords
        at an address the code reads, every one an even address in the code's
        span, at least one of them an executed instruction; and the `bra`
        slots a `jmp ($d,PC,Xn)` indexes."""
        if self.cpu != "maincpu":
            return {}
        lo, hi = min(executed), max(executed)
        out: dict[int, str] = {}
        for r in sorted(self.data_refs):
            entries = []
            pos = r
            while pos + 4 <= len(self.image) and pos not in self.owner and len(entries) < 256:
                v = int.from_bytes(self.image[pos : pos + 4], "big")
                if v and (v % 2 or not lo <= v <= hi):
                    break
                if v:  # a null entry is a slot the code never jumps through
                    entries.append(v)
                pos += 4
            if any(v in executed for v in entries):
                for v in entries:
                    out.setdefault(v, f"entry of the address table at {r:05x}")
        for a in self.indirect:
            i = self.insns[a]
            m = re.search(r"\(" + HEX + r",PC,[DA]\d\.[wl]\)", i.operands)
            if i.mnemonic != "jmp" or not m:
                continue
            disp = int(m.group(1), 16)
            pos = a + 2 + (disp - 0x100 if disp >= 0x80 else disp)
            while (slot := self.dec.at(pos)) is not None and slot.mnemonic == "bra":
                out.setdefault(pos, f"bra slot of the jump at {a:05x}")
                pos += slot.size
        return out


def linear(dec: Decoder, flow, s: int, e: int, traps: set[int] = frozenset()) -> list[Insn] | None:
    """The instructions filling s..e back to back, or None if one is invalid
    (other than a decided trap) or the last runs past e."""
    out, a = [], s
    while a < e:
        i = dec.at(a)
        if i is None or flow(i).invalid and a not in traps:
            return None
        out.append(i)
        a += i.size
    return out if a == e else None


def address_table(image: bytes, s: int, e: int) -> list[int] | None:
    """The entries if s..e is wholly 32-bit addresses in the program ROM
    (or null), else None."""
    if (e - s) % 4 or e - s < 8:
        return None
    vals = [int.from_bytes(image[p : p + 4], "big") for p in range(s, e, 4)]
    if all(v == 0 or (v % 2 == 0 and v < 0x60000) for v in vals) and any(vals):
        return [v for v in vals if v]
    return None


def ranges(entries: list[dict], key: str = "start") -> list[tuple[int, int, str]]:
    return [(int(d["start"], 16), int(d["end"], 16), d["why"]) for d in entries]


def walk(cpu: str, dec: Decoder, seeds: dict[int, str], image: bytes = b"", decisions: dict | None = None) -> Map:
    decided = (decisions or {}).get(cpu, {})
    forced_data = ranges(decided.get("data", []))
    forced_code = ranges(decided.get("code_region", []))
    w = Walk(cpu, dec, image)
    w.data = forced_data
    w.traps = {int(a, 16) for d in decided.get("code_region", []) for a in d.get("traps", [])}
    for seed in sorted(seeds):
        w.run(seed)
    executed = {a for a, why in seeds.items() if why == "executed"}
    accepted: dict[int, str] = {}
    rejected: dict[int, str] = {}
    regions: dict[tuple[int, int], tuple[str, str]] = {}
    lo, hi = SPAN[cpu]

    def tables() -> None:
        while True:
            new = {a: why for a, why in w.table_seeds(executed).items() if a not in w.insns and a not in accepted and a not in rejected}
            if not new:
                return
            for a, why in sorted(new.items()):
                (accepted if w.run(a, trial=True) else rejected)[a] = why

    tables()
    for s, e, why in forced_code:
        insns = linear(dec, w.flow, s, e, w.traps)
        if insns is None:
            raise SystemExit(f"{cpu} {s:x}..{e:x}: decided as code but does not decode whole")
        for i in insns:
            w.run(i.addr)
        regions[(s, e)] = ("code", "decision: " + why)
    tables()
    # The gaps inside the code, one by one, until no rule finds more code.
    changed = True
    while changed:
        changed = False
        code = sorted(w.insns)
        first, last = code[0], code[-1] + w.insns[code[-1]].size
        tabled = {(s, e) for s, e, _ in w.tables}
        for s, e in gaps_of(w.owner, first, last):
            if (s, e) in regions:
                continue
            body = image[s:e]
            forced = next((why for a, b, why in forced_data if a <= s and e <= b), None)
            refs = sorted(r for r in w.data_refs | set(w.pointers) if s <= r < e)
            if forced:
                regions[(s, e)] = ("data", "decision: " + forced)
            elif any(a <= s < b for a, b, _ in w.tables) or (s, e) in tabled:
                regions[(s, e)] = ("data", "jump table after an rst $30")
            elif len(set(body)) == 1:
                regions[(s, e)] = ("data", f"padding ({body[0]:02x})")
            elif refs:
                regions[(s, e)] = ("data", "the code refers to it at " + ", ".join(f"{r:0{WIDTH[cpu]}x}" for r in refs[:4]))
            elif (entries := address_table(image, s, e)) is not None:
                regions[(s, e)] = ("data", "a table of addresses nothing references directly")
                for v in entries:
                    if min(executed) <= v <= max(executed) and v not in w.insns and v not in rejected:
                        (accepted if w.run(v, trial=True) else rejected)[v] = f"entry of the address table at {s:0{WIDTH[cpu]}x}"
                        changed = True
            elif cpu == "maincpu" and (insns := linear(dec, w.flow, s, e)) is not None:
                for i in insns:
                    w.run(i.addr)
                regions[(s, e)] = ("code", "nothing references it, and it decodes whole as instructions")
                changed = True
            else:
                regions[(s, e)] = ("data", "nothing references it, and it does not decode whole" if cpu == "maincpu" else "undecided: nothing references it")
            if changed:
                break
        tables()
    for (s, e), (kind, why) in list(regions.items()):
        if kind == "data" and any(b in w.owner for b in range(s, e)):
            del regions[(s, e)]  # later found to be code
    all_seeds = dict(seeds)
    for a, why in accepted.items():
        all_seeds.setdefault(a, why)
    for a, b, why in forced_data:
        hit = [x for x in w.insns if a <= x < b]
        if hit:
            raise SystemExit(f"{cpu} {a:x}..{b:x} decided as data, but the walk reached {hit[0]:x}")
    return Map(w.insns, w.owner, w.invalid, w.overlaps, w.indirect, w.data_refs, w.pointers, all_seeds, w.tables, rejected, regions)


def gaps_of(owner: dict[int, int], lo: int, hi: int) -> list[tuple[int, int]]:
    out, start = [], None
    for b in range(lo, hi):
        if b not in owner:
            if start is None:
                start = b
        elif start is not None:
            out.append((start, b))
            start = None
    if start is not None:
        out.append((start, hi))
    return out


def gaps(cpu: str, mp: Map, lo: int, hi: int) -> list[tuple[int, int]]:
    out, start = [], None
    for b in range(lo, hi):
        if b not in mp.owner:
            if start is None:
                start = b
        elif start is not None:
            out.append((start, b))
            start = None
    if start is not None:
        out.append((start, hi))
    return out


def build(cpu: str, image: bytes, image_path: pathlib.Path, decisions: dict) -> tuple[Map, Decoder]:
    lo, hi = SPAN[cpu]
    dec = Decoder(cpu, image_path, hi)
    seeds = vector_seeds(cpu, image)
    for a in read_executed(cpu):
        seeds.setdefault(a, "executed")
    for entry in decisions.get(cpu, {}).get("code", []):
        at = entry["at"] if isinstance(entry["at"], list) else [entry["at"]]
        for a in at:
            seeds.setdefault(int(a, 16), "decision: " + entry["why"])
    return walk(cpu, dec, seeds, image, decisions), dec


def write(cpu: str, mp: Map) -> pathlib.Path:
    OUT.mkdir(parents=True, exist_ok=True)
    w = WIDTH[cpu]
    path = OUT / f"code-{cpu}.txt"
    total = sum(i.size for i in mp.insns.values())
    header = (
        f"# {cpu}: the code bytes of the program, one instruction a line (address, length in bytes),\n"
        f"# written by tools/reference/code_map.py. {len(mp.insns)} instructions, {total} bytes.\n"
    )
    path.write_text(header + "".join(f"{a:0{w}x} {mp.insns[a].size}\n" for a in sorted(mp.insns)), encoding="utf-8", newline="\n")
    return path


def write_regions(cpu: str, mp: Map) -> pathlib.Path:
    """The gaps inside the code, each with what it was decided to be and the
    rule that decided it."""
    w = WIDTH[cpu]
    path = OUT / f"regions-{cpu}.txt"
    lines = [
        f"# {cpu}: the gaps between the code bytes, from the first to the last, and how each was decided.\n",
        "# Written by tools/reference/code_map.py; docs/reference/code-data-split.md explains the rules.\n",
        "# start end kind rule\n",
    ]
    for (s, e), (kind, why) in sorted(mp.regions.items()):
        lines.append(f"{s:0{w}x} {e:0{w}x} {kind} {why}\n")
    path.write_text("".join(lines), encoding="utf-8", newline="\n")
    return path


def report(cpu: str, mp: Map, image: bytes) -> list[str]:
    w = WIDTH[cpu]
    lo, hi = SPAN[cpu]
    code = sorted(mp.insns)
    first, last = code[0], code[-1] + mp.insns[code[-1]].size
    lines = [f"## {cpu}", "",
             f"{len(mp.insns)} instructions, {len(mp.owner)} code bytes, between {first:0{w}x} and {last:0{w}x}; "
             f"{dec_calls(mp)} seeds. Invalid: {len(mp.invalid)}. Overlaps: {len(mp.overlaps)}. Indirect jumps: {len(mp.indirect)}.", ""]
    for a, s in mp.invalid[:40]:
        lines.append(f"- invalid at {a:0{w}x} (from seed {s:0{w}x}, {mp.seeds.get(s)})")
    for a, b in mp.overlaps[:40]:
        lines.append(f"- overlap: {a:0{w}x} inside the instruction at {b:0{w}x}")
    lines.append("")
    lines.append("Gaps between the first and last code byte (start, end, bytes, what fills them, references):")
    lines.append("")
    for s, e in gaps(cpu, mp, first, last):
        body = image[s:e]
        fill = "padding" if len(set(body)) == 1 else "mixed"
        refs = sorted(r for r in mp.data_refs if s <= r < e)
        ptrs = sorted(p for p in mp.pointers if s <= p < e)
        lines.append(f"- {s:0{w}x}..{e:0{w}x} ({e - s}) {fill}; data refs {[f'{r:0{w}x}' for r in refs][:6]}; pointers {[f'{p:0{w}x}' for p in ptrs][:6]}")
    after = [(s, e) for s, e in gaps(cpu, mp, lo, hi) if s >= last or e <= first]
    lines.append("")
    lines.append(f"Outside the code: {', '.join(f'{s:0{w}x}..{e:0{w}x}' for s, e in after)}")
    lines.append("")
    return lines


def dec_calls(mp: Map) -> int:
    return len(mp.seeds)


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--report", type=pathlib.Path, help="write the gap report here")
    ap.add_argument("--images", type=pathlib.Path, default=LOCAL / "coverage" / "images")
    a = ap.parse_args(argv)
    images = program_images()
    a.images.mkdir(parents=True, exist_ok=True)
    decisions = read_decisions()
    lines: list[str] = []
    for cpu in CPUS:
        path = a.images / f"{cpu}.bin"
        path.write_bytes(images[cpu])
        mp, dec = build(cpu, images[cpu], path, decisions)
        out = write(cpu, mp)
        write_regions(cpu, mp)
        print(f"[code-map] {cpu}: {len(mp.insns)} instructions, {len(mp.owner)} code bytes, "
              f"{len(mp.invalid)} invalid, {len(mp.overlaps)} overlaps, {dec.calls} unidasm runs -> {out.relative_to(REPO_ROOT)}")
        lines += report(cpu, mp, images[cpu])
    if a.report:
        a.report.write_text("\n".join(lines), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
