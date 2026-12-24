"""Compares two runs of a pass file by file (SHA-256 of the bytes): per file kind, how many are byte-identical,
differ, or exist in one run only, then every differing and one-sided path. A PNG whose bytes differ is decoded
(GdkPixbuf) and counted as "pixels identical" when only its metadata differs (the shell's screenshots carry their
creation time). Logs and text dumps that hold times are listed with the rest: whether they should match is the
reader's call. usage: compare.py RUN1 RUN2"""
import hashlib, os, sys
from collections import defaultdict
import gi
gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf


def same_pixels(p1, p2):
    try:
        a, b = GdkPixbuf.Pixbuf.new_from_file(p1), GdkPixbuf.Pixbuf.new_from_file(p2)
    except Exception:
        return False
    return (a.get_width(), a.get_height(), a.get_n_channels()) == (b.get_width(), b.get_height(), b.get_n_channels()) \
        and a.get_pixels() == b.get_pixels()


def manifest(root):
    m = {}
    for d, _, files in os.walk(root):
        for f in files:
            p = os.path.join(d, f)
            m[os.path.relpath(p, root)] = hashlib.sha256(open(p, 'rb').read()).hexdigest()
    return m


a, b = manifest(sys.argv[1]), manifest(sys.argv[2])
kinds = defaultdict(lambda: [0, 0, 0, 0, 0])
differ, one = [], []
for p in sorted(set(a) | set(b)):
    k = os.path.basename(p).split('.', 1)[1] if '.' in os.path.basename(p) else '(none)'
    if p in a and p in b:
        if a[p] == b[p]:
            kinds[k][0] += 1
        elif p.endswith('.png') and same_pixels(os.path.join(sys.argv[1], p), os.path.join(sys.argv[2], p)):
            kinds[k][4] += 1
        else:
            kinds[k][1] += 1; differ.append(p)
    elif p in a:
        kinds[k][2] += 1; one.append('run 1 only: ' + p)
    else:
        kinds[k][3] += 1; one.append('run 2 only: ' + p)
print('%-24s %9s %7s %10s %10s %16s' % ('kind', 'identical', 'differ', 'run1 only', 'run2 only', 'pixels identical'))
for k in sorted(kinds):
    print('%-24s %9d %7d %10d %10d %16d' % ((k,) + tuple(kinds[k])))
print('total: %d identical, %d pixels identical (PNG metadata differs), %d differ, %d one-sided' % (
    sum(v[0] for v in kinds.values()), sum(v[4] for v in kinds.values()), len(differ), len(one)))
for p in differ:
    print('differs: ' + p)
for p in one:
    print(p)
