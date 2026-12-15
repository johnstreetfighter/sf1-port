# Adding a built-in screen look

How each new look from spec #379 (LK1–LK5) is built, timed and reviewed. The
rules are in [the design](../../docs/design/2026-12-14-more-screen-looks-design.md)
and ADR-0010: vendored presets only, one shader path, true 4:3 and
whole-number vertical scaling.

## 1. The preset and the table

- Write the look as our own `.slangp` in `shaders/looks/`, with a header
  saying which ticket it is, what it imitates, and that the values await the
  maintainer's review. Reach the vendored shaders by relative path, or
  `#reference` another look (ARCADE CABINET (CURVED) references
  `arcade-cabinet.slangp` and adds only the warp).
- Add it to `BUILT_IN` in `crates/sf-host/src/shaders.rs` in its menu slot.
  The id is saved in `settings.toml`, so never rename one that has shipped.
- `cargo test -p sf-host --release --lib look::` loads, compiles and draws
  every built-in (`every_built_in_look_loads_and_draws`). The broken-file
  fallback to OFF is covered once for all looks in `crt_look`. Add a test of
  your own when the look's values matter (as
  `the_curved_arcade_cabinet_is_the_flat_one_with_a_warp`).
- A name longer than ARCADE CABINET (CURVED) needs a check that it still
  fits the Settings row (`crt_look`).

## 2. The speed check

On the 780M laptop, quiet: no suite, build, MAME or second copy running.

```
python tools/looks/speed.py <look id>
```

It times the look offscreen beside ARCADE CABINET (`time_looks`, GPU
median / p95 / longest per game frame and per plain present at 3200×2000,
true 4:3), then runs `sf-game smoke --look <id>`, which presents in
borderless fullscreen for five seconds through each. The ship bar at 120 Hz
is presents within 2.5% of the refresh and 58.5–60.5 game fps. ARCADE
CABINET sits on the bar, so if it misses in a run, run again before judging
the new look. `--skip-gpu` and `--skip-pacing` run one half.

Record the result in the ticket. If the look misses the bar: try the
design's fallback preset, then trim the heaviest passes; if it still misses,
report it to the maintainer rather than shipping it.

## 3. The review captures and page

```
cargo run -p sf-host --release --example look_shots -- <out folder> arcade_cabinet <look id>
```

This draws one fight moment (Ryu against Ken, fight frame 460) through
each look offscreen at 3200×2000, true 4:3, and writes per look the whole
screen halved and two 1:1 crops, the fighters and the top-left corner, plus
the raw 384×224 frame. Put them on a review page beside ARCADE CABINET with
the verdict choices (approve, or redo with a reason), notes and a Copy
button, as LK1's page did, and publish it for the maintainer. Captures stay
out of git.

The maintainer approves each look by eye before its ticket closes.

## LK1 results (2026-12-15)

ARCADE CABINET (CURVED): warpX 0.03, warpY 0.04, corner size 0.04, all else
ARCADE CABINET's. In the same minute on the quiet laptop: 120.0 presents a
second, 60.00 game fps, 1 late refresh (ARCADE CABINET 120.0, 60.00, 2); GPU
4.43 ms per game frame median (ARCADE CABINET 4.45 ms). It holds the bar.

## LK2 results (2026-12-15)

NTSC RF: Guest NTSC with the RF signal of upstream's
`decoupled-guest-advanced-ntsc 2-RF` and CONSUMER TV's tube. Fullscreen on
the quiet laptop: 119.6 presents a second, 59.80 game fps, 0 late refreshes
(ARCADE CABINET 119.8, 59.90, 0); GPU 7.54 ms per game frame median. It holds
the bar.

PAL TV: Guest PAL over RF, the same tube. 120.0 presents a second, 60.00
game fps, 0 late refreshes (ARCADE CABINET 120.0, 60.00, 1); GPU 5.64 ms
(ARCADE CABINET 4.44 ms). It holds the bar.

## LK3 results (2026-12-15)

480i TV: Guest with the interlace trigger at 0 and blended interlacing
(interm 5), the maintainer's pick over full interlacing (which twitters at
30 Hz on a modern screen) and none. 120.0 presents a second, 60.00 game fps,
0 late refreshes (ARCADE CABINET 119.9, 59.97, 1); GPU 3.97 ms per game frame
median (ARCADE CABINET 4.46 ms). It holds the bar.

## LK4 results (2026-12-15)

HOME COMPUTER: crt-beans RGB, dynamic dot mask at 500 triads, glow 0.05.
120.0 presents a second, 60.00 game fps, 1 late refresh (ARCADE CABINET
119.8, 59.90, 1); GPU 4.67 ms per game frame median (ARCADE CABINET 4.38 ms).
It holds the bar.

GREEN MONITOR: monoCRT, palette 3 (yellow-green), the maintainer's pick over
the bluer palette 4. 120.0 presents a second, 60.00 game fps, 0 late
refreshes (ARCADE CABINET 120.0, 60.00, 2); GPU 1.99 ms per game frame
median. It holds the bar.

## LK5 results (2026-12-15)

HANDHELD LCD: upstream's PSP preset (LCD response time 0.333, the PSP's
colour LUTs and profile, cgwg's LCD grid), its colour pass our wgpu-valid
copy. 120.0 presents a second, 60.00 game fps, 0 late refreshes (ARCADE
CABINET 120.0, 60.00, 2); GPU 2.68 ms per game frame median (ARCADE CABINET
4.50 ms). It holds the bar.
