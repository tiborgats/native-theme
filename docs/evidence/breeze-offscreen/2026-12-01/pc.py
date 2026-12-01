"""Shared helpers of the 2026-12-01 re-measurement (written for this run).

kcu_overlay() is a Python transcription of the project's own
native-theme/src/platform/kcu_overlay.rs (with q16/enter/read of kde_color_common.rs), single
precision via numpy.float32, used only for "computed" lines.
"""
import configparser
import os
import sys
from collections import Counter

import numpy as np

SCHEME = sys.argv[1] if len(sys.argv) > 1 else "?"
HERE = os.path.dirname(os.path.abspath(__file__))


def out(*a):
    print(f"[{SCHEME}]", *a, flush=True)


# ------------------------------------------------------------------ kcu_overlay (computed)
def q16(x):
    p = np.float32(x) * np.float32(65535.0)
    s = p + np.float32(0.5)
    return int(s)  # truncation, as `as u16` for these non-negative values


def div257(x):
    y = x + 128
    return (y - (y >> 8)) >> 8


def div65535(x):
    return (x + (x >> 16) + 0x8000) >> 16


def bytemul(x, k):
    p = x * k
    return (p + (p >> 8) + 128) >> 8


def kcu_overlay(under, over):
    """under, over: (r, g, b, a) floats in [0, 1] (straight alpha). Returns '#rrggbb'."""
    u = [q16(c) for c in under]
    v = [q16(c) for c in over]
    base = [div257(u[0]), div257(u[1]), div257(u[2])]
    va = v[3]
    if va == 0:
        px = base
    elif va == 65535:
        px = [div257(v[0]), div257(v[1]), div257(v[2])]
    else:
        sa = div257(va)
        keep = 255 - sa
        px = [div257(div65535(v[i] * va)) + bytemul(base[i], keep) for i in range(3)]
    return "#%02x%02x%02x" % tuple(px)


def hex_to_f(h, alpha=1.0):
    h = h.lstrip("#")
    r, g, b = (int(h[i:i + 2], 16) for i in (0, 2, 4))
    return (np.float32(r) / np.float32(255), np.float32(g) / np.float32(255), np.float32(b) / np.float32(255), np.float32(alpha))


def ov(under_hex, over_hex, alpha):
    """kcu_overlay of over_hex at straight alpha `alpha` on opaque under_hex."""
    return kcu_overlay(hex_to_f(under_hex), hex_to_f(over_hex, alpha))


def flt_over(under_hex, over_hex, alpha):
    """Plain floating-point source-over, rounded (computed)."""
    u = [int(under_hex.lstrip('#')[i:i + 2], 16) for i in (0, 2, 4)]
    o = [int(over_hex.lstrip('#')[i:i + 2], 16) for i in (0, 2, 4)]
    return "#%02x%02x%02x" % tuple(round(alpha * o[i] + (1 - alpha) * u[i]) for i in range(3))


def rgb_of(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def lsb(a, b):
    ra, rb = rgb_of(a), rgb_of(b)
    return max(abs(ra[i] - rb[i]) for i in range(3))


def solve_alpha(core, bg, fg, min_span=30):
    """Per-channel alpha with core = a*fg + (1-a)*bg, channels with |fg-bg| >= min_span."""
    c, b, f = rgb_of(core), rgb_of(bg), rgb_of(fg)
    res = []
    for i in range(3):
        span = f[i] - b[i]
        if abs(span) >= min_span:
            res.append((c[i] - b[i]) / span)
    return res


# ------------------------------------------------------------------ Qt helpers
def qt_imports():
    from PySide6.QtCore import QEventLoop, QTimer
    return QEventLoop, QTimer


def wait(ms):
    QEventLoop, QTimer = qt_imports()
    loop = QEventLoop()
    QTimer.singleShot(ms, loop.quit)
    loop.exec()


def hexc(c):
    from PySide6.QtGui import QColor
    return c.name(QColor.NameFormat.HexArgb) if c.alpha() < 255 else c.name()


def px(img, x, y):
    if 0 <= x < img.width() and 0 <= y < img.height():
        return hexc(img.pixelColor(x, y))
    return "outside"


def header(app):
    import PySide6
    from PySide6.QtCore import qVersion
    st = app.style()
    out("platform", app.platformName(), "| style", st.objectName(), st.metaObject().className(),
        "| Qt", qVersion(), "| PySide6", PySide6.__version__)
    scr = app.primaryScreen()
    out("screen logicalDPI", scr.logicalDotsPerInch(), "dpr", scr.devicePixelRatio())
    out("XDG_CONFIG_HOME", os.environ.get("XDG_CONFIG_HOME"))


def cfg():
    cp = configparser.ConfigParser(interpolation=None, strict=False)
    cp.optionxform = str
    cp.read(os.path.join(os.environ["XDG_CONFIG_HOME"], "kdeglobals"))
    return cp


def cfg_hex(cp, group, key):
    r, g, b = (int(v) for v in cp[group][key].split(",")[:3])
    return "#%02x%02x%02x" % (r, g, b)


def palette_dump(pal, tag="palette"):
    from PySide6.QtGui import QPalette
    roles = ["Window", "WindowText", "Base", "Text", "Button", "ButtonText", "Highlight", "HighlightedText",
             "PlaceholderText", "BrightText", "Light", "Mid", "Dark"]
    groups = [("Active", QPalette.Active), ("Inactive", QPalette.Inactive), ("Disabled", QPalette.Disabled)]
    for gname, g in groups:
        out(f"{tag} {gname}: " + " ".join(f"{r}={hexc(pal.color(g, getattr(QPalette, r)))}" for r in roles))


def core_colour(img, rect, bg_hex, frac=0.85, min_count=1):
    """Glyph-core colour inside rect: among pixels whose distance from bg is at least frac of the
    largest distance, the most frequent colour. Returns (colour, count, far colour, top list)."""
    bg = rgb_of(bg_hex)
    pts = []
    for y in range(rect.top(), rect.bottom() + 1):
        for x in range(rect.left(), rect.right() + 1):
            if 0 <= x < img.width() and 0 <= y < img.height():
                c = img.pixelColor(x, y)
                d = max(abs(c.red() - bg[0]), abs(c.green() - bg[1]), abs(c.blue() - bg[2]))
                pts.append((d, hexc(c)))
    if not pts:
        return None
    dmax = max(p[0] for p in pts)
    if dmax == 0:
        return None
    strong = Counter(p[1] for p in pts if p[0] >= frac * dmax)
    top = strong.most_common(5)
    return top[0][0], top[0][1], dmax, top


def ink_columns(img, rect, bg_hex, thresh=40):
    bg = rgb_of(bg_hex)
    cols = set()
    rows = set()
    for y in range(rect.top(), rect.bottom() + 1):
        for x in range(rect.left(), rect.right() + 1):
            if 0 <= x < img.width() and 0 <= y < img.height():
                c = img.pixelColor(x, y)
                if max(abs(c.red() - bg[0]), abs(c.green() - bg[1]), abs(c.blue() - bg[2])) > thresh:
                    cols.add(x)
                    rows.add(y)
    return sorted(cols), sorted(rows)


def runs(cols, gap=1):
    rs = []
    for c in cols:
        if rs and c - rs[-1][1] <= gap:
            rs[-1][1] = c
        else:
            rs.append([c, c])
    return rs
