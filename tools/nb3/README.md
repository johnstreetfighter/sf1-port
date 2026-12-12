# Nano Banana 3 tools

Tools for drawing fighters with Nano Banana 3 and bringing its pictures down to game pixels.

## Where rounds run

From 2026-12-12 the main route is the **Antigravity CLI** (`agy`), on the maintainer's Google AI Ultra allowance, through `agy_round.py`. It uses the same model as OpenArt and costs no OpenArt credits. **OpenArt** is the fallback: use it when agy fails a round's checks, when the allowance runs out, or when a round needs something agy cannot do, such as an output other than 1K.

The two routes were compared on 2026-12-12 with M. Bison's standing kicks (OpenArt job `lG8WhzeFP4ynfuZGumKt`). Both used the same prompt and the same two references, and both returned 1344x756 JPEGs on the same 5.25 pixel grid. The drawings were of the same quality.

## `agy_round.py`

```
python tools/nb3/agy_round.py --prompt prompt.txt \
    --ref "sheet.jpg=his stance and fierce punch" --ref "rom.jpg=ROM stances of Ryu, Mike and Sagat" \
    --out round-dir --name kicks --candidates 2 \
    --move "standing kicks" --pens art/bonus/bison.json --ledger-entry round-dir/entry.json
```

- **Inputs:** the prompt file is used word for word. Give one to three references; the label after `=` names each one in the ledger.
- **Running agy:** it runs headless, in its sandbox with its tools auto-approved, in a fresh run folder under `--out`. That folder also keeps the request and agy's stream.
- **Checks:** afterwards the script reads agy's own transcripts in `~/.gemini/antigravity-cli/brain/`, not the agent's report. Every `generate_image` call must have received the prompt character for character and the references in order, with exactly one call per candidate. It exits non-zero when this doesn't hold.
- **Outputs:** the candidates are copied to `--out` as `<name>_c1.jpg`, `<name>_c2.jpg` and so on, then grid-checked.
- **Ledger:** `--ledger-entry` writes the round as one call for `art/generations/<fighter>.json`, with `"unit": "antigravity-images"` and the number of images made as its cost. References are named by the first 12 hex digits of their SHA-256. Add the entry to the ledger with what was kept, as for OpenArt rounds; `sf-art budget` counts these images apart from OpenArt credits and the PixelLab month.

Tests: `python -m unittest tools/nb3/test_agy_round.py`.

**Not yet known:** how much of the Ultra allowance a round uses. Google publishes no image count; the allowance refreshes every five hours, under a weekly cap, and is shared with the maintainer's coding in Antigravity. If a round fails with a quota error, wait for the refresh or use OpenArt.

## `gridcheck.py`

Flags figures that Nano Banana drew off the image's pixel grid. With `--refit`, it re-fits each flagged figure on its own grid. Run it on every round's raw images before recovery.
