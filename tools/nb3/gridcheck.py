"""Flag Nano Banana figures that are not on the image's pixel grid.

Nano Banana 3 draws pixel art on a regular grid (5.25 screen pixels per art
pixel at 1K), and our recovery reads one colour per grid cell, fitted once for
the whole image. Now and then one figure in an image is drawn off that grid:
painted smooth, on a different pitch, or shifted by part of a cell. Recovered
with the image's grid, it comes out smeared, so it is worth catching before
the review page.

For each image this fits the whole-image grid, then fits each figure on its
own, and flags:
  - the image, when its grid is outside the expected pitch or uneven between
    x and y (the grid fit failed);
  - a figure, when its own grid is weak next to the image's best figure, has a
    different pitch, or sits on a different phase.

usage: python tools/nb3/gridcheck.py IMAGE... [--pitch 4.5 6.5] [--json]
Exit status 1 when anything is flagged.
"""
import argparse
import json
import sys

import numpy as np
from PIL import Image
from scipy import ndimage

STEP = 0.005


def fit(profile, lo, hi):
    """Best pitch for an edge profile: (coherence 0..1, pitch, boundary phase)."""
    ph = np.arange(len(profile))
    total = profile.sum()
    if total <= 0:
        return 0.0, float('nan'), 0.0
    best = None
    for p in np.arange(lo, hi, STEP):
        z = (profile * np.exp(2j * np.pi * ph / p)).sum()
        c = abs(z) / total
        if best is None or c > best[0]:
            best = (c, p, np.angle(z))
    c, p, a = best
    return float(c), float(p), float((a % (2 * np.pi)) * p / (2 * np.pi) + 0.5)


def profiles(im):
    return (np.abs(np.diff(im, axis=1)).sum(axis=(0, 2)),
            np.abs(np.diff(im, axis=0)).sum(axis=(1, 2)))


def phase_gap(a, b, pitch):
    d = (a - b) % pitch
    return float(min(d, pitch - d))


def figures(im, min_area):
    """Bounding boxes of the figures, left to right, on a flat background."""
    edge = np.concatenate([im[0], im[-1], im[:, 0], im[:, -1]])
    bg = np.median(edge, axis=0)
    fg = np.abs(im - bg).sum(2) > 40
    lab, n = ndimage.label(ndimage.binary_closing(fg, iterations=3))
    if n == 0:
        return []
    area = ndimage.sum(fg, lab, range(1, n + 1))
    boxes = [s for s, a in zip(ndimage.find_objects(lab), area) if a >= min_area]
    return sorted(boxes, key=lambda s: s[1].start)


def check(path, lo, hi, args):
    im = np.asarray(Image.open(path).convert('RGB')).astype(float)
    gx, gy = profiles(im)
    cx, px, bx = fit(gx, lo, hi)
    cy, py, by = fit(gy, lo, hi)
    out = {'image': path, 'pitch': [round(px, 3), round(py, 3)],
           'coherence': [round(cx, 3), round(cy, 3)], 'flags': [], 'figures': []}
    edge = STEP * 2
    if (px < lo + edge or px > hi - edge or py < lo + edge or py > hi - edge
            or abs(px - py) > args.max_xy):
        out['flags'].append('image grid fit failed (pitch %.3f x %.3f)' % (px, py))
    figs = []
    for s in figures(im, args.min_area):
        sub = im[s]
        fx, fy = profiles(sub)
        fcx, fpx, fbx = fit(fx, lo, hi)
        fcy, fpy, fby = fit(fy, lo, hi)
        figs.append(dict(x=[s[1].start, s[1].stop], y=[s[0].start, s[0].stop],
                         pitch=[round(fpx, 3), round(fpy, 3)],
                         coherence=[round(fcx, 3), round(fcy, 3)],
                         phase_gap=[round(phase_gap(fbx + s[1].start, bx, px), 2),
                                    round(phase_gap(fby + s[0].start, by, py), 2)]))
    if figs:
        best = max(min(f['coherence']) for f in figs)
        for i, f in enumerate(figs):
            why = []
            if min(f['coherence']) < args.weak * best:
                why.append('weak grid (%.2f against the best figure\'s %.2f)' % (min(f['coherence']), best))
            if max(abs(f['pitch'][0] - px), abs(f['pitch'][1] - py)) > args.max_pitch_gap:
                why.append('own pitch %.3f x %.3f' % tuple(f['pitch']))
            if max(f['phase_gap']) > args.max_phase:
                why.append('shifted %.2f x %.2f px off the image grid' % tuple(f['phase_gap']))
            f['flags'] = why
            if why:
                out['flags'].append('figure %d (x %d-%d): %s' % (i + 1, f['x'][0], f['x'][1], '; '.join(why)))
    out['figures'] = figs
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('images', nargs='+')
    ap.add_argument('--pitch', nargs=2, type=float, default=[4.5, 6.5], metavar=('MIN', 'MAX'))
    ap.add_argument('--min-area', type=int, default=3000, help='smallest figure, in screen pixels')
    ap.add_argument('--weak', type=float, default=0.6, help='flag a figure whose coherence is below this share of the best figure\'s')
    ap.add_argument('--max-pitch-gap', type=float, default=0.06)
    ap.add_argument('--max-phase', type=float, default=1.0, help='screen pixels')
    ap.add_argument('--max-xy', type=float, default=0.05, help='largest x/y pitch difference for the image')
    ap.add_argument('--json', action='store_true')
    args = ap.parse_args()
    results = [check(p, *args.pitch, args) for p in args.images]
    if args.json:
        json.dump(results, sys.stdout, indent=1)
        print()
    else:
        for r in results:
            mark = 'FLAG' if r['flags'] else 'ok  '
            print('%s %s  pitch %.3f x %.3f, %d figures' % (mark, r['image'], *r['pitch'], len(r['figures'])))
            for f in r['flags']:
                print('       ' + f)
    sys.exit(1 if any(r['flags'] for r in results) else 0)


if __name__ == '__main__':
    main()
