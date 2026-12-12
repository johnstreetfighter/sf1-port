# Frame data sources

Where published frame data for the era kits comes from, and how agents and
people reach each source (updated 2026-12-11). Cite the source beside every
number in code or docs.

## The local archive

Everything lives in the main checkout's `tools/reference/local/frame-data/`
(git-ignored, never committed), and every worktree reads it through
`tools/reference/frame_data.py`:

```
python tools/reference/frame_data.py find SFV Kage zugai
python tools/reference/frame_data.py find USF4 "Evil Ryu" overhead
python tools/reference/frame_data.py games
```

`find` searches every source that covers the game and prints each match with
a `source:` line to cite.

| Folder | Source | Games | How it got there |
|---|---|---|---|
| `fat/` | FAT (`github.com/D4RKONION/FAT`, GPL-3.0) | SF6, SFV, USF4, 3S, GGST, 2XKO | `frame_data.py fetch` |
| `supercombo/` | SuperCombo Wiki | 21 SF titles, SF2 World Warrior to SF6 (SF1 has prose notes only) | the owner's export, 2026-12-11 |
| `eventhubs/` | EventHubs | SSF4 AE, 3rd Strike, SFxT | the owner's export, 2026-12-11 |

SuperCombo is the most detailed source: hitstun and blockstun, crouching
advantage, every SF4 revision and Omega mode. Where sources disagree, prefer
SuperCombo and note the other figure.

## Refreshing

- **FAT:** agents may run `frame_data.py fetch` at any time.
- **SuperCombo and EventHubs:** the owner refreshes these exports and copies
  each one's `data/` and `README.md` into its folder. Agents do not fetch
  either site: SuperCombo's robots.txt closes it to Anthropic's agents, and
  EventHubs' sets `ai-input=no`. If a number is missing from the archive, ask
  the owner for a refresh or a saved page.
- **Capcom's official SF6 pages**
  (`https://www.streetfighter.com/6/character/<name>/frame`) allow agents and
  may be read directly. Capcom no longer publishes SFV or SF4 data.

## When no source has a number

Some numbers are not published (the Tenmakujinkyaku's dive angle, for
example). Choose one, say so where it is set, and record it on
`docs/planning/art-upgrades.md` or the move's audit as our own choice.
