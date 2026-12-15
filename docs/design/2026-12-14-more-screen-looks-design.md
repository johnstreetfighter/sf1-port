# More screen looks: the screens SF1 was played on

Date: 2026-12-14. Status: **approved by the maintainer, 2026-12-14.** Decided in conversation with the maintainer the same day. Calls marked *(Claude's call)* are mine.

## Intent

The maintainer wants no historical gaps in the looks. Research on every screen Street Fighter (1987) was played on (`docs/research/2026-12-14-sf1-screens-and-looks.md`, checked) found screens our four looks don't cover. This adds a look for each one.

A look imitates the **screen**, not the port. The home-computer ports drew their own lower-colour picture. A home-computer look shows the arcade picture on that kind of monitor.

## Goals, non-goals, anti-goals

**Goals:** seven new built-in looks, each recognisably its screen, each holding the ship bar.

**Non-goals:**
- Recreating the ports' redrawn graphics or colours.
- New shader code of our own (ADR-0010: one shader path).
- Changing the four existing looks or the default.

**Anti-goals:**
- A look that can't hold full speed on the maintainer's machine (a Radeon 780M at 3200×2000, 120 Hz) but is offered anyway.
- Any change to the game's own pixels or timing.

## Approaches

| | Approach | Trade-off |
|---|---|---|
| **A** | Upstream presets from the vendored `libretro/slang-shaders`, tuned as our own `.slangp` files, as today's four are. | One shader path, no new code; each look is limited to what the vendored shaders do fast. |
| B | Our own small shaders for the simple screens (LCD, monochrome), upstream for the rest. | Faster and ours for two, but a second kind of shader to maintain. |

**Chosen (the maintainer): A.**

## The new looks

Listed in menu order after the current four *(Claude's call: ARCADE CABINET (CURVED) sits beside ARCADE CABINET, and the rest follow roughly by era and region)*.

| Look | Screen | Primary preset | Fallback |
|---|---|---|---|
| **ARCADE CABINET (CURVED)** | The 25" curved 15 kHz tube of the 1987 deluxe cabinets | Our ARCADE CABINET tuning (Guest, slot mask, clean RGB) with a mild warp | Tuned on CURVED TUBE's crt-geom base |
| **NTSC RF** | A US or Japanese TV over RF (PC Engine CD and TurboGrafx-CD) | `ntsc/decoupled-guest-advanced-ntsc 2-RF.slangp` | a lighter NTSC preset |
| **480i TV** | A PS2 or Xbox era TV (Capcom Classics Collection Vol. 2) | A Guest preset with interlacing on | Guest without interlacing, softer, with a TV mask |
| **PAL TV** | A European TV over RF or SCART (the home ports) | `pal/decoupled-guest-advanced-pal 3-RF.slangp` | `crt/crt-guest-advanced-pal.slangp` |
| **HOME COMPUTER** | A Commodore 1084S-class RGB monitor | `crt/shaders/crt-beans/presets/crt-beans-rgb.slangp` | `presets/crt-plus-signal/c64-monitor.slangp` |
| **GREEN MONITOR** | A green monochrome monitor (Amstrad GT65 class) | `crt/monoCRT.slangp`, green | another monochrome preset |
| **HANDHELD LCD** | The PSP's 4.3" LCD (Capcom Classics Collection Remixed) | `presets/handheld-plus-color-mod/lcd-grid-v2-psp-color-motionblur.slangp` | `handheld/lcd1x_psp.slangp` |

That's **7 new looks**, making 11 built-in looks plus OFF.

## Rules for every new look

- **Speed:** each holds the ship bar from spec #203 / ADR-0010, measured the same way as the existing four: offscreen GPU time and the windowed smoke run, at true 4:3, on the 780M. The decoupled Guest NTSC and PAL presets are the risk, since full `crt-guest-advanced-ntsc` ran at about 47 fps there.
- **If the primary fails speed:** try the fallback, then trim the preset's heaviest passes. If nothing holds the bar, report that look to the maintainer rather than shipping it slow.
- **Tuning by eye:** the maintainer approves each look from captures at a fixed fight moment, side by side with ARCADE CABINET, on a review page. This follows #208's pattern.
- **Picture size:** true 4:3 and whole-number vertical scaling stay (ADR-0010). The LCD's grid follows the PSP's 480×272 screen *(Claude's call: the builder may pick the closest look that keeps the vertical scale whole)*.
- **Licensing:** the vendored shaders' licences are tracked under ADR-0010. *Corrected 2026-12-15:* the vendored tree holds only the files the first four looks reach, so a new look's files are fetched from upstream at the same pinned commit, with the maintainer's yes, checked against upstream's git blob hashes, and listed with their licences in `shaders/README.md`. LK2 added the Guest PAL preset's five files.
- **The decoupled presets (found in LK2):** upstream's `decoupled-guest-advanced-*` presets draw only the TV signal, with no scanlines, mask or tube; they're meant to sit in front of another CRT shader. NTSC RF and PAL TV therefore take the full Guest NTSC and PAL presets and set the signal as the RF presets do.
- **Tests:** each look loads, compiles and draws in the existing `crt_look` tests, and a broken file still falls back to OFF.

## Left to the builder

- Each preset's tuning values, within the maintainer's review.
- How the 480i look interlaces. If interlacing flickers badly at 60 game fps on a 120 Hz display, propose the softer fallback.
- The order of work.

## Order

1. The ARCADE CABINET (CURVED) look first, since it's closest to the existing tuning.
2. Then the rest, one at a time, each speed-checked before tuning.

Speed checks run on this laptop (it is the 780M machine), never beside the suite or another build.
