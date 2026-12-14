# v0.8.4 (GNOME, Windows, macOS; showcases, documents, scripts): specification

Status: written 2026-12-14, not yet approved. It holds what is settled now. It is looked through once
more when 0.8.3 is out and 0.8.4 is about to be built, with what 0.8.3 really built and what the
runs of §7 gave. The plan is [todo_v0.8.4_desktops-plan.md](todo_v0.8.4_desktops-plan.md).

It builds on the [rationale](todo_v0.8.3_correct-values-rationale.md) (C1 to C14) and on
[0.8.3's specification](todo_v0.8.3_kde-spec.md) ("the shared specification"): its four rules for every
lane, its model additions (§2), its way to state and draw shadows (§4) and its release check (§5) hold
here unchanged and are not repeated. The means 0.8.3 found for each toolkit are in its parts for
[gpui](todo_v0.8.3_kde-spec-gpui.md), [egui](todo_v0.8.3_kde-spec-egui.md) and
[iced](todo_v0.8.3_kde-spec-iced.md).

A row is named by its file and key: GNOME 3.6, Windows X11, macOS 100, backlog 5892, exceptions 583,
limits L27 (the line in `limits.md`, as in the shared specification). An error whose row already says
all has no text here beyond its place in §10.

## 1. Scope

A row belongs to 0.8.4 where its column `release` names 0.8.4, or where it stands in
[gnome.md](todo_v0.8.3_correct-values-facts/gnome.md),
[windows.md](todo_v0.8.3_correct-values-facts/windows.md) or
[macos.md](todo_v0.8.3_correct-values-facts/macos.md) with a verdict WRONG, CHOICE (as C2 settles it) or
NO SOURCE (as C5 settles it). Of a row with several releases only the part of these platforms is
built.

| file | rows | of these |
|---|---|---|
| gnome.md | 81 | 67 WRONG, 8 CHOICE, 6 NO SOURCE |
| windows.md | 64 | 38 WRONG, 18 CHOICE, 8 NO SOURCE |
| macos.md | 87 | 47 WRONG, 19 CHOICE, 21 NO SOURCE; six of them (63, 67, 79, 91, 99, 114) only point at another row |
| backlog.md | 135 | 105 errors, 30 to be measured; 98 belong to 0.8.4 alone |
| exceptions.md | 74 | 67 errors, 7 a toolkit's rounding; 39 belong to 0.8.4 alone |
| limits.md | 73 | 52 errors, 21 to be measured; 56 belong to 0.8.4 alone |
| all | 514 | each has its unit in §10 |

Two parts have no row yet, because nobody has written their values down: Increase Contrast on macOS
(C8; the readings exist) and the preset for macOS 27 (C14). Their rows are the first work of units F2 and
M4.

**Decisions that apply:** C2 (which source wins; its tables of departures settle every CHOICE row), C3
(Windows' text), C4 (derived from the user's accent), C5 (measure, then state nothing), C6 (additions
only), C7 (the release check; its check 4 begins here), C8 (contrast), C10, C11 (what connectors must
accept and draw), C13 (errors below the widget; the Windows title bar), C14 (macOS 27).

**Versions** (newest stable, looked up 2026-12-14): WinUI 2.7.2; libadwaita 1.10.0; GTK 4.24.2; macOS
15, 26 and 27.0.1 on GitHub's machines. Their macOS 14 is gone since 2026-11-02 (`screenshots.yml` names the
notice), so what is known of 14 is what its earlier runs hold. The Windows Community Toolkit's newest stable
package is 8.3.261208 (NuGet, looked up 2026-12-14; its repository's tags show only previews of 8.3). The
rationale's comparison found no difference to 8.2 for a horizontal `Segmented`; unit F1 reads the sizer and the
card at 8.3 again. Compared between 2.5.1 and 2.7.2 for this document: the font code C3 needs and the
resource files of check box, combo box, text box and tab; all five are identical.

## 2. Additions to the model

All are new fields, methods or variants. Each comes with its patch, its place in theme files (optional
there, so that a file written for 0.8.2 still loads), the snapshots and `docs/property-registry.toml`.

### 2.1 New parts and fields

| addition | type | filled by | for |
|---|---|---|---|
| `checkbox.container(query)`, `radio.container(query)` | part rules: the indicator and its label together. Its `focus` is the ring round both, its `padding` the room between them and that box, its `corners` the ring's | GNOME, Windows | backlog 5784 |
| `slider.thumb_dot(query)` | part rules; its size per state in `min_size` = `max_size` | Windows | X10 |
| `dialog.button_row` | `PartStyle` | Windows | X2 |
| `combo_box.arrow_area(query)` | part rules: fill, corners, size, margin. `arrow_area_width` stays the width of the column the arrow stands in | macOS 12 to 15 | macOS 112 |
| `splitter.grip(query)` | part rules | Windows, macOS | Windows D23, U28; macOS 77 |
| `tab.separator(query)` | part rules. The rule under the bar needs nothing new: it is the bar's stroke on its lower side | Windows | backlog 118 |
| `segmented_control.indicator(query)` | part rules, as `tab.indicator` | Windows | L204 |
| `spinner.ring_color` | `Option<Color>`: the full ring under the arc, with the arc's width | GNOME | GNOME 3.10 |
| `spinner.spokes` | `Option<SpinnerSpokes>`: `length` and `width` as parts of the diameter, `opacities` one per spoke, so their number too | macOS (iOS in 0.8.5) | macOS 19, 79 |
| `spinner.timing` | `Option<Timing>`; the existing `Timing::Steps(n)` says that the wheel jumps from spoke to spoke | as measured | backlog 385 |
| `FocusIndicator::timeout_ms` | `Option<u32>`: how long the ring stays after the last key. Set by its field; `FocusIndicator::new` keeps its parameters | GNOME (3000) | backlog 2122 |
| `CaretSpec::fade_ms` | `Option<u32>`: how long each edge of a blink fades | macOS (about 120); GNOME, whose caret fades too (to be read) | backlog 1689 |
| `SystemOverrides::tooltip_show_ms` | `Option<u32>` | Windows' reader | backlog 5467 |
| variants of `RequiredValue` | one per number the NO SOURCE rows of the three files name | - | C5 |

`SpinnerKind` (shared specification, §2.2): GNOME and Windows state `Arc`, macOS `Spokes`.

**Marks.** `ResolvedTheme::marks` (shared specification, §2.4) is filled for the three platforms. WinUI
draws its check mark and its chevron as animated pictures whose code is in its repository, so
`MarkShape::Lines` should hold them. Two things are added only where a fact asks for them:

- `MarkShape::Filled { outlines }`, closed outlines of points, for a mark that is no line of one width.
  A mark that exists only as a glyph of the platform's font is not copied: it is drawn from that font,
  where the font is.
- `combo_box.chevron_shape: Option<MarkShape>`, which beats `marks.arrow` for that part. macOS needs it:
  its pop-up has two chevrons (macOS 112), its disclosure arrow one (macOS 98).

**Where the focus ring goes:** round the indicator where the indicator states it (shared
specification, §2.3), else round `container` where that states one, else as today.

**A line outside the box** is a shadow layer with a spread and no blur (C11) for GNOME and macOS.
`windows-11` says the same with `StrokeAlign::Outside`, which the model has already and the connectors
draw since 0.8.3 (L26); it stays so. The public text of `FocusIndicator::stroke` says which of the two the
ring's offset counts from (backlog 5772).

**No addition** for: the width of the scroll bar's handle per style (macOS 117: the builder knows the style
and picks the number), a popover's arrow (`popover.arrow` exists: its size and fill), small and large
controls (`ControlSize` exists in every query; only data are missing, L215).

### 2.2 The fields 0.8.3 adds: what is still to be looked up

0.8.3 gathers them for KDE alone. Unit F1 reads the sources named here, F2 and F3 make the runs; the
answers become rows in a fact file `desktops-more.md` beside the others. What stands here as known
comes from the row named or from the facts of the parked branch `v0.8.0-rc1` (`docs/facts/<platform>/`),
which the unit checks once more at today's version.

| field | GNOME | Windows | macOS |
|---|---|---|---|
| `marks.check` | `_checks.scss` and the picture it names in libadwaita's `assets/` | `CheckBox_themeresources.xaml`, its animated icon and that icon's code | the captures K of 15 and 26; a larger one at 2x if they are too coarse |
| `marks.mixed` | a 12 x 4 bar with round ends in a canvas of 14 (gnome.md, *Backlog questions*) | the same file, its `Indeterminate` state | run RM1, a mixed box |
| `marks.arrow` | `_dropdowns.scss`, `_lists.scss` and the icon they name | `ComboBox_themeresources.xaml`, the animated chevron | macOS 98 (5 x 9), 113; shape from the captures |
| `menu.submenu_arrow` | 16 px at 30 % (gnome.md, *Backlog questions*) | `MenuFlyout_themeresources.xaml`, its sub-item's chevron | run RM2 |
| `menu.check_style`, `check_column_width` | `_menus.scss`, `gtkmodelbutton.c` | `MenuFlyout_themeresources.xaml`, the toggle item | run RM2, a checked item |
| `combo_box.list` | `_dropdowns.scss`, `_menus.scss`: a popover | `ComboBox_themeresources.xaml`, its `PopupBorder` and items | a pop-up's list is a menu: run RM2 |
| `segmented_control.segment_gap` | `_toggle-group.scss` | the Toolkit's `Segmented` panel | the captures K |
| `progress_bar.indeterminate_stripes` | `gtkprogressbar.c`, `_progress-bar.scss` | `ProgressBar.xaml` and its code | run RM6 |
| `spinner.room` | `adw-spinner.c` | `ProgressRing.xaml` | run RM6; stated only where the room is larger than the spinner |
| `dialog.entrance_distance`, `entrance_transition` | `adw-floating-sheet.c`, `adw-dialog.c`; the parked facts have the spring | `ContentDialog_themeresources.xaml`, the state `DialogShowing` | run RM3 |
| `dialog.button_icons` | `adw-alert-dialog.c` and `.ui` | `ContentDialog_themeresources.xaml` | run RM3 |
| `dialog.placement` | centred (gnome.md, *Backlog questions*) | `ContentDialog`'s template and code | run RM3, the alert's frame in its parent |
| `layout.overscroll` | `gtkscrolledwindow.c`, `_scrolling.scss` | `ScrollPresenter`, `ScrollViewer` | `NSScrollView`'s elasticity (Apple's page; its default read in run RM5) |
| `transition` of menu, tooltip and popover panels | `gtkpopover.c`, `gtktooltip*.c`, `_popovers.scss` | `MenuFlyoutPresenter`, `ToolTip` and `FlyoutPresenter`: their opening transitions | runs RM2, RM4 |
| `motion_tokens`, `transition` of parts | the parked facts (buttons, rows, switches 200 ms, ease-out quad) | the parked facts (83, 167, 250 ms, one curve) | the parked facts give 250 ms as the default of a change without its own time; the controls' own times from run RM6 |
| `toolbar.button_takes_focus` | `gtkheaderbar.c`, `_toolbars.scss` | `AppBarButton`'s style | Apple's page on keyboard navigation; run RM7 |
| `list.grid_shown`, `alternate_rows` | no stripes (1.27); grid: `gtkcolumnview.c`'s defaults | no stripes (D18), no table of WinUI's own | run RM5, `NSTableView`'s two defaults |
| `list.ascending_arrow_up` | GTK's column view title and its style in `_column-view.scss` | no table | run RM5, a sorted column |
| `timings`: tooltip gone, shown again (`tooltip_reshow_ms`, `tooltip_reshow_delay_ms`), submenu | `gtktooltip.c`, `gtkpopovermenu.c` | `ToolTipService_Partial.cpp`, `MenuFlyout`'s code | run RM4; macOS 32 has a first reading (8 and 17 ms, 300 ms after the last tip) |
| `sidebar.width` (added here if 0.8.3 did not) | `adw-navigation-split-view.c`, `adw-overlay-split-view.c` | `NavigationView`'s open pane length | run RM5, the side bar of `NSSplitViewItem` |
| `colors.find_highlight` | none in libadwaita's colours (parked facts) | none in WinUI's colours (parked facts) | #ffff00 in both schemes (parked facts) |
| `typography.rendering` | the reader, §3 | none: Windows' own text drawing holds in all three toolkits; F1 checks that | the reader, §5 |

The shadows of a sheet and a toast are the card's and the popover's, as in 0.8.3, unless the source shows
another. A field whose fact is "none" is stated as none where the model can say so, and left out otherwise (C5).

## 3. GNOME

**Values** (units G1, G2): the rows, and C2's paragraph on 3.23. A part gets its own value before a
shared role changes: the slider's and progress bar's track and the scroll bar's handle before
`foreground_muted` (1.2), the side bar's selected row before the selection (1.6).

**Derived from the accent** (G3, C4): link, visited link, both selection tints and the rows' tints under
the pointer are computed by `lay_accent_over` with the functions the builder uses for its own blue, so
that the reader with GNOME's blue gives exactly the preset. That equality is a test, for all nine
accents. The side bar's selection and the spinner stop following it.

**High contrast** (G3): 1.37's table as rules of `Contrast::High`. The same values hold under a palette,
where today pre-mixed fills keep Adwaita's colours (backlog 5777): each fill is computed from the
palette's text colour as the style sheet does, and the status texts take the colour of the preset's rule
only where its contrast holds; where not, black or white, whichever is stronger. A build without
`portal` gives the preset and a diagnostic instead of an error.

**The reader** reads, through the functions it has:

| setting (`org.gnome.desktop.…`) | fills | row |
|---|---|---|
| `interface font-antialiasing`, `font-hinting`, `font-rgba-order` | `typography.rendering` | backlog 31, 2552 |
| `interface accent-color`, where the portal gives none; the name's colour from libadwaita | the accent | 4.3 |
| `interface cursor-theme`, `cursor-size` | `layout.cursor_theme`, `cursor_size_px` | backlog 5892 |
| `wm.preferences button-layout` | `window.caption_layout` | backlog 5892 |

`titlebar-font` is no longer read (4.1). The watcher hears the new keys through the same signal. Before the
rendering settings are used, F1 reads in GTK whether its text still follows them; a setting GTK itself
ignores is not applied. The icon theme applies in both schemes (backlog 1671).

**Desktops without a reader** (G4: Cinnamon, MATE, Xfce, LXQt and others): text scale and high contrast come
from the desktop's own settings, with the tool the icon theme is read with already (`gsettings`,
`xfconf-query`). F1 names the key for each desktop from its schema; a desktop without such a setting
keeps the default. They are watched through the portal's signal and, for a key only the desktop's own
schema has, through the same tool's monitor command, which ends with the subscription (L51).

**X11 programs in a GNOME session** (backlog 5500): the text scale is drawn twice, because X11's font size
holds it already. New in the core: `Theme::for_display_backend(self, DisplayBackend)` with `X11` and
`Wayland`; for X11 it sets the text scale of a GNOME or Budgie read back to 1.0, as the reader does in an
X11 session. The gpui connector calls it by itself (`App::compositor_name()`); egui's and iced's
showcases pass what their window says, and the two READMEs tell the application to.

**Bold text in gpui** (P2; exceptions 583, 744): gpui asks the system for every face at normal weight, so
GNOME's bold labels (3.1) would not show. First trial: hand gpui's text system a bold face made from the
variable font file. If it draws, the connector does so for the interface family on Linux. If not, the
trial is written down and the entry becomes `[toolkit]`.

## 4. Windows

**Text** (W3, C3). The family follows WinUI's own code, read in 2.5.1 and 2.7.2 (the method
`GetDefaultFontNameString`):

1. The language is the first entry of `Windows.Globalization.ApplicationLanguages.Languages`
   (`ApplicationLanguages::Languages` in the `windows` crate, a safe call); where the call fails, `en-US`.
2. For exactly `ja`, `ja-JP`, `ko` and `ko-KR` the family is `LanguageFontGroup(language).UITextFont.FontFamily`.
3. Otherwise "Segoe UI Variable" on Windows 11 where the language is written in Latin script alone, else
   "Segoe UI". WinUI asks `GetLocaleInfoEx` for the list of scripts. We ask `Language::Script`, which is
   safe; run RW4 compares the two for every locale Windows knows. A locale where they differ is listed in
   the reader, with the run as its source.

The size is the builder's; the reader's message, menu and status fonts give no size any more, and
`SM_CXVSCROLL` and `SM_CYVTHUMB` are no longer laid over (V1 to V6). Enlarged text follows WinUI's
formula, `size + max(18 - e * ln(size), 0) * (factor - 1)` (V11). Each connector hands its toolkit the name
run RW4 finds for it.

**The reader** also reads, all through safe calls on objects it has:

| setting | call | fills |
|---|---|---|
| hiding scroll bars (V8) | `UISettings::AutoHideScrollBars`, its event watched | `overlay_scrollbars` |
| tooltip delay (backlog 5467) | twice `UISettings::MouseHoverTime` | `tooltip_show_ms` |
| double click (backlog 5892) | `UISettings::DoubleClickTime` | `double_click_ms` |
| drag distance (L181) | `SM_CXDRAG` through `logical_system_metric` | `drag_threshold_px` |
| the caret's rules (V9) | `SM_CARETBLINKINGENABLED` the same way; the time-out computed: the whole blink periods in 5 s, at least 3 | the caret's three fields |

**A focused field** (D22) states its line as the field's stroke for `FOCUSED`: 2 px of accent below, 1 px on
the other sides; and it states that it has no ring. WinUI's text box turns the system's ring on only
where the application asks for the "Reveal" kind (`TextBox_themeresources.xaml`, `UseSystemFocusVisuals`),
so no ring is right by default; run RW2 confirms it (backlog 576). `FocusKind::Underline` is not used for
this, so that one thing is said in one way; the connectors learn to draw it all the same, since a theme
file may state it (L66, L130).

**Contrast themes** (W2): the table in windows.md, plus what it lacks: a hovered segment (backlog 1636), read
from the Toolkit's `HighContrast` dictionary.

**The watcher** (W4; backlog 277). Fonts, high contrast, its colours and the caret are announced to
top-level windows only. Options:

| option | for | against |
|---|---|---|
| **a. A hidden top-level window in the watcher's thread**, which has a message loop already | told at once; nothing runs meanwhile | new `unsafe` calls (§8) |
| b. The watcher's timer reads the settings again every few seconds and compares | no new `unsafe` | wakes the processor for ever, in every application |
| c. The application passes its messages on | no window of ours | gpui, egui and iced give no access to them |

a, if the maintainer allows the calls; otherwise b. Whether Windows announces a change of the caret's
blink time at all is seen in run RW6; if not, it is read again whenever another message arrives.

**The title bar in the application's scheme** (W5; backlog 4946): `DwmSetWindowAttribute` with
`DWMWA_USE_IMMERSIVE_DARK_MODE`, allowed by the maintainer. The connectors forbid `unsafe` as a whole, so
the call stands in the core's Windows module, as a safe function that takes the window's handle and
returns an error for a wrong one. First it is looked for a crate that offers it safely: winit does for
its own windows (`Window::set_theme`), which covers iced and egui; gpui has none. The gpui showcase calls
it at each change of the scheme.

**The accent on title bars** (V13): run RW5 shows what Windows draws. The reader then reads
`UISettings`' accent and the switch; if the switch can be read only from the registry, with the safe
`windows-registry` crate.

## 5. macOS

**Values** (M1): the rows for 12 to 15 (`macos-monterey`) and 26 (`macos-tahoe`). One preset still covers 12
to 15. Whether a machine with 12 or 13 (or 14) can be had is looked up with the runs; if not, that stays
`[unknown]`, with what was tried, and the README says "measured on 14 and 15" (L150).

**Accent and gradients** (M2). The relation between the accent AppKit reports and what it paints (macOS 35, 40;
backlog 5821, 5863) is fitted to run RM7's accents: for each painted part one mix towards white or black
per scheme, or two where it is a gradient. The fit has to give every measured accent within 2 of 255; the
fitting script is committed with its input. Where no such mix exists, the measured pairs stay as a table
and an accent of the user's own takes the reported colour. Under a palette, fields, buttons and pop-ups
take the palette's surfaces, and text on an accent is black or white by contrast. The status colours'
text becomes white, what the platform letters on such a fill, if run RM3 confirms it on a destructive
button (backlog 1005).

**The contrast level** (M3, C8):

- F2 turns the readings of run 40348854007 (`increase-contrast-on/`, with the drawn controls in
  `renders/`) into rows; they become the rules of `Contrast::Increased` in both presets.
- The reader files its colours under the level they were read at. A preset that finds no entry for its
  level takes from the normal one the accent and the selection, nothing else.
- Test: a reader's data with the setting on and an accent of the user's own.

**Settings that change nothing today** (M3; backlog 5892, 5923, L138):

| setting | read by | effect |
|---|---|---|
| differentiate without colour | `accessibilityDisplayShouldDifferentiateWithoutColor`, safe | run RM8 |
| reduced transparency | read already | run RM8; materials are opaque then, so translucent fills may change |
| the shapes of toolbar buttons | no public call is known; run RM8 looks which of the user's defaults the switch writes | run RM8; L194 asks the same |
| bold text | whether macOS has such a setting is the first question of run RM8; if it has none, the flag's documentation says so | - |
| font smoothing | the user default `AppleFontSmoothing`, safe | `typography.rendering.smoothing` |
| colours beyond sRGB | convert to `NSColorSpace::extendedSRGBColorSpace` and keep the numbers, not 8 bits (L180) | a connector that takes sRGB alone clamps |

Below macOS 11 the reader returns `Error::PlatformUnsupported` before it asks for anything (backlog 1025).

**macOS 27** (M4): a preset `macos-golden-gate`, `Preset::MacosGoldenGate`: by `docs/new-os-version-guide.md` a
generation has Apple's name as its key, and `docs/todo.md` gives that name. It starts as Tahoe's values; each
value the probes read differently is replaced, and the fact file lists the readings that stayed the same,
so that "equal" is a finding too. One row is added to `MACOS_GENERATIONS`. Without the `macos` feature
the version comes from `SystemVersion.plist` (backlog 5947), which run RM9 proves.

## 6. Parts drawn by the connectors

What 0.8.3 taught the connectors (layers of shadows, marks, rings on indicators, one-edge lines) is
reused. New in 0.8.4:

| subject | gpui | egui | iced | units |
|---|---|---|---|---|
| a side with a colour of its own (Windows' darker edge) | a thin box on that edge | a line painted over it | a line over the widget | P1, E1, I1 |
| gradients | its two-stop gradient as a background; more stops by several boxes | a mesh | its linear gradient | P1, E1, I1 |
| the continuous corner of macOS 26 | a path of our own | a shape with the curve's points | a canvas | P1, E1, I1 |
| the new parts of §2.1 | in our own check box, radio, slider, tab bar, segmented control, splitter | in the widgets crate | in our styles, or our own widget where the style has no such part | K1 to K3 |
| an underline as the focus mark | in our field | the plugin paints it | `focus_ring.rs` | K3, E1, I1 |
| a caret that stops, or fades | the field's own timer | the plugin switches the blink | as its toolkit lets it | K3 |
| the platform's icons inside the toolkit's widgets | pixels inside an SVG, for the 106 names | - | - | P3 |
| fonts that are not installed on macOS and Windows | the core's `substitute_family` gives the system's font on both, "SF Mono" included; each connector asks it | the same | the same | A2 |

Where a toolkit cannot come near by any of these, the trial is written down (C13).

**The curve.** The continuous corner is drawn with one function in a test-covered helper of the core, from
`CornerCurve::Continuous`, its radius and the box. It is fitted to the captures of macOS 26 (macOS 2, 49):
within 1/255 at every pixel, or as near as the best of the tried formulas, with the difference stated.

**`macos-tahoe`'s large radius** (macOS 49) is stated once: 17 with a circular curve, as C2 takes it, while
any connector still draws circles; 16 with the continuous curve once all three draw it. The value list
gets the one that holds at the release.

## 7. Measurements

No value that waits for one of these is written before it is there. Each run is repeated until it gives
the value or shows why it cannot (C5); then the row becomes `[unknown]`. New specimens are probe code and
can be built while 0.8.3 is. The workflow is `os-probe.yml`; `--ref <branch>` runs a branch's version of it.
All captures are kept as the other evidence is.

**macOS** (`tools/os-probe`; images `macos-15`, `macos-26`, and `xcode-27` for macOS 27):

| run | specimens | decides |
|---|---|---|
| RM1 controls | a disabled pop-up and text field; a mixed check box; small, mini and large controls; a pressed segment's sides; a pressed slider on 15; an image-only toolbar button pressed; a toolbar below a title bar, and its sheet over two backgrounds; the pixels round button, pop-up, selected segment | macOS 12, 13, 25, 26, 43, 111; backlog 1243, 1571, 3183; L193, L195, L199, L215; the shadows' layers |
| RM2 menus | an open menu with icons, shortcuts, a checked item, a separator, a submenu, one item highlighted; `NSMenu.size` with 3 and 4 items; an `NSPopover` with its arrow | macOS 30, 80, 81; backlog 351, 2074, 2329, 2600, 5549; the two shadows |
| RM3 alert | `NSAlert.layout()`, the frames of its views, a sheet and a free alert, a destructive button, a recording of its opening | macOS 28, 88 to 91, 93; backlog 1005, 2229, 2342, 4421 |
| RM4 tooltip | the `NSToolTipPanel`'s pixels, a long tip, the pointer going from one control to the next | macOS 47, 68 to 71; backlog 2540; L175 |
| RM5 reads and scrolling | `NSTextView`'s `linkTextAttributes` and `textContainerInset`; `NSTableView`'s grid, stripes and sort arrow; the side bar's widths; `NSScrollView`'s elasticity; which colours fail to convert; an overlay scroll bar during a posted scroll, with a long document | macOS 21, 23, 64, 116; backlog 812, 2530, 4220; L96, L197, L198, L230 |
| RM6 motion | recordings of switch, segment, check box, progress bar of unknown length, spinner | backlog 385, 3815; `SpinnerSpokes`, `Timing` |
| RM7 accents and focus | the controls and tool bar under each accent of System Settings and under a highlight colour; the ring after a key, a click and a pause | macOS 29 (another wallpaper too), 35, 40; backlog 2122, 5821, 5863 |
| RM8 settings | the controls with each switch of §5's table on | backlog 5923; L138, L194 |
| RM9 live and scaled | accent, scroll bar style and contrast changed by a script while a small program with our watcher and the iced showcase run; the gpui showcase on a display at 2x, if the image offers one; an icon's pixels against the size asked for; the version without the `macos` feature | backlog 322, 331, 1041, 4847, 5947 |
| RM10 | every pass above on macOS 27, with and without Increase Contrast | backlog 858; unit M4 |

**Windows** (`tools/winui-host`, brought over from the branch `v0.8.0-tools-hosts-m1b` with its job and built with
WinUI 2.7.2; `tools/os-probe`; image `windows-11-arm`):

| run | specimens | decides |
|---|---|---|
| RW1 popups | menu, dialog, tooltip over white and black, light and dark | Windows D17, D21; backlog 1615, 1717; L203; the shadows' layers |
| RW2 controls | a text box with the focus by key and by click; a disabled checked radio button; a check box under the pointer; a scroll bar revealed by scrolling and by the pointer; all with reduced transparency | backlog 55, 576, 2489; L138, L208 |
| RW3 text | the line height of "Cascadia Mono" as D2 was measured | Windows D2 for the code font |
| RW4 fonts | which name gpui, egui and iced each find for "Segoe UI Variable"; a Chinese line drawn by each; `LOCALE_SSCRIPTS` beside `Language::Script` for every locale; `MouseHoverTime` beside `SPI_GETMOUSEHOVERTIME` | Windows D1; backlog 5467, 5961 |
| RW5 title bar | a window with the accent option on, active and not | Windows V13; backlog 1130 |
| RW6 live | fonts, contrast theme and caret time changed while the watcher runs; icons at 150 and 200 % | backlog 277, 1041 |

**Here** (GTK 4.24.2 and libadwaita 1.10.0 are installed; `tools/gnome-host` is brought over from the same
branch): the dark hovered link (GNOME 1.4), a tooltip with a long text (2.22), and a sheet of all widgets in their
states, light, dark and in high contrast, for the comparison that ends GNOME's part.

## 8. `unsafe`

| call | state |
|---|---|
| `DwmSetWindowAttribute` (W5) | allowed 2026-12-13, this one use |
| the watcher's hidden window (W4): `RegisterClassW`, `CreateWindowExW`, `DefWindowProcW` in a window procedure of ours, `DestroyWindow`, `UnregisterClassW` | **to be asked** before W4 is built. Without them the watcher reads again on a timer (§4) |
| everything else in §3 to §5 | none: the calls named were looked up in `windows` 0.62.2, `objc2-app-kit` 0.3.2 and `objc2-foundation` 0.3.2, where they are safe functions; none was run |
| `tools/os-probe`, `tools/winui-host` | inside the grant for read-only probe code; nothing of it is published |

## 9. Units

Size: S under an hour, M under half a day, L more. "K" units have a core part first and then a part in
each connector's lane. Every unit writes its entries in `docs/value-findings.toml` first and ends with them
closed. Reading and measuring units:

| unit | holds | means and test | waits for | size |
|---|---|---|---|---|
| F1 readings | §2.2's sources; what is open between platforms; Windows 10, maximized windows, small controls, reduced motion; Alert, Tag, Kbd, Breadcrumb, Badge | `desktops-more.md` with a verdict per row. A row found wrong joins the unit of its widget; one found right is closed with its source. A control a platform has and the model lacks gets a widget in the form 0.8.3 chose for KDE's | - | L |
| F2 macOS | runs RM1 to RM10; the rows for Increase Contrast; macOS 27's rows | the evidence folder, then rows | - | L |
| F3 Windows | runs RW1 to RW6, and the runs here for GNOME | the same | - | M |

Core lane:

| unit | holds | means and test | waits for | size |
|---|---|---|---|---|
| A1 model | §2.1; what a ring's stroke means; one answer for an unknown system | an old theme file loads; every new part can be patched; on an unknown system preset and icon set agree | - | M |
| A2 fonts | a family that is not there, on macOS and Windows | the fallback through the system's own font; a test per system in CI | - | M |
| A3 checks | check 4 of C7, now that four presets are corrected; `check_preset_citations.py`'s list grows by each platform; the contrast report of all presets and palettes | the check fails on a property one corrected preset states and another leaves out without a reason; its own cases | units G2, W1, M1 | M |
| G1, G2 GNOME's values | colours and states; sizes, lines, shadows, text | the rows; snapshots change only where a row says so | A1; for the pictures here | L, L |
| G3 accent, contrast, reader | §3 | reader with blue equals the preset; nine accents; high contrast; palettes | G1 | L |
| G4 other desktops | §3 | settings from canned command output; a fake monitor | F1 | M |
| W1 Windows' values | §4 | the rows | A1; runs RW1 to RW3 for the rows they name | L |
| W2 contrast themes | §4 | every cell of the table, for two contrast themes | W1 (unit) | M |
| W3 reader | §4 | the font rule on a table of languages; the caret's and the text's formula against WinUI's numbers | run RW4, RW5 | M |
| W4 watcher | §4 | in CI on Windows: a setting changed, the callback comes once | the maintainer's word | M |
| M1 macOS's values | §5 | the rows | A1; runs RM1 to RM6 | L |
| M2 accent, gradients | §5 | the fit against every measured accent | run RM7 | L |
| M3 contrast, settings | §5 | §5's test; each flag changes exactly the rows it names | F2; run RM8 | L |
| M4 macOS 27 | §5 | detection by version; the list of readings that stayed equal | run RM10; units M1, M3 | L |

Units through all lanes:

| unit | holds | means and test | waits for | size |
|---|---|---|---|---|
| K1 lines and pills | tab lines, segment divider and track, the accent line under a segment | drawn at the stated place in all three | A1, unit W1 | L |
| K2 marks, spinner, arrow | check, mixed, arrows, spokes, ring, the popover's arrow | each connector's picture against the mark's points | A1, F1, runs RM2, RM6 | L |
| K3 rings and caret | the ring round indicator and label, its time-out, the caret's width, fade and end | the ring's box; a clock moved by hand | A1 | L |
| K4 shadows | the layers of the three platforms | the fit to the captures within 1/255 (C11); the test of the shared specification for each new layer | runs RM1, RM2, RW1 | M |
| K5 motion | durations and curves; a dialog that scales as it opens | stated numbers arrive in the toolkit; none under reduced motion | F1, run RM6 | M |
| K6 small values | shortcut text, a dialog's place, focus on tool buttons, grid and stripes, a search match, the handle's radius, the side bar's width, the room round a separator, a group box | a test per property and connector | F1 | M |

Connector lanes:

| unit | lane | holds | size |
|---|---|---|---|
| P1 | gpui | edges, gradients, curves; the states of buttons and tool buttons; a dialog's greatest height; the flare of an end tab; a button's least height as a floor | L |
| P2 | gpui | bold text (§3); the text area's padding | L |
| P3 | gpui | the platform's icons in the kit's own widgets | L |
| W5 | gpui (with one core function) | the title bar's scheme on Windows | S |
| E1 | egui | edges, gradients, curves, the underline; icons per state; the check box's corner above egui's limit | L |
| I1 | iced | the same; row and panel of a drop-down apart, from `combo_box.list`; least widths; the menu's place; tab heights; the looks of `iced_aw`'s six controls on these platforms | L |

Showcases, documents, scripts (no value of a preset waits for them; the lane is the crate's):

| unit | lane | holds | size |
|---|---|---|---|
| S1 | gpui | samples of every part no sample shows. `Questionnaire`'s constructor returns a `Result`: its schema is a constant that a test proves valid, and a failure shows the error as text instead of ending the program | L |
| S2 | gpui (749, 5552, 5584 in all three) | what is wrong in the gpui showcase | L |
| S3 | egui | the egui showcase; the mapping document and its list of homes, generated from the model instead of kept by hand | L |
| S4 | iced | the iced showcase; its test's list of homes, the same way | L |
| S5 | - | untrue sentences and cells in documents, `docs/platform-facts.md`'s cells named in the three fact files included | M |
| S6 | core | scripts and tests that pass when they must fail: each gets a case that fails first | M |
| S7 | each showcase | the list of exceptions: blind spots of the parity check get a place to compare; a reason that is untrue is replaced or its key removed | M |

5182 (S2) is the look at the overlays under `adwaita` and `windows-11`; it is made with the pictures that end
each platform's part.

## 10. Every row and its unit

A row stands once, at the unit that closes it; where other units do a part of it, they come first. `a-b`
names every key from a to b.

| unit | rows |
|---|---|
| F1 | backlog 55, 576, 2489, 2502, 2540, 2589, 2600, 4148, 4741, 5806; limits L43, L71, L96, L97, L105, L152, L175, L177, L207, L214, L215, L218 |
| F2 | backlog 322, 331, 1041, 3183, 4847; limits L230 |
| A1 | backlog 5508, 5772 |
| A2 | backlog 3845, 5520; limits L88, L234 |
| A3 | backlog 3649 |
| G1 | GNOME 1.1, 1.2, 1.4, 1.5, 1.8, 1.10, 1.16, 1.17, 1.18, 1.19, 1.20, 1.21, 1.22, 1.23, 1.27, 1.35, 1.36, 2.2, 2.3, 2.4, 2.5, 2.7, 2.9, 3.1, 3.2, 3.3, 3.4, 3.5, 3.8, 3.11, 3.12, 3.14, 3.15, 3.16, 3.17, 3.19, 3.23 |
| G2 | GNOME 1.9, 1.11, 1.12, 1.13, 1.14, 1.15, 1.24, 1.25, 1.26, 1.28, 1.29, 1.30, 1.31, 1.32, 1.33, 2.14, 2.15, 2.16, 2.19, 2.22, 2.31, 2.33, 2.34, 2.36, 2.44, 2.46, 2.50, 2.54, 3.9, 3.13, 3.20, 3.21, 3.22 |
| G3 | GNOME 1.3, 1.6, 1.7, 1.37, 3.6, 3.7, 3.10, 3.18, 4.1, 4.2, 4.3; backlog 31, 1671, 2552, 5777; exceptions 174 |
| G4 | backlog 1155, 5500; limits L51, L153 |
| W1 | Windows D2-D6, D8-D13, D17, D18, D21-D32, D40, U9, U12, U24, U28, U31, U43, U44, U46, X1-X12; backlog 1555, 1615, 1717, 5798; limits L203, L208 |
| W2 | Windows D33-D35; backlog 1636 |
| W3 | Windows D1, D14, D16, D37, U19, V1-V6, V8, V9, V11, V13; backlog 1130, 5467, 5961; limits L181 |
| W4 | backlog 277; limits L226, L229 |
| W5 | backlog 4946 |
| M1 | macOS 1-6, 11-19, 21-26, 28, 30-32, 36, 39, 41-43, 45-47, 49, 51, 53-55, 58-60, 63-65, 67-71, 75, 79-83, 85, 86, 88-91, 93, 94, 97-114, 116, 118; backlog 351, 812, 1243, 1571, 2329, 2342, 4421; limits L193, L195, L197-L199 |
| M2 | macOS 29, 35, 40; backlog 877, 1005, 5821, 5863; limits L189-L192, L194, L196, L201 |
| M3 | macOS 117; backlog 1025, 5892, 5923; limits L138, L155, L180, L216 |
| M4 | backlog 858, 5947 |
| K1 | backlog 118, 177, 3737; limits L204 |
| K2 | backlog 191, 385, 2445, 2478, 5549; limits L110 |
| K3 | backlog 1649, 1689, 2122, 5784; limits L92, L98 |
| K4 | backlog 226, 5936; limits L107 |
| K5 | backlog 3815, 5858; limits L173, L176 |
| K6 | backlog 829, 2074, 2214, 2229, 2461, 2530, 3813, 4220, 4986; limits L41, L76; exceptions 167, 189, 196, 203, 209, 227, 236 |
| P1 | backlog 3248, 5075, 5637; limits L27, L29, L31, L32, L35, L37, L172 |
| P2 | backlog 789; exceptions 560, 583, 744, 797, 804 |
| P3 | backlog 4250, 4911, 5272; limits L45; exceptions 52, 53 |
| E1 | backlog 2623; limits L60, L62, L64, L66, L84, L85, L91 |
| I1 | backlog 5693; limits L120-L122, L130, L133, L137; exceptions 101, 103, 104, 106, 108, 109, 182, 400, 993, 1013 |
| S1 | backlog 5432, 5445, 5587; exceptions 30, 31, 33, 34, 42, 43, 45-48, 50, 51, 54, 55, 60-67 |
| S2 | backlog 749, 2130, 2189, 2208, 2745, 2816, 3222, 3432, 4161, 4183, 4284, 4830, 5055, 5166, 5182, 5328, 5354, 5386, 5402, 5552, 5584, 5640, 6105, 6108 |
| S3 | backlog 2424, 2643, 5151, 5700, 5720, 6068, 6081 |
| S4 | backlog 821, 5514, 5517, 6049; exceptions 965 |
| S5 | backlog 2184, 2358, 5714, 6032; limits L150, L154, L156, L179, L182 |
| S6 | backlog 2380, 2704, 4296, 4362, 4382, 5704 |
| S7 | backlog 5594; exceptions 249, 267, 409, 424, 474, 482, 517, 548, 569, 577, 600, 609, 615, 662, 691, 723, 753, 759, 782, 790, 813, 819, 896, 917, 924, 930 |

Checked by a script against the fact files on 2026-12-14: 514 rows, each once, none missing.

## 11. Done when

- `check_known_errors.py` finds nothing open for 0.8.4 or 0.8.3, and every unit's rows are closed.
- Each reader with the platform's default settings gives exactly its preset.
- Every preset, scheme, contrast and window state, macOS 27's included, maps in all three connectors
  without an error.
- The pictures before and after were looked at for GNOME, Windows and macOS, the first set beside
  libadwaita's own sheet, the others beside the runs' captures. Each difference left has a row or a
  `[toolkit]` entry with its trial.
- The snapshots of `kde-breeze`, `ios-13` and `material-3` changed only where a row says so.
- The full release check, the asset run and CI are green, CI's Windows and macOS jobs included.
- CHANGELOG, release notes and README name what moves in layouts (Windows' text from 12 to 14 px, its
  scroll bars now floating) and the way back to 12 px, how many values of these presets have no source, what
  stays `[unknown]`, and that `ios-13` and `material-3` are still wrong until 0.8.5.
