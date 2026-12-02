# GPUI Kit 0.11.0 in v0.8.1: rationale

Status: written 2026-11-29 against `v0.8.0` at `1d52741c9` (post-M5, before release); checked
the same day by two first-pass reviews, a trial build on `0.11.0` (§1.6) and a confirming
check. The work is `0.8.1`'s, on `v0.8.1-rc1` branched from `1d52741c9` (D1). For
maintainer review; the specification and implementation plan are extracted from the decisions
below after approval so the implementer agent reads only settled requirements without this
decision record in its context window.

Approved by the maintainer on 2026-11-29. Extended on 2026-12-01 by
`docs/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`: `0.8.1` takes GPUI Kit `0.12.0`, released
before any of this was built; D1 to D12 stand as that document's K5 amends them, and the
text below is left as approved. Its facts, counts and upstream lines are of `0.11.0`; the
0.12.0 rationale's §1 restates what holds at `0.12.0`. The specification drafted from it
was never approved or committed: the 0.12.0 specification replaced it. The branch was made
from `main` at the `v0.8.0` tag, not from `1d52741c9` (K5).

Names used below. `GC` and `GB` are the `src/` directories of `gpui-component` and `gpui-base`
in Cargo's registry, at `0.11.0` unless a citation names `0.10.0`. Upstream lines carry their
crate version so they do not drift. `CN` is `connectors/native-theme-gpui`; `SC` is
`CN/examples/showcase-gpui`. Repository files are cited by path and symbol or quoted phrase
rather than line number.

## 0. What this document is for

GPUI Kit `v0.11.0` was released as `native-theme` `v0.8.0` neared completion (`HEAD`
`1d52741c9`, `CHANGELOG.md` still unreleased). This document decides which release takes GPUI
Kit `0.11.0` (D1: `v0.8.1`; `v0.8.0` ships on `0.10.0`) and what full compatibility takes,
under the project's standing upgrade bar
(`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`,
`docs/archive/todo_v0.7.1_gpui-kit-0.9.1-rationale.md` N1–N6):

1. Full compatibility means more than compiling without errors: every new visual widget or
   drawn part that reads theme values is themed and demonstrated in `showcase-gpui`, with
   accurate Widget Info.
2. Every repository statement, doc comment, Widget Info note, test, or script rule that the
   upgrade makes false or incomplete is corrected in the same release.
3. The strict-panic lint list (`CN/clippy.toml`), upstream backlog (`docs/todo.md`), widget
   coverage gate (`scripts/check_widget_coverage.py`), compatibility stamp
   (`docs/COMPATIBILITY.toml`), and visual assets are re-audited against the new upstream
   closure.
4. No new public connector API or model field is invented without concrete platform facts and
   a clear need; options that carry only caller-supplied values or no new theme reads are
   recorded rather than over-engineered.

## 1. What was read and measured

### 1.1 Sources

- Upstream release notes for `longbridge/gpui-kit` `v0.11.0`
  (`github.com/longbridge/gpui-kit/releases/tag/v0.11.0`).
- Complete file-by-file source diffs of the unpacked crates in Cargo's local registry:
  - `gpui-component` `0.10.0 → 0.11.0`: 44 modified files, 3 new files
    (`input/gutter_style.rs`, `input/list_popup.rs`, `diff/pointer_tests.rs`), 1 deleted
    (`time/utils.rs`).
  - `gpui-base` `0.10.0 → 0.11.0`: 58 modified files, 4 new files (all under
    `input/editor/display_map/text_wrapper/`).
  - `gpui-kit` `0.10.0 → 0.11.0`: 0 source changes in `src/`; `Cargo.toml` changes only
    (`x11` default feature, `jiff` dev-dependency, version bumps).
  - `gpui-kit-assets` `0.10.0 → 0.11.0`: 0 source or asset changes; `default-icons.txt`
    holds the same 106 icons.
  - `gpui-component-macros` `0.10.0 → 0.11.0`: 0 source changes.
  - `gpui-pre` `0.3.12 → 0.3.14` and `gpui-fast` `0.1.17 → 0.1.19` (manifests, core
    `element.rs`, `text_system.rs`, `path_builder.rs`, `window.rs`, `rounded_clip.rs`,
    `profiler.rs`, and all `clippy.toml`-cited files). The lock holds `gpui-fast` `0.1.16`
    (only the compatibility stamp verified `0.1.17`); the `0.1.16 → 0.1.17` step is not empty
    (137 changed diff lines in `gpui-fast` `src/`, 10 in `gpui-fast-windows`) and is read in
    the upgrade unit (§5).
  - `gpui-fast-scheduler` `0.1.19` is a crate new to the lock: `gpui-fast 0.1.19` and its
    `-macos`, `-windows` and `-web` crates depend on it (`^0.1.19`) where `0.1.16` used
    `gpui-pre-scheduler =0.3.12`. It is not yet read.
- **Theme structs:** `diff -ru` on `GC/theme/`, `GB/theme.rs`, and `GB/theme_tokens.rs`
  between `0.10.0` and `0.11.0` is completely empty. **`0.11.0` adds zero `ThemeColor`,
  `Theme`, `ScrollbarTheme`, or `ResizableTheme` fields.**
- **Widget catalogue:** running `scripts/check_widget_coverage.py`'s discovery functions
  against both `0.10.0` and `0.11.0` confirms **`0.11.0` adds zero new public `RenderOnce`,
  `Element`, or `IntoPlot` widget structs**: the gate's universe (159 `gpui-component` widgets
  plus 9 `gpui-base` re-exports) is identical on both versions once `Element` is recognized
  (§1.4 S8).
- Repository inspected at `1d52741c9` (branch `v0.8.0`), and a throwaway trial build on
  `0.11.0` run there (§1.6).

### 1.2 Dependency, lock, and breaking-change audit

Compile results in this table are the trial build's (§1.6); the rest is read from source.

| Upstream change in `0.11.0` | Impact on `native-theme-gpui` and `showcase-gpui` |
|---|---|
| `gpui-kit`, `gpui-component`, `gpui-base`, `gpui-kit-assets`, `gpui-component-macros` → `0.11.0` | Breaking public-dependency bump for `native-theme-gpui`. |
| `gpui-pre` pinned to `=0.3.14` (was `=0.3.12`); `gpui-fast` floor `0.1.19` (was `0.1.16`, locked `0.1.16`) | `gpui-fast 0.1.19` switches from `gpui-pre-scheduler` to its own `gpui-fast-scheduler 0.1.19`. Both cores keep `image >= 0.25.1` (compatible with pinned `0.25.10`), `edition = "2024"`, and `std::hint::cold_path()` (`profiler.rs`, `profiler/actions.rs`, Rust 1.95.0). Neither core declares a higher `rust-version`. |
| Blanket `impl<T: Element> IntoElement for T` in `gpui-pre 0.3.14` (`src/element.rs:145`), matching `gpui-fast 0.1.19` (`src/element.rs:146`) | **1 compile error (E0119)** on the default core (trial build) in `CN/src/widgets/mod.rs` (`#[cfg(not(feature = "gpui-fast"))] impl<E: Element> IntoElement for A11yDisabled<E>`). Deleting that impl removes the last non-test `#[cfg(...gpui-fast...)]` in the library. `into_element!` is for `RenderOnce` and is unaffected. Upstream also removed ~35 manual `impl IntoElement` blocks on `Element` structs, breaking `scripts/check_widget_coverage.py`'s regex (S8). |
| `chrono` replaced by `jiff 1.0` in `gpui-base`, `gpui-component`, `gpui-kit`, and `gpui-fast 0.1.19` (`RUSTSEC-2026-0543`) | **0 compile errors** (trial build): neither `CN/src` nor `SC` imports `chrono` or passes date/time types (`CalendarState::new`, `DatePickerState::new`, `TimeFieldState::new` take `(window, cx)` only). `jiff 1.0.0`–`1.0.3` and its `jiff-*` crates all declare `rust-version = "1.85"`, well below `1.95.0`. **Important lock fact:** `gpui-pre 0.3.14` and `gpui-pre-scheduler 0.3.14` still depend on `chrono`, so `chrono` stays in every graph of this connector: `gpui-pre` is a dependency of every GPUI Kit crate and of `CN`. |
| `gpui::Shadow` (both cores: `gpui-pre 0.3.14`, `gpui-fast 0.1.19`) renamed `element_bounds` / `element_corner_radii` to `shape_bounds` / `shape_corner_radii` and made `inset` a `PaddedBool32` | **10 compile errors in `gpui-fast`-only test code** (9× E0609, 1× E0308 in `CN/src/widgets/tests.rs` and `SC/tests.rs`); the library and examples build on both cores. The rename is not one to one (`paint_drop_shadows` / `paint_inset_shadows`, `gpui-pre 0.3.14 src/window.rs:4979-5059`): an inset shadow's old `bounds` (the hole) is now `shape_bounds` and its old `element_bounds` is `bounds`; a drop shadow's old `bounds` is `shape_bounds`, its new `bounds` is the shape grown by 3 × blur, and `element_bounds` is no longer recorded. So a test line `let hole = ring.bounds` still compiles and silently reads the element; the tests are adapted by meaning, not by name. Not found by reading; see §1.6. |
| Linux `gpui-kit/x11` moved from unconditional platform features to `default = ["component", "assets", "x11"]` (`gpui-kit 0.11.0 Cargo.toml:46-50, 237-240`) | `CN/Cargo.toml` already has `default-features = false` in `[dependencies]` (Wayland-only library consumers are not forced onto `libxkbcommon-x11`) and keeps default features in `[dev-dependencies]` (so `showcase-gpui` and tests keep X11 + Wayland). |
| Non-generic `Path`, `WindowBounds::centered` taking `Option<DisplayId>`, `FillOptions::tolerance` removed | **0 compile errors** (trial build): `CN/src/widgets/checkbox.rs` uses `PathBuilder::stroke(stroke)`, unchanged in `gpui-pre 0.3.14` (`src/path_builder.rs:126-134`); 0 occurrences of `WindowBounds::centered`, `FillOptions`, or generic `Path<T>` in `CN`. |

### 1.3 What `0.11.0` adds or changes that draws

Every drawing or interactive UI change found across the release notes and the full file diffs:

| # | Addition / change | What it draws and from which theme values | Status in `v0.8.0` today |
|---|---|---|---|
| 1 | `Input::list(&Entity<ListState<D>>)` (`GC/input/input.rs`, `GC/input/list_popup.rs`) | HTML `<input list>` suggestion dropdown under a focused, editable single-line `Input` (opened by typing or pressing Down). Renders `List::new` inside `popover::dropdown_popup` with `.popover_style(cx)` and `DROPDOWN_LIST_PADDING` (`list_popup.rs:110-116, 394-428`). `list_popup.rs` reads no theme token itself; `popover_style` (`GC/styled.rs:186-194`) gives the `popover` fill, `popover_foreground` text, `radius` corners and, in place of a border, a 1 px spread shadow ring in `foreground` at 10% (`popover_ring`, `POPOVER_RING_INK = 0.1`, `GC/styled.rs:28, 36-38, 59-74`); the rows are `List`'s, with its `list_*` tokens. | Not shown in `SC`. |
| 2 | `Editor::gutter_style(GutterStyle)` (`GC/input/gutter_style.rs`, `GC/input/editor.rs`, `GC/input/input.rs:565-567`; `GB/input/editor/mod.rs` `EditorLineNumberRenderer`) | Per-editor override of gutter gap, normal/active line-number colors, font family, and font size. When unspecified (`GutterStyle::default()`, which `Input::render_editor` now installs unconditionally on `BaseEditor`), reads `cx.theme().foreground` (active line number) and `cx.theme().muted_foreground` (inactive) directly (`gutter_style.rs:76-82`), replacing `InputEditorStyle`'s role for `Editor` line numbers. | `demo::editor` renders through `GutterStyle::default()` automatically; `SC/info/typography.rs` still cites `InputEditorStyle` at `input/input.rs` (S4). |
| 3 | `EditorState` public folding (`fold_all`, `unfold_all`, `fold_at_level`, `set_folded`, `fold_candidates`) and `active_line_only_when_focused` (`GB/input/base/state.rs`) | Programmatic folding (draws existing fold chevrons) and gating the active-line highlight/number on editor focus. No new theme tokens. | Not called in `SC`; `demo::editor` already shows interactive fold chevrons. |
| 4 | `Diff::span_highlights(DiffSpanHighlight)` (`GC/diff/decoration.rs:64-118`, `GC/diff/mod.rs:1717-1735`) | Emphasizes byte-range character spans inside diff lines (above syntax, inline-change emphasis, and `DiffDecoration`; below live text selection). Defaults to `cx.theme().warning.opacity(0.5)` fill (`GC/diff/mod.rs:1728`); accepts explicit background, foreground, and 1 px underline. | Not shown in `SC` (`demo::diff` shows `DiffDecoration` only). |
| 5 | `Diff` pointer text tracking (`on_text_hover`, `on_text_click`, `text_cursor`, `DiffTextPosition`) and `DiffFile::excerpts` (`GC/diff/mod.rs`, `GC/diff/conflict.rs:143-175`, `GC/diff/document.rs`, `GC/diff/selection.rs`) | Caller-driven hover/click callbacks on diff text and partial files rendered at their own line numbers. No new theme tokens. | Not shown in `SC`. |
| 6 | `Scrollbar::placement(ScrollbarPlacement)` and `EditorState::scrollbar_placement` (enum `GB/scrollbar.rs:653-678`, setter `:978`, re-exported at `GC/scroll/mod.rs:7`; `GB/input/base/state.rs`) | Places vertical scrollbar on left (`BottomLeft`, `TopLeft`) and/or horizontal scrollbar on top (`TopRight`, `TopLeft`), flipping visibility slide translation (`GB/scrollbar.rs:476-494`). Uses existing `ScrollbarTheme` tokens. Note: `GC/scroll/scrollable.rs` (`overflow_*_scrollbar`) is unchanged and exposes no placement setter. | Not shown in `SC`; `CN`'s `geometry::scrollbar_gutter` pads the right edge (`pr(track_width)`) for `overflow_y_scrollbar`. |
| 7 | `TitleBar` Linux `WindowButtonLayout` (`GC/title_bar.rs:125-158, 373-380, 455-496`) | On Linux CSD, reads `cx.button_layout()` (defaulting to `WindowButtonLayout::linux_default()`) and subscribes to `observe_button_layout_changed`, rendering `WindowControls` in `"window-controls-start"` (`layout.left`) and `"window-controls"` (`layout.right`), filtered by `window.window_controls()`. Outer bar uses `.flex_row()` and `.pl(TITLE_BAR_LEFT_PADDING)` on Linux (not RTL-mirrored). Uses existing `ControlIcon` glyphs and `title_bar*` tokens. | `SC` already shows `TitleBar`; `SC/info/chrome.rs` does not mention Linux button layout (S5). |
| 8 | `DockArea::set_split_divider_line_visible(bool)` (`GC/dock/mod.rs`, `GC/dock/dock.rs`, `GC/resizable.rs:78-119`) and `ResizableState::is_resizing()` + hidden-panel fixes (`GB/resizable/mod.rs`, `GB/resizable/panel.rs`) | Optionally omits the 1 px resting `border` hairline on dock split handles (keeping layout width and hover/drag pill). Hidden `ResizablePanel`s now collapse to `px(0.)` and are skipped during handle drags (`sync_panel_visibility`, `previous_visible_panel`, `resize_panel_at_handle`), and `ResizableState::clear` clears `resizing_panel_ix`. | `SC` does not use `DockArea`; `SC/app.rs` carries a now-false comment about hidden panels and `clear()` (S7). |
| 9 | `Input::render` sets `.text_color(cx.theme().foreground)` (`GC/input/input.rs:875`) | Explicitly sets `cx.theme().foreground` on `Input` before `.refine_style(&self.style)` so an `Input` hosted outside `Root` inherits theme foreground instead of black. `geometry::input` and `geometry::text_area` still win through `refine_style`. | `SC/info/inputs.rs` and `SC/info/typography.rs` state the opposite (S3). |
| 10 | `Dialog` CSD window-padding inset (`GC/dialog/dialog.rs:748-754`, plus `impl Styled for BaseDialogRoot`) and `Root` deferred notifications (`GC/root.rs:188-206`) | Anchors `Dialog` host and backdrop inside `window_paddings` (`top`, `left`, `w`, `h`) so they stay inside a client-decorated window frame rather than covering the shadow inset. Defers `Root`'s notification stack at priority `11 + active_dialogs.len()` so toasts stay above embedded base dialogs. | `SC/info/overlays.rs` notes backdrop click bounds without mentioning CSD inset (S6). |
| 11 | `gpui-base` `Tab` left-click focus (`GB/tabs.rs:196-207`) + `Root` unfocused `Tab`/`Shift-Tab` keystroke observer (`GB/root.rs:188-210`) + `SelectableText::reveal_range`/`on_reveal` (`GB/selectable_text.rs`) + minor fixes | Left-clicking an enabled `gpui_base::Tab` now calls `window.focus(handle, cx)` and `window.prevent_default()` (unless the default was already prevented). `Root` now advances focus on `Tab`/`Shift-Tab` when nothing in the window is focused. Minor non-themed fixes: `Button::aria_expanded`, `PopupMenu` scroll-height measurement, `TableState::set_selected_*` no-scroll, `Icon` debug-only missing-asset warning, `Kbd` Windows formatting, `gpui-component`'s `Tab` (`GC/tab/tab.rs`, Folder variant) `PathBuilder::fill()` without tolerance (may move pixels of `SC`'s Folder tab bar), `Notification` `.detach()`, `TextView` inline-flow cache keying on theme mono font and background. | **Breaks existing `widgets::TabBar` tests and docs** (S1). |

Two changes in the cores, below `gpui-component`, found by the trial build (§1.6) rather than
by the diffs above:

| # | Change | What it draws | Status in `v0.8.0` today |
|---|---|---|---|
| 12 | `Window::paint_quad` splits a quad (`gpui-pre 0.3.14 src/window.rs:5112-5219`, `insert_quad` `:5131`, `largest_border_interior` `:5061`; `gpui-fast 0.1.19 src/window.rs:5172-5282`, one draw order for the pieces in `fast/scene.rs:564-612`). In `0.3.12` (`window.rs:4951`) a quad with a fill was recorded whole. Now a quad with a fill and any border or radius is recorded as an interior piece (radii and border widths 0, mask cut to the interior) plus up to four strips (the whole quad, mask cut to each non-empty strip; empty strips are dropped by `Scene::try_insert_primitive`, `gpui-pre 0.3.14 src/scene.rs:225-229`); a square solid border with no fill or an opaque border colour (a plain border) is recorded as up to four **fills** in the border colour (or a single fill in the border colour when `inner_bounds.is_empty()`, `window.rs:5172-5175`); overlapping quads share one draw order (`bounds_tree.rs:123-154`, `PrimitiveKind::Quad::max_shared_kind` in `scene.rs:475-482`). | The same pixels, read from the source for the wgpu renderer: the pieces tile the quad, `clip_to_mask` cuts the geometry (`gpui-pre-wgpu 0.3.14 shaders.wgsl:216`) and the pipeline takes one sample per pixel, so each pixel is drawn by one piece. The Metal and DirectX shaders were not read. Not checked on a GPU render at any scale; the captures are the check (§3). | Breaks the tests' scene readers, which assume one record per filled quad (S11). |
| 13 | The drop-shadow shader (`gpui-pre-wgpu 0.3.14` `fs_shadow`: `blurred_rounded_rect` instead of four Gaussian samples; the same in `gpui-fast-wgpu 0.1.19`, read only) | A shadow of the same theme blur and colour renders with a different falloff. No new theme value. | Every shadow in the showcase (menus, popovers, dialogs, the ring shadows); seen in the asset run. |

### 1.4 Statements, tests, and scripts the upgrade makes false or broken

| # | Location | What it says / checks today | Why `0.11.0` makes it false or broken |
|---|---|---|---|
| S1 | `CN/src/widgets/tab_bar.rs` (doc + right/middle `on_mouse_down` comment), `CN/src/widgets/tests.rs` (`a_click_keeps_the_focus_and_the_keys_move_it`, `the_keyboard_focused_tab_draws_the_ring_inside`, `a_press_on_a_tabs_scroll_probe_moves_no_focus`, `a_click_asks_for_the_reveal_before_the_handler`), `CN/README.md` (*Theme-drawn widgets*) | "a click activates a tab and never moves the focus"; "the tabs take it from the keyboard only"; tests assert `!anything_focused(cx)` after clicking `tab1`, that clicking `tab2` leaves focus and the ring on `tab0`/`tab1`, that a Left press on the probe pixel moves no focus, and that the click handler sees the strip's offset from before the click's reveal. | **Broken / false** (the first and the last test fail in the trial build; the last because the press now focuses the tab, so `TabBar::render`'s focus-follow reveal scrolls the strip on the frame between press and release, and the handler sees the new offset: -40 px, not 0). `GB/tabs.rs:196-207` now explicitly calls `window.focus(handle, cx)` on left mouse down. The 1 px focus probe at the top-left of each tab's padding box (`tab_bar.rs`) has an `on_any_mouse_down(|_, w, _| w.prevent_default())` that trips `GB/tabs.rs:200`'s `!window.default_prevented()` guard, so a press on that pixel would not focus the tab. See D3. |
| S2 | `CN/src/widgets/mod.rs` (`A11yDisabled` doc + `#[cfg(not(feature = "gpui-fast"))] impl<E: Element> IntoElement`), `CN/Cargo.toml` comments, `CN/README.md` (*Compatibility*, *Backends*) | Implements `IntoElement` for `A11yDisabled` on `gpui-pre` because `gpui-pre 0.3.12` lacked the blanket impl; README cites `0.10.0` / `0.3.12` / `0.1.16`. | **Compile error (E0119)** on `gpui-pre 0.3.14` (`src/element.rs:145`). Removing the impl leaves zero non-test `cfg(...gpui-fast...)` code in `CN/src`, making `README.md`'s existing claim that `gpui-kit/gpui-fast` (with `component`) switches all crates without `native-theme-gpui/gpui-fast` true again. See D4. |
| S3 | `SC/info/inputs.rs` (`input` incl. its `"disabled text colour"` note and the comment "Input takes only the fill from input_style and drops its foreground (input/input.rs:715) …", `textarea`, `number_input`'s `"text, inherited"` claim and the comment above it, `native_number_input`'s `"text"` instance), `SC/info/mod.rs` (the geometry notes' `"input"` entry, "… the root sets none of its own …"), `SC/info/typography.rs` (`editor`), `SC/info/leaves.rs` (the field-text note citing `input/input.rs:729, input_style`), `CN/src/mapping/geometry.rs` (module doc and the public `input` builder's doc, published on docs.rs), `CN/src/toolkit/geometry.rs` (doc and assertion message of test `a_field_draws_its_text_in_the_platforms_input_colour`), `CN/README.md` (the displacement paragraph: "`input` and `text_area` the window's `foreground`, which a field's text inherits") | "Input sets no text colour of its own"; "Input takes only the fill from input_style and drops its foreground ... so the text takes the colour the showcase sets on its window"; "the window's text colour at half alpha"; color claims cite `"showcase"`. | **False.** `GC/input/input.rs:875` now calls `.text_color(cx.theme().foreground)` before `.refine_style(&self.style)`. An unrefined `Input`/`Textarea`/`Editor` now draws `foreground` from `gpui-component/input/input.rs:875`, not from the showcase's window style (`geometry::input` / `text_area` still override it via `refine_style`). |
| S4 | `SC/info/typography.rs` (`editor`) | Line-number color claims cite `gpui-component/input/input.rs:578-579` (`set_editor_style`) and prose says "the block's foreground reaches only the current line's number"; the `"style block"` not-themeable note and the code comment citing `element.rs:3592` say the same. | **Stale / inaccurate.** `GC/input/input.rs:565-567` now hands `GutterStyle::default()` to `BaseEditor::with_line_number_renderer`, and `GutterStyle::shape_line_number` (`GC/input/gutter_style.rs:76-82`) reads `cx.theme().foreground` (`:78`) and `cx.theme().muted_foreground` (`:81`) directly. |
| S5 | `SC/info/chrome.rs` (`title_bar`, `title_bar_sample`) | Describes Linux window controls without mentioning desktop button layout placement. | **Incomplete.** `GC/title_bar.rs:125-158, 373-380, 455-496` now follows `cx.button_layout()` on Linux CSD (controls may appear on the start/left edge as well as the right, and update live). |
| S6 | `SC/info/overlays.rs` (`dialog` "closes" note), `SC/info/chrome.rs` (the command palette's same note) | Mentions backdrop close 34 px below the window's top (`dialog/dialog.rs:739`), without noting CSD frame inset. | **Incomplete / shifted line.** `GC/dialog/dialog.rs:748-754` now anchors the host and backdrop inside `window_paddings` under client-side decorations. |
| S7 | `SC/app.rs` (`Showcase::rearrange` doc), `docs/showcase-exceptions.toml` (`ResizeHandle`) | `app.rs` says a hidden `ResizablePanel::visible` keeps bounds counted during drags and `ResizableState::clear` leaves `resizing_panel_ix` set; `showcase-exceptions.toml` says each panel after the first adds a handle (`resizable/panel.rs:395-401`). | **False.** `GB/resizable/mod.rs:214-232, 314-318, 336-354` and `GB/resizable/panel.rs:338, 398` now collapse hidden panels to `px(0.)`, skip them in drags, attach handles via `previous_visible_panel`, and clear `resizing_panel_ix` in `clear()`. See D8. |
| S8 | `scripts/check_widget_coverage.py` (`RENDER_IMPL`, docstring, self-test) | `RENDER_IMPL` matches `RenderOnce|IntoElement` only; docstring and self-test cite `0.10.0`. | **Broken on `0.11.0`.** The gate's universe is `gpui_widgets(gpui-component)` plus `gpui_base_reexports(...)`: on `0.10.0`, 159 widgets plus 9 re-exports (`GridLayout`, `PlotAppearScope`, `PlotElement`, `ResizablePanel`, `ResizablePanelGroup`, `ResizeHandle`, `ScrollableMask`, `Scrollbar`, `VirtualList`). On `0.11.0` today's rule drops 8 that now implement `Element` only (`ContextMenu`, `TextView`; `PlotAppearScope`, `PlotElement`, `ResizeHandle`, `ScrollableMask`, `Scrollbar`, `VirtualList`), and the 5 of them excepted in `[gpui]` (`PlotAppearScope`, `PlotElement`, `ResizeHandle`, `ScrollableMask`, `VirtualList`) fail as stale exceptions. Adding `Element` to `RENDER_IMPL` gives the identical 159 + 9 set on both versions (recomputed with the script's own functions). See D7. |
| S9 | `TableState::set_selected_*` no-scroll change (`GC/table/state.rs:547-670`) | Verified: 0 call sites in `CN/src` and `SC`. | No breakage; recorded so it is not re-checked. |
| S10 | Version strings and floors in `CN/Cargo.toml`, `CN/README.md`, `SC/tests.rs` (`the_fallback_stack_copy_is_gpuis`), `scripts/check_release.sh` (`--exclude gpui`), `docs/COMPATIBILITY.toml` | Name `0.10.0`, `0.3.12`, `0.1.16`/`0.1.17`. Note: `GPUI_FALLBACK_STACK` lines did **not** move (`gpui-pre 0.3.14 src/text_system.rs:261-272`, `gpui-fast 0.1.19 src/text_system.rs:262-273`); only the cited version labels in `SC/tests.rs` and `SC/inspector.rs` need updating. | Fails `CN/src/compat.rs` and `COMPATIBILITY.toml` checks until bumped and re-stamped (`compat::the_readme_states_the_manifest_floors`, `compat::the_quick_start_states_the_manifest_floors` fail in the trial build). |
| S11 | `CN/src/widgets/scene_read.rs` (the scene readers of both cores) and the readers in `CN/src/widgets/tests.rs` and `SC/tests.rs` | One record per filled quad, and up to four whole-quad strips per border-only quad (as `0.3.12` recorded them), each with its own corners, border widths and mask; some readers pick a quad by `max_by_key(\|q\| q.order)`. | **Broken** by §1.3 row 12: 14 tests fail on the default core in the trial build, all passing on `0.10.0` and all traced to the split (before/after quad dumps): the TabBar flares and seam (`the_selected_tab_curves_out_at_its_feet`, `the_flares_outlast_a_frame_with_nothing_changed`, `a_bottom_indicator_reaches_the_bottom_of_a_tab_that_curves_out`, `the_flares_are_painted_after_every_tab`, `at_a_fractional_scale_no_seam_opens_between_fill_and_outline`), `a_band_without_a_colour_takes_the_thumbs_hover`, `an_indeterminate_checkbox_draws_the_checked_box_and_a_dash`, the table (`a_hovered_table_row_takes_the_hover_border`, `no_row_is_outlined_where_the_hover_stroke_is_0_wide_or_none`, `the_row_fills_are_rounded_where_they_meet_the_frame`, `the_tables_header_sections_take_the_hovered_and_pressed_fills`), the charts (`the_area_charts_hover_marks_are_its_line_colour`, `the_radar_charts_hover_dots_are_its_series_colours`) and `adwaitas_segmented_control_and_expander_are_drawn_as_stated`. The `order` readers still pass only because `max_by_key` returns the last of equal maxima. No connector or showcase defect. The rebuilt quads become the default for every scene reader of both test modules, not only for these 14 tests, since absence assertions and the `gpui-fast`-only readers would otherwise pass vacuously on pieces. See D12. |

### 1.5 Backlog (`docs/todo.md`), lint list (`CN/clippy.toml`), and cited upstream lines

- **Backlog (`docs/todo.md`):** Of its GPUI-related `[upstream]` entries:
  - **`Document gpui_kit::GPUI_FAST`** (created in `0.10.0` T7 solely to catch E0119 on
    `A11yDisabled`): **obsolete once `A11yDisabled`'s `IntoElement` impl is deleted** (D4).
  - **`a public way to mark an element's accessibility node disabled` (`A11yDisabledExt`)**:
    stays open (still `pub(crate)` in `gpui-base 0.11.0`), but loses the second reason added in
    `0.10.0` T7 (the E0119 backend-mismatch risk).
  - **Still open and verified unchanged in `0.11.0` / `0.3.14` / `0.1.19`:** `Textarea` padding
    (`input/textarea.rs` unchanged), `Tabs` focus callback (`GB/tabs.rs` still exposes no
    focus callback/event), `highlight_matches` single-color limit, `reduce_motion` getter,
    `Settings`/dock splitter handle appearance (`dock/dock.rs` still uses
    `render_resize_handle_with`), `gpui-fast` `Window::painted_quads()` omitting rounded-clip
    layers, `gpui-pre` rounded clip, `TextSystem::try_resolve_font`.
- **Lint list (`CN/clippy.toml`):**
  - All 19 existing `disallowed-methods` paths still exist (`gpui_base::Spring::with_damping`
    and `with_epsilon` are `pub const fn` at `GB/motion.rs:628, 672`); the trial build's
    `cargo clippy` on the default core reports none unresolvable. Several cited lines shifted in
    `gpui-pre` and `gpui-fast` (e.g. `Window::paint_image`'s doc line to `gpui-pre 0.3.14
    src/window.rs:5540` / `gpui-fast 0.1.19 :5594`; the run slicing to `gpui-pre-wgpu 0.3.14
    src/cosmic_text_system.rs:1076` / `gpui-fast-wgpu 0.1.19 :1092`). No cited `gpui-base` line
    moved (`rope_ext.rs` is byte-identical).
  - Diffing non-test production code across `gpui-base 0.10.0 → 0.11.0`, `gpui-component
    0.10.0 → 0.11.0`, `gpui-pre 0.3.12 → 0.3.14`, and `gpui-fast 0.1.17 → 0.1.19` (not yet
    `0.1.16 → 0.1.17`, §1.1) found
    **1 new caller-input assertion in a public method**: `gpui_component::diff::DiffFile::excerpts`
    (`GC/diff/conflict.rs:143-158`), which executes `debug_assert!(..., "excerpt parts must
    come in file order without overlap")` on caller input (line 155). The remaining added
    `debug_assert!`/`expect` lines in `gpui-pre 0.3.14` and `gpui-fast 0.1.19` are internal
    invariants (`path_winding.rs`, `scene.rs`, `fast/rounded_clip*.rs`, test modules). Sub-crates
    (`gpui-pre-*`, `gpui-fast-*`) and the new `gpui-fast-scheduler` were not fully read here and
    are swept in the upgrade unit (§5).
- **Gate-read upstream line citations (`SC/info/`),** counted by the gates themselves in the
  trial build (§1.6): `every_colour_claim_is_read_at_the_line_it_cites` fails **160 of 993**
  colour claims: 4 at `native-theme-gpui/widgets/mod.rs:506/:507` (moved by deleting
  `A11yDisabled`'s `IntoElement` impl, updated cleanly with `SC/tests.rs`'s `ring_findings`
  assertion in D4) and 156 at upstream lines (by cited file: `button/button.rs` 76, `diff/mod.rs` 18, `tab/tab.rs` 16,
  `input/input.rs` 16, `table/state.rs` 12, `title_bar.rs` 9, `dialog/dialog.rs` 4, `kbd.rs` 2,
  `resize_handle.rs` 2, `gpui-base` `input/base/element.rs` 1), and
  `every_prose_citation_still_exists` fails **81 of 1332** prose citations. The gates report
  only that a cited line no longer holds the claim; a moved line and a changed meaning (S3, S4)
  look the same to them.

### 1.6 The trial build (2026-11-29)

A throwaway build in the main tree, reverted afterwards (`Cargo.lock` byte-identical):
`CN/Cargo.toml` on `0.11.0` / `0.3.14`, `cargo update -p gpui-kit -p gpui-component -p gpui-base
-p gpui-pre`, the `A11yDisabled` impl deleted.

- **Lock:** as D11 states (no unrelated bump, no new duplicate, one `skrifa` for egui).
- **Compile:** default core and `--no-default-features`: the E0119 only, then clean;
  `gpui-fast --all-targets`: 10 errors in test code (§1.2, `Shadow`); `cargo clippy -D
  warnings` on the default core: clean; Rust `1.95.0` `cargo check` on the default core: clean.
- **Tests** (`check_release.sh`'s nextest invocation for the gpui crate, default core): 1006
  run, 20 fail, all 20 passing at `HEAD` on `0.10.0`: the two compat floors (S10), the two
  claim gates (§1.5), two TabBar focus tests (S1) and 14 scene-reading tests (S11). Each was
  traced to its cause by before/after quad dumps and prints; none is a connector or showcase
  defect.
- **TabBar probe** (D3): measured with `px(0.)` and with the listener removed.
- **Other legs:** no-default-features lib tests, 335 run, the same four gate and compat
  failures; `gpui-fast` integration tests (`--test '*'`), 19 pass.
- **Not measured:** the `gpui-fast` lib and showcase tests (their test code does not build
  until the `Shadow` reads are adapted), clippy on the `gpui-fast` and no-default-features
  forms, the `gpui-fast` scene recording (read, not dumped), a GPU render of the split quads.

## 2. Decisions

### D1 — `v0.8.0` or a later release

Cargo facts that bound the options: `gpui-kit 0.10.0` (along with `gpui-component 0.10.0` and
`gpui-base 0.10.0`) pins `gpui-pre =0.3.12` and `0.11.0` pins `=0.3.14`, and one graph holds
one `0.3.x` of a crate, so the resolver backtracks: an application on GPUI Kit `0.10.0` that
runs `cargo update` keeps `native-theme-gpui 0.8.0` automatically (its `native-theme = "0.8.0"`
requirement admits `native-theme 0.8.1`), and nothing breaks. (At `0.7.1 → 0.7.2`, both GPUI
Kit `0.9.1` and `0.10.0` pinned `gpui-pre =0.3.12`, so Cargo did not backtrack and `0.7.2`'s
CHANGELOG told `0.9.1` users to pin `"=0.7.1"`; here `gpui-pre`'s pin change makes the
backtrack automatic.) The project made GPUI Kit moves in patch releases twice (`CHANGELOG.md`
`0.7.1` and `0.7.2`) and promises no compatibility before `1.0`.

- **(a) Ship `v0.8.0` on GPUI Kit `0.10.0` now, upgrade in `v0.8.1`.**
  - *Pro:*
    1. An application on GPUI Kit `0.10.0` gets the new model: `0.8.0` is the new model on
       `0.10.0` and `0.8.1` on `0.11.0`, so its two migrations are separate. This difference
       is permanent.
    2. `v0.8.0` goes out as soon as the maintainer merges and tags it, on a close-out that is
       green now (`1d52741c9`); a green state is perishable (`0.7.2`'s asset run was repeated
       after new advisories). Every `0.8.0` user, issue #4's reporter among them, stops waiting.
    3. What the trial build could not measure (the `gpui-fast` test legs, a GPU render of the
       split quads, the new shadow shader, the sub-crate panic sweep; §5) stays out of
       `0.8.0`: under the rule that a defect found before a release is fixed before it ships,
       a defect there blocks only `0.8.1`. Fresh upstream releases have broken before
       (`CHANGELOG.md` `0.7.1`: GPUI Fast `0.1.16`/`0.1.17` made gpui-base fail to compile).
    4. One upstream move, one small release, as `0.6.1`, `0.7.1` and `0.7.2` did.
  - *Con:* One more crates.io publish of 6 publishable crates (`native-theme`,
    `native-theme-build`, `native-theme-gpui`, `native-theme-iced`, `native-theme-egui`,
    `native-theme-egui-widgets`; `native-theme-derive` was removed in `0.8.0`), with its tag,
    GitHub release and docs.rs check, all the maintainer's hands. `0.8.0` is behind upstream
    from its first day (upstream releases about weekly): an application on GPUI Kit `0.11.0`
    cannot use it and waits for `0.8.1`, as long as it would wait under (c).
- **(b) Ship `v0.8.0` on GPUI Kit `0.10.0`, upgrade in `v0.9.0`.** Dominated by (a): Cargo
  already keeps `0.10.0` applications on `0.8.0`, so a minor bump buys nothing and spends the
  next minor number.
- **(c) Include GPUI Kit `0.11.0` in `v0.8.0` before tagging.**
  - *Pro:* One release: `v0.8.0` is unreleased (`CHANGELOG.md` undated) and current on its
    first day. The close-out (compatibility stamp, asset run with desktop captures, full check,
    CI) is done once more under (a) too, for `0.8.1`, so (c) costs no extra close-out.
  - *Con:* An application on GPUI Kit `0.10.0` never gets the new model: it stays on `0.7.2`
    and must port to the new model and to `0.11.0`'s breaks (§1.2) in one step. `v0.8.0` waits
    for the whole upgrade, which the trial build (§1.6) shows is larger than reading suggested,
    and carries everything still unmeasured; the green close-out at `1d52741c9` is thrown away.

A GPUI Kit release that appears after this document is approved goes to a later release under
either choice, so the target cannot move again.

**(a).** Both choices do the same upgrade and the same one further close-out; (c) saves one
publish, while (a) gives GPUI Kit `0.10.0` applications the new model, ships `0.8.0` now on
its green checks, and keeps the unmeasured parts of a days-old upstream release out of it.
The `0.8.1` work branches from `1d52741c9` and can start before `0.8.0` is merged.

### D2 — Scope of `0.11.0` support

- **(a) Compile-only bump** (manifest, lock, `A11yDisabled`, `check_widget_coverage.py`,
  citations, compatibility stamp).
  - *Pro:* Fastest path; no showcase additions.
  - *Con:* Violates the project's standing upgrade bar (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`
    §0): new themed visual elements (`Input::list`, `DiffSpanHighlight`) would go unshown and
    untested in `showcase-gpui`.
- **(b) Exhaustive demo of every `0.11.0` API** (including `DiffFile::excerpts`,
  `Diff` pointer links, custom-colored `GutterStyle`, a left-scrollbar demo, a hidden-hairline
  `DockArea` demo, `SelectableText::reveal_range`).
  - *Pro:* Touches every bullet of upstream's changelog.
  - *Con:* Overcomplicates the showcase with duplicate demos that read no new theme values
    (or, for custom `GutterStyle` colors, actively *hide* the native theme behind invented
    override colors), adds noise to screenshots, and risks inventing public connector APIs
    without platform facts.
- **(c) Standing rule (by kind, matching `0.10.0` T1 (c) and `0.9.1` N1–N2):** build + gate
  fixes, correct every false/incomplete statement (S1–S11), demonstrate every new drawn part
  with theme-colored visuals in `showcase-gpui` (D6), update `clippy.toml` and `docs/todo.md`,
  and record caller-only / non-themed options without adding model fields or speculative
  connector APIs.
  - *Pro:* Meets the full-compatibility bar cleanly, keeps connector parity against `iced`
    and `egui` untouched (0 new public connector functions), and keeps showcase additions small
    and high-signal.
  - *Con:* Leaves opt-in non-themed APIs (`DiffFile::excerpts`, `ScrollbarPlacement`,
    `DockArea` hidden hairline, `SelectableText::reveal_range`) documented rather than
    separately demoed.

**(c).** Directly matches the project's established bar without bloating the showcase or
inventing unsourced APIs.

### D3 — `widgets::TabBar` pointer focus (`gpui-base 0.11.0 src/tabs.rs:196-207`)

In `gpui-base 0.10.0`, left-clicking a `Tab` accidentally did not focus it because
`GB/tabs.rs:194` called `cx.stop_propagation()` before `Div`'s automatic pointer-focus
handler ran (`0.10.0` rationale T4). In `gpui-base 0.11.0`, upstream intentionally changed
left-click on an enabled `Tab` to focus the tab (`window.focus(handle, cx)` +
`window.prevent_default()`, `GB/tabs.rs:196-207`).

- **(a) Follow `gpui-base 0.11.0`:** left-clicking an enabled tab moves focus to that tab.
  Keep the existing right- and middle-click `window.prevent_default()` guards in
  `CN/src/widgets/tab_bar.rs` so secondary mouse buttons do not steal focus.
  - *Pro:*
    1. Matches upstream `gpui_component::TabBar` (same `gpui_base::Tab` primitive) and
       standard accessible tablist behavior (click a tab, then immediately navigate with
       Left/Right/Home/End).
    2. `widgets::TabBar`'s focus-ring logic already handles pointer vs. keyboard focus
       via `focus_followed_key` (`CN/src/widgets/mod.rs`) and `OwnTrigger::KeyboardOnly`
       (`CN/src/widgets/tab_bar.rs`). No preset gives the tab a ring of its own, so tabs take
       the global `focus_ring`. On kde-breeze, windows-11 and material-3 (trigger
       `KeyboardOnly`) and on adwaita and the macOS presets (trigger unstated, which
       `ThemeSource::ring` resolves to the tab's `OwnTrigger::KeyboardOnly`, as gpui-component's
       own tab), a click focuses the tab **without** a ring (`window.last_input_was_keyboard()`
       is `false`) and clears a keyboard ring on another tab instead of leaving it stranded. On
       ios (`FocusTrigger::Always`) a click focuses and rings the tab, as `Checkbox`, `Radio`,
       `Switch` and `Slider` do there.
    3. Zero workaround fighting `gpui-base`, whose own comment states the intent ("Stopping
       propagation skips Div's automatic focus handler", `GB/tabs.rs:197-198`).
  - *Con:* Requires updating `CN/src/widgets/tab_bar.rs` doc, `CN/README.md`, and four tests
    in `CN/src/widgets/tests.rs` (`a_click_keeps_the_focus_and_the_keys_move_it`,
    `the_keyboard_focused_tab_draws_the_ring_inside`, `a_press_on_a_tabs_scroll_probe_moves_no_focus`,
    `a_click_asks_for_the_reveal_before_the_handler`), plus the focus probe of each tab
    (below). The last test's contract changes with the focus: the press focuses the tab, the
    focus-follow reveal scrolls the strip before the release, and the click handler sees the
    revealed offset. The test keeps the part of its contract that still holds, "a reveal the
    handler asks for itself replaces the bar's" (its doc), and asserts the new order: the
    handler sees the revealed offset.
- **(b) Preserve `0.10.0` behavior by blocking left-click focus:** a listener that calls
  `window.prevent_default()` before `gpui_base::Tab`'s handler. A listener added on the tab runs
  after upstream's (the bubble phase runs listeners in reverse order of registration), so this
  needs a capture-phase listener or a full-size child.
  - *Pro:* Keeps the four existing tests untouched.
  - *Con:* Fights `gpui-base 0.11.0`'s stated intent (`GB/tabs.rs:197-198`); makes
    `widgets::TabBar` behave differently from `gpui_component::TabBar`, breaks click-then-arrow
    keyboard navigation, and leaves a stale keyboard focus ring on tab 1 after the user clicks
    tab 2.

**(a).** Follow upstream's intentional fix:
- Update `CN/src/widgets/tab_bar.rs` doc, `CN/README.md` (*Theme-drawn widgets*), and
  `CN/src/widgets/tests.rs` to assert the real `0.11.0` behavior: clicking an enabled tab
  activates and focuses it; under `KeyboardOnly` / unstated trigger, a click draws no focus
  ring and clears any prior keyboard focus ring on another tab; arrow/Home/End keys work
  immediately from the clicked tab and draw the focus ring; under `FocusTrigger::Always` (the
  existing patched-theme test, `focus_ring.trigger = Some(FocusTrigger::Always)`), a click
  draws the focus ring; right/middle click still moves no focus.
- **The focus probe:** `CN/src/widgets/tab_bar.rs` places a `size(px(1.))` focus-probe child at
  the top-left of each tab's padding box, with `.on_any_mouse_down(|_, window, _|
  window.prevent_default())` so a press on its pixel takes no focus. That listener now trips
  `GB/tabs.rs:200`'s guard, leaving one pixel of each tab that a click does not focus.
  **Make the probe `size(px(0.))` and drop the listener.** Prepaint registers the focus handle
  whatever the size (`Interactivity::prepaint` → `window.set_focus_handle`, `gpui-pre 0.3.14
  src/elements/div.rs:2417-2418`, `gpui-fast 0.1.19 :2446`), and a zero-size hitbox never contains
  the pointer (`Bounds::contains` is half-open, `src/geometry.rs:1499-1504` in both cores).
  Measured in the trial build (§1.6): with `px(0.)`, with or without the listener, the
  default-core probe tests `a_focused_tab_draws_the_second_ring_inward_from_the_first`,
  `the_strip_scrolls_the_focused_tab_into_view`,
  `focusing_an_element_round_the_bar_keeps_the_strip_where_it_is` and
  `a_right_or_a_middle_press_moves_no_focus` pass, and a Left press at the probe's place
  moves the focus (measured), to the tab, since a zero-size hitbox is never hovered (read). `a_press_on_a_tabs_scroll_probe_moves_no_focus` becomes "a
  Left press anywhere on a tab, its top-left included, focuses it; Right and Middle move
  none". The three ring tests that run on `gpui-fast` only are the remaining check (they could
  not be built in the trial, §1.2's `Shadow` row).

### D4 — `A11yDisabled`, the `gpui-fast` feature, and `gpui_kit::GPUI_FAST`

- **(a) Delete `#[cfg(not(feature = "gpui-fast"))] impl<E: Element> IntoElement for A11yDisabled<E>`
  in `CN/src/widgets/mod.rs`, keep `native-theme-gpui`'s `gpui-fast` feature, and close the
  `Document gpui_kit::GPUI_FAST` todo item.**
  - *Pro:* Required to compile on `gpui-pre 0.3.14` (both `gpui-pre 0.3.14` and
    `gpui-fast 0.1.19` now supply `impl<T: Element> IntoElement for T`). Removes the **only**
    non-test `#[cfg(...gpui-fast...)]` in `CN/src` (`scene_read.rs` is `#[cfg(test)]` only).
    Retaining the `gpui-fast` Cargo feature keeps `cargo test -p native-theme-gpui --features
    gpui-fast --all-targets` (CI / `check_release.sh`) working and keeps the single-switch
    forwarding (`gpui-kit/gpui-fast` + `gpui-component/gpui-fast`) for apps that disable
    `gpui-kit`'s default `component` feature. Meanwhile, an app enabling `gpui-kit/gpui-fast`
    with default features no longer hits E0119 — making `CN/README.md`'s existing *Backends*
    wording true again and making `docs/todo.md`'s `Document gpui_kit::GPUI_FAST` request
    unnecessary.
  - *Con:* None.
- **(b) Remove `native-theme-gpui`'s `gpui-fast` feature.**
  - *Pro:* One fewer feature in `CN/Cargo.toml`.
  - *Con:* The crate's tests need a feature of its own to choose how they read the scene on
    each core (`CN/src/widgets/scene_read.rs` and the `cfg(feature = "gpui-fast")` sites in
    `CN/src/widgets/tests.rs`); applications depending on `gpui-kit` with
    `default-features = false` lose the one switch (there `gpui-kit/gpui-fast` alone does not
    activate `gpui-component/gpui-fast`). `check_release.sh`, CI and `CN/src/compat.rs` would
    need rewiring.

**(a).** Update `A11yDisabled`'s doc comment in `CN/src/widgets/mod.rs` concisely (no
artificial line-count padding) and re-point the 5 references to `RingHomes::GLOBAL`'s stroke
lines below it — 4 Widget Info colour claims (`SC/info/inputs.rs`, `SC/info/layout.rs`,
currently `:506`/`:507`) and 1 test assertion (`SC/tests.rs` `ring_findings`, currently `:506`,
plus its doc comment) — in Unit 1. Keeping exact line count by stretching a doc comment to fill
the 9 deleted lines was weighed and rejected: it couples prose length to downstream line
numbers and breaks on any formatting reflow or edit above line 506, whereas Unit 1 already
edits `SC/tests.rs` and updating 5 literals is trivial. Close `Document gpui_kit::GPUI_FAST` in
`docs/todo.md`, and remove the obsolete E0119 second reason from `docs/todo.md`'s
`A11yDisabledExt` entry (keeping its primary reason: eliminating the crate-private copy).

### D5 — Linux `gpui-kit/x11` optional default feature

`gpui-kit 0.11.0` moved `x11` from unconditional platform features into
`default = ["component", "assets", "x11"]` so Wayland-only apps need not link
`libxkbcommon-x11`.

- **(a) Keep `CN/Cargo.toml`'s `[dependencies]` on `gpui-kit = { version = "0.11.0", default-features = false }`
  and `[dev-dependencies]` with default features enabled; add a short note in `CN/README.md`.**
  - *Pro:* Library consumers on Wayland-only Linux do not inherit an unwanted `x11` edge from
    `native-theme-gpui`; `showcase-gpui` and tests keep X11 + Wayland via default
    dev-dependency features; matches how `CN` treats every other backend/grammar feature of
    `gpui-kit` (`tree-sitter-*`, `assets`).
  - *Con:* An app that disables `gpui-kit`'s default features and targets X11 must enable
    `gpui-kit/x11` itself (upstream's contract: `gpui-kit 0.11.0` `Cargo.toml.orig`, "Linux and
    FreeBSD keep Wayland enabled when X11 is omitted").
- **(b) Enable `features = ["x11"]` in `CN/Cargo.toml`'s `[dependencies]`.**
  - *Pro:* None for `native-theme-gpui` itself (the library never opens a window).
  - *Con:* Undoes upstream's change for every Wayland-only consumer of `native-theme-gpui`
    (forces `libxkbcommon-x11` linking on Linux).
- **(c) Add a pass-through `x11 = ["gpui-kit/x11"]` feature on `native-theme-gpui`.**
  - *Pro:* Lets an app toggle `x11` through `native-theme-gpui`.
  - *Con:* Unneeded surface on a theming crate that has no X11 windowing code; every consumer
    already declares `gpui-kit` in its own `Cargo.toml` and controls `gpui-kit/x11` there.

**(a).** Add a one-sentence note in `CN/README.md` (*Backends*) noting that
`gpui-kit 0.11.0` enables `x11` by default and apps disabling default features on Linux X11
must pass `features = ["x11"]` on `gpui-kit`.

### D6 — New `0.11.0` drawn parts: shown, stated, or recorded

Applying the standing rule (D2 (c)): every new drawn part with theme-colored visuals is shown
and tested in `showcase-gpui` with full Widget Info; parts that only reuse an already-shown
drawing path or take purely caller-supplied values are stated on the existing widget's info
or recorded here.

| Row (§1.3) | Decision | Options weighed & reasoning |
|---|---|---|
| **1. `Input::list`** | **Show** a dedicated GPUI-only sample in the lower section of the Inputs page (beside `Input with an inline token`, well below `PROBE_RATING`), using a single-line `Input` refined with `geometry::input` and `.list(&state)` backed by a small static `ListDelegate` whose rows are the icon-theme names the searchable `Select` already lists (no invented content), labelled `"Input with suggestion list (Input::list): type or press Down"`, with Widget Info naming its themed popup (`popover` fill, `popover_foreground` text, `radius` corners, the 1 px `foreground`-at-10% shadow ring that stands for a border, §1.3 row 1) and the list-row colors, plus a `showcase-gpui` test that focuses it, types/presses Down, and verifies the popup renders in the theme's colors. | *Why a separate sample, not attached to `InputField::Refined`?* `InputField::Refined` (`INPUTS_FIELD`) is the baseline single-line `Input` the self-tests drive without popup hooks, and `PROBE_RATING` is a self-test click target (`interactive_controls_respond`) whose place the new sample must not move. A GPUI-only sample in the lower part of the page — alongside `Input with an inline token` and `Calendar`, mirroring `0.10.0`'s `Select, searchable, highlight_matches(true)` — leaves both untouched. `docs/showcase-elements.toml` lists only `basic.*` and `chrome.*` ids, so the sample needs no element entry, exception or parity key. No new connector API is needed. |
| **2. `Editor::gutter_style` (`GutterStyle`)** | **State** on `SC/info/typography.rs` (`editor`) and update line-number color claims to `gpui-component/input/gutter_style.rs:78` (`foreground`) and `:81` (`muted_foreground`); do **not** add a second custom-colored `Editor` or a new connector builder. | *Why not pass custom colors into `GutterStyle`?* `native-theme`'s model states no distinct editor-gutter line-number color, font, or gap; passing invented override colors would hide the native theme's `foreground`/`muted_foreground`. Because `GC/input/input.rs:565-567` already routes `demo::editor` through `GutterStyle::default()`, the existing Editor already exercises and displays the `0.11.0` `GutterStyle` renderer with real theme colors. |
| **3. `EditorState` folding & `active_line_only_when_focused`** | **State** briefly in `SC/info/typography.rs` (`editor`) alongside the existing fold-chevron note; do **not** add extra buttons or duplicate editors. | `demo::editor` already renders fold chevrons (foldable Rust sample); programmatic folding (`fold_all`/`unfold_all`/`set_folded`) and focus-gated active-line highlighting introduce no new theme tokens. |
| **4. `Diff::span_highlights` (`DiffSpanHighlight`)** | **Show** on the existing `demo::diff` sample on the Typography page (right beside its existing `.decorations([DiffDecoration::new(...)])`), highlighting one byte span with upstream's default fill (`cx.theme().warning.opacity(0.5)`); add a Widget Info color claim (`span highlight, warning at 50%`, citing `gpui-component/diff/mod.rs:1728`), update the alphas note, and add a painted-color test mirroring `the_diffs_decorated_line_is_painted_in_its_claim`. | *Why on the existing `Diff`?* Zero added vertical height, directly verifies the new `cx.theme().warning.opacity(0.5)` themed span fill both visually in the Typography screenshot and automatically in tests, without duplicating a large `Diff` widget. The span is on a context line other than `DIFF_DECORATED_LINE`: the modified side's line 6 (`fn install(cx: &mut App) …`), the bytes of `install` (3..10), as a `support.rs` constant beside `DIFF_DECORATED_LINE`. A separate line keeps the span's quad apart from the 20% decoration quad for the painted-colour test, with no change fill under it. |
| **5. `Diff` pointer text tracking & `DiffFile::excerpts`** | **Record here, do not show.** | Caller-driven hover/click link callbacks and partial-file line numbering; zero new theme tokens or default visuals. |
| **6. `ScrollbarPlacement` (`BottomLeft`, `TopRight`, `TopLeft`)** | **State** briefly in `SC/info/layout.rs` (`scroll_area`); do **not** add a left-scrollbar demo or a `geometry::scrollbar_gutter_for` connector API. | *Why no new `geometry::scrollbar_gutter_for` API?* `ScrollbarPlacement` paints the exact same themed track and thumb colors/widths already shown on `scroll_area` and every scrolled page. `GC/scroll/scrollable.rs` (`overflow_y_scrollbar`, which `geometry::scrollbar_gutter` targets) does not even expose `.placement(...)`. No platform preset puts LTR scrollbars on the left, and adding a new public connector builder would require cross-connector parity exceptions (`scripts/connector_parity_exceptions.toml`) for an unused edge case. |
| **7. `TitleBar` Linux `WindowButtonLayout`** | **State** in `SC/info/chrome.rs` (`title_bar`, `title_bar_sample`); no new sample needed (`TitleBar` is already shown). | Check during implementation whether any Linux `showcase-gpui` test or asset run is sensitive to the host desktop's `button-layout` (e.g. if a runner or developer desktop places Close on the left). Under `TestAppContext`, `cx.button_layout()` returns `None` and falls back to `WindowButtonLayout::linux_default()` (right-aligned Minimize/Maximize/Close), so headless tests stay deterministic. |
| **8–11. `DockArea` hidden hairline, `ResizableState::is_resizing()`, `SelectableText::reveal_range`, `Button::aria_expanded`, minor fixes** | **Record here, do not show** (and correct S1, S3, S6, S7). | Either removes a visual part, exposes a getter/a11y attribute, or is caller-driven with no new theme value. |

### D7 — `scripts/check_widget_coverage.py` discovery rule

- **(a) Extend `RENDER_IMPL` to match `RenderOnce|IntoElement|Element`, update the docstring
  and `--self-test` (including a `0.11.0` `Element`-only fixture).**
  - *Pro:* Restores the gate's exact universe, 159 `gpui-component` widgets plus 9 `gpui-base`
    re-exports, on both `0.10.0` and `0.11.0` (0 dropped, 0 added, recomputed). Keeps
    `ContextMenu`, `TextView`, `Scrollbar`, `VirtualList`, `ResizeHandle`, `ScrollableMask`,
    `PlotElement` and `PlotAppearScope` under coverage enforcement.
  - *Con:* `Element` could also match a public helper element that is no widget. On `0.10.0`
    and `0.11.0` it adds none; a later one shows as `missing` and fails loudly, to be shown or
    excepted, so the gate cannot pass it silently.
- **(b) Leave `RENDER_IMPL` unchanged and delete the 5 stale `[gpui]` exceptions
  (`PlotAppearScope`, `PlotElement`, `ResizeHandle`, `ScrollableMask`, `VirtualList`) and the
  unused `GPUI_VIA` entry (`ContextMenu`).**
  - *Pro:* Zero script change.
  - *Con:* Silently blinds the widget-coverage gate to every `Element`-implemented widget
    upstream now ships or adds in future releases (because `gpui-pre 0.3.14` makes
    `impl Element` the normal way to write custom elements without `impl IntoElement`).

**(a).**

### D8 — Correcting false and incomplete statements (S1–S11)

All actionable rows of S1–S11 (everything except S9, which has no breakage) are corrected in
`v0.8.1`; S1, S2, S8, S10 and S11 are decided in D3, D4, D7, D11 and D12, S4–S6 are
straightforward info updates, and two rows warrant explicit option analysis:

- **S3 (`Input`/`Textarea`/`NumberInput`/`Editor` text color):**
  - Update every location S3 lists (§1.4) to state that `Input::render` sets
    `.text_color(cx.theme().foreground)` before `.refine_style(&self.style)`
    (`gpui-component/input/input.rs:875`), so unrefined fields take `foreground` from `Input`
    itself (color claim citing `gpui-component/input/input.rs:875`, not `"showcase"`), while
    `geometry::input` / `geometry::text_area` refine over it with `input.text(NONE).color`.
  - *Gate check:* `gpui-component/input/input.rs:875` directly reads `cx.theme().foreground`,
    so replacing `"showcase"` with `"gpui-component/input/input.rs:875"` satisfies
    `every_colour_claim_is_read_at_the_line_it_cites` and `the_omission_report`.
- **S7 (`SC/app.rs` `Showcase::rearrange` and `ResizablePanel::visible`):**
  - *(a) Correct the doc comment in `Showcase::rearrange`: `0.11.0` fixed hidden-panel
    handling and `clear()` (`GB/resizable/mod.rs:314-318` now resets `resizing_panel_ix`), so
    both old reasons for building a new state go; the reason that remains is that the content
    panel's `pl(demo::HANDLE_SIZE)` and `CHROME_HANDLE` registration depend on
    `side_panel.is_some()`, so `rearrange` keeps its explicit 1-or-2-panel build. Update `docs/showcase-exceptions.toml`'s `ResizeHandle` note
    to say each visible panel after a previous visible panel (`previous_visible_panel`).*
  - *(b) Refactor `Showcase::rearrange` to keep a persistent `ResizableState` and toggle
    `ResizablePanel::visible(self.side_panel_visible)`.*
  - **Chosen: (a).** `rearrange` works cleanly today and has an extensive layout/drag test
    suite (`SC/tests.rs`); refactoring it to `ResizablePanel::visible` would touch handle
    registration, `HANDLE_SIZE` padding, and drag tests for zero user-visible gain. Correcting
    the comment removes the false statement without unnecessary risk.

### D9 — Cited upstream lines (`SC/info/`, `SC/tests.rs`, `docs/showcase-exceptions.toml`)

- **(a) Re-point every gate-read citation** (following `0.10.0` T11 and the maintainer's
  2026-11-15 rule):
  - Every colour claim and prose citation the two gates fail (156 at upstream lines and 81 in the trial build,
    §1.5), re-pointed by a diff-based line map of the changed upstream files, with a reading
    of each citation inside a modified hunk — especially `input/input.rs`, `gutter_style.rs`,
    `diff/mod.rs`, `title_bar.rs`, `dialog/dialog.rs`, `tab/tab.rs`, `button/button.rs`.
  - The version labels `"0.3.12"` → `"0.3.14"` and `"0.1.16"` → `"0.1.19"` in `SC/tests.rs`
    (`the_fallback_stack_copy_is_gpuis`) and `SC/inspector.rs` (`GPUI_FALLBACK_STACK` doc);
    line ranges `261..272` and `262..273` are unchanged.
  - `docs/showcase-exceptions.toml`: change only `ResizeHandle`'s reason (S7), citing
    `gpui-base 0.11.0` `resizable/panel.rs` inline. No gate reads these citations and their
    statements hold for `VirtualList`, `ScrollableMask` and `WindowBorder` (their files change
    only the removed `IntoElement` impl, the `Path` type, or nothing); the file's top comment,
    which pins its citations to gpui-component `0.9.1`, stays, as it did at `0.10.0`.
  - The connector's own cited lines: the 4 colour claims (`SC/info/inputs.rs`, `SC/info/layout.rs`)
    and 1 test assertion (`SC/tests.rs` `ring_findings`) citing `native-theme-gpui/widgets/mod.rs`
    are re-pointed cleanly after deleting `A11yDisabled`'s `IntoElement` impl (D4);
    `CN/src/widgets/tab_bar.rs`'s cited lines (`:237-371`) lie above D3's edits.
  - Leave un-gated doc-comment line numbers untouched unless their prose is already being
    changed for S1–S11.
- **(b) Re-point every upstream line number in the entire repository.** Refused (violates the
  maintainer's 2026-11-15 rule; high churn for zero gate or user value).
- **(c) Redesign the claim gates to drop line numbers.** Out of scope for this upgrade
  (already tracked in `docs/todo.md` from `0.10.0` T11).

**(a).**

### D10 — `CN/clippy.toml` strict-panic sweep

- **(a) Re-verify each of the 19 existing `disallowed-methods` entries at `gpui-pre 0.3.14` /
  `gpui-fast 0.1.19` / `gpui-base 0.11.0` (the method still panics on caller input), add
  `gpui_component::diff::DiffFile::excerpts` (`gpui-component 0.11.0 src/diff/conflict.rs:155`,
  `debug_assert!` on out-of-order or overlapping excerpt parts), sweep the `gpui-fast
  0.1.16 → 0.1.17` step, the `gpui-pre-*` / `gpui-fast-*` sub-crates and the new
  `gpui-fast-scheduler`, and re-run the planted-call verification across all 3 clippy forms
  (`gpui-pre`, `gpui-fast`, `--no-default-features`).** The existing entries' versioned
  citations stay as they are: they remain true of the version they name and no gate reads
  them (D9's rule; `clippy.toml` appears in no script, test or workflow except as a cache key
  in `scripts/step_cache.sh`). This narrows `0.10.0` T11 (a), which re-pointed them. The
  header's sweep paragraph is rewritten to say the list was re-verified for GPUI Kit `0.11.0`,
  what the sweep added, and that each reason's line is of the version it names.
  - *Pro:* Consistent with `CN/clippy.toml`'s own criterion (which already sweeps
    `gpui-component` and includes caller-input `debug_assert!` methods such as
    `WindowTextSystem::shape_line` and `StyledText::with_highlights`). Zero cost because
    neither `CN` nor `SC` calls `DiffFile::excerpts`. Update `CN/clippy.toml`'s header
    summary sentence (`gpui-pre, gpui-fast or gpui-base` → include `gpui-component`) to match.
  - *Con:* None. `gpui-component` is an unconditional dependency of `native-theme-gpui`, so
    the path is expected to resolve in all three clippy forms; the planted-call check confirms
    it.
- **(b) Skip `DiffFile::excerpts` because it is only a `debug_assert!`.**
  - *Pro:* Keeps the list at 19 entries.
  - *Con:* Inconsistent with `WindowTextSystem::shape_line` and `StyledText::with_highlights`
    in `CN/clippy.toml`, which explicitly list `debug_assert!` caller-input panics.

**(a).**

### D11 — Manifests, scripts, README, CHANGELOG, compatibility stamp, and visual assets

- **`CN/Cargo.toml`:**
  - `gpui = { package = "gpui-pre", version = "0.3.14" }`
  - `gpui-component = "0.11.0"`
  - `gpui-base = "0.11.0"`
  - `gpui-kit = { version = "0.11.0", default-features = false }` (and `"0.11.0"` in
    `[dev-dependencies]`)
  - Refresh comments mentioning `0.10.0`, `0.3.12`, `0.1.16`, and `gpui-fast`.
- **`Cargo.lock`:** `cargo update -p gpui-kit -p gpui-component -p gpui-base -p gpui-pre`.
  In the trial build (§1.6) it resolved first time, moved no crate outside the GPUI closure,
  added the `jiff 1.0` crates and `gpui-fast-scheduler`, left `cargo tree -d` unchanged for the
  gpui and egui connectors (egui keeps one `skrifa`), and the default core passed
  `cargo check` on Rust `1.95.0`.
- **`gpui-fast-scheduler` in the GPUI family lists:** `scripts/update_compatibility.sh`
  (`family_of gpui`, "every crate that a break in this connector could come from"),
  `scripts/README.md` (gpui family) and `.github/workflows/dependency-canary.yml` (the
  "Resolved GPUI stack" loop); `docs/COMPATIBILITY.toml` and the README's verified line gain
  it at the stamp run.
- **`scripts/check_release.sh`:** Update the `--exclude gpui` comment and status line
  (`GPUI Kit 0.10.0 requires it at =0.3.12` → `GPUI Kit 0.11.0 requires it at =0.3.14`), and
  restate the comment's removal condition ("remove both with a GPUI Kit that takes a newer
  gpui-pre", now literally met) as "when GPUI Kit stops pinning gpui-pre exactly".
- **`.cargo/audit.toml`:** the `RUSTSEC-2026-0543` (`chrono`) comment still names the `0.9.1` /
  `gpui-fast 0.1.15` / `0.3.12` paths (`RUSTSEC-2024-0384`, `RUSTSEC-2024-0436` and
  `RUSTSEC-2025-0134` also name `0.9.1`, and `instant`, `paste` and `gpui-pre-reqwest` remain
  in `0.11.0`); update `RUSTSEC-2026-0543` to state that only `gpui-pre 0.3.14` and
  `gpui-pre-scheduler 0.3.14` still reach `chrono`. Update `RUSTSEC-2026-0192` (`ttf-parser`,
  which currently names `gpui-pre 0.3.12` only) to name `gpui-pre 0.3.14` and `gpui-fast 0.1.19`
  (`gpui-fast 0.1.16` already depended on `ttf-parser` too).
- **`CN/clippy.toml`:** the header's sweep paragraph (D10).
- **`ROADMAP.md`:** a new `## v0.8.1 — GPUI Kit 0.11.0` entry in the form of `v0.7.1`'s.
- **The version commit**, in the pattern of `b434b9bc9` (`0.7.2`): bump `[workspace.package]
  version` and `[workspace.dependencies] native-theme` in `Cargo.toml`, the `native-theme-egui`
  requirement in `connectors/native-theme-egui-widgets/Cargo.toml`, and `Cargo.lock` (3 files;
  `native-theme/Cargo.toml` no longer carries a workspace crate version since `native-theme-derive`
  was removed in `0.8.0`), before the asset run. The READMEs say `"0.8"` and stay.
- **`CN/README.md`:** Update Compatibility table (`0.11.0`, `0.3.14`, GPUI Fast `0.1.19`),
  Quick start (`gpui-kit = "0.11.0"`, `gpui-pre` `"0.3.14"`), *Backends* (`0.11.0`, `0.1.19`,
  plus the `gpui-kit/x11` note from D5), `default-icons.txt` audit note (`0.11.0`, 106
  variants), *Theme-drawn widgets* (`TabBar` click focus from D3), and the displacement
  paragraph (S3).
- **`docs/todo.md`:** Close `Document gpui_kit::GPUI_FAST` (D4); update `A11yDisabledExt`
  and re-read version notes on checked GPUI / GPUI Fast entries (§1.5).
- **`CHANGELOG.md`:** A new `## [0.8.1] - unreleased` entry stating GPUI Kit `0.11.0`
  (`gpui-pre 0.3.14`, `gpui-fast 0.1.19`), noting that Cargo keeps GPUI Kit `0.10.0`
  applications on `native-theme-gpui 0.8.0` automatically via the `gpui-pre` pin (or
  explicitly with `native-theme-gpui = "=0.8.0"`), that `gpui-kit/gpui-fast` alone compiles
  again (reversing `0.7.2`'s E0119 entry), `widgets::TabBar` click focus, and the new
  `showcase-gpui` demonstrations (`Input::list`, `DiffSpanHighlight`).
- **`CN/src/compat.rs`:** its doc example quotes `0.10.0` / `0.3.12`.
- **Stamps & visual assets:**
  - Run `scripts/update_compatibility.sh run` (refreshes `docs/COMPATIBILITY.toml` and
    `CN/README.md`'s `compat:begin..end` line).
  - Regenerate visual assets (`scripts/generate_assets_release.sh`) and provenance stamp,
    because adding `Input::list` (Inputs page) and `DiffSpanHighlight` (Typography page) —
    plus potential Linux CSD `TitleBar`/`Dialog` shifts — changes the GPUI screenshots.
  - Run full `scripts/check_release.sh` (including `gpui-fast` tests, `check_widget_coverage.py`,
    `check_showcase_parity.py`, MSRV `1.95.0`, docs.rs emulation) and CI (macOS, Windows,
    Linux, MSRV).

### D12 — How the tests read a scene of split quads (S11, §1.3 row 12)

- **(a) One function in `CN/src/widgets/scene_read.rs`, for both cores, that rebuilds one
  quad per paint from its pieces**, which the readers of S11 then use. Pieces of one paint
  share `bounds`, `border_color` and `border_style`, are not always adjacent, and have
  **pairwise interior-disjoint** clipped masks (`content_mask ∩ bounds`, by construction in
  `gpui-pre 0.3.14 src/window.rs:5177-5218`). Checking pairwise mask disjointness (not merely
  mask inequality) prevents falsely merging an unsplit full-bounds quad with a split quad
  painted at the same bounds, and also separates two paints of an identical quad (such as the
  slider's box and disc, which `a_band_without_a_colour_takes_the_thumbs_hover` counts).
  Where the quad is rounded or its border is not plain, every strip carries the whole quad
  and shares the interior piece's `background`, while the interior piece has radii and border
  widths 0; non-plain grouping therefore requires matching `background` as well. A plain border
  (square, solid, no fill or an opaque border colour) is up to four fills in `border_color`
  (`border_widths` and `corner_radii` 0, each mask touching an outer edge of `bounds`) plus an
  optional interior fill (in its own `background`), with border widths read from the strips'
  masks; where the content mask cuts them the function reports it and does not guess, and where
  `inner_bounds.is_empty()` (`window.rs:5172-5175`) upstream emits one solid fill in
  `border_color` indistinguishable from an unsplit rectangle. The rebuilt mask is the bounding
  box of the pieces' masks, the quad's visible part, not the mask it was painted under.
  Readers stop relying on `order` ties and use the position in `painted_quads()`, since ties
  keep insertion order (`gpui-pre 0.3.14 src/scene.rs`, `sort_in_place`). The `gpui-fast`
  recording (`insert_quad_pieces`) is read, not dumped; its dump is part of Unit 1.
  - *Pro:* One place knows the cores' recording; every assertion keeps stating what a person
    sees (a quad with these corners, this border), as now; the next recording change is fixed
    in one function.
  - *Con:* The function must mirror `insert_quad`'s split exactly, and is tested itself
    (a quad of each kind painted, read back whole).
- **(b) Rewrite each of the 14 assertions to reason about pieces.**
  - *Pro:* No new helper.
  - *Con:* Spreads the cores' recording details over 14 tests in two files; each later change
    to the split breaks them all again.
- **(c) Read pixels of a rendered frame instead of the scene.**
  - *Pro:* Immune to how a scene is recorded.
  - *Con:* The headless test platform renders no pixels; a large rework of the test approach.

**(a).** The `Shadow` reads of the `gpui-fast` tests (§1.2) are adapted by meaning in the same
unit (an inset ring's hole is `shape_bounds`; `inset.as_bool()`).

## 3. Cost and risk

- **Estimated size:** smaller than `0.9.1 → 0.10.0` (which had a new `ThemeColor` field, a
  new `widgets::Checkbox::indeterminate` API, new `widgets::TabBar` focus ring +
  scroll-to-focus machinery, and RTL support across all 6 theme-drawn widgets): **0 new theme
  tokens, 0 new widget structs, and 0 new public connector APIs**. It is larger than reading
  the diffs suggested: the trial build adds the scene-reading function and 14 tests (D12) and
  the `gpui-fast` tests' `Shadow` reads. The work breaks into 5 units:
  1. Manifest/lock bump, `A11yDisabled` fix (plus re-pointing the 4 `widgets/mod.rs` colour
     claims and `SC/tests.rs` `ring_findings`), `check_widget_coverage.py` fix, `TabBar` focus
     and probe update + tests, the scene-reading function (D12), the `Shadow` reads, and the
     README's Compatibility and Quick start floors (S10) (to a green build and passing
     connector tests on both cores, except the two claim gates' upstream citations, which
     Unit 2 makes pass).
  2. Re-point gate-read upstream citations in `SC/info/`, the version labels in `SC/tests.rs`
     and `SC/inspector.rs`, and `ResizeHandle`'s reason in `docs/showcase-exceptions.toml`,
     plus correct S3–S7 prose.
  3. Add `Input::list` demo + test (Inputs page) and `DiffSpanHighlight` + test (Typography
     page), with full Widget Info.
  4. `CN/clippy.toml` sweep (the `gpui-fast 0.1.16 → 0.1.17` step, sub-crates,
     `gpui-fast-scheduler`, planted-call check), `docs/todo.md`, `CN/README.md`,
     `scripts/check_release.sh`, the GPUI family lists, `.cargo/audit.toml`, the version commit
     and the `0.8.1` entries of `CHANGELOG.md` and `ROADMAP.md`.
  All on `v0.8.1-rc1` from `1d52741c9`, which can start before `0.8.0` is merged.
  5. `update_compatibility.sh`, visual asset regeneration (desktop captures), and full
     `check_release.sh` + CI.
- **Risks to watch:**
  - **MSRV `1.95.0`:** the default core passed `cargo check` on `1.95.0` in the trial build;
    the `gpui-fast` form is checked by `scripts/msrv_checks.sh` in Unit 1.
  - **GPUI Fast `0.1.19` test behavior:** `gpui-fast 0.1.19` added `gpui-fast-scheduler`
    and changed rounded-clip native-view hit testing and test hover behavior (`GC/button/toggle.rs`
    notes pointer-origin hover in `0.11.0`). Its test legs could not run in the trial; they
    run in Unit 1 once the `Shadow` reads are adapted.
  - **Split quads and the new shadow falloff on screen (§1.3 rows 12-13):** the same pixels
    are read from the source only. The Unit 5 screenshots (taken at the active output's
    scale, `scripts/capture_window.sh`) are compared with `871faeb5d`'s for seams along
    borders and rounded corners and for the shadows' look. No check exists at a fractional
    scale unless the capture desktop runs one (the test
    `at_a_fractional_scale_no_seam_opens_between_fill_and_outline` covers the connector's
    flares at the scene level, not upstream's piece seams).
  - **Linux CSD `TitleBar` button layout in screenshots:** If the machine capturing release
    screenshots has a non-default GNOME/KDE button layout (e.g. close button on the left),
    `TitleBar` will now reflect it on CSD frames. Check the generated Linux screenshots during
    Unit 5.
  - **The Inputs page's self-test targets:** the `Input::list` sample sits below
    `PROBE_RATING`, so the probe's place and `interactive_controls_respond` are unchanged;
    verify in Unit 3.
  - **`Icon` debug-only missing-asset warning (`GC/icon.rs:115-133`):** It fires falsely for
    the connector's empty icon (`EMPTY_PATH`, which the asset source answers with `Ok(None)`),
    and is fixed in the spec's §1.8 by answering that path with an empty SVG.
- **Parallelism:** once Unit 1 is green, Unit 4 (manifests' comments, scripts, docs) runs
  beside Units 2 and 3; Unit 3 follows Unit 2, since both edit `SC/info/inputs.rs` and
  `SC/info/typography.rs`. Unit 5 needs the maintainer's "capture now".

## 4. What is decided, and what is the maintainer's

Every design decision above is settled from the `0.10.0`/`0.11.0` sources and project rules:

1. **D1:** `v0.8.0` ships on GPUI Kit `0.10.0` as checked at `1d52741c9`; the upgrade is
   `v0.8.1` (one more publish; no user who could use `0.8.0` today waits for it).
2. **D2 & D6:** Show `Input::list` (new GPUI-only sample on Inputs page) and
   `DiffSpanHighlight` (on existing Typography `Diff`) with full Widget Info and tests; state
   `GutterStyle` / folding, `ScrollbarPlacement`, and Linux `TitleBar` button layout on
   existing Widget Info panels; record caller-only / non-themed APIs without adding speculative
   public connector functions.
3. **D3:** `widgets::TabBar` follows `gpui-base 0.11.0` so left-clicking an enabled tab
   focuses it (with no ring under `KeyboardOnly` / unstated trigger, clearing any prior
   keyboard ring; ring shown on `FocusTrigger::Always`); the focus probe becomes `size(px(0.))`
   without its mouse-down listener, so no pixel of a tab refuses a click.
4. **D4:** Delete `A11yDisabled`'s `IntoElement` impl (blanket-implemented on both cores),
   keep `native-theme-gpui`'s `gpui-fast` feature, and close `docs/todo.md`'s
   `Document gpui_kit::GPUI_FAST`.
5. **D5:** Keep `gpui-kit` with `default-features = false` in `[dependencies]` (no forced
   `x11` on Wayland-only consumers) and document `gpui-kit/x11` in `CN/README.md`.
6. **D7–D12:** Extend `scripts/check_widget_coverage.py` to match `Element`, correct S1–S11,
   re-point gate-read upstream citations only, add `DiffFile::excerpts` to `CN/clippy.toml`
   after the full sub-crate sweep, and re-run compatibility stamps, asset generation, and full
   release gates; the tests read split quads through one scene-reading function (D12).

**The maintainer's:** approving this rationale, then the extracted specification and plan.

## 5. What was checked, and what was not

**Checked on 2026-11-29:**
- Complete source diffs of `gpui-component`, `gpui-base`, `gpui-kit`, `gpui-kit-assets`, and
  `gpui-component-macros` (`0.10.0 → 0.11.0`), plus `gpui-pre` (`0.3.12 → 0.3.14`) and
  `gpui-fast` (`0.1.17 → 0.1.19`) manifests, core `element.rs`, `text_system.rs`,
  `path_builder.rs`, `window.rs`, `rounded_clip.rs`, `profiler.rs`, and all `clippy.toml`-cited
  files.
- Exact `scripts/check_widget_coverage.py` discovery output on `0.10.0` vs `0.11.0`, with and
  without `Element` in `RENDER_IMPL`.
- The failing citations, counted by the claim gates in the trial build (160 colour claims, 156 of them at
  upstream lines;
  81 prose citations), `default-icons.txt` (106 icons unchanged), `chrono` edges in
  `gpui-pre 0.3.14` vs `gpui-fast 0.1.19`, and `CN/src` `cfg(feature = "gpui-fast")` sites.
- Every false/incomplete statement S1–S11 verified directly in repository source files.
- The trial build (§1.6): lock resolution, compile on both cores and without default
  features, clippy and MSRV on the default core, the default-core test suite with every
  failure traced to its cause, and the TabBar probe variants.

**Not checked yet (verified empirically in Unit 1 and Unit 4–5 of implementation):**
- The `gpui-fast` test legs, clippy on the `gpui-fast` and no-default-features forms, and
  MSRV on `gpui-fast` (Unit 1).
- The three `gpui-fast`-only TabBar ring tests with the `px(0.)` probe (D3, Unit 1).
- The panic sweep of the `gpui-fast 0.1.16 → 0.1.17` step, the `gpui-pre-*` (`0.3.12 →
  0.3.14`) and `gpui-fast-*` sub-crates, `gpui-fast-scheduler`, and the planted-function
  clippy verification (D10).
- That split quads and the new shadow shader render as before (§1.3 rows 12-13): the macOS,
  Windows, and Linux screenshot captures under `0.11.0`.

## 6. Out of scope

- New `native-theme` model fields (e.g. editor gutter styles, diff highlight colors, search
  match highlight colors).
- New public `native-theme-gpui` geometry builders (`geometry::scrollbar_gutter_for`,
  `geometry::editor_gutter`).
- Redesigning `CN/src/showcase.rs`'s line-number citation gate to be line-free (already in
  `docs/todo.md`).
- Refactoring `SC/app.rs` `Showcase::rearrange` to `ResizablePanel::visible` (D8).
- Dropping `chrono` from `Cargo.lock` (blocked upstream by `gpui-pre 0.3.14` and
  `gpui-pre-scheduler 0.3.14`).
