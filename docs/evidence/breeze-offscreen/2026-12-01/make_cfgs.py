"""Builds the private configurations of this run from cfg-light/kdeglobals (sha256 af054447...,
the 2026-11-13/2026-11-20 file). Line-based, so the file's two [General] and two [KDE] groups
stay as they are; only the named keys of the named groups change.

cfg-custom:      the rationale's custom scheme (section 1.8): Window, WindowText, Base, Text,
                 Highlight, HighlightedText in the colour set Qt's palette takes them from;
                 ForegroundInactive, DecorationFocus, DecorationHover in every [Colors:*] set;
                 [KDE] frameContrast=0.25.
cfg-custom-vdeco: as cfg-custom, but DecorationFocus/DecorationHover custom only in [Colors:View]
                 (Breeze Light's 61,174,233 elsewhere).
cfg-custom-wdeco: as cfg-custom, but DecorationFocus/DecorationHover custom only in [Colors:Window].
cfg-weak:        cfg-light unchanged plus breezerc [Style] MenuItemDrawStrongFocus=false.
"""
import os
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "cfg-light", "kdeglobals")

BLUE = "61,174,233"
FOCUS = "224,48,80"      # #e03050
HOVER = "32,176,64"      # #20b040

ROLE_KEYS = {
    ("Colors:Window", "BackgroundNormal"): "240,224,208",   # Window #f0e0d0
    ("Colors:Window", "ForegroundNormal"): "32,64,96",      # WindowText #204060
    ("Colors:View", "BackgroundNormal"): "250,248,245",     # Base #faf8f5
    ("Colors:View", "ForegroundNormal"): "20,40,60",        # Text #14283c
    ("Colors:Selection", "BackgroundNormal"): "144,64,192", # Highlight #9040c0
    ("Colors:Selection", "ForegroundNormal"): "255,255,32", # HighlightedText #ffff20
}


def build(deco_sets):
    """deco_sets: None = every [Colors:*] set gets the custom decoration colours,
    else the set names that get them (the others keep Breeze blue)."""
    lines = open(SRC, encoding="utf-8").read().split("\n")
    out = []
    group = None
    kde_groups_seen = 0
    total_kde = sum(1 for l in lines if l.strip() == "[KDE]")
    for l in lines:
        s = l.strip()
        if s.startswith("[") and s.endswith("]"):
            group = s[1:-1]
            out.append(l)
            if group == "KDE":
                kde_groups_seen += 1
                if kde_groups_seen == total_kde:
                    out.append("frameContrast=0.25")
            continue
        if "=" in l and group is not None:
            k, v = l.split("=", 1)
            if (group, k) in ROLE_KEYS:
                l = f"{k}={ROLE_KEYS[(group, k)]}"
            elif group.startswith("Colors:") and "][" not in group and k == "ForegroundInactive":
                l = f"{k}=128,96,64"  # #806040
            elif group.startswith("Colors:") and k in ("DecorationFocus", "DecorationHover"):
                plain = group.split("][")[0]
                if deco_sets is None or plain in deco_sets:
                    l = f"{k}={FOCUS if k == 'DecorationFocus' else HOVER}"
                else:
                    l = f"{k}={BLUE}"
            elif group.startswith("Colors:") and "][" in group and k == "ForegroundInactive":
                l = f"{k}=128,96,64"
        out.append(l)
    return "\n".join(out)


for name, deco in [("custom", None), ("custom-vdeco", {"Colors:View"}), ("custom-wdeco", {"Colors:Window"})]:
    d = os.path.join(HERE, f"cfg-{name}")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "kdeglobals"), "w", encoding="utf-8") as f:
        f.write(build(deco))

d = os.path.join(HERE, "cfg-weak")
os.makedirs(d, exist_ok=True)
shutil.copy(SRC, os.path.join(d, "kdeglobals"))
with open(os.path.join(d, "breezerc"), "w", encoding="utf-8") as f:
    f.write("[Style]\nMenuItemDrawStrongFocus=false\n")
print("written")
