---
status: accepted; amends ADR-0017 (decision 2, the select screen)
---

# Two select layouts, busts in the frames, tiles cut from stance poses

For 3.0 (roster wave 1, Evil Ryu and M. Bison), the select screen is not ADR-0017's single centre grid of 26×30 tiles. Screens that show two sides facing off (Local, Training, Online) keep today's VS look: two bust frames across the top, names and VS between them, and a full-width grid of tiles below. Screens where one player picks for themselves (Arcade, World Tour's TOUR FIGHTER pick, and each of Dramatic Battle's picks) use a tall bust frame on the left, with the name and era styles under it, and a grid filling the rest. Big frames always show the VS bust, and the Style card still opens inside its side's frame. Every tile is a window cut from the fighter's stance pose.

The maintainer chose this on 2026-12-12 from a prototype drawn with the game's own frame, ROM font, ROM busts and ROM stance frames (branch `prototype/select-40-poses`). It compared three layouts at 14 and 40 fighters, with tiles cut from the VS busts or from the stance. A bust's face is about 50 pixels wide, so a 24-pixel window onto it shows an eye or an ear; a window onto the stance shows a whole head and shoulders and reads at any tile size. ADR-0017 fixed one tile size because the tiles were to be portraits drawn by hand at that size. Tiles cut from the stance cost nothing to resize and follow the 3.1 rework's new poses on their own, so **frame and tile sizes now step with the roster**, and each wave's spec sets its own. 3.0 keeps today's 102-pixel busts and 46×30 tiles in Local; at 40 the two-sided layout's frames shrink to about 70 pixels, cropping the busts slightly, which the maintainer accepts. Portraits drawn to the tile size become a stretch goal after wave 3, no longer part of any wave.

Carried over from ADR-0017 and the 3 Nov design: the roster filter (everyone released, or the twelve) opens on everyone; the twelve come first in today's order, then each wave in release order; Evil Ryu has his own tile; Faithful 1987 never shows bonus challengers; bonus challengers are pickable on every screen that picks a fighter and can be banned like anyone else.

## Considered options

- **ADR-0017's centre grid with 26×30 tiles everywhere** (the 3 Nov mockup). One layout for every screen and wave, but it gives up the 1987 VS look in Local, and the tiles only work with portraits drawn to size.
- **One layout for every mode.** Rejected: Arcade looks better with one tall frame and larger tiles than with an empty second frame.
- **Tiles cropped from the VS busts**, as today's tiles are. Fine at 46×30, unreadable at 26×30 or 32×22.
