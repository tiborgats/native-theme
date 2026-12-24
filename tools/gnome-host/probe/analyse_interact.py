"""Analysis of interact.py's logs (no measurement).

usage: analyse_interact.py LOG [LOG ...]  -> prints, per log, the derived timings and the plain events
Derived:
  tooltip: per move_onto, the ms to the first X window mapped after it (from the poller's xtree events)
  caret: the on, off and fade phases from the samples (colour alpha and opacity of the 1 px caret node), the time
         blinking stopped, the caret during typing
  focus: ms from Tab to focus_visible False
  motion: per case, the frame times at which the drawn nodes stopped changing, and the first frame that changed
"""
import sys, json, re


def parse(path):
    ev = []
    for line in open(path, errors='replace'):
        line = line.rstrip('\n')
        if not line or line.startswith(('(process', 'MESA', 'Note:', 'setting ', 'date ', 'versions', 'style ')):
            continue
        ev.append(line)
    return ev


def p3(l):
    m = re.match(r'^(\S+) (\S+) (\[.*\]) (\[[^\[\]]*\])$', l)
    return [m.group(1), m.group(2), m.group(3), m.group(4)]


def caret(ev, tag='caret_frame'):
    s = []
    for l in ev:
        if l.startswith(tag + ' '):
            p = l.split(' ', 2)
            t = float(p[1]); c = json.loads(p[2])
            if not c:
                s.append((t, None)); continue
            alpha = int(c[0][4][7:9], 16) / 255.0
            s.append((t, round(alpha * c[0][5], 3)))
    phases = []
    cur = None; start = None
    for t, v in s:
        st = 'none' if v is None else ('on' if v >= 0.795 else ('off' if v == 0 else 'fade'))
        if st != cur:
            if cur is not None:
                phases.append((cur, start, t))
            cur, start = st, t
    if cur is not None:
        phases.append((cur, start, s[-1][0]))
    return s, phases


def motion(ev):
    cases = {}
    for l in ev:
        if l.startswith('motion '):
            p = l.split(' ', 3)
            cases.setdefault(p[1], []).append((float(p[2]), p[3]))
    out = {}
    for k, fr in cases.items():
        before = [x for x in fr if x[0] < 0]
        after = [x for x in fr if x[0] >= 0]
        base = before[-1][1] if before else None
        final = after[-1][1] if after else None
        first_change = next((t for t, n in after if n != base), None)
        settled = None
        for t, n in after:
            if n == final:
                settled = t; break
        distinct = len(set(n for t, n in after))
        out[k] = {'frames_after': len(after), 'first_changed_frame_ms': first_change, 'final_reached_ms': settled,
                  'distinct_states': distinct, 'frame_times': [t for t, n in after][:40]}
    return out


for path in sys.argv[1:]:
    ev = parse(path)
    print('=' * 100)
    print(path)
    # tooltips
    moves = [(float(l.split()[-1]), l) for l in ev if l.startswith(('move_onto', 'move_off'))]
    xt = []
    for l in ev:
        if l.startswith('xtree '):
            p = l.split(' ', 2); xt.append((float(p[1]), json.loads(p[2])))
    for t, l in moves:
        nxt = [(tt, w) for tt, w in xt if tt >= t - 1]
        first = nxt[0] if nxt else None
        print('TOOLTIP %s -> next X change after %s ms: %s' % (l, round(first[0] - t, 1) if first else None, first[1] if first else None))
    for tag in ('caret_frame', 'caret_typing_frame'):
        s, ph = caret(ev, tag)
        if s:
            print('CARET %s: %d frames; phases (state, first frame ms, next phase first frame ms, length):' % (tag, len(s)))
            for st, a, b in ph:
                print('   %-5s %8.1f %8.1f %7.1f' % (st, a, b, b - a))
            if tag == 'caret_frame':
                fades = [(t, v) for t, v in s if v not in (None, 0) and v < 0.795]
                print('   fade frames (ms, alpha):', ' '.join('%.0f:%.3f' % x for x in fades[:60]))
    m = motion(ev)
    for k, v in m.items():
        print('MOTION', k, json.dumps(v))
    for l in ev:
        if l.startswith(('caret_frame', 'caret_typing_frame', 'caret_sample', 'xtree', 'motion ', 'ring_sample', 'overlay_bar', 'spin_hold', 'reveal ',
                         'caret_typing', 'caret_after', 'caret_readonly', 'caret_bidi', 'mnemonic_node')):
            continue
        print('EV', l[:400])
    # compact series
    rs = [l for l in ev if l.startswith('ring_sample')]
    if rs:
        last_true = None; first_false = None
        for l in rs:
            p = l.split(' ', 3)
            if p[2] == 'True':
                last_true = float(p[1])
            elif last_true is not None and first_false is None:
                first_false = float(p[1])
        print('FOCUS ring_sample: last visible sample %s ms, first hidden sample %s ms after Tab' % (last_true, first_false))
    ob = [l for l in ev if l.startswith('overlay_bar')]
    if ob:
        last = None
        for l in ob:
            p = l.split(' ', 3)
            if int(p[2]) > 0:
                last = (p[1], p[3][:120])
        print('OVERLAY last sample with the bar drawn:', last)
        fades = [(l.split(' ', 3)[1], l.split(' ', 3)[3][-12:]) for l in ob if not l.endswith('1.0]]') and int(l.split(' ', 3)[2]) > 0]
        print('OVERLAY samples with opacity below 1:', fades[:20])
    sh = [l.split()[1:] for l in ev if l.startswith('spin_hold')]
    if sh:
        print('SPIN hold (ms, value):', ' '.join('%s:%s' % (a, b) for a, b in sh))
    rv = [l.split()[1:] for l in ev if l.startswith('reveal ')]
    if rv:
        print('REVEAL (ms, adjustment):', ' '.join('%s:%s' % (a, b) for a, b in rv))
    for tag in ('caret_typing', 'caret_after_typing', 'caret_readonly', 'caret_bidi_pos4', 'caret_bidi_pos7'):
        rows = [p3(l) for l in ev if l.startswith(tag + ' ')]
        if rows:
            vals = []
            for p in rows:
                c = json.loads(p[2])
                vals.append('%s:%s' % (p[1], 'none' if not c else '%s@%s,%s/a%s' % (c[0][2], c[0][0], c[0][1], c[0][4][7:9])))
            print(tag.upper(), ' '.join(vals[:80]))
