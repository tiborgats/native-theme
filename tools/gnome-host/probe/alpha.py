"""Analysis, no measurement: a surface's alpha and colour as composited, from the shell's two screenshots of the same
stage area over a solid white and a solid black desktop (frame.py, tooltip.py). Per pixel and channel, over black
the screen holds c * a and over white c * a + 255 * (1 - a), so a = 1 - (white - black) / 255 and the colour is
black / a. Prints the box of fully opaque pixels, the shadow's reach past it on each side along the box's middle
lines with each pixel's alpha and colour, and, for the box's top-left and bottom-left corners, the first pixel
of each row at alpha 0.5 or more (the corner's rounding as composited).

usage: alpha.py ON_WHITE.png ON_BLACK.png
       alpha.py DIR      (every <base>.on_white.png under DIR with its <base>.on_black.png)
"""
import os, sys
import gi
gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf


def load(path):
    p = GdkPixbuf.Pixbuf.new_from_file(path)
    return p.get_width(), p.get_height(), p.get_rowstride(), p.get_n_channels(), p.get_pixels()


def analyse(white, black):
    ww, wh, ws, wn, wp = load(white)
    bw, bh, bs, bn, bp = load(black)
    if (ww, wh) != (bw, bh):
        print('sizes differ: %dx%d and %dx%d' % (ww, wh, bw, bh))
        return
    W, H = ww, wh

    def px(x, y):
        i, j = y * ws + x * wn, y * bs + x * bn
        w = (wp[i], wp[i + 1], wp[i + 2])
        b = (bp[j], bp[j + 1], bp[j + 2])
        a = 1.0 - sum(w[k] - b[k] for k in range(3)) / (3 * 255.0)
        a = max(0.0, min(1.0, a))
        c = tuple(round(b[k] / a) if a > 0 else 0 for k in range(3))
        return a, c, w, b

    def fmt(x, y):
        a, c, w, b = px(x, y)
        return '%.4f #%02x%02x%02x' % (a, min(255, c[0]), min(255, c[1]), min(255, c[2]))

    opaque = [(x, y) for y in range(H) for x in range(W) if px(x, y)[0] >= 0.999]
    print('size %dx%d' % (W, H))
    if not opaque:
        print('no opaque pixel')
        return
    x0 = min(p[0] for p in opaque); x1 = max(p[0] for p in opaque)
    y0 = min(p[1] for p in opaque); y1 = max(p[1] for p in opaque)
    print('opaque box x %d..%d y %d..%d (%dx%d)' % (x0, x1, y0, y1, x1 - x0 + 1, y1 - y0 + 1))
    my, mx = (y0 + y1) // 2, (x0 + x1) // 2
    for side, pts in (('left', [(x, my) for x in range(x0 - 1, -1, -1)]),
                      ('right', [(x, my) for x in range(x1 + 1, W)]),
                      ('top', [(mx, y) for y in range(y0 - 1, -1, -1)]),
                      ('bottom', [(mx, y) for y in range(y1 + 1, H)])):
        reach = 0
        for i, (x, y) in enumerate(pts):
            if px(x, y)[0] > 0.5 / 255:
                reach = i + 1
        print('%s: alpha above 0.5/255 for %d px past the box' % (side, reach))
        print('   ' + ' | '.join('%d: %s' % (i + 1, fmt(x, y)) for i, (x, y) in enumerate(pts[:max(reach, 1) + 2])))
    for name, rows in (('top-left', range(y0, min(y1, y0 + 24) + 1)), ('bottom-left', range(y1, max(y0, y1 - 24) - 1, -1))):
        firsts = []
        for y in rows:
            first = next((x for x in range(0, W) if px(x, y)[0] >= 0.5), None)
            firsts.append('%d' % (first - x0) if first is not None else '-')
        print('%s corner: per row from the box edge, the first pixel at alpha >= 0.5, from the box\'s left: %s' % (
            name, ' '.join(firsts)))


if len(sys.argv) == 2 and os.path.isdir(sys.argv[1]):
    for d, _, files in sorted(os.walk(sys.argv[1])):
        for f in sorted(files):
            if f.endswith('.on_white.png'):
                b = os.path.join(d, f[:-len('.on_white.png')] + '.on_black.png')
                if os.path.exists(b):
                    print('=' * 20, os.path.join(d, f[:-len('.on_white.png')]))
                    analyse(os.path.join(d, f), b)
else:
    analyse(sys.argv[1], sys.argv[2])
