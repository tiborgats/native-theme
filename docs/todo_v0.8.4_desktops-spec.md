# v0.8.4 (GNOME, Windows, macOS; GPUI Kit 1.2.0; showcases, documents, scripts): specification

Status: written 2026-12-14; brought up to date on 2026-12-31 with the released 0.8.3, the measurements made in
advance, every open entry and the survey of GPUI Kit 1.2.0. Approved on 2027-01-01. The plan is
[todo_v0.8.4_desktops-plan.md](todo_v0.8.4_desktops-plan.md).

It builds on the [rationale](todo_v0.8.3_correct-values-rationale.md) (C1 to C14) and on
[0.8.3's specification](archive/todo_v0.8.3_kde-spec.md) ("the shared specification"): its rules for every lane, its
way to state and draw shadows (§4) and its release check (§5) hold here and are not repeated. Its parts for
[gpui](archive/todo_v0.8.3_kde-spec-gpui.md), [egui](archive/todo_v0.8.3_kde-spec-egui.md) and
[iced](archive/todo_v0.8.3_kde-spec-iced.md) hold the means found for each toolkit. One rule is gone (the maintainer,
2026-12-31): before 1.0.0 no release owes the one before it compatibility. A public type is changed where that is the
better model, and the CHANGELOG marks it **breaking**. C6's three limits and every test of old files or old
constructors end with it.

**Where a value stands.** A builder takes each value from these, the later beating the earlier:

1. the rows of [gnome.md](todo_v0.8.3_correct-values-facts/gnome.md),
   [windows.md](todo_v0.8.3_correct-values-facts/windows.md) and [macos.md](todo_v0.8.3_correct-values-facts/macos.md);
2. their sections *Measured in December 2026*: errors no older row held, keys E1 and on;
3. [measured/gnome.md](todo_v0.8.3_correct-values-facts/measured/gnome.md),
   [measured/windows.md](todo_v0.8.3_correct-values-facts/measured/windows.md) and
   [measured/macos.md](todo_v0.8.3_correct-values-facts/measured/macos.md): rows R correct the row they name, rows A
   answer a question this specification asked, rows O are open;
4. a decision of this specification.

The measured rows themselves (GN, W, MAC and the others) are in `measured/gnome-rows.md`, `windows-rows.md` and
`macos-rows.md`; [gnome-black-box.md](todo_v0.8.3_correct-values-facts/gnome-black-box.md) holds the GN rows the
preset cites since 0.8.3. A row is named by its file and key: GNOME 3.6, Windows E3, macOS 100, backlog 5892, exceptions 583,
limits L27.

## 1. Scope

| source | rows | where their unit stands |
|---|---|---|
| gnome.md, windows.md, macos.md, the rows of 2026-12-14 | 247 | §10 |
| the same files, *Measured in December 2026* | 101 (39, 34, 28) | the column `unit` there |
| backlog, exceptions and limits rows of 2026-12-14 | 282, of which 245 have an open entry today | §10 |
| entries of [todo.md](todo.md) that came later | 179 | [open entries](todo_v0.8.4_open-entries.md) |
| faults found while 0.8.3 was built, in no entry yet | 122 | the same file |
| the move to GPUI Kit 1.2.0 | tasks T1 to T11 | [its survey](todo_v0.8.4_gpui-kit-1.2.0-survey.md) |

Not every entry is built. Of the later 301, the sorting found 23 already built or no defect, 39 that are the toolkit's own
doing (`[toolkit]`), 30 wishes and 2 `[unknown]`; each with its reason in the file named. They are listed for the maintainer
before the release (C7). No entry leaves the list because of its size.

A row whose unit starts is first compared with the preset as it is: 0.8.3 corrected part of `adwaita` already (notebook
tabs, tool bar, menu bar, status bar, the lines' translucent colours, much of high contrast). A row it met is closed with
the row of gnome-black-box.md that shows it, not built again.

**Not built:** a form beside the one the platform shows by default (GNOME's `.rich-list`, `.short`, wide alert; Windows' menu
padding for touch); `interaction` variants beyond K7 and K8, where unstated means the toolkit's own; the placement of odd
half pixels on these platforms (nine entries, at most one device pixel).

**Decisions that apply:** C2 (which source wins), C3 (Windows' text), C4 (derived from the user's accent), C5 (measure, then
state nothing), C7, C8 (contrast), C10, C11, C13, C14.

**Versions** (looked up 2026-12-31): WinUI 2.7.2; the Windows Community Toolkit 8.3.261208 (stable); GTK 4.24.2;
libadwaita 1.10.0; GPUI Kit 1.2.0 with GPUI 0.3.0 and GPUI Fast 0.1.25; egui 0.38.1; iced_aw 0.14.1. macOS 15, 26 and 27 run on GitHub's machines; 12, 13 and 14 do not.

## 2. The model

### 2.1 Additions and changes (unit A1)

Each comes with its patch, its key in theme files and the snapshots.

| addition | type | filled by | for |
|---|---|---|---|
| `slider.thumb_dot(query)` | part rules; its size per state in `min_size` = `max_size` | Windows | X10 |
| `slider.container(query)` | part rules, as `checkbox.container`: its `focus` is the ring round the whole control | Windows | Windows E6 |
| `dialog.button_row` | `PartStyle`: its fill. Its line is `area_line`, its padding `footer_padding`, both there | Windows | X2 |
| `combo_box.arrow_button(query)` | part rules: fill, corners, size, margin. `arrow_area_width` stays the column's width | macOS 12 to 15 | macOS 112 |
| `combo_box.chevron_shape` | `Option<MarkShape>`, beats `marks.arrow` for that part | macOS | macOS 98, 112 |
| `combo_box.item_icon(query)` | icon rules, as `list.item_icon` | all | open entries, egui |
| `splitter.grip(query)` | part rules | Windows, macOS | D23, U28; macOS 77 |
| `tab.separator(query)` | `PartRules<TabMatcher>`; asked with the union of both neighbours' `SELECTED` and `HOVERED`, under which Windows' rules hide it | Windows | backlog 118 |
| `segmented_control.indicator(query)` | part rules, as `tab.indicator` | Windows | L204 |
| `list.selection_indicator`, `sidebar.selection_indicator`, `combo_box.selection_indicator` | part rules: the bar at the start of a selected row | Windows | Windows E13 to E15 |
| `expander.arrow_button(query)` | part rules: the box round the arrow | Windows | Windows E26 |
| `spinner.ring_color` | `Option<Color>`: the full ring under the arc, with the arc's width | GNOME | GNOME 3.10 |
| `spinner.spokes`, `SpinnerKind::Spokes` | `Option<SpinnerSpokes>`: `length`, `width` as parts of the diameter, `opacities` one per spoke | macOS (iOS in 0.8.5) | macOS 19, 79 |
| `spinner.arc_motion` | `Option<ArcMotion>`: `min_degrees` and `max_degrees`; `grow_ms`, `shrink_ms`, `rest_ms`; linear in between, the difference to the recording written beside the value. `turns`: `TrailingEnd` or `Middle`, the point of the arc that turns evenly, `period_ms` being its one turn; the ends follow from the length | GNOME (GN-84.15: `TrailingEnd`, about 1170 ms); Windows (E71: 0 to 180 degrees, 1000 ms each way, no rest, `Middle`, 2000 / 3 ms: the middle turns 540 degrees in each half) | backlog 385 |
| `spinner.ignores_motion` | `Option<bool>`: goes on under reduced motion, as `progress_bar.indeterminate_ignores_motion`. All three connectors stop the spinner today | GNOME, for both | GN-31, GN-72 |
| `progress_bar.indeterminate_motion` | `Option<IndeterminateMotion>`: `Slide { length }`, to and fro; `GrowShrink`; `Segments`, a list of `IndeterminateSegment { length, from, to, start_ms, end_ms, timing }`, lengths and left edges as parts of the bar's width, each moving one way and out of sight before and after. `indeterminate_period_ms`, which exists, is the full cycle. Under `Segments` the groove is drawn only where the theme states its fill | GNOME, macOS; Windows (E69: two segments) | GN-84.17, macOS R4 |
| `FocusIndicator::timeout_ms` | `Option<u32>`: how long the ring stays after the last key | GNOME (3000) | backlog 2122 |
| `FocusIndicator::transition`, `exit_transition` | `Option<Transition>`: how the ring comes and how it goes | GNOME (200 ms both ways), macOS (230 ms, gone at once), KDE (at once) | GNOME E28, macOS E1, KDE K51 |
| `FocusIndicator::offset_sides` | `Option<f32>`: `offset` at the left and right edges where it differs there | Windows (5) | Windows E6 |
| `FocusIndicator::travel` | `Option<FocusTravel>`: `outer` and `inner`, how far outside its place each edge of the ring's stroke begins as the ring comes | GNOME (4, 6); macOS (10.7, 0) | GN-84.13; MAC-16.2, MAC-60.41 |
| `CaretSpec::fade_ms` | `Option<u32>`: how long each edge of a blink fades | GNOME (300), macOS (120) | backlog 1689 |
| `MarkShape::Lines { round }` | takes `round_ends`' place: a line's ends **and** its corners are round; false is square ends and mitred corners | GNOME, Windows, macOS: round; KDE: false | fits M1 to M17 |
| `CaretTyping::Unaffected` | typing leaves the blink alone, the caret only moves. The caret's width needs no field: the preset computes int(line x 0.04 + 1) from the field's line height | GNOME (GN-34, GN-74) | backlog 1649 |
| `dialog.entrance_scale` | `Option<f32>`: where `ScaleFade` starts | GNOME (0.8), macOS (0.9 on 15, 26 and 27) | limits, design run 6 |
| `dialog.entrance_fade_transition` | `Option<Transition>`: the entrance's fade where it runs apart from the growth | macOS | MAC-60.37 |
| `popover.entrance_scale` | `Option<f32>`: the size a popover with an arrow grows from, about the arrow's tip, and goes back to; 1 is a fade alone | macOS (0), GNOME and KDE (1) | MAC-60.35 |
| `dialog.scrim_transition` | `Option<Transition>`: the dimming behind a dialog where it has a time of its own; else it comes with the dialog's opacity | macOS (linear: 241 ms on 15, 271 on 26, 251 on 27) | MAC-60.37 |
| `menu.unroll`, `menu.submenu_unroll`, `combo_box.list_unroll`, `combo_box.list_exit_unroll` | `Option<PanelUnroll>`: `hidden`, the part of the height cut off at the closed end; `content_moves`, whether the rows slide with the cut; `transition` | Windows (menu 0.5 and submenu 0.67, the rows sliding, 250 ms; list 0.5 in 250 ms, closing to 0.85 in 167 ms, the rows still) | Windows E73, E75 |
| `timings.menu_linger_ms` | `Option<u32>`: how long a menu or a list stands after a click on one of its items | macOS (118 on 15, 116 on 26, 125 on 27) | MAC-60.32 |
| `checkbox.check_reveal_transition` | `Option<Transition>`: the time in which the mark is drawn along, at its full strength | Windows (317 ms) | Windows E146 |
| `scrollbar.reveal_transition`, `scrollbar.hide_transition` | `Option<Transition>`: how a hidden bar's opacity comes and goes | GNOME (1000 ms both ways, cubic ease-out, fitted to the frames of GN-84.19); Windows (hides in 123 ms, with the animations off too) | GN-84.19; W-99 |
| `progress_bar.indeterminate_rest_ms` | `Option<u32>`: how long the busy bar's fill rests at each end, at its least length | macOS (175 on 15, 122 on 26 and 27) | MAC-49.1 |
| `menu.scroll_step_ms`, `menu.page_scroll` | `Option<u32>`, the time between two rows while the pointer rests on a scroller; `Option<f32>`, the part of its view a page key takes the menu by | KDE (50); GNOME (0.9) | K1005; GN-89.15 |
| `sidebar.width` | becomes `Option<SidebarWidth>`: `Fixed(px)` or `Fraction { of_window, min, max }` | GNOME (0.25, 180, 280, the two growing with the text scale: R10), macOS (0.15, 140, none), Windows (320), KDE as today | backlog 4220 |
| `toolbar.button_focus` | replaces `button_takes_focus`: an `Option` of `Never`, `Tab`, `TabAndClick` | all | backlog 2214, W-67 |
| `typography.mnemonic_delay_ms` | `Option<u32>`: how long Alt is held before the lines show | GNOME (300) | KDE K667 |
| `MnemonicUnderline::NoMnemonics` | neither line nor key; `Never` keeps the keys | macOS; Windows states `Never` | KDE K667 |
| `input.step_buttons` | `Option<StepButtons>`: `Column { inset, width, height }`, the column of two arrows, or `Row { inset, button_width, button_height }`, minus before plus. It takes `step_column`'s place | KDE `Column`, GNOME `Row` | GNOME E22 |
| `input.step_button(query)` | part rules: the box of one step button | GNOME | GNOME E22, E29 |
| `splitter.grab_width` | `Option<f32>`: where the pointer takes hold; at least `divider_width` | GNOME | GNOME E35 |
| two icon roles, a chevron to the start and to the end | `IconRole::ChevronStart`, `ChevronEnd`; `NavBack` and `NavForward` stay the arrows | all icon sets | GNOME GN-77 |
| `ProgressLabelLayout::GtkProgressBar` | the value above the bar | GNOME | KDE K237 |
| variants of the `interaction` enums of list, side bar, menu, combo box and input | GNOME's and macOS's keys and presses, one variant each; Windows' where F1 reads them, added by W1 | K7, K8 | KDE K185, K264, K267, K278, K503, K555 |
| `list.takes_focus_at_press` | `Option<bool>` | macOS | the macOS list datum |
| `list.striped_highlight_fills_row` | `Option<bool>`: among stripes a chosen row is filled to the list's edges, with square corners | macOS (`true`) | MAC-60.58 |
| `theme.tree`: `indent`, `arrow_gap`, `arrow_icon_gap`, `arrow_shape`, `toggles_at_press`, `highlight_after_arrow`, `branch_line`, `branch_line_disabled`, `branch_line_arrow_room`, `rows_transition`; `row`, `highlight`, `selection_indicator`, `item_label`, `arrow`, `arrow_button` (each asked by a query) | `TreeWidget`: what a tree adds to `list`, whose rows its rows are. Lengths in `Option<f32>`, the shape an `Option<MarkShape>`, the two answers `Option<bool>`, the lines `Option<Stroke>`, the slide an `Option<Transition>`; part, text and icon rules, of which the first four state only what is not the list's | KDE (20 a level, lines, 250 ms); GNOME (20); Windows (16, at once); macOS (13; when the arrow's press counts, whether the highlight leaves it out and the slide wait for the Mac run) | K1304 to K1310; GN-95.1 to GN-95.7; Windows E150 to E155; MAC-60.70 to MAC-60.72 |
| `window.title_align` | `Option<TitleAlign>`, the type `layout` has | KDE, GNOME and macOS 15 `Center`; macOS 26 and 27, Windows `Start` | macOS E14 |
| `SystemOverrides::tooltip_show_ms`, `tooltip_reshow_delay_ms`, `menu_hover_open_ms`; `switch_state_glyphs`; `full_keyboard_access` | `Option<u32>`; `Option<bool>` | Windows' reader; GNOME's and macOS'; macOS' | backlog 5467; GNOME E30; Windows E22; macOS E19 |
| `ThemeContext::with_display_backend(DisplayBackend)` | `X11` or `Wayland`, §3 | the application | backlog 5500 |
| `ThemeContext::x11_font_text_scale` | a public `Option<f32>` with `serde(default)`: the text scale the X11 font size holds already. On X11 resolution divides `text_scale` by it, so an application's own zoom over the system's scale stays; `with_text_scale` leaves it as it is | the readers | backlog 5500 |
| `UiTimings::drag_rule` | `Option<DragRule>`: `Manhattan` (KDE's, today bound to the distance) or `PerAxis` | each platform's as F1 reads or measures it; KDE's rule where unread, with a limits row | macOS E16, GNOME E25 |
| `UiTimings::tooltip_reshow_from` | `Option<TooltipReshowFrom>`: the time in which the next tooltip comes sooner counts from when the last one was `Shown` or `Closed` | KDE `Shown`; GNOME, Windows `Closed` | KDE K98, GNOME E138, Windows E94 |
| `TooltipDismissal::GtkTooltip`, `WinUiToolTip` | what closes a tooltip there | GNOME, Windows | GN-92.19 to 92.21; W-125, W-126 |
| `ButtonInteraction::GtkButton`, `WinUiButton`, `NsButton` | the keys and presses of GTK's, WinUI's and AppKit's buttons, check boxes, radio buttons and switches | GNOME; Windows; macOS | GN-89.26; Windows E144; F2F-1.1, F2F-1.2, F2F-2.1 |
| `button.takes_tab` | `Option<bool>`: whether Tab gives these, a drop-down and a slider the focus | KDE, GNOME, Windows `true`; macOS as Full Keyboard Access is set | K205, K918; GN-84.13, GN-92.6; W-51, W-92; F2F-1.1 |
| `SliderInteraction::GtkScale`, `WinUiSlider`, `NsSlider` | the keys, the wheel and the presses of GTK's, WinUI's and AppKit's slider | GNOME; Windows; macOS | GN-92.6, GN-93.1 to GN-93.3; Windows E145; F2I-9.1, MAC-48.2 |
| `switch.container(query)` | part rules, as `checkbox.container`: its `focus` is the ring round the track and the label | Windows | Windows E134 |
| `switch.on_mark(query)`, `switch.off_mark(query)` | part rules: the marks that tell on from off without colour, drawn where `switch.show_state_glyphs` is `true`; the margin is the distance from the track's end | GNOME (both); macOS (`on_mark`) | GN-83.24, GN-84.22; MAC-53.2, MAC-56.3 |
| `expander.content(query)` | part rules: the fill and the padding of what an expander holds | Windows | Windows E26, E141 |
| `message.symbol(query)`, `icons::message_symbol_name` | icon rules, and the symbol's name in an icon set: the second picture that lies on `message.icon` | Windows | Windows E140 |
| `win_ui_search_key`, feature `text-search` | a function: the form in which the letters typed on a combo box are compared with its items | the core; Windows' rules ask for it | Windows E149 |
| `CaretTyping::RestartsAtKey` | each key's press starts the blink again | GNOME's text area | GN-86.7 |
| `list.selects_at_press`, `sidebar.selects_at_press` | `Option<bool>`: a row is chosen at the press or at the release | macOS 15 and 26 `true`, 27 `false` | macOS 110, 116 |
| `dialog.button` | `PartStyle`: what a button of a dialog states instead of `button.body` | GNOME, macOS: corners and least height | macOS 90 |
| `dialog.button_row_max`, `button_stack_gap`, `button_stack_cancel_gap` | `Option<u32>`, more buttons stand in a column; `Option<f32>`, the gap in it; `Option<f32>`, the one before Cancel where it is another | macOS (2, 6; before Cancel 16 on 15) | macOS 90; F2D-2.4 |
| `group_box.title_placement` | `Option<TitlePlacement>`: `Inside` the frame, as where unstated, or `Above` it; `title_padding`'s bottom may be negative | macOS 15, 26 `Above`; on 27 the title was not read | MAC-CTL-13.1, MAC-CTL-13.2 |
| `toolbar.text_button_stroke` | `Option<Stroke>`: the line of a tool button that shows a text, in each state `toolbar.button` states none for | macOS 15 | MAC-17.2, MAC-54.2 |
| `dialog.text_align` | `Option<DialogTextAlign>`: `Start`, `Center`, `StartWithBody`, centred only without a body text, or `StartWithContent { body_lines }`, centred without a control of the application's and with a body text of fewer lines | KDE, Windows `Start`; GNOME, macOS 15 `Center`; 26 `StartWithBody`; 27 `StartWithContent` of 12 lines, the suppression box being a control too (decided 2027-01-01; what lies between one line and twelve, a Mac run) | KDE K1296, GNOME E17, macOS E13, MAC-58.8 |
| `dialog.area_line_placement` | `Option<DialogAreaLinePlacement>`: `HeaderAndFooter` while the content scrolls, `FooterOverMore`, `FooterAlways` | KDE; GNOME; Windows | KDE K136, GNOME E137, Windows X2 |
| `dialog.area_line_shade` | `Option<f32>`: how far above the footer's line its shade runs out | GNOME (4) | GN-92.11 |
| `scrollbar.reveal` | `Option<ScrollbarReveal>`: what shows a hidden bar: `Scroll`, `ScrollOrBar`, `ScrollOrPointer` | macOS `ScrollOrBar`; GNOME, Windows `ScrollOrPointer` | macOS E16, GNOME E24, Windows E93 |
| `scrollbar.track_painted_width` | `Option<f32>`: the painted part of a groove wider than it | GNOME (8), macOS 26 and 27 (11) | GNOME E38, macOS 23 |
| `expander.arrow_shape`, `menu.check_shape`, `menu.submenu_arrow_shape` | `Option<MarkShape>`, each beats `marks` for that part | macOS; Windows; Windows | macOS 98, Windows X5 |
| `menu.check(query)`, `combo_box.item_check(query)` | icon rules: the mark of a checked menu item and of a list's chosen row | GNOME, Windows, macOS; GNOME, macOS | GNOME E59, E35, Windows X5, macOS 81 |
| `combo_box.item_check_placement` | `Option<RowCheckPlacement>`: `Leading { inset, room }` or `Trailing`; unstated, a row has no mark | macOS; GNOME | macOS 81, GNOME E35 |
| `combo_box.item_icon_text_gap`, `item_icon_room` | `Option<f32>`: between a row's icon and its text; what an icon adds to the row's height | KDE, macOS; KDE | KDE K1282, macOS E22 |
| `combo_box.edit_arrow_button(query)`, `edit_arrow_focus` | part rules: the box behind an editable combo box's arrow; a focus indicator of its own | GNOME, Windows; GNOME | GNOME E148, Windows E137 |
| `combo_box.edit_field(query)` | part rules, asked as `field` is; only `corners` is read, and where unstated `field`'s hold | macOS (by control size from mini to large: 3, 4, 5, 5 on 15; 6, 6, 6, 7 on 26; 4, 5, 6, 7 on 27) | MAC-RDS-2.6, fits C8 |
| `calendar.container`, `day(query)`, `day_label(query)` | part rules and text rules, the days asked with a `CalendarDay`: `InMonth`, `Today`, `OtherMonth` | GNOME, Windows | GNOME E31, E127, Windows E12, E130 |
| `calendar.weekday_label`, `calendar.refused_day_strike` | `TextStyle`, the weekdays' names; `Option<DayStrike>`: `color`, `width` and `side_em`, the line over a day that cannot be chosen, `DayStrike::line` its ends in a cell | Windows | W-27, Windows E130, E147 |
| `spinner.max_diameter`, `stroke_scales` | `Option<f32>`, `Option<bool>`: the greatest size drawn; whether the arc's stroke grows with the size | GNOME (64); GNOME, Windows | GNOME E36, Windows E72 |
| `spinner.period_ms` | `Option<f32>`, as a turn of Windows' ring is no whole number of milliseconds | all | Windows E71 |
| `toolbar.image_button_width` | `Option<f32>`: the width of a button that holds an image alone | macOS 15 (40), 27 (36) | MAC-57.16, MAC-60.59 |
| `message.label_align` | `Option<TitleAlign>` | KDE `Start`, GNOME `Center` | KDE K331, GNOME E67 |
| `window.inactive_content_opacity` | `Option<f32>`: what an application puts in the title bar, in a window that is not active | GNOME (0.5) | GNOME 3.14 |
| `window.tiled`, its `line` and `line_inset` | the line of a tiled window and its place | GNOME | GNOME E16 |
| `typography.rendering.coverage` | `Option<TextCoverage>`: `Linear`, or `DirectWrite { gamma_level, contrast_level }` | KDE, GNOME `Linear`; Windows `DirectWrite` | backlog 31 |
| `ThemeContext::backdrop_blur` | `bool`, off by default, §5 | the application | macOS E10 |
| `watch::UnwatchedSettings`, the subscription's `diagnostics()` | the settings no event reports, §4; what a subscription could not watch | the core | §4, G4 |
| `set_title_bar_scheme`, `continuous_corner` | functions, §4 and §6 | the core | backlog 4946, fits C1 |
| variants of `RequiredValue` | one per required value a NO SOURCE row names and 0.8.3 has none for; A1 lists them from the rows | - | C5 |

**Decided, with what was weighed:**

- **The check mark** (GNOME's and Windows' are filled outlines, not lines of one width). A filled `MarkShape` would hold them
  exactly, but the points would be copied from the platform's own artwork, under licences the crate does not carry.
  Taken: `MarkShape::Lines`, fitted to our captures, with the greatest difference written beside the value. `Filled` is not
  added.
- **The spinner's arc.** A turning arc of constant length was the simpler choice, but the growing arc is what a user sees all
  the time a spinner is shown. Taken: one more field. `spinner.timing`, planned before, is dropped: macOS draws a new
  picture every 33 ms and `period_ms` (800) says all of it.
- **The side bar's width.** One number with a window named would be wrong at every other window.
- **A context for the display backend**, not a second constructor: `ThemeContext` already takes what only the connector
  knows (`with_display_scale`, `with_decoration_direction`).
- **The keys of a label's letter** (Alt and the letter; what happens where two share one) are KDE's rules on GNOME and Windows
  too, as our own choice: both systems have such keys, and no row reads their rule for a shared letter. A limits row says so.
  `typography.mnemonic_line`, the line's place, stays unstated there, which leaves it to the toolkit.

**Rings and lines.** `checkbox.container` and `radio.container` exist; what is missing is a `Ring` drawn round them
(K3). `StrokeAlign::Outside` keeps a line inside the part's box and ends the fill at the line's inner edge; a line
outside the box is a shadow layer with a spread and no blur, on all three platforms (C11). On an indicator's stroke
`StrokeAlign` has no meaning; the public text says so (backlog 5772).

**Written down as limits, no field:** GNOME's submenu that slides into the same panel and its glow at a scrolled edge; the
icon a sheet of macOS 26 hides; the fill behind text being composed (macOS); the clear button in a text box and the key tips
(Windows), and metrics that are not hinted (GNOME; `TextRendering` has no field for them).
Each is one row in `limits.md` with its measured value.

### 2.2 The fields 0.8.3 added

They all exist and are drawn; what these platforms put there is in the three tables of `measured/`. What is still to be
read, by unit F1, none of it a new run:

| platform | field | where |
|---|---|---|
| Windows | the shapes of `marks.check`, `mixed`, `arrow` | the captures kept, fitted |
| Windows | the progress bar and ring of unknown length; the motions of menu, tooltip, popover and combo list; the list's corners; `menu.section_label`; `overscroll`, `scroll_edge_fade`; `spelling_error`; `splitter.grip` and the Toolkit's sizer, card and group box at 8.3; the keys of list, side bar, menu, combo box and number field; the rule by which a drag starts (Microsoft's page on `SM_CXDRAG`) | WinUI's and the Toolkit's source (MIT) |
| GNOME | the popover's arrow; the greatest width of a tooltip; a toast's shadow; the rule by which a drag starts | black box on this machine |
| GNOME | the settings of Cinnamon, MATE, Xfce and LXQt (G4) | their published schemas |
| macOS | the shapes of the marks, the spokes' opacities, the gap between segments, a menu heading's colour | the captures of October and December |
| macOS | whether AppKit has a message bar and a badge; `dialog.button_icons` | Apple's documentation |

GTK's, libadwaita's, Qt's and KDE's source is not opened for any of them (the clean-room rule): what is not in a row is
measured. A value none of this gives stays unstated or `[unknown]`; it is not searched for further and holds up no unit.

For the fields 0.8.3 added that neither a row nor this table names, nothing is stated.

## 3. GNOME

**Values** (G1, G2): the rows, and C2's paragraph on 3.23. A part gets its own value before a shared role changes: the
slider's and progress bar's track and the scroll bar's handle before `foreground_muted` (1.2), the side bar's selected row
before the selection (1.6). Decided:

- `window.title_bar.fill` is the window's own colour (#fafafb, #222226): a header bar in an `AdwToolbarView`, the form
  applications use, has no fill of its own (E9).
- In a window that is not active the whole header bar is at half strength, buttons and icons too, not the title alone
  (R13 beats 3.14).
- A submenu opens beside its row in all three toolkits, so `submenu_offset` is that of GNOME's nested form, -6.

**Derived from the accent** (G3, C4): link, visited link, both selection tints and the rows' tints under the pointer are
computed by `lay_accent_over` with the functions the builder uses for its own blue, so that the reader with GNOME's
blue gives exactly the preset. A palette keeps the `link` it brings; only an accent given beside it replaces it. That equality is a test, for all nine accents (their colours: GN-2, GN-3, GN-72). The side
bar's selection and the spinner stop following it.

**High contrast** (G3): 1.37's table and GNOME E29 as rules of `Contrast::High`, beside what 0.8.3 built
(`lay_high_contrast_lines_over`). The same values hold under a palette, where today pre-mixed fills keep Adwaita's
colours (backlog 5777): each fill is computed from the palette's text colour, and the status texts take the
first of these colours whose contrast on the status fill is at least 4.5: the preset's rule's, the palette's window background, its foreground, white
or black. With 3.0, the code's ratio before (`MIN_TEXT_CONTRAST`), adwaita's stayed below 4.5 on the bundled palettes. Nor does a fixed colour of a
platform stay under a palette as a ground or a text where the palette has a role for it, in any preset; a layer of a platform keeps its alpha, in the palette's
colours (windows-11: the menu, the drop-down list and the selected tab are `surface_bg`, the focused field and the calendar `view_bg`; a neutral fill or
stroke of WinUI is `foreground` where it takes the ground towards the scheme's text and `surface_bg` where it takes it the other way; the InfoBar's error,
warning and success grounds are `window_bg`, as far towards the palette's status colour as WinUI's are towards its own, worked out from WinUI's colours; an inactive window's title
is `foreground_muted`; kde-breeze's close button is lit from `error`). High contrast is not touched by this. A build without
`portal` gives the preset and a diagnostic instead of an error.

**Motion** (K5). Buttons, a close button, check fills, a switch's track and the focus ring take 200 ms on
`CubicBezier(0.25, 0.46, 0.45, 0.94)`, and so do a column's title, a slider's groove and every other fade of a control's look
(GN-92.16); a scroll bar takes 200 ms, linear (GN-84.19, GN-92.16); rows, the expander's arrow, a switch's thumb and the panels of
menu, popover and tooltip have none (R2).
*Under reduced motion:* GNOME's own small fades go on (R3). Taken: ours stop, as under every preset, since a user who
asks for less motion loses nothing by it; a limits row says so. The spinner and the pulsing progress bar go on (`ignores_motion`,
§2.1). A pulse's full cycle is about 3.1 s at a width of 240 (GN-84.17): GTK's has a speed, ours a time, and the value says so.

**The reader** reads, through the functions it has:

| setting (`org.gnome.desktop.…`) | fills | row |
|---|---|---|
| `interface font-rendering`, and only where it is 'manual', `font-hinting` | `typography.rendering`; the preset states grey smoothing and slight hinting | R1; backlog 31 |
| `interface accent-color`, where the portal gives none; the name's colour from the preset's table | the accent | 4.3 |
| `interface cursor-theme`, `cursor-size` | `layout.cursor_theme`, `cursor_size_px` | backlog 5892 |
| `wm.preferences button-layout`; a name that is no caption button, as 'appmenu', is skipped | `window.caption_layout` | backlog 5892 |
| `peripherals.mouse double-click`, `drag-threshold` | `double_click_ms`, `drag_threshold_px`; the preset states 400 and 8 | GNOME E25 |
| `a11y.interface show-status-shapes` | `switch.show_state_glyphs` | E30 |

`titlebar-font` is no longer read nor watched (4.1); `font-antialiasing` and `font-rgba-order` are not read, since GTK does not follow
them. Every key newly read joins `WATCHED` in the watcher; one the portal
turns out not to send on is read again with the next change, and a limits row names it. The icon theme applies in both schemes (backlog 1671).

**Desktops without a reader** (G4: Cinnamon, MATE, Xfce, LXQt and others): text scale and high contrast come from the
desktop's own settings, with the tool the icon theme is read with already (`gsettings`, `xfconf-query`). F1 names the key
for each desktop from its schema; a desktop without such a setting keeps the default. They are watched through the
portal's signal and, for a key only the desktop's own schema has, through the same tool's monitor command, which ends with
the subscription (L51).

**X11 programs in a GNOME session** (backlog 5500): the text scale is drawn twice, because X11's font size holds it
already. Beside the text scale the reader puts the one the X11 font size holds into the context (`x11_font_text_scale`,
§2.1; GNOME and Budgie, and each desktop of G4 for which F1 finds it so). The text scale is divided by it where the backend is
`X11`, and where no backend is told and the session's type is `x11`. So an application that calls nothing is right in an X11
session on every desktop, as it is under GNOME today. The connectors get a resolved theme, so the application
sets the backend on its context: the gpui connector offers a function that names it (from `App::compositor_name()`), in egui
and iced the window says it, and the three showcases and READMEs show the call.

**Bold text in gpui** (P2; exceptions 583, 744): gpui asks the system for every face at normal weight, so GNOME's bold
labels (3.1) would not show. First trial: hand gpui's text system a bold face made from the variable font file. If it
draws, the connector does so for the interface family on Linux. If not, the trial is written down and the entry becomes
`[toolkit]`.

## 4. Windows

**Text** (W3, C3). The family follows WinUI's own code (the method `GetDefaultFontNameString`):

1. The language is the first entry of `Windows.Globalization.ApplicationLanguages.Languages`; where the call fails, `en-US`.
2. For exactly `ja`, `ja-JP`, `ko` and `ko-KR` the family is `LanguageFontGroup(language).UITextFont.FontFamily`.
3. Otherwise "Segoe UI Variable" on Windows 11 where the language is written in Latin script alone, else "Segoe UI".

WinUI asks `GetLocaleInfoEx` for the scripts. `Language::Script`, which is safe, never names a wrong script, but it answers
"not known" for 140 of Windows' 927 locales and rejects 15 (W-82):

| option | for | against |
|---|---|---|
| **a. `Language::Script`, and a table of the locales it does not know that are not written in Latin alone** (37 by W-82; the 11 rejected names that are not Latin are sort orders, as `zh-CN_stroke`, and take their language's row) | no new `unsafe`; right for all 927 locales read | a table in the reader; a locale Windows adds later counts as Latin until the table is read again |
| b. `GetLocaleInfoEx` | what WinUI does | a new `unsafe` call |
| c. the table of the 107 that are Latin | the same | twice as long |

a. The table is written from W-82's readings, with the run as its source, and a test holds it against them.

**The name each toolkit is handed** differs (R2): gpui "Segoe UI Variable Text", which has the true weights; egui "Segoe UI
Variable"; iced "Segoe UI Variable" at weight 400 and the static Segoe UI for the others, since iced finds the variable
font at 400 only (`[toolkit]`). The core states WinUI's name; each connector translates it, and falls back to "Segoe UI"
where the font is missing (Windows 10).

The size is the builder's; the reader's caption, message, menu and status fonts are not read any more (the title is the preset's, 12 px at 400), and `SM_CXVSCROLL` and
`SM_CYVTHUMB` are no longer laid over (V1 to V6). Enlarged text follows WinUI's formula,
`size + max(18 - e * ln(size), 0) * (factor - 1)` (V11; confirmed, W-43). The body's line height is 1.3301, the code font's 1.162.

**The reader** also reads, all through safe calls on objects it has:

| setting | call | fills |
|---|---|---|
| hiding scroll bars (V8) | `UISettings::AutoHideScrollBars` | `overlay_scrollbars` |
| tooltip delay (backlog 5467) | twice `UISettings::MouseHoverTime`; the next tip after once | `tooltip_show_ms`, `tooltip_reshow_delay_ms`; the window in which it holds is the preset's, from A26 |
| double click (backlog 5892) | `UISettings::DoubleClickTime` | `double_click_ms` |
| drag distance (L181) | `SM_CXDRAG` through `logical_system_metric` | `drag_threshold_px` |
| the caret's rules (V9) | `SM_CARETBLINKINGENABLED` the same way; the time-out computed: the whole blink periods (on and off) that fit in 5 s, and 3 only where none fits, as WinUI's code has it | the caret's three fields |
| the accent on title bars (V13) | `ColorPrevalence` under `HKCU\Software\Microsoft\Windows\DWM`, with the safe `windows-registry` crate | the active title bar: the plain accent, white text, in both schemes; the inactive one does not change (W-86, W-97) |
| a submenu's delay (E22) | `MenuShowDelay`, the registry the same way | `menu_hover_open_ms` |

**A menu's row** has 28 as its least height (R9), and its content decides above that. **The window's title bar** is the one
Windows draws, not WinUI's `TitleBar` control, since that is what a window has unless its application replaces it: title
#000000 and #ffffff, inactive #919191 and #797979 (E8).

**A focused field** (D22) states its line as the field's stroke for `FOCUSED`: 2 px of accent below, 1 px on the other
sides; it has no ring (W-51, confirmed by key and by click). `FocusKind::Underline`, which the connectors draw for tabs and
expanders since 0.8.3, is not used for fields; L66 and L130 become wishes.

**Tabs.** The rule under the bar is open under the selected tab, whose own outline is open below (R6, E5). No field is
needed: the bar's lower stroke is drawn first and the selected tab's box reaches over it (K1).

**The dialog's entrance** (R10). WinUI's own style scales a dialog from 1.05 while it fades, but the usual dialog, made for
one showing, appears at once; the motion runs only for one shown in place or shown again. Taken: what an application's
user sees. `windows-11` states no entrance, and the exit (grows to 1.05 and fades within 111 to 159 ms, E18).

**Contrast themes** (W2): the table in windows.md; no shadow, a menu's border of 2 px (E9); a hovered segment (backlog 1636),
read from the Toolkit's `HighContrast` dictionary. The test uses both themes that can be set on the image.

**The watcher** (W4; backlog 277). Measured (W-100): high contrast, the scheme and transparency reach it
today, without a window of ours; the text scale is subscribed, not measured. Missed: the animation switch and the caret's
blink time, and the fonts, which W3 stops reading. W3 adds settings that no event is known for: hover and double-click time, the drag
distance, the caret's switch, the title bars' accent, a submenu's delay. For hidden scroll bars there is an event,
`UISettings::AutoHideScrollBarsChanged`, which joins the five.

| option | for | against |
|---|---|---|
| a. A hidden top-level window in the watcher's thread | the animation switch at once | new `unsafe` calls; still no blink time |
| b. A timer reads them again every few seconds | all of them, no new `unsafe` | wakes the processor for ever, in every application |
| **c. They are read again when a window of the application is activated** | all of them, no `unsafe`, nothing runs meanwhile: a user changes these in the Settings window and comes back | an application has to call it; a change made by a script while the window stays active is seen at the next activation or event |

c. The core offers `UnwatchedSettings::read()`: a small value that can be compared, holding every setting the reader uses and no
event reports, on Windows and on macOS (empty elsewhere). An application keeps the last one, reads it at each activation, and reads
the theme again where it differs. W4 measures its cost first; the three showcases do it (W5), and the README shows how. The module's text, which says that `AnimationsEnabledChanged` reports
the switch, is corrected (R4). The test: one setting changed, the text scale among them, gives at least one callback, and the theme read after the last one is right (R5).

**The title bar in the application's scheme** (W5; backlog 4946): `DwmSetWindowAttribute` with
`DWMWA_USE_IMMERSIVE_DARK_MODE`, allowed by the maintainer. The connectors forbid `unsafe`, so the call stands in the
core's Windows module (built with W3, which has the module open), as a safe function that takes the window's handle and
returns an error for a wrong one. Every toolkit undoes it: gpui sets the attribute to the system's mode when it creates a window and when Windows switches
its mode, and winit 0.30.13 does so at every broadcast of a changed setting, whatever `Window::set_theme` said before. So the
scheme is set again after each change: in gpui from `Window::observe_window_appearance`, whose observers run after gpui's own
call (read in gpui 0.3.0 and GPUI Fast 0.1.25); in egui and iced, by the core's function with the window's handle, at each event of
the watcher, each activation, and the toolkit's own event for a change of the system's scheme.
A change none of these reports (the system's fonts) puts the system's mode back until the next activation: a limits row. Test, in all three showcases: under a fixed dark theme the
system is switched to light, and the title bar stays dark (W-97 shows that the image can do it).

## 5. macOS

**Values** (M1): the rows for 12 to 15 (`macos-monterey`) and 26 (`macos-tahoe`). One preset still covers 12 to 15. No machine
with 12, 13 or 14 can be had (R17): they stay `[unknown]`, and the README says "measured on 14 and 15" (L150). Decided:

- **Corners of 26** are stated per part (R1): the plain window 16 (`corner_radius_lg`), alert and sheet 26, popover 21, menu
  12, each with the continuous curve (fits C1 to C7). With the unified tool bar a window has 26; the preset stands for the plain one, whose title bar the showcases have.
- **The tool bar** is the unified style, 52 high with the title bar in it (R16), as AppKit's default.
- **`combo_box`** is the pop-up button; an `NSComboBox`'s own list is not modelled (R15).
- **`icons.sizes.toolbar`** is the size of a symbol, 20: the sets the presets name on macOS are symbols (E6).
- **Translucent panels** (E10, M3): menu, popover, dialog and title bar state both looks and pick by
  `reduced_transparency`; today they state the opaque one alone. The blur behind them is not stated (O12). The translucent look
  is given only where the application says that it blurs what lies behind a panel (`ThemeContext::backdrop_blur`, off by
  default): without the blur a macOS 27 menu, whose fill covers 53 % (MAC-58.12), leaves the text under it readable through
  its own, and none of the three toolkits blurs inside a window. Without it the opaque look holds, which macOS itself
  draws under Reduce Transparency.
- **The table's grid** is what AppKit draws, not what `gridColor` reports, and the reader stops laying the reported one over it (E3).
- **The status colours' text** is unstated and holds the named default (R3; backlog 1005): no source shows white on them.
- **The destructive button's label** (R3) is #ff3b30 on 15 and #ff383c on 26, #f01e14 in dark; 26's bezel is MAC-27.1's.
- **Motion:** a sheet grows from 0.9 of its size about its own middle while it fades in, and goes back to 0.9 as it fades out, on
  15, 26 and 27 alike (MAC-60.36 to 60.38); at once under reduced motion.

**Accent and gradients** (M2). The relation between the accent AppKit reports and what it paints (macOS 35, 40; backlog 5821,
5863) was fitted to eight accents of run RM7
([fits-accents.md](todo_v0.8.3_correct-values-facts/fits-accents.md), with its script), within 2 of 255, each accent left out in turn
included. macOS 26 and 27 follow mixes and lines, but for 26's highlighted menu row; the accented parts of 15 follow none, so they and
that row are tables, gradient stops per accent. An accent no table holds takes the reported colour there. The focus ring in light
is the line with graphite as its one exception, for which AppKit reports an opaque grey: without it the line gives every accent
exactly and a left-out one within 1. The
menu's highlight follows the accent too (E7). Under a palette, fields, buttons, pop-ups, the title bar, a list's header and its alternate rows take the
palette's surfaces, a placeholder the palette's text at the preset's alpha, the tool bar's tiles `surface_bg` and its labels and icons `foreground`,
menu shortcuts and section titles `foreground_muted`, the destructive button `error`, in all three macOS presets and at the normal contrast level alone (Increase Contrast keeps what was measured), and text on an accent is white where that has a
contrast of at least 3.0 (the ratio Windows' preset uses), else black (backlog 5821). The selection of text keeps its pale variant, computed from the accent by the same fit.

**The contrast level** (M3, C8): the rows of Increase Contrast (measured/macos.md A21, the October run's colours) become the
rules of `Contrast::Increased` in both presets, with an accent, a selection and a ring of their own (R20). The reader files
its colours under the level they were read at. An accent the application gives is used at every level. Test: a reader's data
with the setting on and an accent of the user's own.

**Settings that change nothing today** (M3; backlog 5892, 5923, L138):

| setting | read by | effect |
|---|---|---|
| reduced transparency | read already | the opaque look of the panels, above |
| differentiate without colour | `accessibilityDisplayShouldDifferentiateWithoutColor`, safe | only the switches change: a bar in one that is on, a ring in one that is off (MAC-53.1 to 53.3; macOS 27 as 26, MAC-56.3) |
| the shapes of toolbar buttons | no public call is known; the user default `showToolbarButtonShapes` of `com.apple.universalaccess`, 1 is on, absent before (MAC-54.1); that an application can read it is not verified | macOS 15: a button with only an icon gets the 1 pt outline a titled one has at rest (MAC-54.2, L194); 26: none seen (MAC-54.3); 27: `[unknown]`, the switch is gone and a switch "Show borders" was not pressed (run 53059862067, MAC-56.4) |
| bold text | no such setting found on macOS 15, 26 or 27 (Accessibility, Display, and AppKit's headers; MAC-55.1, 56.5) | none; the flag's documentation says so |
| full keyboard access | the user default `AppleKeyboardUIMode`: 2 is on (MAC-21.1, 30.1). Not `NSApplication`'s own call: it creates the application object before gpui does, and gpui then finds the wrong one | which controls take the focus by Tab (E19): `toolbar.button_focus` |
| font smoothing | the user default `AppleFontSmoothing`, safe; absent means unstated | `typography.rendering.smoothing` |
| colours beyond sRGB | convert to `NSColorSpace::extendedSRGBColorSpace` and keep the numbers, not 8 bits (L180) | a connector that takes sRGB alone clamps |

Below macOS 11 the reader returns `Error::PlatformUnsupported` before it asks for anything, and `load_sf_icon_by_name`
returns `None` (backlog 1025). Differentiate without colour comes with the watcher's accessibility event; keyboard access and
font smoothing are announced to nobody and belong to `UnwatchedSettings` (§4).

**macOS 27** (M4): a preset `macos-golden-gate`, `Preset::MacosGoldenGate`: by `docs/new-os-version-guide.md` a generation has
Apple's name as its key. It starts as Tahoe's values; each value run RM10 reads differently is replaced. The rows MAC-57 (the controls, their states and
motion) and MAC-58 (windows, dialogs, menus, tooltips, text) hold what differs and what stayed the same. One row is added to `MACOS_GENERATIONS`.
`reader::macos::preset_of` looks the preset up by the generation's name instead of naming each by hand, and
`Theme::read_system` learns the new one. Tests: a snapshot of version 27 resolves to `macos-golden-gate`, and
`read_system` sends that preset to the macOS reader. Without the `macos` feature the version comes from
`SystemVersion.plist` (backlog 5947), which run RM9 proves. The checker's tables of presets get it too.

## 6. Parts drawn by the connectors

0.8.3 built layers of shadows, marks, rings on indicators, one-edge lines, underlines as the focus mark, and reads of
nearly every field. Left to draw:

| subject | gpui | egui | iced | units |
|---|---|---|---|---|
| a side with a colour of its own beside a round corner (Windows' darker edge) | a thin box on that edge | a line painted over it | a line over the widget | P1, E1, I1 |
| gradients | its two-stop gradient as a background; more stops by several boxes | a mesh | its linear gradient | P1, E1, I1 |
| the continuous corner of macOS 26 | a path of our own | a shape with the curve's points | a canvas | P1, E1, I1, after M1 |
| the new parts of §2.1 | in our own widgets | in the widgets crate | in our styles, or our own widget where the style has no such part | K1 to K3 |
| a `Ring` round `container` | none today | none | `Unmapped` today | K3 |
| the popover's arrow; spokes; the growing arc; the ring under it | all | all | all | K2 |
| `scroll_edge_fade` | left | - | left | K6 |
| `overscroll`; `motion_tokens` | - | - | left | K6, K5 |
| `glides`, `dialog.placement`, and, where there is such a part, `find_highlight` and `spelling_error` | - | left | left | K6 |
| the caret's time-out in egui's own field | - | the plugin switches the blink | - | K3 |
| the platform's icons inside the toolkit's widgets | pixels inside an SVG, for the kit's 108 names | - | - | P3 |
| fonts that are not installed on macOS and Windows | the core's `substitute_family` gives the system's font on both, "SF Mono" included; each connector asks it | the same | the same | A2 |

Where a toolkit cannot come near by any of these, the trial is written down (C13).

**The curve.** The continuous corner is drawn with one function in a tested helper of the core (built with M1), from
`CornerCurve::Continuous`, its radius and the box. It is fitted to the captures of macOS 26 we have (macOS 2, 49; F2W-6,
MAC-RDS-2.1): within 1/255 at every pixel, or as near as the best of the tried formulas, with the difference stated. All
three connectors draw it, so `macos-tahoe` and `macos-golden-gate` state the continuous radius on every corner fitted as
one (fits C1, C2, C4 to C11, C14, C16, C20 to C22): the push and the pop-up button, the check box, the text, text area and
search field, the editable combo box, the segments and their track, the tool button, a list's highlight, the card and the
group box, the slider's groove and its filled part, the window, the menu, the alert and its buttons, the popover, and on 26
the tab. A corner fitted as a circle, and one the curve could not be told from, stays a circle. 27's tool button with an
image alone is 36 each way and a circle (MAC-57.16): each connector draws a square tool button so.

**GPUI Kit 1.2.0** (T1 to T11): [the survey](todo_v0.8.4_gpui-kit-1.2.0-survey.md) is the specification of the move, its
three questions decided there.

## 7. Measurements

Made in advance, from 24 to 27 December, each with its rows: GNOME (runs on this machine and in a GNOME session), Windows RW1 to
RW6 but for what follows, macOS RM1 to RM6. What is left:

| run | what | state on 31 December, the first two rows on 1 January |
|---|---|---|
| RM7, RM8 and RM1's rest | the controls and an open menu under each accent and a highlight colour; the three switches of §5; L193, L195, L199; a tooltip with reduced transparency | found, macOS 15, 26 and 27: MAC-50 to MAC-56 (runs 53052267363, 53055070374, 52070988181, 53059862067, 53068466399), the fits in [fits-accents.md](todo_v0.8.3_correct-values-facts/fits-accents.md). `[unknown]` on 27: the dark tooltip with reduced transparency (none showed in runs 53059862067 and 53068466399) and what "Show borders" does (run 53059862067, not pressed) |
| RM10 | every pass on macOS 27 | found: accents, settings and the tooltip with reduced transparency in the row above, the other passes (run 53051111562) in MAC-57 to MAC-60 |
| RM9 | accent, scroll bar style and contrast changed by a script while our watcher runs; the version without the `macos` feature. What needs a display at 2x cannot be had on a runner: `[unknown]` | with M3 and M4, it runs our own code |
| RW7 | a Chinese line and the text rendering in each toolkit; W5's test; the ring after a return to the window; a press outside a context menu; the wheel's lines a notch | with W3 and W5 |
| GNOME | the popover's arrow, a tooltip's greatest width, a toast's shadow | F1, on this machine |
| KDE (F4) | one offscreen probe: the width of a Hebrew header title, the text's place in an editable drop-down, a disabled icon in a drop-down's list | before E3 needs them |

**Fits** (F5), on captures we have, no run: the shadows' layers of the three platforms (K4), macOS 26's corner, the marks, the
spring of GNOME's dialog and macOS 26's sheet: done, [fits.md](todo_v0.8.3_correct-values-facts/fits.md). GNOME's dialog is
stated as `Timing::Spring` (T2). macOS' sheet has the curves of MAC-60.36 to 60.38. A curve no fit settles is stated by its
duration alone.

A value none of these gives becomes `[unknown]` with the run that failed. No unit waits for one more run. Two reads would
need a call of the probe that acts on the system (the find bar's steady highlight, a trackpad's overscroll): they stay
`[unknown]`, and no permission is asked for them.

## 8. `unsafe`

| call | state |
|---|---|
| `DwmSetWindowAttribute` (W5) | allowed 2026-12-13, this one use |
| the script of a locale; the watcher's hidden window | not needed any more (§4) |
| everything else in §3 to §5 | none: the calls named were looked up in `windows` 0.62.2, `objc2-app-kit` 0.3.2 and `objc2-foundation` 0.3.2, where they are safe functions; none was run |
| `tools/os-probe` | inside the grant for read-only probe code; nothing of it is published |

Nothing is asked of the maintainer but the approval.

## 9. Units

A batch is one builder's run on one crate: 25 minutes in the core, 75 in gpui, 89 in egui and 79 in iced, 0.8.3's
measured averages. The counts are judgements from reading; the least certain are P4 and P9. A unit writes its entries in
`docs/value-findings.toml` first and ends with them closed. A row that gets no value, because it only points at another or
its field is not taken, gets a `[[not_taken]]` with the reason.

**Reading, documents, scripts**

| unit | holds | test | after | batches |
|---|---|---|---|---|
| R0 | the release scripts: the comparison with the released API goes out of `check_release.sh` and `ci.yml` (semver, `check_api_compat.py`); a mode that runs only the steps CI does not; the compatibility run starts beside CI, not after it, and `generate_assets_finish.sh` makes it only where the stamp is stale | each script's `--self-test`, both modes walked through with a stub for cargo among them; the new mode run for real beside CI at the end of phase 1, on the pushed commit | - | 1 |
| D0 | `docs/todo.md`: an entry for each of the 122 faults that has none; the changes of class and the closed entries of the open-entries file, but for those that need a trial or a reading at GPUI Kit 1.2.0 (P10); an entry closed for the core alone stays open as gpui's share | `check_known_errors.py --form`; a script finds every item of that file | - | 1 |
| F1 | the readings of §2.2; one verdict, "stated" or "unstated", per field and platform | rows in the three fact files | - | 3 |
| F2, F3, F4 | what §7 still lists | rows | the runs | 2 |
| F5 | the fits of §7 | the fitting scripts with their inputs, each with the greatest difference it leaves | - | 2 |
| S5 | untrue sentences and cells in documents, `platform-facts.md`'s cells named in the fact files included | `check_todo_citations.py`, `check_readme_versions.py` | D0 | 2 |
| S6 | scripts and tests that pass when they must fail; first of all, a row's release by its section in `check_known_errors.py` | each gets a case that fails first | - | 3 |

**Core**

| unit | holds | test | after | batches |
|---|---|---|---|---|
| A1 | §2.1; what a ring's stroke means; one answer for an unknown system | every new part can be patched and written to a theme file; on an unknown system preset and icon set agree | - | 4 |
| A2 | a family that is not there, on macOS and Windows; the test `a_missing_family_has_a_substitute_the_system_has` changes with it | that test on each system in CI | - | 1 |
| A3 | check 4 of C7, now that four presets are corrected; `check_preset_citations.py` learns the three platforms; the contrast report of all presets and palettes | the check fails on a property one corrected preset states and another leaves out without a reason | G2, W1, M1 | 2 |
| C1 | icons and KDE's leftovers: black in a style attribute, a tint's alpha, Adwaita's names for check and busy, the disabled tool bar and caption glyph under unread colours, the corners of an end tab not selected | a test for each | - | 1 |
| G1 | GNOME's colours and states | the rows; snapshots change only where a row says so | the comparison of §1 | 3 |
| G2 | GNOME's sizes, lines, text | the same | A1 | 5 |
| G3 | GNOME's accent, high contrast, reader | reader with blue equals the preset; nine accents; high contrast; palettes | G1, A1 | 3 |
| G4 | desktops without a reader; the display backend | canned command output, an `x11` session among it; a fake monitor | A1, F1 | 2 |
| W1 | Windows' values | the rows | A1 | 6 |
| W2 | contrast themes | every cell of the table, for two themes | W1 | 2 |
| W3 | the reader; the title bar's core function | the font rule on W-82's locales; the formulas against WinUI's numbers; canned default settings give the preset but for the family | A1 | 3 |
| W4 | the watcher and `UnwatchedSettings` | §4's test, in CI on Windows; `UnwatchedSettings` differs after a script changed the caret's time | W3 | 1 |
| M1 | macOS's values; the continuous corner's helper | the rows; the helper against the capture | A1, F5 | 6 |
| M2 | accent and gradients | the fit against every measured accent | run RM7, M1 | 2 |
| M3 | contrast and settings; the gate below macOS 11; limits L193, L195, L199 | §5's test; each flag changes exactly the rows it names; canned default settings give the preset | M1, W4, run RM8 | 3 |
| M4 | macOS 27 | §5's two tests | run RM10, M2, M3 | 2 |

**Through the connector lanes** (g gpui, e egui, i iced; the core's part is in A1)

| unit | holds | test | after | g | e | i |
|---|---|---|---|---|---|---|
| K1 | tab lines, segment divider and track, the accent line under a segment, the bar beside a selected row; the dot in a slider's handle, a dialog's button row, the box round an expander's arrow, a pop-up button's arrow area and chevron | drawn at the stated place | A1, P1/E1/I1 | 2 | 2 | 2 |
| K2 | marks, spinner and progress bar of unknown length, both under reduced motion too, the arrow of a popover; in egui and iced the chevrons to the start and end | the picture against the mark's points | A1, F5 | 2 | 2 | 2 |
| K3 | the ring round indicator and label, its time-out, the caret's width, fade and end. **Merged before any preset states a ring on `container`** | the ring's box; a clock moved by hand | A1 | 1 | 1 | 1 |
| K4 | the shadows of the three platforms | the fit to the captures within 1/255 (C11), or the difference written down | F5 | 0.5 | 0.5 | 0.5 |
| K5 | durations, curves, a dialog's start scale | stated numbers arrive in the toolkit; the transitions end under reduced motion | A1 | 1 | 1 | 1 |
| K6 | small values: a dialog's place and paddings, a window title's place, the number field's two buttons side by side, the splitter's grab width, focus on tool buttons, grid and stripes, a search match, the side bar's width, a submenu's offset, a heading in a menu, a scrolled area's edge and end, the misspelled word's colour; the controls new in 0.8.3 | one per property and connector that has a reader missing | A1 | 2 | 2 | 2 |
| K7 | a press outside a menu, a long press, the letter's line while Alt is held, a macOS list's focus at a press, the number field's step | events sent to the widget | A1 | P9 | 1 | 1 |
| K8 | the keys of lists, side bars, menus and drop-downs on GNOME, macOS and Windows | the same | A1, F1 | P9 | 2 | 2 |

**gpui**

| unit | holds | after | batches |
|---|---|---|---|
| U1 | the move to GPUI Kit 1.2.0: T1 first and alone, then T3 to T7; T8 after P7, which holds T2 | - | 5 |
| T9 | the new widgets and variants shown and themed: T9a to T9d, T10 | U1 | 5 |
| P1 | edges, gradients, curves; states of buttons and tool buttons; a dialog's greatest height; an end tab's flare; a button's least height; L26 | A1 | 3 |
| P2 | bold text (§3); the text area's padding; the family's name on Windows; the display backend | G2, W3 | 2 |
| P3 | the platform's icons in the kit's own widgets; icons looked up at their drawn size | U1 | 3 |
| P4 | selection modes of tables, lists and trees, Ctrl+Home and End, the Menu key, the grid's line; from branches `v0.8.3-gpui-w14` and `-w16` | U1 | 3 |
| P5 | tab drag from branch `-w15`, Ctrl keys, corners, icon and label places of buttons | U1 | 3 |
| P6 | fields, drop-down and small colours | A1, U1 | 2 |
| P7 | icons: chevrons, minus, ellipsis, pixel and two-colour icons; T2 | T1, A1 | 2 |
| P8 | the letter of a group box's title; a tab's split label | U1 | 1 |
| P9 | gpui's share of K7 and K8 | A1, F1 | 3 |
| P10 | the kit's own widgets: classes, limits rows, two trials | U1 | 1 |
| W5 | the title bar's scheme on Windows and the read at activation, in all three showcases | W3 | 1 |
| S1, S2, S7 | samples no page shows; what is wrong in the showcase; its share of the exceptions | T9 | 6 |

**egui and iced**

| unit | holds | after | batches |
|---|---|---|---|
| E1 | edges, gradients, curves; icons per state; the check box's corner above egui's limit; the line on one side | A1 | 3 |
| E2 | faults of egui's own widgets as we style them: slider, number box, check box, tab, drop zone, text field | - | 3 |
| E3 | the widgets crate: the group box's letter, the drop-down's first row and icon, a menu's width, a title's click | A1, F4 | 2 |
| S3, S7 | the egui showcase; the mapping document and its list of homes, generated from the model | - | 5 |
| I1 | edges, gradients, curves; row and panel of a drop-down apart; least widths; tab heights; the looks of `iced_aw`'s six controls | A1, and G2, W1, M1 for the looks | 4 |
| I2 | the iced connector's own faults: disabled tool button and placeholder, slider ends, carets, table frame, submenus in `context` | - | 3 |
| S4, S7 | the iced showcase; its list of homes the same way | - | 5 |

`Questionnaire`'s constructor returns a `Result` (S1): its schema is a constant that a test proves valid, and a failure
shows the error as text. Backlog 5182, the look at the overlays under `adwaita` and `windows-11`, is made with the
platforms' pictures.

## 10. Every row and its unit

A row stands once, at the unit that closes it; where other units do a part of it, they come first. The rows *Measured in
December 2026* have their unit in their own table: G, W or M states the value, K draws it, and with two named the first
closes the row. The later entries and faults stand in
[the open-entries file](todo_v0.8.4_open-entries.md).

| unit | rows |
|---|---|
| F1 | backlog 55, 576, 2489, 2502, 2540, 2589, 4148, 4741, 5806; limits L43, L96, L97, L105, L152, L175, L214, L215, L218 |
| F2 | backlog 322, 331, 1041, 3183, 4847; limits L230 |
| A1 | backlog 5508, 5772 |
| A2 | backlog 3845, 5520 |
| A3 | backlog 3649 |
| G1 | GNOME 1.1, 1.2, 1.4, 1.5, 1.8, 1.10, 1.16, 1.17, 1.18, 1.19, 1.20, 1.21, 1.22, 1.23, 1.27, 1.35, 1.36, 2.2, 2.3, 2.4, 2.5, 2.7, 2.9, 3.1, 3.2, 3.3, 3.4, 3.5, 3.8, 3.11, 3.12, 3.14, 3.15, 3.16, 3.17, 3.19, 3.23 |
| G2 | GNOME 1.9, 1.11, 1.12, 1.13, 1.14, 1.15, 1.24, 1.25, 1.26, 1.28, 1.29, 1.30, 1.31, 1.32, 1.33, 2.14, 2.15, 2.16, 2.18, 2.19, 2.20, 2.22, 2.30, 2.31, 2.33, 2.34, 2.36, 2.43, 2.44, 2.46, 2.50, 2.54, 3.9, 3.13, 3.20, 3.21, 3.22 |
| G3 | GNOME 1.3, 1.6, 1.7, 1.37, 3.6, 3.7, 3.10, 3.18, 4.1, 4.2, 4.3; backlog 31, 1671, 5777 |
| G4 | backlog 1155, 5500 |
| W1 | Windows D2, D3, D4, D5, D6, D7, D8, D9, D10, D11, D12, D13, D15, D17, D18, D21, D22, D23, D24, D25, D26, D27, D28, D29, D30, D31, D32, D40, U9, U12, U24, U28, U31, U33, U37, U43, U44, U46, X1, X2, X3, X4, X5, X6, X7, X8, X9, X10, X11, X12; backlog 1555, 1615, 1717, 5798; limits L208 |
| W2 | Windows D33, D34, D35; backlog 1636 |
| W3 | Windows D1, D14, D16, D37, U19, V1, V2, V3, V4, V5, V6, V8, V9, V11, V13; backlog 1130, 5467, 5961; limits L181 |
| W4 | backlog 277 |
| W5 | backlog 4946 |
| M1 | macOS 1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 30, 31, 32, 34, 36, 39, 41, 42, 43, 45, 46, 47, 48, 49, 51, 53, 54, 55, 58, 59, 60, 63, 64, 65, 67, 68, 69, 70, 71, 73, 75, 77, 79, 80, 81, 82, 83, 85, 86, 88, 89, 90, 91, 93, 94, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 116, 118; backlog 351, 812, 1243, 1571, 2329, 2342, 4421; limits L198 |
| M2 | macOS 29, 35, 40; backlog 877, 1005, 5821, 5863; limits L190, L191, L192, L194, L196 |
| M3 | macOS 117; backlog 1025, 5892, 5923; limits L138, L193, L195, L199 |
| M4 | backlog 858, 5947 |
| K1 | macOS 95; backlog 118, 177, 3737; limits L204 |
| K2 | GNOME 1.34; backlog 191, 385, 2445, 2478, 5549 |
| K3 | backlog 1649, 1689, 2122, 5784; limits L92 |
| K4 | backlog 226, 5936 |
| K5 | backlog 5858; limits L173 |
| K6 | backlog 829, 2074, 2214, 2229, 2461, 2530, 3813, 4220, 4986; exceptions 167, 189, 196, 203, 209, 227, 236 |
| P1 | backlog 3248, 5075, 5637; limits L27, L29, L31, L32, L35, L37, L172 |
| P2 | backlog 789; exceptions 560, 583, 744, 797, 804 |
| P3 | backlog 4250, 4911, 5272; exceptions 52, 53 |
| E1 | backlog 2623; limits L60, L62, L64, L66, L84, L85, L91 |
| I1 | backlog 5693; limits L120, L121, L122, L130, L137; exceptions 101, 103, 104, 106, 108, 109 |
| S1 | backlog 5445, 5587; exceptions 30, 31, 33, 34, 42, 43, 45, 46, 47, 48, 50, 51, 54, 55, 60, 61, 62, 63, 64, 65, 66, 67 |
| S2 | backlog 749, 2130, 2189, 2208, 2745, 2816, 3222, 3432, 4161, 4183, 4284, 4830, 5055, 5166, 5182, 5328, 5354, 5386, 5402, 5552, 5584, 5640, 6105, 6108 |
| S3 | backlog 2424, 2643, 5151, 5700, 5720, 6068, 6081 |
| S4 | backlog 821, 5514, 5517, 6049; exceptions 965 |
| S5 | backlog 2184, 2358, 5714, 6032; limits L150, L154 |
| S6 | backlog 2380, 2704, 4296, 4362, 4382, 5704 |
| S7 | backlog 5594; exceptions 249, 267, 409, 424, 474, 482, 517, 548, 577, 600, 609, 615, 662, 691, 723, 753, 759, 782, 790, 813, 819, 896, 917, 924, 930 |

492 rows, 245 of them open entries of `docs/todo.md`, checked by a script on 2026-12-31. The other 37 that stood here in
December have no open entry of their own any more: closed with 0.8.3, or held by the entry the limits file names.

## 11. Done when

- `check_known_errors.py --version 0.8.4` finds nothing open.
- Each reader with the platform's default settings gives exactly its preset; on Windows 11 but for the font family, which only the
  reader raises to "Segoe UI Variable" (C3).
- Every preset, scheme, contrast and window state, macOS 27's included, maps in all three connectors without an error.
- The pictures before and after were looked at for GNOME, Windows and macOS beside the captures. Each difference left has a
  row or a `[toolkit]` entry with its trial.
- The snapshots of `kde-breeze`, `ios-13` and `material-3`, and the showcases' pages under them, changed only where a row
  says so.
- CI, the checks CI does not have, and the asset run are green.
- CHANGELOG, release notes and README name what moves in layouts (Windows' text from 12 to 14 px, its scroll bars now
  floating) and the way back to 12 px, what is **breaking**, how many values of these presets have no source, what stays
  `[unknown]`, and that `ios-13` and `material-3` are still wrong until 0.8.5.
