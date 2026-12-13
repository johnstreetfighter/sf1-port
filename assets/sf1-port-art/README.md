# SF1+ art pack

The approved fighter poses are indexed PNGs whose indices are the fighter's palette pens. Pen 15 is transparent. `manifest.json` records the size and CRC-32 of each approved pose. The Windows ZIP contains the approved files and this manifest.

`title/` is not a fighter. It holds the pieces of an edition's title screen: `super.png` (SUPER, 234x101, drawn behind the ROM's STREET FIGHTER logo) and `rising.png` (RISING between its two lines, 234x14, drawn under the logo), the 3.0 pair. Their indices are not a fighter's pens but pens 0 to 4 of the edition's own palette, `#242949 #405b79 #7c92a8 #bbc7d3 #e6eaee`, in that order; pen 15 is transparent. The game draws them only in the edition that owns them and cuts a 1-pixel gap round the logo's pixels at run time, so SUPER is stored whole. Their generation records are in `art/generations/title.json`.

The repository also keeps PixelLab candidates in `candidates/` for art authoring. Generation records, prompts, references and approvals are under `art/` in the main repository.

The pack was imported from [sf1-port-art at 8fb731ff](https://github.com/johnstreetfighter/sf1-port-art/tree/8fb731ff37f6c07e3d87964b4bccac69e296d65b).

Additional sprite frames for Mike, Eagle and Lee adapted from Falchion22's MUGEN characters, used with permission.
