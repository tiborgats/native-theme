# v0.8.4: moving native-theme-gpui from GPUI Kit 1.1.0 to 1.2.0, survey of 2026-12-31

Read against the tree of `v0.8.3-merge` at `b79a40c29`. Nothing was built for this. Two kinds of evidence:

- **measured**: the compatibility trial of 2026-12-28, 15:37 (`scripts/update_compatibility.sh run`, a throwaway lock
  with 1.2.0 and GPUI Fast 0.1.25). Its log is `compat-run.txt` in the session's scratchpad under `/tmp`; the facts
  used are copied here, since `/tmp` is not kept. The connector has changed since, so counts can differ a little.
- **read**: the published sources in `~/.cargo/registry/src` (gpui-kit, gpui-kit-assets, gpui-component,
  gpui-component-macros, gpui-base 1.1.0 and 1.2.0; the twelve gpui-fast crates 0.1.24 and 0.1.25), diffed without
  their tests, and upstream's release notes of v1.2.0. Nothing had to be downloaded from static.crates.io.

File names without a crate are gpui-component 1.2.0's `src/`; `base:` is gpui-base 1.2.0's `src/`; `nt:` is
`connectors/native-theme-gpui/`.

**In short.** 1.2.0 is published (crates.io, 2026-12-28, not yanked) and is the newest. No public item was removed or
renamed; the crate and its tests compiled unchanged on official GPUI (measured). 10 of 1 679 library tests failed, from
five causes, all explained below. The real work is: the citations (335 colour claims, 109 prose citations), the
segmented control, the toolkit's new disabled look (the connector holds copies of the old one), the regular-expression
toggle (icon and the connector's own search panel), and showing two new charts and the new editor and table parts.

## 1. Versions, and the vendored patch

| | connector pins now (`nt:Cargo.toml`) | 1.2.0 requires (crates.io index and its `Cargo.toml`) | change |
|---|---|---|---|
| gpui-component, gpui-base, gpui-kit (dependency and dev-dependency), gpui-kit-assets (dev) | `=1.1.0` | each other at `^1.2.0` | to `=1.2.0`, all together |
| official GPUI: `gpui`, `gpui_platform`, `gpui_web`, `gpui_apple`, `sum-tree` | `gpui` 0.3.0 | `=0.3.0` | none |
| gpui-pre-macros (as `gpui_macros`) | through gpui-kit | `=0.3.16` | none |
| GPUI Fast: `gpui-fast`, `gpui-fast-macros`, `gpui-fast-scheduler` | `=0.1.24` | `gpui-fast`, `-platform`, `-web` at `^0.1.25` | to `=0.1.25`; the 0.1.24 pins cannot resolve with 1.2.0 |
| Rust | `rust-version = "1.100.0"`, measured on the 1.0.0 closure; the manifest says it was not re-measured on 1.1.0 | no crate of the family declares one | **not verified**: re-measure |

- The trial's lock moved exactly 17 packages: gpui-kit, gpui-kit-assets, gpui-component, gpui-component-macros,
  gpui-base and the twelve gpui-fast crates. No third-party crate came or went (measured).
- **The vendored patch is still needed.** The newest `gpui_platform_web` in the index is 0.3.0, which still asks for
  `unicode-properties =0.1.3` (zed-industries/gpui issue 565, pull request 567), and 1.2.0 still depends on official
  GPUI 0.3.0. So `[patch.crates-io] gpui_platform_web` in the workspace `Cargo.toml`, `tools/vendored/gpui_platform_web`,
  `scripts/publish_gpui_alone.sh` and the limitation in `nt:README.md` all stay; the script names no version to change.
  Ask the index again on the day of the move.
- Places that name the old versions: `nt:Cargo.toml` (pins and the comments beside them), `nt:README.md` (the
  Compatibility table, the Quick start, the notes on the backends and limits), `ROADMAP.md`, `docs/todo.md`. The table,
  the Quick start and the Verified line are held to the manifest by `nt:src/compat.rs`. `docs/COMPATIBILITY.toml` is
  written only by `scripts/update_compatibility.sh run`.

## 2. Public items the connector or the showcase uses

Method: every public item of both versions of gpui-kit, gpui-component and gpui-base listed and compared, then set
against the connector's uses. **Removed: none. Renamed: none. Signature changed: none that a caller sees.** Upstream
says the same. **Measured:** the library, its tests, the examples and the integration tests compiled on official GPUI.
Not measured: GPUI Fast, clippy, rustdoc.

Additions that reach code of ours:

| item | file | what it means for us |
|---|---|---|
| `ListDelegate::variable_item_height`, `TableDelegate::fill_column`, `InlayHintProvider::inlay_hint_color` | `list/delegate.rs`, `table/delegate.rs`, `base:input/editor/lsp/inlay_hints.rs` | trait methods with a default; our delegates and `SampleInlayHints` compile as they are |
| `IconName::Regex` | gpui-kit-assets `assets/icons/regex.svg`; used in `input/search.rs` | 108 icons instead of 107: `icons::tests::all_icon_names_are_the_icons_gpui_kit_assets_ships` fails (measured) |
| `DiffHunkSeparator::None` | `diff/` | a new variant breaks an exhaustive `match`; we have none |
| `document_highlight_provider`, `rename_provider`, `signature_help_provider` on the editor's `Lsp` | `base:input/editor/lsp/` | new public fields; we only set one field through `lsp_mut()` (`nt:examples/showcase-gpui/app.rs`) |
| action `input::Rename` | `input/` | clashes only with an application action of the same registered name; we have none |

**Same signature, other behaviour, in items we use. These are the breaks:**

| item | file | change | our place | evidence |
|---|---|---|---|---|
| `gpui_base::ToggleGroup` with `Toggle` | `base:toggle_group.rs`, `base:toggle.rs` | the group is one Tab stop; arrows, Home and End move inside it; a toggle's own `tab_index` no longer counts | `nt:src/widgets/segmented.rs` (`ToggleGroup::new`, one `Toggle` per segment, each a stop of its own) | 6 failed tests in `src/widgets/tests/segmented.rs`: `a_key_focused_segment_is_painted_after_the_plain_ones`, `every_enabled_segment_is_a_tab_stop_and_arrows_choose_nothing`, `enter_chooses_no_segment_and_goes_on`, `kde_draws_no_track_and_no_ring`, `space_held_presses_the_segment_and_chooses_at_the_release`, `without_qabstractbutton_enter_and_space_choose_as_gpui_bases` |
| `gpui_base::NumberInput` | `base:number_input.rs` (`PAGE_STEPS` 10, `StepPage`) | Page Up and Page Down step by ten; `on_step` is called ten times | `nt:src/widgets/number_field.rs`, `text_field.rs` | failed: `number_field::without_qt_the_page_keys_step_by_none` (60, not 50). With the theme's Qt rules the page-key tests passed, so there is no double step there |
| `is_number_step_at_bound` | `base:number_input.rs` | gone (private; now a closure) | cited in the showcase's `info/chrome.rs` (`preferences_settings`) | failed prose citation |
| `Positioner::side(..).offset(..)` | `base:positioner.rs` (`resolve_placement`) | the offset now counts when the side is chosen, so a popup flips a few pixels earlier | `nt:src/widgets/drop_down.rs`, `menu.rs` (menu bar, submenu), `popup.rs` | read; the trial's tests of these passed |
| gpui-component's disabled style | see part 4 | | `checkbox.rs`, `switch.rs`, `button/variant.rs`, `mapping/` | read |
| `ThemeConfig` without `highlight` | `theme/schema.rs` (`apply_config`) | now resets the highlight theme to the mode's default | `nt:src/config.rs` always sets `highlight`, so nothing changes | read |
| `try_parse_color`, `Colorize::lighten`, `invert` | `theme/color.rs` | stricter parsing; `lighten` stops at white; `invert` is the RGB complement | `nt:src/colors.rs` (tests against upstream's formula) | the trial's colour tests passed |

**Citations of upstream source** (the showcase's checked claims; measured, mapped with a line diff):

- `every_colour_claim_is_read_at_the_line_it_cites`: 335 of 1 243 claims, on 245 distinct lines. **302 only moved**
  (text unchanged, so a line map settles them); **33 cite a line that changed** and must be read again: one each in
  gpui-base `input/base/element.rs` and in `accordion.rs`, `chart/candlestick_chart.rs`, `radio.rs`, `switch.rs`, and
  `button/button.rs` 5, `checkbox.rs` 2, `input/input.rs` 8, `input/number_input.rs` 2, `stepper/trigger.rs` 8,
  `tab/tab.rs` 3.
- `every_prose_citation_still_exists`: 109 of 1 608, 78 of them in `info/leaves.rs`. All but five name
  an item that only moved, most in `button/button.rs`. The five name four things that are gone: `is_number_step_at_bound`; `folder_tab_shape` (now `paint_folder_tab_shape`,
  `tab/tab.rs`); `inlay_color` (`base:input/base/element.rs`); the upstream test
  `enter_on_the_focused_cancel_button_of_an_alert_cancels` (`dialog/dialog.rs`), whose place
  `enter_cancels_an_alert_with_a_danger_ok_button` takes: the claim it supports still holds (part 4c).

## 3. New widgets, states, colours and fields

**No new `ThemeColor` field, theme token or `ThemeConfig` field** (`theme/color.rs`, `theme/mod.rs`,
`theme/schema.rs`). So `nt:src/colors.rs` and `config.rs` need no new mapping; what is new takes colours already mapped.

### New widgets (both derive `IntoPlot`, which `scripts/check_widget_coverage.py` counts, so it will demand both)

| widget | file | colours it takes by default |
|---|---|---|
| `chart::RadialBarChart` | `chart/radial_bar_chart.rs` | bars `chart_2`; the track the bar's own colour at 0.2; bars not under the pointer dimmed |
| `chart::ScatterChart` | `chart/scatter_chart.rs` | series in turn `chart_2`, `chart_4`, `chart_1`, `chart_5`, `chart_3`; grid `border`; labels `muted_foreground`; the ring of the hovered point `background` |

### New parts and states of widgets we already show or theme

| part | file | colours | where it belongs with us |
|---|---|---|---|
| Regular-expression toggle of the search panel (Alt+R, on macOS Cmd+Alt+R), and the state of an invalid pattern | `input/search.rs`; `EditorState::set_search_regex`, `is_regex`, `is_invalid` in `base:input/editor/search.rs` | field's border `danger` when invalid | **the connector's own panel** `nt:src/widgets/code_editor.rs` (`SearchPanel`, `SearchWords`) lacks it |
| Bracket pair outline, **on by default** (`match_brackets`) | `base:input/editor/bracket_match.rs`, `base:input/base/element.rs` | the editor's text colour at 0.5 | appears in every code editor; Widget Info of the editor |
| Document highlights (`DocumentHighlightProvider`) | `base:input/editor/lsp/document_highlights.rs` | the editor's text colour at 0.12, where the name is written at 0.24 | needs a sample provider |
| Signature help (`SignatureHelpProvider`) | `input/popovers/signature_help_popover.rs` | the editor popover's frame; the active parameter `blue`; counter `muted_foreground` | sample provider; **`blue` is a literal use of the base palette** |
| Rename (`RenameProvider`) | `input/popovers/rename_popover.rs` | the editor popover's frame with a small `Input`; error `danger` | sample provider |
| Snippets with tab stops, multiple occurrences, line-editing actions | `base:input/editor/lsp/snippet.rs`, `occurrences.rs` | not verified | behaviour; a note or sample |
| Inlay hint's own colour (`inlay_hint_color`) | `base:input/editor/lsp/inlay_hints.rs` | the caller's | optional in `SampleInlayHints` |
| Candlestick: price lines (`line`), y axis (`y_axis`, `y_domain`, `y_axis_label_placement`, `y_tick_count`, `y_tick_format`) | `chart/candlestick_chart.rs` | lines the caller's; grid `border` | the Charts page's sample |
| DataTable: range of cells (`multiple` with `cell_selectable`), drag, Shift+arrows, copy | `table/state.rs`, `table/data_table.rs` | `table_active` fill, `table_active_border` round the range and the lead cell | Data page |
| DataTable: `fill_column` | `table/delegate.rs` | none | Data page |
| `variable_item_height` of Select, Combobox, List | `select.rs`, `combobox.rs`, `list/` | none | Inputs and Data pages |
| `DiffHunkSeparator::None`, `DiffAnnotation::full_width` | `diff/` | none new | Typography page's Diff |
| The line where a dragged tab will land | `tab/tab_bar.rs` | `drag_border` (1.1.0: `drop_target`) | tab reordering, still owed from 1.1.0 (below) |
| `Toggle`'s disabled look | `button/toggle.rs` | `accent`, `accent_foreground`, `border` at 0.5 | Buttons page |
| `Notification::timeout`, `DatePickerState::date_formatter`, `TextView::measure`, `set_window_menu`, `active_dialog`, `EditorState::replace_ranges`, `show_context_menu`, accordion labels for screen readers | several | none | nothing to theme; no sample needed by the rule, which speaks of widgets |

### Still owed from 1.1.0

`docs/todo.md`, the `[error 0.8.4] (GPUI Kit 1.1.0)` entry, and ROADMAP's 0.8.4 list. The entry names `Label::selectable`,
`Notification::closable(false)`, the Settings search field's clear button, the dock's tab variants, the dock strip's
overflow button and `set_bottom_dock_spans_sides`. The 1.1.0 survey (`gpui-kit-110-survey.md`, 2d) also has multiple
selection in Table, List and Tree, `TabBar::on_reorder`, `DatePicker::time_zone` and `Calendar::year_first`, which that
entry does not name. Best shown in one go with 1.2.0's, since three of them changed again (cell ranges, the tab drop
line, the disabled looks). Which of them later 0.8.3 commits already show was not checked one by one.

## 4. Changed defaults

### 4a. The disabled look (upstream pull request 5185): the largest change

New in `styled.rs`: `DISABLED_OPACITY` 0.5 and `disabled_on_fill`. A disabled control is now **its enabled look at 0.5,
once**; 1.1.0 had a formula per widget, often `muted_foreground`.

| widget | 1.1.0 | 1.2.0 | file |
|---|---|---|---|
| Button | text `muted_foreground` at 0.5; fill at 0.15, Secondary at 1.5 | the variant's own fill, text and border at 0.5; on a fill the text is opaque, mixed for it; a selected one keeps its selected look | `button/button.rs`, `ButtonVariant::disabled` |
| Checkbox, Radio | label `muted_foreground`; unchecked box keeps its fill | label `foreground` at 0.5; unchecked box's fill at 0.5 too; a checked box has no border of its own | `checkbox.rs`, `radio.rs` |
| Switch | label `muted_foreground` | label at 0.5; thumb at 0.5 over an opaque disc | `switch.rs` |
| Slider | | track, fill and thumb faded part by part | `slider.rs` |
| Input, NumberInput, OtpInput, InputGroup, DatePicker | fill mixed from `input`; border at full strength | fill `input_background` at 0.5; **border `input` at 0.5**; clear button hidden | `input/input.rs`, `input/number_input.rs`, `input/otp_input.rs`, `input/group.rs`, `time/date_picker.rs` |
| Accordion | no chevron when disabled | trigger at 0.5, **chevron stays** | `accordion.rs` |
| Tab | `muted_foreground` | its own look at 0.5 | `tab/tab.rs`, `TabVariant::disabled` |
| Breadcrumb, Rating, Stepper, Attachment and others | mixed | at 0.5 | their files |

What that touches here:

1. **Copies of the toolkit's old look**, used where a theme states none (rule 0: the toolkit's own value stands). They no
   longer equal the toolkit's:
   - `nt:src/widgets/checkbox.rs`: `CheckboxLook::from_reads` (an unchecked box keeps its fill) and the disabled label
     (`muted_foreground`);
   - `nt:src/widgets/switch.rs`: `SwitchLabelHome::WindowForegroundMuted`, `label`;
   - `nt:src/widgets/button/variant.rs`: `KIT_DISABLED_LINE` 0.5 is still right for an outlined button;
   - tests that state the old look: `nt:src/widgets/tests.rs` (`a_disabled_mark_is_read_at_its_own_home`,
     `a_disabled_indicator_takes_the_stroke_stated_for_the_disabled_state` and their neighbours). They passed in the
     trial because they compare the connector with itself, so **no failing test will point here**.
2. **A border faded twice** (read, not measured): `geometry::input` sets the border's width but no colour, and
   `geometry::input_fill` adds `input.disabled_opacity` to the whole field. Upstream's border is now already at 0.5, so
   a disabled `Input` styled by the two public builders fades its line twice where a theme's opacity is below 1.
   `widgets::TextField` draws its own frame and is not concerned. The same check is due for `geometry::button_disabled`
   on an outlined Button.
3. Widget Info that describes the old formulas in words: `info/buttons.rs` (`disabled_fill` and the texts on "0.15",
   "1.5" and "muted_foreground at 0.5"), `info/inputs.rs`, `info/layout.rs`, `info/chrome.rs`; and doc comments in
   `nt:src/mapping/geometry.rs` (`button_disabled`, `input_fill`, `combo_box_fill`).

### 4b. Sizes, paddings, colours, motion

| change | file | reaches us through |
|---|---|---|
| Switch: track, thumb and inset in rem (28 x 16, 36 x 20, 44 x 24 at 16 px), so they scale with the font | `switch.rs` | the Switch without the `widgets` feature or without a native theme; `widgets::Switch`'s own sizes from the theme do not change |
| Scroll bar motion: appears in `duration_fast` (was 300 ms), goes in `duration_normal` (was 500 ms) | `theme/mod.rs`, `scrollbar_motion` | `nt:src/widgets/scroll_bar.rs` reads base's motion; the theme's durations set by `nt:src/mapping.rs` now reach it |
| macOS "always show scroll bars" gives an always visible bar (was on hover) | `theme/mod.rs` | the macOS presets, where the theme states no mode |
| Tab drop line `drag_border` (was `drop_target`); preview as wide as its title; folder tab's fill drawn by the bar | `tab/tab_bar.rs`, `tab/tab.rs`, `dock/tab_panel.rs` | folder tabs on the Layout page; dock |
| Every popup menu scrolls when higher than the window (was only a scrollable one) | `menu/popup_menu.rs` | our `PopupMenu` uses without `widgets` |
| Badge's content colour chosen against the badge's real ground; Kbd shows every keystroke of a chord | `badge.rs`, `kbd.rs` | Feedback, Typography |
| Bars of a band chart move a little (equal room at both ends); all-zero series drawn on the baseline; labels centred on ticks | `base:plot/scale/band.rs`, `base:plot/axis.rs`, `chart/` | Charts page: expect other pictures |
| Long placeholders end in an ellipsis; an empty field's caret follows its alignment; a multi-line field with `min_h` starts at the top | `base:input/base/element.rs`, `input/input.rs` | all fields; `widgets::TextField` draws its placeholder apart: compare |
| Inline code's box and Markdown/HTML table alignment | `base:text/` | Typography page |
| Client-side window frame: clicks on the shadow pass through; popups keep off the shadow | `window_border.rs` | the showcase's own frame; `window_paddings` keeps its value |

### 4c. Behaviour

| change | file | check against |
|---|---|---|
| A confirm `AlertDialog` whose OK is Primary focuses **OK**; Enter confirms | `dialog/` | the showcase's alert has a **Danger** OK, which keeps Cancel focused, so its text in `info/overlays.rs` (`alert_dialog`) stays true and only its citation goes; an application's alert with a Primary OK changes |
| Menus: open with the checked item highlighted; Home, End, Space; typing selects; an item whose action nobody handles is disabled | `menu/popup_menu.rs` | fields' context menus, `PopupMenu` uses |
| Alt or F10 goes to `AppMenuBar` | `menu/app_menu_bar.rs` | not used by the showcase (its menu bar is its own) |
| Rating is one Tab stop with arrows; Toolbar takes Home and End; Tree takes Home and End | `rating.rs`, `base:toolbar.rs`, `base:tree.rs` | the texts and tests of the Inputs page (Rating), the Basic and Buttons pages (Toolbar) and the Data page (Tree) |
| Tab leaves an open Select or Combobox; `Confirm` also when focus leaves | `searchable_list/keyboard.rs`, `combobox.rs` | the preset switch in the showcase |
| Ctrl+Shift+Z redoes; Tab accepts a completion; disabled inputs are skipped by Tab; undo survives `disabled` | `base:input/`, `input/` | our K rows on keys |
| Escape dismisses a tooltip; focus goes back only to an element still drawn | `tooltip.rs`, `base:popover.rs` | `menu.rs`, `drop_down.rs`, `date_field.rs`; the trial's tests passed |
| Ctrl+C in a table with cell and multiple selection copies the cells | `table/data_table.rs` | Data page |

**GPUI Fast 0.1.25** (diff read): less allocation per frame, frame pacing and text shaping on Windows, X11 popup place,
macOS input-method keys; one public addition, hidden from the docs. No removed item. Whether a glyph moves is not known
from reading; the pixel tests on GPUI Fast settle it.

## 5. Order of work

T1 comes first and alone: it is the one build that could refute "no break". Paths are under
`connectors/native-theme-gpui/` unless they start otherwise; `sg/` is `examples/showcase-gpui/`.

| task | what | files | after |
|---|---|---|---|
| **T1** pins | the five 1.1.0 pins, the three GPUI Fast pins, `cargo update --precise` for the 17 packages, README table, Quick start and version notes. Then **check and all tests on both engines**: the first run ever of the showcase's own tests and of GPUI Fast on 1.2.0. Its list of failures corrects this plan | `Cargo.toml`, `README.md`, `Cargo.lock` (root) | - |
| **T2** icon | `Regex` in every table: Lucide `regex.svg`, a Material counterpart, freedesktop candidates, `WidgetIcons` | `native-theme/icons/`, `native-theme/src/icons/`, `src/icons.rs`, `src/icons/widget.rs` | the native-theme part any time; the rest T1 |
| **T3** segments | the row no longer a base `ToggleGroup` where the theme states `button.interaction` (a `Toggle` outside a group keeps its own stop); role and orientation set by us; elsewhere see question 1 | `src/widgets/segmented.rs`, `src/widgets/tests/segmented.rs` | T1 |
| **T4** page keys | see question 1; then the test's expectation or a guard | `src/widgets/number_field.rs`, `text_field.rs`, `src/widgets/tests/number_field.rs` | T1 |
| **T5** disabled looks | 4a items 1 and 2; compare each fallback with a drawn upstream widget, so that the next change fails a test | `src/widgets/checkbox.rs`, `switch.rs`, `src/mapping/geometry.rs`, `builders.rs`, `src/toolkit/geometry.rs`, `src/widgets/tests.rs` | T1 |
| **T6** panic list | **from 1.0.0 and 0.1.23**: `clippy.toml` records no sweep for 1.1.0. Added candidates found by reading 1.1.0 to 1.2.0: `highlighter/registry.rs` (two locks unwrapped), `theme/color.rs` (one `unwrap`), `base:toggle.rs`, `base:toggle_group.rs`, `base:input/editor/search.rs` (one `expect` each); none depends on an argument at first sight. Planted counts again (22, 23, 22). Re-measure `rust-version` | `clippy.toml`, `Cargo.toml` (`rust-version`) | T1 |
| **T7** citations | line map for the 302 moved claims and the moved prose; the 33 changed claims and the gone names by hand; the texts of 4a item 3 | `sg/info/*.rs`, comments in `src/` | T1; the texts on disabled looks after T5 |
| **T8** search panel | regular-expression toggle, invalid state, `SearchWords::regex` | `src/widgets/code_editor.rs`, `src/widgets/tests/code_editor.rs` | T2 |
| **T9a** charts | RadialBarChart, ScatterChart, candlestick lines and y axis | `sg/pages/charts.rs`, `sg/info/charts.rs`, `sg/main.rs` (ids), `sg/demo.rs` | T7 |
| **T9b** editor | bracket outline, document highlights, signature help, rename, snippets; Diff's two options | `sg/pages/typography.rs`, `sg/info/typography.rs`, `sg/app.rs`, `sg/demo.rs` | T7, T8 |
| **T9c** data | cell range, fill column, row heights (List here, Select and Combobox on the Inputs page); 1.1.0's multiple selection | `sg/pages/data.rs`, `sg/pages/inputs.rs`, `sg/info/data.rs`, `sg/info/inputs.rs`, `sg/support.rs`, `sg/demo.rs` | T7 |
| **T9d** tabs, dock, rest of 1.1.0's | tab reordering, dock variants, the entry in `docs/todo.md` | `sg/pages/layout.rs`, `sg/info/layout.rs`, `sg/demo.rs` | T7 |
| **T10** coverage | exceptions re-read at 1.2.0, new elements listed | `docs/showcase-exceptions.toml`, `docs/showcase-elements.toml` | T9 |
| **T11** close | CHANGELOG, ROADMAP, `docs/todo.md`; full check; compatibility run; asset run (the lock and the charts change every picture's stamp) | those files; `docs/COMPATIBILITY.toml` by the script | all |

**In parallel, on separate files:** after T1: T2, T3, T4, T5 and T6 (T5 and T3 share no file; T6 touches `Cargo.toml`
only for `rust-version`). T7 can start its line map at once and leaves the disabled texts for T5's result. T9a to T9d are
separate page and info files but **all write `sg/demo.rs`** (15 685 lines): separate worktrees and merges one after the
other, or the new samples in files of their own, which also ends the clash. T8 beside T7.

Measured on the last such move (0.13.0 to 1.0.0, the archived plan): pins 26 min, panic list 22, citations 78; the drawing
changes and new samples were one batch. Here the citations are of the same kind; T9 is the larger unknown.

## The three questions, decided 2026-12-31

1. **Where a theme states no interaction**, the segments and the number field take the toolkit's new keys (one stop with
   arrows, page keys step ten): the connector's rule is that a silent theme leaves the toolkit's own behaviour. Keeping
   today's keys would need code of ours that copies an old version. T3 and T4 then change tests, not behaviour under KDE.
2. **The active parameter in signature help** takes the kit's `blue`, and so do the typed letters in the completion menu.
   That is no fixed colour: the connector fills `blue` from the theme's info colour (`assign_base_hues`). No theme states
   a colour for these two parts; a row in `limits.md` says so.
3. **The editor's provider features get one sample each where the connector themes the popover they draw** (signature
   help, rename, document highlights); snippets and multiple occurrences get a note.

## Not verified

- GPUI Fast 0.1.25, clippy, rustdoc, the showcase's own tests, the seam tests and the coverage script on 1.2.0: the
  trial stopped after the library's tests.
- `rust-version` on the 1.2.0 closure; the double-faded border (4a item 2); whether any pixel moves on GPUI Fast.
- The panic candidates of T6 were found by pattern, not by reading each public function's body.
- The largest rewritten files (`table/state.rs`, `list/list.rs`, `command/state.rs`, `sidebar/menu.rs`,
  `base:input/base/state.rs`, `base:text/`) were searched for colours, sizes, keys and public items, not read line by line.
- KDE's own rule for a tab's drop line and for the new keys was not looked up.
