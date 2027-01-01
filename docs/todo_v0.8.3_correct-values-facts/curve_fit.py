#!/usr/bin/env python3
"""Circle or Apple's continuous curve, per macOS part (the rows C8.. of ../curve-fit.md).

    python3 curve_fit.py <facts folder> <captures' runs folder> [part ...]  > curve_fit.out

The facts folder holds fits.md, fit_corner.py (the curve, C1) and fits/coverage.py (exact covered parts); the runs folder is
platform-measure/macos/runs. A radius is in points, an rms and a greatest difference (gr) in 8-bit levels, `of N` the step
between ground and fill they are to be read against. `n`: the pixels compared.

Models. plain: the covered part of each pixel. 2nd pass: an opaque fill drawn twice, the second time at the share `a` (C3's
several passes). Softenings of the window server's 1x pictures: blur (a Gaussian, sigma in px), ramp (covered by the distance
to the outline, its width in px), edge (1 - (1 - covered)^(1/k)). `pill` in tool(): the circle on the short side, the curve on
the long one."""
import sys, io, contextlib
from multiprocessing import Pool
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
from scipy.optimize import least_squares
FACTS, RUNS = sys.argv[1], sys.argv[2].rstrip('/') + '/'
sys.dont_write_bytecode = True
sys.path[:0] = [FACTS, FACTS + '/fits']
import fit_corner as F
from coverage import coverage

READS = {'26': '52070988181/os-probe-macos-26-reads/reads/controls/', '27': '53051111562/os-probe-xcode-27-reads/reads/controls/'}
PROBE = {'26': '52053201519/os-probe-macos-26-probe/renders/', '27': '53051111562/os-probe-xcode-27-probe/renders/'}
CTRL = {'26': '52070988181/os-probe-macos-26-controls/button-pass-controls/', '27': '53051111562/os-probe-xcode-27-controls/button-pass-controls/'}
MENUS = {'26': '52070988181/os-probe-macos-26-menus/menus/', '27': '53051111562/os-probe-xcode-27-menus/menus/'}
EVENTS = {'26': '52070988181/os-probe-macos-26-events/button-pass-events/', '27': '53051111562/os-probe-xcode-27-events/button-pass-events/'}
APPS = ('aqua', 'darkAqua'); BOTH = ('circle', 'curve')

def load(p): return np.asarray(Image.open(RUNS + p).convert('RGBA')).astype(float)
def pre(a): return np.concatenate([a[..., :3] * a[..., 3:] / 255, a[..., 3:]], -1)

def outline(r, hx, hy, k):
    """a quarter from (0, side) to (side, 0), px; the curve's start is cut at the sides' middles (C1)"""
    if k == 'circle': return F.circle() * min(r, hx, hy)
    if k == 'curve': return F.path(hx / r, hy / r) * r
    a, b = F.circle(), F.path(hx / r, 9)
    return np.concatenate([a[a[:, 0] < a[:, 1]], b[b[:, 0] >= b[:, 1]]]) * r

class Corners:
    """the corners of a box, each turned to be the top left one; xx, yy: pixels from the box's corner"""
    def __init__(s, a, box, r0, which='tl tr bl br', band=None, pad=3, keep=None):
        x0, y0, x1, y1 = map(int, box); s.hx, s.hy, s.pad = (x1 - x0) / 2, (y1 - y0) / 2, pad
        reach = int(np.ceil(1.7 * r0 + 4)); nx, ny = int(min(reach, s.hx)) + pad, int(min(reach, s.hy)) + pad
        o = []
        for c in which.split():
            X = x0 - pad + np.arange(nx) if c[1] == 'l' else x1 - 1 + pad - np.arange(nx)
            Y = y0 - pad + np.arange(ny) if c[0] == 't' else y1 - 1 + pad - np.arange(ny)
            q = np.full((ny, nx) + a.shape[2:], np.nan); iy, ix = (Y >= 0) & (Y < a.shape[0]), (X >= 0) & (X < a.shape[1])
            q[np.ix_(iy, ix)] = a[np.ix_(Y[iy], X[ix])]; o.append(q)
        s.o, s.nx, s.ny = np.stack(o), nx, ny
        s.yy, s.xx = np.mgrid[:ny, :nx] - pad
        m = np.minimum(s.xx, s.yy); s.m = (m + .5 < (.35 * r0 + 3 if band is None else band)) & (m >= -pad if pad < 3 else m >= -1)
        if keep is not None: s.m = s.m & keep(s.xx, s.yy)
        s.which = which
    def cov(s, r, k, grow=0.):
        r = max(r, .05); hx, hy = s.hx + grow, s.hy + grow; p = outline(r, hx, hy, k)
        pts = np.concatenate([p, [[max(hx, p[:, 0].max()), 0]], [[hx + 5, 0]], [[hx + 5, hy + 5]], [[0, hy + 5]], [[0, max(hy, p[:, 1].max())]]])
        return coverage(pts + s.pad - grow, s.nx, s.ny)
    def dist(s, r, k, grow=0.):
        """the signed distance of each pixel's middle from the outline, outside positive"""
        r = max(r, .05); q = outline(r, s.hx + grow, s.hy + grow, k); x, y = s.xx + .5 + grow, s.yy + .5 + grow
        a, d = q[:-1], np.diff(q, axis=0); P = np.stack([x, y], -1)[:, :, None]
        t = np.clip(((P - a) * d).sum(-1) / np.maximum((d * d).sum(-1), 1e-12), 0, 1)
        D = np.sqrt((((a + t[..., None] * d) - P) ** 2).sum(-1)).min(-1); inbox = (x > 0) & (y > 0)
        v = np.where(inbox & (s.cov(r, k, grow) >= .5), -D, D)
        return np.where((x > q[:, 0].max()) | (y > q[:, 1].max()), np.where(inbox, -9, 9), v)
    def fit(s, draw, p0, lo, hi, keep=None):
        M = np.broadcast_to(s.m if keep is None else s.m & keep, s.o.shape) & ~np.isnan(s.o)
        z = least_squares(lambda p: np.nan_to_num(draw(p)[None] - s.o)[M], p0, diff_step=1e-3, bounds=(lo, hi), x_scale=np.maximum(np.abs(p0), .1))
        return z.x, np.sqrt(np.mean(z.fun ** 2)), np.abs(z.fun).max(), int(M.sum())
    def alike(s): return np.nanmax(np.ptp(s.o, 0)[s.m]) if len(s.o) > 1 else 0

def softened(c, r, k, soft, w, grow=0.):
    if soft == 'ramp': return np.clip(.5 - c.dist(r, k, grow) / w, 0, 1)
    v = c.cov(r, k, grow)
    return v if soft == 'plain' else gaussian_filter(v, w, mode='nearest') if soft == 'blur' else 1 - np.clip(1 - v, 0, 1) ** (1 / w)
def top(c, k, r0): return min(c.hx, c.hy) + 1e-3 if k != 'curve' else 2.5 * r0
def start(c, k, r0): return min(r0, top(c, k, r0) - .01)
W0 = {'blur': (.3, .02, 2), 'ramp': (1.2, .5, 3), 'edge': (1.2, .3, 4)}

def flat(tag, a, box, r0, l0, l1, scale=1, two=False, softs=('plain',), kinds=BOTH, free=False, grow=0., **kw):
    """one channel, a flat fill l1 over a flat ground l0"""
    c = Corners(a, box, r0, **kw); r0 = float(r0)
    print(f'{tag} {tuple(box)} [{c.which}] {l0:.0f} to {l1:.0f}; corners alike to {c.alike():.0f}')
    for k in kinds:
        t = []
        for s in softs:
            w0, wl, wh = W0.get(s, (0, 0, 0)); p0, lo, hi = [start(c, k, r0)], [.3], [top(c, k, r0)]
            if s != 'plain': p0, lo, hi = p0 + [w0], lo + [wl], hi + [wh]
            if free: p0, lo, hi = p0 + [l1], lo + [0], hi + [400]
            x, e, g, n = c.fit(lambda p: l0 + ((p[-1] if free else l1) - l0) * softened(c, p[0], k, s, p[1] if s != 'plain' else 0), p0, lo, hi)
            t.append(f'{s} r {x[0] / scale:.3f}' + (f' ({x[1]:.2f})' if s != 'plain' else '') + f' rms {e:.2f} gr {g:.1f}' + (f' of {x[-1] - l0:.0f}' if free else ''))
        if two:
            def d(p): v = c.cov(p[0], k); return l0 + (l1 - l0) * (1 - (1 - v) * (1 - p[1] * v))
            x, e, g, n = c.fit(d, [start(c, k, r0), .7], [.3, 0], [top(c, k, r0), 1])
            t.append(f'2nd pass r {x[0] / scale:.3f} (a {x[1]:.2f}) rms {e:.2f} gr {g:.1f}')
        print(f'    {k:6} ' + '; '.join(t) + f'; n {n}')

def lined(tag, L, box, r0, scale=1, line=1, softs=('plain', 'blur', 'ramp'), lev=None, kinds=BOTH, **kw):
    """a body with a line `line` px wide just inside its edge, over nothing; both levels free (lev: their start)"""
    c = Corners(L, box, r0, **kw); b, l = lev or (np.median(c.o[:, c.pad + 3, -4:]), np.median(c.o[:, c.pad, -3:]))
    print(f'{tag} {tuple(box)} [{c.which}] body {b:.0f} line {l:.0f}; corners alike to {c.alike():.0f}')
    for k in kinds:
        t = []
        for s in softs:
            w0, wl, wh = W0.get(s, (.5, .1, 1))
            def d(p): o = softened(c, p[0], k, s, p[1]); i = softened(c, max(p[0] - line, .05), k, s, p[1], -line); return p[2] * o + (p[3] - p[2]) * np.clip(o - i, 0, 1)
            x, e, g, n = c.fit(d, [start(c, k, r0), w0, b, l], [.3, wl, 0, 0], [top(c, k, r0), wh, 400, 400])
            t.append(f'{s} r {x[0] / scale:.3f}' + (f' ({x[1]:.2f})' if s != 'plain' else '') + f' rms {e:.2f} gr {g:.1f} (body {x[2]:.0f} line {x[3]:.0f})')
        print(f'    {k:6} ' + '; '.join(t) + f'; n {n}')

def layer(tag, a, box, r0, chan, fill=None, softs=('plain', 'blur', 'ramp', 'edge'), **kw):
    """one fill over a ground that may change along the box: the ground is read 2 px outside, the fill at the crop's far end; the
    covered part by projection on fill - ground over the channels `chan`, in levels of the strongest"""
    c = Corners(pre(a), box, r0, **kw); T, S = [], []; i = ['RGBA'.index(x) for x in chan]; p = c.pad
    for o in c.o[..., i]:
        f = np.median(o[p + 2:p + 5, -3:].reshape(-1, len(i)), 0) if fill is None else np.asarray(fill, float)[i]
        g = np.where((c.xx >= c.yy)[..., None], o[p - 2][None], o[:, p - 2][:, None]); d = f - g
        T.append(((o - g) * d).sum(-1) / ((d * d).sum(-1) + 1e-9)); S.append(np.abs(d).max())
    step = min(S); v = np.stack(T) * step; c.o = v
    print(f'{tag} {tuple(box)} [{c.which}] channel {chan}, step {step:.0f}; corners alike to {c.alike():.0f}')
    for k in BOTH:
        t = []
        for s in softs:
            w0, wl, wh = W0.get(s, (.5, .1, 1))
            x, e, g, n = c.fit(lambda q: step * softened(c, q[0], k, s, q[1]), [start(c, k, r0), w0], [.3, wl], [top(c, k, r0), wh])
            t.append(f'{s} r {x[0]:.2f}' + (f' ({x[1]:.2f})' if s != 'plain' else '') + f' rms {e:.2f} gr {g:.1f}')
        print(f'    {k:6} ' + '; '.join(t) + f'; n {n}')

def extent(m): ys, xs = np.where(m); return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1

# ---- the parts
def push(v):
    for app in APPS:
        a = np.minimum(load(READS[v] + f'{app}-regular-push-2x.png')[..., 3], 20)
        flat(f'{v} {app} push button, 2x (validation, C1)', a, (16, 16, 146, 64), 12, 0, 20, scale=2)
        for k in BOTH:
            c = Corners(a, (16, 16, 146, 64), 12); e = (20 * c.cov(12, k) - c.o)[:, c.m]; print(f'    {k:6} at 6: rms {np.sqrt(np.mean(e ** 2)):.2f} gr {np.abs(e).max():.2f}')
def line_and_fill(tag, a, r, keep=None):
    """a field: an opaque fill with a line of 2 px (1 pt) round it, at 2x; the line's outer edge alone, then both"""
    b = extent(a >= 200); x = (b[0] + b[2]) // 2; f, l = np.median(a[b[1] + 1:b[1] + 4, x - 12:x + 12]) / 255, a[b[1] - 1, x] / 255
    c = Corners(a, b, r); c.m = np.minimum(c.xx, c.yy) + .5 < .35 * r + 3
    if keep is not None: c.m = c.m & keep(c.xx, c.yy)
    print(f'{tag} {b} line {l * 255:.0f} fill {f * 255:.0f}; corners alike to {c.alike():.0f}')
    for k in BOTH:
        t, t2 = (top(c, k, r) - .01, c.hy + 2) if k == 'circle' else (2 * r, 2 * r + 4)
        o = c.fit(lambda p: l * 255 * c.cov(p[0], k, 2), [min(r + 2, t2) - .01], [1], [t2], keep=c.cov(r * .8, k) == 0)
        def d(p): v1 = c.cov(p[0], k); fl = f * (1 - (1 - v1) * (1 - p[2] * v1)); return 255 * (1 - (1 - l * np.clip(c.cov(p[1], k, 2) - v1, 0, 1)) * (1 - fl))
        x, e, g, n = c.fit(d, [min(r, t) - .01, min(r + 2, t2) - .01, .7], [1, 1, 0], [t, t2, 1])
        print(f'    {k:6} the line\'s outer edge r {o[0][0] / 2:.3f} rms {o[1]:.2f} gr {o[2]:.1f} (n {o[3]}); fill and line r {x[0] / 2:.3f}, line {x[1] / 2:.3f}, 2nd pass a {x[2]:.2f}: rms {e:.2f} gr {g:.1f}; n {n}')
def field(v, kind, size, r):
    for app in APPS: line_and_fill(f'{v} {app} {size} {kind}, 2x', load(READS[v] + f'{app}-{size}-{kind}-2x.png')[..., 3], r)
def segmented(v):
    E = {'26': dict(mini=80, small=96, regular=106, large=114), '27': dict(mini=84, small=100, regular=114, large=122)}[v]
    for s, r in (('mini', 8), ('small', 10), ('regular', 12), ('large', 28)):
        for app in APPS:
            a = load(READS[v] + f'{app}-{s}-segmented-2x.png')[..., 3]; b = extent(a > 0); t = f'{v} {app} {s} segmented, 2x:'
            flat(t + ' track', a, b, r, 0, 20, scale=2, which='tr br')
            flat(t + ' segment, outer corners', a, (b[0], b[1], E[s], b[3]), r, 0, 255, scale=2, two=True, which='tl bl')
            flat(t + ' segment, inner corners', a, (b[0], b[1], E[s], b[3]), r, 20, 255, scale=2, two=True, which='tr br', keep=lambda x, y: y >= 0)
def tab26():
    for app in APPS:
        a = load(CTRL['26'] + app + '/controls/normal-layer.png')[..., 3]
        flat(f'26 {app} selected tab, 1x, alpha', a, (510, 423, 561, 447), 6, 0, 255, two=True, which='tl bl', softs=('plain', 'edge'))
        flat(f'26 {app} selected segment, 1x, alpha (to compare)', a, (340, 190, 391, 214), 6, 0, 255, two=True, which='tl bl', softs=('plain', 'edge'))
        d = np.abs(a[423:447, 510:530] - a[190:214, 340:360]); print('    tab less segment, the first 20 columns:', int((d > 2).sum()), 'of', d.size, 'pixels differ by more than 2, by at most', int(d.max()))
def menu(v):
    for app in APPS: layer(f'{v} {app} menu row, 1x', load(MENUS[v] + app + '/plain_3-key-key-w0-layer.png'), (45, 69, 106, 93), 7, 'RGBA', band=4)
def lists(v):
    for app in APPS:
        for e in ('emphasized', 'unemphasized'):
            a = load(PROBE[v] + f'selection/{app}-{e}.png'); layer(f'{v} {app} list selection {e}, 1x', a, (30, 89, 910, 121), 8, 'G', fill=pre(a)[105, 38], band=3.5)
def rows26():
    for app in APPS:
        for n, x in (('table', 30), ('source_list', 250)):
            layer(f'26 {app} {n} row, 1x', load(CTRL['26'] + app + f'/controls/clicked-{n}_row-layer.png'), (x, 532, x + 180, 556), 8, 'G', which='tr br', band=3.5)
def box_stack(v):
    K = np.array([0, 24, 48, 63, 80, 96, 111, 124, 136])  # the alpha after 24 draws of k/255, k 0 to 8
    for app in APPS:
        for sc in (2, 1):
            a = np.abs(load(READS[v] + f'{app}-box-stack-{sc}x.png')[..., 3][..., None] - K).argmin(-1).astype(float); H, W = a.shape
            ys, xs = np.where(a[:, int(W * .75)] > 0)[0], np.where(a[H // 2] > 0)[0]; b = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
            flat(f'{v} {app} box, {sc}x, in alpha steps of 1/255', a, tuple(map(int, b)), 12 * sc, 0, 8, scale=sc, which='bl br')
            c = Corners(a, b, 12 * sc, which='bl br')
            for k in BOTH:
                x, *_ = c.fit(lambda p: 8 * c.cov(p[0], k), [12 * sc - .01], [1], [30 * sc]); q = np.abs(np.round(8 * c.cov(x[0], k)) - c.o)[:, c.m]
                print(f'    {k:6} rounded to whole steps: {int((q > 0).sum())} of {q.size} pixels off, by at most {q.max():.0f}')
def tooltip(v):
    for app in APPS: lined(f'{v} {app} tool tip, 1x over black', pre(load(EVENTS[v] + app + '/tool_tips/tip-long-layer.png'))[..., 1], (40, 40, 293, 142 if v == '26' else 144), 1 if v == '26' else 5, band=4, softs=('plain', 'blur', 'ramp', 'edge'))
def token(v):
    for app in APPS: layer(f'{v} {app} token, 1x', load(CTRL[v] + app + '/controls_more/normal-layer.png'), (190, 129, 254, 144), 4, 'R' if app == 'aqua' else 'G', band=3)
def tool(v):
    long, short = (lambda x, y: x >= y), (lambda x, y: x <= y); kinds = BOTH + ('pill',); d = CTRL[v]
    for app in APPS:
        n = load(d + app + '/controls_toolbar/normal-layer.png')[..., 3]
        for name, keep in (('whole', None), ('long side', long), ('short side', short)):
            if v == '26':
                k = load(d + app + '/controls_toolbar/clicked-toolbar_button-layer.png')[..., 3]; a = (k - n) / np.maximum(255 - n, 1) * 255
                flat(f'26 {app} tool button, the pressed tint alone, 1x, {name}', a, (835, 8, 892, 44), 18, 0, np.median(a[36:40, 856:870]), which='bl', band=6, kinds=kinds, softs=('plain', 'blur'), free=True, keep=keep)
            elif keep is not short:
                lined(f'27 {app} tool button, 1x, alpha, {name}', n, (827, 8, 892, 44), 18, which='bl', band=6, kinds=kinds, keep=(lambda x, y: (x >= y) & (y >= 0)) if keep else (lambda x, y: (x >= 0) & (y >= 0)))
def search(v):
    for app in APPS:  # the long side's half: a strip AppKit leaves at the two ends disturbs the other
        line_and_fill(f'{v} {app} search field, 2x, the long side\'s half', load(PROBE[v] + f'{app}/search_field-regular@2x.png')[..., 3], 24, lambda x, y: x >= y)
def bars(v):
    for app in APPS:
        a = load(PROBE[v] + f'{app}/slider-regular@2x.png')[..., 3]; b = extent(a > 0); xs, ys = np.where(a[32] > 0)[0], np.where(a[:, 320] > 0)[0]
        b = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
        flat(f'{v} {app} slider, 2x, filled end', a, b, 6, 0, a[32, 40], scale=2, which='tl bl'); flat(f'{v} {app} slider, 2x, empty end', a, b, 6, 0, a[32, 300], scale=2, which='tr br')
        a = load(PROBE[v] + f'{app}/progress_bar-regular@2x.png')[..., 3]; b = (16, 28, 336, 44)
        flat(f'{v} {app} progress bar, 2x, filled end', a, b, 8, 0, 255, scale=2, two=True, which='tl bl')
        lined(f'{v} {app} progress bar, 2x, empty end', a, b, 8, scale=2, which='tr br', softs=('plain',), lev=(a[36, 300], a[28, 300]))
def combo(v):
    for app in APPS: lined(f'{v} {app} open NSComboBox list, 1x over black', pre(load(MENUS[v] + app + '/combo_box-rest-open-w0-layer.png'))[..., 1], (40, 44, 207, 140), 12, which='bl', band=4, softs=('plain', 'blur', 'ramp', 'edge'), keep=lambda x, y: np.maximum(x, y) < 15)  # the list's text begins 16 px in
def capsules():
    for d in (11, 12, 16, 22, 24, 36, 48, 56):
        c = Corners(np.zeros((d, 400)), (0, 0, 400, d), d / 2); g = c.cov(d / 2, 'circle') - c.cov(d / 2, 'curve')
        print(f'pill {d} px high: circle less curve, the greatest covered part {np.abs(g).max():.3f}, sum per corner {g.sum():.2f} px')

JOBS = [(push, '26'), (push, '27')] + [(field, v, k, s, r) for v in READS for k in ('text_field', 'combobox') for s, r in (('regular', 12), ('mini', 8), ('small', 10), ('large', 14))]
JOBS += [(segmented, '26'), (segmented, '27'), (tab26,)] + [(f, v) for f in (menu, lists) for v in READS] + [(rows26,)]
JOBS += [(f, v) for f in (box_stack, tooltip, token, tool, search, bars, combo) for v in READS] + [(capsules,)]
def run(j):
    s = io.StringIO()
    with contextlib.redirect_stdout(s), np.errstate(all='ignore'):
        print('##', j[0].__name__, *j[1:]); j[0](*j[1:])
    return s.getvalue()
if __name__ == '__main__':
    jobs = [j for j in JOBS if not sys.argv[3:] or j[0].__name__ in sys.argv[3:]]
    with Pool(12) as p:
        for t in p.imap(run, jobs): print(t, end='', flush=True)
