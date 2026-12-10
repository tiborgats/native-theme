# egui 0.38 in v0.8.2: rationale

Status: approved, written 2026-12-02 from a comparison of the egui 0.37.0 and 0.38.0 sources, a
trial build and a diagnosis of one test panic (§1.1); revised the same day after one review
(`doc-review`: G3's placement in the «list» scope and the date picker, G5, G8, G11's ten tests,
G10) and after the confirming check (`design`: G3's outline and corners, the header rule, G10's
horizontal model, `stripe_fill`); checked again the same day after the maintainer set the release
(§0: 0.8.2 next week, with GPUI Kit 0.13.0), and once more against the connector's own code
(`CN/src/style/roles.rs`, `states.rs`), which corrected G3's row fills: the check before had
written "no fill" where the theme states none, on a wrong reading of what the «list» scope does
with an unstated state; once more while the specification was written, from two fact reports
on the connector's and the showcase's code; and after the three documents' review and
confirming check, which took the table's outline and corners out of the connector's writes
(G3, "The frame"); and once more for cost, with the plan, which left one dependency refresh,
at the close-out (G1) (§4). Approved by the maintainer on 2026-12-03. Built on 2026-12-03
(`v0.8.2-rc1`, `de1d764de` and `d548f188c` to `6feaebdec`; the close-out is still to come) and
checked against the build on 2026-12-09: a statement the build found false is corrected in
place, and what the build settled otherwise is marked *As built*.

Names used below. `E37`, `E38` are the `src/` folders of egui 0.37.0 and 0.38.0 in Cargo's
registry (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.38.0/src`); `X37`, `X38`
the same for egui_extras, `P38` for epaint. Upstream lines carry their version, so they do not
drift. `CN` is `connectors/native-theme-egui`, `CW` is `connectors/native-theme-egui-widgets`,
`SC` is `CN/examples/showcase-egui`. Repository files are cited by path and a quoted phrase, never
by line. The raw material is outside the repository, in the maintainer's
`scratch-keep/egui-0.38/` (`report-upstream.md`, `api/`, `changelogs/`, `trial/`); "measured"
below means from there.

## 0. What this document is for

egui 0.38.0 was released on 2026-12-01. `native-theme-egui` and `native-theme-egui-widgets`
require 0.37.0, which does not take 0.38: an application on egui 0.38 cannot use them.
`docs/todo.md` (the dependency entry's 0.8.1 line) calls the move "a connector upgrade with its
own rationale, as 0.37's was". This is that rationale. It lists what 0.38 changes in what the
workspace uses and what it adds that draws, and decides what happens to each item.

The maintainer asked for it on 2026-12-02: "Write the rationale for our supporting of egui
0.38.0. Make sure that all the new widgets, components are fully covered by our connector and
showcase." The standing upgrade bar applies unchanged
(`docs/archive/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`, §0, items 1 to 4):

1. Supporting a toolkit release means more than compiling: every new widget or drawn part that
   reads theme values is themed by the connector and shown in the showcase with accurate Widget
   Info.
2. Every statement, doc comment, Widget Info note, test or script rule the upgrade makes false
   is corrected in the same release.
3. The strict-panic lint list, the backlog (`docs/todo.md`), the widget coverage gate, the
   compatibility stamp and the visual assets are re-audited. (The lint list is the gpui
   connector's `clippy.toml`, its list of upstream functions that panic; the egui connector has
   none, G13.)
4. No public connector API or model field is invented without platform facts and a need.

Where 0.38 opens a route for a value the theme states, the connector takes it: a connector that
ignores stated theme data is a defect, not a choice (K7 of
`docs/archive/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`).

The release: the maintainer said on 2026-12-02 that v0.8.2 is released next week and also holds
the changes for GPUI Kit 0.13.0. GPUI Kit 0.13.0 is not released yet (`cargo info gpui-component`
and the `longbridge/gpui-kit` releases, 2026-12-02 10:27: 0.12.0 is the newest; 0.10.0, 0.11.0 and
0.12.0 were released on 2026-11-16, 11-23 and 11-30; its `main` still pins gpui-pre `=0.3.15`). As
0.7.2 held egui 0.37 and GPUI Kit 0.10.0 with a rationale each, this document decides the egui
move only; GPUI Kit 0.13.0 gets its own rationale when it is released, written against the lock
this move leaves. The version, the full dependency refresh (G1), the CHANGELOG entry, the
compatibility run, the asset run and the close-out are the release's, shared by both moves and
planned once, in this move's plan (G1, G13).

## 1. What was read and measured

### 1.1 Sources

- The egui repository at tag `0.38.0` (commit `41b4e10d14ab9f0ca6cf19c0074a9c1f13813f9e`,
  2026-12-01): the root `CHANGELOG.md` (egui's own log; `crates/egui/CHANGELOG.md` is 404) and the
  logs of eframe, epaint, egui_extras, egui_kittest, egui-winit, egui-wgpu, egui_glow, ecolor,
  emath and epaint_default_fonts; the GitHub release "egui 0.38.0 - `egui::EmbeddedView`", whose
  text is the root log's section. No 0.38.x patch exists (`gh api repos/emilk/egui/releases`,
  `cargo info egui`, 2026-12-02). The root log has no "Breaking changes" heading; four changes are
  named in none of the logs and were found in the sources: the removal of
  `Visuals::code_bg_color` (in PR #8872's patch), the deprecation of `Visuals::striped`, the
  default `item_spacing.y` moving from 3 to 4 (commit `3289d13eac`, #8988) and `style.rs` split
  into `style/` (#8977).
- The sources of the twelve egui-family crates at 0.37.0 and 0.38.0, compared by script
  (`api_diff.py`, `defaults_diff.py`, `manifest_diff.py`): public items and fields removed, added
  or retyped, new `#[deprecated]` items, `impl Widget for` types, container types, new files,
  the `Style` defaults, the manifests.
- The workspace at `main` = `v0.8.1` = `19d7b66d6`, read through the `main` ref: every use of a
  changed name (`git grep`), `CN/mapping.toml`, `CN/src/mapping.md`, `SC`, `CW`,
  `docs/showcase-exceptions.toml`, the scripts.
- The trial build, 2026-12-02, on a local throwaway branch `trial/egui-0.38` (head `9026eabc8`,
  later `d7cdf4de6` for the skrifa pin, never pushed; nothing of it merges): the requirements raised, one
  `cargo update -p egui --precise 0.38.0`, the showcase's `jiff` raised to "1.0", the smallest
  fixes to reach the tests; check, clippy `-D warnings`, the two egui crates' tests in the
  nextest form with and without features, `cargo check --workspace --all-targets`, the widget
  coverage gate, the connector parity check, the README version check, the showcase parity
  check's list mode. Not run: the full-mode `cargo test`, the runner legs, `msrv_checks.sh`, the
  docs builds, the showcases, any capture.
- The diagnosis of the trial's one panic (§1.6, G11), 2026-12-02: egui 0.38.0 copied out of the
  registry with its inputs printed (`delayed_highlight`, the scroll bars' opacities, the fade
  areas), patched into the trial branch for four runs of the failing test and of two tests that
  share its helper, then removed; logs in `scratch-keep/egui-0.38/diagnosis/`. egui's
  repository searched for a report or a fix (`gh search issues`, the commits since 0.38.0).

### 1.2 Versions and lock (measured)

| Crate | `Cargo.lock` at 0.8.1 | The trial's lock |
|---|---|---|
| egui, epaint, emath, ecolor, epaint_default_fonts, eframe, egui-winit, egui-wgpu, egui_glow, egui_extras, egui_kittest, egui_system_font_provider | 0.37.0 | 0.38.0, each `rust-version = "1.95"` as before |
| fearless_simd | 0.4.1 | 1.3.0 |
| fontique | 0.11.1 | 0.13.0 |
| glifo | 0.3.0 | 0.5.0 |
| vello_cpu, vello_common | 0.2.0 | 0.4.0 |
| skrifa | 0.37.0, 0.40.0, 0.44.0 | adds 0.49.0 (epaint 0.38 asks `0.49.0`) |
| added | — | fearless_simd_macros 0.1.0, harfrust 0.15.0, read-fonts 0.46.0 |
| jiff | 0.2.46 and 1.0.3 | 1.0.3 only (egui_extras 0.38's date picker asks jiff "1.0") |

No moved crate declares a minimum Rust above 1.95, the egui crates' own (`cargo metadata` in the
trial). egui_extras's `resvg` moves to 0.50.0, native-theme's own. Seven of the twelve outdated
dependencies of the backlog's dependency entry are among these: the five egui crates, jiff (the
showcase's) and skrifa. The table is the trial's lock, moved from 0.8.1's by one targeted update;
the release's lock is the full refresh's (G1) and may hold newer patch versions (jiff 1.1.0).

### 1.3 Breaking changes the workspace hits (measured)

The CI and `scripts/check_release.sh` build with `-D warnings`, so a deprecation fails like a
removal.

| | Change | Where it hits | Trial |
|---|---|---|---|
| B1 | `Visuals::code_bg_color` removed; its value is `Visuals::code.bg_color` (`E38/style/visuals.rs:92`) | `CN/src/style_diff.rs`, `CN/src/tripwires.rs` (T1), a test in `CN/src/style/base.rs`, the `[unwritten]` row in `CN/mapping.toml` | compile error |
| B2 | `Style::compact_menu_style` removed (#8909) | `style_diff.rs`, T1, `mapping.toml` | compile error |
| B3 | `Visuals::striped` deprecated, "Use `striped` in `Visuals::grid` and `Visuals::table` instead" (`visuals.rs:152-153`); still OR-ed into the grid's and table's striping (`:213-228`) | T1's `striped: _`, `style_diff.rs`, `mapping.toml` | warning W1, fails clippy `-D warnings` |
| B4 | new fields `Style::hover_highlight` (`E38/style/mod.rs:173`), `Visuals::{code, grid, table}` (`visuals.rs:92`, `:121`, `:129`) | T1 and `style_diff.rs`, which list every field by design; every new leaf needs a row in `mapping.toml` | compile error (by design) |
| B5 | epaint's `Primitive::Clear` (`P38/lib.rs:200`), the `EmbeddedView` hole | `SC`'s `tests.rs`, `tessellated_extent`'s exhaustive match | compile error |
| B6 | egui_extras's date picker takes jiff 1's `civil::Date` (`X38/datepicker/button.rs:29`) | `SC/pages/mod.rs`'s `DEMO_DATE`, `SC/pages/inputs.rs` | compile error |
| B7 | epaint asks skrifa 0.49.0; `CN/Cargo.toml` pins 0.44.0 ("cargo resolves one `skrifa`") | `check_release.sh`'s "one skrifa (native-theme-egui)" | the check fails at 0.44.0; with the pin at 0.49.0 (trial commit `d7cdf4de6`) the connector's check of all targets and features compiles (the one warning W1) and `cargo tree -p native-theme-egui --target all -d` lists no second skrifa |
| B8 | `CollapsingHeader::new` and `Ui::collapsing` take atoms; the type is `CollapsingHeader<'a>`; the header places its text with a spacer atom (`E38/containers/collapsing_header.rs:572-574`, #8780) | CW's T7 (`the_painted_widgets_are_still_needed`) quotes "let text_pos = available.min + vec2(ui.spacing().indent, 0.0);", gone; the call sites pass `&str` or `WidgetText` | call sites compile; T7 fails on that line only, its other 17 quoted lines hold |
| B9 | `ColorImage`'s fields private; texture `size()` renamed `resolution()`; `UiBuilder::sizing_pass` retyped; eframe's wasm items | nothing in the workspace (searched) | — |

### 1.4 New style data, and defaults that moved

`Visuals::light()` ends with `..Self::dark()` and states only its own `code`, so `grid` and
`table` are the same in light and dark.

| Field | Default | When `None` |
|---|---|---|
| `table.striped` | **true** (0.37 read `visuals.striped`, default false) | — |
| `table.stripe_fill` | `None` | `faint_bg_color` (`visuals.rs:231-233`) |
| `table.header_fill` | transparent | — |
| `table.hovered_row_fill` | `None` | `widgets.hovered.bg_fill` (`:236-240`) |
| `table.selected_row_fill` | `None` | `selection.bg_fill` (`:243-247`) |
| `table.outer_stroke`, `corner_radius` | none, 0 | — |
| `table.header_stroke`, `row_stroke`, `column_stroke` | none | — |
| `table.resize_stroke` | `None` | `widgets.noninteractive.bg_stroke` (`:250-254`) |
| `table.cell_margin` | `Margin::symmetric(4, 2)` (`E38/style/table_style.rs:124`) | — |
| `grid.striped`, `grid.stripe_fill` | false, `None` | `faint_bg_color` (`:218-220`) |
| `code.bg_color` | gray 48 dark (was 64), gray 230 light | — |
| `code.stroke`, `text_color`, `corner_radius`, `margin` | none, `None`, 1, {2, 2, −1, −1} | `text_color`: the text's own colour |
| `hover_highlight` | `delay` 0, `easing` `QuadraticIn`; the fade lasts `animation_time` | — |
| `spacing.item_spacing` | (8, **4**), was (8, 3) | — |

The connector writes `item_spacing` from `layout.widget_gap`, which all seven presets state
(`CN/src/style/base.rs`, "sp.item_spacing = egui::Vec2::splat(clamp_length(gap))"), so egui's new
value shows only where a theme leaves the gap unstated. `Spacing`, `Interaction`, `Widgets`,
`WidgetVisuals`, `Selection`, `TextCursorStyle` and `ScrollStyle` gain, lose and retype nothing.
`DebugOptions` (debug builds) gains `consecutive_multipass_warning_cutoff`, default `Some(3)`,
which T1 does not destructure. T1b's three defaults hold.

### 1.5 What 0.38 adds or changes that draws

This is the inventory the maintainer's request is checked against. "Discovered" means the
coverage gate's own rule finds it (`impl Widget for`, a container's `show`/`ui`/`body`); its
discovery, run on both versions, finds egui 37 → 38 types (only `EmbeddedView` is new), egui's
`Ui` methods 69 → 69 and egui_extras 6 → 6.

| # | Addition or change | What it paints, from which values | In the showcase at 0.8.1 |
|---|---|---|---|
| D1 | **`EmbeddedView`**, the one new widget (`E38/embedded_view.rs:81`, `:156-188`) | it allocates a rect, senses clicks and drags and "can take the keyboard focus" (`:54-56`; `Sense::click_and_drag()`, `E38/sense.rs:81-82`); with `EmbeddedViewPlacement::Below` it adds `Shape::Clear(rect)`, a transparent hole through which the application's own OS view (a video, a map, a web view) shows on a transparent surface; with `.above()` (`:122`) or `.clear(false)` (`:140`) it paints nothing and the OS view is drawn over egui. `PlatformOutput::embedded_views` tells the application where. egui reads no style value for it; **the connector draws the theme's focus ring round it when it has the keyboard focus** (`CN/src/plugin.rs`, `paint_focus_ring`, which rings whatever `memory.focused()` names, "a widget in no scope takes the base style's look") | no; the coverage gate reports it missing |
| D2 | **egui_extras `Table`**: a header fill, header, row and column lines, an outline, rounded corners, striping on by default, the hovered and selected row rounded at the corners, cell margins (#8980, #8983, #8982) | `visuals.table` (§1.4); `X38/layout.rs:172`, `:274-304`, `:355-366`; `X38/table.rs:572`, `:646-706`, `:1062-1073`, `:1218-1235`. Rows are now `row_inner_height + cell_margin.y + row_stroke` apart; `item_spacing` no longer spaces cells. One table may set its own margin (`TableBuilder::cell_margin`, `edge_margin`, `X38/table.rs:365`, `:378`), still one for its header and body. A row is filled under the pointer only where the table senses clicks (`X38/layout.rs:284`, as in 0.37). With a header the same body rows are striped as in 0.37 (the first, third…); without one 0.38 stripes the second, fourth… (`X38/table.rs:1145-1146`; 0.37 `table.rs:987`). `egui_table`'s table reads the same style (`E38/style/table_style.rs:9-10`); the workspace does not use that crate | the Data page's `TableBuilder` ("striped, resizable columns, a selected row (Role::List)") and the Theme Map page's; the Basic page paints its own table because "egui has no table the theme reaches" |
| D2b | egui_extras's **date picker calendar**, a `TableBuilder` (`X38/datepicker/popup.rs:286-290`: `.striped(false)`, 7 or 8 `Column::remainder()` columns, a weekday header) | the table of D2 under the style of the `Ui` it opens in; 0.38's default `cell_margin` changes its layout even where nothing is written | the Inputs page's `DatePickerButton` |
| D3 | `Grid`'s stripes and cell margins (#8987, #8989) | odd rows in `grid.stripe_fill`, else `faint_bg_color` (`E38/grid.rs:516-518`, `:591-596`); half of `item_spacing` round each cell (`:23`, `:514-515`), `edge_margin` off | the Data page's two striped grids, grids on the Colour and Containers pages |
| D4 | The table's column resize line | idle `table.resize_stroke`, else `noninteractive.bg_stroke`; hovered fading to `widgets.hovered.fg_stroke`; dragged `widgets.active.fg_stroke` (`X38/table.rs:1062-1073`). **0.37: `hovered`/`active.bg_stroke`** (`X37/table.rs:891-900`) | the Data table is resizable |
| D5 | A window's resize edges (`E38/containers/window.rs:769-773`, `:866-876`, `:1251-1256`) | hovered → `hovered.fg_stroke`, dragged → `active.fg_stroke`, through `Ui::resize_line_stroke` (`E38/ui.rs:1052-1062`). **0.37: `bg_stroke` for the edges** | the Overlays page's resizable window |
| D6 | Hover fades of panel resize lines, window edges, table resize lines and scroll bars (#8902) | the same strokes and colours as before, faded in over `animation_time` after `hover_highlight.delay`, through `Ui::delayed_highlight` (`E38/ui.rs:977`) | all of them |
| D7 | Inline code: rounded corners, padding, an optional outline, an optional text colour (#8872, #8940) | `code.bg_color` grown by `code.margin`, rounded by `code.corner_radius`, outlined by `code.stroke`; the text in `code.text_color`, else the text's own (`E38/widget_text.rs:460-477`; `P38/text/text_layout.rs:1267-1310`); `TextFormat::background_stroke` and its margin and radius do the same for any text section | the Text page's `ui.code("ui.code")`; the connector writes no code value |
| D8 | `CollapsingHeader` laid out from atoms (#8780): it may hold images, `wrap_mode(Truncate)` ends it with an ellipsis | the same frame and icon, the text still at `indent` (an empty atom of `indent − icon_spacing`, `collapsing_header.rs:560-603`) | the Containers page (header, `ui.collapsing`, custom header); CW's `Expander` restates egui's geometry |
| D9 | Text inside atoms larger than it, placed by the atom's `align` (#8997) | `E38/atomics/container_atom.rs:601-620` | CW's switch and combo box, the Buttons page's atom demo |
| D10 | A single-line `TextEdit` centred vertically by default; its text snapped to pixels (#8993, #9000) | `E38/widgets/text_edit/builder.rs:100-107`, `:562`, `:991-993` | the Inputs page aligns its fields itself (`.align(LEFT_CENTER)`), except its `ui.text_edit_singleline` (egui's own kind); the command palette's query field in `chrome.rs` does not either |
| D11 | `TextFormat`'s background margin, radius and stroke; `LayoutSection::wrap_indent` | caller values only | not used |

Behaviour with nothing drawn: `focused_via` (`CN/src/plugin.rs` decides keyboard focus itself),
`monitor_refresh_rate`, child UIs' sizing pass, the fixes of #8925, #8783, #8929, #8955; and
egui_kittest's runs now continue while frames are discarded (#8926), which reaches the two
`request_discard` callers of the workspace (`SC/pages/basic.rs`, `CW/src/segmented_control.rs`)
and `CompletionPopup`'s own (`E38/widgets/text_edit/completion.rs:351`), shown on the Inputs page,
whose fixes #8901 and #8932 change its behaviour, not its look. Recorded, not shown: a failed
image's new size (`E38/widgets/image.rs:418`) and egui's new style editors (`TableStyle::ui` and
the others), which the showcase does not use.

### 1.6 Tests and gates (measured)

After the trial's fixes, both crates and the workspace compile; clippy `-D warnings` fails only
on W1 (B3). `native-theme-egui`'s tests: 702 of 708 pass without features, 747 of 753 with all
(the same six fail); `native-theme-egui-widgets`: 101 of 102 and 104 of 105 (T7, B8). The six:

- `compat::the_readme_states_the_manifest_floors`: the README still states 0.37.0.
- Three table tests, off by +4 px in row height and +8 px in a column's start:
  `the_data_and_theme_map_rows_are_the_themes_row_height` (windows-11 rows 44, want 40),
  `the_tables_headers_take_the_themes_header_height`,
  `the_tables_draw_a_stated_horizontal_cell_padding` (375, want 367). The figures are the new
  default `cell_margin` (4 × 2 per side, D2); matched by size, not traced.
- `the_tables_centre_their_text_in_its_row`: 2 px off in the headers, 6 px in windows-11's rows.
  The figures are the same margin (computed, not traced): the test assumes a header and a row
  of the theme's height, the trial's are 4 px taller each, so a header's centre lies 2 px lower
  and the first row's, which also starts 4 px lower, 6 px. egui's placement of text in a row
  (#8982, #8997) need not have moved.
- `the_toggle_that_is_on_takes_the_checked_fill_of_its_state` panics on a debug assertion,
  "factor should be finite, but was -76" (`ecolor-0.38.0/src/color32.rs:270`,
  `Color32::gamma_multiply`), inside the page tabs' scroll area (`SC/demo.rs`); -23 on a second
  run. The cause is the test's helper, not egui on valid input (measured; four instrumented
  runs, each -23):
  1. `held_at` (`SC/tests.rs`) sets `input.time = Some(f64::from(step) * 0.5)`, 0 at its first
     step, after the harness has already run to 1.5333 s; the frame's time step is -1.5333 s.
     egui documents input time as "Monotonically increasing" (`data/input/raw_input.rs`).
  2. The frame before asked for an immediate repaint, so `stable_dt` takes the measured,
     negative step (`E38/input_state/mod.rs:375-383`).
  3. 0.38's `Ui::delayed_highlight` fades an idle highlight out as
     `(previous.strength - dt / animation_time).max(0.0)`, clamped below but not above: with
     `animation_time` 0.2 it returns 1.5333 / 0.2 = 7.6667.
  4. The page tabs' scroll area is floating (the preset's scroll bars are overlay bars), so the
     handle's opacity is `lerp(lerp(0..=0.6, 7.667)..=1, 7.667)` = -23.0, which
     `gamma_multiply`'s assertion refuses (`E38/containers/scroll_area.rs:1669`).

  `held_at` has five callers, and five more tests repeat its clock loop
  (`input.time = Some(f64::from(step) * 0.5);`): `a_held_pointer_hovers_and_presses_the_control_under_it`,
  `the_dialog_default_button_is_drawn_in_its_state`, `a_held_pointer_opens_the_tooltip_under_it`,
  `a_capture_is_drawn_at_rest_under_the_pointer`, `a_layout_dump_is_the_same_under_the_pointer`.
  Nine of them move time backwards (read, not run; `a_layout_dump_is_the_same_under_the_pointer`
  builds with `.with_step_dt(0.0)`, so its clock starts at the harness's time); they pass by
  circumstance. Two were measured: one passes
  because its previous frame asked for no repaint (egui then uses the predicted +0.25 s), one
  because its scroll areas are not floating (opacity 1). The earlier -76 fits a jump of -2.5333 s by the same formula (computed, not seen).
  egui 0.37 has no `delayed_highlight`, so the same jump drew nothing wrong. egui's repository has
  no report or fix (2026-12-02).

The coverage gate exits 1: egui discovered 38, shown 36, excepted 1 (`Aligned`), missing 1
(`EmbeddedView`). The connector parity check, the README version check and the showcase parity
check's list mode pass. The provenance and compatibility stamps hash `Cargo.lock`, so all of them
go stale.

About 194 repository lines cite egui's `style.rs`, which 0.38 no longer has (§1.1); they cite it
with or without a version.

## 2. Decisions

### G1 — The target, the version, and what moves with it

- **egui 0.38.0** for `native-theme-egui` and `native-theme-egui-widgets`, in **v0.8.2**, a
  patch release: the connector re-exports egui (`CN/src/lib.rs`, "pub use egui;"), so this
  breaks an application that names egui 0.37 beside `native-theme-egui = "0.8"`, exactly as
  0.7.2 did for egui 0.37 and 0.7.1 and 0.8.1 did for GPUI Kit. *0.9.0 instead?* It would
  break the same applications less silently, but the project's line has been to move a toolkit
  in a patch release, before 1.0 the project makes no compatibility promise
  (no migration documents before 1.0), and an application keeps egui 0.37 with
  `native-theme-egui = "=0.8.1"`. The CHANGELOG says so in one line.
- **What moves with it, because 0.38 requires it:** the showcase's `jiff` to "1.0" (B6, measured
  to compile); the connector's `skrifa` pin to `0.49.0`, epaint 0.38's own requirement, so the
  connector keeps one skrifa (B7; measured: it compiles at 0.49.0 and the check passes).
- **One full `cargo update`, in the release's close-out, after both moves, gated on its own.**
  The release's gates, captures and stamps then run on what a fresh resolve gives users; and
  since each move is green on its own gate before it, a failure there is the refresh's alone.
  *A refresh as the branch's first change too, as 0.8.1 did (K17 of
  `docs/archive/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`)?* 0.8.1's refresh is a day old
  (`9d0430d9e`, 2026-12-01, 174 packages): on 2026-12-02 a full update would move eight
  packages (`cargo update --dry-run`: byteorder, http, image-webp, rustls, wgpu, and jiff with
  its two parts, from 1.0.3 to 1.1.0). The release follows this move by about a week (the
  wait for GPUI Kit 0.13.0), so the refresh is needed at the close-out whatever is done now,
  and a first one would cost a whole gate, every step run again on the moved lock, and the
  GPUI Fast legs, for eight compatible releases. (An earlier draft of this document put the
  refresh first and refused the refresh last because a failure "would then mix the refresh
  with two toolkit moves"; it does not, both moves being gated before it.) *Targeted updates
  only?* The lock drifts from what users resolve and only the nightly canary sees it. An
  advisory that `cargo audit` reports before the close-out is met by updating that one crate.
  The egui move itself is one targeted update (`cargo update -p egui`), which is what the trial
  measured (§1.2); the GPUI Kit 0.13.0 move comes after it, so each move is gated on a lock
  whose other move is already green, and the GPUI trial is run on top of this move's lock, as
  GPUI Kit 0.10.0's was on egui 0.37's. The other outdated dependencies (windows and
  windows-version 0.101.0, notify 9.0.0, ashpd, fontdb) are requirement moves with reasons of
  their own in the backlog and stay there.
- Nothing else joins 0.8.2 from this side: no model field, no KDE item. The other toolkit move
  of the release, GPUI Kit 0.13.0, is decided in its own document (§0). The egui move does not
  wait for it: it touches no file the gpui connector owns, and its build can start once this
  document, its specification and its plan are approved. (0.7.2 wrote one specification and one
  plan for its two moves, both toolkits being released by then; here the second is not, so this
  move gets its own. Its plan also carries the release's shared steps, all after both moves:
  the refresh, the version commit and the close-out; the GPUI Kit move's plan puts its units
  before them and adds its share to the close-out's lists.)

### G2 — How the breaking changes are met

- B1, B2: the removed fields leave `style_diff.rs`, T1, the `base.rs` test and `mapping.toml`;
  the `code_bg_color` row becomes the rows of `visuals.code.*` (G5).
- B3: T1 names `striped` under `#[expect(deprecated)]`, as it already does for the deprecated
  field it names (`CN/src/tripwires.rs`, "its pattern carries `#[expect(deprecated)]`"), and so
  does `style_diff.rs` (it carries one already). *A `..` rest pattern instead?* T1 exists to fail
  on a new field; a rest pattern would stop it. The `mapping.toml` row stays `[unwritten]`
  ("native-theme has no are-lists-striped boolean").
- B4: every new leaf of `hover_highlight`, `visuals.code`, `visuals.grid` and `visuals.table` is
  named in T1 and `style_diff.rs` and gets a row in `mapping.toml`, written or `[unwritten]` with
  its reason (G3–G6). The trial's `code: _`, `grid: _`, `table: _`, `hover_highlight: _` were
  stand-ins to reach the tests; none of them survives.
- B5: `tessellated_extent` gives `Primitive::Clear` no extent, as the trial did: a hole draws
  nothing. B6, B7: G1.
- B8: T7's assertion on the header's text position is rewritten against 0.38's lines (the spacer
  atom of `indent − icon_spacing` and the gap, which still put the text at `indent`), as the 0.37
  move rewrote the slider's; CW's `Expander`, which restates that geometry, keeps its result, and
  its citation of an earlier egui stays as it is (G12: an unchanged statement is not re-pointed).

### G3 — The table: what the connector writes into `visuals.table`, and where

0.38 gives egui_extras's table a style for the first time (D2), and native-theme states most of
what it asks for: the «list» family, as the Basic page's painted table already draws it (its doc:
the header in `list.header(NONE).fill`, "a vertical `list.grid_color` line between the columns
through the header and the rows and a horizontal one under the header, each
`separator.thickness` wide", "the header's share of them in `list.header_separator(NONE).fill`
where the theme states it"). By the K7 rule the connector takes the route.

**Where.** *(a) In the base style*, where `faint_bg_color` is: every `TableBuilder` takes the
list's look, an application's own included, and so does egui_extras's date picker calendar
(D2b), which is not a list: its weekday header would take the list header's fill and line, a
`list.grid_color` line would stand between every day column, and the list row's padding (on KDE
about 7 px a side) would widen every day cell. *(b) In the «list» scope only*, where the
showcase's tables already are and where the scope writes the list's hover, selection and line
colours today (`CN/src/mapping.md`, the «list» rows): a table is lettered as a list where the
application says it is a list (the role), as a list's rows are; elsewhere egui's own table. **(b).**
It follows the connector's rule that a role's look is the role's scope, and it leaves the
calendar and any non-list table on egui's look. *(c) A new role for tables?* A public API with no
need (bar item 4): only tables read `visuals.table`, so the «list» scope can carry the table's
values beside the plain list's without either reaching the other. The scope sets a style only
(`CN/src/ext.rs`, "Sugar over `ui.scope_builder(egui::UiBuilder::new().style(..), ..)`"); the
list's frame is drawn per call, before and after this move ("The frame", below).

**What.** One rule for every field, the connector contract's (0.8.0 specification §10, rule 0,
"Only what is stated"): the field is written from the table's own variant of the list
(`ListVariant::Table`; a query for it also returns what the theme states for every list) where the
theme states the value, and is otherwise left as egui has it. For the three fills that fall back
to another field, "left" means `None`, and the fallback is then what the «list» scope already
holds: `widgets.hovered.bg_fill`, which the scope writes from `list.highlight(HOVER).fill` and,
where the theme states no hover, from egui's own hovered fill (`CN/src/style/states.rs`,
`Unstated::Egui`: "egui's own value for the state"); `selection.bg_fill`, the list's selection
where stated, else the base style's; `faint_bg_color`, the list's alternate fill where stated,
else egui's own. So a table's hovered, selected and striped rows are the theme's where it states
them and egui's own treatment where it does not, as every other state in the scope is. *Write
"no fill" where the theme states none* (the check before this one had it, after the Basic page's
painted table, which draws nothing there)? Refused: the connector would put a value of its own in
the place of egui's, which rule 0 forbids, and a selected row would be invisible under a theme
that states no selection fill. The premise of that check was also false: an unstated hover in the
«list» scope is egui's own hovered fill, not the scroll bar thumb's the base style holds. *Leave
the three fills unwritten always?* Under the bundled presets the pixels are the same (none states
a table-only fill); a theme that does state one could not reach the table, which K7 refuses, and
the cost is three assignments.

| Field | Written from | Reason |
|---|---|---|
| `header_fill` | `list.header(NONE).fill` | the header's fill, today drawn per call |
| `header_stroke` | `list.header_separator(NONE).fill` where stated, else `list.grid_color`, at `separator.thickness` | the Basic table's line under the header |
| `column_stroke` | `list.grid_color` at `separator.thickness` (a resolved theme always holds both) | the Basic table's column line through the rows; 0.37 drew a line only after a resizable column. |
| `resize_stroke` | the same stroke as `column_stroke` | a resizable column's line then looks as a fixed one's (unwritten it is `noninteractive.bg_stroke`, which the «list» scope writes from the same colour at `list.container(NONE)`'s line width: written, the width is the separator's, as the Basic table's) |
| `row_stroke` | not written: none | the Basic table draws no line between body rows |
| `hovered_row_fill` | `list.highlight(HOVER).fill` of the table's variant where stated; else left `None` | the fallback is the scope's `widgets.hovered.bg_fill` (above); written, a theme that states a table-only hover is followed. Every bundled preset states a hover fill; macOS states a transparent one ("No hover fill"), so its table rows draw none, as at 0.8.1 |
| `selected_row_fill` | `list.highlight(SELECTED).fill` of the table's variant where stated; else left `None` | likewise, against the scope's `selection.bg_fill` |
| `stripe_fill` | `list.row(NONE; alternate=true).fill` of the table's variant where stated; else left `None` | the fallback is `faint_bg_color`, which the base style writes from the plain list's query (`ListQuery::new(WidgetState::NONE).alternate(true)`, `CN/src/style/base.rs`) and otherwise holds egui's own grey |
| `cell_margin` | `list.row(NONE).padding`, each side where stated (an unstated side keeps egui's 4 or 2), rounded to whole pixels (egui's `Margin` holds an `i8` a side) | the row's own padding, today drawn per call (`CellSides`); no bundled preset states a fractional side (kde-breeze 3 and 7, adwaita 2, windows-11 0, 12 and 16, material-3 16, macOS 4), so the rounding moves none. An application may still set one table's margin itself (`TableBuilder::cell_margin`) |
| `outer_stroke`, `corner_radius` | not written: egui's (none, 0) | egui_extras' outline leaves the table's own scroll bar outside it ("The frame", below) |
| `striped` | not written: egui's default (true) | no model boolean says whether a platform's tables alternate; striping is the application's call (`TableBuilder::striped`), as for `Grid`. The column lines have no such call: egui gives a table a switch for its stripes and none for its lines, so the style is their only source, and an application that wants none clears `column_stroke` in its scope |

**The frame.** The list view's fill, outline and corners (`list.container(NONE)`) stay one
`Frame` round the table, drawn per call by the application from the connector's readers, as at
0.8.1. *Write the outline and the corners into `outer_stroke` and `corner_radius`* (this
document had it until its last check)? Refused: egui_extras draws the outline round the cells
and leaves the table's own vertical scroll bar outside it wherever the bar takes room
(`X38/table.rs:698-701`, `:961-971`: the width the bar takes is subtracted before the columns
are sized, and the outline is the columns' width). kde-breeze, windows-11 and material-3 have
such bars (`SCROLLBAR_OVERLAY` false in their presets), and a `TableBuilder` scrolls by default,
so a table in a «list» scope would by default show its bar hanging outside its outline, where
every platform's view frames the bar. A frame round the whole table encloses it; an
application that frames its table today keeps a single outline; and the container's fill, for
which egui has no table field, comes with the same frame. The route is recorded as an egui
limit in the backlog and re-read at the next egui. The showcase's Data and Theme Map tables,
which had no frame at 0.8.1, take the Basic page's `list_frame`. Inside a rounded frame a
table's square fills would stand out of the frame's corners, and only the application knows
which of its table's corners touch the frame: all four where no scroll bar of the table takes
room, the two left ones where one does. The showcase's two tables set
`visuals.table.corner_radius` per call to the frame's inner radius on those corners, and the
Data table adds its rows with `TableBody::rows`, so the header's fill and the last row's round
inside the frame (a last row added with `TableBody::row` keeps square corners, and a row the
view cuts while a table scrolls is square too, `E38/style/table_style.rs:62-66`, so a scrolled
table leaves a band below it, the frame's inner radius rounded up, and ends its view where the
frame's bottom arcs begin); both are stated in Widget Info and in `CN/README.md`'s
"**Tables:**" passage. *As built, 2026-12-03:* the cut rows were first left square inside the
frame, where they and the scroll bar covered its arcs.

egui gives a table one `cell_margin`, for its header and its body alike (`X38/layout.rs:172`,
`X38/table.rs:666`); the showcase states the header's sides apart from a row's (`CellSides`, "The
header's left and right side"). The rule, in all three tables: a header side the theme leaves
unstated is the scope's `table.cell_margin` side, i.e. the row's (no bundled preset states a list
header padding: each `list()` builds the header from a fill and at most a `MinSize`); a stated
header side larger than the row's is the row's margin plus, per call, the excess; a stated header
side smaller than the row's cannot be drawn by egui_extras's table and shows the row's, which
Widget Info states for that theme (the test `the_tables_draw_a_stated_horizontal_cell_padding`
patches exactly that case, so its `TableBuilder` expectation changes, with egui's one-margin limit
as the reason). egui_extras measures column widths, header height and row heights without margins
and lines ("the column widths, the header height, and the row heights all exclude the margins and
the lines", `X38/table.rs:252-254`) and puts each line *between* cells, taking its width as space,
where the Basic table draws its lines inside the cell they close. The `header_stroke` line lies in
a gap the row fills do not cover (`table_style.rs:71-73`), so KDE's translucent header separator
composites over what is behind the table, not over the header's fill as in the Basic table:
Widget Info says so and its pixel test composites over the real backdrop.

What egui_extras's table still cannot draw, stays painted per call or is stated in Widget Info:
the header's title colour (`list.header_label(NONE)`; the Data page's `TableHeader`); a header
section's hovered and pressed fill (egui_extras's header has no hover); the column line's share
over the header in `list.header_separator`'s colour (one `column_stroke` for header and body); a
pressed row's fill (`list.highlight(PRESSED)`); KDE's outline round a hovered row
(`CN/src/mapping.md`: "egui_extras' TableBuilder fills a hovered row per cell with no stroke"); a
hovered selected row's own fill (egui gives a selected row the selected fill alone,
`X38/layout.rs:282-286`; KDE states `lighter(110)`); a highlight's stated margin and corners (egui
fills the whole row, square but for the table's corners; KDE states both as none for a table,
"A table's highlight covers the whole cell with square corners", so its tables match); an
unfocused view's selection; and the list's frame, which is drawn per call ("The frame").
*Paint the Basic
page's table with `TableBuilder` now?* It would lose exactly these, which the Basic page exists to
show side by side with gpui and iced: it stays painted, with its own geometry (G10).

*Write nothing and leave egui's defaults?* A list's table would then draw a transparent header,
no lines and egui's margins under every theme while the theme states them: the defect the K7
rule names.

**What changes for an application.** A `TableBuilder` (or an `egui_table` table) inside
`native_scope(Role::List, …)` draws, without a line of the application's, the header's fill, the
line under it, a line between its columns and the row's padding; at 0.8.1 it drew the scope's
hover, selection and stripes and a resizable column's line only. Its frame stays the
application's. The heights it is given are inner heights in 0.38: a row of the theme's height
is that height less the margin's top and bottom, and the doc of the connector's
`list_header_height`, which names `TableBuilder::header(height, ..)`, is rewritten to say so.
An application that wants a part left out sets that field of `ui.visuals_mut().table` inside
the scope. The CHANGELOG entry and `CN/README.md` say so (G13). In `CN/mapping.toml` the theme
values G3 writes (the header's fill and separator, the row's padding) pass from per call to
scoped; the connector's readers (`stroke_width_of`, `stroke_color_of`, `radius_of`,
`padding_of`) stay, for the frame, for the Basic page's painted table and for an application's
own painting.

### G4 — The grid

`GridStyle` (`striped`, `stripe_fill`) is not written: stripes fall back to `faint_bg_color`
(D3), which already carries `list.row(NONE; alternate=true).fill`, and striping is the caller's
`Grid::striped`. The cell margins are derived from `item_spacing`, which the connector writes
from `layout.widget_gap`. Two `[unwritten]` rows record both. The Data page's grid Widget Info
names the fallback.

### G5 — Inline code

Nothing of `visuals.code` is written. `code.bg_color`, `stroke`, `corner_radius` and `margin`:
native-theme has no inline-code look, for the reason `code_bg_color` had ("ResolvedTheme has no
code-block colour (§5.10)"); no platform has an inline-code control whose look could be measured.
`code.text_color` was weighed against `typography.monospace.color` and refused: in the presets
the monospace colour is the window's text colour (`native-theme/src/presets/kde.rs`, "let text =
colors.window.foreground;" and the monospace font built with that `text`; `windows.rs` the same),
and egui lets `code.text_color` override every other text colour of the `Ui`
(`E38/widget_text.rs:523-525`, `visuals.code.text_color.or(visuals.override_text_color)`). Written,
inline code would take the window's text colour on a selected row, in a disabled scope, in a menu
or a tooltip whose text differs; where it is right it equals what egui already draws. Unwritten,
code takes the text's own colour. egui's dark background moves from gray 64 to 48 on its own;
Widget Info on the Text page says the box is egui's. *Derive a code background from the view's
colours?* A value no platform states, which the "no invented values" rule refuses.

### G6 — The hover fade

`hover_highlight` is not written: no preset states a hover transition
(`native-theme/src/presets/*.rs` state none; the model has `PartStyle::transition`), so egui's
default stays (no delay, `QuadraticIn`), over `animation_time`, which the connector leaves at
egui's value and sets to 0 under reduced motion (`CN/src/style/mod.rs`, "style.animation_time =
0.0"); under reduced motion the fade is therefore off. The model's missing hover timing goes to
the backlog as a model gap: Breeze animates a scroll bar's hover
(`kstyle/animations/breezescrollbarengine.cpp`, KDE/breeze, listed 2026-12-02; its duration not
read); splitters were not checked. It is not measured for 0.8.2.

### G7 — The resize lines' colours

0.38 takes a window edge's and a table column line's hovered and dragged colours from
`widgets.hovered.fg_stroke` and `widgets.active.fg_stroke` (D4, D5); 0.37 took the `bg_stroke`s.
egui picks those fields in `Ui::resize_line_stroke`; the connector cannot route another value to
them without changing the text colour of every hovered or pressed widget in the same `Ui`. So
nothing is written for them; the «splitter» scope, which already writes exactly those fields for
panels, is unchanged; the `CN/mapping.toml` note that cites
"egui_extras-0.37.0/src/table.rs:891-900" is rewritten. Widget Info on the Data table and the
Overlays window states the colours and their sources: inside «list» a dragged column line takes
`list.header_label(NONE).color`, which the scope writes into `widgets.active.fg_stroke.color`
(`CN/src/mapping.md`, the `list.header_label(NONE).color` «list» row), and a hovered one fades to
`widgets.hovered.fg_stroke`, which the «list» scope leaves as the base style has it, its colour
`button.label(HOVER).color` (the same document, the `visuals.widgets.hovered.fg_stroke.color` row). Native platforms draw no such highlight on a window edge;
that is egui's own and is stated, not hidden.

### G8 — `EmbeddedView`

`EmbeddedView` paints nothing from the style itself, but it takes the keyboard focus, and the
connector rings a focused widget in the theme's focus ring (D1). So it has a themed part, and by
the standing rule it is shown.

- **(a) Show it**: on the Containers page, an `EmbeddedView` placed `.above()` (no `Shape::Clear`,
  `E38/embedded_view.rs:119-124`, `:166-169`) filling a resizable area (`egui::Resize`, as the page's `Scene` sample) under a label; the
  application provides no OS view, so the area shows the page under it. Widget Info: the view's
  contents are the application's or the platform's, egui reports where it goes
  (`PlatformOutput::embedded_views`), it takes the keyboard focus, and the ring round it is the
  theme's (its colour, width, offset and keyboard-only rule, as for any widget in no scope). A test
  tabs to it and to a base-style widget of the same page and finds the same ring round both. The ring is an unscoped widget's,
  `button.body`'s, with the base style's `widgets.active.corner_radius` (`CN/src/plugin.rs`, "a
  widget in no scope takes the base style's look, `button.body`'s"); Widget Info says so. One line in `CN/README.md`: native-theme
  themes egui round an embedded view and its focus ring, not the view.
- **(b) Except it**, as `Aligned` is ("draws nothing of its own"). False here: the ring is drawn,
  from the theme, and an exception would leave it unseen under every native theme.
- **(c) Show it over a real OS view** or a view the showcase draws. eframe 0.38 gives an
  application the window's handle and nothing more (`eframe-0.38.0/src/embedded_view.rs`,
  `EmbeddedViews`: "it implements `raw_window_handle::HasWindowHandle`"), so a real view is made
  by a platform crate (`egui_webview`, Chromium on native, outside crates.io's egui family) or by
  platform calls of the showcase's own, which are `unsafe` on every platform. The first adds a
  browser engine to the showcase's build to show what the theme does not reach, the second code
  the project does not write; a view the showcase draws itself would present its own drawing as
  an OS view. *The default `Below` placement?* Its hole on the showcase's opaque surface shows
  what the compositor leaves, which would make the captures depend on it, and eframe then
  switches the window's surface to keep its alpha (the same file: "eframe takes care of that when
  such a view is shown"), a change to the whole showcase for one sample.

**(a).** `.above()` is also the placement every platform has: `Below` "is not supported on all
platforms though, e.g. on Windows it can only be done with the wgpu dx12 backend"
(`E38/embedded_view.rs:9-10`). Its one visible cost (over an `Above` view, a popup's "shadows,
backdrops and rounded corners" cannot be shown correctly, `:7-9`) falls on an application that
puts a real view there; the showcase has none, and the Widget Info states it.

### G9 — What the showcase shows new

| Inventory row | In 0.8.2 |
|---|---|
| D1 `EmbeddedView` | **Shown** on the Containers page, with Widget Info and a focus-ring test (G8) |
| D2b the date picker's calendar | stated on the Inputs page's date picker: egui's own table under the base style (G3 (b)), with 0.38's cell margins |
| D2 the table | **Shown**: the Data and Theme Map tables now draw from the connector's `visuals.table` (G3), with a Widget Info route for each written field (a sink of its `CN/mapping.toml` row: the header fill, the header line, the column line, the resize line, the hovered and the selected row, the stripes, the cell margin); the two tables take the list's frame per call, which they lacked at 0.8.1 (G3, "The frame"); the connector's contract tests hold each field to the theme's value, and one showcase test holds what egui_extras paints to the scope's style; the Basic page's listed elements keep routes that name the call that paints them, since its painted table reads none of these fields; on kde-breeze the cell margin has no Widget Info route, as the row's padding has none there today (the four `list.row(NONE).padding` rows carry `not_on = ["kde-breeze"]`, the 0.7.2 leaf's placement, though the 0.8.0 preset states the padding): a defect of the mapping's own, older than this move, recorded in the backlog and covered here by a test of the connector; the claims that "egui has no table the theme reaches" and "`TableBuilder` paints only its stripes" (both in the Basic page's table doc) are rewritten to what remains painted per call (G3) |
| D3 the grid | stated: the Data page's grid Widget Info names `GridStyle`'s fallback to `faint_bg_color` and the 0.38 cell margins |
| D4, D5, D7 | stated on the existing Widget Info (G5, G7) |
| D6 | stated on the splitter's, the scroll bar's and the window's info. No showcase test reads a hovered resize line's or scroll bar's colour today; a held-pointer step of G11's helper is half a second, longer than `animation_time`, so whatever a test reads at a held step is read after the fade |
| D8 | stated on the Containers page and on CW's `Expander` (same look, atoms, `wrap_mode`) |
| D9, D10 | no statement of the showcase describes the old placement (searched); the two unaligned fields keep egui's new default |
| D11 | recorded here: caller values only |

### G10 — The geometry the tests measured

The Data and Theme Map tables follow 0.38's model (G3): sizes exclude margins and lines.
- Vertically: the showcase passes `row_inner_height` = the theme's row height less
  `cell_margin`'s vertical sum (the header's less its line too), never below the text's line
  box, so a row stays the theme's height (`the_data_and_theme_map_rows_are_the_themes_row_height` keeps its expected values).
  *As built:* only with every column clipped. egui_extras grows a row to an unclipped cell's
  galley, a whole number of pixels tall, so under adwaita and kde-breeze, whose line boxes are
  fractional, the Data table's rows were 22 and 24 against 21.75 and 23.6875; its first column,
  the one not clipped, is clipped since and kept no narrower than its widest text
  (`the_data_tables_first_column_keeps_its_widest_text`).
- Horizontally: the Theme Map's `Column::exact(leaf)` widths become inner widths, and its room
  ("- 3.0 * ui.spacing().item_spacing.x") becomes the room less four cells' margins and three
  column lines; `CellSides` keeps only a stated header side's excess over the row's (G3).
- `one_line_cells` keeps what is not spacing (its `wrap_mode = Extend`); its zeroed
  `item_spacing.y` and `table_cell_inset`, built on 0.37's spacing, give way to `cell_margin`.

The Basic page's painted table keeps its own geometry, lines inside the cell they close, as the
gpui and iced Basic tables draw it, and takes G3's header rule: an unstated side is the row's
padding where stated, else egui's 4 × 2, the value `table.cell_margin` then holds
(`the_basic_tables_unstated_cell_padding_is_egui_extras_own`, which asserts half
`item_spacing.x`, changes with it). The Basic table and a `TableBuilder` then differ only by the
lines' places, a line's width per column; Widget Info on the Data table says so.

A header sized to its content (no header height stated, or one too small for its title and
line) cannot hold its line as the Basic table's does: egui_extras puts the line below the
header's cells, so that header and its line are the line's width taller than the Basic table's.
A stated height with room for the line holds it. Widget Info says so.

The point an earlier draft left to the first build is settled before it: the text-centring
offset is the cell margin again (§1.6), so the centring test expects the text on its inner
rect's centre and nothing in the showcase's placement changes. The build's tests confirm it.

### G11 — The scroll area's panic

The cause is the tests' clock (§1.6): `held_at` and five tests that copy its loop break egui's
input contract by moving time backwards. It is fixed at that source, for all ten callers: one shared
helper sets each held step's time from the harness's current time (each step half a second after
the last frame) instead of restarting at 0, and `held_at` and the five loops call it. The tests
keep their assertions, and egui's debug assertion stays live.

*Report it upstream?* egui could clamp the fade-out at 1 as well, but on input that keeps the
documented contract the value cannot exceed 1 (the fade-in branch is capped at 1 and a positive
step only lowers the fade-out). An upstream issue would ask egui to tolerate a misuse; it is not
filed. *Guard the opacity in the showcase?* It would hide a wrong clock behind a right-looking
pixel, the kind of fix that masks the root cause.

### G12 — The cited egui lines

As the 0.37 move decided (its E11 (a)): no re-pointing, no conversion, no sweep. One sentence is
added where the 0.37 move put its own (next to "Target: **egui 0.37.0**" in both `lib.rs`, in
`CN/mapping.toml`'s header, in `docs/showcase-exceptions.toml`'s header): "an egui-family line
cited without a version, written from 0.7.2 to 0.8.1, is egui 0.37.0's". A statement whose
content 0.38 changes is rewritten in the unit that changes its code (G2, G3, G7, G9); a new
citation names the 0.38.0 file and a symbol, or a pinned `0.38.0` line. The gpui citation gate's
one egui line (`spinner.rs:49`) is the same text in 0.38.0.

### G13 — Documents, version, assets, lint list

- Shared with the GPUI Kit move and done once, in this move's plan (G1): the version 0.8.2
  everywhere the release script and `check_release.sh` require it, the full refresh (G1), the
  compatibility run, the asset run and the close-out. This move's own share: the CHANGELOG's
  `[0.8.2]` entry's egui lines (egui 0.38; the breaking change in one line; the table themed, with
  what a table in a «list» scope now draws by itself, egui 0.38's default striping and how an
  application leaves a part out, G3);
  `CN/README.md`'s "Verified against", `CW/README.md`'s "Built for egui", "Target: **egui
  0.38.0**" in both `lib.rs`, `docs/COMPATIBILITY.toml` by `scripts/update_compatibility.sh`;
  `ROADMAP.md` ("since v0.7.2 the connector targets egui 0.37.0", and a v0.8.2 entry);
  `.github/workflows/dependency-canary.yml`'s comment ("`egui = "0.37.0"`, takes every 0.37.x
  patch release");
  `CN/README.md`'s "**Tables:**" limit (G3), its "egui 0.37.0 cannot show everything", its
  requirement table and range sentence, the `eframe = "0.37.0"` snippets in both READMEs, and one
  new passage that a `TableBuilder` is themed inside `native_scope(Role::List, …)` (what it draws,
  the frame that stays the application's and the corner radius it sets, the inner heights, how
  to leave a part out, G3) and striped by default in
  0.38; `docs/showcase-exceptions.toml`'s `[egui]` header ("of egui 0.37.0").
- The lint list: nothing to re-audit. The egui connector has no `clippy.toml` (the workspace's
  only one is `connectors/native-theme-gpui/clippy.toml`; an earlier draft of this document
  named one here, wrongly); `scripts/check_strict_panic.sh` runs its lints on the two egui
  crates and the showcase as before. The one panic this move met is egui's debug assertion on
  input our tests made invalid (G11). Starting such a list for egui is not caused by 0.38 and is
  not part of this move.
- The backlog: the dependency entry gains the 0.8.2 line (egui and jiff taken; skrifa moves to
  0.49.0, epaint's own, and stays listed with 0.50.0 its newest); G6's model gap; two
  more gaps this move met: the model states a grid colour and an alternate fill but not
  whether a platform's tables show a grid or stripes by default (not read on any platform), and
  the mapping's `not_on` on the row's padding (G9); and egui_extras' outline that leaves the
  scroll bar outside, to re-read at the next egui (G3). *As built:* the grid and stripes gap
  was read in part already: `docs/platform-facts.md` (§2.15) has Qt's `QTableView` grid on by
  default and no row striping in Material 3, and the backlog entry says so.
- The asset run of every showcase (the stamps hash `Cargo.lock`), once, after both moves, with
  the egui showcase's captures compared with 0.8.1's: the tables, the grids, the inline code, the
  collapsing headers and the new `EmbeddedView` sample are where pixels are expected to move.

## 3. Cost and risk

- The size: G2 is mechanical and measured; G3 and G9 are the work (one connector function for
  `visuals.table`, its `mapping.toml` rows and contract entries, the showcase's two tables moved
  to the cell-margin model, the `EmbeddedView` sample, Widget Info and tests); G10 is settled by reading and confirmed
  by its tests; G11 is one shared clock helper for ten tests.
  Rough cost: three and a half to six hours of build for this move, sized from the 0.8.1
  plan's ledger (an `implement` unit took 15 to 30 minutes there, a gate 8 to 14; an earlier
  draft said two to three days, by comparison with older plans, and a later one five to eight
  hours, with a refresh and a whole gate at the start and a gate of its own for the root
  documents), before the release's shared close-out
  (compatibility run, asset run, full check, CI), which follows the GPUI Kit move.
- The date: the release is set for next week (§0). This move can be built now; the release's
  date then depends on GPUI Kit 0.13.0's release and its own build, which this document cannot
  measure.
- The risk is in G3 and G10: the table's pixels move under every theme. The connector's contract
  tests hold each written field to the theme's value; one showcase test holds what egui_extras
  paints to the scope's style; the Basic page's painted table is the reference the two tables
  are looked at beside, on the screen, before the asset run compares the captures.
- The release follows the build by about a week (GPUI Kit 0.13.0's wait), so the close-out
  begins with the release's one refresh (G1), on a tree where both moves are green: the
  released lock is then what a fresh resolve gives, a failure there is the refresh's alone,
  and an egui 0.38.1 that came out meanwhile is taken with its changelog read.

## 4. Approval

This rationale has had its checks (one `doc-review` pass, the `design` confirming check, a
re-check after the release was set, one against the connector's code, which corrected G3's row
fills, one while the specification was written, which corrected the lint list, G8's options
and several cited lines, and the review and confirming check of the three documents together,
whose main finding is G3's frame; and a check of the plan's cost, which found the refresh at
the start to be redundant with the close-out's, G1). On 2026-12-02 the maintainer asked for the specification and the plan
with it (`docs/todo_v0.8.2_egui-0.38-spec.md`, `-plan.md`); the three go to him for approval
together, and no code is written before it.

## 5. What was checked, and what was not

Checked: the upstream changes by script over both versions' sources; every hit in the workspace
by `git grep`; the build, the clippy, the tests and the gates of §1.1 in the trial; what the
«list» scope writes for a stated and an unstated hover, selection and line, read from
`CN/src/style/roles.rs` (`fn list`) and `states.rs` (`write_states_with`, `Unstated`), not run.
Not checked:
the full-mode test run, the runner legs, the minimum-Rust script, the docs builds, macOS and
Windows; the showcases were not run and nothing was captured, so the pixel effects of D2–D10 are
read from the sources, not seen; the connector's tests on skrifa 0.49.0 (it compiles); the OS readers' and user
themes' statement of `layout.widget_gap`; the monospace colour of the presets other than kde and
windows (G5 does not depend on it); the focus ring round an `EmbeddedView`, read from
`CN/src/plugin.rs` and egui's sources, not seen (G8's test is the check); what GPUI Kit 0.13.0
moves in the shared lock (not released).

*As built:* the build checked several of these. The connector's tests passed on skrifa
0.49.0; G8's test, `the_embedded_view_takes_the_themes_focus_ring`, passes under kde-breeze and
windows-11; the showcase was looked at on the screen once, the tables and the Containers page
under kde-breeze and material-3 (the plan, §2); and the egui crates' tests now run in CI on
macOS and Windows too, with every feature (`test-egui-platforms`, `66b53b2db`), where they
first failed six tests on the tests' own assumptions, fixed in `bbf914135`.

## 6. Out of scope

`egui_webview` and any OS view; new model fields (G6's gap goes to the backlog); the other outdated
dependencies (G1); GPUI Kit 0.13.0 and the gpui connector (their own rationale, §0); the iced
connector, which this move touches only through the shared lock.
