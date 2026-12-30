# 0060: The host, sound chips, and chip mixer come from cps-platform

Status: accepted (2026-12-29). Pointer to `cps-platform` ADR 0001 and ADR 0002.

## Decision

1. The shared host layer (`pacing`, `pads`, `keys`, `bindings`, `input`, `picture`, `panel`, `look`, `shaders`, `log`, `clipboard`, `cpal` output, and the GPU window) comes from `cps-platform`'s `cps-host` crate.
2. The `msm5205` ADPCM decoder, the `ymfm-sys`-backed `opm` (YM2151) model, `LatchTimeline`, and the generic chip stream mixer (`MsmStepQueue`, `YmStream`, `mix_stereo`) come from `cps-platform`'s `cps-audio` crate.
3. `crates/sf-host` and `crates/sf-audio` keep re-export shims at their existing module paths so open branches and tests keep building.
4. Game-specific code stays here: translated Z80 sound programs, score and announcer logic, art, stages, themes, ROM lookup, replays, netplay, jukebox, the `minifb` dev launcher window, and the vendored `shaders/` folder.
5. `sf-game` and its `--lifted` runner supply the 1987 board's `60 / 1 Hz` refresh rate explicitly through `Driver::frame_rate`.

## Consequences

- Host and sound-chip fixes land once in `cps-platform` and are checked across every game before pins move.
- Vendored shader files stay in this private repository under their upstream licences.
- `THIRD-PARTY-NOTICES.md` in `cps-platform` carries the BSD-3-Clause notices for `msm5205` and `ymfm`/`ymfm-sys`, plus the `MPL-2.0` note for `librashader`.
