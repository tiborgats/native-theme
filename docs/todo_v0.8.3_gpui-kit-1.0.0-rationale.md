# v0.8.3 (GPUI Kit 1.0.0): rationale

Status: written 2026-12-15 against `v0.8.3-rc1` at `1d7b588cc` (product code = released 0.8.2, on GPUI Kit 0.13.0),
from five readings of the upstream diffs and a trial build on GPUI Kit 1.0.0 made that night (§1.5). Checked by
two first-pass reviews and a confirming check, 2026-12-15, read again against the sources the same day, and its packaging path (M4b) then measured on GPUI Kit 1.0.0; approved by the maintainer on 2026-12-15 at 11:17 with the plans. The specification (`todo_v0.8.3_gpui-kit-1.0.0-spec.md`) and the plan
(`todo_v0.8.3_gpui-kit-1.0.0-plan.md`) are written from this document, so a builder does not read it. Built that day
(U0 `5259ef7af` to the review's fixes, head `9652ad33a`, and `971efe6ff`; the plan's status line names the units) and
checked on 2026-12-26 against the lane heads core `80c50b6d6`, gpui `aa06b84a6`, egui `067d6b118` and iced
`c04583095`: what the build did otherwise than written below is marked *As built*. Checked again on 2026-12-28 against
the merged tree `496a39f72` (`v0.8.3-merge`, every lane merged): 0.8.3 builds on GPUI Kit 1.1.0, not 1.0.0 (the floors
and the lock `47bb69536`, the round that followed `0ea73d3b5` to `7b535562c`; M1's note), and requires 1.1.0 alone;
what that changed is marked *As built* too.

Names. `GC`, `GB`, `GK`, `GA` are the `src/` folders of `gpui-component`, `gpui-base`, `gpui-kit` and `gpui-kit-assets` in
Cargo's registry, `GP` of `gpui-pre`, `G` of official `gpui`, `GF` of `gpui-fast`; the number after the letters is the
version (`GC13` = 0.13.0, `GC100` = 1.0.0, `GP16` = gpui-pre 0.3.16, `G30` = gpui 0.3.0, `GF22`, `GF23`). Upstream lines
carry their version, so they do not drift. `CN` is `connectors/native-theme-gpui`, `SC` its `examples/showcase-gpui`.
Repository files are cited by path and symbol, never by line. `<record>` is
`todo_v0.8.3_gpui-kit-1.0.0-plan/` in the maintainer's scratch-keep folder (outside the repository): `facts/` holds the
release notes and five fact files, `trial/` the trial's report, its port and every output.

## 0. What this document is for

GPUI Kit 1.0.0 was released on 2026-12-14: gpui-component, gpui-base, gpui-kit and gpui-kit-assets 1.0.0; its default
engine is now **official GPUI 0.3.0** (Zed Industries' standalone crates, on crates.io since 2026-12-09) instead of the Kit's own
`gpui-pre` snapshots; the optional engine is GPUI Fast 0.1.23. From 1.0 the Kit's own API follows semantic versioning;
GPUI changes come only in its minor releases. `native-theme` 0.8.2 is on GPUI Kit 0.13.0.

*As built:* GPUI Kit 1.1.0 (published 2026-12-21, the ledger; GPUI Fast 0.1.24) came out while the lanes were in
rounds, and 0.8.3 ships on it, requiring 1.1.0 alone (M1's note). The bar of the next paragraph held for 1.0.0's parts;
1.1.0's new variants are neither themed nor shown in 0.8.3: by the maintainer's ruling of 2026-12-27 they go to 0.8.4
(M6's note).

On 2026-12-14 the maintainer put the move into 0.8.3 (the KDE release), with this bar: every new widget and drawn part
themed, covered by the connector, and shown in the showcase. That is the standing upgrade bar
(`docs/archive/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`, §0): every new widget or drawn part that reads theme values is
themed and shown with accurate Widget Info; every statement, test or script rule the move makes false is corrected in
the same release; backlog, lint list, coverage gate, compatibility stamp and assets are audited again; nothing is
invented without facts and a need. The KDE plan's line "a toolkit that releases meanwhile waits for after 0.8.3" no
longer holds for GPUI Kit.

Five findings decide more than any drawn part:

1. **The workspace's lock does not resolve.** Official GPUI's web platform crate pins `unicode-properties = "=0.1.3"`;
   egui 0.38's `epaint` needs `^0.1.5`. Cargo puts every target's dependencies in one lock, so the gpui connector and
   the egui connector cannot share a workspace, and an application cannot use both (M2).
2. **No new widget.** 1.0.0 adds new looks and states to existing widgets (an error state for a form field, a close
   button for an alert, keyboard focus rings on three widgets, a whole-word toggle in the editor's search) and changes
   several looks. None reads a theme field the connector does not set already (M6; the code editor's guides read `border`
   and `muted_foreground`, `GC100 input/input.rs:705-711`).
3. **The default engine is the snapshot renamed.** gpui-pre 0.3.16 and gpui 0.3.0 have the same shaders, text system,
   scene and test context; the crates and some environment variables have new names (§1.3).
4. **GPUI Fast 0.1.23 changes looks and focus.** Gradients blend differently, variable fonts draw at the asked weight,
   its fallback font list is new, and Ctrl and Cmd shortcuts no longer count as keyboard use for the focus ring (M7).
5. **Five units of the KDE lane rest on behaviour 1.0.0 changed** (G3, G6, G12, G13, G18), and 1.0.0 now lets the
   connector set the shadow of component's dialog, which 0.13.0 overrode (M9).

## 1. What was read and measured

### 1.1 Sources

- The release notes of `longbridge/gpui-kit` v1.0.0 (`<record>/facts/release-notes-v1.0.0.md`).
- The complete source diffs of the unpacked crates, each by one reader, every hunk read but where a fact file says
  otherwise (`LC_ALL=C diff -r src`):

  | diff | files | lines | fact file |
  |---|---|---|---|
  | `GC13` → `GC100` | 112 changed, 1 new (`stepper/tests.rs`) | 15,904 | `facts-gc.md` |
  | `GB13` → `GB100`, `GK`, `GA`, gpui-component-macros | 101 changed, 5 new; 2 and 2 new (the `driver`); 1 | 16,574; 73; 33 | `facts-gb.md` |
  | `GP16` → `G30`, Linux platform, wgpu renderer; the other platforms in kind | 30 changed, 2 gone; 7; 3 | 1,515; 260; 194 | `facts-engines.md` |
  | `GF22` → `GF23` and its sub-crates | 80 changed, 8 new, 4 gone | 9,677 | `facts-engines.md` |

- Every repository line naming the GPUI versions, classed; the backlog's gpui entries and the KDE lane's units G1 to G18,
  each checked against both versions (`facts-backlog-and-versions.md`).
- The icon sets for the one new icon (`facts-icons.md`).
- The trial build (§1.5).

### 1.2 What 1.0.0 draws newly or differently (`facts-gc.md` §2, `facts-gb.md` §2)

| # | part | what changes | theme field | CN sets it | SC shows it |
|---|---|---|---|---|---|
| D2 | `Field::error` | new: the description's place takes an icon (`CircleX`, extra small) and the message in `danger`, extra small text | `danger` | yes | no: the form has no error |
| D3 | editor search, whole-word toggle | new: a text-variant button (`.text()`, extra small, compact) with `IconName::WholeWord`, selected while on | `foreground`: 0.9 at rest, full when hovered, 0.7 pressed and while on; no fill in any state (`ButtonVariant::Text`'s arms) | yes; the icon falls to upstream's own (M5) | the editor, but its search panel opens only from the keyboard |
| D4 | editor indent guides | guides through blank and wrapped lines in `editor_style.border` at 0.85; new: the guide of the block at the cursor in `editor_style.muted_foreground` at 0.6 | the editor style, filled from `border` and `muted_foreground` (`GC100 input/input.rs:705-711`) | yes | yes (Typography's code), the active guide only with the cursor in a block |
| D5 | `Alert` close | a ghost, extra small `Button` named "Close" instead of a plain box | the ghost variant's: `transparent`, `accent` (hovered; 0.5 in dark mode), `button_active` (pressed), `secondary_foreground`, `accent_foreground` | yes | no: no alert has `on_close` |
| D6 to D8 | `Rating`, `Accordion` header, `Stepper` trigger | new keyboard focus rings: Rating's in `ring` with 2 px spread; Accordion's a band inside the header (`focus_ring` 3 px at 0.5, else 1 px `ring`); Stepper's the usual outer ring | `ring`, `focus_ring`, `radius` | yes | the widgets yes, the rings only on keyboard focus |
| D9 | `Checkbox`, `Radio` | indicator top margin at Medium and Large size | literals | - | the fallback path only (no native theme) |
| D10 | `RadioGroup` | the caller's style now reaches the gap between radios | - | - | fallback path; a Widget Info statement |
| D12 | `Tag` white and black | fixed neutral palette chips | palette literals; `foreground` for outlined | yes | no: the showcase shows no palette tag |
| D13 | `Notification` | the icon is in the text's flow, centred on the first line | literals | - | Feedback, when pushed |
| D14 | tabs | every size in rems: equal to 0.13.0 only where the theme's font size is 16 px | `font_size` | yes | Basic, Layout; CN's and SC's constants restate the old pixels |
| D15, D16 | dialog | the backdrop fades in with the dialog; a dialog capped by `max_w` is centred; a caller's shadow now wins | `overlay`; the shadow | `overlay` yes; the shadow no | Overlays; the capped dialog moves |
| D17 | `TitleBar` | the window controls take the bar's text colour | the bar's `text_color` | yes: CN's title colour | chrome; its Widget Info says `foreground` |
| D26 | segmented `ToggleGroup` | the focused toggle's ring painted above its neighbours | `ring`, `focus_ring` | yes | no: the showcase's toggle group is not segmented |
| D28 | hover popover, completion menus | `popover_style`'s ring and shadows instead of `shadow_md` | `popover`, `foreground` | yes | no: the showcase has no hover provider |
| - | chart guide line | `border.mix(foreground, 0.2)` under the new `mix` weighting: the hue moves from 80 % to 20 % toward the foreground | - | - | Charts; its Widget Info computes the old colour |

Behaviour (B): Tab, the arrows, Home/End and the page keys scroll every scroll area to the focused control, with no
opt-out; the wheel passes to the surrounding area at a scroll area's end; the horizontal scroll bar's track is full
width without a vertical bar; all sections of a `Settings` sidebar share one Tab stop; `Select` opens on its chosen item;
`Tabs` and `RadioGroup` take their Tab stop one frame later; `ToggleGroup` answers Enter and Space; the date picker's
month count comes from its state.

The theme model: no `ThemeColor`, `Theme`, `ThemeConfig` or token type changed. Five keys of upstream's built-in
`default-theme.json` were renamed so that they are now read (progress, slider, drag border, the description list's two
label colours); CN sets all five itself, so this reaches only an application without a native theme. No field stops
being read.

### 1.3 The engines (`facts-engines.md`)

- **gpui-pre 0.3.16 → gpui 0.3.0:** the crate names (`gpui-pre*` → `gpui`, `gpui_platform*`, `gpui_renderer_*`), the
  environment variables `ZED_*` → `GPUI_*` (the repository uses none), `accesskit` 0.25.2 → 0.24.0 (every role and action
  CN uses exists in both). Shaders, line layout, scene and test context are byte-identical; the text system changed
  only by a per-window glyph cache, which caches. The gpui-kit macros still come from `gpui-pre-macros 0.3.16` on both engines (GK100 re-exports them).
- **GPUI Fast 0.1.22 → 0.1.23:** sRGB gradients blend differently (the midpoints move; CN's `title_bar_gradient`
  draws one); variable fonts draw at the asked weight on Linux and Windows; the fallback list starts `Lilex`, `IBM Plex
  Sans` (was `.ZedMono`, `.ZedSans`); Ctrl and Cmd shortcuts no longer switch the window to keyboard mode and a mouse-up
  switches it back to pointer mode, which changes when `last_input_was_keyboard` is true (CN reads it for the focus
  ring); `timer()` returns a `Timer` (every SC call awaits it); a click no longer redraws the whole window; a quad's
  corner radii are clamped to half its size snapped to device pixels; a wavy underline's height changes at fractional
  scales; surfaces are sRGB only; sprites clamp their texels; a `div`'s wheel offset is clamped when the event arrives. GPUI Fast now
  shares `gpui_util`, `gpui_refineable`, `gpui_shared_string`, `gpui_sum_tree`, `gpui_http_client` and
  `gpui_bench_metrics` 0.3.0 with official GPUI.
- No engine crate declares a `rust-version`.

### 1.4 Statements, citations and the backlog (`facts-backlog-and-versions.md`, `facts-gc.md` §4)

- 64 repository lines must change with the move (plus 125 in `Cargo.lock`); 240 are history and stay; 151 use the name
  `gpui-pre` for our own feature, the package or prose. Load-bearing: `CN/src/compat.rs` `REQUIRED` and
  `CN/src/showcase.rs` `CITED_CRATES` name the `gpui-pre` and `gpui-pre-wgpu` packages, which a 1.0.0 lock no longer
  holds; SC's `the_fallback_stack_copy_is_gpuis` and `GPUI_FALLBACK_STACK`; `scripts/check_features.sh`
  `GPUI_PRE_ENGINE_CRATES`; the CI `msrv` job; the compatibility script and the dependency canary.
- Upstream line citations in CN and SC: 1,993. Of the 1,209 that name a gpui-component file, 671 cite lines that moved
  and 46 cite lines whose text changed or is gone; the 784 others (gpui-base, the engines, our own files) were not
  checked by the reader.
- Statements 1.0.0 makes false in content: the chart guide line's colour; the title bar's control colour; the settings
  sidebar's Tab stops; the radio group's gap; the 106 icons (now 107); the tab constants restating pixels.
- The backlog: twelve entries change (among them 4741, the wheel at an area's end; 5386, popups beyond the window;
  2666 and 4250, the icon count; 3290, the dialog's shadow), about 55 stay with their cited places checked. Of the
  requests to upstream, 1.0.0 did three: the dialog's shadow (#4768, ours), the wheel at an edge (#4441), and the
  switch for popups beyond the window. None of issue #4's four.

### 1.5 The trial build (2026-12-15)

On the local branch `v0.8.3-gk1-trial` in `.claude/worktrees/gk1-trial` (from `1d7b588cc`; pushed once for one CI run, draft pull request #16, both removed after it; the local branch goes at U1a's merge). Its report is `<record>/trial/report.md`.

- **The lock:** `cargo update` fails as finding 1 says. Measured: it resolves without the two egui members; it does not
  resolve with the gpui connector on GPUI Fast alone, since the lock still takes `gpui` 0.3.0 and `gpui_platform_web`.
  With the workspace patch of M2 it resolves (`unicode-properties` 0.1.5).
- **Compile, before any edit:** one error in every form that builds the tests, the same: the test module's
  `variant_name` in `CN/src/icons.rs` (E0004, `IconName` is `#[non_exhaustive]`). The library, the showcase and every
  other target compile unchanged on both engines. The library alone on GPUI Fast compiles without an edit.
- **The port:** one wildcard arm. After it the five forms compile with no warning and `clippy -D warnings` is clean.
- **Tests** (the release check's forms, no fail-fast): default engine with `native,watch` 1039 run, 11 fail; `gpui-pre`
  alone (library) 337, 10; GPUI Fast 1050, 17; doc tests 12, 0.
  - **Eleven on both engines are old names:** `compat.rs` `REQUIRED` and `showcase.rs` `CITED_CRATES` name `gpui-pre`
    and `gpui-pre-wgpu`, so two compatibility tests and eight citation gates cannot find their sources, and the
    fallback-stack test looks for `gpui-pre` 0.3.16. With the two lists renamed (a probe, not committed) six of the
    eight gates pass; the other two measure the drift: 334 of 1,015 colour claims are no longer read at the line they
    cite, 122 of 1,415 prose citations moved, became ambiguous between gpui-base and gpui, or point at a file that is
    gone (`gpui-pre-wgpu/cosmic_text_system.rs`, now in `gpui_renderer_wgpu`).
  - **Six on GPUI Fast alone are its behaviour:** five tests of the selected tab's flared feet find the flare quad by
    its radius, and GPUI Fast 0.1.23 now clamps a quad's corner radii to half its size snapped to device pixels
    (`GF23 window.rs:4127`, from `paint_quad`), so a radius of 13.31 px is painted as 13.0 at scale 2. Official GPUI does
    not clamp. The sixth: GPUI Fast 0.1.23 dropped the `.ZedMono` and `.ZedSans` aliases, the showcase's copy of the
    fallback list still starts with them, so a test holding an unknown family panics in the engine
    (`GF23 text_system.rs:691`), and the showcase's inspector would name `.ZedMono` where GPUI Fast draws Lilex.
  - **No focus test failed** on either engine: the change of GPUI Fast's keyboard mode (§1.3) breaks none of the
    connector's or the showcase's focus-ring tests.
  - **Not caught by any test:** the chart guide line's Widget Info (§1.2).
- **Minimum Rust:** the connector builds on 1.100.0 on both engines; on 1.99.0 it fails in `gpui-macros 0.3.0` and
  `gpui-pre-macros 0.3.16` (`str::trim_prefix`, E0658), as at 0.13.0. No engine crate declares a `rust-version`.
- **Workspace:** `cargo check --workspace --all-targets` passes (egui, iced and the core build with the new lock);
  `cargo fmt --all --check` passes (the copy is outside the workspace). The gpui connector's duplicated packages go
  from 200 to 172. The lock: 1,095 → 1,117 packages; the 19 `gpui-pre*` crates leave, the official `gpui` family comes
  in; `gpui-pre-macros 0.3.16` stays in every tree, GPUI Fast alone included (gpui-base depends on it); a third `wgpu`
  (31) joins the other connectors' 27 and 30; the RustCrypto crates move a major step. `cargo audit`: nothing.
- **Packaging:** `cargo package -p native-theme -p native-theme-gpui` **fails**: Cargo carries the workspace's lock
  into the package, where the `[patch]` does not apply. With `--exclude-lockfile` both crates package and verify with a
  fresh resolve. A crate with gpui-kit 1.0.0 alone resolves; with `egui = "0.38"` beside it, it does not.
- **Documentation:** `cargo doc` with warnings denied and the docs.rs emulation pass. `cargo semver-checks` against
  0.8.2: no semver update required (it does not see that the GPUI types in the signatures now come from `gpui`).
- **The repository's checks:** widget coverage unchanged (gpui: 169 found, 129 shown, 40 excepted, none missing);
  connector parity passes. `check_features.sh`'s engine list names `gpui-pre*` crates, so its check passes without
  checking anything. `check_release.sh --quick`: 81 steps pass, then it stops at the gpui connector's first test step
  on the two compatibility tests; its source scan warns about five TODO comments in the vendored copy.
- **CI on the trial** (run 49429598885, 2026-12-15): every job passes but the gpui connector's tests on Linux, which
  fail on the 10 old names (536 pass), as locally. The GPUI Fast showcase builds on Windows and macOS (the macOS job, cancelled by GitHub in the first attempt with no reason logged, passed on its re-run); the core crate's plain macOS test job was cancelled the same way and could not be re-run alone, and the move does not touch the core. CI builds the
  default engine on Linux alone, so official GPUI 0.3.0 on macOS and Windows is not built by CI, as gpui-pre was not.
- **Not measured:** the base's test counts.

### 1.6 The scene comparison (2026-12-15, the plan's §1)

0.8.2's probe, unchanged, on `v0.8.3-rc1` and on the trial: every painted quad of the eleven pages at rest, under
kde-breeze, adwaita, material-3, windows-11 and macos-tahoe (light), on both engines; then Basic, Layout and Feedback on
the hidden display under kde-breeze, light and dark (`scene-compare/README.md` in the move's record).

- **The folder tab row** (component's `TabBar::folder()`, Layout), every preset, both engines: tabs in rems (D14). The
  bar is 72 → 66 device px under kde-breeze (adwaita 67, material-3 103 from 104, windows-11 71, macos-tahoe 58), its
  separators exactly 1 rem at the preset's font size; the tabs after the first move left, labels 1 to 7 px up.
- **The indicator of component's own check box** ("Mixed, gpui-component's", Inputs), every preset, both engines: 2 px
  higher (3 under adwaita), its label in place: D9's top margin.
- **GPUI Fast only:** corner radii snapped (windows-11's rounded clips 13.31 → 13.00 on every page; Typography's pills
  8.06 → 8.00 and the like): `snap_corner_radii` (§1.3).
- Every other page is identical under every preset on both engines, but for the scroll bar's fade on Data, which
  differs between two runs of 0.13.0 as well. On the hidden display, 1.0.0 differs from 0.13.0 only in the spinner and
  the indeterminate bar, which differ as much between two captures of 0.13.0.
- **No difference that no fact explains.** Not seen, as nothing draws them at rest: D13 (notifications), D15 and D16
  (dialogs), D17 (the title bar's controls).
- **An old error, seen in the captures:** under kde-breeze with Breeze icons, of the Feedback page's four alerts only
  Success draws its icon; Info, Warning and Error draw none, on 0.13.0 as on 1.0.0, light and dark. The page's heading
  says "all 4 variants with icons". The cause is in the code: CN maps those three to Breeze's `dialog-information`,
  `dialog-warning` and `dialog-error`, icons of several colours; `WidgetIcons` loads component's glyphs as one-colour
  masks (`IconUse::Mask`) and answers an icon of several colours with `IconAnswer::Empty`, which paints nothing
  (`CN/src/icons/widget.rs`); Success maps to `emblem-ok-symbolic`, one colour. This is the KDE specification's L46,
  whose *Open* 4 asked whether component draws any such name itself: it does, in `Alert` and `Notification`. A KDE
  error, so 0.8.3 fixes it, in G11, where L46 is (the KDE specification's G11, amended today).

## 2. Decisions

### M1 — The target, the floors, the release

`gpui-component`, `gpui-base` and `gpui-kit` `^1.0.0`; the default engine official `gpui` 0.3.0, the optional one GPUI
Fast 0.1.23, both chosen through gpui-kit. In 0.8.3, by the maintainer's word of 2026-12-14.

- **Caret, not `~1.0`.** Upstream suggests `~1.0` for applications that want patch releases only, since a 1.x minor
  release may move GPUI's API, which CN uses directly (elements, the scene in tests, window calls). Weighed: with
  `~1.0` an application that asks for 1.1 cannot resolve at all (two semver-compatible versions cannot coexist), and
  must wait for our release in any case; with `^1.0.0` it resolves, and works unless 1.1 changed a GPUI item CN uses.
  The nightly dependency canary builds against the newest release, so a break shows within a day. Caret is kept, as
  for every earlier version.
- **The direct `gpui` dependency** stays, now `gpui = { version = "0.3.0", optional = true }`: it states the engine's
  floor that `compat.rs` and the README hold. It is on with our `gpui-pre` feature, as today.

*As built:* the floors are 1.1.0, not 1.0.0: `gpui-component`, `gpui-base` and `gpui-kit` (dependency and
dev-dependency) `^1.1.0`, the lock at 1.1.0 with GPUI Fast 0.1.24 (`47bb69536`, `cargo update -p gpui-kit --precise
1.1.0`); official `gpui` stays 0.3.0, which 1.1.0 still pins exactly. The reason, the 1.1.0 survey of 2026-12-26: a
fresh resolve of `^1.0.0` takes 1.1.0 (and GPUI Fast 0.1.24 even under `=1.0.0`), and 1.1.0 broke two things of ours,
the stacking of our menus, drop-down lists and toasts over dialogs (1.1.0 paints a dialog of layer n at (n + 1) × 1000
+ 10) and a disabled striped table's room below its rows (now painted by upstream in the enabled stripe), so staying on
1.0.0 would have shipped known errors to every fresh resolve. On 2026-12-27 the maintainer first asked for both 1.0.0
and 1.1.0 to work; a trial on 1.0.0 (branch `v0.8.3-gpui-k100`, the manifest and the lock only) found that the
connector does not build there: on both engines the same 7 errors, each an API only 1.1.0 has (`TOP_PRIORITY` and
`layer_priority` of gpui-base, from `0ea73d3b5`; `selected_neighbors`, from `8ccad910c`), and with stand-ins 11 tests
failing per engine (1.1.0's dialog Enter, Shift+F10 on a table row, the Insert and Delete clipboard keys, the
citations), so both versions would need a switch on the version. The maintainer then ruled "1.1.0 only, the floors as
built" (2026-12-27). Caret stays, as decided above.

### M2 — The lock: a workspace patch until upstream releases

The conflict is upstream's: `gpui_platform_web` 0.3.0's exact pin, `zed-industries/gpui` issue #565. PR #567,
"gpui_platform_web: Relax the exact pin on `unicode-properties`", merged 2026-12-14 17:36 UTC (read with `gh`,
2026-12-15), makes the requirement `0.1.3`; nothing
has been released since: crates.io has only `gpui_platform_web` 0.3.0. The pins on the way to it are exact too
(`gpui_platform` 0.3.0 asks `gpui_platform_web =0.3.0`, gpui-kit 1.0.0 `gpui_web =0.3.0` and `gpui =0.3.0`), so the fix
reaches users only with new releases of `gpui_platform_web`, `gpui_platform` and gpui-kit.

| option | for | against |
|---|---|---|
| **a. A workspace `[patch.crates-io]` with a copy of `gpui_platform_web` 0.3.0 whose only change is `=0.1.3` → `0.1.3`, as #567** | one line of difference, from upstream's own fix; the published crates do not carry it, so users get exactly upstream's crates; resolves at once (measured) | 7,272 lines of Apache-2.0 code in the repository until upstream releases; a statement that our lock is not upstream's |
| b. Wait for gpui 0.3.1 and a gpui-kit release | nothing of ours | the date is unknown; the whole gpui lane of 0.8.3 would wait for it |
| c. The gpui connector in a workspace of its own | no foreign code | a second lock, build folder and CI path, and every script that builds the three showcases changed, for an upstream bug that is already fixed |
| d. A `[patch]` from upstream's git commit | no copy | the git source's sibling crates enter the lock as a second `gpui` 0.3.0 from another source; a network fetch of the repository in every CI run |
| e. A stand-in crate of that name | small | a made-up crate in place of a real one; refused by the rule against fabricated assets |

**Decided: a.** The copy lives in `tools/vendored/gpui_platform_web/` as crates.io ships it, with upstream's licence
file, a comment on the changed line (Apache-2.0 §4(b): a modified file says so), a README that names the crate's source,
the change, and when the copy goes, and is excluded from the workspace. Only the wasm target builds it, which no CI job
builds. Its cost beyond the copy is M4b's: one script that packages and uploads the gpui connector apart from the
workspace, tried before every release; it goes with the copy, and none of the other options avoids a cost of that size
without leaving the release to upstream's timing. When a gpui-kit
release depends on a `gpui_platform_web` with the relaxed pin, the floor moves to it and the copy goes; the close-out
checks crates.io for it. If it is not out by the release, 0.8.3 ships with the copy, and the connector's README and the
CHANGELOG say that an application using both egui 0.38 and GPUI Kit 1.0.0 cannot resolve until upstream releases #567.
That limit is upstream's and no change of ours can lift it for users; the backlog holds it as `[toolkit]` with its
removal. *As built:* the copy, its README, the `exclude` and the `[patch]` are in, and the CHANGELOG and the
connector's README state the limitation. GPUI Kit 1.1.0, in Cargo's registry on this machine (its index entry written on 2026-12-23), still
asks `gpui`, `gpui_platform` and `gpui_web` at `=0.3.0`, so it brings no fix; the close-out's check of crates.io is not
made yet. The `[toolkit]` entry is not in `docs/todo.md` at the heads checked (the specification's *Recorded* part).
At `496a39f72`: 1.1.0, now the floor, still depends on `gpui_platform_web` 0.3.0 with the exact pin (the 1.1.0 survey),
so the copy, the `[patch]`, `scripts/publish_gpui_alone.sh` and the limitation stay, and the CHANGELOG and the
connector's README state the limitation for 1.1.0; the `[toolkit]` entry is in `docs/todo.md` (`453f0d70a`); the
ledger records no check of crates.io up to the documents step of the close-out (2026-12-28).

### M3 — Our feature and package names

Upstream keeps its Cargo feature `gpui-pre`, which now selects official GPUI. CN keeps its feature `gpui-pre` too:
renaming it would break every application's manifest for no change in behaviour, and the name would differ from the
one users write for gpui-kit. What changes: the prose that says "upstream GPUI through the gpui-pre crates" says
"official GPUI 0.3.0"; `compat.rs` requires the package `gpui`, `CITED_CRATES` names `gpui` and `gpui_renderer_wgpu`;
`scripts/check_features.sh`'s engine list names the crates the default engine pulls in and the GPUI Fast-only tree
must not hold (`gpui`, `gpui-macros`, `gpui_platform*`, `gpui_renderer_*`, `gpui_scheduler` and the like, measured with
`cargo tree` on both; `gpui_util`, `gpui_sum_tree`, `gpui_refineable`, `gpui_shared_string`, `gpui_http_client` and
`gpui-pre-macros` 0.3.16 stay in GPUI Fast's tree by right, trial report §5); CI's `msrv` job and the compatibility script the
new versions.

### M4 — Minimum Rust

Stays `1.100.0` (measured, §1.5): the connector builds there on both engines and not on 1.99.0, for the same reason as
at 0.13.0, now in `gpui-macros 0.3.0` too. Only the comments that name the crates change. *As built:* 1.100.0 was
measured on the 1.0.0 closure alone; it was not measured again on 1.1.0's (the connector's manifest says so; the gpui
rounds 37a and 37b left it, the machine busy).

### M4b — Packaging and publishing while the patch exists

`cargo package` and `cargo publish` carry the workspace lock into the package, where the `[patch]` does not apply, so
both fail for `native-theme-gpui` (measured: "failed to prepare local package for uploading", `unicode-properties`
0.1.5 locked against `=0.1.3`). The places: the release check's packaging step and its printed manual fallback, and
`.github/workflows/publish.yml`'s `package` job (one `cargo package` of all six crates) and its "Publish
native-theme-gpui" step; `scripts/publish_release.sh` packages nothing. The other five crates are not touched by it:
they package and verify with the patched lock (measured 2026-12-15, one `cargo package` of the five on the trial).

The ways to package and upload the gpui connector:

| way | for | against |
|---|---|---|
| a. `cargo package --exclude-lockfile` | in the checkout, on the working tree (measured: passes) | a check only: `cargo publish` has no such flag (Cargo's documentation of the command, read 2026-12-15), so the upload needs another way, and this one would then check a lock that is not the uploaded one |
| b. upload from the unpacked package | no workspace around it, so no lock of ours | Cargo refuses to package an unpacked package (measured, in the record: "invalid inclusion of reserved file name Cargo.toml.orig"); with the reserved files deleted, the upload would lose the crate's original manifest and its commit record |
| c. wait for upstream's release | nothing of ours | not in our hands (M2) |
| **d. the workspace without the two egui crates and without the `[patch]`, `unicode-properties` set to 0.1.3 (`cargo update --precise`)** | the real source tree; one edit serves the check and the upload, so what is checked is what is uploaded | the edit needs a copy of the tree |

**Decided: d, by one script,** `scripts/publish_gpui_alone.sh`. It makes a temporary `git worktree` of a commit (HEAD
unless it is given one), does that edit there, runs `cargo package -p native-theme -p native-theme-gpui --allow-dirty`
(`--check`, verifying, so the edited lock is compiled) or `cargo publish -p native-theme-gpui --allow-dirty` (by then
`native-theme` of the same version is on crates.io), and removes the worktree and its build folder on every exit.

- **A worktree of its own, not an edit of the checkout it is given.** That edit would make the caller's checkout
  unusable for what follows (in `publish.yml` the gpui step would have to move to the end), would refuse or damage a
  checkout with work in it, and leaves the copy to every caller; a worktree of its own needs none of that.
- **Its cost:** a worktree is a workspace at another path, so Cargo gives it a build folder of its own, which the
  script removes (measured on 0.13.0: 4.1 GB, 119 s with the compile cache; the main checkout's target directory does
  not change that). Reusing the main build folder would need the build folder overridden, which the maintainer's
  rules forbid; a minute or two per release check is the smaller cost.
- **Where it runs:** its `--check` in the release check's full form, in the place of the gpui connector's packaging
  line, and in `publish.yml`'s `package` job, which the upload job needs. So the path is tried locally before every
  release and on CI's own checkout before any crate is uploaded. The gpui step of the upload moves to the end of
  the upload job: no crate depends on the gpui connector, so if its upload form, untried until then, fails, every
  other crate is already up. The workflow runs only on the tag, so running it again runs the same script; the way
  back is the script fixed on the branch and run by hand on the tag.
- **`--exclude-lockfile` is not kept beside it.** The script's check verifies the very package that is uploaded; a
  fresh resolve of every dependency is the nightly dependency canary's work, for this crate as for the other five.
  What that costs: in a working tree with uncommitted changes the gpui connector's package is checked at HEAD, and
  the step says so; a release is made from a clean tree.
- **Measured 2026-12-15 on GPUI Kit 1.0.0** (the trial's commit with the workspace version set to 0.8.3, which
  crates.io does not have; `gpui_alone_trial.sh`, the script's checking form, with its logs in the record's trial
  folder): the check passes, the gpui connector verified against the `native-theme` packaged beside it, in 85 s the
  first time and about 40 s after (wall-clock times in the record; the logs hold Cargo's own). A run killed in the middle with its child processes leaves its worktree and its
  build folder; the next run removes both and passes; afterwards there is no worktree and no build folder more than
  before. On GitHub's runner (a throwaway branch with that one job, removed after): the first run stopped where the
  script cleans Cargo's registry source folder, which a fresh runner does not have; with that guarded, the check passes there too, with Cargo's build folder inside the worktree (run 49446128081, cargo 1.100.1: 2 min 56 s for the script, 2 min 50 s of it the gpui connector's verification; no worktree and no changed file left).

The script and its calls go with the copy.

### M5 — The icon `WholeWord`

`IconName` is `#[non_exhaustive]` and has one new variant, `WholeWord` (107; nothing renamed or removed).

- **The canary.** The test module's exhaustive `match` (`CN/src/icons.rs`, `variant_name`) existed to make a new
  variant fail the build. On a `#[non_exhaustive]` enum of another crate it needs a wildcard, so it no longer does that.
  Its replacement compares `ALL_ICON_NAMES` with upstream's own list of icons, the asset paths gpui-kit-assets bundles,
  so a new icon still fails a test (the specification names the list).
- **The three tables:** Lucide `whole-word` and Material Symbols `match_word` exist at the versions the core bundles
  (Lucide 1.41.0, Material commit `0cbb08816df0`); both SVGs are added to `native-theme/icons/` from those sources
  (`scripts/update_icons.sh add`; the core's build script lists the folder, so nothing else in the core changes).
  gpui-kit-assets ships a byte-identical copy of Lucide's.
- **Freedesktop themes have no such icon:** neither Breeze nor Adwaita has a whole-word icon, and KDE's and GNOME's own
  editors offer the option as text, not as an icon (`facts-icons.md`). Weighed: no name leaves the search panel's
  toggle blank under every freedesktop theme, against the table's rule that every variant has a name, some
  `approximate`; a name that exists in both themes and looks nearest: `format-text-underline` draws letters over a line,
  as Lucide's and Material's whole-word glyphs draw letters over a bracket. **Decided:** `&["format-text-underline"]`,
  marked `approximate` with that reason, as `CaseSensitive` is.
- **Lucide's licence file:** the Lucide set is bundled at ref 1.41.0 (`native-theme/icons/SOURCES.toml`), but
  `LICENSE-LUCIDE.txt` is byte for byte Lucide 0.577.0's `LICENSE` (compared 2026-12-15), which differs from 1.41.0's
  (the copyright line; 1.41.0 lists the Feather-derived icons by name). `github.svg` alone stays at 0.577.0 by its
  `[[file]]` entry. A known error, so fixed here: `LICENSE-LUCIDE.txt` becomes 1.41.0's text, and 0.577.0's text stays
  as `LICENSE-LUCIDE-0.577.0.txt`, named by `github.svg`'s entry.
- **The counts** 106 → 107 in CN's docs and README and in SC, and the icon gallery shows it.
- **The resolver:** CN's `WidgetIcons` answers only the asset paths it knows, so today `icons/whole-word.svg` falls to
  upstream's own Lucide glyph whatever set is installed; with the tables it is the installed set's.

The two SVGs and the licence files are files of the core crate. They go in as U0, one commit on `v0.8.3-rc1` before
the lane branches are made, since the gpui lane's icon tables need them (CN's test `every_some_resolves_in_its_bundle`)
and the core lane's builders should not each wait for it.

### M6 — 1.0.0's new and changed parts: themed, shown, stated or recorded

Each part of §1.2 gets one of four treatments. *Themed* means the connector sets what it reads; all are already, and
the editor's guides are also held by a test (D4). *Shown* means a sample in the showcase, its Widget Info and a test.

| part | treatment | why |
|---|---|---|
| D2 `Field::error` | **shown**: the Layout page's form gets a field with an error, Widget Info for the icon, the text and their colour | a new state of a shown widget |
| D3 whole-word toggle | **shown**: the editor's Widget Info says Ctrl+F opens its search, with the toggle's look; a test opens the panel and finds the toggle's icon drawn from the installed set in the theme's `foreground`, at 0.7 while on. *As built:* the test finds the icon served from the installed set; its colour is held by the claim gate alone, as a test window draws no served icon (specification, U4) | a new part of a shown widget; the panel opens from the keyboard only, as upstream draws it |
| D4 indent guides | **shown and verified**: Widget Info for the guide and the active guide; a test reads their colours against the theme | a new part on a shown page |
| D5 `Alert` close | **shown**: one alert on Feedback gets `on_close`; Widget Info for the close button | a new part of a shown widget |
| D6 to D8 focus rings | **shown**: Widget Info for the ring of Rating, Accordion and Stepper; a test per widget: no ring after a click, the ring after Tab, in `ring` | new states of shown widgets |
| D13, D14, D15, D16, D17, chart guide, D10, settings, Select | **stated**: Widget Info and statements corrected; CN's and SC's tab constants become rems at the theme's font size | changed looks of shown parts |
| D16 dialog shadow | **themed** (M9): `geometry::dialog` sets the stated shadow, which 1.0.0 no longer overrides | 1.0.0 lets the theme reach it |
| D9 | **stated** | fallback path only |
| D12 white and black tags | **recorded** | palette colours the caller asks for, not theme colours; the showcase shows no palette tag |
| D26 segmented toggle group | **recorded** | its ring is `focus_ring_style`'s, a drawing path the showcase shows on every focusable control (0.8.2's rule H9: a part that reuses a path already shown is recorded); the showcase's segmented control is CN's own (G13) |
| D28 hover popover | **recorded** | it is `popover_style`, the path every popover of the showcase shows (H9) |
| `Settings::searchable(false)`, `Button::active`, `Link`/`Slider` disabled, `Kbd` `fn`, `Avatar`, chart layout, dock, `driver` | **recorded** | an option that removes a part, an API for callers, states or widgets the showcase does not show, or nothing drawn |

The recorded parts go to the backlog with their reason, as 0.13.0's did (*as built:* not yet, at the heads checked). The three showcases share their elements
(`docs/showcase-elements.toml`); the new samples are gpui's alone and, as at 0.13.0, get no
entry in `docs/showcase-elements.toml` or `docs/showcase-exceptions.toml`.

*As built (at `496a39f72`):* the recorded parts are in `docs/todo.md`, one entry each (`453f0d70a`). 1.1.0's own new
parts were treated by the round that took it (M1's note), not by this table: what 1.1.0 changed in shown parts was
fixed or stated (our overlays' layers `0ea73d3b5`; a disabled striped table's room below its rows painted by
`TableParts::header` `e603a4523`, `TableParts::filler` removed `a36f2cd00`; the 167 moved Widget Info lines
`830b10437`, `08774e479`; the dialog's Enter `39ea8b524`, `7b535562c`; the dock's own edge handle kept `cc05440b1`;
a multiple selection's rows drawn apart under a theme `8ccad910c`; the behaviour tests `93d6aca85`). 1.1.0's new
variants (`Label::selectable`, `Notification::closable(false)`, the Settings search's clear button, the dock's tab
variants, its overflow button and the bottom dock spanning the sides) are neither themed nor shown: they were written
on `v0.8.3-gpui-w12`, which the maintainer held for 0.8.4 (2026-12-27); a merge that carried them into the gpui lane
was reverted (`0ba47bd20`). No `docs/todo.md` entry names them at `496a39f72`. KDE's selection modes in gpui's
tables, lists and trees and the tabs' drag are `[error 0.8.4]` entries (written, not compiled, on `v0.8.3-gpui-w14`,
`v0.8.3-gpui-w16` and `v0.8.3-gpui-w15`).

### M7 — GPUI Fast 0.1.23

- **Fallback fonts:** the guard's copy (`GPUI_FALLBACK_STACK`) and its test hold one list per engine, each compared with
  that engine's own lines.
- **Variable fonts:** SC's statement that the connector sets no variation axis stays true; what the engine draws for a
  variable font differs per engine, and the statement says so.
- **Gradients:** the title bar's gradient midpoint differs on GPUI Fast. Nothing of ours reads it: the claims call the
  fill a gradient between two colours, which holds on both engines, and the tests compare the `Background` value CN
  builds, which the engine does not change (the trial: no failure). Nothing changes.
- **Rounded corners:** GPUI Fast clamps a quad's radii to half its size snapped to device pixels. The flare tests find
  the flare by its place, not its radius, and assert on both engines what they assert now: that no seam opens between
  fill and outline at 1.25, and the feet's shape. If a seam opens on GPUI Fast, the flare is laid out in whole device
  pixels by the connector; the test decides, not a reading. *As built:* no seam opened on GPUI Fast (U1b,
  `205b20958`).
- **Recorded as `[toolkit]`:** the ring missing after a Ctrl or Cmd shortcut on GPUI Fast, and GPUI Fast's snapped
  corner radii, which the connector cannot change.
- **Keyboard mode:** CN's focus ring follows `last_input_was_keyboard`, whose rule GPUI Fast changed: Ctrl and Cmd
  shortcuts no longer count as keyboard input, so a focus moved by Ctrl+F shows no ring there; the default engine did
  not change. No focus test fails on either engine (§1.5). `FocusBand`'s doc, which says the band shows after a key
  press, names the exception, and U4's whole-word test asserts it per engine. *As built:* the doc names it; the test
  cannot assert it, as the query field Ctrl+F focuses is built without a focus border and is marked on neither engine
  (specification, U4).
- **Wavy underline:** GPUI Fast changed its height at fractional scales; SC's statement (`info/inputs.rs`, "wavy and
  1px") is checked against both engines' code in U1 and names the engine where it differs.

**The rest of the fact files' items** (D11 the switch's disabled thumb, which no longer animates, and its tooltip's
area; D19 the colour picker's featured swatches, which wrap, and `ColorSwatch`, which now takes focus, so U4 shows its
ring with the other rings if it draws one (*as built:* it draws none; its Tab stops are stated as such, `57e7851ba`); D21 description list spans, D23 skeleton opacity, D31 popup menu behaviour, D33
OTP, breadcrumb, sheet overlay, table group headers, progress, spinner; base's P13 motion end frames, P16 inline images,
P17 text view, P18 chart curves, P22 auto-grow first frame): none reads a theme field, none is a new drawn part. Where
the showcase has the widget, the scene comparison (the plan's §1) shows whether its look moved, and a moved look is
corrected under U3; the rest is recorded in the Recorded part of the specification.

### M8 — Statements and citations

One unit re-checks every upstream citation in CN and SC (1,993) against 1.0.0 by script, as 0.13.0's line map did:
a moved line gets its new number, a changed one is read and its statement corrected. Version lines, `compat.rs`,
`showcase.rs`, the scripts, CI, README's "Verified against" and the CHANGELOG change with the move. The citation form
stays, with the crate's name as crates.io has it: the 36 `gpui-pre/` and `gpui-pre-wgpu/` prefixes become `gpui/` and
`gpui_renderer_wgpu/`, re-read in the new crate. What moves: citations without a version, and files that date their
bare citations in a header (their header moves to 1.0.0); a citation that names its version is history and stays.
*As built:* 26 versioned citations that the gates read were re-pointed at 1.0.0 and labelled so (specification, U2).

### M9 — The KDE lane on 1.0.0

The move is the gpui lane's first work, so every G unit is built and cites 1.0.0. Five units change in their text:

- **G3:** component's icon-only button now takes its tooltip as its accessible name. Ours does the same: the tooltip is
  the name where the button has no label and no `accessibility_label`, else the description.
- **G6 (4741):** upstream now passes the wheel on at an area's end. `WheelChain` turns from making the chain into
  stopping it where `layout.scroll_chaining` is `Some(false)`; unstated, upstream's chain stays; its test changes so.
  Keyboard focus now scrolls an area to the control; G6's tests use that.
- **G12:** its reason for a dialog of our own was that component set its shadow after the caller's style; 1.0.0 sets it
  before (#4768). The decision stands on its other reasons: component's dialog has one padding for title, body and
  buttons with a gap of the top padding, at least 8 px, and its `FadeSlide` entrance travels the theme-wide short motion
  distance, not the dialog's own. New: for applications that keep component's dialog, `geometry::dialog` sets the
  stated shadow, and the KDE specification's planned README sentence that the shadow stays component's is dropped.
- **G13:** component's toggle group now answers Enter and Space and paints its ring above neighbours; it still has no
  arrow keys and a Tab stop per toggle, so the decision to build on base's radio group stands; the text is corrected.
- **G18:** the guard's copy of the fallback list is per engine (M7).

G11's count (107) and G17's alert (its close is now a ghost button; our `Message` uses G3's) are touched without a
change of design.

### M10 — Where the move goes in 0.8.3

U1 and U2 are the gpui lane's first work: they need nothing of the core but U0, so they start at step 1, before T0
and T1, which wait for N1's first commit anyway. U0 (M5's files) is one commit on `v0.8.3-rc1` before the lanes. The new samples (M6) come after G1 in
the lane, since G1 is what most of the lane waits for. Gate 1 at the end of step 1 holds the move.

## 3. Cost and risk

- **Size:** one small commit and five batches of the gpui lane (the plan): the port was one line, the rest is names,
  citations, statements, four samples and their tests. Three batches (U1a, U1b, U2) fall in step 1, where the lane
  otherwise waits for N1's first commit; two (U3, U4) make its step 2 13 batches long, as long as iced's. The time per
  batch is not measured. *As built:* U3 and U4 were one batch, so one small commit and four batches, with U3's last
  item in the G5/G6 batch and the review's fixes in G1's; their times are in the plan's §4.
- **Risk: upstream releases 1.0.1 or 1.1 during 0.8.3.** A patch release is taken at the dependency refresh before gate
  5 (the KDE plan's), with the fix of M2 if it brings it. A minor release waits for 0.8.4 unless it fixes an error of
  ours. *As built:* 1.1.0 is out (M2's note). It was taken in 0.8.3 all the same, as it broke things of ours that a
  fresh resolve would ship (M1's note), and 0.8.3 requires it.
- **Risk: a behaviour change breaks a showcase test that the trial did not run** (the screenshots, the layout dump): the
  scene comparison (§1.6) found none; gate 1 runs them all.

## 4. Not checked

- Pictures of 1.0.0 beyond the three pages on the hidden display under kde-breeze; on macOS and Windows CI built GPUI
  Fast (§1.5) but drew nothing.
- `scripts/publish_gpui_alone.sh`'s upload form. What `cargo publish` does before it uploads is `cargo package`'s
  work, which the script's checking form was measured doing (M4b); the upload itself is tried only by the release.
  Its step is the upload job's last, so a failure holds back no other crate, and the script fixed on the branch is
  run by hand on the tag.
- Whether a seam opens at the selected tab's flare on GPUI Fast (M7); U1b's test decides. *As built:* none opens (M7).
- Whether base passes the wheel on at once where an area has nothing to scroll (G6); G6's test decides. *As built:* it
  does (`an_inner_area_with_nothing_to_scroll_passes_the_wheel_on`, `d110bf59c`).
- The highlighter's injection-layer code (about 2,300 diff lines) and upstream's test bodies were skimmed only; GPUI
  Fast's sub-crates and the default engine's macOS, Windows and web crates were read in kind only.
- *As built:* the minimum Rust on the 1.1.0 closure (M4's note), and the 1.1.0 survey's open points that the rounds
  did not settle by a test: whether GPUI Fast 0.1.24's changed glyph rounding moves a pixel test is answered only by
  the suites passing on both engines (the gpui rounds' final reports), not by a reading.

## 5. Out of scope

GPUI Kit's `driver` (it drives windows from a script; our captures do not need it), GPUI Shell, the webview, the new
translations, and the Kit's API additions that draw nothing.
