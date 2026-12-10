# v0.8.2 (egui 0.38): specification

Status: approved, written 2026-12-02 from the rationale and from two fact reports read on `main` =
`v0.8.1` (`19d7b66d6`); reviewed once that day in three parts (`doc-review`) and checked once (`design`), the
findings applied: the last took the table's outline and corners out of the connector's writes;
then, with the plan's cost check, the refresh at the start left (one refresh, in K). Approved by the maintainer on 2026-12-03. It states what the rationale decided, unit by unit; the
reasons are the rationale's. U1 to U5 built on 2026-12-03 (`v0.8.2-rc1`, `de1d764de` P1, then
`d548f188c` to `6feaebdec`) and checked against the build on 2026-12-09: a statement the build
found false is corrected in place, and what the build settled otherwise is marked *As built*.
K is not built yet.

The rationale is `docs/todo_v0.8.2_egui-0.38-rationale.md` (decisions G1 to G13; rows B1 to B9
and D1 to D11). The plan, `docs/todo_v0.8.2_egui-0.38-plan.md`, orders the units and holds their
gates, reviews and sessions. This specification covers the egui move and the release's shared step K, the close-out after
both moves, which begins with the release's one dependency refresh. GPUI Kit 0.13.0, the other move of
v0.8.2, gets its own documents when it is released (rationale §0); its units come before K and
add their share to K's lists.

**Names.** `CN`, `CW`, `SC` are `connectors/native-theme-egui`,
`connectors/native-theme-egui-widgets` and `CN/examples/showcase-egui`. `E38`, `X38`, `P38` are
the `src/` folders of egui, egui_extras and epaint 0.38.0 in Cargo's registry
(`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`); `E37`, `X37` the same at 0.37.0.
Upstream lines carry their version. Repository files are cited by path and item, never by line.
`<facts>` is `~/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/egui-0.38/` (outside
the repository): `facts/connector-facts.md` and `facts/showcase-facts.md` (the code as it is on
`main`, quoted), `report-upstream.md`, `trial/` (the trial build's report, logs and patches).
`<record>` is the plan's record folder (plan §1). "The «list» cell" is the style
`native_scope(Role::List, …)` installs (`CN/src/style/roles.rs`, `fn list`). "T2", "T3", "T10",
"T10b" are the connector's contract tests (`CN/src/contract.rs`, `CN/src/contract/t2.rs`,
`CN/src/mapping_tests.rs`); "T1" is `CN/src/tripwires.rs`,
`every_style_type_is_destructured_exhaustively`; "the source test" is `CW/src/tests.rs`,
`the_painted_widgets_are_still_needed`.

**How to read a section.** *Starts from*: the commit the unit builds on. *Files*: what the unit
changes. *Changes*: numbered; each names the file and the item, the result, and in brackets the
decision it comes from. *Done when*: the tests and commands that prove it. *Stops*: when the
unit stops and reports. *Not here*: what another unit holds.

## Part A. What holds for every unit

- The brief is the unit's section and these rules. Spawn no sub-agents; long commands in the
  foreground, one report at the end; no search of the whole file system (`find /` included),
  nothing outside the named paths; no content a hook refused written another way; `.rs` files
  changed only with the edit tools; no `unsafe`, no panic-prone code, no invented value, no code
  from LGPL sources.
- Tests: the named tests of the crate the unit changes, through `slot.sh` and `lowprio.sh` in
  the plan's work folder (the brief gives their absolute paths), and the unit's *Done when* as
  its last step. No workspace suite, no gate: the gate is the orchestrator's.
- Nothing of the trial is applied as a patch, and none of its stand-ins is written: no `code: _`,
  `grid: _`, `table: _` or `hover_highlight: _` in `CN/src/style_diff.rs`, and in T1 each of the
  four is bound and destructured (U1, change 3). `<facts>/trial/` is read for what failed and
  why, not copied from.
- A test that fails because egui's defaults or layout moved gets its decided form, never an
  edited number: an expected value is read from egui's style, from the theme or from this
  specification's model, never written as a literal.
- A decision this document does not make is a stop: report it, do not choose.
- Citations [G12]. A new egui citation names the 0.38.0 file and a symbol, or a pinned `0.38.0`
  line. An egui-family line cited without a version, or with an earlier version, is left as it
  is: never re-pointed, converted or swept. A statement whose content 0.38 changes is rewritten
  in the unit that changes its code, with a 0.38.0 citation.
- The connector's contract is rule 0 of the 0.8.0 specification (§10, "Only what is stated"): a
  value is written where the theme states it; otherwise egui's own stays. No unit writes a
  value of its own in the place of an unstated one.

## Part B. The units

### U1 — the egui move, mechanical part

**Starts from:** the plan's P1 commit: `main` (= `v0.8.1`) with the three documents. No refresh
comes before it [G1].

**Files:** `CN/Cargo.toml`, `CW/Cargo.toml`, `Cargo.lock`, `CN/src/style_diff.rs`,
`CN/src/tripwires.rs`, `CN/src/style/base.rs` (its test), `CN/mapping.toml`, `CN/src/mapping.md`
(regenerated), `CN/src/lib.rs`, `CW/src/lib.rs`, `CN/README.md`, `CW/README.md`, `SC/tests.rs`,
`CW/src/tests.rs`, `CN/src/roles.rs` (one doc), `.github/workflows/dependency-canary.yml`.

**Changes:**
1. The manifests. `CN/Cargo.toml`: `egui`, `eframe`, `egui_extras`, `egui_kittest` and
   `epaint_default_fonts` at `"0.38.0"`; `skrifa` at `"0.49.0"`, its comment naming epaint
   0.38.0's own requirement (`epaint-0.38.0/Cargo.toml:157-163`); `jiff` at `"1.0"`, its comment
   naming egui_extras 0.38.0's (`egui_extras-0.38.0/Cargo.toml:65`, `:147-155`: `jiff` "1.0" with
   `std`, `tz-system`, `js`); the `rust-version` comment naming egui 0.38.0
   (`egui-0.38.0/Cargo.toml:14`, 1.95). `CW/Cargo.toml`: the dev-dependency `egui` at `"0.38.0"`
   and the same `rust-version` comment. The comments that cite 0.37.0 files for a fact 0.38 did
   not change (`epaint_default_fonts-0.37.0/src/lib.rs`, `egui_kittest-0.37.0/src/builder.rs`)
   stay. [G1, B6, B7]
2. The lock: `cargo update -p egui` after change 1, taking the newest 0.38.x (0.38.0 on
   2026-12-02); nothing else moved by hand; `cargo metadata --locked` succeeds. The lock's
   moves are reported (crate, from, to), to be compared with the trial's
   (`<facts>/trial/lock-moves.txt`). A 0.38.x newer
   than 0.38.0 is recorded with its changelog section read (Stops). [G1, rationale §3]
3. `CN/src/style_diff.rs` and T1, the same field set in both [G2: B1 to B4]:
   - `Style`: `compact_menu_style` leaves; `hover_highlight` is walked by a new function for
     `DelayedHighlight` (`E38/style/interaction.rs:68`), emitting `hover_highlight.delay`
     (`leaf_f32`) and `hover_highlight.easing` (`leaf`).
   - `Visuals`: `code_bg_color` leaves. `code` (`CodeVisuals`, `E38/style/text_style.rs:177`)
     emits `visuals.code.bg_color`, `.stroke.width`, `.stroke.color`, `.text_color`,
     `.corner_radius`, `.margin.left|right|top|bottom`. `grid` (`GridStyle`,
     `E38/style/grid_style.rs:17`) emits `visuals.grid.striped`, `.stripe_fill`. `table`
     (`TableStyle`, `E38/style/table_style.rs:25`) emits `visuals.table.striped`, `.stripe_fill`,
     `.header_fill`, `.hovered_row_fill`, `.selected_row_fill`, `.outer_stroke.width|color`,
     `.corner_radius`, `.header_stroke.width|color`, `.row_stroke.width|color`,
     `.column_stroke.width|color`, `.resize_stroke.width|color`, `.cell_margin.left|right|top|bottom`:
     twenty paths. Each type is emitted as the file already emits it (a `Stroke` as `.width`
     and `.color`, a `Margin` as four sides, a `CornerRadius` and an `Option<Color32>` as one
     path). `resize_stroke`, the first `Option<Stroke>`, is two paths, `.width` and `.color`,
     each the `Option` of that part; the width is compared as `opt_font_id` compares its size
     (the file's rule that NaN equals NaN holds inside `Some`).
   - `striped` stays, named under the `#[expect(deprecated)]` the function already carries
     (its doc, which names `clip_rect_margin` as the deprecated field, names `striped` too); in
     T1 its pattern carries `#[expect(deprecated)]` as `clip_rect_margin`'s does. No `..`.
   - T1 binds `hover_highlight`, `code`, `grid` and `table` and destructures
     `DelayedHighlight`, `CodeVisuals`, `GridStyle` and `TableStyle` separately, as it does every
     nested type. The comments above the `Style` and the `Visuals` pattern, which count
     their fields and cite `egui/src/style.rs`, are both restated from 0.38.0 (`Style` 17
     fields, `E38/style/mod.rs`; `Visuals` 38, `E38/style/visuals.rs`); the other types'
     comments stay. T1b is untouched (its three defaults hold).
4. `CN/src/style/base.rs`, the test that asserts what the base style leaves untouched
   ("untouched: egui's own (§3.4)"): `code_bg_color` gives way to `v.code`, `v.grid`, `v.table`
   and the style's `hover_highlight`, each equal to egui's own. [G3 (b), G4, G5, G6]
5. `CN/mapping.toml`, `[unwritten]`: the rows `compact_menu_style` and `visuals.code_bg_color`
   leave. New rows, each with its reason [G2 B4, G3 to G6]:
   - `hover_highlight.delay`, `hover_highlight.easing`: no theme states a hover transition; the
     fade lasts `animation_time`, which is 0 under reduced motion.
   - `visuals.code.bg_color`, `.stroke.width`, `.stroke.color`, `.corner_radius`, `.margin.*`:
     ResolvedTheme has no inline-code look (the reason `visuals.code_bg_color` had).
   - `visuals.code.text_color`: unwritten, code takes the text's own colour; written, it would
     override every other text colour of the `Ui` (`E38/widget_text.rs:524-525`).
   - `visuals.grid.striped`: striping is the caller's (`Grid::striped`); `visuals.grid.stripe_fill`:
     unwritten it is `faint_bg_color`, which carries `list.row(NONE; alternate=true).fill`.
   - `visuals.table.striped`: native-theme has no are-tables-striped boolean; striping is the
     caller's (`TableBuilder::striped`). `visuals.table.row_stroke.width`, `.color`: the list
     states no line between body rows. `visuals.table.outer_stroke.width`, `.color` and
     `visuals.table.corner_radius`: egui_extras draws the outline round the cells and leaves
     the table's own scroll bar outside it (`X38/table.rs:698-701`, `:961-971`), so the list's
     frame is the application's, drawn per call from `list.container(NONE)`, and the
     application sets the corner radius of the corners its table touches.
   - The row `visuals.striped` stays, its reason unchanged.
   The fourteen other `visuals.table` paths get no row here: U2 declares them as sinks, and
   until then T10b fails naming exactly those fourteen (Done when).
   `CN/src/mapping.md` is regenerated (`cargo test -p native-theme-egui --lib -- --ignored
   regenerate_mapping_md`).
6. `SC/tests.rs`, `tessellated_extent`: `Primitive::Clear` has no extent, as
   `Primitive::Callback` has none. [G2 B5]
7. `SC/tests.rs`, the held-pointer clock [G11]. One helper replaces the time line of `held_at`
   and of the five loops that copy it (`a_held_pointer_hovers_and_presses_the_control_under_it`,
   `the_dialog_default_button_is_drawn_in_its_state`, `a_held_pointer_opens_the_tooltip_under_it`,
   `a_capture_is_drawn_at_rest_under_the_pointer`, `a_layout_dump_is_the_same_under_the_pointer`):
   each held step's `input.time` is the context's current time (`ctx.input(|i| i.time)`) plus one
   named constant, half a second, where today it is `f64::from(step) * 0.5`. The helper states
   in its doc that egui's input time is "Monotonically increasing" (`E38/data/input/raw_input.rs`)
   and asserts that its constant is longer than the context's `animation_time`, so a held step
   is read after every fade of 0.38's hover highlight has ended [G9 D6]. The ten tests keep
   their assertions. No guard is added round the scroll bar's opacity, and nothing is reported
   upstream.
8. The source test: the assertion on "let text_pos = available.min + vec2(ui.spacing().indent,
   0.0);" gives way to assertions on the three 0.38.0 lines that still put the title at
   `indent`: the gap ("let gap = spacing.icon_spacing;", `E38/containers/collapsing_header.rs:565`),
   the zero left margin ("margin.left = 0;", `:567`) and the spacer atom
   ("atoms.push_left(Atom::default().atom_size(vec2((spacing.indent - gap).at_least(0.0), 0.0)));",
   `:574`), with the comment restated. `CW/src/expander.rs` keeps its geometry and its citation.
   [G2 B8, G12]
9. The version statements. `CN/src/lib.rs` ("target: **egui 0.37.0**") and `CW/src/lib.rs`
   ("Target: **egui 0.37.0**"): 0.38.0, and after the existing sentence on 0.36.2 one more: "an egui-family line cited without a version,
   written from 0.7.2 to 0.8.1, is egui 0.37.0's". The same sentence in `CN/mapping.toml`'s
   header. `CN/README.md`: the Compatibility table's rows (`egui`, `eframe`, `egui_extras`,
   `egui_kittest` 0.38.0, `skrifa` 0.49.0), the caret sentence (`egui = "0.38.0"`,
   `>=0.38.0, <0.39.0`), the `eframe = "0.38.0"` snippet. `CW/README.md`: "Built for egui
   0.38.0" and its `eframe` snippet. `.github/workflows/dependency-canary.yml`: the comment that
   names the requirement and its patch range. `CN/src/roles.rs`, `Surface::Window`'s doc ("egui
   0.37.0, this crate's floor"): 0.38.0, which behaves the same
   (`E38/containers/window.rs:638-639`). The README's "Verified against" line is the
   compatibility run's and is not edited by hand. [G12, G13]

**Done when:**
- `cargo check --workspace --all-targets`; clippy `-D warnings` on `CN` and `CW`, with default
  features and with all features, with no warning.
- `cargo tree -p native-theme-egui --target all -d` lists no `skrifa`;
  `cargo +1.95.0 check -p native-theme-egui -p native-theme-egui-widgets --all-features --locked`.
- `CW`'s tests pass, with and without features.
- `CN`'s tests, with no features and with all: the failing tests are exactly
  `contract::t10b_every_style_path_is_a_sink_or_unwritten`, naming exactly the fourteen
  `visuals.table` paths of U2's table, and the showcase's four table tests of rationale §1.6
  (`the_data_and_theme_map_rows_are_the_themes_row_height`,
  `the_tables_headers_take_the_themes_header_height`,
  `the_tables_draw_a_stated_horizontal_cell_padding`, `the_tables_centre_their_text_in_its_row`).
- `scripts/check_widget_coverage.py`: `EmbeddedView` missing, alone.

**Stops:** a compile error or a failing test no change names; one of the ten held-pointer tests
fails after change 7 (its dependence on the old clock is reported, not edited round); `Easing`
or another new leaf type cannot be compared by `leaf`; a 0.38.x newer than 0.38.0 whose
changelog names the table, the grid, the style types or `EmbeddedView`.

**Not here:** every `visuals.table` sink (U2); the showcase's tables (U3); `EmbeddedView` (U4).

### U2 — the table's style in the «list» cell

**Starts from:** U1's commit.

**Files:** `CN/src/style/cells.rs`, `CN/src/mapping/build.rs`, `CN/src/style/roles.rs`,
`CN/src/contract.rs` (the style reader and the formulas), `CN/mapping.toml`,
`CN/src/mapping_tests.rs` (the verdict totals), `CN/src/mapping.rs` (one doc),
`CN/src/mapping.md` (regenerated), `SC/info.rs` and `SC/tests.rs` (change 6 only).
*As built:* also one line in `CN/src/contract/t4.rs`: T4's `predicted` counts
`visuals.table.cell_margin.*` among the `i8` margins, as it counts `spacing.menu_margin.*`.

**Changes:**
1. The source. `ListCell` (`CN/src/style/cells.rs`) gains the table's values, built in
   `CN/src/mapping/build.rs`, `cell_source`, each read from the table's variant of the list: the
   query `ListQuery::new(state).variant(ListKind { variant: ListVariant::Table, alternate })`,
   the first `ListVariant` read in `CN/src` (a query for the variant also returns what the
   theme states for every list). Each value keeps the home a note names, as the cell's other
   `Read`s do. The two fills of a state, `list.highlight(HOVER)` and `list.highlight(SELECTED)`,
   are read with `state_fill`, as the scope's own hover and selection are (the fill a rule
   states for that state). The three fills at rest, `list.header(NONE)`,
   `list.header_separator(NONE)` and `list.row(NONE; alternate=true)`, are read with `fill` /
   `fill_at`, as `alternate_row` is today: `state_fill` returns none for a query with no state.
   [G3]
2. The writes, in `fn list`, into `s.visuals.table`, after the scope's existing writes. `own`
   is egui's own style, as elsewhere in the function. [G3]

   | Field | Written | Unstated |
   |---|---|---|
   | `header_fill` | `list.header(NONE).fill` | egui's (transparent) |
   | `header_stroke` | colour: `list.header_separator(NONE).fill` where stated, else `list.grid_color`; width: `separator.thickness` | — (a resolved theme always holds the grid colour and the thickness) |
   | `column_stroke` | `list.grid_color` at `separator.thickness` | — |
   | `resize_stroke` | `Some` of the same stroke as `column_stroke` | — |
   | `row_stroke` | never | egui's (none) |
   | `hovered_row_fill` | `Some(list.highlight(HOVER).fill)` | `None` |
   | `selected_row_fill` | `Some(list.highlight(SELECTED).fill)` | `None` |
   | `stripe_fill` | `Some(list.row(NONE; alternate=true).fill)` | `None` |
   | `cell_margin` | `margin_of(paths, own.visuals.table.cell_margin, sides, notes)` with `list.row(NONE).padding`'s `Sides` (`CN/src/style/base.rs`, `margin_of`, as `menu_margin` is written: a stated side rounded and saturated to egui's `i8` and noted where it was not finite or was saturated; an unstated side egui's own) | per side, egui's |
   | `outer_stroke`, `corner_radius` | never (U1's `[unwritten]` rows give the reason) | egui's (none, 0) |
   | `striped` | never | egui's (true) |

   A fill is written as given (`Layer::AsGiven`, as the row highlight is). A length passes the
   function's existing length and note helpers (`set_length`, `stroke`). Nothing is
   written into the base style or another role's cell. The disabled variant is the normal
   cell's clone (`CN/src/style/variants.rs`, `disabled_cell`) and needs no change. No bundled
   preset states a fractional row padding (kde-breeze 3 and 7, adwaita 2, windows-11 0, 12 and
   16, material-3 16, macOS 4), so the rounding moves none of them.
3. `CN/mapping.toml`: the sinks, each `scope = "list"`, added after the row's existing sinks.
   Six rows pass from `derived` with `tested_by = "T18(a)"` to `scoped` with sinks (T2 refuses
   a `tested_by` row whose splice moves a field). The rows of `list.container(NONE)` do not
   change: the frame stays per call. [G3]

   | Row (home) | New sink | `when` |
   |---|---|---|
   | `list.header(NONE).fill` (derived → scoped) | `visuals.table.header_fill` | |
   | `list.header_separator(NONE).fill` (derived → scoped) | `visuals.table.header_stroke.color` | |
   | `list.grid_color` | `visuals.table.column_stroke.color`, `visuals.table.resize_stroke.color` | |
   | `list.grid_color` | `visuals.table.header_stroke.color` | the theme states no `list.header_separator(NONE).fill` |
   | `separator.thickness` | `visuals.table.header_stroke.width`, `visuals.table.column_stroke.width`, `visuals.table.resize_stroke.width` | |
   | `list.highlight(HOVER).fill` | `visuals.table.hovered_row_fill` | |
   | `list.highlight(SELECTED).fill` | `visuals.table.selected_row_fill` | |
   | `list.row(NONE; alternate=true).fill` | `visuals.table.stripe_fill` | |
   | `list.row(NONE).padding.top|right|bottom|left` (derived → scoped, four rows) | `visuals.table.cell_margin.top|right|bottom|left` | |

   The rows keep their `leaf`, `only_on` and `not_on`. Notes rewritten in the same rows, with
   0.38.0 citations [G7, G12]: `list.header_separator(NONE).fill` (the note that cites
   "egui_extras-0.37.0/src/table.rs:891-900"): the line under the header is the table's
   `header_stroke`; the column line's share over the header cannot take this colour, since
   egui_extras draws one `column_stroke` through header and body (`X38/layout.rs:300-304`), and
   the showcase draws it per call on the Basic table. `list.highlight(HOVER).stroke.color`: the
   note's sentence on `TableBuilder` restated from 0.38.0 (a row's fill, no stroke,
   `X38/layout.rs:281-298`). The notes of `list.header(HOVER).fill` and `list.header(PRESSED).fill`
   state a fact 0.38 did not change (`X38/table.rs:567`, "hovered: false") and stay.
4. The contract's machinery follows the sinks. The style reader reads every new path ("A path
   this reader lacks fails the test naming it; extend the reader, never skip the row"). T10's
   `converted` already gives an `Option` field `Some` of a stated colour and leaves an unstated
   one as inherited, and rounds a margin's side, so the three `Option` fills and `cell_margin`
   need no formula; a formula is added only where a sink's value is not its leaf's alone
   (`header_stroke.color`, which has two leaves). T10 and its
   formulas read a home as they do today (`at_home`, the plain query), the cell reads the
   table's variant: under the bundled presets the two agree for every home of change 3 (the
   only table rule of any preset, kde-breeze's, states the highlight's corners and margin,
   which reach no sink). T2's rules hold as they are (a splice moves only declared sinks, and
   each sink moves under one splice at least; a `probe` where no bundled preset pair tells a
   leaf apart). `verdict_totals_match_the_specification`: six rows of the group that holds
   the list's rows pass from derived to scoped (that group's array; the totals become
   `753 | 52 | 323 | 204 | 174`). `HOMES` and `MODEL_ONLY` do not change (no home is added).
   `CN/src/mapping.md` is regenerated. [G3]
5. One test beside the role's tests, for what T10 skips: under every bundled preset and both
   schemes, the «list» cell's `visuals.table.cell_margin` is egui's own margin with each side
   the table variant's `list.row(NONE).padding` states laid over it, rounded as `to_margin`
   rounds (`CN/src/convert.rs`). T10 leaves kde-breeze out of the four padding rows
   (`not_on = ["kde-breeze"]`), the preset with the largest sides. That nothing is written
   outside the «list» cells, and that the disabled «list» cell equals the normal one, is
   T10c's and T2's already. [G3]
   *As built:* the test is `the_list_cells_table_margin_is_the_table_rows_padding`
   (`CN/src/style/roles.rs`). The review of U2 and U3 added a second,
   `the_list_cells_table_is_read_with_the_tables_query`: kde-breeze patched with rules for the
   table alone, each stating another fill and another top and bottom padding, which the cell
   must take, so that no test can pass with the plain list's query (`60c116733`).
6. What the changed rows state elsewhere, in this unit so that no statement is false between
   commits:
   - `CN/src/mapping.rs`, `list_header_height`'s doc ("for `TableBuilder::header(height, ..)`"):
     in 0.38 that height is an inner height (`X38/table.rs:252-254`), so the caller passes the
     theme's height less the scope's `visuals.table.cell_margin` top and bottom and less
     `header_stroke.width`, never below the title's line. The function and its value do not
     change. [G3, G10]
   - `SC/info.rs`, `PER_CALL_ROUTES`: an entry wherever `listed_how` would otherwise name a
     `visuals.table` sink for a listed element of the Basic page (`docs/showcase-elements.toml`,
     `basic.list.*` and `basic.table.*`), naming the call in `SC/pages/basic.rs` that paints it:
     the Basic page uses no `TableBuilder`, so its Widget Info names no field a table reads.
     `SC/tests.rs`, `the_list_and_table_frame_routes_name_the_call_that_paints_them`, extended
     (or a test beside it): no listed Basic element's route names `visuals.table`. [G3, G9]
     *As built:* a test beside it, `no_basic_route_names_the_table_style`. From U3 on the
     Basic page reads one field of the scope's table style, `cell_margin`, for a side the theme
     leaves unstated (`SC/pages/basic.rs`, `cell_margin`), and its routes name that call; U2's
     two header routes that said "not drawn" (`TABLE_HEADER_HEIGHT`, `TABLE_HEADER_SIDE`) were
     made false by U3's change 2 and rewritten in U3.

**Done when:** `CN`'s library tests pass, with no features and with all (T2, T3, T10, T10b,
T10c, the totals, `mapping_doc::mapping_md_is_current`, change 5's test); clippy `-D warnings`
on `CN` with all features and all targets, with no warning; the showcase compiles and change
6's route test passes. The showcase's other tests are run and their
failures recorded by name: from this commit its two egui_extras tables take the «list» cell's
table style while they are still laid out for 0.37, until U3. A failing test must be one that
opens the Data or the Theme Map page; every one of them is green at U3's gate.

**Stops:** T2 or T10 cannot express a sink of change 3 with a `when`, a `probe` or a formula; a
bundled preset states a table-only value (a fill, a padding) for a home of
change 3, so the cell and the home's plain query differ; a value of change 2 that the existing
helpers cannot convert; a Widget Info test fails on the routes' new text (a row that names its
first sink "(+n more)") for a cause change 6 does not cover.

**Not here:** the showcase's tables (U3); `CN/README.md` (U4).

### U3 — the showcase's tables

**Starts from:** U2's commit.

**Files:** `SC/pages/data.rs`, `SC/pages/theme_map.rs`, `SC/pages/basic.rs`, `SC/tests.rs`,
`docs/showcase-exceptions.toml` (only if change 9 finds a reason). *As built:* also `SC/info.rs`,
for the two header routes change 2 made false (U2, change 6).

The model, from egui_extras 0.38.0 [G10]: a table's header height, row heights and column
widths are inner sizes; each cell's outer rect is its inner rect plus the «list» cell's
`visuals.table.cell_margin`; lines lie between outer rects and take their width as space
(`X38/table.rs:246-262`); the «list» cell leaves `outer_stroke` at egui's none, so the table
has no inset of its own; it lies inside its frame's stroke (change 4), so the container the
showcase records is the frame's rect and the table's header begins the frame's stroke width
below its top. "The
margin" below is `ui.visuals().table.cell_margin` read in the table's «list» scope; it is the
theme's row padding where stated and egui's own where not, so no showcase code names a number.
Worked through for a margin of 7 across and 3 down, a header line of 1 and stated heights H
and R: `TableBuilder` is given H − 7 for the header and R − 6 for a row; the rows are R apart;
the header's centre and the first row's are (H − 1)/2 + 1 + R/2 apart; the Theme Map's room is
the available width less the scroll bar, 4 × 14 and 3 × 1.

**Changes:**
1. `SC/pages/basic.rs`: `table_cell_inset` leaves; what it gave (egui_extras' own space on a
   side the theme leaves unstated) is the margin's side. `row_metrics` takes the four sides in
   place of its `own` pair for a table (the Basic list keeps passing the button padding); the
   entry `table_cell_inset` leaves `ALLOWED_STYLE_LITERALS` (`SC/tests.rs`). This moves the
   Basic page's painted table too, where a theme leaves a padding side unstated (material-3's
   top and bottom): it shows what an egui_extras table shows there, as before. [G10]
2. `CellSides`: a body side is the margin's side; a header side is the stated
   `list.header(NONE).padding` side where the theme states one, else the body's. For an
   egui_extras table, `cell` adds, in a header cell only, the excess of a stated header side
   over the margin's side on that side, and nothing where the header side is not larger;
   `inside` is that excess summed (zero for a body cell). `lay_out` and the fields `spacing`
   and `stated` leave with their use (egui_extras 0.38 lays its cells with no spacing of the
   `Ui`'s, `X38/layout.rs:172-180`). The Basic page's painted table reads the whole sides, as
   today. A stated header side smaller than the margin's cannot be drawn in an egui_extras
   table: the cell shows the margin's side and a note on the table says so for that theme
   (change 8). No bundled preset states a header padding. [G3, G10]
3. `TableRows::of`. With an installed theme the header's and a body row's heights are
   `row_metrics`' as today, the header's with the table's `header_stroke.width` as its `rule`.
   What `TableBuilder` is given is the inner height, never below the row's line box
   (`body_line`, `header_line`): for a row its height less the margin's top and bottom; for the
   header its height less the margin's top and bottom and less the line's width. So a stated
   header height with room for its line holds the line, as the Basic table's does; a header
   sized to its content (no height stated, or one too small) is its content's height and the
   line lies below it, the line's width taller than the Basic table's, whose line is drawn
   inside the cell. Without an installed theme, egui's own rows as today. `one_line_cells`
   keeps `wrap_mode = Extend` and no longer changes `item_spacing`. [G10]
4. The two tables. Both take the list's frame per call, which they lacked: `list_frame` of the
   table's variant (`SC/pages/basic.rs`: the container's fill, stroke and corners where the
   theme states them), inside the `scoped_container`'s closure as on the Basic page, round the
   whole table with its scroll bars; for the Theme Map round its horizontal `ScrollArea`. Each
   table's scope sets `visuals.table.corner_radius` per call to `list_frame`'s inner radius on
   the corners its cells touch: all four where no scroll bar of the table takes room (the Data
   table, which does not scroll by itself; a table whose bar floats,
   `spacing.scroll.allocated_width()` zero), the two left ones where its bar takes room (the
   Theme Map under kde-breeze, windows-11 and material-3). egui_extras then rounds the header's
   fill and the last row's inside the frame (`X38/layout.rs:264-272`). Data: its rows are added
   with `body.rows(inner, ROWS.len(), …)` and `row.index()` in place of the loop of `body.row`,
   since egui never rounds a row added with `row` (`E38/style/table_style.rs:62-66`). Theme
   Map: `widest` and `title_width` give inner widths; `room` is the available width less the
   scroll bar's, less four cells' horizontal margins and three `column_stroke` widths. While
   the Theme Map's rows or columns overrun their view, the frame's bottom margin is its inner
   radius rounded up and the table's bottom corners are square, so its view ends where the
   frame's bottom arcs begin; the Basic page's list ends its bar's track where the bar's outer
   side meets the arcs (`ScrollArea::scroll_bar_rect`). [G3, G10]
   *As built, 2026-12-03:* the sentence first said that the groove at the frame's right corners
   is treated as the Basic page's framed list treats it; both covered the arcs.
   *As built:* three more. The Data table's first column is clipped, and never narrower than
   its widest text (`Column::auto().resizable(true).clip(true).at_least(..)`, from
   `TableRows::widest`): unclipped, egui_extras grew a row to the label's galley, a whole
   number of pixels tall, so adwaita's and kde-breeze's rows were 22 and 24 against 21.75 and
   23.6875 (U3's stop A, the orchestrator's decision; test
   `the_data_tables_first_column_keeps_its_widest_text`). The Theme Map's right corners are
   also rounded where its bar would take room but is not shown, since the rows did not overrun
   their view in the frame before (the review of U2 and U3: a bar not shown takes no room;
   test `the_theme_maps_right_corners_are_the_frames_where_no_bar_is_shown`). And the Theme
   Map's frame sets `spacing.scroll.fade.strength` to 0, as the Basic list does: egui's scroll
   fade greyed its last rows' text (the look at the screen; `70fa5ff00`, test
   `the_theme_map_paints_no_fade_over_its_rows`).
5. `SC/tests.rs`, the five table tests re-derived from the model, not from the trial's
   figures: the egui_extras tables' unstated side is the margin's side (where it was half
   `item_spacing`); a row's pitch is the theme's row height; the header's outer height and its
   line together are the larger of the theme's header height and the header's content with its
   margins and the line (change 3); the distance between the header's centre and the first
   row's follows from the two inner rects' centres;
   `the_tables_draw_a_stated_horizontal_cell_padding` keeps the Basic table's expectation and,
   for the egui_extras tables, expects the patched row sides as the cells' margin and the
   patched header sides by change 2's rule (its patch states a header side smaller than the
   row's on one side: there the row's shows);
   `the_basic_tables_unstated_cell_padding_is_egui_extras_own` expects the margin's side;
   `the_tables_centre_their_text_in_its_row`, which takes a table's top from its container's
   record, starts the header the frame's stroke width below it and expects the text's centre on
   its inner rect's centre, which is the row's centre where the margin's top and bottom are equal (every bundled
   preset's). The trial's offsets there (2 px in a header, 6 px in the first row) are the
   margin again, a row 4 px taller than the height the test assumed, and not a change in how
   egui places text.
6. One new test, `the_egui_extras_tables_are_painted_from_the_scopes_table_style`: under
   kde-breeze, windows-11 and macos-monterey, light, on the Data and the Theme Map page, the
   shapes egui_extras paints are the scope's `visuals.table`: the header's fill
   (`header_fill`), the line under it (`header_stroke`), the Theme Map's three column lines
   (`column_stroke`) and the Data table's resize line at rest (`resize_stroke`: its first
   column is resizable), the first body row's stripe (`Visuals::table_stripe_fill`), and on
   the Data table the selected row (`Visuals::table_selected_row_fill`) and the row under the
   pointer (`Visuals::table_hovered_row_fill`). Each expected value is read from the scope's
   style, not from the theme: that the style holds the theme's value is T10's and U2's change
   5. And the frame: round each table the stroke and corners `list_frame` gives, with the
   table's vertical scroll bar inside it where the Theme Map's bar takes room; the header's
   fill is rounded by the frame's inner radius at the corners change 4 names, and so is the
   last row's on the Data table, which the test selects first, since at rest that row has no
   fill (its stripes fall on the first and third rows and the page selects the second).
   `the_basic_list_and_table_fills_keep_inside_the_frames_corners` is the precedent: it reads
   the painted rectangles' corners and gives the Basic table's last row a fill the same way.
   The test fails if no preset of the three states a written field or rounded corners.
7. The order inside the unit: changes 1 to 4, then change 6's test and the five tests of
   change 5 are run, before the notes and doc comments are written, so that a result the model
   does not explain stops the unit early (Stops).
8. Notes on the samples (`Registry::note_last`), each a sentence with its source [G3, G7, G9]:
   - The Data table: what egui_extras' table cannot draw from the theme: the header's title
     colour (drawn per call here) and a header section's hovered and pressed fill (not drawn
     here: the Data page draws none; *as built*, the section first said "drawn per call here"
     of both), the column
     line's share over the header in the header separator's colour, a pressed row's fill, a
     hovered row's outline, a hovered selected row's own fill, a highlight's stated margin and
     corners, an unfocused view's selection, and the list's frame (egui_extras' own outline
     leaves the table's scroll bar outside it, so the frame is drawn per call, and the table's
     corner radius set per call from it). The line under the header lies in a gap the row
     fills do not cover (`E38/style/table_style.rs:71-73`), so a translucent header separator
     (kde-breeze's) is composited over what is behind the table. And the resize line: at rest `resize_stroke`; under the pointer it fades
     to `widgets.hovered.fg_stroke` (the base style's, its colour `button.label(HOVER).color`),
     dragged it is `widgets.active.fg_stroke`, which the «list» scope letters in
     `list.header_label(NONE).color` (`E38/ui.rs:1052-1062`).
   - The Data table against the Basic table: the lines lie between the cells and take their
     width as space, where the Basic table draws them inside the cell they close; a header
     sized to its content is the line's width taller (change 3).
   - The Theme Map table: a scrolled table ends its view where the frame's bottom arcs begin:
     egui clips a scroll area to a rectangle, rounds the header's and the last row's fills only
     (`E38/style/table_style.rs:62-66`), and `TableBuilder` has no `scroll_bar_rect`. (*As
     built, 2026-12-03:* the note first said that a row cut by the view's edge keeps square
     corners inside the frame, where it covered the frame's arc.)
   - Where a theme states it: a header side that shows the row's (change 2).
     *As built:* after the review of U2 and U3, also where a theme states no header height and
     a header's top and bottom padding smaller, together, than the row's: that header shows the
     row's too (`HEADER_LOW_NOTE` beside `HEADER_SIDE_NOTE`, `TableRows::header_notes`; test
     `the_tables_say_where_a_header_is_taller_than_its_padding`).
9. `docs/showcase-exceptions.toml`: a parity reason that names egui_extras' old inset (half
   `item_spacing`) as a table side is restated from the margin; searched, and none found is
   recorded.
10. The doc comments of the changed helpers and tests (`TableRows`, `one_line_cells`,
    `centred_cells`, `CellSides`, the Basic page's `fn table` with "egui has no table the theme
    reaches" and "`TableBuilder` paints only its stripes", the Theme Map's width comment, the
    five tests) are restated from the model with 0.38.0 citations; their 0.37.0 citations for
    facts that did not change stay. [G9, G12]

**Done when:** `SC`'s tests pass (the five table tests and change 6's among them); `CN`'s
library tests still pass; `scripts/check_showcase_parity.py --check-list`.

**Stops:** a table test fails for a cause the model does not explain; a stated preset value (not a patched one) meets change
2's "cannot be drawn"; a test that reads the Data table's rows finds fewer because
`TableBody::rows` lays out only the rows in view.
*As built:* the first stop was met twice, both settled by the orchestrator without a change
to G3 or G10 (the row height can be given). Stop A: the Data rows taller than the theme's under
adwaita and kde-breeze, settled by clipping the first column (change 4's note). Stop B:
`a_narrow_colour_cell_is_cut_short_and_whole_on_hover` counted tooltips with the pointer still
on the Theme Map, where with the new row heights the cut cell lay under it, its tooltip
already open; the test now moves the pointer away before its first count. With no features it
had also failed at U2, likely for the taller rows (reproduced with rows made taller, not rerun
on U2's code).

**Not here:** the Basic page's painted table keeps its painting and its lines' places; the
README's passage on tables and the `Overlays` window's note are U4's.

### U4 — `EmbeddedView`, the remaining statements, the two crates' documents

**Starts from:** U3's commit.

**Files:** `SC/pages/containers.rs`, `SC/pages/data.rs`, `SC/pages/inputs.rs`,
`SC/pages/text.rs`, `SC/pages/overlays.rs`, `SC/chrome.rs`, `SC/tests.rs`, `CW/src/expander.rs`
(its doc), `CN/README.md`, `docs/showcase-exceptions.toml` (the `[egui]` header).

**Changes:**
1. `SC/pages/containers.rs`, among "Containers with no counterpart (the base style)": an
   `egui::EmbeddedView::new(id).above()`, recorded with `demo::base`, filling an
   `egui::Resize` area with its own `id_salt` inside a `demo::contained`, as the page's `Scene`
   sample fills its area, under a label. No `.size(` call: the view takes the area's size
   (`E38/embedded_view.rs:184`), and `the_showcase_hardcodes_no_style_values` allows no size
   literal. No `Shape::Clear` is painted (`E38/embedded_view.rs:119-124`, `:166-169`), the
   showcase makes no OS view, and nothing reads `PlatformOutput::embedded_views`. Notes: the
   view's contents are the application's or the platform's, egui reports where it goes; it
   takes the keyboard focus, and the ring round it is the theme's, `button.body`'s as for any
   widget in no scope, its corners the ring's own where the theme states them, else the base
   style's `widgets.active.corner_radius` grown by the ring's offset (`CN/src/plugin.rs`,
   `paint_focus_ring`); a view placed above cannot show a popup's shadow, backdrop and rounded
   corners over it (`E38/embedded_view.rs:7-9`). [G8]
2. `SC/tests.rs`, `the_embedded_view_takes_the_themes_focus_ring`: on the Containers page under
   kde-breeze and windows-11 (whose ring states an inner line), light. Tab is pressed
   (`key_press`) until the view's id has the focus, and likewise until the page's base-style
   drag source (`ui.dnd_drag_source`) has it; the loop ends without it when the focused id
   repeats (Stops). Round each a ring is painted: a `Shape::Rect` at the widget's rect grown
   by the ring's offset, and where the ring states an inner line a second stroke on the same
   rect, drawn inside (`CN/src/plugin.rs`, `paint_focus_ring`). The view's ring has the drag
   source's pens and offset, and its corners are change 1's. [G8]
3. Notes on existing samples, each with its 0.38.0 source [G4, G5, G6, G7, G9]:
   - The Data page's grids: the stripes are `visuals.grid.stripe_fill`, which the connector
     leaves unwritten, so `faint_bg_color` (`E38/style/visuals.rs:218-220`), the list's
     alternate fill where stated; a cell is padded by half `item_spacing`
     (`E38/grid.rs:23`, `:514-515`, `cell_margin_from_spacing`).
   - The Text page's `ui.code`: the box (fill, corners, margin, outline) is egui's
     `visuals.code`, which no theme value reaches; the text keeps its own colour.
   - The Overlays page's resizable window: a hovered edge fades to `widgets.hovered.fg_stroke`,
     a dragged one is `widgets.active.fg_stroke` (`E38/ui.rs:1052-1062`); a native window draws
     no such highlight.
   - The side panel's splitter (`SC/chrome.rs`), a scroll bar sample and the same window: the
     highlight fades in over `animation_time` (`E38/ui.rs:977`, `Ui::delayed_highlight`), and
     is immediate under reduced motion, where the connector sets `animation_time` to 0.
   - The Containers page's expanders: laid out from atoms in 0.38, the same frame, icon and
     title position (`E38/containers/collapsing_header.rs:560-603`); a title too long for its
     header is cut with an ellipsis where the caller asks for `wrap_mode(Truncate)`.
     `CW/src/expander.rs`: one doc sentence that the stock header it restates is atom-built in
     0.38 with the same geometry, checked by the source test.
   - The Inputs page's `DatePickerButton`: its calendar is an egui_extras table in the base
     style (`X38/datepicker/popup.rs:286-290`), so egui's own table style with 0.38's cell
     margins; the list's table style does not reach it.
4. `docs/showcase-exceptions.toml`, the `[egui]` header: "of egui 0.38.0" and the sentence of
   U1's change 9. The `Aligned` entry stays (its cited line is versioned). [G12, G13]
5. `CN/README.md` [G3, G8, G13]: the "**Tables:**" limit rewritten into a passage: inside
   `native_scope(Role::List, …)` a `TableBuilder` (and an `egui_table` table, which reads the
   same style) draws the header's fill, the line under it, the column lines and the row's
   padding from the theme; the heights given to `TableBuilder` are inner
   heights in 0.38, so a row of the theme's height is that height less the margin's top and
   bottom (`list_header_height`'s doc, U2); the list's frame stays the application's: one `Frame` round the
   table with `list.container(NONE)`'s fill, stroke and corners (`stroke_width_of`,
   `stroke_color_of`, `radius_of`), which encloses the table's scroll bar, and `visuals.table.corner_radius` set to the
   frame's inner radius on the corners the table's cells touch (all four, or the left two where
   its scroll bar takes room), with the rows added through `TableBody::rows` (egui_extras' own outline is not
   written: it leaves the scroll bar outside, `X38/table.rs:698-701`, `:961-971`); a part
   is left out by setting that field of `ui.visuals_mut().table` inside the scope; tables are
   striped by default in 0.38 (`TableBuilder::striped(false)` turns it off); the date picker's
   calendar keeps egui's look; then the limits of U3's first note and the band below a
   scrolled table (as built, 2026-12-03; first the scrolled-edge corners). "egui 0.38.0 cannot show everything a platform theme states". One line: around an
   `EmbeddedView` native-theme themes egui and the view's focus ring, not the view.

**Done when:** `SC`'s tests (change 2's among them); `scripts/check_widget_coverage.py` green
(egui 38 discovered, 37 shown, `Aligned` excepted) with its self-test; `CN`'s and `CW`'s library
and doc tests; `scripts/check_readme_versions.py`.

**Stops:** the view does not take the focus by Tab before the focused id repeats, or no ring is
painted round it (G8's premise); the coverage gate does not count the sample as shown.

**Not here:** `CHANGELOG.md`, `ROADMAP.md` and the backlog (U5).

### U5 — the root documents

**Starts from:** U3's commit. Its files are none of U4's, so it is written while U4 is built
and gated with it (the plan); if U4 stops on G8's premise, the *Added* line below is corrected
with U4's outcome.

**Files:** `CHANGELOG.md`, `ROADMAP.md`, `docs/todo.md`. No code, no cargo.

**Changes:**
1. `CHANGELOG.md`: an `[Unreleased]` heading above `[0.8.1]` (there is none; the release's
   version commit turns it into `[0.8.2]`), with the egui lines in 0.8.1's form. *Changed*:
   (**breaking**) `native-theme-egui` and `native-theme-egui-widgets` require egui 0.38.0, with
   `skrifa` 0.49.0; an application on egui 0.37 stays on `native-theme-egui = "=0.8.1"`. A
   table in a «list» scope is themed (what it draws by itself, the inner heights, the frame
   that stays the application's, how a part is left out), and egui 0.38 stripes tables by
   default. The showcase's Data and Theme Map tables draw
   from the connector's table style. *Added*: the showcase's `EmbeddedView` sample. No
   migration section. [G1, G3, G13] *As built:* the corner fix (`ed9f24b0d`) added one more
   *Changed* line: the Basic list's scroll bar and the Theme Map's scrolled table no longer
   cover the corners of their rounded frames.
2. `ROADMAP.md`: "since v0.8.2 the connector targets egui 0.38.0" where it names 0.37.0 as the
   target, and the egui paragraph of a v0.8.2 entry (the GPUI Kit move adds its own). [G13]
3. `docs/todo.md`: the dependency entry gains the 0.8.2 line (egui and jiff taken; skrifa at
   0.49.0, epaint's own, still listed with 0.50.0 its newest; windows, windows-version, notify,
   ashpd, fontdb as they were). A new entry, the model's missing hover timing: Breeze animates a
   scroll bar's hover (`kstyle/animations/breezescrollbarengine.cpp`, KDE/breeze; its duration
   not read), no preset states a hover transition, egui 0.38's `Style::hover_highlight` is the
   route once one does; splitters not checked. Three more entries from this move: the model
   states a grid colour and an alternate fill but not whether a platform's tables show a grid
   or stripes by default (not read on any platform); the four `list.row(NONE).padding` rows of
   `CN/mapping.toml` carry `not_on = ["kde-breeze"]`, the 0.7.2 leaf's placement, while the
   0.8.0 kde-breeze preset states that padding, so Widget Info and T10 skip it there;
   egui_extras 0.38's table outline leaves the table's scroll bar outside it, to re-read at the
   next egui. [G3, G6, G9, G13]
   *As built:* "not read on any platform" was false in part: `docs/platform-facts.md` (§2.15)
   already holds that Qt's `QTableView` shows its grid by default and that Material 3 has no
   row striping, so the entry names those two and leaves the rest to gather. The look and the
   corner fix added two entries: a scrolled table in a rounded frame needs a band below it
   (egui_extras has no `scroll_bar_rect` and rounds no cut row; upstream), and material-3's list
   frame, whose outline and radius in the preset disagree with platform-facts (§2.15).

**Done when:** `scripts/check_todo_citations.py` and its self-test.

### K — the close-out (the release's, done once after both moves)

This move's share of it; the order is 0.8.1's Part 6. The GPUI Kit move's plan adds its own
share to the same steps. [G13]
1. The dependency refresh, the release's one [G1]: `cargo update`, the whole lock. What moved
   is recorded in `<record>` (crate, from, to) and read: a moved crate that declares a minimum
   Rust above a crate's own (1.88 for native-theme, native-theme-build and native-theme-iced;
   1.95 for the two egui crates; 1.100 for native-theme-gpui) is held back with `--precise` and
   recorded; a newer egui 0.38.x is taken with its changelog read against the units above. No
   requirement in any manifest changes here (windows, windows-version, notify, ashpd, fontdb
   stay in the backlog). The step cache's list of reviewed registry build code
   (`CACHE_REVIEWED_REGISTRY_CODE` in `scripts/check_release.sh`) is brought up to every build
   script and procedural macro that moved or came in since 0.8.1, the egui move's among them,
   each compared with the version reviewed before, as 0.8.1's refresh did (until then
   `--commit` runs a step that reaches an unlisted one instead of skipping it, and fails
   nothing). `cargo audit` on the new lock. Then `scripts/check_release.sh --commit` and, since
   `--commit` skips them, the gpui connector's GPUI Fast legs (`cargo nextest run -p
   native-theme-gpui --features gpui-fast,native,watch --all-targets`), green before anything
   below runs. A red gate with the code unchanged, whose cause cannot be held back, is a stop.
2. The version commit, the plan's V (0.8.2 in every place `scripts/check_release.sh` and
   `scripts/publish_release.sh` require) and the CHANGELOG heading.
3. The documents (rationale, specification, plan) checked against what was built, with
   *As built* notes, and moved to `docs/archive/`.
4. The compatibility run (`scripts/update_compatibility.sh`), which rewrites
   `docs/COMPATIBILITY.toml` and the READMEs' "Verified against" lines.
5. The asset run of the three showcases, once, in the maintainer's capture window, and the full
   check before and after it. The egui captures are compared with 0.8.1's: the Data and Theme
   Map tables with their new frames, the Basic page's table (its header's sides under every
   preset, and its rows where a theme leaves a padding side unstated: U3, changes 1 and 2), the
   grids, the inline code, the collapsing headers and the new `EmbeddedView` sample are
   where pixels are expected to move; a difference elsewhere is root-caused before the assets
   are kept. Parity is rest-only, with new keys added by hand in `--merge`'s form.
   *As built:* the corner fix (`ed9f24b0d`) moves the Basic list's scroll bar under material-3
   too, which ends where it would cross the frame's arcs: `material-3:basic.list.scrollbar.y`
   and `.thumb.y` move from 485.0 to 487.51 (read from the code, no dumps compared) and have no
   exception yet, and the `.h` keys' reasons do not name this cause: to be added by hand from
   the asset run's dumps. The Theme Map, scrolled, now ends its view a band above its frame's
   bottom.
   *As built (the asset run, 2026-12-10):* the first run stopped at the parity step on
   `material-3:basic.list.scrollbar.y` alone (gpui 1, egui 3.51; `.thumb.y` did not differ):
   the track ends 11 - sqrt(4 x 18) = 2.51 in (the inside's radius 12 - 1, the bar's outer side
   (12 - 4) / 2 in). Its exception was added by hand (`37dd771d9`) and the second run passed.
   Beside the places above, the comparison with 0.8.1's captures found the window title's
   version, the spinner's phase, the caret's blink and, on Windows, the window's one-pixel edge in all three
   showcases, and one egui move no unit made: the Typography sample's link underline is a pixel
   higher on windows-11. epaint 0.38.0 draws an underline at the bottom of the glyph's font box
   (`text_layout.rs`, `tessellate_row`: `glyph.font_rect().bottom()`), 0.37.0 at the bottom of
   its line box (`logical_rect().bottom()`), so it rises where the theme's line box is taller
   than the font's; on the Linux presets it falls on the same pixel.
6. The trial branch `trial/egui-0.38` deleted; `~/.claude/scripts/sweep-target.sh`.

## Recorded, nothing to build

- `GridStyle`, `visuals.code` and `hover_highlight` are not written (G4, G5, G6): their
  `[unwritten]` rows (U1) and notes (U4) are all there is.
- The resize lines' hovered and dragged colours cannot be routed (G7): notes only.
- `visuals.table.outer_stroke` and `corner_radius` are not written by the connector (G3, "The
  frame"): their `[unwritten]` rows (U1); the showcase sets the corner radius per call (U3).
- No lint list: the egui connector has no `clippy.toml` (G13).
- D9, D10, D11: no statement of the showcase describes the old text placement; the two
  single-line fields without `.align` (the command palette's query in `SC/chrome.rs`,
  `ui.text_edit_singleline` on the Inputs page) keep egui's new default.
- No upstream report for the fade-out's missing upper clamp (G11).
- No public function is added to or removed from `CN` or `CW`, so
  `scripts/check_connector_parity.py` has nothing new to compare.

## Where each decision is built

| Decision | Unit |
|---|---|
| G1 (target, jiff, skrifa; the one refresh) | U1; K, step 1 |
| G2 (B1 to B9) | U1 |
| G3 (the table's style, where and what) | U2 (the cell, the contract), U3 (the showcase), U4 (the README), U5 (the CHANGELOG) |
| G4, G5, G6 (grid, code, fade: unwritten) | U1 (rows), U4 (notes), U5 (the backlog's gap) |
| G7 (resize lines) | U2 (the mapping note), U3 and U4 (notes) |
| G8 (`EmbeddedView`) | U4 |
| G9 (what the showcase shows) | U3, U4 |
| G10 (the geometry) | U3 |
| G11 (the clock) | U1 |
| G12 (cited lines) | U1 (the sentence), every unit (Part A) |
| G13 (documents, assets) | U1, U4, U5, K |
