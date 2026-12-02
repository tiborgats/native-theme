# v0.8.1 (GPUI Kit 0.12.0 & KDE Breeze polish): rationale

Status: written 2026-12-01 against `main` at `e8c07e7c4` (the `v0.8.0` tag), after a trial
build on GPUI Kit `0.12.0` (§1.7) and offscreen Breeze probes (§1.8) that day. It
extends `docs/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`, which the maintainer approved on
2026-11-29 and which stays as written: its decisions D1 to D12 are kept, amended only where
K5 says so. The GPUI Kit `0.12.0` part (K1 to K10) was checked on 2026-12-01 by three
first-pass reviews and one confirming check; later the same day the maintainer asked to fold
KDE Breeze follow-ups of issue #4 into `0.8.1` (§1.8, K11 to K16). A second check that day
re-read the whole batch (three reviews), re-measured every Breeze value of §1.8
independently, since the first probes' scripts and outputs had not been kept, and measured
five open points of §1.7; K12, K14, §1.8 and several statements changed with it. A third
check read the final text end to end (two reviews) and measured Rust `1.99.0`, two
feature combinations and a full `cargo update` (K17). Approved by the maintainer on
2026-12-01, with the specification and the plan. The specification
(`docs/todo_v0.8.1_gpui-kit-0.12.0-spec.md`) and the plan
(`docs/todo_v0.8.1_gpui-kit-0.12.0-plan.md`) are written from both rationales, so the
builder reads neither. Built on 2026-12-01 (`v0.8.1-rc1`, `9d0430d9e` and `394d5c6be` to `90c794351`) and
checked again after the build on 2026-12-02: a statement the build found false is
corrected in place, and what the build settled otherwise is marked *As built*.

Names used below. `GC`, `GB`, `GP`, `GF` are the `src/` directories of `gpui-component`,
`gpui-base`, `gpui-pre` and `gpui-fast` in Cargo's registry, at `0.12.0`, `0.12.0`, `0.3.15`
and `0.1.20` unless a citation names another version. Upstream lines carry their crate
version so they do not drift. `CN` is `connectors/native-theme-gpui`; `SC` is
`CN/examples/showcase-gpui`. Repository files are cited by path and symbol or quoted phrase,
never by line number. "The 0.11.0 rationale" is the document named above; its D, S and row
numbers are used as it defines them.

## 0. What this document is for

GPUI Kit `v0.12.0` was released on 2026-11-30, the day `native-theme` `v0.8.0` was released
on GPUI Kit `0.10.0`. The work on `0.8.1` had not started: no branch, no code, two documents
for `0.11.0` (the approved rationale and a specification under check). The maintainer asked
on 2026-12-01 that `0.8.1` cover `0.12.0`, its new components and settings included, in the
connector and in the showcase.

This document records what `0.12.0` changes over `0.11.0`, decides what `0.8.1` does about
each change, says how each decision of the 0.11.0 rationale stands, and decides which of the
remaining KDE Breeze polish items from issue #4 (`docs/todo.md`, *KDE: what 0.8.0's KDE unit
left open* and *A menu's shortcut text*) belong in `0.8.1` (K11 to K16). The standing upgrade
bar is unchanged (the 0.11.0 rationale, §0, items 1 to 4); in addition, `native-theme` stays
semver-compatible for a patch release (`0.8.0 → 0.8.1`) and stays on Rust `1.88.0`.

Three findings of the trial build decide more than any drawn part, and are stated first so
they are not missed:

1. **GPUI Kit `0.12.0` needs Rust `1.100.0`.** Both cores use two standard-library items
   stabilized in Rust `1.100.0` (2026-11-12). The connector's minimum Rust rises from
   `1.95.0` to `1.100.0` (K2).
2. **The GPUI engine is a Cargo feature upstream.** A GPUI Fast application can now build
   without upstream GPUI; the connector has to choose whether it lets it (K3).
3. **The shared lock breaks `native-theme`'s own minimum-Rust check.** `gpui-component
   0.12.0` requires `notify 9.0.0`, whose `notify-types 2.3.1` declares Rust `1.91`, and
   `native-theme`'s `watch` feature shares that crate at Rust `1.88` (K4).

## 1. What was read and measured

### 1.1 Sources

- Upstream release notes for `longbridge/gpui-kit` `v0.12.0`
  (`github.com/longbridge/gpui-kit/releases/tag/v0.12.0`).
- Complete file-by-file source diffs of the unpacked crates in Cargo's registry, each read
  in full by one reader per lane (gpui-component; gpui-base; the cores), with the
  repository searched for every changed symbol. Changed lines are counted as
  `grep -c '^[+-][^+-]'` over `LC_ALL=C diff -ruN`:
  - `gpui-component` `0.11.0 → 0.12.0`: 69 modified files, 1 new (`live_region.rs`),
    6,616 changed lines.
  - `gpui-base` `0.11.0 → 0.12.0`: 46 modified files, 5 new (`input/base/spelling.rs`,
    `input/editor/display_map/spacer_map.rs`, `input/editor/line_decorations.rs`,
    `input/editor/spacers.rs`, `value_mapping.rs`), 7,263 changed lines.
  - `gpui-kit`, `gpui-kit-assets`, `gpui-component-macros` `0.11.0 → 0.12.0`: `src/`
    identical; `gpui-kit`'s and `gpui-kit-assets`' manifests change (§1.2).
  - `gpui-pre` `0.3.14 → 0.3.15`: 19 modified files, 4,336 changed lines; of its
    sub-crates `-apple`, `-linux`, `-macos`, `-macros`, `-sum-tree`, `-util`, `-web`,
    `-wgpu` and `-windows` change (1,851 changed lines together), the others are identical.
  - `gpui-fast` `0.1.19 → 0.1.20`: 37 modified files, 2 new (`fast/taffy.rs`,
    `fast/tests/font_resolution.rs`), 5,693 changed lines; of its sub-crates `-apple`,
    `-linux`, `-macos`, `-macros`, `-web`, `-wgpu` and `-windows` change (2,303 changed
    lines together); `-platform` and `-scheduler` are identical.
- **Theme structs:** `GC/theme/theme_color.rs`, `GC/theme/schema.rs`, `GB/theme.rs` and
  `GB/theme_tokens.rs` are byte-identical to `0.11.0`. **`0.12.0` adds, removes and renames
  no `ThemeColor`, `Theme`, `ScrollbarTheme` or `ResizableTheme` field.**
- **Widget catalogue:** `scripts/check_widget_coverage.py`'s own discovery functions, run on
  `0.10.0`, `0.11.0` and `0.12.0`: with today's rule 159 + 9, 157 + 3 and 157 + 3; with
  `Element` in the rule (D7) 159 + 9, 159 + 9 and **160 + 9**. The one new widget is
  **`LiveRegion`** (`GC/live_region.rs:40`), which implements `Element` only, so today's
  rule does not see it.
- The standard library's documentation and release notes for the two items of K2
  (`doc.rust-lang.org/stable/std/mem/struct.DropGuard.html`,
  `doc.rust-lang.org/stable/releases.html`, read 2026-12-01).
- Repository inspected at `e8c07e7c4`; the 0.11.0 documents were written against
  `1d52741c9`, and what changed between the two means for them is in §1.6 and K5.

### 1.2 Dependency, lock and breaking-change audit

Compile results are the trial build's (§1.7); the rest is read from source.

| Upstream change in `0.12.0` | Impact on `native-theme-gpui` and `showcase-gpui` |
|---|---|
| `gpui-kit`, `gpui-component`, `gpui-base`, `gpui-kit-assets`, `gpui-component-macros` → `0.12.0`; `gpui-pre` pinned `=0.3.15` (was `=0.3.14`); `gpui-fast` floor `0.1.20` | One more breaking public-dependency bump over `0.11.0`'s. `gpui-fast 0.1.20` keeps `gpui-fast-scheduler` (`^0.1.20`). `image` stays `0.25.1` in both cores, compatible with the connector's `0.25.10`. |
| **Both cores use `std::mem::DropGuard`** (`gpui-pre 0.3.15 src/app.rs:7, :3794, :3802`; `gpui-fast 0.1.20 src/app.rs:8, :3809, :3817`) **and `str::trim_prefix`** (`gpui-pre-macros 0.3.15 src/derive_inspector_reflection.rs:169`, `gpui-pre-linux 0.3.15 src/linux/platform.rs:1692`, the same lines in `gpui-fast-macros` and `gpui-fast-linux 0.1.20`); no crate declares a `rust-version` | **Fails on Rust `1.95.0`** (trial build, both cores: E0658, `trim_prefix_suffix`, in `gpui-pre-macros` and `gpui-fast-macros`). Both items are stable since Rust `1.100.0` (the standard library's documentation and the `1.100.0` release notes). See K2. |
| **The engine is a feature:** `gpui-pre` is a default feature of `gpui-kit`, `gpui-base`, `gpui-component` and `gpui-kit-assets`, and their `gpui` dependency is optional (`gpui-kit 0.12.0 Cargo.toml.orig`, `[features]`); `gpui-base` refuses to compile with neither engine (`GB/lib.rs:7-10`); with both on, GPUI Fast is the engine (`gpui-kit 0.12.0 src/lib.rs:100-103`, `GB/lib.rs:11-12`) | `CN/Cargo.toml` takes `gpui-kit` with `default-features = false`, so without a change `gpui-kit` has no engine. With `features = ["gpui-pre"]` added there, everything compiles as on `0.11.0` (trial build). See K3. |
| `gpui-kit`'s new default feature `web-threads` (Web Worker threads on wasm; `gpui-kit 0.12.0 Cargo.toml.orig`) | None on native targets (upstream's notes). The connector leaves it off as it leaves `x11` off (D5): an application's own `gpui-kit` dependency decides. |
| `gpui-component 0.12.0` requires `notify 9.0.0` (`0.11.0` shared `native-theme`'s `8.2.2` in the lock), which requires `notify-types ^2.3.1`; `notify-types 2.3.1` declares `rust-version = "1.91"` | `native-theme`'s `watch` feature takes `notify 8.2`, which requires `notify-types ^2.0.0`. One lock holds one `2.x`, so the workspace's lock moves `notify-types 2.1.0 → 2.3.1` and **`cargo +1.88.0 check --locked` refuses `native-theme` built with `watch`** (trial build). A gpui application with `watch` also builds two `notify`s. See K4. |
| `gpui-pre 0.3.15` and `gpui-fast 0.1.20` move `resvg`/`usvg` `0.46 → 0.49` (and `tiny-skia-path 0.11 → 0.12`), which bring `fontdb 0.24.0`, `harfrust 0.12.0` and `base64 0.23.1` | New duplicates in a gpui application's graph: `fontdb 0.23.0` (cosmic-text 0.19, `native-theme`) beside `0.24.0`, `harfrust 0.5.2` beside `0.12.0`, `base64 0.22.1` beside `0.23.1`; `resvg 0.49` replaces `0.46` beside `native-theme`'s own `0.50`. Gone: the duplicates of `imagesize`, `png`, `tiny-skia` and `tiny-skia-path`; `itertools` is down from three versions to two. Upstream's own graph holds both `fontdb`s, so no choice of `native-theme`'s removes the pair; recorded in the backlog's dependency entry (K10). |
| AccessKit `0.25.2` in `gpui-pre 0.3.15`; `gpui-fast 0.1.20` stays on `0.24.0` | `gpui::accesskit` is a different AccessKit on each core. Every item the connector and its tests use (`Node::new`, `role`, `set_disabled`, `toggled`, `Toggled`, `Action`, `Orientation`, the `Role` variants) exists under the same name in both; the trial build compiles on both. |
| `PopupMenuItem::Item` gains `danger`, `PopupMenuItem::ElementItem` gains `accessibility_label` (`GC/menu/popup_menu.rs:45-62`); `<InputMode as InputModeKind>::Extras` is `TextareaExtras` (`GB/input/base/kind.rs:398`) | 0 use sites: the showcase builds menu items with `PopupMenuItem::new` and names none of the input-mode types. |
| Not in the notes: `Dialog::title`, `AlertDialog::title` and `AlertDialog::description` take `impl IntoElement + 'static` (`GC/dialog/dialog.rs:448`, `GC/dialog/alert_dialog.rs:173, :185`); `Tree::context_menu`'s builder gets `Context<PopupMenu>` (`GC/tree.rs:61-63`); `Animation` gains a public field `steps` (`gpui-pre 0.3.15 src/elements/animation.rs:30`) | The showcase's composed dialog titles compile (trial build); 0 use sites of the other two (`Animation::new` only). |
| `SliderScale` and `SliderState::scale` deprecated for `ValueMapping` and `SliderState::mapping` (`GB/slider.rs:130, :262-284`) | 0 use sites; the default linear mapping maps as before (`GB/slider.rs:338-341`). |
| `gpui-fast`-only test code: the `Shadow` fields (the 0.11.0 rationale, §1.2) | Unchanged at `0.3.15` / `0.1.20`: the same 10 errors in the same places (trial build). |

### 1.3 What `0.12.0` adds or changes that draws

Rows continue the 0.11.0 rationale's numbering (its rows 1 to 13 stand; their lines at
`0.12.0` are in the specification). "On" means an application gets it without calling
anything new.

| # | Addition / change | What it draws and from which theme values | Status in the showcase today |
|---|---|---|---|
| 14 | `LiveRegion` (`GC/live_region.rs:40-133`), a new widget | A `div` holding its text, with the accessibility role `Status` and AccessKit's `live` property, polite or assertive, so a screen reader announces the text when it changes. It reads no theme value; the text takes the colour and font it inherits. | Not shown; the widget-coverage gate reports it missing once the gate sees `Element` (D7). |
| 15 | `Settings::section(SettingSection)` (`GC/setting/settings.rs:97-103, :320-345`) | Sidebar pages listed under a heading: `SidebarGroup`'s label row, `text_xs` in `sidebar_foreground` at 70 % (`GC/sidebar/group.rs:97`). The row is also given `radius` corners (`:95`), which round nothing: it has no fill, border or hover. Opt-in. | The Layout page's `Settings` has two pages and no section. |
| 16 | `SettingsState` and `Settings::state` (`GC/setting/settings.rs:137, :444-510`) | Nothing: an application-owned state that selects a page or sets the search from outside. | Not used. |
| 17 | Spell checking: `SpellChecker`, `InputBaseState::spell_checker` (`GB/input/base/spelling.rs:17-27, :72`) | In an `Input` or `Textarea` (not a code editor) each misspelled word gets a wavy 1 px underline (`GB/input/base/element.rs:39-57, :3361-3379`) in the editor's diagnostics error colour, which gpui-component fills from `highlight_theme.style.status.error` (`GC/input/input.rs:713-714`), `ThemeColor::red` where the highlight scheme states none (`GC/highlighter/registry.rs:360-362`); the connector writes `red` from the theme's danger colour. The context menu on such a word lists the checker's guesses and *Learn Spelling* (`GC/input/input.rs:180-208`). Opt-in: an input without a checker checks nothing. | Not shown. |
| 18 | `PopupMenuItem::danger()` (`GC/menu/popup_menu.rs:229`) | The item's text in `danger` at rest; hovered or keyboard-selected, a fill of `danger` at 12 % under `danger` text (`GC/menu/menu_item.rs:162-177`); its icon in `danger`. Opt-in. | The Overlays page's sample menu has no such item. |
| 19 | `Kbd::label(text)` (`GC/kbd.rs:41`) | A hint that is not one keystroke, drawn as a `Kbd` is: `muted_foreground` on `tokens.muted` (`GC/kbd.rs:275-276`). Opt-in. | The showcase's `Kbd`s are keystrokes. |
| 20 | `ButtonCustomVariant::hover_foreground` (`GC/button/button.rs:135, :1264`) | A custom variant's label colour under the pointer; unset, the rest colour as before. Opt-in. | The connector's four custom variants set none, and Widget Info says a custom variant has no hover text colour (S15). |
| 21 | `Switch::label_side(Side)` (`GC/switch.rs:74`) | The label before or after the track; the default `Side::Right` is unchanged (`GC/switch.rs:47`). Opt-in. | The showcase's upstream `Switch` (its build without the `widgets` feature) keeps the default whatever `switch.label_side` states. |
| 22 | The pinned `Diff` file header (`Diff::sticky_header`, default `true`: `GC/diff/mod.rs:272, :311`) | Once a file's header row has scrolled out, a copy of the header bar is drawn at the top of the list (`GC/diff/mod.rs:1411-1451`): filled with the `Diff`'s own background, else `background` (`:711-716`), with the header's `border` rule, `muted_foreground` counts and ghost collapse button (`:1456-1573`). On. | The Typography page's `Diff` (240 px tall, one file) draws it once scrolled; Widget Info has no line for it. |
| 23 | A hovered link in `TextView` and Markdown (`GC/text/mod.rs:54`; `GB/text/inline.rs:1373-1385`) | The link's text in `link_hover` while the pointer is over it. On. The connector already writes `link_hover` from `link.label(HOVER).color` (`CN/src/colors.rs`). | The Typography page's Markdown sample; Widget Info claims `link` only. |
| 24 | A bordered `DataTable`'s header (`GC/table/state.rs:2093-2097`) | The header parts at the table's top corners are rounded at `radius` less 1 px. On. | The Data page's table is bordered; Widget Info states no corner. |
| 25 | Title-bar window controls (`GC/title_bar.rs:269-270, :304-326, :434-456`) | The outermost control's hover and pressed fill is rounded to its share of the window's corner. On, under client-side decorations. | Widget Info states the fills, no shape. |
| 26 | The window frame's shadow (`GC/window_border.rs:240-246, :287-418`) | The same two literal shadows, now cast by a separate box clipped to the area around the frame, so they no longer show through translucent content. On. | The inspector's "frame shadow" row names the old construction. |
| 27 | `Dialog`: focus and clip (`GC/root.rs:381-405, :537`; `GC/dialog/dialog.rs:857-897`) | After the first frame focus moves to the dialog's first tab stop unless the application focused something itself; on close it returns only if nothing else took it; the content's clips leave 3 px above and below for a focus ring. A plain-text title names the dialog for assistive technology (`GC/dialog/dialog.rs:365-374, :791-792`); a composed title gives no name. On. | The About, Overlays and alert dialogs now open with focus on their first control; the command palette focuses its query itself. The showcase's titles are composed (they carry Widget Info), so its dialogs get no name. |
| 28 | `RadioGroup` (`GB/radio_group.rs:15-32, :164-252`; `GB/radio.rs:203-218`) | Draws nothing. A group is one Tab stop; the arrow keys move focus and selection inside it; a radio's own `tab_index` and `tab_stop` are ignored inside a group. On. | Reaches `widgets::RadioGroup`, the showcase's radio group and, with the `widgets` feature, its radio columns; no test Tabs into a group. |
| 29 | Resize handles (`GB/resizable/resize_handle.rs:429-441`; `GB/resizable/panel.rs:405-420`) | A left press on a handle no longer moves focus; the move that starts a drag resizes at once. On. | The showcase's splitter; its drag tests read the size after the last move. |
| 30 | `Input`: a press on the frame's padding focuses the text (`GC/input/input.rs:888-901`) | No drawing. On. | Every `Input` of the showcase; no test asserts the old behaviour (the trial's tests pass). |
| 31 | `TabBar::context_menu`, `Popover::boundary`, `Slider` with `ValueMapping`, `Command` as `Sizable`, `MessageScrollerState::with_uniform_item_height`, `DiffFile::source_lines`, chart `accessibility_label`, `ThemeRegistry::theme_path` and `failed_files`, the editor's line decorations, gutter side and order, spacer rows, `hit_test`, `context_menu_hit`, `ShowHover`, `ReplaceNext` and `ReplaceAll`, single-line `Input` decorations, the speech recognizer's `expected_phrases` and `supported_locales` | Each is opt-in and reads no theme value of its own: a menu and a popover draw as the ones already shown, line decorations and spacer rows take the caller's colours, the rest draw nothing. A `SpacerProvider`'s row counts are summed unchecked (`GB/input/editor/display_map/spacer_map.rs:93`), a contract on the caller like the spell checker's. | Not used (the showcase's speech sample calls neither new function). |
| 32 | Smaller default changes: popup-menu labels end in an ellipsis and item icons keep a given size (`GC/menu/popup_menu.rs:1332, :1521-1536`); Shift+F10 opens a focused trigger's context menu and an empty menu hands the press on (`GC/menu/context_menu.rs:26-75, :492-600`); `TabBar`'s 12 px trailing space can shrink left to right when a suffix is set (`GC/tab/tab_bar.rs:696-698`); `ButtonGroup` disables every child of a disabled group; a horizontal `Form` field's text wraps; `Calendar` reads today on each render and takes day keys (`GB/calendar.rs:375-472`); `CandlestickChart` paints its candles in one layer; `Hsla::to_hex` rounds; the UI-font probe runs after the current update (`GC/theme/mod.rs:350-362`); the hover popover and the shared Markdown popup are restyled (`GC/input/popovers/hover_popover.rs:146-201`); folds hide a node's last row by a new rule (`GC/highlighter/input_adapter.rs:294-327`); a `DataTable`'s body cells are laid out by one element per row, and a right click on its header or below its rows reports no row (`GC/table/state.rs:191-302, :3189-3205`); `Root` gives each plugin its own overlay container (`GB/root.rs:299-324`); upstream's default theme file renames its three link keys, which changes only upstream's own Default themes (`GC/theme/default-theme.json:38-40`) | No new theme value. The showcase's menus have short labels and no icons, its context-menu area is not focusable, its `ButtonGroup` is enabled, it has no `DockArea` (whose one-panel title row now takes a dropped tab and highlights in `tokens.drop_target`, `GC/dock/tab_panel.rs:446-464`), it sets no hover provider and calls no upstream `to_hex`; its table delegate follows the header's right click, the connector and the showcase each register one root plugin, and the connector overwrites the link colours. What can move pixels is checked on the captures (§3). | — |

Three changes in the cores, below gpui-component:

| # | Change | What it means here |
|---|---|---|
| 33 | `App::text_scale_factor` and `on_text_scale_factor_change` (`gpui-pre 0.3.15 src/app.rs:1983, :1363`; both cores): GNOME's `text-scaling-factor`, read through the portal on Wayland (`gpui-pre-linux 0.3.15 src/linux/xdg_desktop_portal.rs:79, :133`), `1.0` elsewhere | Nothing applies it: no line of `gpui-kit`, `gpui-base` or `gpui-component 0.12.0` names it. `native-theme` reads the text scale itself on every platform and resolves the theme for it, so the connector does not use this second reader of one setting (K7). |
| 34 | `gpui-pre` only: an unconstrained measure of a text after a wrapped one now measures the unwrapped text (`gpui-pre 0.3.15 src/elements/text.rs:702-707`); layout nodes are kept between frames (`src/taffy.rs:171, :304, :677`); `BoundsTree` stores corners, so a draw order can differ in float edge cases (`src/bounds_tree.rs:60-118, :202-234`); both cores: subpixel text shares the monochrome sprite's vertex shader and GL adapters without storage buffers take the texture transport (`gpui-pre-wgpu 0.3.15 src/shaders_subpixel.wgsl:11`, `src/wgpu_context.rs:456-463`); deferred draws prepare their hitboxes inside a content mask, which `gpui::deferred` does not pass | Could move a pixel or an `order`; the trial's tests show no failure from it, the captures are the check (§3). |
| 35 | `gpui-fast` only: a focus handle registered twice in one frame is one tab stop (`gpui-fast 0.1.20 src/fast/tab_stop.rs:118-124`); hover styles clear when the pointer leaves the window (`src/fast/pointer.rs:64`); `resolve_font` returns a font that already resolved where none of the fallbacks load, and still panics when none has (`src/fast/text.rs:1158-1186`) | The GPUI Fast test legs are the check (the plan's U1a and U1b). |

Scene recording is unchanged in both cores (`paint_quad`, `insert_quad`, the shadows,
`painted_quads`, `scene.rs`, `fast/scene.rs`: the same code, `window.rs` moved down by 28
lines), so D12 stands as designed.

### 1.4 Statements, tests and scripts `0.12.0` makes false or broken

Rows continue the 0.11.0 rationale's S1 to S11, which still hold at `0.12.0` but for S10's
"line ranges unchanged" (S12) and S7's handle lines (K5).

| # | Location | What it says or checks today | Why `0.12.0` makes it false or broken |
|---|---|---|---|
| S12 | `SC/tests.rs` (`the_fallback_stack_copy_is_gpuis`), `SC/inspector.rs` (`GPUI_FALLBACK_STACK` doc) | The fallback list is at `gpui-pre` `src/text_system.rs:261-272` and `gpui-fast` `:262-273`. | **Fails** (trial build): the list is unchanged but moved one line down in both cores (`gpui-pre 0.3.15 :262-273`, `gpui-fast 0.1.20 :263-274`), so the old range reads nine of the ten names. S10's "line ranges unchanged" no longer holds. |
| S13 | `CN/Cargo.toml` (`rust-version`, its measured note), `CN/README.md` (*Compatibility*), the root `README.md` (the connector table), `CONTRIBUTING.md` ("1.95.0 or newer"), `.github/workflows/ci.yml` (the `msrv` job), `scripts/msrv_checks.sh` | The gpui connector builds on Rust `1.95.0`; one toolchain checks the egui and the gpui connectors. | **False** (K2): the connector needs `1.100.0`, the egui connectors stay at `1.95`. |
| S14 | `CN/Cargo.toml` (`[features]`, the `gpui-kit` dependency and its comment), `CN/README.md` (*Features & backends*), `scripts/check_features.sh`, every `--no-default-features` invocation of the connector in `scripts/` and `.github/workflows/` | `gpui-kit` with `default-features = false` re-exports the engine; the `gpui-fast` feature "builds on GPUI Fast instead of gpui-pre". | **Broken** without an engine feature on `gpui-kit`; and "instead of" is false while the connector depends on `gpui-pre` unconditionally (K3). |
| S15 | `SC/info/leaves.rs` (`CUSTOM_NO_HOVER_TEXT` and its six entries; the generic `button.label(HOVER).color` entry, which the Basic page's bordered buttons read), `SC/info/buttons.rs` (the bordered and the default button's notes), `CN/src/mapping/variants.rs` (`default_button`'s doc: "A custom variant has one foreground for every state") | A custom variant has no hover text colour, so `button.label(HOVER).color`, `toolbar.button_label(HOVER).color` and `button.label(HOVER; variant=Flat).color` are "not reachable". | **False**: `ButtonCustomVariant::hover_foreground` (`GC/button/button.rs:135, :1264`). The pressed label still keeps the rest colour. See K7. |
| S16 | `CN/src/widgets/mod.rs` (`A11yDisabled`'s doc), `docs/todo.md` ("a public way to mark an element's accessibility node disabled") | gpui-base's `A11yDisabled` and `A11yDisabledExt` are `pub(crate)`. | **Stale**: both are `pub` (`GB/a11y_disabled.rs:13, :28`) and the trait is re-exported, `#[doc(hidden)]`, under "not a public API" (`GB/lib.rs:124-127`); the struct is not exported and its constructor stays `pub(crate)`. The same doc's sentence on gpui-base gating an `IntoElement` impl was already false at `0.11.0`. See K7. |
| S17 | `SC/info/typography.rs` (`diff`), `SC/tests.rs` (`diff_lines_down_the_middle`'s doc) | The `Diff`'s header, rule, counts and collapse button; "whose header lies above the quarter point". | **Incomplete** (row 22): the pinned bar and its `background` fill have no line; whether the pinned bar reaches the test's quarter point was not measured. |
| S18 | `SC/info/typography.rs` (`markdown`, `link_states`), `docs/todo.md` (the `Link` entry) | A link is drawn in `link`; "a `Button::link()` reads [`link_hover`] … this widget is the one place that does not". | **Incomplete** (row 23): `TextView` reads `link_hover` too. |
| S19 | `SC/info/data.rs` (`data_table_header`), `SC/info/chrome.rs` (`title_bar_colours`), `SC/inspector.rs` (the "frame shadow" row), `SC/info/overlays.rs` (`context_menu`'s "trigger") | No corner, no shape, the old shadow construction, right-click or long press only. | **Incomplete or stale** (rows 24, 25, 26, 32). |
| S20 | `CN/src/widgets/checkbox.rs` (`RadioGroup`, `Radio::tab_stop`, `Radio::tab_index`, `Radio::on_change`, `Parts::new` docs), `SC/demo.rs` (`radio_column`'s comment) | A radio's tab settings take effect; `on_change` runs on activation; the base group gives "the role and the arrow keys". | **Incomplete** (row 28); the showcase comment was false at `0.11.0` and is true at `0.12.0`. |
| S21 | `SC/tests.rs` (`drag_handle`'s doc: "the first move starts the drag, the second is the one that lands") | The first move does not resize. | **Stale** (row 29). |
| S22 | `scripts/check_widget_coverage.py` | 157 + 3 widgets at `0.12.0` under today's rule. | D7's rule finds `LiveRegion`, which must then be shown or excepted (K6). |

Checked and still true at `0.12.0`: the switch's default label side, `ghost_button`'s rest
and hover fills, the popup menu's item colours, the `Settings` and `Form` Widget Info,
`docs/showcase-exceptions.toml`'s `VirtualList`, `ScrollableMask` and `WindowBorder`.

### 1.5 Backlog, lint list and cited upstream lines

- **Lint list (`CN/clippy.toml`):** all 19 entries still exist; 18 still panic on their
  argument at `gpui-pre 0.3.15`, `gpui-fast 0.1.20` and `gpui-base 0.12.0`, and
  `RopeExt::char_at` does not (*as built*: its trait doc states a panic,
  `GB/input/base/rope_ext.rs:187`, but the only implementation returns `None`, `:358-364`,
  as at `0.10.0`, so the build removed it); the lines of
  the six `gpui_base` entries read the same, several `gpui` lines moved. The diffs of the
  cores, their sub-crates and gpui-component add no panic a caller's argument reaches;
  `DiffFile::excerpts`' `debug_assert!` is still at `GC/diff/conflict.rs:155` (D10).
  gpui-base adds one: **`SliderState::mapping`** asserts on a logarithmic mapping whose
  `min` is not above zero or whose `max` is not above `min` (`GB/slider.rs:265-272`), the
  rule the deprecated `SliderState::scale` had at `0.10.0` and `0.11.0` without being
  listed. *As built:* the build's sweep found one more, `StyledText::with_font_family_overrides`,
  which debug-asserts its ranges' char boundaries (`gpui-pre 0.3.15 src/elements/text.rs:472-473`),
  present since `gpui-pre 0.3.10` and missed by the earlier sweeps. The spell checker's ranges are sliced unchecked (`GB/input/base/spelling.rs:127`):
  a contract on whoever implements `SpellChecker`, not a function to lint.
- **Backlog (`docs/todo.md`):** the `GPUI Kit 0.11.0` entry and the dependency entry's
  notes on `notify 9.0.0`, `fontdb 0.24.0` and `resvg` change (K4, K10); the
  `A11yDisabledExt` entry changes (S16); the entries the 0.11.0 rationale found open
  (§1.5) were not re-read at `0.12.0` one by one and are re-read in the build (§5).
- **Gate-read citations**, counted by the gates in the trial build: 
  `every_colour_claim_is_read_at_the_line_it_cites` fails **246 of 993** colour claims
  (160 at `0.11.0`): 4 at `native-theme-gpui/widgets/mod.rs` (D4) and 242 at upstream
  lines, by cited file `button/button.rs` 76, `diff/mod.rs` 18, `tab/tab.rs` 16,
  `input/input.rs` 16, `theme/mod.rs` 15, `table/state.rs` 12, `title_bar.rs` 9,
  `label.rs` 9, `command/state.rs` 9, `tab/tab_bar.rs` 7, `switch.rs` 9,
  `sidebar/menu.rs` 5, `chart/candlestick_chart.rs` 5, `text/mod.rs` 4,
  `dialog/dialog.rs` 4, 25 over twelve more gpui-component files, and `gpui-base` 3;
  `every_prose_citation_still_exists` fails **93 of 1332** (81 at `0.11.0`).

### 1.6 What `e8c07e7c4` changes for the 0.11.0 documents

`v0.8.0`'s documentation check, made between `1d52741c9` and `e8c07e7c4`, changed two
things the 0.11.0 specification quotes: the Typography page's diff sample, whose modified
side's line 6 now reads `fn install(cx: &mut App) -> Result<(), Box<dyn std::error::Error>> {`
(bytes 3 to 10 are still `install`), and the release path, which is now one command,
`scripts/publish_release.sh` (pull request #13, open on 2026-12-01). `CHANGELOG.md` gains an
`[Unreleased]` heading with that script's entry when the pull request merges.

### 1.7 The trial build (2026-12-01)

A throwaway build in the main tree on `e8c07e7c4`'s sources, reverted afterwards
(`Cargo.lock` byte-identical); its outputs are kept outside the repository, in the
maintainer's `/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/`
(`todo_v0.8.1_gpui-kit-0.12.0-plan/trial-0.12.0/`, beside the `0.11.0` trial's and the three
readers' fact files in `facts/`).

- **Lock** (`cargo update -p gpui-kit -p gpui-component -p gpui-base -p gpui-pre` with the
  manifest on `0.12.0` / `0.3.15`): resolved first time, 48 packages locked; outside the
  GPUI closure it added `base64 0.23.1`, `fontdb 0.24.0`, `notify 9.0.0`, `xxhash-rust
  0.8.21` and the `jiff 1.0` crates, removed `imagesize 0.14.0`, and moved `notify-types`
  to `2.3.1` and `resvg`/`usvg` to `0.49.0`. The egui connector's duplicates are unchanged.
- **Compile** (stable `1.100.1`, `A11yDisabled`'s impl deleted beforehand, so D4's E0119
  was not measured again): default core `--all-targets` clean; `--lib
  --no-default-features` clean; `gpui-fast --all-targets` the same 10 errors in test code
  as on `0.11.0`; `cargo clippy -D warnings` on the default core clean.
- **Tests** (the release check's nextest invocation, default core): 1006 run, **21 fail**:
  the 20 of the `0.11.0` trial, by name, and `the_fallback_stack_copy_is_gpuis` (S12). The
  one new failure is a moved line range. That does not clear `0.12.0`'s changes to what
  the 14 scene-reading tests read (the Data table's body cells, laid out by one element
  per row since `0.12.0`, `GC/table/state.rs:191-302`; its header's rounded corners; the
  candlestick chart's one layer): those tests stop at the split quads before they reach
  them, and are traced again once D12's reader exists.
- **GPUI Fast integration tests** (`--test '*'`): 19 pass.
- **Minimum Rust:** `cargo +1.95.0 check -p native-theme-gpui --locked` fails on both cores
  (§1.2); `cargo +1.88.0 check -p native-theme --all-features --locked` and the workspace
  form of the `msrv` job (its first check) are refused for `notify-types@2.3.1` alone; the
  job's second check, `native-theme` with its default features, does not build `notify`
  and was not run in the trial; the same check with
  `--ignore-rust-version` and `-D warnings` compiles `native-theme` with every feature on
  `1.88.0`.
- **The engine as a feature** (K3's option (b), the manifest edited so): the library checks
  clean with `--no-default-features --features gpui-fast` and its other features, with
  `gpui-fast` alone and with `gpui-pre` alone; with no engine it fails in
  `gpui-kit-assets` (E0432). The GPUI Fast-only graph on the Linux host (`cargo tree -e
  normal`) holds 490 packages against 505 with both engines; the 15 it drops are
  `gpui-pre`, `gpui-pre-linux`, `gpui-pre-platform`, `gpui-pre-scheduler`, `gpui-pre-wgpu`,
  `chrono` with `iana-time-zone`, `accesskit 0.25.2` with its three Unix adapter crates,
  and the four `phf 0.14` crates. Ten `gpui-pre-*` helper crates stay (macros, util,
  collections and the like): GPUI Fast depends on them.
- **Measured in the second and third check (2026-12-01, a throwaway worktree, removed
  after each):** with the
  old `A11yDisabled` impl in place the default core fails with E0119 on `0.12.0`
  (`widgets/mod.rs`), as on `0.11.0`; the `msrv` job's second `1.88` check
  (`native-theme`, default features) is not refused and passes; `cargo audit` passes on
  the new lock; `cargo check -p native-theme-gpui --all-targets --no-default-features`
  under K3 (b)'s manifest passes, the dev-dependency's gpui-kit giving the engine; the
  GPUI Fast-only tree holds none of upstream GPUI's core, platform and renderer crates
  on Linux, macOS (both architectures), Windows, wasm32, iOS and Android, each target
  taken alone (the trees are kept, `exp-tree-fastonly-<target>.txt`; on iOS and Android
  `gpui-kit` takes no platform crate, so these trees hold none, and an iOS application's
  own `gpui-fast-platform` brings in `gpui-pre`, K3); **Rust `1.99.0`,
  which is installed, fails** on the default core (E0658, `trim_prefix_suffix`, in
  `gpui-pre-macros 0.3.15`); `--features gpui-kit/gpui-fast,gpui-kit/component` with the
  connector's defaults, and every feature but `gpui-pre`, both check clean.
- **`cargo update`, measured on `main`'s manifests in the third check** (the maintainer's
  suggestion; `refresh-2026-12-01/` beside the trial's records): it moves 174 packages,
  patch releases all, no toolkit among them; the audit passes and the whole workspace
  checks clean with every target; the `1.88` checks and the egui connectors on `1.95`
  pass. **The gpui connector on GPUI Fast fails on its own minimum, Rust `1.95.0`:** the
  update takes `gpui-fast-macros 0.1.20`, which `gpui-fast 0.1.17` accepts (`^0.1.17`),
  which declares no `rust-version`, and which uses `str::trim_prefix` (Rust `1.100`).
  Held at `0.1.19`, the version the compatibility stamp verified, both cores pass on
  `1.95.0`. So a fresh resolve of the released `native-theme-gpui 0.8.0` with its
  `gpui-fast` feature already fails below Rust `1.100` today, whatever `0.8.1` does.
- **Not measured:** the `gpui-fast` library and showcase tests (their test code does not
  build until the `Shadow` reads are adapted), the `--no-default-features` library tests,
  clippy on the other two forms, a Rust `1.100.0` build (stable `1.100.1` builds; `1.100.0`
  is not installed), any compile on macOS or Windows, any pixel.

### 1.8 KDE Breeze: what was read and measured (2026-12-01)

Measured offscreen on the Linux host, by the method of
`docs/evidence/breeze-offscreen/2026-11-20/` (`QT_QPA_PLATFORM=offscreen`,
`QT_QPA_PLATFORMTHEME=kde`, `QT_SCALE_FACTOR=1`, private configuration, cache and data
folders), on the installed stack: **`breeze 6.8.3` and `plasma-integration 6.8.3`** (both
installed on 2026-11-20, after that day's evidence was made), `qt6-base 6.12.0`, `pyside6 6.12.0`. The committed `2026-11-20`
script `views.py`, re-run unchanged on `6.8.3`, gives output identical to its `6.8.2`
evidence files. Configurations: stock Breeze Light, stock Breeze Dark, a custom scheme
with every role distinct (`Window=#f0e0d0`, `WindowText=#204060`,
`ForegroundInactive=#806040`, `Base=#faf8f5`, `Text=#14283c`, `DecorationFocus=#e03050`,
`DecorationHover=#20b040`, `Highlight=#9040c0`, `HighlightedText=#ffff20`,
`frameContrast=0.25`), two more that set the focus colour in one colour set only, and
Breeze Light with `[Style] MenuItemDrawStrongFocus=false` in `breezerc`. The scripts and
text outputs are kept in `scratch-keep/todo_v0.8.1_gpui-kit-0.12.0-plan/kde-probe-2026-12-01/`
(`RESULTS.md`); K15 commits them. (A first set of probes, made earlier that day, was not
kept; the values below are the re-measurement's, and where the two differ the row says
so.)

| # | Item | Measured |
|---|---|---|
| K-S3 / K-S4 | The scrollbar handle in a focused view (`S3`) and with the pointer on the bar (`S4`) | The handle's centre, light / dark / custom: unfocused, pointer off the bar `#cbcdcd` / `#46494b` / `#ccc3bc`; unfocused, pointer on the bar `#bcbebf` / `#57595b` / `#bcb8b4`; focused, off the bar `#b1d9ef` / `#2a546b` / `#eaa3a3`; focused, on the bar `#96cfed` / `#2f6888` / `#e88890`; pointer on the handle `#96cfed` / `#2f6888` / `#88c888`. One chain reproduces all 30 measured centres of the five configurations exactly through the project's `kcu_overlay`: `WindowText` starts at alpha 0.5, the focus and hover colours at 1.0; times 0.7 with the pointer off the bar, 1.0 on it; the result overlaid at 0.5 over `Window`. The focused handle's colour is `[Colors:View] DecorationFocus` (not `Highlight`, not `DecorationHover`, not the Window set's: the two one-set configurations settle it); on the handle, View's `DecorationHover` wins over focus. `0.8.0` assumed the focus colour started at 0.5 like `WindowText`, which gives `#d0e4ef` / `#253b48`. The outlines are of the focus and the hover colour; their alpha was not solved. |
| K-L2 | `L2`, the unfocused view's hovered row, whose fill `0.8.0` left "within one 8-bit step, a residual not explained" | The four measured values stand: `#ecf5fb` (light) and `#16232b` (dark) unfocused, `#c4e6f8` and `#204357` focused. The residual is explained, and not by 8-bit rounding of the alpha: `kcu_overlay` at the stored alpha byte (77/255) gives `#edf6fc`, `#16232b`, `#c4e7f8`, `#204457`, three of four one step off. All four come out exactly with the alpha 0.3 held as Qt holds it, in 16 bits, and, for the unfocused fills, over the Inactive Highlight's own 16-bit channels (light `49797, 57489, 62894`; dark `6925, 16757, 21966`), which are not exactly `#c2e0f5` / `#1b4155`; the focused fills lie over the Active Highlight and need only the 16-bit alpha. Qt's painter confirms it. So an 8-bit colour cannot carry the fill to 0 steps; one step is the limit of the representation. (The first probes' explanation, 8-bit `77/255`, was wrong.) |
| K-MS | A menu item's shortcut text | In real `QMenu`s, at 36 and 48 pt bold, light, dark and custom: the shortcut is drawn in the item label's own text colour at a painted alpha of 178/255 (the disabled cores within one step of it): `WindowText` at rest and hovered, `HighlightedText` pressed, Disabled `WindowText` disabled; not `ForegroundInactive` (only the custom scheme tells them apart). Breeze sets the painter's opacity to 0.7 for the accelerator (its menu-item code, read in the kept copy of `breezestyle.cpp`); what is painted measures 178/255. Pressed is a state of its own: a solid `DecorationFocus` fill under `HighlightedText`. Composited values, for the record: hovered `#515e66` on `#bcdff1` (light), `#bbc6cc` on `#264a5e` (dark), `#5e6278` on `#edafb1` (custom); pressed `#c4e7f8` on `#3daee9`, `#c2e5f6` on `#3daee9`, `#f6c02e` on `#e03050`; disabled `#babbbc` on `#f4f5f5`, `#515355` on `#1c1f22`, `#b8b6b3` on `#f3e7db`; custom at rest `#5f7385` on `#f3e7db` (the first probes' `#3d546a` on `#808080` was a canvas value, not a menu's). |
| K-S1 | `S1`, the scrollbar's 1 px line | Position, in the four cases and for each of three owners (a bare bar, a list, a scroll area): vertical left to right at `x = 0`, vertical right to left at `x = width - 1`, horizontal at the top row in both directions. Colour: `Text` at `frameContrast` over whatever lies behind: `#c6c8c9` / `#4c4e50` / `#b9b2ab` over `Window` (a frameless scroll area), `#d3d4d4` / `#424445` / `#c0c4c7` over `Base` (a list, a framed scroll area). `native-theme/src/presets/kde.rs` stores the line translucent, so it matches both. |
| K-G2 | Three more candidates | **`MenuItemDrawStrongFocus=false`:** a hovered item gets no fill and no outline but a 1 px horizontal line in `DecorationHover` under its label only (25 px for "Edit"), 2 px below it; pressed, the same line in `DecorationFocus` with `HighlightedText` on the unchanged panel. (The first probes described a vertical bar at the leading edge; there is none.) **`QTableWidget`:** default row height 30 px, `visualRect` 29 px, 9 and 10 px around 10 px of ink for a text such as "Cell 10". **Showcases reading `dialog.icon.size`:** not a measurement; read from the presets (below). |

Read, not measured:

- **`TintFactor` and `TitlebarIsAccentColored`.** Plasma's `applyScheme()` reads both from
  the colour scheme file (`78ee0efd:docs/facts/kde/tokens.toml`, citing
  `plasma-workspace@6.8.2 kcms/colors/colorsapplicator.cpp:152-155`) and writes the tinted
  results into `kdeglobals`. `native-theme`'s reader reads `kdeglobals`
  (`native-theme/src/reader/kde.rs`), the results; the clean-room kernel
  `native-theme/src/platform/kde_accent.rs` computes those results from the scheme file's
  inputs and an accent (its module doc), and the parked branch's reader read the scheme
  file named by `[General] ColorScheme` for exactly that
  (`78ee0efd:native-theme/src/kde/mod.rs`). Whether `kdeglobals` carries the two keys at all
  is not established by any source in the repository.
- **`menu.shortcut`'s receivers.** `MenuWidget::shortcut` exists since `0.8.0` and no preset
  states it. egui `0.37.0`'s `Button::shortcut_text` draws its text weak
  (`egui-0.37.0/src/widgets/button.rs:253-260`), in `visuals.weak_text_color`; the showcases
  of gpui and iced draw the shortcut themselves (`MenuLook` in `SC/demo.rs`; `tagged_entry`
  in `connectors/native-theme-iced/examples/showcase-iced.rs`); gpui-component's
  `PopupMenu` and `iced_aw`'s menu style have no slot for a shortcut colour.
- **`dialog.icon.size`.** The `windows-11`, `adwaita`, macOS and `ios-13` presets carry
  the size as constants with no citation.

## 2. Decisions

### K1 — The target of `0.8.1`, and the documents

GPUI Kit `0.11.0` pins `gpui-pre =0.3.14` and `0.12.0` pins `=0.3.15`, so one
`native-theme-gpui` release serves one of them.

- **(a) `0.8.1` takes `0.12.0`; no release for `0.11.0`.**
  - *Pro:* Built once: one lock move, one re-pointing of the gate-read citations (339 now
    fail, against 241 at `0.11.0`, most of them the same citations), one compatibility
    stamp, one asset run with the maintainer at the desktop, one publish. `0.8.1` is as
    close to current as a release built in about two weeks can be, while upstream
    releases weekly. Nothing is lost that exists: no line of `0.8.1` is written, and
    every decision made for `0.11.0` carries over (K5). It is the maintainer's instruction
    of 2026-12-01, and the project has skipped Kit releases before (`native-theme 0.7.0` moved
    from Kit `0.7.1` to `0.8.1`, past `0.7.3` and `0.8.0`; `0.7.1` from `0.8.1` to `0.9.1`,
    past `0.9.0`).
  - *Con:* An application on GPUI Kit `0.11.0` gets no `native-theme-gpui 0.8.x`: it stays
    on `0.10.0` with `0.8.0` or moves to `0.12.0`. Since `0.12.0` needs Rust `1.100.0`
    (K2), an application held on Rust `1.95` to `1.99` cannot follow, and `0.11.0` would
    have been its newest Kit.
- **(b) `0.8.1` on `0.11.0`, then `0.8.2` on `0.12.0`.**
  - *Pro:* Applications on Kit `0.11.0`, those on Rust `1.95` to `1.99` among them, get a
    connector.
  - *Con:* Two close-outs, each with its capture run and its publish of six crates; the
    citations re-pointed twice, the lock moved twice, every gate run twice. Upstream
    releases about weekly, so `0.8.2` would meet `0.13.0` as `0.8.1` met `0.12.0`.
- **(c) One release, built in two steps (the lock on `0.11.0` first, then `0.12.0`).**
  - *Pro:* The 20 known failures are fixed against the version they were traced on.
  - *Con:* The trial shows the step buys nothing: `0.12.0` fails the same 20 tests and one
    more, a moved line range. Everything else of (b)'s double work stays.

**(a).** The one user (b) would serve, an application on Kit `0.11.0` that cannot move to
Rust `1.100`, is not known to exist. If one asks, a release for `0.11.0` is a port of its
own from `v0.8.0`: no commit of the `0.8.1` branch builds on `0.11.0`. The 0.11.0 rationale's sentence that a Kit
release appearing after its approval "goes to a later release" met the one case it did not
foresee, a release that arrived before any code. It is replaced by: **a newer GPUI Kit is
the next upgrade; before the plan's unit U2 starts (the citations, which are of one version) the maintainer can still move
the target, at the price of this document's round again; after it, not.** Upstream releases
about weekly, so the build starts as soon as the documents are approved.

**The documents.** The 0.11.0 rationale is an approved record and stays; this document is
the step over it. The specification is the builder's only document, so there is one, for
the whole of `0.8.1`, with every upstream line read at `0.12.0`: it replaces
`docs/todo_v0.8.1_gpui-kit-0.11.0-spec.md`, which had not been approved. One plan covers the
release; none existed.

### K2 — Minimum Rust `1.100.0` for `native-theme-gpui`

The connector's `rust-version` is "the lowest toolchain that compiles the library"
(`CN/Cargo.toml`). With `0.12.0` that is Rust `1.100.0`: `1.95.0` and `1.99.0` fail
(measured), stable `1.100.1` builds (measured), and both items the cores newly use are
stable since `1.100.0` (read; `1.100.0` itself is measured in the plan's unit U1a).

- **(a) `rust-version = "1.100.0"`.**
  - *Pro:* True. It costs no user anything GPUI Kit does not already cost: an application
    can use `native-theme-gpui 0.8.1` only with GPUI Kit `0.12.0`, which itself does not
    compile below `1.100.0`. An application on an older Rust keeps GPUI Kit `0.10.0` and
    `native-theme-gpui 0.8.0`, which Cargo's resolver chooses by itself from the
    `gpui-pre` pin, and from `rust-version` where it is honoured. (On GPUI Fast such an
    application now also has to hold `gpui-fast-macros` at `0.1.19`, §1.7; the
    `CHANGELOG` says so.)
  - *Con:* Rust `1.100.0` is 19 days old on 2026-12-01. The `msrv` job needs a third
    toolchain: the egui connectors stay at `1.95`, and one "connectors' toolchain" no
    longer serves both.
- **(b) Stay on GPUI Kit `0.11.0`** (K1 (b)), which builds on `1.95.0`. Decided in K1.
- **(c) Leave `rust-version` at `1.95.0`.** False, and Cargo would resolve `0.8.1` for a
  toolchain it cannot build on.

**(a).** The `msrv` job checks the egui connectors on `1.95.0` and the gpui connector on
`1.100.0`; `CN/Cargo.toml`'s note records the new measurement; `CN/README.md`, the root
`README.md`, `CONTRIBUTING.md` and `CHANGELOG.md` say `1.100.0`. `native-theme`,
`native-theme-build`, `native-theme-iced` (`1.88`) and the egui connectors (`1.95`) do not
move.

### K3 — The GPUI engine as a feature of the connector

Upstream made the engine a feature so that "a GPUI Fast build with default features off no
longer compiles upstream GPUI" (its notes, #4164). The connector depends on `gpui-pre`
directly and on `gpui-component` and `gpui-base` with their defaults, so through it upstream
GPUI comes back into every GPUI Fast application.

- **(a) Keep `gpui-pre` unconditional:** add `features = ["gpui-pre"]` to the `gpui-kit`
  dependency and change nothing else.
  - *Pro:* The smallest change; nothing breaks for anyone; a GPUI Fast application builds
    as it did on `0.10.0`, with both engines compiled and GPUI Fast in use.
  - *Con:* Undoes upstream's change for every GPUI Fast application that uses the
    connector: 15 more packages on Linux, the five `gpui-pre` core and platform crates
    among them, and `chrono`, which `.cargo/audit.toml` excepts as RUSTSEC-2026-0543 and which only
    `gpui-pre` and `gpui-pre-scheduler` still bring. The connector's own description of
    its `gpui-fast` feature, "instead of gpui-pre", stays false.
- **(b) Mirror upstream:** a default feature `gpui-pre` on the connector
  (`gpui-pre = ["dep:gpui", "gpui-kit/gpui-pre", "gpui-component/gpui-pre"]`), the direct
  `gpui-pre` dependency optional, `gpui-component`, `gpui-base` and `gpui-kit` taken
  without their defaults; `gpui-fast` as it is.
  - *Pro:* A GPUI Fast application that turns the connector's defaults off builds without
    upstream GPUI, as upstream intends (measured: it compiles, 490 packages against 505,
    no `chrono`). The feature names say what they do. With the defaults on, nothing
    changes for anyone.
  - *Weighed inside (b):* dropping the direct `gpui-pre` dependency altogether, since no
    code or doctest of the connector names it (the manifest's "for the doctests" is no
    longer true: they name `gpui_kit`). Kept, as an optional dependency the feature turns
    on: it is the manifest floor that `CN/src/compat.rs` holds the README's `gpui-pre`
    row to, which an application that depends on `gpui-pre` directly reads.
  - *Con:* An application that takes the connector with `default-features = false` must
    name an engine, `gpui-pre` or `gpui-fast`, unless its own `gpui-kit` turns one on
    with `component` (measured: with gpui-kit's defaults it builds unchanged); otherwise
    the build fails in `gpui-kit-assets` and `gpui-base`. So the breaking case is an
    application that takes the connector without its defaults and whose own `gpui-kit`
    does not turn an engine on with `component`; with gpui-kit's defaults off it already
    has to add `gpui-pre` to that line for `0.12.0`. To drop upstream GPUI an application turns the
    defaults off on the connector and on gpui-kit, and so lists again the six other
    default features of the connector it wants. `scripts/check_features.sh`, which builds the library alone, needs
    the engine named in every combination; the `--no-default-features` test and clippy
    steps (`check_release.sh`, CI, the canary) build the dev-dependency's engine and would
    pass without, and name it all the same, so that they say what they build. The docs.rs
    feature list gains `gpui-pre`.
- **(c) No engine feature on the connector; take the three crates without defaults and
  leave the engine to the application's `gpui-kit`.**
  - *Pro:* No feature to keep in step.
  - *Con:* The connector does not build on its own (`cargo check -p native-theme-gpui`,
    docs.rs), and `gpui-kit` reaches `gpui-component`'s engine feature only weakly, the
    reason the connector's `gpui-fast` feature exists.

**(b).** The connector documents GPUI Fast as a supported backend, and upstream's first
breaking change of this release exists to let such an application drop the other engine;
a connector that depends on that engine unconditionally undoes, for its users, a
dependency upstream made optional. The cost is one feature name for applications that
already edit the same line of their manifest. The claim gets a mechanical check: for
Linux, macOS and Windows, the dependency tree of the GPUI Fast-only form holds none of
`gpui-pre`, `gpui-pre-platform`, `gpui-pre-linux`, `gpui-pre-macos`, `gpui-pre-windows`,
`gpui-pre-wgpu` and `gpui-pre-scheduler` (measured, §1.7). The claim is made for those
three: on iOS GPUI Fast's own platform crate depends on `gpui-pre-ios` and through it on
`gpui-pre` (`gpui-fast-platform 0.1.20 Cargo.toml`), which an iOS application brings with
its platform dependency whatever the connector does. The tests keep both engines in their build (the dev-dependency on `gpui-kit` keeps
its defaults), as upstream's do.

### K4 — `notify-types` in the shared lock

`notify-types 2.3.1` is in `native-theme`'s own graph only because the workspace has one
lock and `gpui-component 0.12.0` forces it there. An application on Rust `1.88` that does
not use the gpui connector resolves its own lock, and Cargo's version-aware resolver picks
`notify-types 2.2.0` (`rust-version = "1.88"`) for it; an application on the older
resolver gets `2.3.1` from a fresh lock and has to pin it, with or without this release.
`notify-types 2.3.1` compiles on `1.88.0` anyway (measured).

- **(a) Raise the workspace's `rust-version` to `1.91`.**
  - *Pro:* Every check stays `--locked` and unflagged. `native-theme` could then take
    `notify 9.0`, and a gpui application would build one `notify`.
  - *Con:* Cuts every `native-theme`, `native-theme-build` and `native-theme-iced` user on
    Rust `1.88` to `1.90` off, for a conflict that exists only inside this repository.
    The backlog keeps the minimum-Rust question open as the maintainer's (`docs/todo.md`,
    the dependency entry: `windows-version 0.100` waits for `1.95`, `notify 9.0` for
    `1.91`); answering it here, in a release about GPUI Kit, would answer it by accident.
- **(b) The refused `1.88` check runs with `--ignore-rust-version`.**
  - *Pro:* One flag in two files. The check still proves the substance: every crate of
    the graph compiles on `1.88.0`, with the newest `notify-types`.
  - *Con:* The flag silences Cargo's refusal for every package, so a later change that
    raises one of `native-theme`'s own requirements to a version declaring more than
    `1.88` would pass, although Cargo would refuse that build for a real user.
- **(c) (b) behind a guard:** one script runs the refused `1.88` check as it is; where Cargo
  refuses, the refused packages must be exactly the ones the script lists with their
  reason (`notify-types`), and only then does it run the check again with the flag; a
  listed package Cargo no longer refuses fails as a stale exception.
  - *Pro:* (b)'s result with the gate as exact as before: one named exception, checked
    both ways, on CI and locally from the same script.
  - *Con:* A script of some tens of lines and its self-test, and the `msrv` job's first
    `1.88` step calls it. The job's shape changes anyway for K2's third toolchain.
- **(d) A separate workspace and lock for the gpui connector.** A restructuring of the
  repository, its scripts and CI for one transitive crate.
- **(e) The `1.88` checks against a second lock, resolved without the connectors.** Either
  resolved on the spot, which gives up `--locked` and with it a reproducible check, or a
  second committed lock to keep in step with the first by hand.

**(c).** It keeps the promise that exists (`native-theme` builds on `1.88`), keeps the gate
mechanical, and leaves the minimum-Rust question where the backlog has it. The backlog's
entry records that raising the minimum to `1.91` would empty the exception list and remove
the second `notify`.

### K5 — How the 0.11.0 rationale's decisions stand

| Decision | At `0.12.0` |
|---|---|
| D1 (`0.8.0` on `0.10.0`, the upgrade in `0.8.1`) | Done: `v0.8.0` shipped on 2026-11-30. The branch is made from `main`, not from `1d52741c9`; the target is `0.12.0` (K1). |
| D2 (scope by kind) | Stands, and is applied to `0.12.0`'s parts in K6 and K7. |
| D3 (`TabBar` pointer focus, the zero-size probe) | Stands: `GB/tabs.rs` is byte-identical, the cores' lines it cites are unchanged or moved by one (`Bounds::contains`, `gpui-pre 0.3.15 src/geometry.rs:1500-1505`). |
| D4 (`A11yDisabled`'s impl deleted, the `gpui-fast` feature kept) | Stands; the feature gains a sibling (K3), and the doc comment's rewrite follows S16. |
| D5 (`gpui-kit` without defaults, the `x11` note) | Stands; the note names `0.12.0` and adds `web-threads` (§1.2). |
| D6 (the `0.11.0` parts shown, stated, recorded) | Stands. The diff sample's line 6 changed its text (§1.6), not its `install`. `Input::list` and the spell-checking sample share the Inputs page's lower section (K6). |
| D7 (`Element` in the coverage rule) | Stands, and now changes the universe: 160 + 9, `LiveRegion` to be shown (K6). |
| D8 (S1 to S11 corrected) | Stands; S12 to S22 are added (K8). S7's handle lines read `GB/resizable/panel.rs:398-422`. |
| D9 (gate-read citations re-pointed once) | Stands, at `0.12.0`: 242 upstream claims and 93 prose citations (§1.5); S10's unchanged ranges became S12. |
| D10 (the lint sweep, `DiffFile::excerpts`) | Stands; `SliderState::mapping` is added (K9), and the sweep's version steps are `0.1.16 → 0.1.20` and `0.3.12 → 0.3.15`. |
| D11 (manifests, scripts, README, CHANGELOG, stamps, assets) | Stands with K2, K3, K4 and K10's additions; every version it names is `0.12.0` / `0.3.15` / `0.1.20` (the `.cargo/audit.toml` comments, the ROADMAP entry's title, `gpui-fast-scheduler`). The release steps after the builder stops are one command (§1.6). |
| D12 (the scene reader for split quads) | Stands: the recording is unchanged in both cores (§1.3). *As built:* the rebuild cannot tell apart two paints at one bounds and border that fit as one quad, a fill in the border colour with fewer than four sides, or two strips on one side under a mask; paint order does not separate them on either core (one GPUI Fast hover halo's five pieces carried two orders). They are documented as limits in `rebuild_quads_checked`. |

### K6 — `0.12.0`'s new parts: shown, stated or recorded

D2 (c)'s rule: a new drawn part with theme-coloured visuals is shown and tested in the
showcase with Widget Info; a part that reuses a drawing path already shown, or takes only
the caller's values, is stated on the existing widget's info or recorded here. A new
widget is shown: the coverage gate asks for it, and "supported" means seen under a native
theme.

| Row (§1.3) | Decision | Options weighed and the reason |
|---|---|---|
| **14. `LiveRegion`** | **Show**: a sample on the Feedback page, a button and a `LiveRegion` whose text counts the presses, with Widget Info (the role, the polite announcement, no theme value read, the text in the inherited colour and font) and a test that a press changes the text, painted in the theme's text colour. | *Except it instead* (`docs/showcase-exceptions.toml`, "draws nothing of its own")? It draws its text, and an exception would leave a new widget unseen under every native theme. *Use it for the showcase's own status bar?* That makes the chrome depend on a sample's widget and gives it no Widget Info of its own; a sample is one small section. |
| **15. `SettingSection`** | **Show**: the Layout page's `Settings` puts its two pages under two headings, with a Widget Info claim for the heading (`sidebar_foreground` at 70 %) and a test that the heading is painted in the claimed colour. | The heading is a new part drawn in a theme colour. The Preferences sheet, the showcase's own chrome, keeps its one page without a section, as `0.10.0`'s `highlight_matches` stayed off in the chrome. |
| **16. `SettingsState`** | **Record.** | No drawing and no theme value; a page chosen from outside shows nothing a click on the sidebar does not. |
| **17. Spell checking** | **Show**, and the model's gap goes to the backlog (it states no look for a misspelled word): a sample on the Inputs page, an `Input` with a `SpellChecker` over a fixed list of misspellings and a text that holds two of them, with Widget Info for the underline (wavy, 1 px, its colour's source: the highlight scheme's `status.error`, else `ThemeColor::red`, which the connector writes from the theme's danger colour) and a test that the underline is painted, wavy, in the claimed colour. | A new drawn part in a theme colour. *A platform spell checker?* It would make the sample's content depend on the machine and its dictionaries, and the captures with it; a fixed list shows the same drawing. *Map a spelling colour from the theme?* The model states none (§6). The checker's ranges are sliced unchecked upstream, so the sample's checker returns whole words on character boundaries inside the text. |
| **18. `PopupMenuItem::danger`** | **Show**: the Overlays page's sample menu ends with a danger item after a second separator, with Widget Info claims (`danger` text, `danger` at 12 % under the pointer) and a test of both colours. | A new look of an existing widget, in a theme colour the menu did not use. It is in both menus of the page, which share the sample. |
| **19. `Kbd::label`** | **Show**: one labelled `Kbd` beside the Typography page's keystrokes, with their colour claims. | It is one more instance of a drawing path already shown, so the rule would allow a note; a sample costs one line more and shows that a label takes the theme's colours as a keystroke does. |
| **22. The pinned `Diff` header** | **State and test**: Widget Info gains the pinned bar (its `background` fill, the header's values it repeats, `sticky_header`), and a test scrolls the `Diff` and finds the bar's fill in the claimed colour. No second `Diff`. | On by default on a sample already shown; `diff_lines_down_the_middle`'s doc is corrected after the bar's height is measured in that test (S17). |
| **23. Hovered Markdown link** | **State and test**: a `link_hover` claim on `markdown`, `link_states`' note corrected, and a test that the sample's link is drawn in `link_hover` under the pointer. | On by default; the connector already writes the token. |
| **24 to 27** | **State** on the existing info (S19), and for row 27 add a note on the dialog samples that focus moves to the first control and that their composed titles give assistive technology no name. No new sample. | Each changes how a part already shown is drawn or behaves. The dialogs' missing names go to the backlog as an upstream request (a way to name a `Dialog` whose title is an element): the showcase cannot give a plain-text title without losing the title's Widget Info. |
| **28, 29, 30** | **State** where a statement exists (S20, S21); the radio group's and the native radio column's Widget Info gain one keyboard note. | Behaviour only. |
| **31** | **Record here, do not show.** | Opt-in, caller-supplied or undrawn; a menu on a tab or a bounded popover draws what the Overlays page already shows. |
| **32, 34, 35** | **Record; check on the captures and in the GPUI Fast test legs.** The one statement among them, the context menu's trigger (Shift+F10), is corrected (S19). | No new theme value. |

### K7 — What `0.12.0` lets the theme reach

Where an upstream release opens a route for a value the theme states, the connector takes
it: a connector that ignores stated theme data is a defect, not a choice.

- **A custom variant's hover label (`hover_foreground`, row 20).** Today the four public
  variants of `native_theme_gpui::variants` cannot draw `button.label(HOVER).color`,
  `button.label(HOVER; variant=Flat).color` or `toolbar.button_label(HOVER).color`, and
  Widget Info says so six times (S15).
  - *(a) Each variant sets `hover_foreground` where a rule of the theme states its label's
    colour for the hovered state*, read as `builders::hover_border` reads the hovered
    stroke (the rule's `from_state` bit): `bordered_button` from the push button's label
    (`button.label(HOVER)`), `default_button` from the default button's own
    (`button.label(DEFAULT | HOVER)`, so a hovered default button is never lettered in the
    plain button's colour), `ghost_button` from the flat button's, `toolbar_button` from
    the toolbar button's. Unstated, no call, and upstream keeps the rest colour.
    `toolkit::variants::ghost_button`, which reads only the installed theme, is unchanged:
    `ThemeColor` has no token for the value. A variant that is not built for want of its
    stroke or fill (`bordered_button`, `default_button` returning `None`) is not built
    for the label alone: a custom variant draws its colour as a border, which the theme
    would not have stated.
  - *(b) Leave the variants and reword the six lines.* The lines would then say the
    connector does not apply a value it can apply.
  - **(a).** No public function is added and none changes its signature. The bundled
    presets may well draw the same pixels: the platform facts record that four platforms
    keep the label's colour under the pointer and that Material states a hover label
    token (`docs/platform-facts.md`, §2.3, `hover_text_color`). What each preset states is
    read by a test, not assumed; a patched theme that states another colour is then drawn.
    The pressed label stays unreachable (`PRESSED_KEEPS_TEXT` stays true).
- **`Switch::label_side` (row 21).** The connector's own `widgets::Switch` already follows
  `switch.label_side`. The showcase's fallback, upstream's `Switch` in a build without the
  `widgets` feature, now can: it sets `label_side` from the theme, and its info says so.
  A public mapping function for the two-valued enum was weighed and refused: it would
  need parity exceptions in the iced and egui connectors for a one-line match. The
  README's note on upstream's switch names the setter.
- **`A11yDisabledExt` (S16).** *(a) Use gpui-base's trait and delete the connector's copy;
  (b) keep the copy.* **(b):** upstream re-exports the trait hidden and calls it "not a
  public API", does not export the struct, and gives it different impls under
  `test-support`. The backlog's request stays open with that note.
- **`App::text_scale_factor` (row 33).** Not used: `native-theme` reads the text scale on
  every platform, the theme is resolved for it, and a second reader of the same setting
  could only disagree with the first.
- **`link_hover` in Markdown (row 23)** needs no connector change: the token is written
  already, and upstream now draws it.

### K8 — Correcting S12 to S22

All are corrected in `0.8.1`. S12 is a re-citation of two ranges and two version labels;
S13 and S14 are K2 and K3; S15 and S16 are K7; S17 to S19 are K6; S20 and S21 are doc
comments rewritten to what `0.12.0` does; S22 is K6's `LiveRegion` sample, after which the
coverage gate passes with no new exception.

### K9 — The lint list

- **(a) Add `gpui_base::slider::SliderState::mapping`** to D10's `DiffFile::excerpts`: 21
  entries (*as built*: also 21, made otherwise: `char_at` removed and
  `with_font_family_overrides` added, §1.5). The deprecated `SliderState::scale`, which forwards to it, needs no entry: a
  call of a deprecated function already fails the `-D warnings` builds.
  - *Pro:* The list's own criterion, a public function that panics on its argument's
    value. No call exists in the connector or the showcase, so it costs nothing.
  - *Con:* `mapping` is forbidden whole, its safe linear and custom forms too, as
    `KeyBinding::new` is forbidden whole. `SliderState::min` and `max` assert only after a
    logarithmic mapping was set, which the entry already keeps out.
- **(b) Leave the slider out because `0.11.0`'s `scale` was never listed.** The earlier
  sweeps read doc lines that mention a panic and the lines each upgrade added; `scale`'s
  assert had no doc line and predates them. A gap found is closed, not kept.

**(a).**

### K10 — Manifests, scripts, documents

Over D11:

- **`CN/Cargo.toml`:** `0.12.0` / `0.3.15`; the features and dependencies of K3;
  `rust-version = "1.100.0"` with its measured note (K2).
- **`Cargo.lock`:** as §1.7 measured.
- **`.github/workflows/ci.yml` and `scripts/msrv_checks.sh`:** the third toolchain (K2) and
  the guarded `1.88` check (K4).
- **`scripts/check_features.sh`:** `gpui-pre` in every combination of the gpui connector
  but the two GPUI Fast-only ones (`gpui-fast` alone; every feature but `gpui-pre`), with
  the check that their tree holds no upstream GPUI (K3).
- **Every `--no-default-features` invocation of the connector** in `scripts/` and
  `.github/workflows/` names `gpui-pre`.
- **`CN/README.md`:** the engine features and the GPUI Fast-only build in *Features &
  backends*; the minimum Rust; the variants' hover label; the switch's label side.
- **`docs/todo.md`:** the dependency entry's dated line (GPUI Kit `0.12.0` taken; `notify
  9.0.0` now in the lock through gpui-component, `native-theme` still on `8.2`, the
  exception and what `1.91` would change; `fontdb 0.24.0` and `resvg 0.49` in the GPUI
  graph); the `0.11.0` entry closed as "skipped for `0.12.0`"; two upstream requests (a
  name for a `Dialog` with a composed title; `A11yDisabledExt`'s new state).
- **`CHANGELOG.md`:** over D11's entry, the minimum Rust, the engine feature and its one
  breaking case, the hover label on custom variants, the new showcase parts, the KDE items
  of K11 and K13 (K12 changes no value, K14 is deferred), and a note for `0.8.0`'s GPUI
  Fast users on `gpui-fast-macros` (§1.7).

### K11 — The scrollbar handle: `S3` under any colours, `S4` in a focused view

`0.8.0` holds Breeze's focused handle as two measured constants (`#b1d9ef`, `#2a546b`),
clears it whenever the system's colours, a palette or an explicit accent apply, and states
no pointer-on-bar handle for a focused view. §1.8 gives the rule for both.

- **(a) Derive both** in `derive()` from `(window_bg, focus)` through the `kcu_overlay`
  kernel, `S3` at 0.35 and `S4` focused at 0.5, with the guard `scrollbar_thumb_bar_hover`
  has beside it (a system that states only one of the two inputs gets the plain handle),
  and a rule for `HOVER_WITHIN` outside `UNFOCUSED_VIEW`.
  - *Pro:* Exact for Breeze Light, Dark and the custom scheme, and the same under the
    system's colours, a palette and an accent. Breeze's own two constants do not move, so
    no capture of the preset changes.
  - *Con:* One more colour in the builder's scheme, one rule, the golden snapshots. An
    application that reads the live KDE theme changes where `0.8.0` cleared the value: its
    focused-view handle becomes the tinted one, as the preset's already is. The iced
    connector draws `thumb(NONE)` for every scrollbar of an active window
    (`connectors/native-theme-iced/src/mapping/styles.rs`, `scrollbar_source`), so there
    every scrollbar takes it, as under the bundled preset today. No connector or showcase
    draws `HOVER_WITHIN`, so the new focused rule is stated and, like the unfocused one
    beside it, drawn nowhere yet.
- **(b) Derive them even where the system states only one input.** Pairs a custom focus
  colour with Breeze's stock window colour, against the rule the handle beside it follows.
- **(c) Leave both.** Leaves a measured rule unapplied for every Plasma colour scheme but
  Breeze's.

**(a).**

### K12 — `L2`'s one-step residual

§1.8: the residual comes from Qt compositing a 16-bit colour in 16 bits. The model's
`Color` could hold it (four `f32`); the `kde-breeze` builder rounds its derived colours to
8 bits (`eight_bit`, as the `0.7.2` reader did), the Inactive Highlight and the 0.3 alpha
among them.

- **(a) Record the explanation; change no value.** The comment in `kde.rs`, the issue's
  rationale and the backlog say what the measurement shows, and the bullet closes as
  explained, with the evidence folder holding the arithmetic.
  - *Pro:* True; nothing to build but text. Every toolkit composites in its own arithmetic,
    so no translucent value would make a showcase draw Qt's exact pixel.
  - *Con:* The fill stays one step off Qt's for the light scheme.
- **(b) Move the stored colour or alpha until the kernel gives `#ecf5fb`.** A value chosen
  to hit a pixel, not Breeze's 0.3 over its Inactive Highlight.
- **(c) A test that asserts 0 steps through `kcu_overlay`.** It would fail: the kernel at
  the stored values gives `#edf6fc`.
- **(d) Hold the Inactive Highlight and the alpha unrounded.**
  - *Pro:* The kernel then reproduces Qt's `#ecf5fb` (measured for the 16-bit inputs).
  - *Con:* No toolkit draws through that kernel: gpui, iced and egui composite in floating
    point, where the unrounded colour at 0.3 over white still gives blue 252, not Qt's 251.
    So it changes stored values and every `kde-breeze` snapshot for a pixel no showcase
    would show, and it leaves the builder's one rounding rule for one colour. Whether the
    kernel's unrounded Inactive Highlight equals Qt's 16-bit channels was not checked.

**(a).**

### K13 — A menu's shortcut text

- **(a) State `menu.shortcut` in `kde-breeze` for the four states** (the item label's colour
  at Breeze's 0.7, in the menu's font) **and draw it in the three toolkits, with no new
  public function:**
  - `native-theme-egui`: the menu role writes `visuals.weak_text_color` from
    `menu.shortcut(NONE).color` where stated, which egui's shortcut text takes;
  - `showcase-gpui`: `MenuLook` reads the shortcut's colour at rest, hovered and pressed;
  - `showcase-iced`: `tagged_entry` colours the shortcut's text at rest.
  - *Pro:* Stated theme data is drawn. No preset but `kde-breeze` changes.
  - *Con:* egui holds one weak colour for a style: inside a menu it also colours other weak
    text (`RichText::weak()`, a text field's hint), and it cannot follow the hovered,
    pressed or disabled shortcut. Only an application that applies the connector's menu
    role gets it. iced's `button` gives its status to its own text colour only, so a
    shortcut coloured explicitly keeps the rest colour while the row is pressed, where
    `0.8.0` let it inherit the pressed label's colour at full alpha: right in hue for the
    moment of a press, wrong in alpha always. The stored alpha is 0.7, the byte 179, one
    step above the 178 Qt paints. The egui mapping gains one row (100 to 101 model-only
    homes, 752 to 753 in all, in the Surfaces group), and the `kde-breeze` menu captures
    move.
  - *Weighed for iced:* tracking the pressed row in the showcase's state to switch the
    colour. Refused: state for one transient frame of a showcase's menu; the limit is
    recorded in Widget Info.
- **(b) State it in the preset only.** A stated colour that three showcases ignore.
- **(c) A public helper in each connector.** One line of `r.menu.shortcut(state).color` that
  neither `PopupMenu` nor `iced_aw` can take.

**(a).** The other platforms' shortcut colours stay open in the backlog.

### K14 — `TintFactor` and `TitlebarIsAccentColored`: deferred

The backlog's bullet asks that an explicit accent on a KDE theme follow the scheme's tint
and its accent-coloured title bar, as Plasma's `applyScheme()` does.

- **(a) Read both keys from `kdeglobals` into two new `OsColors` fields and run the accent
  kernel over the snapshot's colours.**
  - *Con:* The kernel's inputs are the scheme file's colours; the snapshot holds
    `kdeglobals`' colours, which `applyScheme()` already tinted towards the system's
    accent. So where the keys are in `kdeglobals` the design tints a second time and gives
    a colour Plasma never shows, and where they are not it never runs; which of the two
    holds is not established (§1.8). Its tests ran on synthetic inputs and could not see
    it. It also adds two public fields that `OsColors::new`, documented to take every
    field, would not take.
- **(b) Read the scheme file** named by `[General] ColorScheme` (its colours, its tint and
  title-bar options), as the parked branch did, and compute from those.
  - *Pro:* Plasma's own inputs; the kernel and its vectors exist.
  - *Con:* A second file to find, read and watch, new public reader data, and the question
    of what the snapshot's colours mean when the two disagree: a reader change of its own
    size, not a patch release's polish.
- **(c) Defer**, and correct the backlog's bullet, which names `kdeglobals` as the source.

**(c).** Nothing of it is built in `0.8.1`: no `OsColors` field, no `[WM]` function restored.
The bullet stays open and says what (b) needs.

### K15 — The evidence folder

- **(a) Commit the re-measurement's scripts and text outputs** (§1.8) as
  `docs/evidence/breeze-offscreen/2026-12-01/`, in the form of `2026-11-20/`, with the
  versions it ran on (`breeze 6.8.3`), and cite it from `kde.rs` and
  `docs/platform-facts.md`.
- **(b) Cite measurements that are not kept.** Against the repository's evidence standard;
  the first probes of this very section were lost that way.

**(a).**

### K16 — Three candidates refused

- **`breezerc`'s `MenuItemDrawStrongFocus`:** refused. With it off Breeze underlines the
  hovered item's label (§1.8), a part the menu's model does not have, and reading
  `breezerc` adds a second configuration cascade to the reader and the watcher.
- **Showcases reading `dialog.icon.size`:** refused, against the rule that a showcase
  draws what the theme states, and for the reason the issue's rationale gave when the
  maintainer approved it (`docs/issues/0004_kde-leftovers-rationale.md`, §3). Weighed
  alone: the gpui and iced showcases read the field, nothing else changes. Then KDE's 64,
  which is sourced, is drawn; and so are the constants of `windows-11`, `adwaita`, the
  macOS presets and `ios-13`, which nobody has sourced, in place of what those showcases
  draw today. A showcase must not put unsourced sizes on screen to gain one sourced one,
  so the order stays: the unsourced constants are unset first (the backlog's `[1.0]`
  entry), then the showcases read the field. The egui showcase's dialog draws no icon
  either way.
- **The table's vertical padding (`L4`):** refused. The table's zero-margin rule is stated
  already; the row's padding interacts with the default row height and the three
  showcases' table parity.

### K17 — A full dependency refresh

The lock was last moved crate by crate (GPUI Kit, toml, xcap); a plain `cargo update`
moves 174 packages (§1.7). The maintainer proposed running it.

- **(a) A full `cargo update` as the branch's first commit, gated on its own, with
  `gpui-fast-macros` held at `0.1.19` until U1a moves the GPUI family and the minimum
  Rust.**
  - *Pro:* The release's gates, captures and stamps run on what a fresh resolve gives
    users, and a full close-out is being made anyway. On its own commit, with the code
    unchanged, a failure is the refresh's and nothing else's; measured in advance: the
    audit passes, the workspace compiles, the minimum-Rust checks pass with the hold.
  - *Con:* One more `--commit` gate. 174 crates can move a pixel or a test that the
    measurements did not run (tests, captures); the gate and the asset run are the check.
- **(b) The refresh inside U1a, with the GPUI move.** One gate fewer, and no hold needed
  (U1a raises the minimum Rust); but U1a's first gates are read against the trial's
  lists of failing tests, and a failure there could then come from either change.
- **(c) No refresh; targeted updates only, as before.** The lock keeps drifting from
  what users resolve, and only the nightly canary sees the difference.

**(a).** The hold is itself a finding: `gpui-fast-macros 0.1.20` needs Rust `1.100` and
nothing declares it. It goes to the backlog as an upstream report and into the
`CHANGELOG` as a note for `0.8.0`'s GPUI Fast users.

## 3. Cost and risk

- **Size.** Over the `0.11.0` work: GPUI Kit `0.12.0` adds no new theme field, one new widget,
  no new public connector function, one new Cargo feature, a raised minimum Rust for one crate,
  one script, five new showcase parts (`LiveRegion`, the settings headings, spell checking, the
  danger item, the labelled `Kbd`) beside the two of `0.11.0`, and four builders that gain one
  call. The KDE part (K11 to K13, K15) changes `presets/kde.rs` (the handle's two derived
  colours, `menu.shortcut`, comments), maps `menu.shortcut(NONE).color` in
  `native-theme-egui` (one row) and draws it in the three showcases, and adds one
  text-only evidence folder; no public item of `native-theme` changes. The plan builds
  it in two units (U5a, U5b).
- **Risks to watch:**
  - **Rust `1.100.0` on the runners.** Stable is `1.100.1` on 2026-12-01; the `msrv` job
    installs `1.100.0`. The local `msrv` checks need `1.100.0` installed, the maintainer's
    permission for `~/.rustup` first.
  - **`native-theme` on Rust `1.88.0`.** U5a edits `native-theme` and U5b
    `native-theme-egui` (`1.95`); the `msrv` checks, which `--quick` and `--commit` run,
    hold both. They do not build the iced showcase, which U5b also edits; its tests on
    stable do.
  - **The GPUI Fast test legs**, unmeasured since `0.10.0`: the `Shadow` reads, the three
    ring tests on the zero-size probe (D3), the one-tab-stop rule and the hover reset of
    row 35.
  - **The captures.** Split quads and the new shadow falloff (the 0.11.0 rationale, §3),
    from `0.12.0`: the text measure rule and retained layout of `gpui-pre`, `resvg 0.49`'s
    icons, the dialogs' first-control focus (a ring may show on a dialog's capture), the
    title-bar corner, the frame shadow, the `TabBar`'s trailing space; and from K13: the
    `kde-breeze` Theme menu capture (`Preferences…` shortcut `Ctrl+,`) across all three
    showcases (`gpui`, `iced`, `egui`).
  - **macOS:** the deferred UI-font probe (row 32) lands one update later where the
    connector installs `.SystemUIFont`; the macOS runner's tests are the check.
  - **The engine feature's first use.** A feature combination nobody built before
    (`--no-default-features --features gpui-fast`) has only a `cargo check` of the
    library; the tests keep both engines.
- **Parallelism:** as the plan's §4: one builder in one tree, the documents beside it
  without cargo.

## 4. What is decided, and what is the maintainer's

1. **K1:** `0.8.1` takes GPUI Kit `0.12.0`; `0.11.0` gets no release; one specification and
   one plan.
2. **K2:** `native-theme-gpui` needs Rust `1.100.0`; nothing else moves.
3. **K3:** the connector gets a default `gpui-pre` feature, so a GPUI Fast application on
   Linux, macOS or Windows can build without upstream GPUI; an application that takes
   the connector without its defaults, and whose own gpui-kit gives no engine with
   `component`, names one.
4. **K4:** the refused `1.88` check passes `notify-types` through one listed, guarded exception; the
   workspace's minimum Rust is not touched.
5. **K5:** D1 to D12 stand, with the amendments of its table.
6. **K6:** shown: `LiveRegion`, the settings headings, spell checking, the danger menu
   item, the labelled `Kbd`; stated and tested: the pinned diff header, the hovered link;
   stated: the table header's corners, the title bar's controls, the frame shadow, the
   dialogs' focus and names, the radio group's keys; recorded: the rest.
7. **K7:** the four custom variants draw the theme's hover label; the fallback switch
   follows `switch.label_side`; the connector keeps its `A11yDisabled`; gpui's text scale
   is not used.
8. **K8 to K10:** S12 to S22 corrected; the lint list gains `SliderState::mapping`;
   manifests, scripts and documents as listed.
9. **K11 to K13, K15 (KDE):** the focused handle and the focused pointer-on-bar handle are
   derived for any colours; `L2`'s residual is recorded as explained, no value changes;
   `menu.shortcut` is stated in `kde-breeze` and drawn in the egui connector's menu role
   and the gpui and iced showcases; the measurements are committed as evidence.
10. **K14:** `TintFactor` and `TitlebarIsAccentColored` are deferred: the design written
    for them would have tinted twice or never run.
11. **K16:** `breezerc`, the showcases' `dialog.icon.size` and the table's padding stay out.
12. **K17:** a full `cargo update` is the branch's first commit, `gpui-fast-macros` held
    at `0.1.19` until the GPUI move.

**The maintainer's:** approving this rationale, the specification and the plan; the
permission to install Rust `1.100.0` under `~/.rustup` (`1.99.0` is installed); merging
pull request #13 before the release; the capture window; the draft reply to issue #4;
dating the entry and the release commit, then `scripts/publish_release.sh`.

## 5. What was checked, and what was not

**Checked on 2026-12-01:**
- The complete source diffs of §1.1, with the repository searched for each changed symbol.
- The widget catalogue on three versions under both rules (§1.1).
- The trial build (§1.7): the lock, compile on both cores and without default features,
  clippy on the default core, the default-core test suite with its 21 failures matched by
  name against the `0.11.0` trial, the GPUI Fast integration tests, the minimum Rust on
  `1.88.0` and `1.95.0`, and K3's manifest in five feature forms with its dependency
  trees.
- Every citation of the 0.11.0 specification at `0.12.0` / `0.3.15` / `0.1.20`.
- The stabilization of `std::mem::DropGuard` and `str::trim_prefix` in Rust `1.100.0`,
  from the standard library's documentation and release notes.
- The Breeze measurements of §1.8, made twice: the second time independently, on
  `breeze 6.8.3`, with scripts and outputs kept. It confirmed the handle's 15 claimed
  centres and its rule, the shortcut's rule, and the line's position, and corrected the
  Breeze version, `L2`'s explanation, the line's colour over `Base`, one shortcut value
  and what `MenuItemDrawStrongFocus=false` draws.
- The KDE part against the code and the parked branch's facts (`78ee0efd`): the handle's
  and the shortcut's arithmetic recomputed with a copy of `kcu_overlay` that passes the
  kernel's 44 vectors; the reader's source (`kdeglobals`) against the accent kernel's
  inputs (K14); egui `0.37.0`'s shortcut text.
- In the second check: the five points §1.7 lists as measured then.

**Not checked yet (measured in the build):**
- Rust `1.100.0` itself building the connector (the plan's U1a; `1.99.0` fails and
  `1.100.1` builds, both measured).
- Everything the 0.11.0 rationale's §5 lists as open, now at `0.12.0`: the GPUI Fast test
  legs, clippy on two forms, the lint sweep of the sub-crates and `gpui-fast-scheduler`,
  the planted calls, the captures on three platforms.
- What each bundled preset states for a button's hovered label (K7).
- The pinned diff bar's height against `diff_lines_down_the_middle` (S17); whether the
  dialogs' moved focus draws a ring; whether the Markdown paragraph wraps differently
  (`GB/text/inline_flow.rs:1636-1651`).
- The backlog's open upstream entries, one by one, at `0.12.0`.
- The cores' `randomized_element_tree.rs` (test-only) was not read.
- Showcase parity (`check_showcase_parity.py`) on the `kde-breeze` menu captures with the
  shortcut's colour drawn (Part 6).
- Whether `kdeglobals` carries `TintFactor` and `TitlebarIsAccentColored` (K14).
- The alpha of the handle's outlines (§1.8).

## 6. Out of scope

Over the 0.11.0 rationale's §6:

- New fields in `native-theme`'s model or its readers (a spelling colour, an editor
  line-decoration colour, a settings-heading colour, the scheme's tint and title-bar
  options).
- A platform spell checker in the showcase.
- Raising the workspace's minimum Rust, and moving `native-theme` to `notify 9.0`.
- A separate lock for the gpui connector.
- Public connector functions for `Switch::label_side`, `LiveRegion`, `menu.shortcut`, or
  `dialog.icon.size`.
- Using `App::text_scale_factor`.
- Showcase samples for `SettingsState`, `TabBar::context_menu`, `Popover::boundary`,
  `ValueMapping`, line decorations, spacer rows, gutter side and order.
- KDE: an explicit accent under a tinting scheme (K14); `breezerc`, the showcases'
  `dialog.icon.size` and the table's padding (K16); the other platforms' shortcut colours;
  the backlog's other open KDE bullets (reduced motion, a palette's Button set, the
  remaining uncited `kde.rs` constants).
- A release for GPUI Kit `0.11.0`.
