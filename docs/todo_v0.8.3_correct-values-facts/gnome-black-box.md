# GNOME black-box rows the adwaita preset cites (GN-13, GN-46, GN-48, GN-49, GN-51, GN-52, GN-76 to GN-80)

Copied 2026-12-25 (core round 73) from the work folder's `platform-measure/gnome/rows.md`, the draft rows GN-n measured
for 0.8.4 in advance. The rows below are copied word for word. The measurements, their scripts and their dumps stay in
the work folder (`platform-measure/gnome/probe/`); the paths in the "files" column are relative to it. The section
"Read again from the dumps" at the end adds what core round 73 read from the same dumps for the preset's citations.

`scripts/check_known_errors.py` reads this file as a fact file, as it reads gnome.md: each row of a table whose header
starts `#` and has a `verdict` column is the value row `GNOME GN-n`, of the preset adwaita and the release 0.8.3 (the
adwaita values these rows give shipped in 0.8.3). Its verdicts (**new**, **confirms**, **refutes**) name none of WRONG,
UNSTATED, CHOICE and NO SOURCE, so no row needs an entry; an entry of `docs/value-findings.toml` may name one.

## How they were measured (from rows.md)

Measured 2026-12-24 from 15:24:53 CET to 16:25:00 CET. GTK 4.24.2, libadwaita 1.10.0, PyGObject 3.58.1, Arch Linux
packages (CachyOS, Linux 7.3.8). Every measurement ran twice, on two displays at once, and the two were compared byte
for byte or line for line.

**Black box.** Neither GTK's nor libadwaita's source or stylesheets were read. What was read: the render nodes GTK's
own `Gtk.WidgetPaintable` + `Gtk.Snapshot` produce for a widget (serialized with `Gsk.RenderNode.serialize`), the PNG
GSK's renderer makes of them, X captures of whole windows, the widget trees' boxes (`compute_bounds`, each widget's
border box; the tree's `size` is `get_width` / `get_height`, its content box), the public settings and API answers.

**Set-up.** A private Xvfb per run, no window manager and no compositor; a cleared environment with private HOME and
XDG folders inside its own `dbus-run-session`; `GSETTINGS_BACKEND=keyfile`; high contrast from the key file, the scheme
forced through `Adw.StyleManager`, the accent through `ADW_DEBUG_ACCENT_COLOR`, right to left through
`Gtk.Widget.set_default_direction`, scale 2 through `GDK_SCALE=2`, the text scale through `gtk-xft-dpi`. GTK's
settings set to GNOME's schema defaults. The sheet (`probe/sheet.py`) renders each widget in each state with animations
off, 600 ms after the state is set.

## The rows' legend (from rows.md)

Column "row" names the facts row (`G n.n` of gnome.md, `PF §x`, `RC <key>`) or the open entry (`E (...)`, as
`goal.md` section C names it) the property stands under. "Verdict": **confirms** (the facts row's value measured),
**new** (nothing stated it), **refutes preset** (the adwaita preset's value, `native-theme/tests/snapshots/adwaita.{light,dark}.json`,
differs from the measurement), **refutes facts** (a facts row differs), **partly** (some of the property measured).
Places are logical px of the widget's own box (x, y, w, h) unless marked; colours are as GSK's render node states them
(`#rrggbbaa`, the stylesheet's colours before any renderer rounds them), checked against the rendered pixels where
the text says so. L = light, D = dark, LH / DH = light / dark with high contrast. `fg` is the scheme's text colour
(L rgba(0,0,6,0.8), D #ffffff), so "fg 10 %" reads #00000614 in L.

Files (all under `probe/`): `S(L)` = `out/sheet/summary_light_normal_t1.txt`, `S(D)` = `..._dark_normal_t1.txt`, `S(LH)`
= `..._light_hc_t1.txt`, `S(DH)` = `..._dark_hc_t1.txt`, `S(T15)` = `..._light_normal_t1.5.txt`, `S(RTL)` =
`..._light_normal_t1_rtl.txt`, `S(S2)` = `..._light_normal_t1_s2.txt`, `S(<accent>)` = `..._<scheme>_normal_t1_<accent>.txt`;
each case's raw files `out/sheet/run{1,2}/<config>/<case>__<state>.{nodes.txt,png,tree.json}`; run 1 against run 2 in
`out/sheet/compare_<config>.txt`. `I(n)` = `out/inter/run<n>/log.txt` (interaction probe), `A(n)` = its analysis
`out/inter/run<n>/analysis.txt`. Dialogs: `out/dialog/summary_{light,dark}.txt`. Settings: `out/settings_run{1,2}.txt`,
`out/gsettings_defaults_run{1,2}.txt`, `out/fontopts/run{1,2}/fontopts.txt`. Links on screen: `out/link/run{1,2}/`.


## B. Layout, focus ring, marks, window (goal parts 4, 7, 10, 11)

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-13 | 4 | control sizes (the one size GNOME has) | heights: button, entry, spin, drop-down, toggle group, toolbar button 34; image button 34 x 34; check / radio box 20 at 4 in a 28 high row, the label at 28; switch 46 x 26, thumb 20; slider trough 4, thumb 20, row 34; progress bar 8; row heights: plain list 22, `.rich-list` 48, boxed-list row 54 (switch row) / 55 (the first row of a list with subtitles), `.navigation-sidebar` 36 (6 px inset, 2 px apart), AdwSidebar item 42; menu item 32; menu bar 26 + a 1 px line; notebook tab strip 37 + 1; AdwTabBar 46 + 1; status bar 30; header bar title row: see GN-20 | the small / large variants (GNOME has none in the widgets read) | `S(L)` boxes (`.tree.json`) | E (limits L215) | **new** (sizes per part) | `layout`, per-part min sizes |

## D. The parts (goal parts 13 to 46)

Every value below is from the sheet (`sheet.py`, animations off, 600 ms after each state was set), light unless D is
written; place = the widget's own box. "fg n %" as in the row header. States set by the API (`set_state_flags`), the
pressed state of a button by `:active`.

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-46 | 22 | notebook tabs, AdwTabBar | GtkNotebook: frame 1 px fg 15 %, tab strip 37 + 1, selected tab: a 4 px accent line at the bottom, hover: fill fg 7 % and a 4 px fg 15 % line; AdwTabBar: bar 46 + a 1 px fg 15 % line, tab 152 x 34 radius 9, selected fill fg 10 %, the close button's icon 8 x 8 at fg 80 %, 1 x 28 separators fg 15 % between unselected tabs | the close button's hover | `S(L)`, `S(D)` | PF §2.11 | **confirms** radius 9; the rest **new** | `tab` |
| GN-48 | 24 | menu bar (GtkPopoverMenuBar) | 26 high + a 1 px fg 15 % line at the bottom, no fill of its own; items' labels Adwaita Sans 11 with 8 px at each side (File at 8, the next item at 41), the label line 18 at 4 from the top; at text scale 1.5: 36 | the items' hover / open fills (not applied by the API in the sheet) | `S(L)`, `S(T15)` | (none) | **new** | `menu_bar` |
| GN-51 | 27 | toolbar | padding 6, items 6 apart, image buttons flat 34 x 34, **a text button in a toolbar keeps its fill** (fg 10 %), separator 1 x 34 fg 15 %; a checked image button fg 10 % (D #ffffff1a), checked hover 13 % (#ffffff21), checked pressed 19 % (#ffffff30); disabled: the button at opacity 0.5 | `button_takes_focus` (not tried) | `S(L)`, `S(D)` | E (backlog 1555, 2214), E (KDE K266) | **new** | `toolbar` |
| GN-52 | 28, 29, 30 | status bar, drop-down, toggle group | status bar: 30 high, text at 10 from the edge, no line or separator; drop-down: 72 x 34 button, radius 9, fill fg 10 %, Bold 11 label at 10, the arrow (GN-18) 16 wide at the end, 6 after the label; its list: rows 36 (GN-28), the popover as GN-55; AdwToggleGroup: toggles 28 high inside the group (the focus ring inside the toggle, radius 8, GN-15) | the drop-down's open state | `S(L)` | PF §2.24; spec §2.2 | **new** | `status_bar`, `combo_box`, `segmented_control` |

## Read again from the dumps (core round 73, 2026-12-25)

Read from `probe/out/sheet/run1/<config>/<case>__<state>.tree.json` (boxes: `bounds` the border box in window
coordinates, `size` the content box) and `.nodes.txt` (render nodes), light (`light_normal_t1`) unless named; the
same in every configuration read. Window coordinates; each widget sits at (40, 40). No source was read.

- **GN-48, the menu bar** (`menubar__rest`; light, dark, right to left). The bar's box 360 x 27, its menu bar 26 high
  inside it; the titles 41, 43 and 49 wide, 26 high, edge to edge (the second at 81 = 40 + 41), each label's box (25,
  27 and 33 wide, 18 high) at 8 from its title's leading side and 4 from its top. The bar's render nodes: no fill of its
  own; a colour node `0 26 360 1`, rgba(0,0,6,0.12) light, rgba(255,255,255,0.15) dark: a 1 px line on the bar's last
  row, under the titles. Right to left the first title at the right end (359 to 400).
- **GN-51 and GN-13, the toolbar** (`toolbar__rest`; light, dark, right to left). The toolbar 205 x 46, its first
  button at 6 from its top and side; image buttons 34 x 34 with a content box 24 x 24 at 5 from each side, the image
  (24 x 16) at 9 from the top, its 16 px icon at 9 from each side; the items 6 apart (the second button ends at 120, the separator between it and the text button at 126, the text button at 133), no margin; a text button in the
  toolbar 66 x 34, its label's box (32 x 24) at 17 from its side and 5 from its top.
- **GN-52, the status bar** (`statusbar__rest`; light and dark). The status bar 300 x 30, an inner box (280 x 18) at
  10 from its side and 6 from its top holding one label (44 x 18); its render nodes, light and dark, hold the text alone
  (no line, no fill of its own).
- **GN-46, the notebook** (`notebook__rest`, `notebook__tab{1,2}_hover`, `notebook__tab2_pressed`; light, dark, high
  contrast light and dark, right to left, text scale 1.5, `s2`, the accent variants: 11 configurations).
  - Every tab 37 high, at the bar's top (y 41) and reaching its bottom (78); its label's box 30 high at 3 from the tab's
    top and 4 from its bottom, 12 from each side (tabs 55, 77 and 60 wide round labels 31, 53 and 36 wide).
  - At text scale 1.5 the labels widen (46, 80 and 54) and keep 30 high; the tabs stay 37 high.
  - The tabs' boxes 8 apart (104 to 112, 189 to 197); the first tab 8 from the bar's leading edge (49 - 41; right to
    left 399 - 391). No tab reaches the trailing end. The `tabs` node is 358 wide with a content box 350: 8 of
    horizontal room in all, which does not tell how it splits between its two ends (GN-80 settled it: 4 at each
    end, plus each tab's margin of 4).
  - The selected tab's accent line a colour node over the tab's last 4 rows, across its whole width (`-12 30 55 4`
    from the label); a hovered or pressed unselected tab: a fill over its whole box (rgba(0,0,6,0.056)) and a 4-row
    line rgba(0,0,6,0.12) at the same place.
  - The bar (the notebook's header, 358 x 37) draws a 1 px bottom border rgba(0,0,6,0.12) on its last row, before the
    tabs: it runs under the unselected tabs, and the selected tab's line covers it.

## F. GN-76 to GN-80, copied from rows.md section F (2026-12-25)

Section E's set-up, which section F names, as rows.md gives it: GTK 4.24.1, libadwaita 1.10.0, PyGObject 3.58.1, gnome-shell 51.1, mutter 51.1, the Arch Linux Archive's packages of 2026/10/29 in the image `ghcr.io/tiborgats/native-theme-gnome:2026-10-29-session` on ubuntu-24.04 runners; each pass twice in one job, each run in a fresh headless GNOME Shell session; no GTK or libadwaita source or stylesheet read. The `runs/` paths are in the work folder (`platform-measure/gnome/`).

Measured 2026-12-25 on GitHub's runners, workflow `os-probe.yml`, pass **P8** (`tools/gnome-host/session.sh`, branch
`v0.8.4-probes-gnome`), two dispatches: run **51794347745** (commit 7fdf11576, 13:44:27 to 13:52:27 UTC: questions 1
to 4) and run **51794963415** (commit 9ddfc0211, 13:49:34 to 13:57:59 UTC: the same cases and the fifth question's
`notebook_fill` and `notebook_natural`). The set-up, image, versions and black-box rules are section E's (GTK 4.24.1,
libadwaita 1.10.0, gnome-shell 51.1 headless, `GDK_BACKEND=wayland`, `PROBE_SESSION_SETTINGS=1`, scale 1). The
sheet (`tools/gnome-host/probe/sheet.py`) ran its cases light and dark (`Adw.StyleManager` forced), left to right and
right to left (`SHEET_RTL`), and the notebooks again at the session's `text-scaling-factor` 2.0 (`gtk-xft-dpi` 196608
in the log), states set by hand through the state flags as in GN-46 (no pointer). Each window carries GTK's own title
bar under the shell (36 high at text scale 1), so a widget's y here is GN-46's / GN-52's + 36: the bar's line row 77
of GN-46 is row 113 here.

**Exits and agreement.** Both dispatches: the pass exited 0, each run 0 case errors, the shell alive at the end. Run 1
against run 2 (`compare.txt`): 606 identical + 200 pixels identical (first dispatch), 630 + 208 (second); the 11 files
that differ in each are logs and the shell's start screenshot (the sheet logs differ only in their `date` and `shot`
lines). The analysis (`runs/51794347745/analysis/p8.py`) printed the same text for run 1 and run 2 of each dispatch,
and the same text for both dispatches over questions 1 to 4. Light and dark give the same boxes in all 104 trees of a
run. GTK's render (`.png`) and the shell's screenshot (`.screen.png`, offset by the 25 px CSD margin) give the same
pixels at every place read. GN-46's local Xvfb captures (GTK 4.24.2) give the same tab-line pixels as below.

**Where the files are.** `runs/<run>/gnome-passes-P8/run{1,2}/{light,dark}_{ltr,rtl,t2}/<case>__<state>.{nodes.txt,png,screen.png,tree.json}`,
`sheet-*.log` (the inner box's spacing, the arrows' flags, the notebook measures), `session.txt`; the analysis
`runs/<run>/analysis/p8-run{1,2}.txt`. Cases: `notebook` (GN-46), `notebook_scroll` (12 tabs, `scrollable`, held at 360
by an `Adw.Clamp`), `notebook_fill` / `notebook_natural` (GN-46's 3 tabs with `tab-expand` on every tab / off),
`statusbar` (GN-52), `statusbar_label2`, `statusbar_toggle`.

**Numbering.** GN-60 to GN-75 were taken (sections D and E), so these rows are GN-76 to GN-80.

### F summary

| row | what | answer | settled? |
|---|---|---|---|
| GN-76 | status bar item gap, toggle | the inner box's `spacing` 4 is the gap (0 gives 0, 20 gives 20); a flat toggle 34 x 34 makes the bar 46 high | yes |
| GN-77 | notebook overflow arrows | one 32 x 37 arrow at each end of the bar, no menu button; the arrow at the strip's end disabled (icon at 30 %); hover fg 7 %, pressed 16 %, square | yes |
| GN-78 | the hovered tab's line as pixels | a translucent fg 15 % over the hover fill reproduces the pixels within 1 level; no single opaque colour does | yes |
| GN-79 | the tab's floor at a large text | tab = label line + 7 once the line passes 30; 37 is 3 + 30 + 4 | yes (LTR only at text scale 2) |
| GN-80 | the bar's 8 px at each end | 4 of the `tabs` node's own + 4 of the tab's margin, at both ends, both directions | yes |

### F rows

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-76 | 28 | status bar: the gap between items and a toggle in it (`Gtk.Statusbar` 300 wide, `push(0, 'Ready')`; a `Gtk.Label('Ln 1')` or a flat `Gtk.ToggleButton(icon_name='format-text-bold-symbolic')` appended to its first child) | the first child is a `GtkBox` (CSS `box`, class `horizontal`), `get_spacing()` **4**; the bar 300 x 30 with the box 280 x 18 at 10 from each side and 6 from top and bottom. **Two labels**: "Ready" 44 x 18 at the box's start, "Ln 1" 28 x 18 **4** after it, both at the box's y (6 from the bar's top); right to left mirrored ("Ready" ends at the box's right edge, "Ln 1" 4 to its left). Spacing set to 0: gap 0; to 20: gap 20: the gap is the property alone, the stylesheet adds none (the CSS `border-spacing` itself is not readable through the public API). **Toggle**: the button 34 x 34 (content 24 x 24, so 5 of padding), 4 after the label; the bar grows to 46 (box 34 at 6 from top), the label centred in it (8 from the box's top); the image 24 x 16 at (5, 9) in the button (icon-size inherit, `pixel_size` -1), the glyph's ink 12 x 10 at (11, 12); icon colour the text colour (L #000006 at 0.8, D #ffffff), disabled at 0.24 L / 0.3 D (an opacity 0.3); fills, clipped to radius 9 round the 34 x 34 box: rest none, hover L #0000060e / D #ffffff12, pressed #00000621 / #ffffff29, checked #00000614 / #ffffff1a, checked hover #0000061b / #ffffff21, checked pressed #00000627 / #ffffff30; focus: a 2 px ring #0461be80 L / #81d0ff80 D on the button's edge, radius 9. Light and dark the same boxes; right to left mirrored | the hover reached by a pointer (state flags only); a label after the toggle | `runs/51794347745/gnome-passes-P8/run{1,2}/{light,dark}_{ltr,rtl}/statusbar{,_label2,_toggle}__*`, `sheet-*.log` (`statusbar inner`, `statusbar spacing`); the same in run 51794963415 | PF §2.24; GN-52 | **new**: `item_gap` 4; the toggle's fills as GN-51's flat toggle | `status_bar.item_gap`, `chrome.status_bar.toggle.*` |
| GN-77 | 22 | the notebook's overflow (`Gtk.Notebook` with `scrollable` true, 12 tabs "Tab 1" to "Tab 12", 360 x 120; first and last page current; each arrow hovered and pressed through its state flags; `enable-popup` true; `scrollable` false) | **two arrows**, CSS `arrow` (a `GtkButton`, classes `image-button` `down` and `up`), **one at each end** of the bar: 32 x 37 each, the bar's full height, at the notebook's outer edge (they cover the frame's 1 px side line within the bar: the bar is 358 from x 1, the arrows run from 0 to 32 and from 328 to 360 of the notebook); the same places right to left. Icons `pan-start-symbolic` (left) and `pan-end-symbolic` (right) left to right, the names swapped right to left with the same drawn glyphs (the left arrow's pixels equal in both directions; the right one is the left one mirrored, pixel for pixel); the image 24 x 16 at (4, 10) in the arrow, the glyph's ink 6.1 x 10.2 at (12.0, 12.9) (left) and 6.2 x 10.1 at (13.9, 12.9) (right). **Gap to the nearest tab**: -1: the first and the last visible tab's boxes run 1 px under the arrows (tab boxes 8 apart, 4 visible at a time). **The arrow at the strip's end** (left at the first page left to right, right at the first page right to left, the other one at the last page): `INSENSITIVE`, no fill, its icon under an opacity 0.3 (L #000006 at 0.24 net, D white at 0.3); the other arrow's icon the text colour (L 0.8, D 1). **Hover**: a fill over the whole 32 x 37 box, square (no rounded clip): L #0000060e (fg 7 %), D #ffffff12; **pressed** L #00000621 (fg 16 %), D #ffffff29; the icon's colour unchanged; the same right to left. **`enable-popup`** true: no button or other drawn node is added (the nodes byte-identical to false); the tree gains a hidden `PopoverMenu` (the context menu). `scrollable` false: no arrows, the notebook grows to its 12 tabs (875 wide) | the hover on a disabled arrow (forced flags drew the fill at 0.3; a disabled widget gets no pointer); scrolling motion; the context menu's look | `runs/51794347745/gnome-passes-P8/run{1,2}/{light,dark}_{ltr,rtl}/notebook_scroll__*`, `sheet-*.log` (`notebook_scroll arrows`); run 51794963415 the same | PF §2.11; GN-46 | **new** | `chrome.page_tabs.menu.{x,y,w,h}`, `menu.icon` |
| GN-78 | 22 | the hovered unselected tab's line as composited (GN-46's notebook, "Second" hovered and pressed, a column at the tab's middle; the bar's line under a tab at rest and beside the tabs) | rows 109 to 114 (the tab's last five rows and the page's first; GN-46's rows 73 to 78), L: at rest #fafafb ×4, then **#dcdcdd** (the bar's line), #ffffff (the page); hovered #ececed, **#cfcfd1 #cfcfd1 #cfcfd1**, **#b7b7b9**, #ffffff; D: at rest #222226 ×4, **#434346**, #1d1d20; hovered #323235, **#515153 ×3**, **#6a6a6d**, #1d1d20. Pressed: the same pixels as hovered. The bar's line beside the tabs: #dcdcdd L, #434346 D, as under a tab at rest; under the selected tab the accent line #3584e4 covers rows 110 to 113. The same left to right and right to left, in GTK's render and the shell's screenshot, and in GN-46's local captures. The nodes: the bar's line a 1 px bottom border of the header, #0000061f L / #ffffff26 D (fg 15 %), drawn first; the hover a fill #0000060e / #ffffff12 over the tab's box and a 4 px fill #0000061f / #ffffff26 on its last rows. **Computed** (straight alpha over the window's #fafafb / #222226): the line at rest 219.6 / 66.9; the hover fill 236.3 / 49.6; the line over the hover fill 207.6, 209.4 blue L (drawn 207, 209) and 80.2, 83.4 D (81, 83); on the bar's line row 182.3 L (183), 106.2, 108.9 D (106, 109): the translucent fg 15 % reproduces every pixel within 1 level. **An opaque colour does not**: the same line is #dcdcdd over the window and #cfcfd1 over the hover fill (L; D #434346 and #515153), so the preset's opaque `roles.window.border` #dcdcde (L) drawn over the hover fill would be 13 levels light | (none) | `runs/51794347745/gnome-passes-P8/run{1,2}/{light,dark}_{ltr,rtl}/notebook__{rest,tab2_hover,tab2_pressed}.{png,screen.png,nodes.txt}`; `probe/out/sheet/run1/{light,dark}_normal_t1{,_rtl}/notebook__*.png` | GN-46 | **new**: the line is fg 15 % translucent; **refutes** stating it with the opaque `window.border` | `tab` (hover line) |
| GN-79 | 22 | the tab's height at a large text (GN-46's notebook at `text-scaling-factor` 2.0: Adwaita Sans 29.333 px) | at text scale 1 the label's line is 18 and its box **30** (the tab's content 30 high), the tab 37 = 3 + 30 + 4; at text scale 2 the line is **36**, the label's box 36, the tab **43** = 3 + 36 + 4 (label at 3 from the tab's top), the bar 43; tabs 85, 130, 96 wide (label + 24), still 8 apart; the same light and dark. So 30 is a floor on the tab's content height, the padding stays 3 / 4, and the tab is its line + 7 once the line passes 30 | right to left at text scale 2 (the pass ran left to right there; at scale 1 the heights are the same in both directions) | `runs/51794347745/gnome-passes-P8/run{1,2}/{light,dark}_t2/notebook__rest.tree.json`, `sheet-{light,dark}_t2.log`; run 51794963415 the same | GN-46 | **confirms** the 37 floor (3 + 30 + 4) and the padding 3 / 4 | `tab.tab` min height, padding |
| GN-80 | 22 | the split of the bar's 8 px at each end (GN-46's notebook: 3 tabs, `tab-expand` on every tab so they fill the bar, and off; per `tabs` node and tab: its box, its box in its own coordinates (GTK's widget origin is the content box's corner), its content size, `get_allocation()` and `gtk_widget_measure`) | expanded: tab boxes 99, 122, 105 wide; the first starts **8** after the bar's leading edge and the last ends **8** before its trailing edge, left to right and right to left, light and dark. The `tabs` node: box 358 x 37, its own box at x -4 with content 350: **4** on each side inside it (no border node is drawn by it). Each tab: its allocation is its box + **4** on each side (first tab: allocation x 0 at the content's edge, box at 4; allocation 107 wide for a 99 box; the last tab's allocation ends at the content's end, its box 4 before it); `gtk_widget_measure` of a tab is its natural box + 8 (63 for a 55 box). So each end is **4 of the `tabs` node's own + 4 of the tab's margin**, and the 8 between tabs is two margins; natural (not expanded) the same 8 at the leading end and the rest free at the trailing end | why the `tabs` node's own measure is 222 x 34 (the tabs' measures add to 216; its box is 358 x 37, its allocation 356 x 34): read, not explained | `runs/51794963415/gnome-passes-P8/run{1,2}/{light,dark}_{ltr,rtl}/notebook_{fill,natural}__rest.tree.json`, `sheet-*.log` (`notebook measure`) | GN-46; PF §2.11 | **new**: 4 + 4, not 8 + 0 | `tab.bar` padding, `tab.item_gap` |

## G. GN-49, copied from rows.md (core round 74, 2026-12-25)

Copied word for word from the work folder's `platform-measure/gnome/rows.md` for `list.grid_shown`, its row alone (the summary's index row, which the first copy brought along, left out in core round 75).

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-49 | 25 | lists | GtkListBox plain: rows 22 (text scale 1.5: 31), selected accent 25 % (#3584e440), selected hover accent 32 % (#3584e452), pressed #00000610 (6 % net); `.rich-list` rows 48; `.boxed-list`: card radius 12 with the card shadows (GN-53), rows 54 to 55, 1 px row lines #00000612 (7 % net); GtkColumnView: header 30 with Bold 9.02 pt at #00000652 (L, 32 % net), rows 34, column lines 1 px fg 15 %, the sort arrow 10.2 x 6.2 at 0.128 opacity; the keyboard-focused row: the 2 px ring inside the row (radius 0) | `selected_edge_fills` (no grid with selection read), icon sizes in list rows | `S(L)`, `S(D)`, `S(T15)` | PF §2.15; E (backlog 2530), E (KDE K721) | **new** | `list` |

### GN-49 read again from the dumps (core round 74, 2026-12-25)

The sheet's `columnview` case (`probe/sheet.py`: a `Gtk.ColumnView` 320 x 180 at (40, 40) of a 400 x 260 window, two expanding columns "Name" and "Size", four rows, a `SingleSelection`) draws its states in turn: `rest` as made, then `sorted_asc`, `sorted_desc`, and `separators` after `set_show_column_separators(True)` and `set_show_row_separators(True)`. Read from `out/sheet/run{1,2}/{light,dark}_normal_t1/columnview__{rest,separators}.{nodes.txt,png}`:

- **At rest, the two properties at their defaults, no line between the rows and none between the columns.** The nodes hold no row border; each cell of the second column has a 1 px left border whose colour is `rgba(0,0,0,0)`. In the PNG the column x 150 runs white (#ffffff light, #1d1d20 dark) from the header's foot to the view's, broken only by the selected first row's fill (#cce0f8 / #233751, y 70 to 103); the row y 120 has no line at the column edge (x 203). The same in both runs, light and dark.
- **With both set**, each row has a 1 px top border, `rgba(0,0,6,0.12)` light and `rgba(255,255,255,0.15)` dark (fg 15 %: the window text, #000006 at 0.8 light and #ffffff dark, at 15 %, so 0.12 net light), drawn #e0e0e1 / #3f3f41 at y 70, 105, 140 and 175 (the first row's top included); each cell of the second column a 1 px left border in the same colour (#b3c5db over the selected row at x 203). These are GN-49's "column lines 1 px fg 15 %".
- So adwaita's table shows no grid as made: `list.grid_shown` false (core round 74).

### GN-49: no stripe under the rows (core round 75, 2026-12-25)

Read from the same dumps, `columnview__rest` and `listbox_plain__rest` (a plain `Gtk.ListBox`, its first row selected), both runs, light and dark:

- **The nodes**: one `color` node under the view, #ffffff light and rgb(29,29,32) dark, and one per-row fill only, the selected row's `rgba(53,132,228,0.25)` (320 x 34 in the column view); no other row, odd or even, has a fill node.
- **The PNGs**, down x 100: the column view #ffffff (y 40 to 69), #cce0f8 (the selected row, y 70 to 103), #ffffff (y 104 to 219) light, and #1d1d20, #233751, #1d1d20 dark; the list box #cce0f8 (y 40 to 61) then #ffffff (y 62 to 127) light, #233751 then #1d1d20 dark. The same in both runs.
- So neither view draws alternate rows: adwaita's alternate row states no fill (`Paint::None`, core round 75), and a selected row is the accent at 25 % over the view alone (#cce0f8 / #233751), with no stripe under it.
