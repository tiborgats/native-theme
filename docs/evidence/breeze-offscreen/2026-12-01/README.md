# Breeze rendered offscreen, 2026-12-01

What the installed Breeze style painted, and what Qt reported, for 0.8.1's KDE Breeze
items: the scroll bar's handle in five states and its 1 px line, the menu shortcut's
colour in four states, the hovered row of a view without the focus (`L2`) and Breeze's
weak menu focus. Run by hand on a Linux desktop on 2026-12-01; nothing was drawn on the
desktop itself. No images are kept. The kde-breeze preset
(`native-theme/src/presets/kde.rs`), `docs/platform-facts.md` (§2.6, §2.8) and
`docs/issues/0004_kde-leftovers-rationale.md` cite this folder.

| | |
|---|---|
| Packages (`versions.txt`, `pacman -Q`) | breeze 6.8.3-1.1, plasma-integration 6.8.3-1.1, qt6-base 6.12.0-5.1, pyside6 6.12.0-3.1; Python 3.14.10 |
| Style | the installed `breeze` widget style (each output's first line) |
| Qt | platform `offscreen`, `QT_SCALE_FACTOR=1`, logical DPI 96, dpr 1 |
| Platform theme | Plasma's, `QT_QPA_PLATFORMTHEME=kde` |
| Colours and fonts | a private `kdeglobals` per scheme (below); an output's third line, where it has one, names the configuration folder it was read from, relative to this folder |
| Breeze's own settings | defaults (no `breezerc`) but in `cfg-weak*`; `XDG_CONFIG_DIRS` names an empty folder `empty/`, `HOME`, `XDG_CACHE_HOME` and `XDG_DATA_HOME` private folders |

Lines marked `computed` are arithmetic, not readings. `pc.py` holds the shared helpers;
its `kcu_overlay` is a Python transcription of the project's own clean-room
`native-theme/src/platform/kcu_overlay.rs`, which reproduces every row of
`native-theme/tests/vectors/kcu_overlay.tsv` at 8 bits (`check_overlay_port.py` →
`check_overlay_port.txt`, which reads that file by its path in the repository).

## The configurations

`run.sh <script> <scheme> [args]` runs a script with `XDG_CONFIG_HOME=cfg-<scheme>/`
beside it (and the environment above) under `nice -n 19 ionice -c 3`. The folders are
not kept; their sha256 sums are in `cfg_sha256.txt`.

- `cfg-light/kdeglobals`, `cfg-dark/kdeglobals`: rebuilt as `../2026-11-13/README.md`
  says (the same sha256).
- `make_cfgs.py` builds from `cfg-light/kdeglobals`:
  - `cfg-custom`: a scheme of its own, told apart from Breeze in every role read here:
    `[Colors:Window]` BackgroundNormal 240,224,208 (Window #f0e0d0) and ForegroundNormal
    32,64,96 (WindowText #204060); `[Colors:View]` BackgroundNormal 250,248,245 (Base
    #faf8f5) and ForegroundNormal 20,40,60 (Text #14283c); `[Colors:Selection]`
    BackgroundNormal 144,64,192 (Highlight #9040c0) and ForegroundNormal 255,255,32
    (HighlightedText #ffff20); ForegroundInactive 128,96,64, DecorationFocus 224,48,80
    (#e03050) and DecorationHover 32,176,64 (#20b040) in every `[Colors:*]` set;
    `[KDE] frameContrast=0.25`;
  - `cfg-custom-vdeco` / `cfg-custom-wdeco`: as `cfg-custom`, the decorations custom
    only in `[Colors:View]` / only in `[Colors:Window]` (Breeze's 61,174,233 elsewhere);
  - `cfg-weak`: `cfg-light`'s `kdeglobals` and a `breezerc` with `[Style]
    MenuItemDrawStrongFocus=false`.
- `cfg-weak-custom`: `cfg-custom/kdeglobals` and `cfg-weak/breezerc` (the same sha256s).

## What each output shows

- `scrollbar.py <scheme>` → `scrollbar_{light,dark,custom,custom-vdeco,custom-wdeco}.txt`:
  a `QListWidget` with both bars always on, under a `QLineEdit`, in an active window.
  The palette Qt read, then the centre of the handle (Qt's
  `subControlRect(SC_ScrollBarSlider)`) with the line edit or the list focused and the
  pointer off the bar, on the groove below the handle and on the handle, each off-bar
  state entered twice (`SUMMARY handle centres`). Light / dark / custom: a view without
  the focus #cbcdcd / #46494b / #ccc3bc off the bar and #bcbebf / #57595b / #bcb8b4 on
  it; the focused view #b1d9ef / #2a546b / #eaa3a3 off the bar and #96cfed / #2f6888 /
  #e88890 on it; on the handle #96cfed / #2f6888 / #88c888 whatever the focus. Through
  `kcu_overlay` every centre is its colour's alpha chain over `Window`: `WindowText` from
  0.5, the focus and hover colours from 1.0, times 0.7 off the bar or 1.0 on it,
  overlaid at 0.5. The focused handle's colour is View's `DecorationFocus`: with it
  custom only in `[Colors:View]` the handle is the custom one's, only in
  `[Colors:Window]` Breeze's blue's. Then (`S1 …` lines) every edge column and row of
  both bars of a `QListWidget`, a framed and a frameless `QScrollArea`, from left to
  right and from right to left: the 1 px line is the column `x = 0` of a vertical bar
  from left to right, `x = width - 1` from right to left, and the top row of a
  horizontal bar in both; its colour is `Text` at `frameContrast` over what lies behind
  the bar, #c6c8c9 / #4c4e50 over `Window` (the frameless scroll area) and #d3d4d4 /
  #424445 over `Base` (the list, the framed scroll area), light / dark.
- `menu_shortcut.py <scheme> <pt>` → `menu_shortcut_{light,dark,custom}_{36,48}.txt`:
  a `QMenu` in Noto Sans Bold at 36 and 48 pt (glyph stems of fully covered pixels),
  "HEH" with Ctrl+H and a disabled "HEM" with Ctrl+M, at rest, hovered, pressed (the
  left button held) and disabled: per state the background beside the ink and the
  glyph cores of the label and of the shortcut. The shortcut is the item label's colour
  (`WindowText` at rest and hovered, `HighlightedText` pressed, the Disabled group's
  `WindowText` disabled) at a painted alpha of 178/255 over the item's background;
  both sizes give the same colours.
- `menu_canvas.py <scheme>` → `menu_canvas.txt` (light, then custom): the style's
  `CE_MenuItem` drawn on a transparent image: the shortcut's pixels carry alpha `0xb2`,
  178.
- `menu_weak.py <scheme>` → `menu_weak_{weak,weak-custom,light}.txt`: a text-only menu
  (Hide, Edit with Ctrl+E, Mark) at rest, with Edit hovered and pressed, every pixel of
  Edit's row that changed. With `MenuItemDrawStrongFocus=false` the hovered item has
  no fill and no outline, only a 1 px line in DecorationHover under its label, two
  pixels below the label's text; pressed, the line turns DecorationFocus and the label
  and the shortcut `HighlightedText`. `menu_weak_light.txt` is the default for
  comparison.
- `table.py <scheme>` → `table_{light,dark}.txt`: a `QTableWidget`'s row height (30),
  its items' `visualRect` (29) and the ink rows of three texts.
- `l2_qt.py <scheme>` → `l2_qt.txt` (light, then dark): the palette's Active and
  Inactive `Highlight` in Qt's 16-bit channels, and Qt's `QPainter` painting each over
  `Base` at alpha 77 and at `alphaF` 0.3. The Inactive Highlight is held in 16 bits that
  are not multiples of 257 (not the 8-bit #c2e0f5 / #1b4155); at 0.3 Qt's paint gives
  the measured `L2` fills #ecf5fb / #16232b (`../2026-11-20/views_{light,dark}.txt`), at
  77 #edf6fc / #16232b.
- `l2_recompute.py` → `l2_recompute.txt` (computed): `kcu_overlay` of those fills from
  8-bit inputs (one step off in light) and from the 16-bit Inactive Highlight at 0.3
  (exact in both).
- `analyze.py` → `analysis.txt` (computed from the outputs above): per handle state
  the measured centre, the alpha chain's value and the rival roles' values, and the
  alpha solved per channel; the same for the shortcut's colour per state.
- `rest_custom_808080.txt` (computed with `pc.py`, no script): side values, the custom
  WindowText at 178/255 and at 0.7 and Text at 178/255 over #808080, and the custom
  WindowText at 0.25 over the custom Window and Base.
- `views-rerun/`: `../2026-11-20/`'s `views.py` and `common.py`, unchanged, run with
  that folder's `run.sh` on this stack: `views_{light,dark}.txt` equal
  `../2026-11-20/views_{light,dark}.txt` line for line, so Breeze 6.8.3 paints the
  hovered rows as 6.8.2 did.
- `versions.txt`: the packages; `cfg_sha256.txt`: the configurations' sha256 sums.

## Repeating it

From this folder, with `cfg-light/` and `cfg-dark/` rebuilt as above:

```sh
python3 make_cfgs.py
mkdir -p cfg-weak-custom
cp cfg-custom/kdeglobals cfg-weak/breezerc cfg-weak-custom/
for s in light dark custom custom-vdeco custom-wdeco; do
  ./run.sh scrollbar.py $s > scrollbar_$s.txt
done
for s in light dark custom; do
  for pt in 36 48; do ./run.sh menu_shortcut.py $s $pt > menu_shortcut_${s}_$pt.txt; done
done
{ ./run.sh menu_canvas.py light; ./run.sh menu_canvas.py custom; } > menu_canvas.txt
for s in light weak weak-custom; do ./run.sh menu_weak.py $s > menu_weak_$s.txt; done
for s in light dark; do ./run.sh table.py $s > table_$s.txt; done
{ ./run.sh l2_qt.py light; ./run.sh l2_qt.py dark; } > l2_qt.txt
python3 l2_recompute.py > l2_recompute.txt
python3 check_overlay_port.py > check_overlay_port.txt
python3 analyze.py > analysis.txt
```

`views-rerun/` runs with `../2026-11-20/run.sh` copied beside it, with `cfg-light/`,
`cfg-dark/`, `empty/` and `home/` there: `./run.sh views.py <light|dark>`.

Run again on 2026-12-01 on the same packages, in another folder: an output that prints
the folder its configuration was read from (its third line) differed in that line
alone, and every other output was the same byte for byte; `menu_canvas.txt` as kept
has no such line, where the run printed one. In the outputs committed here that line
names the configuration folder relative to this folder (`cfg-light` and the like): the
absolute path of the machine that ran it is cut off, nothing else is changed.
