# v0.8.2 (GPUI Kit 0.13.0): rationale

Status: written 2026-12-09 against `v0.8.2-rc1` at `6feaebdec` (the built egui 0.38 move), from
four readings of the upstream diffs, a reading of the backlog and of the repository's version
statements, and a trial build on GPUI Kit `0.13.0` made that day (§1.6); reviewed once that day
in two parts (`doc-review`: the facts, the decisions), the findings applied; then checked with
the specification and the plan as one batch (`design`), its corrections applied; checked again
that day against the screen: the two looks and a comparison of every showcase page between
`0.12.0` and `0.13.0` (§1.7), which settled rows 14, 17, 17b, 18 and 24, added row 25, and
corrected what the close-out can compare (H9, H14) and what re-points the connector's own cited
lines (H12); then, in place of further readings, the line map, eleven probe tests and a
comparison of every page's whole painted scene under five presets on both engines, all on the
trial branch (§1.8), which settled what the plan would have met as stops and found no further
change of `0.13.0`; the parts rewritten for them were reviewed once more (`doc-review`), the
findings applied; checked once more after the compaction. Approved by the maintainer on 2026-12-09.
Built that day (head `d527d0bea`) and checked against the build on 2026-12-09: what the build
did otherwise than written below is marked *As built*.
The specification (`docs/todo_v0.8.2_gpui-kit-0.13.0-spec.md`) and the plan
(`docs/todo_v0.8.2_gpui-kit-0.13.0-plan.md`) are written from this document, so the builder does
not read it.

Names used below. `GC`, `GB`, `GK`, `GP`, `GF` are the `src/` directories of `gpui-component`,
`gpui-base`, `gpui-kit`, `gpui-pre` and `gpui-fast` in Cargo's registry; a number after the
letters is the version: `GC13`, `GB13`, `GK13` are `0.13.0`, `GC12`, `GB12` are `0.12.0`, `GP16`
is `gpui-pre 0.3.16`, `GF22` is `gpui-fast 0.1.22`. Upstream lines carry their version so they do
not drift. `CN` is `connectors/native-theme-gpui`; `SC` is `CN/examples/showcase-gpui`.
Repository files are cited by path and symbol or quoted phrase, never by line number. `<record>`
is `todo_v0.8.2_gpui-kit-0.13.0-plan/` in the maintainer's scratch-keep folder
(`/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/`, outside the
repository): `facts/` holds the release notes and the five fact files, `trial/` the trial's
report, its port and every output. "The egui plan" is `docs/todo_v0.8.2_egui-0.38-plan.md`.

## 0. What this document is for

GPUI Kit `v0.13.0` was released on 2026-12-07 (gpui-component, gpui-base and gpui-kit `0.13.0`;
gpui-pre `0.3.16`; GPUI Fast `0.1.22`). `native-theme` `v0.8.1` is on GPUI Kit `0.12.0`. On
2026-12-02 the maintainer set `v0.8.2` as one release of two toolkit moves, egui 0.38 and GPUI
Kit 0.13.0; the egui move is built on `v0.8.2-rc1` and waits there, and its plan owns the
release's shared steps (the dependency refresh, the version commit V and the close-out K). This
document decides the GPUI Kit move: what `0.13.0` changes for the connector and its showcase,
and what `v0.8.2` does about each change.

The standing upgrade bar is unchanged (`docs/archive/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`,
§0, items 1 to 4): every new widget or drawn part that reads theme values is themed and shown in
the showcase with accurate Widget Info; every statement, test or script rule the upgrade makes
false is corrected in the same release; the lint list, the backlog, the coverage gate, the
compatibility stamp and the assets are audited again; no public API or model field is invented
without platform facts and a need. `native-theme` itself does not change in this move.

Four findings decide more than any drawn part, and are stated first:

1. **Opening a window is asynchronous.** `gpui_kit::open_window` returns a task and takes a
   `'static` builder. The connector's library opens no window, but its README's quick start, one
   doc example, the showcase's `main` and the showcase's tests do; without a change none of them
   compiles (H3).
2. **Upstream decides the focus look of five controls by itself.** `Button`, `Checkbox`,
   `Radio`, `Switch` and `Toggle` draw their focus look only while the last input was the
   keyboard, whatever `Theme::focus_ring` says. That is half of what the connector asked upstream
   for; it also takes away what the connector could do for a theme that shows its ring on any
   focus, and it ends the look at the next pointer move, which Breeze and WinUI do not (H5).
3. **A theme's own `selection` is no longer capped**, so one of the three colours the connector
   restores after every theme rebuild needs no restoring (H7).
4. **With GPUI Fast, popups are drawn beyond the window**, on a surface of their own. The
   connector reads and writes nothing for it; the showcase's statements about where a popup stays
   are no longer whole, and nothing the tests run can see it (H8).

## 1. What was read and measured

### 1.1 Sources

- The upstream release notes of `longbridge/gpui-kit` `v0.13.0`
  (`<record>/facts/release-notes-v0.13.0.md`).
- The complete source diffs of the unpacked crates in Cargo's registry, each by one reader with
  a fact file in `<record>/facts/`. Every hunk of gpui-component, gpui-base and gpui-kit was
  read; of the two engines every hunk but the ordering tree's internals (read for its rule and
  its tests), the bench-only code and the bodies of upstream's tests:
  - `gpui-component` `0.12.0 → 0.13.0`: 71 modified files, 3 new (`beyond_window.rs`,
    `highlighter/languages/proto/highlights.scm`, `setting/reveal.rs`); `facts-gc.md`.
  - `gpui-base` `0.12.0 → 0.13.0`: 48 modified files, 5 new (`beyond_window.rs`,
    `input/base/diagnostic_tests.rs`, `input/editor/lsp/inlay_hints.rs`, `text/caret.rs`,
    `text/hit_test.rs`), with the five manifests and `gpui-kit`'s whole diff (`lib.rs` only);
    `facts-gb.md`. `gpui-component-macros` and `gpui-kit-assets` have no source change; the
    assets hold the same 106 icons.
  - `gpui-pre` `0.3.15 → 0.3.16` and its sub-crates; `facts-gpui-pre.md`. The macOS, Windows,
    D3D11 and web crates were read in kind only (what changed, not line by line).
  - `gpui-fast` `0.1.20 → 0.1.22` and its sub-crates (`0.1.21` is not in the registry);
    `facts-gpui-fast.md`. The same four platform crates in kind only.
- The backlog's gpui part (`docs/todo.md`, from *native-theme-gpui connector* to the end, and the
  earlier entries that name gpui) compared with upstream at both versions, and every line of the
  repository that names `0.12.0`, `0.3.15`, `0.1.20`, tree-sitter or taffy, classed;
  `facts-backlog-and-versions.md`.
- The connector's own code where a decision rests on it, read on `v0.8.2-rc1`:
  `CN/src/widgets/mod.rs` (`OwnTrigger`, `ThemeSource::ring`), `CN/src/lib.rs` (`FocusBand`,
  `restore_capped_colors`), `CN/src/colors.rs` (`focus_band`, `restore_capped`,
  `holds_upstream_cap`), `CN/src/mapping.rs` (`focus_band_of`), `CN/README.md`,
  `CN/src/widgets/tests.rs` (`upstreams_band_shows_after_a_key_only_where_the_theme_says_so`).
- The trial build (§1.6).

### 1.2 Dependency, lock and breaking-change audit

- **Requirements.** gpui-component, gpui-base and gpui-kit `0.13.0` pin `gpui-pre = "=0.3.16"`
  and ask GPUI Fast `0.1.22`. Features are unchanged in all three; gpui-kit's `tree-sitter-rust`
  and `test-support`, which the showcase asks for, are still there.
- **Lock.** With the manifest on `0.13.0` and `0.3.16`, `cargo update -p gpui-kit -p
  gpui-component -p gpui-base` resolved at once and locked 43 packages. Outside the GPUI
  crates: `chrono` and `iana-time-zone` left, `jiff 0.2.46` came in beside the `jiff 1.0.3`
  the lock already has (gpui-pre asks `0.2`; gpui-base, gpui-component and gpui-fast `1.0`), `taffy` moved
  `0.15.1 → 0.16.1`, `tree-sitter` `0.26.13 → 0.27.2`; inside the GPUI closure the two `d3d11`
  crates came in and `gpui-pre-collections` and the two `ztracing` crates left. The egui
  connector's duplicate list is unchanged; the gpui connector's gains the `jiff` pair alone.
- **Minimum Rust, measured.** The six checks of CI's `msrv` job pass on the new lock: the
  floor script on `1.88.0` refuses `notify-types` alone, its one listed exception; the egui
  crates pass on `1.95.0`; the gpui connector passes on `1.100.0` on both engines. On `1.99.0`
  (the declared minimum ignored) the default engine fails in `gpui-pre-macros 0.3.16`
  (`src/derive_inspector_reflection.rs:169`, `str::trim_prefix`, E0658), as at `0.12.0`; GPUI
  Fast alone fails there too and in `gpui-fast 0.1.22` (`src/app.rs:10`, `std::mem::DropGuard`).
  GPUI Fast's own macros no longer call `trim_prefix` (`gpui-fast-macros 0.1.22
  src/derive_inspector_reflection.rs:170`). No GPUI crate declares a `rust-version`; the release
  notes state Rust 1.100 as the minimum.
- **Audit.** `cargo audit` fails on the new lock and on `v0.8.2-rc1`'s alike: three advisories
  of 2026-12-06 on `serde_json 1.0.154` (RUSTSEC-2026-0659, fixed in `1.0.156`; -0649 and
  -0650, fixed in `1.0.157`) and the yanked `serde`, `serde_core` and `serde_derive 1.0.229`. None comes from the move. A
  dry run of `cargo update` for those four takes `serde* 1.0.230` and `serde_json 1.0.157`.
- **Breaking changes with a use site** (every changed public item was searched for in `CN`):

| # | Change | Upstream | Use sites |
|---|---|---|---|
| B1 | `gpui_kit::open_window` returns `Task<Result<(AnyWindowHandle, Entity<V>)>>` and its builder is `'static`; `App::open_window` and `AsyncApp::open_window` likewise. No window exists when the call returns; a pending task that is dropped cancels the window, a completed one does not close it. The test contexts' `add_window` and `add_window_view` stay synchronous | `GK13 lib.rs:186-212`; `GP16 app.rs` and `GF22 app.rs:1769-1791`; `GF22 app/test_context.rs:299`, `:367` | `SC/main.rs` (the result matched as a `Result`, the builder borrows `cli_args`, the code after the call uses the window at once); `SC/tests.rs`, `open_set_up`, through which every showcase test opens its window; the `rust,no_run` quick start of `CN/README.md`, which is the crate's doc; the `rust,no_run` example in `CN/src/icons/widget.rs`. The 14 test sites on `add_window` and `add_window_view` are unaffected |

- **Breaking changes without a use site** (recorded, nothing to build): `WindowExt::open_dialog`
  and `open_alert_dialog` return a `DialogId` (`GC13 window_ext.rs:75`, `:101`; the showcase's
  four calls are statements ending in `;` and compile unchanged); `WindowExt` gains the required
  `close_dialog_by_id`; `SettingItem::Item` and `::Element` are `#[non_exhaustive]` with a new
  `id`; `Lsp` is `#[non_exhaustive]`; `TextMark::script`, `BlockNode::Root { align, indent }`;
  tree-sitter 0.27 types in `LanguageConfig`; in the engines `Window::is_action_available_in`,
  `ShapedRun::glyphs`, `LineWrapper::should_truncate_line`, `PlatformAtlas`. The trial compiled
  all of it without an edit.
- **Behaviour without a signature**: `RadioGroup` keeps each `Radio`'s own id (`GC13
  radio.rs:426`); the showcase's upstream path builds `Radio::new(label)`, and no test of it
  looks a radio up by its index.

### 1.3 What `0.13.0` adds or changes that draws

"Default" is what an application gets without calling a new function. "In SC" says whether the
showcase draws the part as it stands on `v0.8.2-rc1`.

| # | Part | What is drawn, and from which value | Default | In SC |
|---|---|---|---|---|
| 1 | Focus look only for keyboard focus | `is_focus_visible` = focused and `window.last_input_was_keyboard()` (`GC13 styled.rs:255-257`) replaces `is_focused` in `Button` (`button/button.rs:687`, `:957`), `Checkbox` (`checkbox.rs:292`), `Radio` (`radio.rs:191`), `Switch` (`switch.rs:191`), `Toggle` (`button/toggle.rs:176`) and the questionnaire's options. What is then drawn is unchanged (`ring`, the 3 px band while `Theme::focus_ring`). Text fields, `Select`, `Combobox`, the slider's thumb and `Tab` are unchanged. Both engines set the input kind to the mouse on a pointer move as on a press, and redraw (`GP16 window.rs:6552-6561`, `GF22 window.rs:6622-6631`), so the look ends at the next pointer move | on | yes, every upstream `Button` and `Toggle`, and the upstream check box, radio and switch where the theme-drawn ones are not used |
| 2 | `Toggle`: keyboard focus, and its name | a focused `Toggle` draws `focus_style` with the line at its edge, after the caller's refinement, with no switch (`GC13 button/toggle.rs:172-176`, `:250-255`); its first label names it for assistive technology, an icon-only one is named by its tooltip (`:177-202`) | on | yes (Buttons page); the two icon-only toggles have no tooltip, so no name |
| 3 | Unchecked `Checkbox` and `Radio` border | `muted_foreground` (`GC13 checkbox.rs:260-262`, used `:294`, `:299`, `radio.rs:202`); was `input` | on | yes, on the upstream path |
| 4 | `SidebarMenu` by keyboard | the menu is one Tab stop (a `Settings` has one per section, and its search box before them is another, §1.8); arrows, Home, End, Enter and Space; the focused row gets `focus_ring_style` while the last input was the keyboard (`GC13 sidebar/menu.rs:78-155`, `:237`, `:703-705`); a long label ends in an ellipsis (`:633-639`) | on | in both `Settings` (their sidebar is a `SidebarMenu`, `GC13 setting/settings.rs:338`); the Layout page's sidebar sample renders its items one by one and gets the ellipsis alone |
| 5 | `DataTable`: sorting by several columns | `TableState::multi_sort(true)`; Shift+click adds a key; the sort control then shows the key's priority as a number in the inherited text colour and is a Tab stop with a keyboard-focus fill `tokens.secondary_active` (`GC13 table/state.rs:2265-2332`) | opt-in | no |
| 6 | `DataTable`: frozen rows, `th_bg`, `Table::id` | leading rows held under the header, drawn as body rows (`GC13 table/state.rs:3369-3386`); a header fill the caller gives (`table/delegate.rs:118`) | opt-in | no |
| 7 | `InputToken::label` | the chip an input draws for a token, outside an input: `muted` fill and `border` edge, `selection` and its opaque edge when selected, `radius`, `foreground` (`GC13 input/token.rs:38`, `:75-101`) | opt-in | the in-input chip is shown; the label is not |
| 8 | Inlay hints | read-only labels between the characters, in `muted_foreground` (at half opacity in a disabled input), in the editor's font; no fill, edge or radius (`GB13 input/base/element.rs:3317-3321`, `:3375-3437`; provider `GB13 input/editor/lsp/inlay_hints.rs:31`, set through `EditorState::lsp_mut`) | opt-in | no |
| 9 | Diagnostic tags | "unnecessary" text faded to half, "deprecated" text struck through in its own colour; a hint with either tag loses its underline (`GB13 input/base/element.rs:43-101`) | opt-in (a caller's diagnostics) | no; the showcase's editor sets no diagnostics |
| 10 | Markdown: footnotes | a reference is a superscript number linked to its note, the notes are listed at the end with back links, in the link's colours (`GB13 text/format/markdown.rs:1183-1220`, `:1396-1472`) | on, for a text that has them | no |
| 11 | Markdown: `<sup>`, `<sub>` | 0.75 of the size, raised 0.5 em or lowered 0.25 em, literals (`GB13 text/node.rs:3092-3102`) | on | no |
| 12 | Markdown: inline `<code>`, `<kbd>`, `<samp>`, `<ins>`, `<var>`, `<a href>`; `align`; `<dt>`, `<dd>` | the inline-code look, an underline, italics, the link look; `text_align`; a `<dd>` indented by 1.4 of the body size (`GB13 text/format/markdown.rs:285-298`, `text/node.rs:4680-4683`) | on | no |
| 13 | Markdown: broken image | an icon and the alt text in the inherited text colour at 0.75, where an image without stated size fails to load (`GB13 text/inline_flow.rs:2353-2458`) | on | no (the sample has no image) |
| 14 | Markdown: table cells | every cell's content is centred vertically (`GB13 text/node.rs:4601-4611`) | on | yes (Typography page); measured (§1.7): no pixel of the sample's table moved |
| 15 | `Settings`: revealing an item | `SettingItem::id` and `SettingsState::reveal_item` select the item's page, scroll to it and tint it: `selection` at an opacity faded in over `motion.duration_normal` and out over `duration_slow`, corner `radius`, held at most 10 s (`GC13 setting/reveal.rs:154-218`, `setting/settings.rs:589-651`) | opt-in | no |
| 16 | Number field at its bounds | a step button is disabled at `min` or `max` (`GB13 number_input.rs:93-116`); its glyph is `muted_foreground` at half (`GC13 input/number_input.rs:178-183`) | on, with bounds | the Preferences sheet's "Text scale" states bounds (`TEXT_SCALE_MIN` 1.0, `TEXT_SCALE_MAX` 2.25 in `SC/demo.rs`), so at a text scale of 1 its minus button is drawn disabled; the Inputs and Basic samples state none |
| 17 | `BarChart` value axis | the scale's domain is widened to round tick values (`GC13 chart/bar_chart.rs:564-569`, `:1335-1357`) | on | yes (Charts page): by the code the sample's domain goes from 0–90 to 0–100, so every bar is a tenth shorter; measured (§1.7): they are |
| 17b | `SankeyChart` links | built at the chart's own origin, no longer at the window's (`GC13 chart/sankey_chart.rs:639`) | on | yes (Charts page); measured (§1.7): on `0.12.0` the links were drawn at the top of the page, over the bar chart, and on `0.13.0` they are in their chart |
| 18 | Popups beyond the window | with the `gpui-fast` feature every gpui-base `Popup` (popover, hover card), the tooltip overlay that `Button::tooltip` uses (`GB13 tooltip.rs:376`), `Select`, `Combobox`, `DatePicker`, context menu, menu-bar menu, submenu, chart tooltip and the editor's own popups (completion, code action, hover) is a layer shown past the window's edge on a surface of its own (`GC13 beyond_window.rs:9-40`, `GB13 beyond_window.rs:10-40`, `GF22 fast/beyond_window/mod.rs:1-22`); on the default engine nothing changes | on with GPUI Fast, no switch | yes for upstream's popups (seen, §1.7); the showcase's own menu-bar popup is a plain layer and stays in the window, and so do the tooltips it builds itself, which go through gpui's own `.tooltip()` |
| 19 | Slider thumb | its offsets are in rems (`GC13 slider.rs:19-21`), the same pixels at a 16 px rem | on | on the upstream path; not measured at another rem |
| 20 | Submenu | its label ends in an ellipsis; placed beside its item with a 4 px gap, flipped where it does not fit (`GC13 menu/popup_menu.rs:1563-1625`) | on | no (the showcase builds no submenu) |
| 21 | `TitleBar::window_controls(false)`; the fullscreen inset | hides the built-in window buttons on Windows and Linux (`GC13 title_bar.rs:72`); on macOS and Windows the fullscreen inset moves into the outer padding (`:462-499`) | opt-in; the inset on | not used |
| 22 | Avatar | a picture that is not square is cropped to fill (`GC13 avatar/avatar.rs:142-143`) | on, with a picture | no (the samples have names, no picture) |
| 23 | Behaviour, no value read | a virtual list inside a scrolling page keeps the wheel, at its end too (`GB13 virtual_list.rs:760-818`); a `DatePicker` closes on a press outside; focus returns to a dialog whose focused control is removed; a drop-down that fits on neither side is shortened; a context menu's opening hides its trigger's tooltip; `ContextMenu::occlude`; `TooltipDefaults::with_move_transition`; `MessageScrollerState::with_alignment`; `Diff::horizontal_scrollbar_mode`; `Command::aria_label`; the dock's menu button; the first parse's budget; the default fonts found by resolving a family, not by listing every font (`GC13 theme/mono_font.rs:89-98`); in both engines a tooltip hides where a parent clips the pointer out of its target, and a scroll cancels one still waiting to show (`GP16 elements/div.rs:2486-2496`, `:3922-3933`) | on, or opt-in | the default ones reach the showcase's lists, date picker and dialogs |
| 24 | Engines, what could move a pixel | colour fonts are found by their tables, not by name; glyph x positions come from one anchor per line; truncation cuts whole graphemes; the atlas packs images apart from glyphs; `taffy 0.16.1` with two features fewer; on Windows the sampler clamps. Shaders are unchanged; what a `div` records (quads, borders, shadows, their order's rule) is unchanged in both engines | on | everywhere; measured at rest under one preset (§1.7): two glyph edges on the Typography page, nothing else |
| 25 | A percentage height in a box whose own height comes from its content | `taffy 0.16.1` treats a size the parent derives from the node's own content as indefinite for the children's percentages (`taffy-0.16.1 src/compute/flexbox.rs`, `known_cross_size_is_definite`; `0.15.1` has no such rule). gpui-component's `DescriptionList`, an unchanged file, sizes its label cell that way (`GC13 description_list.rs:307`, `:316`: `h_full` in an `h_full` item of a centred row), so the label's fill and its divider end where its own `text_sm` line ends | on | yes (Data page): each label cell is short of its row, 3 px on the screen at scale 1 under kde-breeze (§1.7), 2.5 px in a test window at scale 2 under five presets (§1.8). No other box moved in what was compared; the connector's theme-drawn vertical separator, which is `h_full` too, measures the same on both versions (§1.7) |

`ThemeColor`, `ThemeConfigColors`, `Theme`, `ScrollbarTheme`, `ResizableTheme` and the tokens
gain, lose or rename no field. gpui-component's widget catalogue is unchanged (160 types before
and after, by the coverage script's own discovery), and the gate reports nothing missing on
`0.13.0` (§1.6).

### 1.4 Statements, tests and scripts `0.13.0` makes false or broken

| # | Where | What it says or does | Why it no longer holds |
|---|---|---|---|
| S1 | `SC/main.rs`; `SC/tests.rs`, `open_set_up`; the quick start of `CN/README.md`; the example in `CN/src/icons/widget.rs` | open a window and read the result at once | B1: none compiles |
| S2 | `CN/README.md`, the setup rules | how a window is opened | nothing says the task must be awaited or detached |
| S3 | `CN/src/widgets/mod.rs`, `OwnTrigger::AnyFocus` ("gpui-component's check box, radio, switch and slider ring whenever focused"), used by `widgets/checkbox.rs` and `widgets/switch.rs` | the toolkit's default trigger for the theme-drawn check box, radio and switch | row 1: upstream's three ring for keyboard focus only; the slider still rings on any focus |
| S4 | `CN/README.md`, *Limits*, "Focus look" ("on a click as well as a key"); `CN/src/colors.rs`, `focus_band`; `CN/src/lib.rs`, `FocusBand` ("gpui-component draws it on a click as well") | upstream draws its band on a click | true only of text fields, `Select` and `Combobox` now |
| S5 | `SC/info/buttons.rs`, `flat_focus_stroke` ("on any focus"), and the premise of the test `a_ghost_buttons_info_reports_a_focus_stroke_ring_does_not_draw` | a focused `Button` is styled on any focus | row 1 |
| S6 | `CN/src/widgets/tests.rs`, `upstreams_band_shows_after_a_key_only_where_the_theme_says_so`, the step "a mouse move" | the band stays round the switch after a pointer move | row 1; it fails on GPUI Fast, where alone the painted band is asserted |
| S7 | `SC/info/inputs.rs`, `checkbox` and `radio_group`: three colour claims of `input`; `CN/README.md`, *Limits* ("their unchecked border takes the text input's border colour") | the unchecked border's token | row 3 |
| S8 | `CN/src/colors.rs` (`SELECTION_ALPHA_CAP`, `CappedNatives`, `restore_capped`); `CN/src/lib.rs` (`repair_base_palette`, `restore_capped_colors`); `CN/src/mapping.rs`; `CN/README.md` (twice); the tests `capped_natives_are_the_colours_to_theme_assigns` and `restore_capped_undoes_the_cap_and_nothing_else` (`CN/src/colors.rs`); in `CN/src/mapping/observer_tests.rs` the test `theme_change_caps_the_three_without_the_restore`, the helpers `three`, `natives` and `assert_three`, and the name of `a_mode_switch_restores_the_three_capped_colours` | gpui-component caps `selection` at 0.3 whenever it applies a `ThemeConfig` | a stated `selection.background` is kept as given (`GC13 theme/schema.rs:1069-1079`); `list_active` and `table_active` are still capped at 0.2 (`:1057-1067`). The test fails |
| S9 | `CN/src/icons.rs` (the module doc and two item docs), `CN/README.md` ("call `App::drop_image` on old handles"), `SC/support.rs` (`release_sources`) | a decoded icon holds its atlas tile until `drop_image`; "nothing releases it on its own" | both engines now remove an image's tiles once its last handle is dropped and no frame paints it, and evict unpainted images above 64 MiB per window; `drop_image` waits for a tile that is still painted (`GP16 window.rs:1229-1439`, `GF22 window.rs:1248-1458`) |
| S10 | `SC/info/feedback.rs`, the position line of a `Button::tooltip` tooltip ("flipping to stay in the window") | where that tooltip is placed | row 18: not on GPUI Fast. The line of a tooltip the application builds itself (gpui's own, a pixel off the pointer) holds on both engines |
| S11 | `SC/demo.rs`, `MENU_POPUP_WINDOW_MARGIN` and the menu-bar popup's comment | the showcase's popup is placed as upstream's `AppMenu` popup | row 18: upstream's now extends beyond the window on GPUI Fast |
| S12 | `SC/tests.rs`, `the_fallback_stack_copy_is_gpuis` | gpui's fallback list at `gpui-pre 0.3.15` `:262-273` and `gpui-fast 0.1.20` `:263-274` | the same list is at `GP16 text_system.rs:264-275` and `GF22 text_system.rs:265-276`. The test fails |
| S13 | The showcase's Widget Info | 1008 colour claims and 1365 prose citations of upstream lines | 112 and 22 are not at the line they cite (§1.6); three of the 112 are S7, whose value changed |
| S14 | `SC/info/buttons.rs` (`toggle`, `toggle_group`, `toggle_notes`); `SC/info/layout.rs` and `SC/info/chrome.rs` (`settings`, `title_bar`, `sidebar_item`); `SC/demo.rs` (`number_input`'s doc) | no word on a toggle's focus line and name, the settings sidebar's keys and focus row, the hidden window buttons, the label's ellipsis, the step buttons at a bound | rows 2, 4, 16, 21: incomplete |
| S15 | `CN/Cargo.toml`, `CN/README.md` (the compatibility table, the quick start, the features table), `CN/src/compat.rs` (a doc example), `scripts/check_release.sh` and `scripts/check_msrv_floor.sh` (comments), `.cargo/audit.toml` (five reasons), `docs/COMPATIBILITY.toml` | GPUI Kit `0.12.0`, gpui-pre `0.3.15`, GPUI Fast `0.1.20` | 48 lines in 8 files state the old versions (S12's two among them); `compat`'s two README tests fail until the README and the manifest agree |

### 1.5 Backlog, lint list and cited upstream lines

- **Backlog** (`docs/todo.md`). Resolved in part: *GPUI Kit, from issue #4*, request (3) (the
  `selection` half; `list_active` and `table_active` stay capped) and request (4) (five
  controls; text fields, `Select` and `Combobox` still ring on any focus). Changed: the
  unchecked border's token (row 3; still no token of its own); a nested `TitleBar`'s window
  buttons (row 21 hides them; the hit test is still the OS's on Windows); the gpui-fast-macros
  issue draft (`0.1.22` no longer calls `trim_prefix`; gpui-pre-macros `0.3.16` does); the
  wheel inside a scroll container (row 23, for a virtual list); the slider's new setters; the
  editor's diagnostic tags (row 9). Every other entry that names upstream code was compared and
  is unchanged; the file gives each one's line at `0.13.0`.
- **Lint list** (`CN/clippy.toml`, 21 entries). Every entry's function still exists and still
  panics as its reason says. The sweep of the added lines of all five crates found three
  candidates: `SliderState::set_min` and `set_max` (`GB13 slider.rs:323`, `:333`), which assert
  as the builders `min` and `max` always have, under a logarithmic mapping only; and
  `SettingsState::reveal_item` (`GC13 setting/settings.rs:589`), whose next render fails a
  `debug_assert!` where two items carry the revealed id (`setting/reveal.rs:50-53`).
- **Cited lines.** The claim gates read each cited line in the registry's current version: 112
  colour claims and 22 prose citations fail, most in `diff/mod.rs` (20), `checkbox.rs` (13),
  `table/state.rs` (12), `title_bar.rs` (9). Every claimed token and all but one cited symbol
  still occur in the cited file, so the trial classes them as moved lines; that the values at
  the new lines are the claimed ones was not traced. `button/button.rs`, cited 51 times,
  changed in three lines without a shift. Outside the gates, 112 lines of comments and
  documents cite an upstream line "at" a version (`0.12.0`, `0.3.15`, `0.1.20`, and two of
  `taffy 0.15.1`); each is true of the version it names.

### 1.6 The trial build (2026-12-09)

On the local branch `trial/gpui-kit-0.13` (from `6feaebdec`; three commits, and two more of probe tests since, §1.8; never pushed, never
merged, deleted in the close-out). Its report with every output is `<record>/trial/report.md`.

- **Compile, before any edit:** three errors in every form that builds the showcase, all B1;
  two more in the two doctests. The library alone compiles on GPUI Fast without an edit.
- **The port** (`port.diff`, the smallest that compiles): the showcase's builder takes a clone
  of its arguments, the task is awaited in a detached `cx.spawn`, and the code that followed the
  call moved unchanged into a function run when the window exists; the tests drive the task
  with the foreground executor's `block_test`, as upstream's own tests do; the doctests detach
  the task. After it every form compiles with no warning and `cargo clippy -D warnings` is
  clean in the three forms.
- **Tests** (the release check's forms, without fail-fast): default engine 1030 run, 6 fail;
  `gpui-pre` alone (library) 337, 5; GPUI Fast 1038, 7; integration tests 19, 0. The failing
  tests are S15's two (`compat`), S8's one, S13's two gates, S12's one and, on GPUI Fast, S6's
  one. Every other test passes on `0.13.0`: the scene readers, the layout tests under
  `taffy 0.16.1`, the dialogs, the radio group.
- **Minimum Rust, audit:** §1.2.
- **Coverage gate:** nothing missing. **`check_release.sh --quick`:** 82 steps pass, every
  feature combination among them, then it stops at the connector's first test step.
- **The GPUI Fast-only graph** holds 479 packages against 499 with both engines, and none of
  upstream GPUI's core, platform, scheduler or renderer crates on the four targets
  `scripts/check_features.sh` reads.
- **Not measured by the trial:** any window, capture or pixel (§1.7 has them); a compile on macOS or Windows; the release
  check behind its first gpui test step, so the documentation build (the quick start is the
  crate's doc), `cargo semver-checks` and the outdated check; a baseline of the same tests on
  the `0.12.0` lock (the last gate on it was `0.8.1`'s, green); whether a drawn value changed at
  a moved citation.

### 1.7 The looks and the page comparison (2026-12-09)

Made on this desktop (KDE Plasma 6, a Wayland session) once it was unlocked, with debug builds
of the showcase: `0.13.0` on both engines from the trial branch, `0.12.0` from `v0.8.2-rc1`.
Every capture, the two scripts and the full account are in `<record>/look/` (`README.md`).

- **The default engine on `0.13.0`**, with the after-open work in a task: the window comes and
  is captured at 1280 × 720, the layout dump is written (190 elements), the control under the
  held pointer is drawn hovered.
- **GPUI Fast `0.1.22`**: the showcase starts and draws. Upstream's popover, hover card and
  `Button::tooltip` tooltip are each shown on a surface of their own beside their trigger, also
  where they would fit in the window, in the theme's colours. The tooltips the showcase builds
  itself (the Basic page's, the chrome's) and its menu-bar popup are drawn in the window. A
  capture of the active window, which is what `scripts/capture_window.sh` takes, leaves a
  popup's own surface out.
- **Every page, `0.12.0` against `0.13.0`**: the eleven pages on the default engine under
  kde-breeze light, at rest, at 1280 × 720 and in a window made 2072 px tall, compared pixel by
  pixel. Basic, Inputs, Layout, Overlays, Icons and Theme Map are identical; Buttons and
  Feedback differ in their animated parts alone; Typography in two glyph edges (its code editor,
  Markdown sample and table are in the capture); Charts in the bar chart's shorter bars and in
  the Sankey chart's links, which `0.12.0` drew at the top of the page; Data in the description
  list's label cells (row 25), which no reading had predicted.
- **The theme-drawn vertical separator** (a probe test, not committed), beside a 40 px box: on
  both versions 0 px tall in a row whose height comes from its content, 40 px in a row of stated
  height or inside a `self_stretch` box. `0.13.0` changes nothing for it.
- **Not covered by these captures** (§1.8's scene comparison covers the first three in test
  windows): what lies below 2072 px on the longer pages; other presets; GPUI Fast in the
  comparison; the states a pointer or a key makes; a `Select`'s list, a context menu and the
  date picker on GPUI Fast (H8).

### 1.8 The line map and the probe tests (2026-12-09)

Both were planned as part of the build and were made before it, since each could change what
is built. Neither changed a decision; three statements of the specification were corrected.

- **The line map** (`.superpowers/sdd/todo_v0.8.2_gpui-kit-0.13.0-plan/z/line-map.md`): the
  112 colour claims and the 27 ranges of the 22 prose citations, each read in both versions.
  134 rows only moved; 5 changed: S7's three border claims, and two notes on the table
  header's hover and press fill, whose cited range grew by three lines for `th_bg` and whose
  statement holds. None is gone, none is left unsettled. So that the values at the moved
  lines are the claimed ones is now read, not assumed.
- **Six questions, eleven probe tests** on `trial/gpui-kit-0.13` (commit `479cf4b43`; the
  account is `<record>/trial/probes.md`), all passing, on both engines but for the two that
  read glyphs, which run on GPUI Fast alone:
  - *Inlay hints (row 8):* the provider is asked for the sample's first text without an edit,
    100 ms after the editor's first render, and on GPUI Fast the hint's glyphs are in the
    scene in `muted_foreground`; `lsp-types` stays a single copy.
  - *Several sort keys (row 5):* the seven existing table tests pass unchanged; Status then
    Shift+Role orders by both; each of the two headers gains one glyph in the header's colour;
    the sort control is a Tab stop, filled `secondary_active` while it has the keyboard focus.
  - *A revealed setting (row 15):* the tint is in the scene in `selection`. Two other quads of
    the `Settings` are `selection` at rest, so a test tells the tint by its place, not by "no
    such quad before"; and GPUI Fast draws no frame of the fade in a test window, so a test
    steps the clock until the tint is whole.
  - *A toggle's focus mark (rows 1, 2):* none after a click, one after a key press, none after
    a pointer move, under five presets. After a click and a key the mark is the 1 px line
    under kde-breeze, windows-11 and material-3 (the band is off there: the focus arrived by a
    click) and the band under adwaita and macos-tahoe.
  - *The `Settings` sidebar (row 4):* its rows are reached by Tab and moved through by Down
    (the other keys were not pressed), the focused row is marked, a pointer move ends the mark. Its search box is a Tab
    stop of its own before the rows, and each section's rows are one (`GC13
    setting/settings.rs:338`: one `SidebarMenu` per section).
  - *The description list (row 25):* in a test window, at scale 2, the label's quad is 26.5 px
    tall in a row of 29 px; on the screen at scale 1 the gap is 3 px.
- **Every page's whole painted scene, `0.12.0` against `0.13.0`** (`<record>/scene-compare/`):
  one probe test, the same source on both branches, drew each of the eleven pages at rest in
  a test window tall enough for the whole page, under kde-breeze, adwaita, material-3,
  windows-11 and macos-tahoe (light), on both engines, and wrote out every painted quad, and
  on GPUI Fast every glyph. No page is cut; every page has the same height and the same
  element positions on both versions. What differs is what §1.7 found and nothing else: the
  bar chart's bars at 0.90 of their height; the Sankey links' origin; the description list's
  label cells, 2.5 px shorter under each of the five presets; and one glyph or underline one
  device pixel to the left on four lines of the Typography page (row 24). So `taffy 0.16.1`
  moves no other box of the showcase at rest. Its limits: at rest, light variants, one
  width; the test text system's fixed advances, so not real text shaping; no upstream icon.
- **The documentation build** of the connector passes on the trial branch with warnings
  denied, as the gate runs it.

## 2. Decisions

### H1 — The target, the floors and the release

`v0.8.2` takes GPUI Kit `0.13.0` beside egui 0.38, as the maintainer set on 2026-12-02. The
manifest's floors become `gpui-component`, `gpui-base` and `gpui-kit` `0.13.0` and `gpui-pre`
`0.3.16`; with the `gpui-fast` feature the engine is GPUI Fast `0.1.22`.

- *A range that keeps `0.12.0`?* Not possible: B1 has one form per version, and upstream pins
  gpui-pre exactly.
- *A release of its own (`0.8.3`)?* It would repeat the refresh, the compatibility run, the
  asset run in the maintainer's capture window and the release itself for one move, a week after
  doing them for the other. The egui plan was written to take this move's units before its
  shared steps.
- *Breaking in a patch release?* As `0.8.1` did for GPUI Kit `0.12.0` and this release does for
  egui: before `1.0` the project promises no compatibility across a toolkit move, the CHANGELOG
  marks the line **breaking**, and an application on GPUI Kit `0.12` stays on
  `native-theme-gpui = "=0.8.1"`.

The move is built on `v0.8.2-rc1`, after the egui units and before the refresh, V and K.

### H2 — Minimum Rust stays `1.100.0`

Measured (§1.2): `1.100.0` builds both engines on the new closure; `1.99.0` fails on both. The
manifest's comment, which names the crates that fail at `0.12.0`, is rewritten to the `0.13.0`
measurement. Nothing else changes, in CI or in the documents.

### H3 — The asynchronous `open_window`

**The connector's documents.** The quick start and the icons example open their window and
report a failure, as they do today:

- *(a) `.detach_and_log_err(cx)`*, upstream's own migration line. Two lines; but it reports
  through the `log` crate, so an application without a logger, which the quick start is, says
  nothing when its only window does not open.
- *(b) Await the task in a spawned task and print the error*, as the example prints the
  theme's installation error two lines above it.
- **(b).** Three lines more, and the example keeps doing what it did: a reader who copies it
  sees why no window came. The setup rules gain one item: the call returns a task; it is
  awaited or detached, since a dropped pending task cancels the window, and the builder cannot
  borrow locals.

**The showcase.** The work that follows the window (its name, the layout dump, the held
pointer, the macOS size nudge, the activation, the screenshot) needs the window's handle, so it
runs when the task resolves, in a function of its own; the builder takes a clone of the
arguments.

- *The after-open work inside the builder, the task detached?* The builder has no window
  handle or view entity to hand to the dump and the screenshot, which is what they take.
- *`gpui_shell::ComponentWindowOpener`?* Another crate for one call.
- *An `Rc` instead of the clone?* The arguments are cloned once at start; a clone is the
  simplest thing that is `'static`.

A window that does not open is refused as today (`cli::refuse`), now from inside the task. The
macOS size nudge, whose comment says it must run outside an update, takes no application
context (`tools/showcase-support/src/capture.rs`, `nudge_content_size`), so the task runs it
between two updates, holding no borrow of the application: the window's name, the dump and the
pointer before it, the activation and the screenshot after it. On this desktop the port was
run on the trial's build (§1.7). No macOS or Windows run was
made, and CI makes none: it compiles the showcase there on GPUI Fast and runs it on neither.
The first run, on the default engine, is the screenshot workflow (`screenshots.yml`), which
the release's asset run starts by hand; the plan starts it once earlier, after the first push,
and a hang or an empty or blurred capture there is a stop of the plan. *As built:* CI compiled
the port on macOS and Windows at the push of `d527d0bea` (one macOS test job rerun, as GitHub
had acquired no runner for it), and the screenshot workflow ran the showcase there on the
default engine: both gpui jobs passed, with no blurred or empty capture. On this desktop the
run on the first unit's build did not draw the held pointer's hover; the trial's build failed
the same way then, and the run passed at 21:01 on `d527d0bea` with the real pointer resting
mid-screen. The cause was the real pointer lying outside the window, not the port.

**The tests.** `open_set_up` drives the task with the foreground executor's `block_test`
(`GP16 executor.rs:442`, in both engines, under `test-support`).
*`run_until_parked` and a poll of the task?* More lines for the same; blocking on the task is
what upstream's own tests do for this call. *`add_window` with a hand-built
`Root`?* The tests would then no longer open the window the way the application does.

### H4 — What the move needs no code for

The breaking changes without a use site (§1.2) are recorded here and in the CHANGELOG where a
user of the connector could meet one through it: none can, since the connector re-exports none
of those types. `open_dialog`'s `DialogId` is not used: the showcase closes no dialog from
outside.

### H5 — The focus look upstream now decides by itself

The model states when a platform shows its focus ring (`focus_ring.trigger`: `KeyboardOnly` in
kde-breeze, windows-11 and material-3, `Always` in ios; adwaita and the macOS presets leave the
global ring's trigger unstated). The connector follows it in two ways: its own theme-drawn
controls draw the theme's ring by that rule, falling back to "the toolkit's default trigger"
where the theme states none (`OwnTrigger`); and for upstream's controls a plugin of `Root`
(`FocusBand`) switches `Theme::focus_ring` per window where the theme says keyboard only. Row 1
changes what upstream's controls do, so each part is decided again.

1. **The theme-drawn check box, radio and switch take `OwnTrigger::KeyboardOnly`; the slider
   keeps `AnyFocus`.** The fallback's contract is the toolkit's own behaviour, and upstream's
   three now ring for keyboard focus only, while its slider still rings on any focus (`GC13
   slider.rs:240`).
   - *Leave `AnyFocus`?* The enum's doc would be false, and under a theme that states no
     trigger the same check box would ring on a click with the `widgets` feature and not
     without it. The contract is the model's own: an unstated trigger means the toolkit's
     default focus trigger (`docs/archive/v0.8.0-spec.md`, `FocusIndicator`).
   - *Also drop the theme-drawn ring at the next pointer move, as upstream's look goes?* No:
     the trigger says which focus rings, not for how long; the theme-drawn tab bar already
     pairs `KeyboardOnly` with a ring kept until the focus moves, while upstream's tab drops
     its ring at a pointer move too; and a third lifetime would have no platform source.
   - *State a trigger in the adwaita and macOS presets instead?* A model change without a
     source: the facts give GTK a keyboard focus with a time-out and nothing for AppKit
     (`docs/platform-facts.md`, `focus_ring_keyboard_only`). For GTK the new fallback is the
     nearer of the two values.
   - What changes on the screen: under adwaita and the macOS presets a theme-drawn check box,
     radio or switch that was clicked draws no ring; one reached by Tab does. Under the presets
     that state a trigger nothing changes. The theme-drawn controls keep the connector's own
     reading of "followed a key" (the input kind when the focus arrived, kept until the focus
     moves), which is what Breeze and WinUI do (`docs/platform-facts.md`,
     `focus_ring_keyboard_only`).
   - The tests of `CN/src/widgets/tests.rs` that rest on the old fallback take the new one
     (the specification's U2 names each): a test that focuses such a control without a key
     under an unstated trigger presses a key first from now on (the adwaita branch of
     `every_focused_control_draws_the_ring` is one); and
     `a_control_focused_without_a_key_shows_no_ring_where_the_theme_says_keyboard_only`, in its
     case of an unstated trigger, expects no ring on the theme-drawn controls it covers and a
     ring on the slider.
2. **`FocusBand` stays as it is.** Text fields, `Select` and `Combobox` still draw the band on
   any focus while `Theme::focus_ring` is on, so under a keyboard-only theme the plugin is still
   what keeps a clicked text field without a band. Its documentation names the controls it
   still governs.
   - *Remove it, now that upstream is keyboard-only?* Upstream is so for five controls; a
     clicked text field under kde-breeze would get the band back.
3. **Two things the connector can no longer do are stated as limits and go to the backlog as
   one upstream request**, in the place of the part of request (4) that is met:
   - Under a theme that says `Always`, upstream's five controls draw no focus look after a
     click. `is_focus_visible` is private to gpui-component and reads the window's input kind;
     no setting, style or plugin reaches it.
   - Upstream's keyboard focus look on those five ends at the next pointer move, on both
     engines, while the focus stays where it is. Breeze and WinUI keep the ring until the focus
     moves; GTK hides it after 3 s and Compose at the next press or scroll; for AppKit no source
     was found (`docs/platform-facts.md`, `focus_ring_keyboard_only`). So under kde-breeze and
     windows-11 upstream's look ends sooner than the platform's. The request: let the
     application decide whether a focused control shows its focus look, so that a theme's rule
     (any focus; a key's focus kept until it moves) can be followed.
   - A third difference is smaller than before and stays inside a limit the README already
     states. Upstream reads the last input, not how the focus arrived: a control that was
     clicked shows its focus look at the next key press, whatever the key (seen in the probe
     tests, §1.8). Under a keyboard-only theme the band is off for such a focus, so what
     shows is the 1 px line or border in `ring`; before `0.13.0` that line showed at the
     click itself. The request above covers it.
   - *Draw the ring ourselves round upstream's controls?* The connector has no element round
     an application's `Button`; a plugin of `Root` knows the focus handle, not the control's
     bounds or shape.
4. **The statements S3 and S4 are rewritten, and the band's test (S6) takes its decided
   form**: the pointer-move step is asserted where the plugin's rule still decides the painted
   band (a text field focused by a key), and for the switch the test states upstream's rule (no
   band after a pointer move, with its citation), so a later upstream change is seen.
5. **The flat button's focus line in Widget Info (S5) changes its rule, not only its words.**
   `flat_focus_stroke` reports where what upstream draws differs from what the theme states.
   What upstream draws is now: after a key press, the look as before; for a focus that
   followed no key, nothing. So the colour comparison for `FOCUS_VISIBLE` stays, and the
   trigger comparison turns round: a line is reported where a rule states a visible stroke for
   `button.body(FOCUSED; variant=Flat)`, which upstream no longer draws, and no longer where
   that state gives none. The test's cases follow: a rule for `FOCUS_VISIBLE` alone whose
   colour is the one drawn gives no line.
6. **The showcase states and tests row 1 and row 2**: the `Button`'s and the `Toggle`'s Widget
   Info say that the focus look follows a key press and ends at the next pointer move, and a
   test finds a toggle's focus mark after a key press and none after a click or a pointer
   move. The two
   icon-only toggles get a tooltip each, which is what names them for assistive technology
   since `0.13.0`; the info says where the name comes from.

### H6 — The unchecked border

Upstream's check box and radio are out of the connector's reach as before (README, *Limits*);
only the token changed. The three colour claims and the README's sentence name
`muted_foreground`; the backlog's entry is brought up to date (still no token of its own for
the border). The connector's theme-drawn check box and radio, the default with the `widgets`
feature, draw the theme's own border and are not affected.

### H7 — `selection` leaves the restored colours

Upstream keeps a stated `selection`, and the connector always states one. So:

- *(a) `selection` is taken out of the restore*: `CappedNatives` holds the selected row's two
  colours, `SELECTION_ALPHA_CAP` goes, and the documents (S8) say that `list_active` and
  `table_active` are restored where they hold upstream's cap of 0.2. The tests S8 names assert
  what `0.13.0` does: after a theme change `selection` is the native colour as given, and the
  two row colours are capped until the restore; the helpers and names that say "three" say
  two.
- *(b) Leave the code; it finds nothing to restore.* Its documentation would describe a cap
  that no longer exists, its test fails, and it keeps a rule an application has to know (an
  override of `selection` must differ from the native colour at 0.3) for no effect.
- **(a).** Less code, and the README's rule for overrides shrinks to the two row colours. The
  colours are still written directly, not through upstream's `apply_config`: that path caps the
  two row colours.

### H8 — Popups beyond the window (GPUI Fast)

The connector has nothing to map: no theme value is read, and gpui-component offers no switch.
The decisions are about the showcase and its statements.

- **The statements S10 and S11 are corrected** to say what holds on each engine.
- **The showcase's own menu-bar popup stays a plain layer.** *Opt it in on GPUI Fast, as
  upstream's `AppMenu` popup is?* It would need the closing listener inside the layer
  (`GF22 fast/beyond_window/mod.rs:191-193`) and a second code path that only a test with a
  simulated popup room could reach; at the showcase's 1280 × 720 the menus fit in the window,
  so the difference shows only in a window made too small for them. Recorded in the backlog.
- **A look on GPUI Fast, on this desktop, made on 2026-12-09** on the trial's build (§1.7):
  the showcase built with `gpui-fast`, run with the pointer held over a control with a
  tooltip, held over the hover card's sample, pressed on the popover's sample (gpui-base
  opens it on the press, `GB13 popover.rs:411`), and with its Theme menu open; each captured
  as the window, and the hover card, the popover and upstream's tooltip also as the screen
  round the window. No test can replace it: the test window has
  no popup host unless a test simulates one (`GF22 fast/beyond_window/test_host.rs:1-4`),
  CI's GPUI Fast legs run in test windows, and the screenshots are of the default engine.
  This desktop is a Wayland session, where the compositor places the popup
  (`gpui-fast-linux 0.1.22 src/fast/popup_host/wayland.rs:1-19`).
  - What it showed: the showcase starts and draws on GPUI Fast `0.1.22`. Upstream's popover,
    hover card and `Button::tooltip` tooltip are each on a surface of their own beside their
    trigger, also where they would fit in the window, and take the theme's colours. The
    tooltips the showcase builds through gpui's own `.tooltip()` and its menu-bar popup are
    drawn in the window. It found no defect of the showcase.
  - A capture of the window leaves a popup's own surface out. The release's captures are of
    the default engine and of a page at rest, so none is affected; the backlog records it
    for whoever captures a GPUI Fast window.
  - The showcase's command line holds or presses a pointer and opens its own menus; it cannot
    click, so a `Select`'s list, a context menu and the date picker's calendar were not
    looked at. They are upstream's code with upstream's tests (`GC13 select.rs`,
    `time/date_picker.rs` and `menu/popup_menu.rs` each test their popup with a simulated
    room), and the showcase adds nothing of its own to them: its pointer shield is on only
    in a capture or dump run that holds no pointer, and it builds no submenu. *A test of the
    showcase with a simulated popup room?* It would repeat upstream's tests on the test host
    and show nothing of a real desktop.

### H9 — `0.13.0`'s new parts: shown, stated or recorded

The rule is `0.8.1`'s (`docs/archive/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`, K6): a new drawn part with theme-coloured visuals is
shown and tested in the showcase with Widget Info; a part that reuses a drawing path already
shown, or takes only the caller's values, is stated on the existing widget's info or recorded
here.

| Row (§1.3) | Decision | Options weighed and the reason |
|---|---|---|
| **1, 2** | **State and test** (H5, item 6). | On by default on samples already shown. |
| **4. Settings sidebar** | **State and test**: the `Settings`' Widget Info gains the sidebar's keys and its focus row (`ring`; the band while `Theme::focus_ring`), and a test moves into the Layout page's `Settings` by Tab and finds the row's mark in the claimed colour. The sidebar sample's info gains the ellipsis. *As built:* the focus row is stated in text (`ring` named), not claimed; the test finds the mark in `ring`. | On by default in both `Settings`. *Rebuild the sidebar sample on `SidebarMenu`, to show the keys there too?* The `Settings` already show them; the sample would change for no new drawing. |
| **5. Several sort keys** | **Show**: the Data page's table turns `multi_sort` on, its Status column becomes sortable beside Role, and its delegate sorts by the keys in order (`perform_multi_sort`); Widget Info notes the priority number (in the header's text colour) and claims the control's keyboard-focus fill (`secondary_active`); a test clicks Status's sort control and Shift+clicks Role's and finds the rows in that order of keys, a second finds one glyph more in each of the two headers, in the header's colour, and a third finds the fill after the control has the keyboard focus. | A new drawn part with a theme colour, drawn nowhere else. *Keep the one sortable column?* A single key would show a lone "1", and the info's "Shift+click adds a key" could not be tried on the sample. The Data table is the gpui showcase's own (the shared list holds the chrome and the Basic page), so a second sort icon in its header changes no comparison, only its capture. The sort controls become Tab stops, which is upstream's behaviour for such a table and is stated in the info. |
| **6. Frozen rows, `th_bg`, `Table::id`** | **Record.** | Frozen rows are body rows drawn by the body's path; `th_bg` is the caller's colour; `Table::id` draws nothing. |
| **7. `InputToken::label`** | **Show**: one labelled token beside the Inputs page's token input, selected, with the chip's claims and a test of its fill. | One more instance of a path already shown, so a note would do; as with `Kbd::label` in `0.8.1`, a sample costs a few lines and shows the selected look, which the in-input chip shows only while the caret selects it. |
| **8. Inlay hints** | **Show**: the Typography page's code editor gets a provider with a fixed list of two hints for the sample text, a type after a `let` name and a parameter name in a call; Widget Info states the colour (`muted_foreground`), the font and that a hint has no fill; a test finds a hint's text painted in the claimed colour. | A new drawn part in a theme colour. *A real language server?* It would make the sample depend on the machine; a fixed list shows the same drawing, as the spell checker's fixed list does. The provider's type is `lsp_types::InlayHint`, which upstream re-exports only in part, so the showcase names `lsp-types` (`0.97.0`, the version both GPUI Kit crates require and the lock already holds) as a dev-dependency. |
| **9. Diagnostic tags** | **Record.** | Opt-in through a caller's diagnostics, and neither look reads a theme value: the fade is a literal, the strike takes the text's own colour. The showcase's editor shows no diagnostics; its one diagnostic-drawn part, the misspelling's underline, is unchanged. |
| **10, 11. Footnotes and scripts** | **Show**: the Markdown sample gains one line with a subscript, a superscript and a footnote reference, and the footnote's definition; Widget Info states the reference's link colours and the scripts' literal size and offsets; a test finds the reference painted in the link colour. | The footnote reference and its list are new parts in the theme's link colours. Two lines of sample text show three of the notes' Markdown items. |
| **12, 13. Inline tags, `align`, `<dt>` and `<dd>`, the broken image** | **Record.** | Each reuses a look the sample already shows (inline code, a link, body text) or is a literal layout. A broken image would put a failed load into a page that is captured for the release. |
| **14, 17, 17b, 19, 24** | **Record; measured** (§1.7): the Typography page's table and text did not move, the bar chart's bars are a tenth shorter, the Sankey chart's links are in their chart. The CHANGELOG names the Sankey chart, whose links `0.8.1`'s showcase drew over the top of the Charts page. The bar chart's Widget Info is read for a statement about its scale and corrected where it has one. Row 19 was not measured at another rem. | No new theme value. The release's captures could not show any of it: they are of the Basic page. So the pages were compared now, at rest, and the comparison is made once more on the built branch, before its last push where the desktop is free and before the close-out in any case (the plan's last look), which is also where the new samples are looked at. *Leave it to the tests?* They pass on `0.13.0`, and none of them saw row 25. |
| **25. The description list's label cell** | **State, test and report**: the `DescriptionList`'s Widget Info says that since `0.13.0` a label cell is as tall as its own text, so its fill and its divider end short of a row that a taller value makes; a test holds that statement, so that it fails and the statement goes when upstream repairs the list; the backlog gets the report for upstream, not sent. | The connector cannot reach it: the label is an inner box of `DescriptionList`, and the rule is the layout engine's. *Work round it in the sample* (a value in the label's text size, or a stated row height)? It would hide upstream's defect in the one place a reader looks for what gpui-component draws, and an application's own list would still show it. *Leave it unsaid?* The showcase would show a gap its Widget Info does not explain. |
| **15. Revealing a setting** | **Show**: the Layout page's `Settings` gives one item an id, and a button above the sample reveals it. The showcase then owns the sample's `SettingsState` and hands it to `Settings::state` (`GC13 setting/settings.rs:141`), where today the `Settings` keeps its own; Widget Info claims the tint (`selection` at its opacity, the corner `radius`, the two durations); a test reveals the item and finds the tint in the claimed colour. | A new drawn part in theme colours and theme timings. The Preferences sheet, the showcase's own chrome, is left without it. |
| **16. Step buttons at a bound** | **State and test, where the showcase draws it**: the Preferences sheet's Widget Info (`preferences_settings`, its text scale line) says that the field's step button is disabled at its bound, the glyph `muted_foreground` at half, and a test holds the behaviour: at a text scale of 1 a click on minus changes nothing, a click on plus raises the scale. No test reads the glyph's colour: a test window draws no upstream icon, and gpui records no sprite's colour; the claim's line is the gate's. The number input's Widget Info and `number_input`'s doc say the same of a field with bounds. No sample change. | On by default where bounds are stated, and the Preferences sheet states them. The Inputs and Basic samples state none, and the theme-drawn sample draws its own step buttons; a bounded sample whose disabled step button follows the theme's disabled colours is its own small piece of work: backlog. |
| **18** | H8. | |
| **20, 21, 22, 23** | **Record**; the `TitleBar`'s info gains `window_controls(false)`. | Opt-in, caller-supplied, or behaviour without a drawn value. The showcase builds no submenu and shows no picture in an avatar; neither is new. |

No new widget: the coverage gate passes without a new sample or exception. A test that reads
a text's colour (rows 5, 8, 10) runs in the GPUI Fast form alone, where the scene holds the
painted glyphs, as `0.8.1`'s `LiveRegion` test does.

### H10 — What `0.13.0` lets the theme reach

Nothing new. No theme field, token or style hook is added (§1.3). The two changes that touch
what the connector already does are H5 (the fallback trigger) and H7 (the restore). The three
candidates were weighed and refused:

- *`TooltipDefaults::with_move_transition`*: the model states no rule for a tooltip that moves
  between neighbours, and no platform fact was read for it. The connector keeps installing the
  show delay and leaves an application's setting alone. Recorded.
- *`TitleBar::window_controls(false)`*: an application's choice, not a theme value.
- *The reveal tint's `selection`*: the connector writes that token already.

### H11 — The lint list

- `SliderState::set_min`, `set_max` and the builders `min` and `max` get **no entry**. Each
  panics only under a logarithmic mapping, and the only way into one is `SliderState::mapping`,
  which is on the list (its deprecated alias `scale` fails every `-D warnings` build). An entry
  for `min` and `max` would flag every slider the connector and the showcase build. The
  header's sweep record says so.
- `SettingsState::reveal_item` gets **an entry**: a debug build panics on the caller's input
  (two items with the revealed id), which is what the list holds for `shape_line` and
  `DiffFile::excerpts`. The function does not panic itself; the `Settings`' next render does,
  and the entry's reason and the header say so. The showcase's one call (H9, row 15) carries an `#[allow]` with its
  reason, the sample's single id, as its one call of `shape_line` does.
- The reasons keep their lines: each names the version it was read at. The header records the
  sweep for `0.13.0`, and the planted-call count is redone in the three clippy forms.

### H12 — Cited lines, and the statements that only name a version

- The 112 colour claims and 22 prose citations the gates refuse are re-pointed from a line map
  `0.12.0 → 0.13.0` of the cited files, made without cargo (it is made: §1.8). A citation whose line only moved
  takes the new line; one inside a changed hunk is read again and its claim corrected (S7's
  three are known; the map finds any other). The gates then check every claim.
- The fallback stack's test takes the two new versions and line ranges (S12).
- The showcase cites lines of the connector's own source too, which the gates read in the
  working tree. In `SC/info/`: 134 citations of a line of `CN/src/colors.rs`, 50 of
  `widgets/checkbox.rs`, 26 of `widgets/switch.rs`, 7 of `mapping.rs`, 4 of
  `widgets/mod.rs`. In `SC/tests.rs`, as the citations its tests expect an info to carry: 35
  of `widgets/checkbox.rs`, 28 of `widgets/switch.rs`, 2 of `widgets/mod.rs`. H5 and H7
  change those five files. The unit that changes them re-points what its own edits moved, in
  both places and in the same commit, so that the gates' failing claims stay the upstream
  ones the line map covers. *Leave them to the citations' unit?* Its map is of upstream
  lines; it would meet up to 286 citations it has no list for.
- A comment or document that cites an upstream line with its version stays as written: it is
  true of the version it names. It is rewritten only where this move changes what it says (S3,
  S4, S8, S9, and the manifest's comments on the pins and the engine's `cfg` lines).
- S15's version statements move with the manifest; `docs/COMPATIBILITY.toml` and the README's
  "Verified against" line are the compatibility run's, in K.

### H13 — The lock, the audit and the refresh

- This move's lock change is the trial's: the GPUI closure and what it brings (§1.2). The
  `jiff 0.2` and `1.0` pair is upstream's own split and is accepted.
- **The audit is repaired first, before this move's first unit, as a commit of its own**: `serde`, `serde_core`,
  `serde_derive` and `serde_json` are updated alone, since the gate's audit step is red today
  on the branch as it stands, and the egui plan's rule for an advisory before the close-out is
  exactly this (that one crate updated in the unit at hand; here four packages, since
  `serde 1.0.230` pins its `serde_core` exactly and the yanked three go together). In
  `.cargo/audit.toml` the entry for `chrono` (RUSTSEC-2026-0543) is removed, as the file's own
  rule says, since `chrono` leaves the lock; the four other reasons that name GPUI Kit versions
  are derived again from `cargo tree -i` on the new lock.
- The gate's step cache keeps a list of the registry build code it has reviewed, by name and
  version (`CACHE_REVIEWED_REGISTRY_CODE`), and runs a step in full where its reach holds
  one the list does not name. The audit repair moves four that it names, all in
  native-theme's reach. Their build code was compared with the reviewed versions (nothing new
  outside what the list's comment allows), so the repair's commit brings the four entries
  with it. *Leave the list to the close-out's refresh*, as the egui plan does for its own
  moves? Nothing would fail, but every gate of this move would run native-theme's cached
  steps in full, for a comparison that takes minutes and is made already. The GPUI closure
  moves no package the list names.
- *Take the release's whole refresh now instead* (53 lines of moves on 2026-12-09)? The refresh
  is one step of the close-out, with its own gate and the step cache's reviewed list; taken
  here it would be mixed into the move's diff and repeated at K anyway, since K is days later.

### H14 — Manifests, documents, scripts, assets

- `CN/Cargo.toml`: the four requirements, the comments that explain them, the minimum Rust's
  measurement, and the dev-dependency `lsp-types` (H9).
- `CN/README.md`: the compatibility table, the quick start (H3), the setup rules, the
  features table's engine row, the keyboard-focus paragraph and the limits (H5, H6), the
  overrides recipe (H7), the image note (H15).
- `CHANGELOG.md`, under the existing `[Unreleased]`: **breaking**, the connector requires GPUI
  Kit 0.13.0 (gpui-pre 0.3.16; GPUI Fast 0.1.22), and how an application on 0.12 stays on
  `=0.8.1`; the fallback trigger of the theme-drawn check box, radio and switch (H5); the
  restore that covers two colours (H7); the limit a user meets in gpui-component's five
  controls, whose focus look follows a key press only (H5, item 3); the showcase's new samples
  (H9); and, as fixed, the
  Charts page's Sankey links (row 17b). No migration section.
- `ROADMAP.md`: the v0.8.2 entry gains the GPUI Kit paragraph.
- `docs/todo.md`: the entries §1.5 names, each with a dated `0.13.0` line; new entries for
  H5's request, H8's menu-bar popup and what a capture of a GPUI Fast window leaves out, H9's
  bounded number sample and its report on the description list (row 25), H10's tooltip
  transition, and the theme-drawn vertical separator's height in a row as tall as its content
  (§1.7; older than this move: its doc says it from this release on, and whether the line
  should stretch by itself is the backlog's, since a row wants that and a column does not).
- `scripts/check_release.sh`, `scripts/check_msrv_floor.sh`: the comments that name versions.
- **The close-out K** (the egui plan's, once for both moves) gains this move's share: the
  three documents archived with the egui move's; the compatibility run, which rewrites the gpui
  stamp; in the asset run the gpui captures, which are of the Basic page, compared with
  `0.8.1`'s: by the page comparison (§1.7) nothing on that page moved, and no unit of this
  move changes it at rest, so a difference is root-caused before the assets are kept; `trial/gpui-kit-0.13` deleted with the
  egui trial branch.

### H15 — Images in the atlas (S9)

Both engines now free an image's atlas tiles once its last handle is dropped and no frame paints
it. The connector's advice and the showcase's code are for the case that stays: a handle the
application still holds.

- **The README's advice stays, reworded**: an application that replaces rasterized handles and
  drops the old ones needs no call; `App::drop_image` frees a tile at once, and is still the
  way where a handle is kept. The docs in `CN/src/icons.rs` say the same and cite the
  `0.3.16` and `0.1.22` lines.
- **`release_sources` stays as it is**, with its doc corrected. *Remove its `drop_image`
  call?* It would change when the showcase's tiles go (at once, or when the last handle goes)
  for no gain, and `remove_asset`, its other arm, is not covered by the engines' change.

## 3. Cost and risk

- **Size.** Smaller than `0.8.1`'s move: no new widget, no new feature of the connector, no
  change to the minimum Rust or CI. The code is the port (measured: two showcase files and two
  doctests), two small changes in the connector (H5 item 1, H7), five showcase samples with
  their info and tests (H9), the citations (H12), and the documents. By the `0.8.1` ledger,
  where a unit of this kind took an `implement` agent 15 to 45 minutes, a quick gate 8 to 14
  and a whole one 27 to 38, about six and a half to ten hours of build before the shared close-out (the
  plan, §4). *As built:* under three hours (17:10 to 19:55 on 2026-12-09, the plan's §4).
- **What a build could refute.** (1) That the showcase runs as before with the after-open work
  in a task: the layout dump, the held pointer and the screenshot are what the release's
  captures and the parity gate are made of. The trial compiled it; it was then run on this desktop on
  the trial's build, on both engines (§1.7), and the default engine's run is repeated on the
  first unit's build.
  (2) That the port runs on macOS and Windows: the screenshot workflow after the first push.
  (3) That the samples with new state can be built as described: shown by the probe tests
  (§1.8), for the inlay hints, the sort keys and the revealed setting.
- **Risks.** macOS and Windows were not compiled or run: CI's jobs at the first push are the
  first compile (on GPUI Fast), the screenshot workflow the first run. Pixels were measured at rest, under one preset, on the default
  engine (§1.7), and every page's whole scene in test windows under five presets on both
  engines (§1.8); in the states a pointer or a key makes nothing was compared, and
  `taffy 0.16.1`'s rule (row 25) could move a box there; the tests that read geometry pass. The moved citations were read in both versions by the line map
  (§1.8); what is painted at them was not looked at.
- **What reaches the other crates.** The move changes no file of `native-theme`, of the egui
  and iced connectors or of their showcases. Two lock changes reach them: the audit repair
  (H13) moves `serde`, `serde_core`, `serde_derive` and `serde_json`, which every crate of the
  workspace uses, so the other crates' tests are run where it is made, beside U1's gate, and
  again in the whole run before the first push; and of what
  the GPUI closure brings, only `jiff 0.2` with its four parts and the two `d3d11` crates are
  new packages, all inside the gpui connector's tree.

## 4. What is decided, and what is the maintainer's

Decided here, from the sources and the measurements: H1 to H15.

The maintainer's:

- Approving this rationale, the specification and the plan.
- The desktop left alone during the two looks still to make (the default engine's on the
  first unit's build; the pages on the built branch), each announced, a few minutes.
- After K, as in the egui plan: the capture window of the asset run, dating the CHANGELOG
  entry, the release commit, the release's title and notes, `scripts/publish_release.sh`.

Nothing is posted upstream by this move; H5's request is a backlog entry.

## 5. What was checked, and what was not

Checked: the five upstream crates' diffs as §1.1 states them (the four platform crate families
in kind); every public item that changed, against the connector and the showcase; the backlog
entries that name upstream code; the trial's compile, tests, lints, minimum Rust, audit,
coverage and dependency graph; Rust `1.99.0` on both engines; the connector's focus and restore
code, read for H5 and H7; the showcase on the screen on both engines, GPUI Fast's popover,
hover card and tooltip, and every page at rest against `0.12.0` (§1.7); every moved citation
in both versions, and the six things the build would have found out first (§1.8).

Not checked: a window or a pixel on `0.13.0` beyond §1.7 (its last item lists what it left
out); macOS and Windows, compiled or run; the release
check behind its first gpui test step, but for the documentation build (semver-checks, the
outdated check); what `taffy 0.16.1` changes in a layout result in a hovered, focused or open
state (at rest §1.8 compared every page; the tests that assert geometry pass); whether a
capture of the main window includes a popup's own surface on macOS or Windows (on this
desktop it does not); on GPUI Fast on a
real desktop, a `Select`'s list, a context menu and the date picker beyond the window, which
the showcase's command line cannot open (H8); whether
a macOS-only line of the port compiles: the gate checks nothing of the gpui showcase for
another target, so CI's macOS job at the first push is its first compile (the specification's
U1 keeps those lines to two calls and a block every build type-checks).

## 6. Out of scope

The release's refresh, V and K beyond this move's share (the egui plan's); GPUI Kit `0.14`;
any change to `native-theme`'s model, presets or readers; a theme route for a tooltip's move
transition; the editor's language-server parts other than inlay hints (completions, hover,
code actions, diagnostics), which the showcase has never shown; an upstream issue or pull
request; the iced connector.
