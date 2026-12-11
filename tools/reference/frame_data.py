"""Look up published frame data from FAT's open data files.

FAT (github.com/D4RKONION/FAT) publishes frame data for SF6, SFV, USF4,
3rd Strike, GGST and 2XKO as JSON, under GPL-3.0. The files are fetched into
tools/reference/local/frame-data/ (git-ignored) and never committed; cite a
number by the line `find` prints, which names the file and the commit.

See docs/research/frame-data-sources.md for the order sources are tried in.

Usage:
    python frame_data.py fetch
    python frame_data.py find GAME CHARACTER [QUERY]

GAME is a file stem without "FrameData" (SFV, USF4, SF6, 3S, GGST, 2XKO).
QUERY matches a move's name, input or common name, ignoring case; without
it every move is listed.
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

REPO = "D4RKONION/FAT"
DATA_DIR = "src/js/constants/framedata"
CACHE = Path(__file__).resolve().parent / "local" / "frame-data" / "fat"
FIELDS = ("plnCmd", "startup", "active", "recovery", "onHit", "onBlock", "dmg", "stun", "atkLvl")


def get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "sf1-port-frame-data"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def fetch() -> int:
    commit = json.loads(get(f"https://api.github.com/repos/{REPO}/commits/main"))
    sha, date = commit["sha"], commit["commit"]["committer"]["date"]
    listing = json.loads(get(f"https://api.github.com/repos/{REPO}/contents/{DATA_DIR}?ref={sha}"))
    CACHE.mkdir(parents=True, exist_ok=True)
    for entry in listing:
        if entry["name"].endswith("FrameData.json"):
            raw = f"https://raw.githubusercontent.com/{REPO}/{sha}/{DATA_DIR}/{entry['name']}"
            (CACHE / entry["name"]).write_bytes(get(raw))
            print(f"fetched {entry['name']}")
    source = {"repo": REPO, "commit": sha, "committed": date, "license": "GPL-3.0"}
    (CACHE / "source.json").write_text(json.dumps(source, indent=2) + "\n")
    print(f"FAT {sha[:10]} ({date})")
    return 0


def find(game: str, character: str, query: str | None) -> int:
    path = CACHE / f"{game}FrameData.json"
    if not path.exists():
        print(f"{path.name} is not fetched: run `python frame_data.py fetch`", file=sys.stderr)
        return 1
    source = json.loads((CACHE / "source.json").read_text())
    data = json.loads(path.read_text(encoding="utf-8"))
    name = next((c for c in data if c.lower() == character.lower()), None)
    if name is None:
        print(f"no {character} in {path.name}; characters: {', '.join(data)}", file=sys.stderr)
        return 1
    found = 0
    for group, moves in data[name]["moves"].items():
        for key, move in moves.items():
            text = " ".join(str(move.get(f, "")) for f in ("moveName", "plnCmd", "numCmd", "cmnName"))
            if query and query.lower() not in f"{key} {text}".lower():
                continue
            found += 1
            print(f"{key} [{group}]")
            print("  " + ", ".join(f"{f} {move[f]}" for f in FIELDS if f in move))
            for note in move.get("extraInfo", []):
                print(f"  - {note}")
            print(f"  source: FAT {path.name} @ {source['commit'][:10]}, {name} / {key}")
    if not found:
        print(f"no move matching {query!r} for {name}", file=sys.stderr)
        return 1
    return 0


def main(argv: list[str]) -> int:
    if argv[:1] == ["fetch"]:
        return fetch()
    if argv[:1] == ["find"] and len(argv) in (3, 4):
        return find(argv[1], argv[2], argv[3] if len(argv) == 4 else None)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
