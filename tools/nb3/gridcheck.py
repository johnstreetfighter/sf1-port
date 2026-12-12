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

With --refit DIR, each flagged figure is also recovered on its own grid and
saved there, which often saves a new image: the smearing comes from fitting
one grid to the whole image. If the figure's own pixel size differs from the
image's, its size is called out, since it was drawn at another scale. A re-fit
is cut by the figure's box, so it can hold the edge of a neighbouring figure
(a boot, a fist): trim it before packing.

usage: python tools/nb3/gridcheck.py IMAGE... [--pitch 4.5 6.5] [--refit DIR] [--json]
Exit status 1 when anything is flagged.
"""
import argparse
import json
import os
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


def refit(sub, pitch_x, phase_x, pitch_y, phase_y, out_path):
    """Recover one figure on its own grid: one colour per cell (the median of
    the 3x3 screen pixels at its centre), the flat background keyed out, and
    small enclosed holes filled back in (keying by colour also cuts grey
    shading inside gloves and boots). Colours are left as drawn: `sf-art pack`
    maps them to the fighter's pens. Returns the figure's size in art pixels."""
    cx = np.arange(phase_x + pitch_x / 2 - pitch_x * int(phase_x / pitch_x + 1), sub.shape[1], pitch_x)
    cx = cx[(cx >= 1) & (cx < sub.shape[1] - 1)]
    cy = np.arange(phase_y + pitch_y / 2 - pitch_y * int(phase_y / pitch_y + 1), sub.shape[0], pitch_y)
    cy = cy[(cy >= 1) & (cy < sub.shape[0] - 1)]
    g = np.zeros((len(cy), len(cx), 3))
    for j, y in enumerate(cy):
        for i, x in enumerate(cx):
            yy, xx = int(round(y)), int(round(x))
            g[j, i] = np.median(sub[yy - 1:yy + 2, xx - 1:xx + 2].reshape(-1, 3), axis=0)
    bg = np.median(np.concatenate([g[0], g[-1], g[:, 0], g[:, -1]]), axis=0)
    fg = np.abs(g - bg).sum(2) > 40
    holes = ndimage.binary_fill_holes(fg) & ~fg
    lab, n = ndimage.label(holes)
    if n:
        size = ndimage.sum(holes, lab, range(1, n + 1))
        fg |= np.isin(lab, [k + 1 for k, v in enumerate(size) if v <= 40])
    rgba = np.dstack([g.clip(0, 255).astype(np.uint8), (fg * 255).astype(np.uint8)])
    img = Image.fromarray(rgba, 'RGBA')
    box = img.getbbox()
    if box:
        img = img.crop(box)
    img.save(out_path)
    return img.size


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
        # a margin of background around the figure, so a re-fit can key it out
        pad = 12
        s = (slice(max(s[0].start - pad, 0), min(s[0].stop + pad, im.shape[0])),
             slice(max(s[1].start - pad, 0), min(s[1].stop + pad, im.shape[1])))
        sub = im[s]
        fx, fy = profiles(sub)
        fcx, fpx, fbx = fit(fx, lo, hi)
        fcy, fpy, fby = fit(fy, lo, hi)
        figs.append(dict(x=[s[1].start, s[1].stop], y=[s[0].start, s[0].stop],
                         pitch=[round(fpx, 3), round(fpy, 3)],
                         coherence=[round(fcx, 3), round(fcy, 3)],
                         phase_gap=[round(phase_gap(fbx + s[1].start, bx, px), 2),
                                    round(phase_gap(fby + s[0].start, by, py), 2)],
                         _fit=(fpx, fbx, fpy, fby), _slice=s))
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
            if why and args.refit:
                # On its own grid, before paying for a new image. A figure whose own
                # pitch differs was drawn at another pixel size, so its re-fit size
                # will not match the fighter's other frames: say so.
                fpx, fbx, fpy, fby = f['_fit']
                stem = os.path.splitext(os.path.basename(path))[0]
                dest = os.path.join(args.refit, '%s_fig%d_refit.png' % (stem, i + 1))
                w, h = refit(im[f['_slice']], fpx, fbx, fpy, fby, dest)
                f['refit'] = dict(path=dest, size=[w, h])
                image_w, image_h = w * fpx / px, h * fpy / py
                if abs(image_w - w) > args.max_size_gap * w or abs(image_h - h) > args.max_size_gap * h:
                    why.append('re-fit is %dx%d px on its own grid but %dx%d at the image\'s pixel size: '
                               'drawn at another scale, check its size against his other frames'
                               % (w, h, round(image_w), round(image_h)))
                why.append('re-fitted on its own grid: %s (%dx%d)' % (dest, w, h))
            if why:
                out['flags'].append('figure %d (x %d-%d): %s' % (i + 1, f['x'][0], f['x'][1], '; '.join(why)))
    for f in figs:
        f.pop('_fit'); f.pop('_slice')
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
    ap.add_argument('--refit', metavar='DIR', help='re-fit each flagged figure on its own grid and save it here')
    ap.add_argument('--max-size-gap', type=float, default=0.03,
                    help='warn when a re-fit figure\'s width or height at its own pixel size and at the image\'s differ by more than this share')
    ap.add_argument('--json', action='store_true')
    args = ap.parse_args()
    if args.refit:
        os.makedirs(args.refit, exist_ok=True)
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
