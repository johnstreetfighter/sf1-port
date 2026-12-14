# Screens Street Fighter (1987) was played on, and gaps in our looks

Researched 2026-12-14 by Gemini (agy); spot-checked by Claude the same day. Gemini's full report, with its citations, is [2026-12-14-sf1-screens-gemini-raw.md](2026-12-14-sf1-screens-gemini-raw.md). This page is the checked summary: where the two disagree, this page wins.

## What was checked

| Claim | Check | Result |
|---|---|---|
| All 13 slang-shaders presets it names exist | Upstream tree at `libretro/slang-shaders` master | **Confirmed**, all 13 |
| "ARCADE CABINET has no slot mask" (its #1 gap) | Our `shaders/looks/arcade-cabinet.slangp` | **Wrong.** Ours already sets `slotmask 0.5`, `slotmask1 0.6`, `double_slot 2.0`, clean RGB. Gemini read upstream defaults, not our preset. The one real difference: ours is **flat** (`warpX/Y 0`), and the cabinet tubes were curved. |
| SF1 is in Capcom Arcade Hits Vol. 1 (PC, 2003) | Giant Bomb, StrategyWiki, GOG | **Likely**: two-game pack with SF2 CE. Fan-wiki level sources only. |
| SF1 in the SF6 Battle Hub Game Center | Prima, Destructoid lists | **Unconfirmed.** No list found names it. Dropped. |
| US deluxe cabinet monitor = Wells-Gardner 25K5501 | Searched; the manual PDF exists on arcade-museum.com but wasn't opened | **Unconfirmed.** A 25" 15 kHz curved tube is consistent with every source. |
| The board refreshes at ~61.04 Hz, not 60 | Jotego README not found by search; MAME says 60 (a placeholder per Gemini) | **Unconfirmed.** Our engine runs at 60 (`FRAME_HZ`, from MAME). If real, the game runs ~1.7% slow. Worth its own check against the board; not a looks question. |
| Exclusions (Capcom Generations 5, CCC Reloaded, Arcade Stadium 1, both Fighting Collections, Home Arcade) | Known rosters | Consistent with what we know. |

## Where people saw it

- **Arcade (1987–88):** 25"-class curved 15 kHz RGB slot/shadow-mask tubes in the deluxe cabinets; 19"–26" operator tubes in kits and Japanese table cabs.
- **Home computers (1988–89, Europe mostly):** PAL TVs over RF or SCART; Commodore 1084S, Atari SC1224, Amstrad CTM644 (and the green GT65), CGA/EGA monitors. All are redrawn ports with fewer colours.
- **PC Engine CD / TurboGrafx-CD (Fighting Street, 1988–90) and Wii VC (2009):** NTSC TVs over RF or composite. A redrawn port.
- **Collections:** PS2/Xbox CCC Vol. 2 (480i TVs), PSP CCC Remixed (4.3" LCD), 30th Anniversary Collection and Capcom Arcade 2nd Stadium (HD flat panels, Switch handheld).

## Gaps, checked

1. **Curvature on the arcade look.** Our ARCADE CABINET is right on mask and signal but flat; the real cabinets' tubes were curved. Retune option: mild warp, or a second "curved" variant.
2. **PAL TV (RF / composite / SCART).** The main European home experience. Preset: `pal/decoupled-guest-advanced-pal 3-RF.slangp` (or `crt/crt-guest-advanced-pal.slangp`).
3. **Handheld LCD (PSP).** Preset: `presets/handheld-plus-color-mod/lcd-grid-v2-psp-color-motionblur.slangp` (or `handheld/lcd1x_psp.slangp`).
4. **Home-computer monitor (1084S-class).** Preset: `crt/shaders/crt-beans/presets/crt-beans-rgb.slangp` (or `presets/crt-plus-signal/c64-monitor.slangp`).
5. Lesser: NTSC RF (`ntsc/decoupled-guest-advanced-ntsc 2-RF.slangp`), 480i TV, green monochrome monitor (`crt/monoCRT.slangp`).

The home computer ports drew a different, lower-colour picture; a shader on our arcade picture imitates the screen, not the port.

Each new preset needs the same librashader wgpu speed check CURVED TUBE needed (ADR-0010).
