"""Writes series.json: every line of bar.txt whose run is a time line (JSON), as analyse13.py reads it.

python3 series_export.py <the measurement folder that holds run11b/> <series.json>

The states each part has and from which ms, the look of each state (measured on settled pictures; the scroll bar's
line and fill on a pixel they cover partly, computed), and the readings. The README states the format.
"""
import copy, itertools, json, os, re, sys
KM = sys.argv[1]; OUT = sys.argv[2]
sys.path.insert(0, os.path.join(KM, "run11b"))
import analyse13 as a
a.SEARCH = False
cap = []
def simulate(fam, table, spec, rows, probes):
    parts = list(spec["start"].keys()) if "flags" not in spec else list(fam.parts.keys())
    series = a.state_series(spec, rows, parts)
    cap.append(dict(fam=copy.deepcopy(fam), table=copy.deepcopy(table), series=series, rows=rows, probes=probes, parts=parts, radio=fam.radio if isinstance(fam, a.Check) else None))
    return {p: {} for p in probes}, {p: {} for p in probes}, series
def explain(rows, model, probes, miss, drop=None):
    cap[-1]["drop"] = drop
    return 0, 0, 0, [], 0
a.simulate = simulate; a.explain = explain
# K1009 (probe Q45): a tab bar draws the selected tab's focus line for every focus, not only one that a key moved, so
# a focused selected tab's look is the line's with or without V. analyse13 keys the line to V and fades it on V; on
# these runs F and V change together, and with the line keyed to F and faded on F it explains every tab line's
# readings as bar.txt counts them. A connector fades the line on FOCUSED (kde-breeze's tab.tab), so the states of
# that fade are listed too.
tab_key = a.Tabs.key
def k1009_key(self, part, probe, S):
    S = a.fi(S)
    if probe in ("line0", "line1", "focus") and "S" in S and "F" in S and "D" not in S:
        return "line"
    return tab_key(self, part, probe, S)
a.Tabs.key = k1009_key
TAB_LINE_ON_F = a.Fade("F", (), {"FOCUS"}, timing="linear", restarts=True)
S = lambda st: "".join(sorted(st))
def closure(fades, states):
    seen = set(); todo = [a.fi(frozenset(s)) for s in states]
    while todo:
        s = todo.pop()
        if s in seen: continue
        seen.add(s)
        for f in fades:
            for e in f.ends(s):
                todo.append(a.fi(frozenset(e)))
        for x in ("H",):            # the hover line's own pass and the line under it
            if x in s: todo.append(s - {x})
    return sorted(seen, key=S)
bar = []; kind = None
for l in open(os.path.join(KM, "run11b", "bar.txt")):
    if l.startswith("## "):
        kind = l[3:].strip(); continue
    m = re.match(r"(\S+)\s+(\d+)/\s*(\d+) \(worst[^)]*\) ([^|]*)\| (\S+\.json)", l)
    if m: bar.append((kind, m[1], int(m[2]), int(m[3]), m[4].strip(), m[5]))
files = {}
for k, ln, ok, n, fam, f in bar: files.setdefault(f, []).append((k, ln, ok, n, fam))
# AtOnce's probes name no property: what each lies on.
AT_ONCE = dict(pen="STROKE", line="STROKE", bg="FILL", fill="FILL", text="TEXT", f="FOCUS")
out = []
for f in sorted(files):
    cap.clear()
    tag, results = a.analyse_file(os.path.join(KM, f))
    names = [r[0] for r in results if r[1] is not None]
    assert len(names) == len(cap), (f, len(names), len(cap))
    by = dict(zip(names, cap))
    for k, ln, ok, n, famname in files[f]:
        c = by[ln]; fam = c["fam"]; series = c["series"]
        changes = []
        prev = series[0][1]
        for ms, st in series[1:]:
            if st != prev: changes.append([ms, {p: S(s) for p, s in st.items()}])
            prev = st
        probes = {}
        for pr in c["probes"]:
            part, prop = fam.probes[pr]
            fades = fam.parts.get(part, []) + ([TAB_LINE_ON_F] if isinstance(fam, a.Tabs) else [])
            states = closure(fades, [st.get(part, frozenset()) for _, st in series])
            layers = []
            pen = getattr(fam, "pen_k", None) or {}
            if part == "h" and pen.get(pr) is not None and pr in (fam.pen_s or {}):
                W = fam.window; s_ = fam.pen_s[pr]; k_ = pen[pr]
                fl = []; pl = []
                for X in states:
                    key = fam.key(part, pr, X)
                    F = a.kcu_overlay8(W, fam.pens[key[0]], a.SCROLL_ALPHA[key]); P = fam.pens[key[0]]
                    fl.append([S(X), [round(W[i] + s_ * (F[i] - W[i]), 3) for i in range(3)]])
                    pl.append([S(X), [round(k_ * (P[i] - W[i]), 3) for i in range(3)]])
                layers = [["FILL", fl], ["STROKE", pl]]
            else:
                lk = []
                for X in states:
                    try: v = fam.look(c["table"], part, pr, X)
                    except a.Missing: continue
                    lk.append([S(X), [round(float(x), 3) for x in v]])
                layers = [[AT_ONCE[pr] if prop == "X" else prop, lk]]
            probes[pr] = dict(part=part, layers=layers)
        readings = []
        for r in c["rows"]:
            for pr in c["probes"]:
                if pr not in r: continue
                if c["drop"] and pr in c["drop"] and r["ms"] >= c["drop"][pr]: continue
                readings.append([r["ms"], pr, list(r[pr])])
        assert len(readings) == n, (f, ln, len(readings), n)
        out.append(dict(script=k, line=ln, run=f, family=famname, explained=ok, start={p: S(s) for p, s in series[0][1].items()},
                        changes=changes, probes=probes, readings=readings))
out.sort(key=lambda x: (x["script"], x["line"]))
with open(OUT, "w") as o:
    o.write("[\n" + ",\n".join(json.dumps(x, separators=(",", ":")) for x in out) + "\n]\n")
print(len(bar), "bar lines with a time line;", len(out), "written")
import collections
print(collections.Counter((x["family"], tuple(sorted(x["start"]))) for x in out))
