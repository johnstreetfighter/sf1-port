"""Run one Nano Banana 3 round through the Antigravity CLI (`agy`), on the
maintainer's Google AI Ultra allowance instead of OpenArt credits.

usage: agy_round.py --prompt PROMPT.txt --ref IMAGE [--ref IMAGE ...]
                    --out DIR --name STEM [--candidates 2] [--aspect 16:9]
                    [--move MOVE --pens FIGHTER.json --ledger-entry ENTRY.json]

The prompt and up to three reference images go to agy's `generate_image`
tool, one call per candidate. Afterwards the script checks agy's own
transcripts, not the agent's report: every call must have received the
prompt character for character and the references in order, and there must
be exactly one call per candidate. Then it copies the images out of agy's
conversation folders to DIR as STEM_c1.jpg, STEM_c2.jpg, ..., and runs the
grid check on them. Any mismatch exits non-zero.

With --ledger-entry it also writes the round as one call for the fighter's
generation ledger (art/generations/<fighter>.json), with `"unit":
"antigravity-images"`: its cost is the images made. Each reference is named
by the first 12 hex digits of its SHA-256 and the label given after `=` in
--ref (`--ref sheet.jpg=his stance and fierce punch`). The caller adds it to
the ledger, with what was kept, as for OpenArt rounds.

agy runs headless in its sandbox with its tools auto-approved
(--dangerously-skip-permissions), in a fresh, empty run folder under DIR.
"""
import argparse
import datetime
import glob
import hashlib
import json
import os
import secrets
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_AGY = os.path.join(os.environ.get('LOCALAPPDATA', ''), 'agy', 'bin', 'agy.exe')
BRAIN = os.path.join(os.path.expanduser('~'), '.gemini', 'antigravity-cli', 'brain')
MAX_REFS = 3
TOOL = 'Antigravity CLI generate_image (Nano Banana 3)'

REQUEST = """Generate {n} image(s) with your image generation tool. This is a scripted art round, so follow these rules exactly:

1. Call generate_image exactly once per image: {n} call(s) in total. Do not retry or regenerate, even if you dislike a result.
2. Pass the text between the PROMPT markers below VERBATIM as the Prompt: character for character, nothing rewritten, expanded, shortened or added.
3. Pass these reference images as ImagePaths, in this order:
{refs}
4. AspectRatio {aspect}, the default resolution.
5. ImageName for image i is {token}_c<i> (i from 1 to {n}).
6. Do not run commands, copy, move or edit any files. When the images are made, reply with their saved paths and stop.

PROMPT
{prompt}
PROMPT
"""


def build_request(prompt, refs, aspect, n, token):
    lines = '\n'.join(f'   - Image {i}: {r}' for i, r in enumerate(refs, 1))
    return REQUEST.format(n=n, refs=lines, aspect=aspect, token=token, prompt=prompt)


def _arg(v):
    """agy records tool arguments as JSON-encoded strings."""
    if isinstance(v, str):
        try:
            return json.loads(v)
        except ValueError:
            return v
    return v


def calls_for(token, brain=BRAIN, since=0.0):
    """Every generate_image call in agy's transcripts whose ImageName starts
    with `token`, as (ImageName, Prompt, ImagePaths, AspectRatio)."""
    out = []
    for f in glob.glob(os.path.join(brain, '*', '.system_generated', 'logs', 'transcript.jsonl')):
        if os.path.getmtime(f) < since:
            continue
        with open(f, encoding='utf-8') as fh:
            for line in fh:
                if token not in line:
                    continue
                d = json.loads(line)
                for tc in d.get('tool_calls') or []:
                    if tc.get('name') != 'generate_image':
                        continue
                    a = tc.get('args') or {}
                    name = _arg(a.get('ImageName', ''))
                    if str(name).startswith(token):
                        out.append((name, _arg(a.get('Prompt', '')), _arg(a.get('ImagePaths', [])), _arg(a.get('AspectRatio', ''))))
    return sorted(out)


def check_calls(calls, prompt, refs, n):
    """The problems with a round's calls, as a list of sentences (empty when
    every call got the prompt verbatim and the references in order, once per
    candidate)."""
    bad = []
    if len(calls) != n:
        bad.append(f'{len(calls)} generate_image calls, expected {n}')
    want = [os.path.normcase(os.path.abspath(r)) for r in refs]
    for name, p, paths, _ in calls:
        if p != prompt:
            bad.append(f'{name}: the prompt was changed ({len(p)} characters sent, {len(prompt)} given)')
        got = [os.path.normcase(os.path.abspath(x)) for x in paths]
        if got != want:
            bad.append(f'{name}: references {got}, expected {want}')
    return bad


def images_for(token, brain=BRAIN, since=0.0):
    """The image files agy saved for this round, by ImageName order."""
    found = []
    for ext in ('jpg', 'jpeg', 'png', 'webp'):
        found += glob.glob(os.path.join(brain, '*', f'{token}_c*.{ext}'))
    return sorted(f for f in found if os.path.getmtime(f) >= since)


def sha12(path):
    with open(path, 'rb') as fh:
        return hashlib.sha256(fh.read()).hexdigest()[:12]


def ledger_entry(at, move, job, n, canvas, pens, refs, labels, prompt, note=''):
    return {
        'at': at, 'move': move, 'tool': TOOL, 'job': job, 'cost': n, 'unit': 'antigravity-images',
        'canvas': list(canvas), 'seed': 0, 'palette': pens,
        'references': [{'upload': f'{sha12(r)}: {lab}', 'usage': lab, 'note': os.path.basename(r)} for r, lab in zip(refs, labels)],
        'prompt': prompt, 'candidates': n, 'kept': [], 'note': note,
    }


def conversation_id(stream_text):
    for line in stream_text.splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if isinstance(d, dict) and d.get('event') == 'init':
            return d.get('conversation_id', '')
    return ''


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--prompt', required=True, help='file holding the prompt, used verbatim')
    ap.add_argument('--ref', action='append', default=[], help='reference image, optionally IMAGE=label; up to 3, in order')
    ap.add_argument('--out', required=True)
    ap.add_argument('--name', required=True, help='file stem for the candidates')
    ap.add_argument('--candidates', type=int, default=2)
    ap.add_argument('--aspect', default='16:9')
    ap.add_argument('--agy', default=DEFAULT_AGY)
    ap.add_argument('--timeout', default='900s', help="agy's --print-timeout")
    ap.add_argument('--move', help='the move, for --ledger-entry')
    ap.add_argument('--pens', help="the fighter's json with a 'pens' list, for --ledger-entry")
    ap.add_argument('--ledger-entry', help='write the round as a ledger call here')
    ap.add_argument('--no-gridcheck', action='store_true')
    a = ap.parse_args(argv)

    if not 1 <= len(a.ref) <= MAX_REFS:
        ap.error(f'give 1 to {MAX_REFS} --ref images')
    if a.ledger_entry and not (a.move and a.pens):
        ap.error('--ledger-entry needs --move and --pens')
    refs, labels = [], []
    for r in a.ref:
        path, _, label = r.partition('=')
        path = os.path.abspath(path)
        if not os.path.isfile(path):
            ap.error(f'no such reference: {path}')
        refs.append(path)
        labels.append(label or os.path.basename(path))
    with open(a.prompt, encoding='utf-8') as fh:
        prompt = fh.read().strip()

    token = f'{a.name}_{secrets.token_hex(3)}'
    run = os.path.join(os.path.abspath(a.out), f'agy-run-{token}')
    os.makedirs(run)
    request = build_request(prompt, refs, a.aspect, a.candidates, token)
    with open(os.path.join(run, 'request.txt'), 'w', encoding='utf-8') as fh:
        fh.write(request)

    since = datetime.datetime.now().timestamp() - 5
    at = datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
    cmd = [a.agy, '-p', request, '--sandbox', '--dangerously-skip-permissions',
           '--output-format', 'stream-json', '--print-timeout', a.timeout]
    for d in sorted({os.path.dirname(r) for r in refs}):
        cmd += ['--add-dir', d]
    print(f'agy round {token}: {a.candidates} candidate(s), {len(refs)} reference(s)', flush=True)
    proc = subprocess.run(cmd, cwd=run, capture_output=True, text=True, encoding='utf-8', errors='replace')
    with open(os.path.join(run, 'stream.jsonl'), 'w', encoding='utf-8') as fh:
        fh.write(proc.stdout + proc.stderr)
    job = conversation_id(proc.stdout)
    if proc.returncode != 0:
        print(f'agy exited {proc.returncode}; see {run}/stream.jsonl', file=sys.stderr)
        return 1

    calls = calls_for(token, since=since)
    bad = check_calls(calls, prompt, refs, a.candidates)
    images = images_for(token, since=since)
    if len(images) != a.candidates:
        bad.append(f'{len(images)} images saved, expected {a.candidates}')
    for b in bad:
        print('FAIL', b, file=sys.stderr)

    kept = []
    for i, src in enumerate(images, 1):
        dst = os.path.join(os.path.abspath(a.out), f'{a.name}_c{i}{os.path.splitext(src)[1].lower()}')
        shutil.copy2(src, dst)
        kept.append(dst)
        print('saved', dst)
    print(f'{len(calls)} generate_image call(s), prompt verbatim: {all(c[1] == prompt for c in calls)}')

    if kept and not a.no_gridcheck:
        subprocess.run([sys.executable, os.path.join(HERE, 'gridcheck.py')] + kept)

    if a.ledger_entry and kept and not bad:
        from PIL import Image
        with Image.open(kept[0]) as im:
            canvas = im.size
        with open(a.pens, encoding='utf-8') as fh:
            pens = json.load(fh)['pens']
        entry = ledger_entry(at, a.move, job or token, len(calls), canvas, pens, refs, labels, prompt,
                             note=f'agy conversation {job}; image names {token}_c1..c{a.candidates}.')
        with open(a.ledger_entry, 'w', encoding='utf-8') as fh:
            json.dump(entry, fh, indent=2)
        print('ledger entry', a.ledger_entry)
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
