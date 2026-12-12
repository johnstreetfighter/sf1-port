"""Look up published frame data in the local frame-data archive.

Three sources sit in tools/reference/local/frame-data/ (git-ignored, never
committed), in the main checkout so every worktree shares them:

- fat/        FAT's open JSON (github.com/D4RKONION/FAT, GPL-3.0), which
              `fetch` downloads: SF6, SFV, USF4, 3rd Strike, GGST, 2XKO.
- supercombo/ the owner's export of SuperCombo Wiki: 21 Street Fighter
              titles, from SF2 World Warrior to SF6.
- eventhubs/  the owner's export of EventHubs: SSF4 AE, 3rd Strike, SFxT.

Agents read these copies and never fetch SuperCombo or EventHubs themselves;
see docs/research/frame-data-sources.md. Cite a number by the `source:` line
`find` prints.

Usage:
    python frame_data.py fetch
    python frame_data.py find GAME CHARACTER [QUERY]
    python frame_data.py games

GAME is a short name such as SF6, SFV, USF4, SSF4AE, 3S, SFA3, SSF2T, or an
archive slug (`games` lists them). QUERY matches a move's name, input or
category, ignoring case; without it every move is listed.
"""

from __future__ import annotations

import json
import subprocess
import sys
import urllib.request
from pathlib import Path

REPO = "D4RKONION/FAT"
DATA_DIR = "src/js/constants/framedata"
FAT_FIELDS = ("plnCmd", "startup", "active", "recovery", "onHit", "onBlock", "dmg", "stun", "atkLvl")
ARCHIVE_FIELDS = ("input", "startup", "active", "recovery", "on_hit", "on_block", "damage", "stun", "guard", "cancel")

# Short names to each source's own key: FAT file stem, then archive slugs.
GAMES = {
    "sf6": ("SF6", ["sf6"]),
    "sfv": ("SFV", ["sfv"]),
    "usf4": ("USF4", ["usfiv"]),
    "usf4omega": (None, ["usfiv_omega"]),
    "ssf4ae": (None, ["ssfiv_ae"]),
    "ssf4": (None, ["ssfiv"]),
    "sf4": (None, ["sfiv"]),
    "3s": ("3S", ["sf3_3s"]),
    "sfa3": (None, ["sfa3"]),
    "sfa2": (None, ["sfa2"]),
    "sfa1": (None, ["sfa1"]),
    "ssf2t": (None, ["ssf2t"]),
    "sf2hf": (None, ["sf2_hf"]),
    "sf2ce": (None, ["sf2_ce"]),
    "sf2ww": (None, ["sf2_ww"]),
    "sfxt": (None, ["sfxt"]),
    "ggst": ("GGST", []),
    "2xko": ("2XKO", []),
}


def local_dir() -> Path:
    """The main checkout's frame-data folder, also from inside a worktree."""
    here = Path(__file__).resolve().parent
    try:
        common = subprocess.run(
            ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
            cwd=here, capture_output=True, text=True, check=True,
        ).stdout.strip()
        return Path(common).parent / "tools" / "reference" / "local" / "frame-data"
    except (OSError, subprocess.CalledProcessError):
        return here / "local" / "frame-data"


def get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "sf1-port-frame-data"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def fetch() -> int:
    cache = local_dir() / "fat"
    commit = json.loads(get(f"https://api.github.com/repos/{REPO}/commits/main"))
    sha, date = commit["sha"], commit["commit"]["committer"]["date"]
    listing = json.loads(get(f"https://api.github.com/repos/{REPO}/contents/{DATA_DIR}?ref={sha}"))
    cache.mkdir(parents=True, exist_ok=True)
    for entry in listing:
        if entry["name"].endswith("FrameData.json"):
            raw = f"https://raw.githubusercontent.com/{REPO}/{sha}/{DATA_DIR}/{entry['name']}"
            (cache / entry["name"]).write_bytes(get(raw))
            print(f"fetched {entry['name']}")
    source = {"repo": REPO, "commit": sha, "committed": date, "license": "GPL-3.0"}
    (cache / "source.json").write_text(json.dumps(source, indent=2) + "\n")
    print(f"FAT {sha[:10]} ({date})")
    return 0


def resolve(game: str) -> tuple[str | None, list[str]]:
    key = game.lower().replace("-", "").replace("_", "").replace(" ", "")
    if key in GAMES:
        return GAMES[key]
    for stem, slugs in GAMES.values():
        if game.lower() in slugs or (stem and game.lower() == stem.lower()):
            return stem if game.lower() == (stem or "").lower() else None, [game.lower()]
    return None, [game.lower()]


def matches(query: str | None, *texts: object) -> bool:
    return not query or query.lower() in " ".join(str(t) for t in texts).lower()


def find_fat(root: Path, stem: str, character: str, query: str | None) -> int:
    path = root / "fat" / f"{stem}FrameData.json"
    if not path.exists():
        print(f"(FAT {stem} is not fetched: run `python frame_data.py fetch`)")
        return 0
    commit = json.loads((root / "fat" / "source.json").read_text())["commit"][:10]
    data = json.loads(path.read_text(encoding="utf-8"))
    name = next((c for c in data if c.lower() == character.lower()), None)
    if name is None:
        return 0
    found = 0
    for group, moves in data[name]["moves"].items():
        for key, move in moves.items():
            if not matches(query, key, *(move.get(f, "") for f in ("moveName", "plnCmd", "numCmd", "cmnName"))):
                continue
            found += 1
            print(f"{key} [FAT {group}]")
            print("  " + ", ".join(f"{f} {move[f]}" for f in FAT_FIELDS if move.get(f) not in (None, "")))
            for note in move.get("extraInfo", []):
                print(f"  - {note}")
            print(f"  source: FAT {path.name} @ {commit}, {name} / {key}")
    return found


def find_archive(root: Path, source: str, slug: str, character: str, query: str | None) -> int:
    path = root / source / "data" / "all_street_fighter_moves.jsonl"
    if not path.exists():
        return 0
    stamp = ""
    manifest = root / source / "data" / "manifest.json"
    if manifest.exists():
        stamp = json.loads(manifest.read_text(encoding="utf-8")).get("exported_at", "")[:10]
    found = 0
    with path.open(encoding="utf-8") as lines:
        for line in lines:
            move = json.loads(line)
            if move["game_slug"] != slug or move["character"].lower() != character.lower():
                continue
            if not matches(query, move["move_name"], move["input"], move["category"]):
                continue
            found += 1
            print(f"{move['move_name']} [{source} {slug}: {move['category']}]")
            print("  " + ", ".join(f"{f} {move[f]}" for f in ARCHIVE_FIELDS if move.get(f) not in (None, "", "-")))
            extra = json.loads(move.get("extra_json") or "{}")
            stuns = {k: v for k, v in extra.items() if "stun" in k.lower() and v not in ("", "-")}
            if stuns:
                print("  " + ", ".join(f"{k} {v}" for k, v in stuns.items()))
            if move.get("notes"):
                print(f"  - {move['notes'][:400]}")
            print(f"  source: {source} export {stamp}, page \"{move['source_page']}\"")
    return found


def find(game: str, character: str, query: str | None) -> int:
    root = local_dir()
    stem, slugs = resolve(game)
    found = find_fat(root, stem, character, query) if stem else 0
    for source in ("supercombo", "eventhubs"):
        for slug in slugs:
            found += find_archive(root, source, slug, character, query)
    if not found:
        print(f"nothing for {character} {query or ''} in {game}", file=sys.stderr)
        return 1
    return 0


def games() -> int:
    root = local_dir()
    for short, (stem, slugs) in GAMES.items():
        print(f"{short:10} FAT {stem or '-':5} archive {', '.join(slugs) or '-'}")
    print(f"archive at {root}")
    return 0


def main(argv: list[str]) -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if argv[:1] == ["fetch"]:
        return fetch()
    if argv[:1] == ["games"]:
        return games()
    if argv[:1] == ["find"] and len(argv) in (3, 4):
        return find(argv[1], argv[2], argv[3] if len(argv) == 4 else None)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
