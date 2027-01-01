# GNOME black-box rows the adwaita preset cites (GN-13, GN-46, GN-48, GN-49, GN-51, GN-52, GN-76 to GN-81)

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
| GN-52 | 28, 29, 30 | status bar, drop-down, toggle group | status bar: 30 high, text at 10 from the edge, no line or separator; drop-down: 72 x 34 button, radius 9, fill fg 10 %, Bold 11 label at 10, the arrow (GN-18) 16 wide at the end, 6 after the label; its list: rows 36 (GN-28), the popover as GN-55; AdwToggleGroup: toggles 28 high inside the group (the focus ring 2 px outside the toggle (GN-93.4; this row said inside), radius 8, GN-15) | the drop-down's open state | `S(L)` | PF §2.24; spec §2.2 | **new** | `status_bar`, `combo_box`, `segmented_control` |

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

## H. GN-81, copied from gn81-rows.md (core round 77, 2026-12-25)

Copied word for word from the work folder's `platform-measure/gnome/gn81-rows.md`, its headings one level down. Its paths are relative to `platform-measure/gnome/`; a path starting `run{1,2}_` lies under `probe/out/gn81/`.

Measured 2026-12-25 from 21:55:53 to 22:01:01 CET (the four logs' `date` lines), on this machine, GTK 4.24.2,
libadwaita 1.10.0, PyGObject 3.58.1 (each log's `versions` line). Light, scale 1, text scale 1, left to right and right
to left, each twice (run 1 and run 2 at once on displays :81 to :84). Load average 188 at the start and 147 at the end
(`uptime`, 32 threads), so times are read to the frame clock's 16.7 ms frames at best and many are stretched (GN-81b).

**Set-up.** `probe/gn81.py` through `probe/run.sh` (section A's harness): a private Xvfb 1400 x 1000, no window
manager, no compositor, `env -i`, private HOME and XDG folders (`probe/env/gn81-8N/`), own `dbus-run-session`, everything
under `nice -n 19 ionice -c3`, GNOME's GTK settings (GN-1, `common.py`). The window holds a button "Outside" and GN-77's
notebook: `Gtk.Notebook`, `scrollable` true, 12 pages "Page N" with tab labels "Tab 1" to "Tab 12", `set_size_request(360, 120)`,
held at 360 by an `Adw.Clamp` (360 x 120 in the logs), `enable-popup` false (the default). Right to left through
`Gtk.Widget.set_default_direction` before the widgets are built. With no window manager the right-to-left window was
placed at x -439 (`window_placed` line), so the probe moves it to (0, 0) with `xdotool windowmove` and checks the
coordinates with a real click on "Outside" before anything else (`outside_clicked`, all four runs).

**Input and reads.** Real input through xdotool (XTEST) on the private display: `click 1/2/3` on an arrow's middle,
`mousedown 1` held 4 s then `mouseup 1`, `click 4/5/6/7` (one wheel notch up, down, left, right), `key Left`, `Right`,
`ctrl+Page_Up`, `ctrl+Page_Down`, `Home`, `End`. Before each action: page 1 for 0.7 s, then the start page (1, 6 or 12)
for 0.9 s, so the strip's place depends only on the start page; the focus on "Outside" (mouse actions) or
`nb.grab_focus()` (keys and the second set of left clicks); the pointer off the window. Read through GTK's public API:
`get_current_page`, the `switch-page` signal with its monotonic time, `Gtk.Window.get_focus()` and `notify::focus-widget`,
every tab widget's `get_mapped()` and `compute_bounds(notebook)` (x below in the notebook's own coordinates, GN-80),
the arrows' sensitivity and state flags; after **every painted frame** (the frame clock's `after-paint`, frames kept
coming by a tick callback) the page, the mapped tabs with their x and the x of every tab label's text node as the
notebook draws it (`Gtk.WidgetPaintable` + `flat.py`); a scroll controller on the window (capture phase, not claiming
the event) to see that wheel events arrive. The tab with the notebook's keyboard focus is read from the drawing: the
notebook's nodes with the window's `focus-visible` set on less those with it off; the extra border node
(`#0461be..`, the focus ring) lies over one tab. After each action the window's render is saved (`NNN_<action>.png`,
`.nodes.txt`).

**Agreement.** All four runs exited 0 with 0 errors. Run 1 against run 2 (`brief.txt`: every action's page before and
after, page changes, focus widget, ring tab, tabs shown before and after, strip shift in tabs and px): **left to right
identical** (72 of 72 actions); **right to left 71 of 72**, the one difference a missing ring read (run 2, a hold on
the disabled arrow at the last page: no extra node; run 1 reads tab 12, the current tab). The times differ from run to
run (GN-81b gives every reading).

**Black box.** No GTK or libadwaita source or stylesheet was read; no documentation was needed.

#### GN-81 summary

| row | what | answer | settled? |
|---|---|---|---|
| GN-81a | one left click on an arrow | changes the current page by one, on the press; the strip moves only if the new tab was not shown, by whole tabs, to put it in the edge slot; the keyboard focus goes to the notebook, its focus tab the new current tab | yes |
| GN-81b | the arrow held | repeats a page at a time: first step on the press, the next about 500 ms later, then about every 250 ms; stops at the first or last page | yes (times stretched by load: floor 500.4 / 249.8 ms) |
| GN-81c | middle and right click on an arrow | middle: nothing but the focus; right: a jump to page 1 (back arrow) or 12 (forward arrow) | yes |
| GN-81d | the wheel over the tab strip | nothing: no page change, no strip motion (the window receives the events) | yes (not over the arrows) |
| GN-81e | the keys with the focus on a tab | Left / Right change the page (mirrored right to left) and wrap; Ctrl+PageUp / PageDown change it in tab order and wrap; Home / End to page 1 / 12 | yes |
| GN-81f | animated or a jump | a jump: every change is drawn whole in one frame | yes |

#### GN-81 rows

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-81a | 22 | one left click (press and release) on each overflow arrow, from page 1, 6 and 12, the focus first on a button outside and then on the notebook | **Which arrow does what:** the arrow on the side of tab 12 goes forward, the other back: left to right the right arrow (+1) and the left (-1), right to left the left arrow (+1) and the right (-1). **Page:** from 1, forward to 2, the back arrow (insensitive) nothing; from 6, back 5, forward 7; from 12, back 11, the forward arrow (insensitive) nothing. Never wraps. The page changes **on the press**: in GN-81b the `switch-page` came 10 to 252 ms after the `mousedown` call (the xdotool process included) and 4 s before the release. **Focus:** `Gtk.Window.get_focus()` becomes the `GtkNotebook` itself on every click, a click on an insensitive arrow included; the arrows report `focusable` and `focus-on-click` true but never became the focus widget; the tabs (`GtkGizmo`, CSS `tab`) are not focusable. The notebook's focus tab, read from the ring with focus-visible forced on, is the **new current tab** (2, 5, 7, 11; 1 or 12 after a click on an insensitive arrow). After a click focus-visible is false, so no ring shows. The same from either focus start. **Strip:** 4 tabs shown (mapped) at a time, the others unmapped. At page 1 tabs 1 to 4, at 6 tabs 3 to 6, at 12 tabs 9 to 12. The strip moves only when the new current tab is not among the shown: from 6 forward to 7, tabs 3 to 6 become **4 to 7**, one tab; tabs 4, 5, 6 move **76 px** toward the start (left to right x 106, 183, 259 to 30, 107, 183; right to left 183, 107, 30 to 259, 183, 107: +76, +76, +77), tab 7 comes in at the end slot. 6 to 5, 12 to 11 and 1 to 2: no motion | the click's own latency without the xdotool process; dark, high contrast, scale 2; Wayland or a compositor; a drag off the arrow before the release | `probe/out/gn81/run{1,2}_{ltr,rtl}/log.txt`, `analysis.txt`, `brief.txt`, `0NN_click left arrow*.png` | GN-77 | **new** | the notebook overflow's behaviour (no model field chosen here) |
| GN-81b | 22 | the left button held 4 s on each arrow, from page 1, 6 and 12 (6 holds a run, 4 runs) | **Repeats.** The first page step on the press; the **first repeat 500.4 to 574.0 ms** after it (16 readings: 503.3, 510.9, 500.4, 574.0; 500.9, 504.3, 501.3, 506.6; 523.5, 504.7, 505.7, 504.3; 504.0, 505.0, 553.5, 500.4, runs 1 and 2 left to right, then right to left; 13 of 16 within 500.4 to 510.9); then **every 249.8 to 585.7 ms** (100 readings; median per run 251.2, 250.9, 251.9, 253.2; 75 of 100 within 250.0 to 260; the long ones in runs with frame gaps up to 667 ms under the load). So about 500 ms to the first repeat and about 250 ms after, not read finer than the load allows. **Each repeat one page**; the strip follows as in GN-81a: forward from 1, pages 2, 3, 4 with no motion, then one tab per step (shown 2-5, 3-6 ... 9-12); back from 6, pages 5, 4, 3 with no motion, then 2-5 and 1-4. **Stops** at page 12 going forward and at page 1 going back, where that arrow turns insensitive; nothing more until the release (last step at 1.3 to 3.7 s after the press, release at 4.0 to 4.2 s). Held on an insensitive arrow: nothing (only the focus moves to the notebook). Focus and ring as GN-81a: the notebook, the last current tab | the times on an idle machine (load average 147 to 188 on 32 threads at the runs' start and end); a hold that leaves the arrow | `run{1,2}_{ltr,rtl}/analysis.txt` (`hold:` lines: switch times after the mousedown, intervals), `log.txt` (`switch_page` with monotonic times, `mouseup`) | GN-77 | **new**: delay about 500 ms, interval about 250 ms | the overflow arrows' repeat (no model field chosen here) |
| GN-81c | 22 | a middle click (button 2) and a right click (button 3) on each arrow, from page 1, 6 and 12 | **Middle:** no page change and no strip motion on any arrow from any page, both directions; the focus moves to the notebook, its ring on the current tab. **Right:** the back arrow **jumps to page 1**, the forward arrow **to page 12**, at once (one `switch-page`, no pages between); left to right from 6: back to 1 (tabs 1-4 shown, tabs 3 and 4 move +151 / +152 px), forward to 12 (tabs 9-12); from 1 forward to 12, from 12 back to 1; on an insensitive arrow nothing. Right to left the same with the arrows mirrored (left = forward: from 6 to 12; right = back: from 6 to 1, tabs 3 and 4 -153 / -152 px). No menu is shown (`enable-popup` false). Focus to the notebook, ring on the new current tab | a right click with `enable-popup` true | `brief.txt` (`click middle`, `click right` lines), `0NN_click middle*.png`, `0NN_click right*.png` | GN-77 | **new**: right click = first / last page | the overflow arrows' secondary clicks (no model field chosen here) |
| GN-81d | 22 | one wheel notch up, down, left and right (X buttons 4 to 7) over the middle of the second shown tab and over the gap between the second and third, from page 1, 6 and 12 | **Nothing**: no page change, no strip motion, no focus change, in all 24 cases a run, both directions. The window's own scroll controller saw each notch as one event in wheel units, `dy` -1 / +1, `dx` -1 / +1 (24 a run), so the events reached the window and the notebook made no use of them | the wheel over the arrows themselves; smooth (touchpad) scrolling | `log.txt` (`wheel_at`, `scroll_event`), `brief.txt` (`wheel` lines) | GN-77 | **new**: the wheel does not page or scroll the strip | (none) |
| GN-81e | 22 | the keys with the keyboard focus on the notebook (`grab_focus`, ring on the current tab): Left, Right, Ctrl+PageUp, Ctrl+PageDown, Home, End, from page 1, 6 and 12 | **Every key changes the current page**, not only the focus tab; the ring follows the current tab. **Left / Right**, left to right: Right +1, Left -1; right to left mirrored (Left +1, Right -1). They **wrap**: left to right Left from 1 goes to 12 and Right from 12 to 1 (right to left: Right from 1 to 12, Left from 12 to 1). **Ctrl+PageUp** -1 and **Ctrl+PageDown** +1 in tab order in both directions, and **wrap** too (PageUp from 1 to 12, PageDown from 12 to 1). **Home** to page 1, **End** to page 12, both directions. The strip as in GN-81a: from 6, +1 shows 4-7 (-76 px left to right, +76 / +77 right to left), -1 no motion; Home shows 1-4 (+151 / +152 px; -153 / -152 right to left), End 9-12; a wrap jumps to 9-12 or 1-4. One ring read failed: End from page 1 left to right gave no extra node in either run; the window's render saved at that point (focus-visible on) shows the ring on Tab 12 | whether a key leaves the ring visible: the probe sets focus-visible itself for the ring read, so this was not read cleanly; Tab and Shift+Tab; Ctrl+Alt+PageUp; the keys with the focus on an arrow (a click never put it there) | `brief.txt` (`key` lines), `0NN_key *.png` (`061_key End from first.png` for the ring) | GN-77 | **new**: Left/Right and Ctrl+PageUp/PageDown wrap; arrow clicks do not | the notebook's keys (no model field chosen here) |
| GN-81f | 22 | whether the strip's motion is animated: the mapped tabs, their x and the tab labels' x as drawn, read after every painted frame from 100 ms before the input to 1.2 s after (5.2 s for a hold) | **A jump.** In every action of all four runs (72 a run) the painted state changed **exactly as many times as the page changed** (61 page changes a run, 0 painted changes without one): each change, the strip's shift included, is drawn whole in the frame of the switch, with **no intermediate label position** in any frame. The frame clock ran at a median 16.7 ms between frames (about 6,000 frames a run), so a motion over two frames or more would have been seen. The labels' drawn x: left to right page 1 46, 120, 197, 274, page 6 45, 121, 198, 275, page 12 43, 116, 195, 271 (the tabs differ in width) | the hover or press fades of the arrows (GN-77 read their colours, not their timing) | `log.txt` (`frame`, `frame_times` lines), `analysis.txt` (`frames:` lines) | GN-77 | **new**: no animation | (none) |

## H, continued. GN-82, copied from gn82-rows.md (core round 78, 2026-12-26)

The notebook's held arrow when the pointer leaves it (GN-81b's hold).
Measured 2026-12-26: run 1 and run 2 at once, 04:13:38 to 04:15:00 CET (`date` around the runs; each log's `date`
line reads 04:13:40). GTK 4.24.2, libadwaita 1.10.0, PyGObject 3.58.1 (each log's `versions` line). Light, scale 1,
text scale 1, left to right only. Load average 85.7 at the start and 91.8 at the end (`uptime`, 32 threads), so times
are read to the frame clock's 16.7 ms frames at best, and some are stretched (GN-82a). Asks: the coordinator's Q59 brief,
item b. The account is `reviews/report-probe-q59.md`.

**Set-up.** `probe/gn82.py` through `probe/run.sh` (section A's harness, as GN-81), `XVFB_SCREEN=1400x1000x24`, on
displays :81 and :82. Each run has a private Xvfb with no window manager and no compositor, `env -i`, private HOME and
XDG folders (`probe/env/gn82-8N/`, removed after the runs), its own `dbus-run-session`, everything under `nice -n 19
ionice -c3`, and GNOME's GTK settings (GN-1, `common.py`).

The window is GN-81's, unchanged: a button "Outside", then GN-77's notebook. That is a `Gtk.Notebook` with
`scrollable` true, 12 pages with tab labels "Tab 1" to "Tab 12", `set_size_request(360, 120)`, held at 360 by an
`Adw.Clamp`, `enable-popup` false. The window was placed at (0, 0) and checked by a real click on "Outside". Arrow 0
(the left, back arrow) is at (20, 65, 32, 37) in the window and arrow 1 (the right, forward arrow) at (348, 65, 32, 37).
Each is pressed at its middle, (36, 83) and (364, 83).

**Input and reads.** Real input through xdotool (XTEST) on the private display: `mousedown 1` on the arrow's middle,
`mousemove` with the button held, `mouseup 1`. Before each case: page 1 for 0.7 s, then the start page for 0.9 s, the
focus on "Outside", and the pointer on the arrow for 0.4 s (so the arrow is hovered before the press).

Read through GTK's public API:
- the current page and the `switch-page` signal with its monotonic time;
- both arrows' state flags and sensitivity;
- a capture-phase `Gtk.EventControllerMotion` on the window, which logs every motion event, and the window's enter
  and leave;
- an `EventControllerMotion` on each arrow, which logs its enter and leave;
- after **every painted frame** (the frame clock's `after-paint`, frames kept coming by a tick callback): the page,
  both arrows' flags, and each arrow's drawn nodes (`Gtk.WidgetPaintable` of the arrow, flattened by `flat.py`).

The window's render is saved after each case (`NNN_<case>.png`, `.nodes.txt`).

**Cases** (ms after the `mousedown` call; the forward arrow from page 1 unless named):
- **move off and back**: off at 800 ms, back on at 2000, release on the arrow at 3000. Off means one of:
  - `tab`: the middle of the shown tab next to the arrow (314, 83);
  - `page`: the middle of the page area (200, 154);
  - `away`: off the window (1300, 900);
  - `other`: the other arrow's middle (36, 83).
- the same with `tab` on the **back** arrow from page 12, off at (83, 83);
- **off early**: off (`tab`) at 200, before the first repeat, back at 1700, release at 2700;
- **release off**, at `tab` and at `away`:
  - short: off at 150, release at 350;
  - long: off at 800, release at 1500;
- controls: release on the arrow at 350 and at 1500.

**Agreement.** Both runs exited 0 with no error. Run 1 against run 2 (`out/gn82/run{1,2}/brief.txt`: every page
step and the phase it fell in, the held arrow's flags and fill per phase, the steps after the release) gives the same
answer to all three questions in all 12 cases. They differ only in timing under the load: which step lands just before
or after a move, how soon page 12 (or 1) is reached, and the frames a fade lands on. In run 1 the back-arrow case's
first repeat came at 696.8 ms, so that hold reached page 2, not page 1, before its release.

**Black box.** No GTK or libadwaita source or stylesheet was read; no documentation was needed.

#### GN-82 summary

| row | what | answer | settled? |
|---|---|---|---|
| GN-82a | the held arrow's repeat when the pointer leaves it and comes back | **goes on**: no stop, no pause; the cadence (500 ms to the first repeat, then about 250 ms) runs on unchanged off the arrow and back on it | yes (timing stretched by load) |
| GN-82b | the arrow's look while the pointer is off it, button held | **keeps its pressed look**: flags `ACTIVE\|PRELIGHT`, fill #00000621 (the pressed fill), until the release or until it turns insensitive at the last page | yes |
| GN-82c | a release off the arrow | **steps no page**. The step was the press's; a release on the arrow steps none either. After a release off, the arrow has neither `ACTIVE` nor `PRELIGHT` and its fill fades to none | yes |

#### GN-82 rows

| # | part | property | measured | not measured | files | row | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| GN-82a | 22 | the left button held on an overflow arrow while the pointer moves off it (onto the next tab, the page area, the other arrow, off the window) and back, with the button held throughout; 6 such holds a run, 2 runs | **The repeat goes on off the arrow, unchanged, and coming back changes nothing.** **Off phase** (from the motion event GTK received at the off point to the motion back): run 1: 5, 5, 6, 5, 5, 5 page steps (`tab`, `page`, `away`, `other`, back arrow, off early); run 2: 4, 4, 4, 4, 5, 5. Each step is one page; the strip follows as in GN-81a. **Back on**: the steps go on until page 12 (or 1) turns the arrow insensitive, or until the release. **No restart of the delay**: run 1 `tab`: the step before the move at 775.5 ms, the move received at 838.0, the next step at 1028.0 (252.5 after the previous one); back received at 2045.3, steps at 2029.1 and 2279.3 (250.2). Off early: the pointer left at 241 ms, before the first repeat, and the first repeat came at 529.9, 501.9 after the press's step (run 2: 503.9), off the arrow. **The cadence**: first repeat 500.4 to 503.9 ms after the press's step in 17 of 18 holds that repeated (both runs; one 696.8 under the load); later intervals mostly 250 to 260 ms. Load stretches reach 464.1, and once a 526.8 was followed by a 141.8, on and off the arrow alike. The same off the window (`away`), where the pointer is outside the window: GTK still received the motion (the window's capture controller saw (1300, 900)) | the times on an idle machine; right to left; scale 2; Wayland or a compositor; a press that starts off the arrow and slides onto it | `probe/out/gn82/run{1,2}/log.txt` (`switch_page`, `motion`, `do` lines), `analysis.txt` (per case: actions, GTK's received motion, page steps with times, intervals, phases), `brief.txt` | GN-81b | **new**: the hold ignores where the pointer is | the overflow arrows' repeat (no model field chosen here) |
| GN-82b | 22 | the held arrow's state flags and drawn look while the pointer is off it, read after every painted frame | **The pressed look stays.** In every frame of every off phase (10 cases with an off phase, 2 runs) the held arrow's flags are **`ACTIVE\|PRELIGHT`**. Its full-box fill (a colour node 32 x 37 at (0, 0)) is **#00000621**, the same as pressed on the arrow, and its icon keeps opacity 0.8. Hovered before the press: `PRELIGHT`, fill #0000060e. On the press the fill rises from #0000060e to #00000621 within about 200 ms (frames at 16 to 216 ms), and it stays there off the arrow. The look changes only when the arrow turns **`INSENSITIVE`** at page 12 or 1 (fill fading to none, icon opacity 0.24, GN-77's disabled arrow), or at the release. **No crossing during the hold**: the arrow's own motion controller reported no leave while the button was held, although GTK received each move. Its leave came at the release, 1.4 to 9.0 ms after the `mouseup` call returned, in the 4 release-off cases of each run; off the window, the window's leave came then too | whether a style (dark, high contrast) draws the held-off arrow differently | `log.txt` (`frame` lines: page, both arrows' flags, look ids; `look` lines: each look's nodes; `arrow_leave`, `window_leave`), `analysis.txt` (`phase … held arrow` lines), `brief.txt` (`phase off: flags …; fill …`), `0NN_off * and back *.png` | GN-77 (hover and pressed fills) | **new**: pressed look kept off the arrow | the overflow arrow's pressed state (no model field chosen here) |
| GN-82c | 22 | the release with the pointer off the arrow: after a short press (off at 150 ms, release at 350) and after the repeat ran (off at 800, release at 1500), the pointer on the next tab or off the window; controls released on the arrow at 350 and 1500 | **A release off the arrow steps no page**: 0 steps in the 1.2 s after the release in all 4 release-off cases, both runs (short: page 2 only, the press's step; long: 2 to 7, the last step before the release). The controls show the same for a release on the arrow: 0 steps after it (short: page 2 only), so the page step belongs to the press (GN-81a), not the release. **After a release off**: flags drop to **none** (no `ACTIVE`, no `PRELIGHT`) within 50 ms of the `mouseup` call's return, and the fill fades from #00000621 to none in 183 to 250 ms (11 to 15 frames). **After a release on**: flags `PRELIGHT`, and the fill fades to the hover fill #0000060e. **All 12 cases**, the move-and-back ones included (released on the arrow): 0 steps after the release in both runs | a release over the other arrow; a release after the arrow turned insensitive was read (the move-and-back cases reaching page 12) and stepped nothing | `analysis.txt` (`within 1200 ms after the mouseup call: 0 page steps`, `phase released` lines), `brief.txt` | GN-81a (the step on the press) | **new**: no step on a release, on or off the arrow | the overflow arrows' click (no model field chosen here) |

## I. GN-46's `$border_color` lines, read again from the dumps (core round 77, 2026-12-25)

Read from `out/sheet/run{1,2}/{light,dark}_{normal,hc}_t1/` (the high-contrast passes `*_hc_t1`), both runs alike:

- **At normal contrast** the separator (`separator__rest`, a color node), the paned's line (`paned__rest`), a GtkFrame's
  1 px border (`frame__rest`), the notebook's frame and the line under its tabs (`notebook__rest`), the menu bar's line
  (`menubar__rest`), the column view's separators (`columnview__separators`) and the outline of an unchecked check box
  and radio button (`check_off__rest`, `radio_off__rest`, an inset shadow) are rgba(0,0,6,0.12) light and
  rgba(255,255,255,0.15) dark: the window text (rgba(0,0,6,0.8), #ffffff) at 15 %.
- **Under high contrast** every one of them, and the boxed list's 1 px outline and the line under its rows
  (`listbox_boxed__rest`, 0.03 and 0.07 light at normal contrast) and the menu's separators (`menu__open@popup0`), is
  rgba(0,0,6,0.4) light and rgba(255,255,255,0.5) dark: the window text at 50 %. `frame__rest`'s PNG reads the line
  #dcdcdd / #434346 at normal contrast and #969699 / #919193 under high contrast, over the window's #fafafb / #222226.
- **Not carried over** (other values high contrast changes, read in the same diff): a 1 px inset line at 50 % of the
  text on push buttons (rest, hover, pressed, disabled, focused), flat buttons hovered and pressed, text entries,
  drop-downs, spin buttons, progress bars, toggle groups and the tool bar's buttons; a destructive
  button's inset in its own colour (a suggested button has none, GN-88.4); an unchecked check box's or radio button's hovered and pressed outline at 0.48 of
  the text (0.16 and 0.2 at normal contrast); the switch's, the scale's and the classic scroll bar's alphas; dimmed
  labels at opacity 0.9 (0.55); the ring of a menu's radio item at 0.64 (0.24; GN-88.5); a popover's outer line
  rgba(0,0,6,0.4) (rgba(0,0,0,0.05)); a card's outline 0.4 (0.03); the spin button's inner lines 0.4 (0.08).
- The unchecked check box's outline is an inset shadow of spread 2 at both contrasts.
