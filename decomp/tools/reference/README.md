# Reference baseline tooling

Tooling for the **comparison baseline**: the pinned MAME 0.289 running the verified reference ROM set. See [`docs/reference/mame-baseline.md`](../../docs/reference/mame-baseline.md) for the baseline record and [`docs/provenance.md`](../../docs/provenance.md) for where this came from.

## Local setup

Everything under `local/` is ignored by Git. Original game data and captures that contain it never go into a commit.

1. **ROM set:** put the reference `sf` ROM files in `local/roms/sf/`, then check them:
   `cargo run -p sf-romset -- tools/reference/local/roms/sf`
   `sf-romset` also checks a `.zip` or `.7z`.
2. **MAME 0.289:** put the official build (or a link to it) at `local/mame/mame.exe`, or pass `--mame` to `run_scenario.py`.
3. **Python packages:** `uv venv local/.venv` then `uv pip install -p local/.venv -r requirements.txt` (or use pip). Run the scripts with that interpreter.

## Capture and compare

From this folder:

```
local/.venv/Scripts/python run_scenario.py scenarios/sf_boot_01.json --out local/captures/boot-a
local/.venv/Scripts/python run_scenario.py scenarios/sf_boot_01.json --out local/captures/boot-b
```

From the repo root, check the two runs against each other (a reference self-check):

```
cargo run -p sf-compare -- compare --scenario tools/reference/scenarios/sf_boot_01.json \
  --reference tools/reference/local/captures/boot-a --candidate tools/reference/local/captures/boot-b \
  --candidate-kind reference --roms tools/reference/local/roms/sf
```

Exit codes: 0 means the captures match, 1 means a mismatch (the first one is reported), and 2 means an input problem.

## Sound-test captures

The sound tests in `sf-audio-check` read these recordings. From this folder, record each one twice, as `-a` and `-b`:

```
local/.venv/Scripts/python run_audio_probe.py scenarios/sf_sound_test_01.json --out local/captures/sound-test-01-audio-a --hook-window 106 8699 --hook-devices ymsnd --samples-state 5
local/.venv/Scripts/python run_audio_probe.py scenarios/sf_sound_test_02.json --out local/captures/sound-test-02-audio-a --hook-window 106 39774 --hook-devices ymsnd --samples-state 5
local/.venv/Scripts/python run_audio_probe.py scenarios/sf_sound_test_03.json --out local/captures/sound-test-03-audio-a --hook-window 106 6249 --hook-devices ymsnd --samples-state 5
local/.venv/Scripts/python run_audio_probe.py scenarios/sf_sound_test_04.json --out local/captures/sound-test-04-audio-a --hook-window 1376 12759 --hook-devices msm1,msm2 --samples-state 5
```

`--samples-state 5` also records the ADPCM CPU's registers at every fifth interrupt (`samples_state.tsv`), which the [RAM projection](../../docs/reference/ram-projection.md) comparison reads. The eight recordings take about 40 minutes and use about 2.7 GB.

## Milestone-0 captures

The engine's 1987 comparisons read 262 more recordings (182 GB in all). `milestone0.py` records them in batches, runs the tests each batch unlocks and deletes the batch again, checking before every recording that at least 30 GB stays free and the captures folder stays under 60 GB. From this folder:

```
local/.venv/Scripts/python milestone0.py list
local/.venv/Scripts/python milestone0.py all --jobs 4 --test-threads 8
```

After its tests, each batch also runs `sf-engine`'s `state_round_trip`: every RAM dump of its recordings goes through the engine's state types and must come back byte for byte ([ADR-0006](../../docs/adr/0006-state-in-types-projected-to-the-original-layout.md)).

`record`, `test` and `clean <batch>` run one step for one batch. The chosen recordings, their commands, sizes and results, and the comparison list later tickets must keep passing are in [`docs/reference/milestone-0-captures.md`](../../docs/reference/milestone-0-captures.md).

## Files

- `scenario.py`: the scenario model (reference identity, machine set, frame-indexed inputs, duration, observation settings).
- `lua_gen.py` + `driver_template.lua`: generate the Lua driver MAME runs. It applies inputs and captures screen hashes, pixel dumps, RAM CRCs and dumps, and the sound latch stream.
- `run_scenario.py`: runs a scenario in MAME and writes a capture directory.
- `compare_captures.py`: byte-compares two captures (exit 0 means identical).
- `run_audio_probe.py`: a scenario with sound-chip write taps, device output streams, a WAV, and optional instruction traces (`--code-trace`, `--m68k-trace`) and the ADPCM CPU's registers (`--samples-state`).
- `milestone0.py`: records, tests and cleans the milestone-0 captures batch by batch (above).
- `vblank_paths.py`: per-frame paths of the vblank handler from a `--m68k-trace` capture.
- `coverage.py`: `probe` runs every scenario with instruction-fetch taps over the three program ROMs (about half an hour with `--jobs 6`); `executed` merges the results into `coverage/executed-<cpu>.txt`.
- `code_map.py`: splits each program into code and data with MAME's `unidasm`, writing `coverage/code-<cpu>.txt` and `coverage/regions-<cpu>.txt`; `coverage/decisions.toml` holds the decisions made by hand. See [`docs/reference/code-data-split.md`](../../docs/reference/code-data-split.md).
- `gen_rom_manifest.py` + `rom-manifest.json`: the reference version's file list, sizes and checksums, taken from the pinned MAME source.
- `scenarios/`: the scenarios copied from sf1-port. Their names and the issue numbers inside them refer to sf1-port.
- `tests/`: run `python -m unittest discover -s tests -t .` from this folder.
