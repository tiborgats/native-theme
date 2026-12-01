"""Arithmetic on the measured outputs of this folder (all lines here are computed from them).
Reads scrollbar_<scheme>.txt and menu_shortcut_<scheme>_36.txt; prints, per claim, the measured
value, the value the claimed rule gives through kcu_overlay (pc.py, checked 44/44 against the
project's vectors), rival rules, and the alpha solved from the measurement."""
import re
import sys

sys.argv = ["x", "analysis"]
from pc import lsb, ov, solve_alpha, q16

H = __import__("os").path.dirname(__import__("os").path.abspath(__file__))


def read(name):
    return open(f"{H}/{name}", encoding="utf-8").read()


def pal(txt, group, role):
    m = re.search(rf"palette {group}: .*?\b{role}=(#[0-9a-f]{{6}})", txt)
    return m.group(1)


def cfgv(txt, grp, key):
    m = re.search(rf"cfg \[{re.escape(grp)}\] .*?{key} (#[0-9a-f]{{6}})", txt)
    return m.group(1)


def chain(*factors):
    """Qt's alpha after successive setAlphaF(alphaF() * f), each stored in 16 bits."""
    a = 1.0
    for f in factors:
        a = q16(a * f) / 65535
    return a


CLAIM_HANDLE = {
    "light": {"unfocused off-bar": "#cbcdcd", "unfocused on-bar": "#bcbebf", "focused off-bar": "#b1d9ef",
              "focused on-bar": "#96cfed", "unfocused on-handle": "#96cfed"},
    "dark": {"unfocused off-bar": "#46494b", "unfocused on-bar": "#57595b", "focused off-bar": "#2a546b",
             "focused on-bar": "#2f6888", "unfocused on-handle": "#2f6888"},
    "custom": {"unfocused off-bar": "#ccc3bc", "unfocused on-bar": "#bcb8b4", "focused off-bar": "#eaa3a3",
               "focused on-bar": "#e88890", "unfocused on-handle": "#88c888"},
}

print("=== K-S3/K-S4 handle centres")
for sch in ("light", "dark", "custom", "custom-vdeco", "custom-wdeco"):
    t = read(f"scrollbar_{sch}.txt")
    W, WT, HL = pal(t, "Active", "Window"), pal(t, "Active", "WindowText"), pal(t, "Active", "Highlight")
    vf, vh = cfgv(t, "Colors:View", "DecorationFocus"), cfgv(t, "Colors:View", "DecorationHover")
    wf = cfgv(t, "Colors:Window", "DecorationFocus")
    summ = dict(re.findall(r"(unfocused off-bar|unfocused on-bar|unfocused on-handle|focused off-bar|focused on-bar|focused on-handle) (#[0-9a-f]{6})",
                           re.search(r"SUMMARY handle centres: (.*)", t).group(1)))
    print(f"[{sch}] Window {W} WindowText {WT} Highlight {HL} | View DecorationFocus {vf} DecorationHover {vh} | Window DecorationFocus {wf}")
    rule = {
        "unfocused off-bar": (WT, chain(0.5, 0.7, 0.5), "WindowText, 0.5 x 0.7 x 0.5"),
        "unfocused on-bar": (WT, chain(0.5, 1.0, 0.5), "WindowText, 0.5 x 1.0 x 0.5"),
        "focused off-bar": (vf, chain(1.0, 0.7, 0.5), "View DecorationFocus, 1.0 x 0.7 x 0.5"),
        "focused on-bar": (vf, chain(1.0, 1.0, 0.5), "View DecorationFocus, 1.0 x 1.0 x 0.5"),
        "unfocused on-handle": (vh, chain(1.0, 1.0, 0.5), "View DecorationHover, 1.0 x 1.0 x 0.5"),
        "focused on-handle": (vh, chain(1.0, 1.0, 0.5), "View DecorationHover, 1.0 x 1.0 x 0.5"),
    }
    for state, (fg, a, desc) in rule.items():
        m = summ[state]
        pred = ov(W, fg, a)
        claim = CLAIM_HANDLE.get(sch, {}).get(state)
        rivals = []
        if "focused" in state and "unfocused" not in state and "handle" not in state:
            f05 = 0.175 if "off" in state else 0.25
            rivals.append(f"0.8.0 rule (focus from 0.5): {ov(W, vf, f05)}")
            rivals.append(f"Highlight at the claimed alpha: {ov(W, HL, a)}")
            rivals.append(f"View DecorationHover at the claimed alpha: {ov(W, vh, a)}")
            rivals.append(f"Window DecorationFocus: {ov(W, wf, a)}")
        sa = solve_alpha(m, W, fg)
        print(f"  {state}: measured {m} | rule ({desc} = alpha {a:.5f}) via kcu_overlay {pred} ({lsb(pred, m)} LSB)"
              + (f" | claimed {claim} ({'= measured' if claim == m else 'DIFFERS from measured'})" if claim else "")
              + f" | alpha solved vs {fg}: {[round(x, 4) for x in sa]}" + (" | " + "; ".join(rivals) if rivals else ""))

print("\n=== K-S1 separator line: Text at frameContrast")
for sch, fc in (("light", 0.2), ("dark", 0.2), ("custom", 0.25)):
    t = read(f"scrollbar_{sch}.txt")
    W, B, TX = pal(t, "Active", "Window"), pal(t, "Active", "Base"), pal(t, "Active", "Text")
    meas = {}
    for kind in ("list", "scrollarea", "scrollarea-noframe"):
        m = re.search(rf"S1 {kind} LTR vertical: col x=0 \(left\): (#[0-9a-f]{{6}})", t)
        meas[kind] = m.group(1)
    print(f"[{sch}] Text {TX} @ {fc}: over Window {W} -> {ov(W, TX, fc)}, over Base {B} -> {ov(B, TX, fc)} | measured: list {meas['list']},"
          f" framed scroll area {meas['scrollarea']}, frameless scroll area {meas['scrollarea-noframe']}")

print("\n=== K-MS shortcut glyph cores (36 pt; 48 pt gave the same colours)")
CANDS = ["WindowText", "Text", "ButtonText", "HighlightedText", "PlaceholderText", "Highlight"]
for sch in ("light", "dark", "custom"):
    t = read(f"menu_shortcut_{sch}_36.txt")
    fi = re.search(r"ForegroundInactive (#[0-9a-f]{6})", t).group(1)
    for tag in ("rest enabled", "hover enabled", "pressed enabled", "rest disabled", "pointer-on disabled"):
        lab = re.search(rf"\] {tag} label: .*? core (#[0-9a-f]{{6}}) \(count \d+\) on (#[0-9a-f]{{6}})", t)
        sc = re.search(rf"\] {tag} shortcut: .*? core (#[0-9a-f]{{6}}) \(count \d+\) on (#[0-9a-f]{{6}})", t)
        L, LB = lab.group(1), lab.group(2)
        S, SB = sc.group(1), sc.group(2)
        grp = "Disabled" if "disabled" in tag else "Active"
        cands = {f"{grp} {r}": pal(t.replace("menu palette", "palette"), grp, r) for r in CANDS}
        cands["cfg ForegroundInactive"] = fi
        cands["label core (measured)"] = L
        fits = []
        for name, fg in cands.items():
            a = solve_alpha(S, SB, fg)
            if a and max(a) - min(a) < 0.02 and 0 < sum(a) / len(a) <= 1.0:
                fits.append(f"{name} {fg} alpha {sum(a) / len(a):.3f} (channels {[round(x, 3) for x in a]})")
        print(f"[{sch}] {tag}: label core {L} on {LB}; shortcut core {S} on {SB}; label@0.7 over bg (kcu_overlay) {ov(SB, L, 0.7)}"
              f" ({lsb(ov(SB, L, 0.7), S)} LSB) | consistent single-alpha fits: {fits if fits else 'none'}")

print("\n=== K-MS: the same cores against an 8-bit opacity of 178/255 (QPainter opacity 0.7 stored as 178, cf. menu_canvas.txt '#b2...')")
for sch in ("light", "dark", "custom"):
    t = read(f"menu_shortcut_{sch}_36.txt")
    for tag in ("rest enabled", "hover enabled", "pressed enabled", "rest disabled"):
        lab = re.search(rf"\] {tag} label: .*? core (#[0-9a-f]{{6}})", t).group(1)
        sc = re.search(rf"\] {tag} shortcut: .*? core (#[0-9a-f]{{6}}) \(count \d+\) on (#[0-9a-f]{{6}})", t)
        p = ov(sc.group(2), lab, 178 / 255)
        print(f"[{sch}] {tag}: shortcut {sc.group(1)} | label {lab} at 178/255 over {sc.group(2)} via kcu_overlay {p} ({lsb(p, sc.group(1))} LSB)")
