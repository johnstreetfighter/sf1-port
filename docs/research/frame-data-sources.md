# Frame data sources

Where published frame data for the era kits comes from, and how agents and
people reach each source (checked 2026-12-11). Use the first source that
covers the move, and cite it beside the number in code or docs.

## Order

1. **Capcom's official frame data** (SF6 only):
   `https://www.streetfighter.com/6/character/<name>/frame`. Agents may read
   it: the page serves its data to an ordinary request and its robots.txt
   only closes the support forms. Capcom no longer publishes SFV or SF4
   frame data.
2. **FAT** (`github.com/D4RKONION/FAT`): SF6, SFV, USF4, 3rd Strike, GGST and
   2XKO, as JSON. It is an open GitHub repository, so agents may read it.
   Use `tools/reference/frame_data.py`:

   ```
   python tools/reference/frame_data.py fetch
   python tools/reference/frame_data.py find SFV Kage zugai
   ```

   `fetch` saves the files at FAT's latest commit in
   `tools/reference/local/frame-data/fat/` (git-ignored). FAT is GPL-3.0, so
   its files are not committed; the numbers are cited by the `source:` line
   `find` prints, which names the file and the commit. FAT names no game
   version (SFV's file includes Champion Edition moves).
3. **SuperCombo Wiki** (`wiki.supercombo.gg`): the most detailed source, and
   the one to settle a disagreement between the others. Its robots.txt shuts
   out AI crawlers by name, Anthropic's among them, and asks that content not
   be used to train AI; its pages sit behind a bot check. **Agents do not
   fetch it, or work around the check through its API or another route.**
   When a number needs SuperCombo, the owner opens the page and saves it (or
   copies its frame data table) into `tools/reference/local/frame-data/inbox/`,
   and the agent reads it from there, citing the page and the date saved.

## Not used

- **EventHubs** (`eventhubs.com`): its robots.txt sets `ai-input=no`.
- **Street Fighter Wiki on Fandom**: its pages and robots.txt sit behind a
  Cloudflare challenge; its move pages carry little frame data anyway.

## When no source has a number

Some numbers are not published (the Tenmakujinkyaku's dive angle, for
example). Choose one, say so where it is set, and record it on
`docs/planning/art-upgrades.md` or the move's audit as our own choice.
