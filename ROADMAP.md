# Roadmap

Pre-1.0 milestones. Priorities can shift between minor versions — this roadmap
is a snapshot of current direction, not a commitment.

See also:

- [CHANGELOG.md](CHANGELOG.md) — what has already shipped
- [`docs/archive/`](docs/archive/) — detailed design docs and phase notes from completed milestones
- [`docs/todo.md`](docs/todo.md) — the backlog: every open item, with its class (`[error 0.8.4]`, `[measure 0.8.4]`, `[toolkit]`, `[unknown]`, `[wish]`)

## v0.6.0 — egui connector

**Delivered:** `native-theme-egui`. egui holds one global `Style` per colour scheme, whose
widget appearance varies by interaction state and not by widget type, whereas
`ResolvedTheme` carries a struct per widget; the connector pre-builds a `Style` per widget
role and per appearance variant (resting, selected, disabled) and applies them through
egui's own seams (`UiBuilder::style`, `Ui::set_style`, `StyleModifier`, `Frame`), so
per-widget geometry survives the contested-field collisions. Coverage is `mapping.toml`,
one row per theme value, which the crate's tests hold to `ResolvedTheme` and to every
published `Style`. It shipped on egui 0.36.2; since v0.8.2 the connector targets egui 0.38.0.

Detailed design: [`docs/archive/todo_v0.6.0_egui-connector-spec.md`](docs/archive/todo_v0.6.0_egui-connector-spec.md),
[`docs/archive/todo_v0.6.0_egui-connector-rationale.md`](docs/archive/todo_v0.6.0_egui-connector-rationale.md)
and the implementation plan,
[`docs/archive/todo_v0.6.0_egui-connector-plan.md`](docs/archive/todo_v0.6.0_egui-connector-plan.md).

**Also delivered:** `native-theme-egui-widgets`, egui widgets the connector cannot give
egui's own (a switch, a slider knob, a spinner stroke, a segmented control, links, a radio
dot, a progress-bar outline, an expander), and the gpui connector on gpui-component /
gpui-base 0.7.0 and gpui-pre 0.3.7
([`docs/archive/todo_v0.6.0-rc1_gpui-kit-0.7-spec.md`](docs/archive/todo_v0.6.0-rc1_gpui-kit-0.7-spec.md)).

## v0.6.1 — gpui connector on GPUI Kit 0.7.1

**Delivered:** the gpui connector builds against gpui-component 0.7.1, which added
`IconName::Mic` and `IconName::Square`, and requires gpui-component, gpui-base and
gpui-kit 0.7.1 on gpui-pre 0.3.8. `geometry::button_label`, `geometry::toggle` and
`geometry::data_table_size` give a Button's label, a Toggle's text and a DataTable's
cells the platform's font size, which 0.7.1 shrank to 0.875 of it, and the showcase
shows `ColorSelect` and `SpeechWaveform`.

Detailed design: [`docs/archive/todo_v0.6.1_gpui-kit-0.7.1-spec.md`](docs/archive/todo_v0.6.1_gpui-kit-0.7.1-spec.md).

## v0.7.0 — Whole-codebase review

**Status:** released 2026-10-27 (tag `v0.7.0`).

The release after v0.6.1 is 0.7.0. The review's design phase accepted two
breaking changes ([`docs/archive/todo_v0.7.0_code-review-plan.md`](docs/archive/todo_v0.7.0_code-review-plan.md), D1):

- the `-live` preset tier is removed: the platform readers merge over the
  platform preset, and `Theme::preset("…-live")`, `PlatformPreset::is_live`
  and `PlatformPreset::live_name()` are gone;
- the connectors' `from_system` returns a named result struct instead of a
  tuple, and their accessors take the model's field names.

The rest of the release is the review's fixes: its design decisions, platform
fidelity per OS version, and the code review of every crate, recorded in
[`docs/archive/todo_v0.7.0_code-review-findings.md`](docs/archive/todo_v0.7.0_code-review-findings.md).
Many of them break the public API too: among others, the `material`,
`macos-sonoma` and `ios` presets are `material-3` (decision D6), `macos-monterey`
and `ios-13`, the `model` module is
private and the icon and detection items have one path each (`icons`,
`detect`), `Error::Io` names the file, more types are `#[non_exhaustive]`,
and the gpui and egui connectors run a platform reader only with their
`native` feature (or one of native-theme's `kde`, `portal`, `macos` and
`windows`), as the iced connector does: without one, Linux gives the
platform preset in the OS's light or dark mode and reduced-motion
preference, and macOS and Windows an error. The *Breaking Changes* of
[CHANGELOG.md](CHANGELOG.md)'s *0.7.0* section list every one.

New in it: the `macos-tahoe` preset, macOS 26's Liquid Glass look, and the
platform preset picked by the running OS version's generation
(`SystemTheme::version_match` reports the match); GPUI Kit 0.7.3's elements as
theme data (`tooltip.show_delay_ms`, `dialog.entrance`,
`list.header_height_px`); the selected tab's folder shape
(`tab.active_outward_corner_radius_px`, windows-11's); the switch's track and
thumb outlines; and theme-change integrations in the iced and gpui connectors
(`theme_changes()`, `on_theme_change`).

It also moves the gpui connector to GPUI Kit 0.8.1 on gpui-pre 0.3.10, with a
`gpui-fast` feature that builds it on GPUI Kit's other core, GPUI Fast 0.1.12.

## v0.7.1 — GPUI Kit 0.9.1, and the KDE fixes from issue #4

**Delivered:** the gpui connector builds against GPUI Kit 0.9.1 and requires
gpui-component, gpui-base and gpui-kit 0.9.1 on gpui-pre 0.3.12 (on the
`gpui-fast` feature, GPUI Fast 0.1.14 or later, below 0.1.16). gpui-component
0.9 gave its `Theme` a `window_radius`, the corner radius of a client-decorated
window, which `to_theme` sets from `window.border.corner_radius`, in the theme
and in the `ThemeConfig` it stores; its
`WindowBorder` now draws the frame in the theme's border colour instead of a
fixed grey; and `apply` keeps the application's `cursor_blink`, which
native-theme does not model. The showcase shows 0.9.1's `SpeechIndicator` and
`GridLayout`, the liquid `SpeechWaveform`, a `Diff` decoration and a Markdown
task list. It also fixes what a KDE application's author found overriding by
hand (issue #4). The font DPI is 96 on every Linux desktop, so a scaled KDE session and an
X11 session with `Xft.dpi` above 96 no longer draw text at the display's scale
twice. A hovered menu item and a hovered list row are tinted as Breeze tints
them, at 30 % under the normal text; the menu separator and the table header
take Breeze's colours, the scroll bar's resting thumb is Breeze's grey with no
track behind it, and the message box icon is 64 px. The gpui connector
restores the three selection colours gpui-component caps after a mode switch,
makes `to_hsla` public, and its README covers overriding theme values, the
focus ring, and what only gpui-component can change.
A table's grid is Qt's, computed from the colour scheme, and a menu's panel is
Breeze's; the iced connector's menu bar lies on the window, its menus and
drop-downs are framed as the platforms frame a popup, and the gpui connector
draws a chart's grid in the separator colour. The platform facts for the focus
ring and the default button are corrected too, and their values wait for a
connector design; the selection of an unfocused view waits for a text colour
the model does not have yet. The reporter's remaining items, the focus ring and
Breeze's hover outlines among them, are planned for later 0.7.x releases
(`docs/issues/0004_kde-open-items-rationale.md`).

## v0.7.2 — egui 0.37, GPUI Kit 0.10.0, gpui-component's own icons in the theme's icon set, the text caret's blink, and from issue #4 the focus ring, the hover outlines, the toolbar buttons, the default button, the table header's states and the unfocused selection, and issue #4's leftovers (the menus' and rows' outlines, the menu bar, the open combo box, whole-pixel fonts)

**Delivered:** the egui connector and the egui widgets crate require egui
0.37.0, and the gpui connector requires gpui-component, gpui-base and gpui-kit
0.10.0 on gpui-pre 0.3.12 (on the `gpui-fast` feature, GPUI Fast 0.1.16 or
later); an application on egui 0.36 or on GPUI Kit 0.9.1 stays on the
connector's 0.7.1. The egui showcase shows egui 0.37's `RangeSlider`,
`CompletionPopup` and `AtomLayout`, and every input in it has an accessible
name; the gpui showcase shows GPUI Kit 0.10.0's searchable `Select` with its
matches marked, the check boxes in the mixed state, a loading button without an
icon and a `Clipboard`, each with its Widget Info.

The model says whether a platform shows its focus ring only for a focus
that came from the keyboard (`defaults.focus_ring_keyboard_only`): KDE, Windows and
Material do, iOS shows it on any focus, and where a theme does not say (GNOME, whose
rule has a time-out, macOS, the colour schemes) the connectors draw it as before. The
iced and egui connectors and the gpui connector's own controls draw the ring only for a
focus that followed a key press. gpui-component draws its band on a click as well and
offers no way to turn that off, so the gpui connector sets its band per focus on those
platforms, on for a focus that followed a key press and off after a click, through a
plugin of gpui-base's `Root`; a focused control keeps its focused
border, or a focus line (a borderless button other than a link, a text or an
upstream `.ghost()` one: a 1 px line in its text colour at 60 %); gpui-component's `Tab` and
`Slider` keep rings of their own, which that switch does not reach. kde-breeze states
Breeze's ring: the selection colour at 30 %, 2 px from 1 px inside the control to 1 px
outside.

The model also carries a button's outline under the
pointer and with the keyboard focus, which Breeze turns to the highlight colour; kde-breeze states it, and no
other bundled preset does. The egui connector draws both; the iced connector draws the
hover border (an iced button takes no keyboard focus); the gpui connector offers a
button variant with the hover border (a focused gpui-component button's border, where
it has one, is its `ring`).

The model also carries the outline a check box, a radio button and a combo
box take under the pointer, which Breeze draws in the focus colour (the indicator's
outline, checked or not) and the highlight (a combo box's pen); kde-breeze and the KDE
reader state both and no longer state the pale hover fills that stood in for them, and
material-3 states its select's. The iced and egui connectors draw both; in gpui the
connector's own check box and radio do, gpui-component's select and combo box have no
hover style that could, and the gpui showcase draws the outline over its drop-downs.

It also carries a toolbar button's fill under the pointer, its outline, its fill while
pressed and its fill when checked, each painted over the toolbar. kde-breeze and the
KDE reader state Breeze's flat button (no fill and the highlight's outline under the
pointer, the highlight at 30 % pressed, the button text at 12.5 % checked), adwaita
and windows-11 their platforms' fills, and the Windows reader the checked fill from
the user's accent; a checked one is lettered in the button's checked text colour. The
iced and egui connectors draw them, and the gpui connector gives a toolbar button
variant and a checked button's fill, the outline included. Each showcase shows a
checked toolbar button.

gpui-component's widgets draw icons of their own, the caret of a select, a dialog's
close button, the window controls, a menu's check mark, about fifty in all, which were
always its bundled Lucide glyphs. gpui-component 0.9 added a hook for them, and the gpui
connector's `icons::WidgetIcons` uses it: the widgets draw the theme's icon set, Lucide,
Material or a freedesktop theme such as Breeze or Adwaita, in the theme's light and dark
modes, and an icon the set lacks is not drawn. Where a set lacks a glyph nearly every
window needs, and under SF Symbols and Segoe Fluent, whose icons are pixels, the widgets
keep gpui-component's own. Serving those two sets is the next step.

The model also states how the text caret blinks:
`input.caret_blink_on_ms` and `caret_blink_off_ms`, how long the caret is
shown and hidden (`caret_blink_off_ms = 0`: it does not blink), and
`caret_blink_timeout_ms`, how long after the last input it stops. kde-breeze,
adwaita, windows-11, material-3 and ios-13 state their platform's blink, and
the KDE, GNOME and Windows readers read the user's. The gpui connector
installs it as gpui-component's `cursor_blink`, the egui connector as egui's
`text_cursor`; iced has no receiver. macOS's blink, the caret's width and
the rest of what the platforms draw of the caret are in the backlog.

A dialog's default button has fields of its own: Breeze's tinted default
button under kde-breeze, the primary button where the platform draws that, as
macOS and Windows do. The iced and egui connectors offer it, and the gpui
connector a variant for a default button the application builds. A table
header's hovered and pressed sections and the selection of a view without the
focus take Breeze's colours under KDE: the model has fields for both, which the
connectors offer to an application, since no toolkit's table or list has these
states; the showcases draw them.

Issue #4's leftovers follow under KDE: a hovered menu item and a hovered list
or table row take Breeze's 1 px outline, and a pressed menu item its opaque
fill; the menu bar takes the toolbar's fill, since Breeze paints the two as one
area, and its titles take Breeze's hover and open fills and padding; a menu's
panel and item padding, icon gap, radius and least row height are Breeze's. A
table header's section lines, the slider handle's outline at rest, under the
pointer and with the focus, a checked toolbar button's pen and an open combo
box's fill and pen have fields too, and under kde-breeze every font size is a
whole pixel, rounded as Qt rounds it. Only kde-breeze states the new fields,
so the other presets look as before. The connectors and the
showcases draw them where their toolkit can: egui draws no pressed menu item,
since its menus move a lasting keyboard selection through the state a press
would use, and gpui-component's own menus, menu bar, lists, tables, slider and
select have no receiver for them, which the backlog records for GPUI Kit.

## v0.8.0 — the model rebuilt: compiled presets, state queries, palettes and patches

**Delivered:** the theme model of
[`docs/archive/v0.8.0-spec.md`](docs/archive/v0.8.0-spec.md), built by
[`docs/archive/v0.8.0-plan.md`](docs/archive/v0.8.0-plan.md) beside the 0.7.2
model and swapped in at the end, with every crate of the workspace on it.

A `Theme` is a preset with layers over it: the system's settings, a palette or
a light and a dark one, an explicit accent, patches and transforms. It resolves
for one `ThemeContext` (scheme, contrast level, motion, reduced transparency,
bold text, button shapes, colour-independent states, an inactive window, text
scale, reading direction) into a `ResolvedTheme`: colour roles, typography,
icons, layout metrics, timings, motion tokens, the focus ring, the caret,
elevations, the window's chrome and 27 widgets. A widget whose look changes
with its state is asked per state, variant, shape, size, surface, position or
orientation (`resolved.button.body(WidgetState::HOVER)`), and every part says
which properties the theme states and which a rule for the state wrote; what
the theme does not state stays the toolkit's own in every connector. Where
0.7.2's resolver made a value up (a border no theme states, a hover fill taken
from the container), 0.8.0 states nothing.

The seven platform presets (`adwaita`, `kde-breeze`, `macos-monterey`,
`macos-tahoe`, `windows-11`, `material-3`, `ios-13`) are compiled Rust, each
constant with its citation, and the 17 TOML files and `native-theme-derive` are
gone. Equivalence with 0.7.2 was the gate: for each of the seven presets in both
schemes every 0.7.2 field equals its value in the new model, the old and the new
reader paths give the same theme from the same settings, and each connector
hands its toolkit the same values from both models, every difference listed with
its source; golden snapshots of the resolved themes keep the values from here
on. The ten community presets are 15 single-scheme palettes (feature
`palettes`, on by default) laid over any platform preset; an explicit accent
recolours each preset as its platform does (Plasma's accent rule on KDE,
Material's dynamic colour, libadwaita's accent on GNOME; Windows, macOS and iOS
take it as given). The readers carry what 0.7.2's read, as `SystemOverrides`,
which an application can also fill itself; `Theme::from_system()` is
synchronous, and the async entry points are gone. `serde` and `toml` are
features. From issue #4, kde-breeze states the hovered row of a view without
the focus, the selected and hovered row, a row's own box, the scroll bar's
inner line and its handle's outline and states, and a button's minimum width,
through the clean-room `qt_lighter`.

The presets also state what each platform draws in every state where a source
gives it, beyond 0.7.2's fields: a check box's, radio button's, switch's and
segmented control's hover and press, Material's state layers, WebKit's pressed
controls on iOS, the macOS push button as measured, the checked button on
macOS Tahoe and iOS, a checked button under the pointer and pressed, the flat
button as kde-breeze, windows-11, adwaita and material-3 draw it, libadwaita's
translucent button fills, windows-11's elevation borders with their edge side
(`Stroke::sides`, which `Stroke::prevailing` reduces for a toolkit with one
border colour), the focus rings as their sources draw them, the macOS toolbar,
tabs, boxes, source list and scroll bar knobs as the OS probe measured them,
and the switch's label placement. A connector that keeps its toolkit's own
look for a state asks two queries (`StyleQuery::asking`), so a rule the theme
states for a combination of states is drawn. The three showcases draw every
page from the 0.8.0 theme alone and offer the presets of the platform they run
on, with a bundled palette laid over them.

Measured after the cut, on a release build (2026-11-28): the preset builders
(the `presets` and `platform` modules) compile to 555 KB, less than half of the
1,233 KB 0.7.2 pays for its presets, their text and the code that parses it;
`resolve()` takes 11–14 µs for any preset (limit 1 ms) and a part query at most
55 ns (limit 100 ns).

## v0.8.1 — GPUI Kit 0.12.0 & KDE Breeze polish

**Delivered:** the gpui connector builds against GPUI Kit 0.12.0 and requires
gpui-component, gpui-base and gpui-kit 0.12.0 on gpui-pre 0.3.15 (on the
`gpui-fast` feature, GPUI Fast 0.1.20) and Rust 1.100.0, which GPUI Kit 0.12.0
itself needs; GPUI Kit 0.11.0 was skipped. The engine is a feature of its own,
`gpui-pre`, on by default, or `gpui-fast`: with the default features off on
the connector and on gpui-kit and `gpui-fast` on, a Linux, macOS or Windows
build holds no upstream GPUI engine crate. The four public custom button variants draw the theme's
hovered label through 0.12.0's `ButtonCustomVariant::hover_foreground`, the
theme-drawn tab bar and radio group follow gpui-base 0.12.0's focus and keys,
and the showcase shows 0.12.0's new parts (`Input::list`, spell checking,
`LiveRegion`, sectioned `Settings`, a danger menu item, a labelled `Kbd`,
`DiffSpanHighlight`), its Widget Info read again at 0.12.0. From an offscreen
Breeze 6.8.3 run (`docs/evidence/breeze-offscreen/2026-12-01/`), kde-breeze
derives the focused view's scroll-bar handle from the colour scheme and states
a menu's shortcut text, which the egui connector and the gpui and iced
showcases draw.

## v0.8.2 — egui 0.38 and GPUI Kit 0.13.0

**Delivered:** the egui connector and the egui widgets crate require egui
0.38.0, with skrifa 0.49.0; an application on egui 0.37 stays on the
connector's 0.8.1. An `egui_extras` table in a `Role::List` scope is themed by
itself where the theme states the value: the header's fill and the line under
it, the column and resize lines, the hovered, selected and striped rows, and
the cell margin. The frame round the table stays the application's. The egui
showcase's Data and Theme Map tables draw from that style, and the showcase
has a sample of egui's `EmbeddedView`.

**Also delivered:** the gpui connector builds against GPUI Kit 0.13.0 and
requires gpui-component, gpui-base and gpui-kit 0.13.0 on gpui-pre 0.3.16 (on
the `gpui-fast` feature, GPUI Fast 0.1.22); an application on GPUI Kit 0.12
stays on the connector's 0.8.1. 0.13.0's `open_window` returns a task, which
the quick start awaits. The theme-drawn check box, radio and switch ring a
focus that followed a key press where the theme states no trigger, as
gpui-component's own now do, and the connector restores `list_active` and
`table_active` after a rebuild, since 0.13.0 keeps a stated `selection`.
gpui-component's own `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` show
their focus look only after a key press and until the pointer moves, a limit
the README states. The showcase shows 0.13.0's new parts (the Data table's
sort priority, a token outside an input, inlay hints, a footnote, a subscript
and a superscript in Markdown, a revealed setting, a tooltip that names each
icon-only toggle), its Widget Info read again at 0.13.0, and its Sankey chart
draws its links in the chart.

## v0.8.3 — KDE, and GPUI Kit 1.1.0

**Delivered:** the first of the three releases that fix every known error
(below): what was wrong in an application under `kde-breeze`, in the core
and in the three connectors; the errors 0.8.3's reviews found that 0.8.2
already had are 0.8.4's. kde-breeze states the values of Breeze,
Kirigami and KWin as their sources give them, measured on Breeze where no
source does (the fact files' `kde.md` and `kde-more.md`): the shadows of the
menus, the window, the push buttons, the slider's handle, the segmented
control, the popover, the dialog and the card; the check and half-checked
marks and the arrows (`ResolvedTheme::marks`); a fade for each state flag
and the motion tokens, under the user's animation speed; an inactive window's
colours and lighter shadow; the frame round the current item of a list, a
table and a side bar; a tool button's icon lightened under the pointer; and
the margins and paddings of the push button, the combo box and the tab as Qt
lays them. Seven widgets are new, the group box, the inline message, the tag,
the badge, the breadcrumb, the calendar and rich text, 34 in all. The model
also states how a platform's controls answer the pointer and the keys (Qt's
item views, menus, combo boxes, line edits, sliders and tab bars, Kirigami's
dialogs), what Alt and a letter do on labels with mnemonics, and Qt's raster
rules for lines and fills below and above scale 1 (`layout.raster_rule`);
in 0.8.3 only kde-breeze states them, and the connectors keep their toolkit's own
behaviour under the other presets (0.8.4 states GNOME's, macOS' and Windows'). The KDE reader reads
the colour scheme files (with Plasma's automatic switch of global themes, the
other global theme's too), `kwinrc`'s window border size and button order,
`breezerc`'s animation settings and fontconfig's hint
style; Breeze's icons load in the scheme's colours
(`FreedesktopLoader::scheme_colors`); the `text-width` feature measures a text
as KDE's Qt does (`fonts::qt_bounding_width`, `fonts::qt_natural_width`); and
`ThemeContext::display_scale` gives the display's scale, by which kde-breeze
lays its text lines as Qt does.

The connectors draw them. The egui connector draws the theme's fades,
shadows, lines on some sides of a frame only, scroll bars and tooltip, and
the egui widgets crate gains a push and tool button, a check box, a range slider and tick marks, a
spin box, a dialog, menus and a context menu, a side bar, a one-line field, a
list view, a table (feature `tables`) and a date picker (feature
`datepicker`). The iced connector gives a `List` and a
`Table` a current item, keys, disabled rows and selection modes as KDE's
views have them, places tool bar items as Qt and dialogs as Kirigami place
them, sizes tabs, drop-downs and buttons as Qt does, and gains the theme's
menus, a rich text viewer (feature `markdown`) and a date picker. The gpui
connector lays a table
right to left (`widgets::TablePlace`, `TableMirror`), keeps a view's current
item apart from its selection (`widgets::CurrentItem`), places tool bar items
as Qt does (`widgets::ToolbarItem`), sizes and places dialogs, tabs,
drop-downs and buttons as Qt and Kirigami do, and gains a pagination and a
date field drawn from the theme (`widgets::Pagination`, `widgets::DateField`),
a title bar (`widgets::TitleBar`) and menu mnemonics.

kde-breeze also states KWin's title bar: the bar, the window icon's box, the
caption buttons and their margins by KWin's rule from the title font, the side
borders `kwinrc` sets, and the caption buttons' hovered and pressed looks, the
close button's lit from the colour scheme's negative text as KWin computes it;
the gpui connector's caption buttons draw them. A Tab into a text field
selects its text as `QLineEdit` does, and adwaita's page tabs follow
`GtkNotebook`: arrows at the ends from the chosen icon set, which press, hold and
repeat as GTK's.

The gpui connector builds against GPUI Kit 1.1.0 and requires gpui-component,
gpui-base and gpui-kit 1.1.0, on official GPUI 0.3.0 by default (the feature
keeps the name `gpui-pre`) or, with `gpui-fast`, on GPUI Fast 0.1.24; Rust
1.100.0 as before ([rationale](docs/archive/todo_v0.8.3_gpui-kit-1.0.0-rationale.md),
[spec](docs/archive/todo_v0.8.3_gpui-kit-1.0.0-spec.md),
[plan](docs/archive/todo_v0.8.3_gpui-kit-1.0.0-plan.md), written for 1.0.0; 1.1.0
came out during the release and replaced it, as the connector does not build
on 1.0.0). An application on GPUI Kit 0.13 stays on the connector's 0.8.2.
The showcase shows GPUI Kit 1.0.0's new parts; the widgets and variants 1.1.0
adds are themed and shown from 0.8.4 on. An application that also
uses egui 0.38 cannot resolve with GPUI Kit 1.1.0 until upstream releases its
fix of `gpui_platform_web` (the connector's README, *Compatibility*).

A release check stops a release while an error or a measurement of
[`docs/todo.md`](docs/todo.md) for its version or an earlier one is open
(`scripts/check_known_errors.py`, run by `scripts/check_release.sh`, the
release script and the publish workflow).

## v0.8.4 — GNOME, Windows and macOS, and GPUI Kit 1.2.0

**Status:** built, not released yet.

The second of the three releases that fix every known error: what was wrong in
an application under `adwaita`, `windows-11` and the macOS presets, the errors
0.8.3's reviews found that 0.8.2 already had, and what was wrong only in the
showcases, documents and scripts. The presets state the values of each
platform's own sources, or what was measured on it where no source states one:
GNOME's controls drawn as a black box, Windows' and macOS' on their runner
images. None of their values is cited without a source. What moves in a layout,
and the way back to Windows' 12 px text, is in the [CHANGELOG](CHANGELOG.md).

- **A preset for macOS 27**, `macos-golden-gate`, the eighth; the macOS reader
  and `Preset::detect` choose it there.
- **The model** states what the three platforms draw and do and KDE does not: the
  arc, ring and spokes of their spinners and the motion of their busy bars, the
  boxes, dots and lines inside a slider, a segment, a tab and a combo box, a side
  bar that is a part of its window, the calendar's days by state, dialogs' button
  rows, and how lists, menus, drop-downs, fields and tooltips answer the pointer
  and the keys on each (`ListInteraction`, `MenuInteraction` and their like).
- **Contrast and transparency:** macOS' Increase Contrast, GNOME's high contrast
  and Windows' contrast themes; the translucent panels of macOS only where the
  application blurs what lies behind them (`ThemeContext::backdrop_blur`).
- **The readers** read the settings they left out: GNOME's pointer, title bar
  buttons, hinting and drag distance, Windows' scroll bar hiding, tooltip, submenu
  and double-click times, macOS' keyboard access and font smoothing. Cinnamon,
  MATE, Xfce and LXQt give their text scale and are watched.
  `watch::UnwatchedSettings` holds what no event reports, and
  `set_title_bar_scheme` sets the scheme of a title bar on Windows.
- **The connectors** draw these parts, gradients, lines of different sides,
  continuous corners and every shadow layer, move them as the theme states and
  answer the keys by its rules. Popovers with an arrow are new in all three. In
  the gpui connector tables, lists and trees select several rows, columns or
  cells, and tabs are dragged into another order.
- **GPUI Kit 1.2.0**, on GPUI 0.3.0 or GPUI Fast 0.1.25, its new charts and 1.1.0's
  variants shown in the showcase. An application on GPUI Kit 1.1.0 stays on the
  connector's 0.8.3.

Detailed design: [spec](docs/todo_v0.8.4_desktops-spec.md) and
[plan](docs/todo_v0.8.4_desktops-plan.md), and for the gpui connector the
[survey of GPUI Kit 1.2.0](docs/todo_v0.8.4_gpui-kit-1.2.0-survey.md).

## Model completeness: what native-theme does not carry

native-theme is to carry everything a platform draws visibly. The gap map lists,
in 2,339 rows, what the six platforms draw that 0.7.2's model could not express:
layered shadows, translucent materials, motion, states and their combinations,
widget variants and sizes, per-corner shapes, colours stated over what lies
behind them, the window's chrome, and over a hundred kinds of controls the
model has no section for. A value no platform document states is measured on
the platform, never left to a toolkit's default.

0.8.0's model has a place for most of these: shadow layers and elevations,
materials, transitions and motion tokens, states and their combinations, four
variant axes, control sizes, surfaces, per-corner and continuous corners,
complex strokes and paints, and the window's chrome. What it does not have yet
is the data: a preset states a value only where a source gives it, so many of
these places are empty in the bundled presets (motion tokens and the shadows
of most parts are stated by kde-breeze since 0.8.3, by adwaita, windows-11 and the
macOS presets since 0.8.4, by material-3 and ios-13 not yet), and filling them is the work
of the 0.8.x releases, one measured or cited step at a time. The model has no
flavor and no density axis (KDE Kirigami, Material 3 Expressive, compact or
touch density) and no control beyond its 34 widgets; each comes with its
data.

The gap map and the model-completeness documents written for the first,
stopped rebuild (2026-10-29; stopped 2026-11-13, its branch `v0.8.0-rc1` kept
read-only) stay the list of what is missing and where each value will come
from: [`docs/archive/todo_v0.8.0_model-completeness-gap-map.md`](docs/archive/todo_v0.8.0_model-completeness-gap-map.md),
[`docs/archive/todo_v0.8.0_model-completeness-rationale.md`](docs/archive/todo_v0.8.0_model-completeness-rationale.md)
and [`docs/archive/todo_v0.8.0_model-completeness-spec.md`](docs/archive/todo_v0.8.0_model-completeness-spec.md).
0.8.0 took over the facts that rebuild verified where they apply, through their
upstream sources.

## Later — the connectors

Each of these maps what the model carries, so it grows with the model's
steps above.

### Full theme geometry in the iced connector

v0.5.9 ships most of it, and v0.7.0 adds `styles::button_toggle`,
`pane_grid`, `expander_frame`, `segment_separator`, `dialog`, `toolbar`,
`toolbar_rule` and `application`. `native_theme_iced::styles`
(feature `widgets`, on by default) has 43 style functions, closures built
from the resolved theme. Twenty-one replace iced's own: every `Style` field —
colours, border radius and width included — of the button (neutral, primary,
danger, success, warning and link classes), text input, text editor,
checkbox, radio, toggler, pick list, menu, slider, scrollable, progress bar,
rule, pane grid split lines, tooltip, a card container and the application's
base style (`styles::application`, the window's background).
`styles::vertical_slider` is the slider's style for iced's vertical slider,
its rail as wide as the vertical track where the theme states the track's
thickness per orientation. `styles::checkbox_over` and `toggler_over` are the checkbox and toggler of a
control drawn on a backdrop rather than on the window (a disabled one is
faded as one widget over it), `styles::button_toggle` is a toggle button,
`styles::toolbar_button` a toolbar's button, `styles::button_default` a
dialog's default button, `styles::scrollbar` is the scrollbar's
configuration, its widths and embedding,
`styles::segmented_control`, `segment`, `segment_separator`, `expander` and
`expander_frame` style the containers and buttons the showcase builds those
widgets from, and `styles::dialog`, `toolbar` and `toolbar_rule` style the
containers an application draws a dialog and a toolbar in, which iced 0.14
has no widget for. 0.8.3 adds seven: `button_background`, which replaces
iced's `button::background`, `button_flat`, the platform's flat button,
`link`, a link visited or not, `pane`, a pane's own fill, and
`container_status`, `checkbox_status` and `progress_bar_status`, iced's
primary, secondary, success, warning and danger classes in the theme's
colours (`StatusRole`). `styles::aw` (feature
`iced_aw`) gives `iced_aw`'s card, menu bar, tab bar, sidebar, selection list,
spinner, badge, labelled frame and date, colour and time pickers the same. Padding, which
iced takes through each widget's builder rather than its `Style`, comes from
`button_padding`, `input_padding`, `text_area_padding`, `combo_box_padding`,
each keeping iced's own default for a side the theme does not state, and, for
any other part, `padding_of`, which gives each side the theme states. A `Style` field the model does not carry is read from iced's
default for that widget, and the theme values iced 0.14 and
`iced_aw` 0.14.1 have no receiver for, or carry only in part (and one
emitted field, `styles::aw::card.close_color`), are listed, with the
upstream lines that show it, in the connector's mapping contract.

The iced classes the plan lists as painting from the palette are replaced:
`styles::checkbox_status`, `progress_bar_status` and `container_status`
take a `StatusRole` and draw iced's `primary`, `secondary`, `success`,
`warning` and `danger` classes in the role's colours, the check box and the
progress bar in their own geometry, the container's box in the corners and
line of the theme's `message.container` of its kind (success, warning,
danger) or of `card.container(NONE)` (accent, secondary); `container_card`
stands for `container::rounded_box` and `button_background` for
`button::background`. `container::dark` stays iced's: a fixed #111111 that
no platform states (iced_widget 0.14.2 `container.rs`, `dark`).
`container::bordered_box` and `button::subtle` stay iced's on purpose: they
paint `background.weakest`, a colour iced derives and no platform states.
`styles::pane_grid` leaves its `hovered_region`, the highlight under a pane
dragged over another, iced's too: the model states no drop target.

**What remains** of the plan:

- helpers for the sizes iced takes through widget builders
  (`Checkbox::size`, `ProgressBar::girth`, a rule's thickness; a switch's
  and a radio's sizes already come through `switch` and `radio`), which an application reads from the `ResolvedTheme` itself
  today (since 0.8.3 `settings`, feature `system-fonts`, gives iced's
  `Settings` the theme's body font and text size);
- shadows on iced's own widgets: the menu, the segmented control's track and
  the expander's frame cast the first outset layer a theme states, without
  its spread (iced's `Shadow` is one outset shadow), and the other styles keep
  iced's own `shadow`. Since 0.8.3 the crate's own widgets and `part_box` draw
  every layer, inset ones and spread included, and kde-breeze states Breeze's
  shadows.

Detailed design: [`docs/todo_iced-full-theme-geometry.md`](docs/todo_iced-full-theme-geometry.md).

### Upstream receivers for the gpui connector

v0.5.8 delivered the connector-side geometry: every widget where
gpui-component 0.6 and later applies the caller's `StyleRefinement` after its own
geometry now takes native heights, paddings, radii, borders and text sizes
through the `geometry` module, and the base layer (scrollbar, resize handle)
takes native values through `base_layer` with automatic re-application. What
remains is geometry on **inner elements the caller's style cannot reach**,
plus the tab properties `Tab`'s render overwrites in the shared style bag,
which is upstream work. It is the set of PRs to gpui-kit, one concern
each, framed as theming flexibility:

- a styled `Theme` scrollbar-style override honoured by `base_theme()`, so
  the connector's observer becomes unnecessary;
- `Tab` keeping the caller's height, radius and text size (its render writes its own into the style bag the caller's setters fill, `tab/tab.rs:986-994` at gpui-component 0.10.0);
- `Theme.shadow` honoured beyond `Button`, and `tokens.shadow` consumed; the
  dialog among them, whose shadow is a literal, two black layers at 10% alpha
  drawn whatever `Theme.shadow` says (`dialog_shadow`,
  `dialog/dialog.rs:345-362` at gpui-component 0.10.0);
- `Size::Size` honoured by `Checkbox` and `Switch`;
- inner geometry exposed: checkbox/radio indicator, switch track and thumb,
  slider track and thumb, separator thickness, resize-handle width, button
  icon gap, popup-menu items, select arrow, accordion arrow;
- a `PopupMenu` item style hook and a `Button::tooltip` style hook;
- a Button label that takes the caller's text size (`button_text_size` on the
  content element shadows it; since 0.7.1 the Medium label is `text_sm`);
- `ColorSelect` applying the caller's refinement to its framed field;
- `DataTable` as `Styled`, or with a text-size setter;
- a hover colour of its own for `SidebarMenuItem`, and a fill for `InputGroup` in light;
- a setter for the gamma and the contrast gpui lays over its text;
- an iterable `IconName::ALL` generated by `icon_named!`;
- public base-palette fields on `ThemeConfigColors` (`blue` … `yellow_light`,
  `theme/schema.rs:660-694` at gpui-component 0.10.0), so a config can carry the whole palette and the
  connector's palette repair becomes unnecessary;
- `Diff`'s code size taken from `mono_font_size` directly: it is
  `rem × mono_font_size / 16` (`diff/mod.rs:526` at gpui-component 0.10.0), so it
  differs from the theme's monospace size whenever the UI font is not 16 px;
- a TextView rule colour separate from `border`: the horizontal rule paints
  the border colour the tables use (`text/node.rs:4768` at gpui-base 0.10.0);
- a scaling `DialogEntrance`: gpui-component 0.10.0 has `SlideDown`, `Fade`,
  `FadeSlide` and `None` (`dialog/entrance.rs:14-27`), so the connector draws
  `dialog.entrance = "scale_fade"` (Windows, GNOME, Material) as a plain
  `Fade`;
- GPUI's own `.tooltip()` honouring gpui-base's `TooltipDefaults`: it waits
  its own 500 ms (`DEFAULT_TOOLTIP_SHOW_DELAY`, `src/elements/div.rs:53` at
  gpui-pre 0.3.12) unless each element is given a delay;
- gpui-base's tooltip hide delay separate from a reshow window: its grace
  period both keeps a tooltip visible after the pointer leaves and shows
  the next trigger's tooltip at once (`tooltip.rs:239-288` at gpui-base
  0.10.0), where a platform's reshow window does only the second.

Gap analysis with citations: [`docs/todo_gpui-full-theme.md`](docs/todo_gpui-full-theme.md).

## Next: v0.8.5 — every known error fixed

0.8.2 showed wrong values and had drawing errors that are on record. 0.8.3, 0.8.4 and 0.8.5
fix all of them, what most users meet first. Each has its specification and its plan; why, by which
rules and in which order is in the
[rationale](docs/todo_v0.8.3_correct-values-rationale.md), and every single error, with its source
and its release, in the [fact files](docs/todo_v0.8.3_correct-values-facts/).

| release | fixes | specification | plan | status |
|---|---|---|---|---|
| **v0.8.3 — KDE** | what is wrong in an application under `kde-breeze`, shared connector code included | [spec](docs/archive/todo_v0.8.3_kde-spec.md), with a part for [gpui](docs/archive/todo_v0.8.3_kde-spec-gpui.md), [egui](docs/archive/todo_v0.8.3_kde-spec-egui.md) and [iced](docs/archive/todo_v0.8.3_kde-spec-iced.md) | [plan](docs/archive/todo_v0.8.3_kde-plan.md) | delivered (above) |
| **v0.8.4 — the other desktops** | GNOME, Windows and macOS, a preset for macOS 27; the errors 0.8.3 found that 0.8.2 already had; what is wrong only in showcases, documents and scripts | [spec](docs/todo_v0.8.4_desktops-spec.md) | [plan](docs/todo_v0.8.4_desktops-plan.md) | built, not released yet (above) |
| **v0.8.5 — iOS and Android** | `ios-13`, `material-3` on Compose 1.5.0, a preset for iOS 26, the user's settings read on both systems | [spec](docs/todo_v0.8.5_phones-spec.md) | [plan](docs/todo_v0.8.5_phones-plan.md) | planned, next; looked through again once 0.8.4 is out |

Until v0.8.5 is out, `material-3` and `ios-13` keep the errors 0.8.2 has.

### v0.8.5 — iOS and Android

- Both presets corrected; iOS 26's look as a preset of its own.
- Light or dark, contrast, text size and reduced motion read on both systems.

### After that

Wishes, the entries of [`docs/todo.md`](docs/todo.md) of the class `[wish]`: nothing that ships is
wrong without them.

## Beyond v0.8

No milestone targets committed yet. Likely candidates:
- slint, other connectors
- Expanded preset coverage (platform themes for more macOS / Windows versions)
- Additional icon-set bundles if demand emerges
