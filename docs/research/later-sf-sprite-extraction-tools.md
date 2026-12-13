# Tools for drawing pose references from later Street Fighter games (2026-12-12)

**Purpose.** ADR-0030 lets an official Capcom sprite set a new pose's posture, as long as none of its pixels are kept. The maintainer has MAME sets of SF2 World Warrior, Champion Edition and Hyper Fighting (`sf2`, `sf2ce`, `sf2hf`), Super SF2, Super Turbo and Hyper SF2 (`ssf2`, `ssf2t`, `hsf2`), and Alpha 1, 2, 2 Gold and 3 (`sfa`, `sfa2`, `sfz2al`, `sfa3`). This note lists what exists for getting whole sprite frames out of those dumps and their siblings, instead of downloading them from sprite sites.

**Sources.** Gemini ran the research through the Antigravity CLI. Its report is not kept in the repo. The rows marked *checked* were confirmed against the GitHub API, project READMEs or docs on 2026-12-12. Everything else is Gemini's word only.

## Whole frames from the user's own ROMs

| Project | Games | What it gives | Licence | Checked |
|---|---|---|---|---|
| [tmcleroy/cps2recomp](https://github.com/tmcleroy/cps2recomp) | CPS-1 and CPS-2 static recompilation. Its `games/` folder holds `sf2`, `sf2ce`, `sf2hf`, `ssf2`, `ssf2t`, `hsf2`, `sfa`, `sfa2`, `sfz2al` and `sfa3`, among others | A **model viewer**: one character alone on a see-through background, through any animation. *Save animation* writes each frame as a PNG, a sheet, an APNG and GIF, and `animation.json` (each frame's time in 1/60 s and where the character stands). Export is 1x to 16x. | GPL-3.0; beta; needs your own ROM sets | Licence, game folders and the model viewer text in `docs/MODES.md` (shown for Alpha 2) checked. Not checked: that the viewer works in every game folder |
| [tmcleroy/sf3comp](https://github.com/tmcleroy/sf3comp) | SF3 New Generation, 2nd Impact, 3rd Strike (CPS-3) | Native static recompilation with a stage viewer and training modes. Gemini says it also has a model viewer with PNG export | GPL-3.0; needs your own ROM sets | Licence and README checked; the model viewer was not found in the README |
| [Unessential/ssf2t-editor](https://github.com/Unessential/ssf2t-editor) | Super Turbo | Browser ROM editor: hitboxes, frame data, damage and special-move inputs, frame by frame | No licence file | Description and licence checked |
| FBNeo Shot Factory | CPS-1/2/3 | Live capture with background layers turned off, one frame at a time | FBNeo non-commercial | Not checked |
| MAME (our pinned 0.289) | all | Its GFX viewer shows tiles only. Whole poses need Lua capture (snapshot each frame, background layers off) | GPL-2.0+ | Known; our own scenario runner already drives it |

## Decompilations and data formats (for frame and hitbox tables)

- **[gibletto/sfIII3-cps3-decomp](https://github.com/gibletto/sfIII3-cps3-decomp)**: a 100% byte-matched decomp of 3rd Strike. AGPL-3.0; checked. Gemini says sibling repos exist for New Generation and 2nd Impact (not checked).
- **[crowded-street/3s-decomp](https://github.com/crowded-street/3s-decomp)**: decomp of 3rd Strike's PS2 version, behind the `3sx` port. AGPL-3.0; checked.
- **[dasi/sf2ww](https://github.com/dasi/sf2ww)**: SF2 World Warrior rewritten in C and OpenGL from the arcade code, with the SF2 Platinum blog explaining it. No licence file; last push January 2023; checked.
- **[nikodindon/ssf2t-decomp](https://github.com/nikodindon/ssf2t-decomp)**: a Super Turbo decomp effort. Licence not stated (GitHub reports NOASSERTION, although Gemini said MIT); checked.
- **[peon2/fbneo-training-mode](https://github.com/peon2/fbneo-training-mode)**: per-game Lua with hitbox and RAM maps. No licence file; checked. The project already cites its SF2 and ST hitbox maps in `docs/research/2026-11-13-ryu-era-pacing.md`.
- **Not checked:** Gemini also lists `Jesuszilla/mame-rr-scripts` (cps2 and cps3 hitbox Lua), `Preppy/PalMod` (palette offsets), `Grouflon/3rd_training_lua`, and the SF30AC and Capcom collection extractors (`WydD/sf30ac-extractor`, `shawngmc/game-extraction-toolbox`).

## Notes for the project

- **Licences.** A pose reference keeps none of its pixels (ADR-0030), so exporting frames from a GPL or AGPL tool and showing them to Nano Banana links none of that code into ours. Copying code from these projects into the port would be a different question.
- **Running the tools.** Running any of them means building or running third-party code on the maintainer's machine. That is the maintainer's call, made per tool.
- **What the maintainer's dumps cover.** Every CPS-1 and CPS-2 Street Fighter, Super Turbo (Akuma's first kit) included, since 2026-12-12. SF3 would need further sets.
