---
status: accepted; amends ADR-0007, ADR-0009, ADR-0021, ADR-0030, ADR-0031
---

# Committed NB3 1987 art pack, perceptual OKLab `xRGB_444` palettes, two-layer sprite art overrides, and `48`-column `2x2`-Bayer stages

All upcoming Nano Banana 3 (NB3) art in `sf1-port` (Wave 2's 10 challengers, Wave 3's 16 challengers, the `3.1` Original Twelve pose redraws, and all 16 challenger home stages) follows the measured 1987 visual and packing rules verified on 2026-12-17 (`docs/design/2026-12-17-1987-nb3-art-pipeline-design.md`). Already-drawn Wave 1 fighter assets (`M. Bison`, `Kage`, `Evil Ryu`, and `title`) stay untouched as drawn.

## The decision

1. **Measured 1987 sprite stature buckets, `#335566` rim unmixing, and `#000000`-anchored perceptual OKLab `xRGB_444` palettes**:
   - Sprite rounds generate on `256x144` art-pixel canvases scaled nearest-neighbor to `1344x756` (`5.25` pitch, checked by `gridcheck`) over flat `#335566` slate-teal, keeping an in-frame 1987 ROM ruler strictly from the character's **1987 canon body-stature bucket** (`5.8` to `6.1` heads tall, `< 12%` `>= 4px` flat horizontal spans via `1px` to `2px` folds and `1px` checkerboard stippling, `#000000` ink on clothing/armor/shadows paired with `#664400` lit bare-skin edges) and unmixing `1px` outer-rim JPEG `#335566` chroma bleed before palette fitting.
   - `sf-art` (via `cps-platform`'s shared `cps-art` crate, `ColorFormat::Sf1Xrgb444`) replaces Euclidean sRGB matching with perceptual OKLab distance. New Bonus challenger palettes anchor `pen 0 = #000000` on `layer 0` and enforce a `14%` virtual bare-skin cluster weight floor whenever skin occupies `< 10%` of sprite pixels.
   - Bonus challengers default to `layers: 1` (`15` opaque pens + pen `15` transparent) and may opt into `layers: 2` (`2 x 15 = 30` opaque pens: `layer 0` `#000000` + `Skin` + `Hair`; `layer 1` `Cloth` + `Trim` + `Wraps` + props) in a single `<= 31`-entry indexed PNG (`0..=14` layer 0, `15` transparent, `16..=30` layer 1). The twelve tournament fighters stay single-layer in their exact 15-pen 1987 ROM palettes.

2. **Per-fighter `SpriteArtOverride` banks with optional `overlay` (`layer 1`) in `render.rs`**:
   - `SpriteArtOverride<'a>` in `crates/sf-video/src/render.rs` gains `pub overlay: Option<&'a SpriteArt>`, and each active Bonus challenger slot (`P1`, `P2`/`CPU`, Dramatic Battle `Ally 2`, per-form swaps such as `Zeku`'s *Tenpo Kari* `zeku-old` / `zeku-young`, detached un-mirrored `VFX` projectile ranges, and `3.1` extended cross-era poses where needed) binds its own sparse `SpriteArt` tile map (`BTreeMap<usize, [[u8; 16]; 16]>`) and extended palette rows above `ALT_PALETTE_BASE = 1024`.
   - Inside `draw_sprites`, each `objectram` entry draws `layer 0` and immediately draws `layer 1` (when non-empty) over the **same single `<= 24`-entry `objectram` pose grid** at exact hardware Z-order. `capture_sprite_pose_with_art` (`AfterimageTrail`), `Stance::from_layered_pens` (`stances.rs` Character Select tiles), and `0..=30` `art/facing/<fighter>.json` flip patches composite both layers cleanly.

3. **Measured 1987 `48`-column stages (`0.0%` `#000000`, `2x2` Bayer) and `1`-to-`2`-row `96x96` `vs-bust.png` portraits**:
   - All 16 challenger stages generate as two anchored `3.0x` (`448x252 -> 1344x756`) NB3 foreground cutouts (`Sheet 1`: center `28` columns; `Sheet 2`: anchored left `10` and right `10` columns with asymmetric skyline landmarks) with `0` crowd spectators, `0.0%` pure `#000000` pixels (dark colored slate/umber/teal self-outlines so `#000000`-outlined fighters pop in front), `3` to `7` `15`-pen OKLab `xRGB_444` `Fg` rows quantized per `16x16` cell with `2x2` Bayer ordered dithering (`10%` to `19%` `1px` stipple), and a shallow `28px` to `36px` flat-horizon ground strip over a `56`-column `32`-column-periodic (`columns[0..24] == columns[32..56]`) drifting `Bg` sky layer.
   - `96x96` `<fighter>/vs-bust.png` portraits (`pen 15 = 0x111`) pack into `1` `15`-pen `gfx1` row (`<= 3.6` mean `delta-E`) or up to `2` `15`-pen `gfx1` rows (`1` row per `16x16` block) on `BackgroundBank` `VS` and composite ending screens.
   - Final packed indexed PNGs and `manifest.json` (`files` plus optional `stages` map) live tracked in git under `assets/sf1-port-art` (`online_art_hash()` scoped to `RELEASED_WAVES`), while raw NB3 candidate sheets, touchup scripts, and ROM-ruler composites stay local in gitignored `/art/.work/`.

We rejected two other ways:
- **Drawing `layer 1` in `compositor.rs` after `render.rs`**: `compositor.rs` runs after `objectram` and `gfx4` text, so an overlapping opponent's `layer 0` body in `objectram` would sandwich between `P1`'s `layer 0` skin and `P1`'s `layer 1` clothing, and `layer 1` would draw over native 1987 text tiles.
- **Two `objectram` grids per pose inside one global `0x3800..=0xffff` `SpriteBank`**: 2-layer poses span `32` to `56` `16x16` blocks (overflowing a fighter's `24`-entry `objectram` slice), and 1987's `+16` pose-row stride consumes `230,400+` tile codes across 40 multi-era fighters (`4.5x` past `SpriteBank`'s `51,200`-slot `u16` range).

## What changes in earlier decisions

- **Extended sprite bank and art pack (ADR-0007)**: `assets/sf1-port-art` is tracked in the private repository alongside `assets/sf1-port-music` and `assets/sf1-port-voice` (with `/art/.work/` gitignored), `ArtPack::decode_png` accepts `0..=15` (`1`-layer) and `0..=30` (`2`-layer) indexed PNGs without touching existing Wave 1 files, and Bonus challengers use per-fighter `SpriteArtOverride` banks above `ALT_PALETTE_BASE = 1024` rather than one shared global `SpriteBank` and `BORROW_ORDER` palette row.
- **Extended background bank stages (ADR-0009)**: `stage.rs` keeps every 1987 invariant (`FG_COLUMNS = 48`, `BG_COLUMNS = 56`, `DRIFT_JUMP = 32`, `BackgroundBank` pages `1..`) and loads multi-row indexed stage PNGs listed in `manifest.json`'s `stages` map across the 16 challenger stages from ADR-0020 and ADR-0021.
- **Zeku form shift (ADR-0021)**: `zeku_young_form[slot]` switches both Zeku's move table (`0x32_0000` / `0x32_8000`) and his active `SpriteArtOverride` bank (`zeku-old` / `zeku-young`).
- **Referenced poses for the Original Twelve (ADR-0030)**: Kept intact, upgraded to perceptual OKLab nearest-pen mapping into each tournament fighter's exact 15-pen ROM palette plus `#335566` outer-rim chroma unmixing.
- **Character Select stance tiles and VS busts (ADR-0031)**: `Stance::from_layered_pens` composites `layer 1` over `layer 0` for 2-layer challengers' Character Select tiles, and `96x96` `<fighter>/vs-bust.png` portraits allow up to `2` `15`-pen `gfx1` rows.

## Consequences

- `Faithful 1987` and all `1,606` existing Wave 1 art files remain bit-identical.
- Multi-hue 1987 challengers (`Chun-Li`, `Rose`, `Belger`, etc.) preserve crisp ramp separation (`mean delta-E ~ 2.5`) inside a fighter's single `<= 24`-entry `objectram` grid, and all 40 multi-era fighters fit with room to spare.
- Reusable NB3 grid checking, `#335566` rim unmixing, OKLab `1/2`-layer fitting, `2x2`-Bayer multi-row tilemap packing, and `Generation ledger` checks are maintained once in `cps-platform` (`cps-art`) across `sf1-port`, `sfa-definitive`, and `sf2-definitive`.
