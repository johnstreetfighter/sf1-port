"""SC21 SF1/SF1+ grid, exact raw accounting and descriptive metrics; independent of preserved SC20 artifacts."""
from __future__ import annotations

from collections import Counter
import csv
from decimal import Decimal
import hashlib
import io
import json
from pathlib import Path
import re

REPO = Path(__file__).resolve().parents[2]
FIGHTERS = ("ryu", "ken", "retsu", "geki", "joe", "mike", "lee", "gen", "birdie", "eagle", "adon", "sagat")
FAILED_SEED = re.compile(r"# seed (\d+) failed:.*")
BRANCH_STOP = re.compile(r"# seed (\d+) failed: untranslated branches at frame (\d+): \[([0-9a-f]{1,8}(?:, [0-9a-f]{1,8})*)\]")
HEX_SHA = re.compile(r"[0-9a-f]{40}")
HEX_DIGEST = re.compile(r"[0-9a-f]{64}")
SCHEMA = "sc21-measurement-v1"
BASELINE_VERSION = "1.5.32"
BASELINE_SOURCE = "ea4da73cb5db6d2c351d0bf8c05846ec5ba58441"
# The CLI resolves an omitted loadout to era::loadouts(revision)[0].  Bind
# every revision explicitly so a changed/unknown default fails closed.
DEFAULT_LOADOUTS = dict.fromkeys(("arcade1987", "sf1plus", "ww", "ce", "hf", "super", "st", "sfz1", "sfz2", "sfz2a", "sf6"), "standard")
DEFAULT_LOADOUTS |= {"sfz3": "aism", "sf3ng": "art1", "sf3twoi": "art1", "sf3threes": "art1",
                     "sf4": "ultra1", "ssf4": "ultra1", "ae2012": "ultra1", "usf4": "ultra1",
                     "sf5": "skill1trigger1", "sf5ae": "skill1trigger1", "sf5ce": "skill1trigger1", "kessen": "balanced"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def expected_style_identity(style):
    """The complete native Revision/Loadout identity requested by a grid cell."""
    require(isinstance(style, str) and style and style == style.lower(), "Grid style must be lowercase text")
    revision, separator, loadout = style.partition("/")
    require(revision in DEFAULT_LOADOUTS, f"Unknown style revision requires an explicit audited default: {style}")
    if not separator:
        loadout = DEFAULT_LOADOUTS[revision]
    require(loadout and "/" not in loadout, f"Malformed grid style/loadout: {style}")
    return f"{revision}/{loadout}"


def read_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8-sig"))


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def sha256(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def pairs():
    for fighter in FIGHTERS:
        for style in ("arcade1987", "sf1plus"):
            yield fighter, style


def sf5_pairs():
    for fighter in FIGHTERS:
        revisions = ("sf5", "sf5ae", "sf5ce") if fighter in {"ryu", "ken", "birdie"} else ("sf5ae", "sf5ce") if fighter == "sagat" else ("sf5ce",)
        for revision in revisions:
            loadouts = ("skill1trigger1",) if revision == "sf5" else ("skill1trigger1", "skill1trigger2") if revision == "sf5ae" else ("skill1trigger1", "skill1trigger2", "skill2trigger1", "skill2trigger2")
            for loadout in loadouts:
                yield fighter, f"{revision}/{loadout}"


def sf4_pairs():
    for fighter in FIGHTERS:
        revisions = ("sf4", "ssf4", "ae2012", "usf4") if fighter in {"ryu", "ken", "gen", "sagat"} else ("ssf4", "ae2012", "usf4") if fighter == "adon" else ("usf4",)
        for revision in revisions:
            loadouts = ("ultra1",) if revision == "sf4" else ("ultra1", "ultra2", "ultradouble") if revision == "usf4" else ("ultra1", "ultra2")
            for loadout in loadouts:
                yield fighter, f"{revision}/{loadout}"


def cells(kind):
    if kind == "controls":
        # All newly covered SF6 switch-off pairs.
        for fighter in FIGHTERS:
            yield fighter, "sf6", "old", "old", "4"
        # Ryu is established: preserve all levels, sides and adjacent comparisons.
        for level in range(1, 5):
            for p1, p2 in (("new", "old"), ("old", "new")):
                yield "ryu", "sf6", p1, p2, str(level)
        for low in range(1, 4):
            for levels in (f"{low+1}/{low}", f"{low}/{low+1}"):
                yield "ryu", "sf6", "new", "new", levels
        # Established SC19 SF5 behavior, both stronger sides in every pair.
        for fighter, style in sf5_pairs():
            for p1, p2 in (("new", "old"), ("old", "new")):
                yield fighter, style, p1, p2, "4"
        for fighter, style in sf4_pairs():
            for p1, p2 in (("new", "old"), ("old", "new")):
                yield fighter, style, p1, p2, "4"
        for fighter in FIGHTERS:
            revisions = ("sf3ng", "sf3twoi", "sf3threes") if fighter in {"ryu", "ken"} else ("sf3threes",)
            for revision in revisions:
                for art in (1, 2, 3):
                    for p1, p2 in (("new", "old"), ("old", "new")):
                        yield fighter, f"{revision}/art{art}", p1, p2, "4"
        for fighter in ("ryu", "retsu", "geki", "lee", "gen", "birdie", "eagle"):
            for style in ("st", "sfz3"):
                for p1, p2 in (("new", "old"), ("old", "old")):
                    yield fighter, style, p1, p2, "4"
        # All eleven SC20 newcomers, with each stronger side represented.
        for fighter in FIGHTERS:
            if fighter != "ryu":
                for p1, p2 in (("new", "old"), ("old", "new")):
                    yield fighter, "sf6", p1, p2, "4"
        # All twenty-four SC21 pairs with the developer switch off.
        for fighter, style in pairs():
            yield fighter, style, "old", "old", "4"
        return
    require(kind in {"pilot", "final"}, f"Unknown grid {kind}")
    for fighter, style in pairs():
        if kind == "final":
            yield fighter, style, "old", "old", "4"
        for level in range(1, 5):
            yield fighter, style, "new", "old", str(level)
            yield fighter, style, "old", "new", str(level)
        for low in range(1, 4):
            yield fighter, style, "new", "new", f"{low + 1}/{low}"
            yield fighter, style, "new", "new", f"{low}/{low + 1}"


def filename(cell):
    return "__".join(cell).replace("/", "-") + ".tsv"


def group(cell):
    return "old-old" if cell[2:4] == ("old", "old") else "adjacent" if cell[2:4] == ("new", "new") else "primary"


OPENING_RATIOS = ('hits_per_opening', 'damage_per_opening', 'follow_rate')


def recorded_count(value, label):
    require(isinstance(value, str) and re.fullmatch(r'[0-9]+', value), f'{label}: expected a nonnegative integer count')
    return int(value)


def recorded_ratio_hundredths(value, label, follow=False):
    require(isinstance(value, str) and value.strip(), f'{label}: missing reported ratio')
    ratio = Decimal(value)
    require(ratio.is_finite() and ratio >= 0, f'{label}: nonfinite or negative reported ratio')
    scaled = ratio * 100
    require(scaled == scaled.to_integral_value(), f'{label}: precision beyond reported hundredths')
    require(not follow or ratio <= 1, f'{label}: follow_rate is a fraction from0 to1, not a percentage')
    return int(scaled)


def opening_metric_mean(weighted_hundredths, openings):
    require(type(weighted_hundredths) is int and weighted_hundredths >= 0 and type(openings) is int and openings >= 0,
            'Opening means require nonnegative integer weights and opening counts')
    require(openings != 0 or weighted_hundredths == 0, 'Zero openings cannot carry nonzero ratio weights')
    mean = Decimal(weighted_hundredths) / (Decimal(100) * openings) if openings else Decimal(0)
    return format(mean, '.4f')


def opening_metrics_for_cell(path, cell):
    """Descriptive opening-weighted means of the native TSV's rounded ratios."""
    path = Path(path)
    required = {f'{side}_{key}' for side in ('p1', 'p2') for key in ('rounds', 'openings', *OPENING_RATIOS)}
    sides = {side: {'rounds': 0, 'openings': 0, 'weighted_hundredths': {key: 0 for key in OPENING_RATIOS}} for side in ('p1', 'p2')}
    recorded = 0
    with path.open(encoding='utf-8-sig', newline='') as stream:
        reader = csv.DictReader((line for line in stream if not line.startswith('#')), delimiter='\t')
        require(required <= set(reader.fieldnames or ()) and len(reader.fieldnames) == len(set(reader.fieldnames)), f'{path}: required descriptive columns missing or duplicated')
        for row in reader:
            recorded += 1
            for side, sums in sides.items():
                rounds = recorded_count(row.get(f'{side}_rounds'), f'{path} {side} rounds')
                openings = recorded_count(row.get(f'{side}_openings'), f'{path} {side} openings')
                sums['rounds'] += rounds
                sums['openings'] += openings
                for key in OPENING_RATIOS:
                    ratio = recorded_ratio_hundredths(row.get(f'{side}_{key}'), f'{path} {side} {key}', key == 'follow_rate')
                    require(openings != 0 or ratio == 0, f'{path}: zero-opening ratios must be native0.00')
                    sums['weighted_hundredths'][key] += ratio * openings
    category = group(cell)
    levels = list(map(int, cell[4].split('/')))
    if category == 'old-old':
        side, compared = 0, 'old vs old'
    elif category == 'adjacent':
        require(len(levels) == 2 and levels[0] != levels[1], 'Adjacent descriptive metrics require two distinct levels')
        side = 0 if levels[0] > levels[1] else 1
        compared = f'higher P{side+1}'
    else:
        side = 0 if cell[2] == 'new' else 1
        compared = f'new P{side+1}'
    first, second = f'p{side+1}', f'p{2-side}'
    for values in sides.values():
        values['reported_opening_weighted_means'] = {key: opening_metric_mean(value, values['openings']) for key, value in values['weighted_hundredths'].items()}
    return {'fighter': cell[0], 'style': cell[1], 'level': cell[4], 'run': compared, 'file': path.name,
            'recorded_rows': recorded, 'first_side': first, 'second_side': second, 'first': sides[first], 'second': sides[second]}




def checked_execution_exit(exit_code, stopped, record_path):
    expected = 1 if stopped else 0
    require(type(exit_code) is int and exit_code == expected, f"Unexpected cell exit {exit_code}; native CLI expects {expected} for {stopped} stopped attempts: {record_path}")


def summarize(cell, path, count):
    """Every attempted seed occurs once; unfinished matches are never draws."""
    path = Path(path)
    lines = path.read_text(encoding="utf-8-sig").splitlines()
    stops = [line for line in lines if line.startswith("#")]
    reader = csv.DictReader(io.StringIO("\n".join(line for line in lines if not line.startswith("#"))), delimiter="\t")
    columns = {"p1", "p1_style", "p1_cpu", "p2", "p2_style", "p2_cpu", "level", "seed", "winner", "ended", "frames", "live_frames"}
    columns |= {f"{side}_{metric}" for side in ("p1", "p2") for metric in ("rounds", "openings", "idle_pct", "attacks_per_min", *OPENING_RATIOS)}
    require(columns == set(reader.fieldnames or ()) and len(reader.fieldnames) == len(columns), f"{path}: required TSV columns missing, extra or duplicated")
    raw = list(reader)
    require(len(raw) + len(stops) == count, f"{path}: attempts do not total {count}")
    require(all(None not in row and all(value is not None for value in row.values()) for row in raw), f"{path}: malformed TSV row")
    seeds = [recorded_count(row["seed"], f"{path} seed") for row in raw]
    for line in stops:
        parsed = FAILED_SEED.fullmatch(line)
        require(parsed is not None, f"{path}: unclassified comment is not a seed: {line}")
        require(BRANCH_STOP.fullmatch(line) is not None, f"{path}: non-branch measurement failure requires investigation: {line}")
        seeds.append(int(parsed.group(1)))
    require(sorted(seeds) == list(range(1, count + 1)), f"{path}: missing, duplicated, or unexpected seeds")
    require(all(row["ended"] in {"yes", "no"} for row in raw), f"{path}: unknown ended value")
    require(all(row["winner"] in {"p1", "p2", "-"} for row in raw), f"{path}: unknown winner")
    for row in raw:
        frames = recorded_count(row["frames"], f"{path} frames")
        live_frames = recorded_count(row["live_frames"], f"{path} live_frames")
        require(live_frames <= frames, f"{path}: live frames exceed total frames")
        for side in ("p1", "p2"):
            idle = recorded_ratio_hundredths(row[f"{side}_idle_pct"], f"{path} {side} idle_pct")
            attacks = recorded_ratio_hundredths(row[f"{side}_attacks_per_min"], f"{path} {side} attacks_per_min")
            require(idle <= 10000, f"{path}: idle percentage exceeds100")
            require(live_frames != 0 or idle == attacks == 0, f"{path}: zero live frames have nonzero activity")
    descriptive = opening_metrics_for_cell(path, cell)
    fighter, style, p1, p2, levels = cell
    expected_style = expected_style_identity(style)
    for row in raw:
        require(row["p1"].lower() == fighter and row["p2"].lower() == fighter, f"{path}: fighter differs from cell")
        require(row["p1_cpu"] == p1 and row["p2_cpu"] == p2 and row["level"] == levels, f"{path}: CPU or level differs from cell")
        for key in ("p1_style", "p2_style"):
            actual = row[key].lower()
            require(actual == expected_style, f"{path}: style/loadout differs from cell (expected {expected_style})")
    category = group(cell)
    level_numbers = list(map(int, levels.split("/")))
    side = 0 if category == "old-old" else (0 if level_numbers[0] > level_numbers[1] else 1) if category == "adjacent" else (0 if p1 == "new" else 1)
    first, second = f"p{side + 1}", f"p{2 - side}"
    finished = [row for row in raw if row["ended"] == "yes"]
    wins = sum(row["winner"] == first for row in finished)
    losses = sum(row["winner"] == second for row in finished)
    draws = sum(row["winner"] == "-" for row in finished)
    unfinished = len(raw) - len(finished)
    live = sum(int(row["live_frames"]) for row in raw)

    def weighted_hundredths(who, column):
        # The engine records two decimal places. Parse those exact values,
        # then keep integer frame-weighted sums for every readiness decision.
        # Binary floats can make mathematically equal idle sums compare less.
        total = 0
        for row in raw:
            value = Decimal(row[f"{who}_{column}"])
            require(value.is_finite(), f"{path}: non-finite {column}")
            hundredths = value * 100
            require(hundredths == hundredths.to_integral_value(), f"{path}: {column} has precision beyond recorded hundredths")
            total += int(hundredths) * int(row["live_frames"])
        return total

    idle_weighted = weighted_hundredths(first, "idle_pct")
    foe_idle_weighted = weighted_hundredths(second, "idle_pct")
    display_metric = lambda weighted: weighted / (100 * max(1, live))
    idle, foe_idle = display_metric(idle_weighted), display_metric(foe_idle_weighted)
    win_pass = wins * 2 > len(raw) if category == "adjacent" else wins * 2 >= len(raw)
    worst_pass = wins * 2 > count if category == "adjacent" else wins * 2 >= count
    idle_pass = idle_weighted < foe_idle_weighted
    reasons = []
    if not win_pass: reasons.append("wins")
    if category != "adjacent" and not idle_pass: reasons.append("idle")
    if unfinished: reasons.append("unfinished")
    passed = bool(raw) and not unfinished and win_pass and (category == "adjacent" or idle_pass)
    return {
        "fighter": fighter, "style": style, "level": levels,
        "run": "old vs old" if category == "old-old" else f"higher P{side + 1}" if category == "adjacent" else f"new P{side + 1}",
        "group": category, "wins": wins, "losses": losses, "draws": draws,
        "played": len(raw), "completed": len(finished), "attempted": count, "live_frames": live,
        "stopped": len(stops), "unfinished": unfinished,
        "new_idle": idle, "old_idle": foe_idle,
        "new_idle_weighted_hundredths": idle_weighted, "old_idle_weighted_hundredths": foe_idle_weighted,
        "idle_pass": idle_pass,
        "new_attacks": display_metric(weighted_hundredths(first, "attacks_per_min")),
        "old_attacks": display_metric(weighted_hundredths(second, "attacks_per_min")),
        "bar": "-" if category == "old-old" else "pass" if passed else "MISS (" + ", ".join(reasons) + ")",
        "worst_win_bar": "-" if category == "old-old" else "pass" if worst_pass else "miss",
        "descriptive": descriptive, "stops": stops, "file": path.name,
    }


def totals(rows):
    return {key: sum(row[key] for row in rows) for key in ("attempted", "completed", "stopped", "unfinished", "wins", "losses", "draws")}


def load_run(folder, kind, complete=True):
    """Recompute from raw evidence; cached summaries never establish a result."""
    folder = Path(folder)
    manifest = read_json(folder / "manifest.json")
    require(manifest["schema"] == SCHEMA and manifest["kind"] == kind, f"{folder}: wrong run schema/kind")
    require(type(manifest['count']) is int and manifest['count'] > 0, f"{folder}: invalid positive seed count")
    require(HEX_SHA.fullmatch(manifest["source"]) and HEX_DIGEST.fullmatch(manifest["binary_sha256"]), f"{folder}: invalid provenance")
    expected = list(cells(kind))
    actual = [tuple(cell) for cell in manifest["cells"]]
    if kind != "pilot":
        require(actual == expected, f"{folder}: incomplete or unexpected task manifest")
        require(manifest["count"] == (240 if kind == "final" else 40), f"{folder}: wrong seed count")
    else:
        require(actual and len(actual) == len(set(actual)) and set(actual) <= set(expected), f"{folder}: invalid pilot tasks")
    wanted = {filename(cell) for cell in actual}
    present = {path.name for path in folder.glob("*.tsv") if not path.name.endswith(".partial.tsv")}
    require(present <= wanted, f"{folder}: unexpected TSV files")
    if complete:
        require(present == wanted and not list(folder.glob("*.partial.tsv")), f"{folder}: incomplete outputs")
    rows = [summarize(cell, folder / filename(cell), manifest["count"]) for cell in actual if (folder / filename(cell)).is_file()]
    binary = Path(manifest["binary"])
    if binary.is_file():
        require(sha256(binary) == manifest["binary_sha256"], f"{folder}: frozen executable changed")
    return {"folder": folder, "manifest": manifest, "rows": rows}


def fingerprint(run):
    digest = hashlib.sha256()
    for row in sorted(run["rows"], key=lambda r: r["file"]):
        digest.update(row["file"].encode() + b"\0")
        digest.update((run["folder"] / row["file"]).read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def render_report(out, manifest, rows):
    counts = totals(rows)
    escape = lambda value: str(value).replace("|", "\\|").replace("\n", " ")
    lines = ["# SC21 SF1 and SF1+ measuring evidence", "", f"Source `{manifest['source']}`, executable SHA-256 `{manifest['binary_sha256']}`.", "",
             f"{len(rows)} of {len(manifest['cells'])} cells complete; {manifest['count']} attempted seeds per completed cell.", "",
             "; ".join(f"{key}: {value}" for key, value in counts.items()) + ".", "",
             "Wins/losses/draws count only ended=yes. Unfinished rows remain separate and prevent a nominal pass. Nominal primary bars require at least half of recorded rows won and strictly less idle; adjacent levels require more than half won. Pessimistic wins use all attempted seeds, including stops and unfinished rows. Idle/attack rates use all recorded live frames; stopped matches have no rates. A pessimistic win pass does not waive unfinished or idle failures.", "",
             "Full suites are permitted at the maintainer's discretion; their actual status is recorded separately, never inferred from permission. The stronger CPU stays off by default pending SC24 and the maintainer's playtest.", "",
             "| Fighter | Style | Levels | Compared side | Finished W-L-D | Attempted / completed / stopped / unfinished | Idle % | Attacks/min | Nominal bar | Pessimistic wins |",
             "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for row in rows:
        values = [row['fighter'], row['style'], row['level'], row['run'], f"{row['wins']}-{row['losses']}-{row['draws']}",
                  f"{row['attempted']} / {row['completed']} / {row['stopped']} / {row['unfinished']}",
                  f"{row['new_idle']:.2f}/{row['old_idle']:.2f}", f"{row['new_attacks']:.2f}/{row['old_attacks']:.2f}", row['bar'], row['worst_win_bar']]
        lines.append("| " + " | ".join(map(escape, values)) + " |")
    lines += ["", "## Every engine stop", ""]
    for row in rows:
        for stop in row["stops"]:
            lines.append(f"- `{row['file']}`: `{stop}`")
    lines += ["", "## Descriptive opening metrics", "", "These are opening-count-weighted means of the native rounded per-match ratios, not reconstructed underlying hit/damage counters. Follow rate is a fraction. Unfinished recorded progress contributes; stops have no metrics.", "",
              "| Fighter | Style | Levels | Compared side | Rounds first/second | Openings first/second | HPO first/second | DPO first/second | Follow fraction first/second |",
              "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for row in rows:
        d = row["descriptive"]
        values = [row["fighter"], row["style"], row["level"], row["run"], f"{d['first']['rounds']}/{d['second']['rounds']}", f"{d['first']['openings']}/{d['second']['openings']}"]
        values += [d['first']['reported_opening_weighted_means'][key] + '/' + d['second']['reported_opening_weighted_means'][key] for key in OPENING_RATIOS]
        lines.append("| " + " | ".join(map(escape, values)) + " |")
    write_json(Path(out) / "summary.json", rows)
    (Path(out) / "report.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def planned_grid():
    final = list(cells("final"))
    controls = list(cells("controls"))
    require(len(list(pairs())) == 24 and len(final) == 360 and len(controls) == 434, "SC21 grid counts changed")
    require(len(set(final)) == 360 and len(set(controls)) == 434, "Duplicate tasks")
    require(dict(Counter(group(cell) for cell in final)) == {"old-old": 24, "primary": 192, "adjacent": 144}, "Final group counts changed")
    return {
        "schema": SCHEMA, "ticket": "https://github.com/johnstreetfighter/sf1-port/issues/213",
        "baseline": {"status": "required, not inferred from preparation", "required_version": BASELINE_VERSION, "source": BASELINE_SOURCE, "binary_sha256": None},
        "delivery_version": "1.5.33", "preset": "DefinitiveOverhaul", "fight_kind": "Local", "players": "Two",
        "scope_note": "Local two-pad Fair CPU comparisons; Arcade native Capcom-vs-stronger activity and other preset gates need distinct native diagnostics.",
        "pairs": [list(pair) for pair in pairs()],
        "final": {"pair_count": 24, "cells": len(final), "groups": dict(Counter(group(cell) for cell in final)), "seeds_per_cell": 240, "attempts": 86400, "tasks": [list(cell) for cell in final]},
        "controls": {"cells": len(controls), "seeds_per_cell": 40, "attempts": 17360, "coverage": {"sc20_existing": 388, "non_ryu_sf6_both_new_sides": 22, "sf1_sf1plus_off": 24}, "tasks": [list(cell) for cell in controls]},
    }
