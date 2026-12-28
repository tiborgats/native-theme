# v0.8.3 (GPUI Kit 1.0.0): specification

Status: written 2026-12-15 from [the rationale](todo_v0.8.3_gpui-kit-1.0.0-rationale.md) (decisions M1 to M10), checked (two first-pass reviews and a confirming check, 2026-12-15, read again against the sources the same day, its packaging path then measured on GPUI Kit 1.0.0); approved by the maintainer on 2026-12-15 at 11:17 with the plans. Built
that day (U0 `5259ef7af`; U1a `c120cb0c2`, `3c30d3d84`, `b93e2ae44`; U1b `badb9679f` to `490afff03`; U2 `24184e550` to
`76ff7218b`; U3 `58299ec2d` to `c6ba1d3b2` and `971efe6ff`; U4 `c676013af` to `938e3096f`; the review's fixes `0c2929228`
to `9652ad33a`) and checked on 2026-12-26 against the lane heads core `80c50b6d6`, gpui `aa06b84a6`, egui `067d6b118` and
iced `c04583095`: what the build did otherwise than written below is marked *As built*. Checked again on 2026-12-28
against the merged tree `496a39f72` (`v0.8.3-merge`): 0.8.3 builds on GPUI Kit 1.1.0 and GPUI Fast 0.1.24 and requires
1.1.0 alone (`47bb69536`; the round after it `0ea73d3b5` to `7b535562c`, and `a36f2cd00`), by the maintainer's ruling of
2026-12-27 (rationale M1's note); the part "As built: GPUI Kit 1.1.0" at the end says what that changed. The plan is [todo_v0.8.3_gpui-kit-1.0.0-plan.md](todo_v0.8.3_gpui-kit-1.0.0-plan.md). A
builder reads its unit here and the code, not the rationale. Names as in the rationale: `CN` =
`connectors/native-theme-gpui`, `SC` = its `examples/showcase-gpui`; upstream as `GC100` (gpui-component 1.0.0), `GB100`,
`GK100`, `GA100`, `G30` (gpui 0.3.0), `GF23` (gpui-fast 0.1.23), with the file and line at that version. The trial
branch `v0.8.3-gk1-trial` (local, commit `a49c256bb`) holds the manifest, the lock, the patch and the port of U1's first
part; a builder may take them from it.

## Part A. What holds for every unit

- The 0.8.3 KDE plan's rules hold: one builder per worktree, `-p native-theme-gpui` builds through `slot.sh` and
  `lowprio.sh`, the batch's own tests (formatting, `clippy -D warnings`, `cargo nextest run`, `cargo test --doc`,
  `check_strict_panic.sh`, on **both engines**: the default form and `--features gpui-fast,native,watch --all-targets`, the form
  `check_release.sh` and CI use; `--no-default-features` would compile the `widgets` module out), no search outside the repository, no sub-agents, no hook worked around, no code from LGPL or
  GPL sources, `.rs` files only by the editor tools, no `unsafe`, no panicking code, no invented values. *As built:*
  in U3 and U4 one citation in `SC/info/inputs.rs` was changed by `sed`, against this rule (the ledger).
- A repository file is cited by path and symbol, never by line. An upstream citation keeps the form the file already
  uses (`gpui-component/button/button.rs:812`, or the bare path where the file names the crate once).
- The shared documents (`docs/todo.md`, ROADMAP, `CHANGELOG.md`, the `[parity]` part of
  `docs/showcase-exceptions.toml`) are not touched by these units; each report names what they need, and the KDE plan's
  D1 writes it.

## U0 — the icon files (core crate)

- `scripts/update_icons.sh add lucide whole-word` and `scripts/update_icons.sh add material match_word`: the files come
  from the sources `native-theme/icons/SOURCES.toml` pins (Lucide `1.41.0`, `icons/whole-word.svg`; Material Symbols
  `0cbb08816df07faaae3dca060d4ebb10b66c214f`, `symbols/web/match_word/materialsymbolsoutlined/match_word_24px.svg`).
  No exception entry: both follow their set's rule.
- `native-theme/icons/LICENSE-LUCIDE.txt` becomes the text of Lucide 1.41.0's `LICENSE`, byte for byte.
- `native-theme/icons/LICENSE-LUCIDE-0.577.0.txt`: the present `LICENSE-LUCIDE.txt`, unchanged (it is Lucide
  0.577.0's text, byte for byte), named by `github.svg`'s `[[file]]` entry in `SOURCES.toml` with a `license` key; if
  `native-theme/tests/icon_sources.rs` does not read that key on a `[[file]]`, it learns to, and checks the file exists.
  If the crate's manifest lists its packaged files, the new file is listed (`cargo package --list -p native-theme`).
- Nothing else in the core changes (its build script lists the folder).
- U0 is one commit on `v0.8.3-rc1` before the lane branches are made: the one exception to the KDE plan's rule that no
  product code is built on that branch, since every lane branches from it.
- **Done when:** `cargo nextest run -p native-theme` passes (the bundled-icon and `icon_sources` tests among them); the
  two SVGs' and the two licence texts' SHA-256 equal upstream's at their refs (the Lucide SVG also equals
  gpui-kit-assets 1.0.0's `icons/whole-word.svg`).

## U1 — the move (gpui lane), two batches

- **U1a, the engine and its release path:** "Manifests and lock" and "Names the move makes false" below, but for four
  of its items (the panic-lint sweep, the prose, `FocusBand`'s doc, the wavy underline), and the wildcard arm of the
  test module's `variant_name` (`CN/src/icons.rs`), without which no test compiles. Reviewed by a `review` agent: the
  manifest, the patch, the scripts and the workflow.
- **U1b, the rest:** those four items, "The icon canary and `WholeWord`", "The GPUI Fast changes that tests meet".

**Manifests and lock.**
- `CN/Cargo.toml`: `gpui-component`, `gpui-base`, `gpui-kit` (dependency and dev-dependency) `"1.0.0"`; `gpui = {
  version = "0.3.0", optional = true }` (no `package` key). The feature `gpui-pre` keeps its name and its list. Every
  comment that names gpui-pre 0.3.16, gpui-component/gpui-base/gpui-kit 0.13.0 or gpui-fast 0.1.22 names official
  gpui 0.3.0, 1.0.0 and gpui-fast 0.1.23; the `rust-version` comment names `gpui-macros 0.3.0` beside
  `gpui-pre-macros 0.3.16` (both fail on 1.99.0, E0658), and that gpui-kit's macros still come from
  `gpui-pre-macros 0.3.16`; the `lsp-types` comment names 1.0.0.
- The root `Cargo.toml`: `exclude = ["tools/vendored"]` under `[workspace]` and
  `[patch.crates-io] gpui_platform_web = { path = "tools/vendored/gpui_platform_web" }`, each with a comment that names
  `zed-industries/gpui` issue #565 and PR #567 and says the patch goes when a gpui-kit release depends on a fixed
  `gpui_platform_web`.
- `tools/vendored/gpui_platform_web/`: the unpacked crates.io package of `gpui_platform_web` 0.3.0 (its
  `Cargo.toml`, `Cargo.toml.orig`, `LICENSE-APACHE`, `src/`), with one change: in `Cargo.toml`,
  `[dependencies.unicode-properties] version = "=0.1.3"` → `"0.1.3"`, as PR #567, with a comment on that line saying
  it was changed and by whom (Apache-2.0 §4(b)). The package's `Cargo.lock` and `.cargo_vcs_info.json` stay as shipped.
  A `README.md` beside it says what the copy is, where it comes from (crates.io, version, the package's SHA-256), the
  one changed line and why, and the condition for removing it. Nothing else in it is edited or formatted.
- `Cargo.lock`: `cargo update -p gpui-kit -p gpui-component -p gpui-base -p gpui-pre` (the trial's lock).
- *As built (at `496a39f72`):* the three floors, the dev-dependency's included, are `"1.1.0"` and the lock holds
  GPUI Kit 1.1.0 and GPUI Fast 0.1.24 (`47bb69536`, `cargo update -p gpui-kit --precise 1.1.0`); `gpui` stays `"0.3.0"`;
  the copy and the `[patch]` stay, 1.1.0 still asking `gpui_platform_web` 0.3.0. The manifest's comments name 1.1.0 and
  0.1.24; the `rust-version` comment says 1.100.0 was measured on the 1.0.0 closure and not again on 1.1.0's.

**Names the move makes false (load-bearing).**
- `CN/src/compat.rs`: `REQUIRED` names `gpui` instead of `gpui-pre`; its doc example names 1.0.0 and 0.3.0.
- `CN/src/showcase.rs`: `CITED_CRATES` and `NAMED_ONLY` name `gpui` and `gpui_renderer_wgpu` instead of `gpui-pre` and
  `gpui-pre-wgpu`.
- `scripts/check_features.sh`: `GPUI_PRE_ENGINE_CRATES` lists the default engine's crates that the GPUI Fast-only tree
  must not hold, taken by `cargo tree` on the three targets the script reads: the crates with `gpui` in the name in the
  default tree, less those in the GPUI Fast-only tree (the trial found `gpui_util`, `gpui_sum_tree`, `gpui_refineable`,
  `gpui_shared_string`, `gpui_http_client` and `gpui-pre-macros` 0.3.16 there by right; the list keeps `gpui`,
  `gpui-macros`, `gpui_platform*` and `gpui_platform_apple`, `gpui_renderer_*`, `gpui_scheduler` and what else the
  difference shows). The check "GPUI Fast alone: no default engine crate in the tree" then checks again; the report
  shows it failing once when the list's first crate is put in the Fast tree's place (not committed). *As built:* the
  list is `gpui`, `gpui-macros`, `gpui_platform`, `gpui_platform_apple`, `gpui_platform_linux`, `gpui_platform_macos`,
  `gpui_platform_windows`, `gpui_renderer_d3d11`, `gpui_renderer_wgpu`, `gpui_scheduler`; the script reads four
  targets (`GPUI_FAST_ONLY_TARGETS`, as at 0.8.2), not three.
- **Packaging and publishing** (M4b), each with a comment that says why and that it goes with the copy:
  - `scripts/check_release.sh`'s packaging step: the line that packages the gpui connector becomes
    `scripts/publish_gpui_alone.sh --check` (of HEAD); the other crates' lines stay as they are (measured: they package
    and verify with the patched lock). Where the working tree has uncommitted changes the step warns that the gpui
    connector's package was checked at HEAD, as the stamp check warns. The printed manual fallback names the script
    for the gpui connector. `--commit` and `--quick` skip packaging, as they do now.
  - `.github/workflows/publish.yml`: the `package` job's command loses `-p native-theme-gpui`, and a second step runs
    `scripts/publish_gpui_alone.sh --check`; the "Publish native-theme-gpui" step keeps its already-published
    wrapper, with `scripts/publish_gpui_alone.sh` in place of `cargo publish -p native-theme-gpui`, and moves to the
    end of the upload job, after "Publish native-theme-egui-widgets": no crate depends on the gpui connector, so if
    the script's upload form, untried until the release, fails, every other crate is already up. The workflow runs
    only on the tag, so running it again runs the same script; the way back is the script fixed on the branch and run
    by hand from that checkout with the tag as its commit (`scripts/publish_gpui_alone.sh v0.8.3`), which the
    printed manual fallback names.
  - New `scripts/publish_gpui_alone.sh [--check] [<commit>]` (one line in `scripts/README.md`). Its checking form was
    tried as a trial script on GPUI Kit 1.0.0, locally and on GitHub's runner (`gpui_alone_trial.sh` in the trial
    folder of the move's record, with its logs); the builder takes it without its `tools=` and `run=` lines, which
    name a folder on the maintainer's machine (the session runs the script through its build slots from outside),
    and adds the upload form.
    - Its worktree has a fixed place, `target/gpui-alone` under the top of the checkout it is run from (`git rev-parse
      --show-toplevel`, an absolute path): on disk, not in `/tmp`, which may be memory. It first removes what a killed
      run left there (`git worktree remove --force`, the folder, `git worktree prune`), then `git worktree add
      --detach` of the commit (HEAD by default). *As built:* `--force` is given twice, since a run killed during
      `git worktree add` leaves the worktree locked (the U1a review's finding, `c01849bca`).
    - The build folder Cargo gives that worktree (`cargo metadata`'s `build_directory`, read in the worktree) is
      removed before anything is built and again at the end. Before: a killed run leaves it (measured), and Cargo
      would reuse its build of a workspace crate of the same version without looking at the source. Where that
      folder is the build folder of the checkout the script is run from (one build folder shared by every
      workspace), the script stops with a message and removes no build folder; its worktree still goes, as on
      every exit.
    - In the worktree it removes the `native-theme-egui` and `native-theme-egui-widgets` members and the
      `[patch.crates-io]` table from the root `Cargo.toml`, stops if the manifest did not hold them, and runs
      `cargo update -p unicode-properties --precise 0.1.3`.
    - With `--check`: removes the local-registry copies of the workspace crates at the version of the commit's
      workspace (read in the worktree), as the release check's packaging step does, where Cargo's registry source
      folder exists (a fresh runner has none; the trial's first run on GitHub stopped there), then `cargo package -p
      native-theme -p native-theme-gpui --allow-dirty`, verifying. Without: `cargo publish -p native-theme-gpui
      --allow-dirty`. Cargo's output passes through unchanged and its exit status is the script's, so the workflow's
      wrapper still recognises "already exists".
    - On every exit (`trap`) it leaves the worktree, then removes it, its build folder, and that folder's parent
      where it is left empty (Cargo makes two levels, `<xx>/<hash>`; on GitHub's runner the parent is the worktree,
      already gone). It stops with a message if
      a step fails, and never edits the checkout it is run from.
- `scripts/check_release.sh`: its source scans (the TODO scan warns about five comments in the copy) leave
  `tools/vendored` out; the `cargo outdated --exclude gpui` comment and the printed line "gpui-pre is not compared"
  name the official crate.
- `.cargo/audit.toml`: an ignore whose crate the new lock no longer holds goes (the trial lock has neither `instant`,
  RUSTSEC-2024-0384, nor `rustls-pemfile`, RUSTSEC-2025-0134); a reason that names gpui-pre, gpui-pre-wgpu or gpui-fast
  0.1.22 names what pulls the crate in now (`cargo tree -i`).
- `CN/clippy.toml`: the panic-lint sweep its header asks at each GPUI Kit upgrade, over gpui-component's, official
  gpui 0.3.0's and GPUI Fast 0.1.23's diffs (gpui-base's is in `facts-gb.md` §7): a new public function that panics on
  input a caller controls gets an entry; an entry whose path moved follows it; the planted-call count is redone in the
  default, GPUI Fast and no-default-features clippy runs, and the header says the new counts and versions.
- **Prose that names the engine** (M3): every line that part 1 of `facts-backlog-and-versions.md` classes "d prose" or
  "d package", outside history (the CHANGELOG's past entries, archived documents), in `CN/src`, `CN/tests`, `SC`,
  `tools/showcase-support`, `CN/Cargo.toml`'s docs.rs comment, `scripts/check_msrv_floor.sh`, `scripts/README.md` and
  `CONTRIBUTING.md` (whose release paragraph also names the gpui connector's separate check): "gpui-pre" as the engine becomes "official GPUI", a version names 0.3.0, 1.0.0 or 0.1.23. The
  feature `gpui-pre` keeps its name wherever it is the feature.
- `CN/src/lib.rs` `FocusBand`'s doc: the band shows after keyboard input, which on GPUI Fast 0.1.23 does not count a
  Ctrl or Cmd shortcut (`GF23`, the keyboard-mode change; `facts-engines.md` §2).
- `SC/info/inputs.rs`'s statement "wavy and 1px": read against both engines' underline code at fractional scales; where
  GPUI Fast 0.1.23 differs, the statement names the engine. *As built:* it differs: the statement says the stroke is
  snapped to whole device pixels on both engines and the band is three strokes tall, of the snapped stroke on official
  GPUI and of the 1px scaled but not snapped on GPUI Fast 0.1.23.
- `scripts/update_compatibility.sh` and `.github/workflows/dependency-canary.yml`: the package lists name `gpui` and
  the official crates GPUI Kit 1.0.0 resolves; the gpui-fast list gains `gpui-fast-ios` 0.1.23; `.github/workflows/ci.yml`'s step names and
  comments that say "gpui-pre" as the engine say "official GPUI"; the feature `gpui-pre` in commands stays.
  *As built:* both lists also name `gpui-pre-macros` 0.3.16, which gpui-kit, gpui-base and gpui-component 1.0.0 still
  take (`c01849bca`).
- `CN/README.md`: the compatibility table (gpui-component, gpui-base, gpui-kit 1.0.0; the engine row `gpui` 0.3.0
  "named `gpui` in the manifest"), the quick start's `gpui-kit = "1.0.0"`, the backends paragraph (official GPUI 0.3.0
  by default; GPUI Fast 0.1.23; the `gpui-pre` feature keeps its name), and a short **Known limitation**: an
  application that also uses egui 0.38 cannot resolve with GPUI Kit 1.0.0 until `gpui_platform_web` with upstream's PR
  #567 is released. The "Verified against" line is the compatibility run's (the close-out). *As built (at
  `496a39f72`):* the table, the quick start, the backends paragraph and the limitation name GPUI Kit 1.1.0 and GPUI
  Fast 0.1.24 (`47bb69536`); the "Verified against" line is still 0.13.0's, for the close-out's compatibility run.

**The icon canary and `WholeWord`** (M5; needs U0).
- `CN/src/icons.rs`: `ALL_ICON_NAMES` and the test macro's list gain `WholeWord`. The test module's `variant_name`
  keeps a wildcard arm (required by `#[non_exhaustive]`). The canary becomes a test that reads the icon list
  gpui-kit-assets ships (its `default-icons.txt` in the resolved package, found through `cargo metadata` as the
  showcase's citation gates find sources) and fails, naming them, where an icon of that list has no entry in
  `ALL_ICON_NAMES`, or an entry is not in the list. The comments that point at the wildcard-free match say this.
- The three tables: `lucide_name_for_gpui_icon` `WholeWord => "whole-word"`; `material_name_for_gpui_icon`
  `WholeWord => "match_word"`; `freedesktop_name_candidates` `WholeWord => &["format-text-underline"]` with the comment
  `// approximate: no whole-word icon in Breeze or Adwaita; letters over a line, as Lucide's and Material's glyphs draw
  letters over a bracket`.
- `CN/src/icons/widget.rs` `GPUI_ICON_NAMES` gains `IconName::WholeWord`. Every "106" (and "gpui-component 0.10.0"
  where it means the list) in CN's docs, `CN/README.md`, `SC/support.rs` `GPUI_ICONS` and `SC/info/icons.rs` says 107
  and 1.0.0, test names included (`all_icon_names_count_matches_gpui_component`'s assertion,
  `a_path_outside_the_106_is_not_mine`).
- **Tests:** the canary passes, and fails (shown once in the report, not committed) when an entry is removed from
  `ALL_ICON_NAMES`; each table answers `WholeWord`; under the Lucide and Material sets `WidgetIcons` answers
  `icons/whole-word.svg` with the bundled SVG.

**The GPUI Fast changes that tests meet** (M7).
- `SC/inspector.rs` `GPUI_FALLBACK_STACK` becomes one list per engine, chosen by the engine the showcase is built on:
  official GPUI 0.3.0's (`G30 text_system.rs:264-276`, the old list) and GPUI Fast 0.1.23's (`GF23
  text_system.rs:330-341`, starting `Lilex`, `IBM Plex Sans`). `SC/tests.rs` `the_fallback_stack_copy_is_gpuis` holds
  the rows `("gpui", "0.3.0", …)` and `("gpui-fast", "0.1.23", …)` with the lines read from those files, and compares
  each engine's list with its own copy.
- The five flare tests (`CN/src/widgets/tests.rs` `the_selected_tab_curves_out_at_its_feet`,
  `the_flares_outlast_a_frame_with_nothing_changed`, `a_bottom_indicator_reaches_the_bottom_of_a_tab_that_curves_out`,
  `at_a_fractional_scale_no_seam_opens_between_fill_and_outline`; `SC/tests.rs`
  `the_selected_page_tab_curves_out_where_the_theme_states_it`) find the flare quad by its bounds, not by its radius,
  and assert the radius the engine paints: the theme's on official GPUI, the theme's clamped to half the size snapped to
  device pixels on GPUI Fast (`GF23 window.rs:4127`). What they assert besides stays: no seam at 1.25, the feet's shape,
  the bottom line's reach. If the seam test fails on GPUI Fast after that, the connector lays the flare out in whole
  device pixels, and the report says so. *As built:* the seam test passes on GPUI Fast with the flare found by its
  bounds (`205b20958`), so the flare is not laid out in whole device pixels.
- SC's statement that the connector sets no variation axis (`SC/info/text.rs`) adds that GPUI Fast 0.1.23 draws a
  variable font at the asked weight on Linux and Windows and official GPUI does not.

**Done when, U1a:** in both engine forms every test of `native-theme-gpui` passes but
`showcase::every_colour_claim_is_read_at_the_line_it_cites` and `showcase::every_prose_citation_still_exists`, which U2
ends, and those U1b ends: SC's `the_fallback_stack_copy_is_gpuis` on both engines; on GPUI Fast the five flare tests
and SC's `each_family_of_the_stack_is_named_where_it_is_drawn`. `cargo check --workspace --all-targets` (the one
workspace build outside the KDE plan's gates, as U1a changes the workspace's lock); `cargo audit`;
`scripts/check_features.sh`; the docs.rs emulation. The script, from the checkout the builder works in (the gpui
lane's worktree): `scripts/publish_gpui_alone.sh --check
<commit>` passes on a throwaway commit whose workspace version, in both of the root `Cargo.toml`'s fields
(`[workspace.package]` and the `native-theme` dependency), is one not on crates.io (`0.8.3`; an unreferenced
commit, so nothing is left to remove), its log in the report; afterwards no folder under the build folder's root that
was not there before and no worktree more in `git worktree list`; the script killed in the middle (with its child
processes) and run once more, which passes and leaves nothing.

**Done when, U1b:** in both engine forms every test of `native-theme-gpui` passes but the two citation gates, which
U2 ends; `check_widget_coverage.py`, `check_connector_parity.py`; the clippy runs of the sweep; the docs.rs emulation.

## U2 — the line map (gpui lane)

The upstream citations in CN and SC that carry no version are read at 1.0.0, and so are those in a file whose header
dates its bare citations (for example `SC/info/leaves.rs`, "citations are to gpui-component 0.13.0"), whose header then
names 1.0.0. A citation that names its version (`gpui-component 0.12.0 …`) is history and stays. Of the 1,993 the
rationale counts, the 784 outside gpui-component are among them where they carry no version.
- A cited line that moved gets its new number; a `gpui-pre/…` citation becomes `gpui/…`, `gpui-pre-wgpu/…`
  `gpui_renderer_wgpu/…`; a citation ambiguous between gpui-base and gpui names its crate.
- A cited line whose text changed is read, and the statement is kept (new number), corrected, or the citation moves to
  where the stated thing now is. The 46 the rationale lists are among them; the content changes of U3 are not done here.
- A script does the moving (the same text sought in the 1.0.0 file near the old place); every line it cannot place,
  and every changed one, is settled by reading. The script and its output go to the ledger's folder, not the repository.
- **Done when:** the two gates of U1 pass on both engines, with no citation excepted that was not excepted before; the
  report lists each changed-text citation and what was done with it.
- *As built:* the gates passed on both engines (1037 tests on the default engine, 1052 on GPUI Fast, the ledger). The
  session accepted the unit without a review agent, as it changed text alone, and two departures: citations written
  against an older lock (gpui-component 0.8.1 to 0.12.0, gpui-pre 0.3.10 to 0.3.16) were mapped from the version they
  were written at; 26 versioned citations that the gates read (the route lines and the diff notes) were re-pointed at
  1.0.0 and labelled so, where this unit says such a citation is history and stays (`0f9bdf42d`, `0cbc3500c`).
  On 1.1.0 the showcase's citations were mapped once more: the 167 Widget Info claim lines that 1.1.0 moved, each new
  line's text checked equal to the old one's, and the claims whose drawing 1.1.0 changed rewritten (the menu item's
  radius, the menu separator, the badge's content colour) (`830b10437`); the lines moved by round 37a's merges
  (`08774e479`).

## U3 — changed looks, stated (gpui lane)

Each item: the code or statement, and a test where named.
- **Tabs in rems** (`GC100 tab/tab.rs`, `tab/tab_bar.rs`): `CN/src/widgets/tab_bar.rs` `TAB_PADDING` (12 px) becomes
  0.75 rem, read at the theme's font size as upstream's is (`window.rem_size()`, which `Root` sets to
  `Theme::font_size`); `SC/demo.rs` `FOLDER_TAB_HEIGHT` (2 rem), `SEGMENT_HEIGHT` (2 rem), `SEGMENT_PADDING` (0.75 rem),
  `SEGMENTED_TRACK_PADDING` (0.25 rem) the same; their doc comments and the Widget Info texts that print them say
  "rem at the theme's font size". Test: under a theme whose font size is not 16 px (kde-breeze), CN's unstated tab
  padding equals upstream's tab's padding read from the scene. *As built:* `TAB_PADDING` is 0.75 rem and the `TabBar`
  draws it where the theme states no side padding (test `an_unstated_tab_padding_is_three_quarters_of_a_rem`).
  `TabLook::padding_left` and `padding_right` first became `Option<Pixels>` (`58299ec2d`), a break of 0.8.2's API; on
  2026-12-23 they became 0.8.2's `Pixels` again, 12 px where unstated, and `padding_left_stated` and
  `padding_right_stated` (`Option<Pixels>`) hold what the theme states (`e9396e112`). `SEGMENT_HEIGHT`,
  `SEGMENT_PADDING` and `SEGMENTED_TRACK_PADDING` moved from `SC/demo.rs` to `CN/src/mapping/segmented.rs`, public, with
  G13's `widgets::SegmentedControl` (`bf0065da2`).
- **The chart guide line** (`SC/info/charts.rs`, `hover`, `Guide::Dashed`): the value is computed as upstream 1.0.0
  draws it, `t.border.mix(t.foreground, 0.2)` under 1.0.0's `mix`, and the text says what that is: "border moved 20 %
  toward foreground in hue (the shorter way round the circle), saturation, lightness and alpha" (`GC100 plot/tooltip.rs:127`,
  `theme/color.rs:209-224`).
- **The title bar's controls** (`SC/info/chrome.rs`): their colour is the bar's text colour, which the connector sets
  from the window title's colour (`GC100 title_bar.rs`, the bar's `text_color` before `refine_style`).
- **The settings sidebar** (`SC/info/chrome.rs`, `settings`): its search box is one Tab stop and the rows of all
  sections one more; Up, Down, Home and End cross the sections.
- **The radio group** (`SC/info/inputs.rs`, `radio_column`): its radios lie on the group element, `gap_3` apart, and its
  style reaches the gap.
- **The notification** (`SC/info/feedback.rs` where it states the icon's place): the icon is in the text's flow,
  centred on the first line (1.25 rem).
- **The dialog** (`SC/info/overlays.rs` and the chrome's dialogs where they state it): the backdrop fades in with the
  dialog; a dialog capped by `max_w` is centred.
- **`Select`** (where SC states what an open select shows): it opens scrolled to the chosen item.
- **Check box and radio on the fallback path** (the Widget Info that states the indicator's offset): the offset at
  Medium and Large size (`GC100 checkbox.rs:279-288`, `radio.rs:180-189`). Measured: component's own check box on
  Inputs ("Mixed, gpui-component's") paints its indicator 2 px higher at scale 2 (3 under adwaita), its label in place.
  *As built:* not in U3's batch: a hook refused upstream's formula. Built in the G5/G6 batch from named constants of
  upstream's rem ladder: the indicator centred on the label's first line, 0.046875 rem below the row's top at Medium and
  0.0625 rem at Large, painted and checked on the Inputs page (`971efe6ff`).
- The folder tab row on Layout, measured (scene comparison, scale 2): the separators 26 device px under kde-breeze,
  exactly 1 rem at the 13 px the font reaches gpui as; the bar 66 device px under kde-breeze and 58 under macos-tahoe.
  Upstream's bar is its top padding, `rems(0.25)` (`tab_bar.rs`, `FolderTabMetrics`), over a tab of `rems(2.)`
  (`TabVariant::height`) or the preset's `min_h` where `demo.rs` fn `tab` sets a larger one: kde-breeze's
  `TAB_MIN_HEIGHT` (30 px, `presets/kde.rs`) gives 3.25 + 30 = 33.25 px, macos-tahoe's tab 2 rem gives 3.25 + 26 =
  29.25 px (its `min_h`, 24 px, is smaller), both as measured after the layout's rounding. The claims and `FOLDER_TAB_HEIGHT`'s use (the radius cap in
  `info/layout.rs`, which upstream takes from the 2-rem height) follow the rem values above. The bar gets a
  `debug_selector` (`{id}-bar`). Tests under kde-breeze (the `min_h` branch) and macos-tahoe (the 2-rem branch): the
  separators are 1 rem tall, and the bar's height is that sum within one device pixel, its derivation in the test's
  comment.
- **Done when:** the batch's tests on both engines; the colour-claim gate reads each changed claim at its line.

## U4 — new parts shown (gpui lane)

Each: a sample, its Widget Info (claims with the theme field and the upstream line, as every claim), and the test
named. A sample only the gpui showcase has gets no entry in `docs/showcase-elements.toml` or
`docs/showcase-exceptions.toml`, as at 0.13.0.
- **A field with an error** (`Field::error`, `GC100 form/field.rs:359-367`): the Layout page's form gets a third field
  with a fixed error message. Claims: the icon (`CircleX`, extra small) and the text in `danger`, extra small text.
  Test: on GPUI Fast the error's glyphs are painted in the theme's `danger` under kde-breeze and adwaita (glyphs are
  read there alone); on both engines the error row is laid out under the field (its element's bounds).
- **An alert with a close button** (`GC100 alert.rs:258-268`): the Success alert on Feedback gets `on_close`, which hides it
  until the page is opened again. Claims: a ghost, extra small button; transparent at rest, hovered `accent` (at 0.5 in
  dark mode), pressed the `button_active` token, its icon in `secondary_foreground` (`GC100 button/button.rs`, the ghost
  arms of `ButtonVariant::bg_color`, `text_color`, `hovered`, `active`). Test (quads, both engines): the button is a
  Tab stop, and its hovered and pressed fills are those tokens.
- **The whole-word toggle** (`GC100 input/search.rs:196`, `:408-414`): the editor's Widget Info says Ctrl+F opens the
  search panel and states the toggle's look: a text-variant button (`.text()`), extra small and compact, `WholeWord`
  from the installed icon set, no fill in any state, its icon in `foreground` at 0.9 at rest, full when hovered, 0.7
  when pressed and while on (`GC100 button/button.rs`, the `Self::Text` arms of `ButtonVariant::text_color`, `hovered`,
  `active`, `selected`). Test: in the editor, Ctrl+F opens the panel; `WidgetIcons`
  answers `icons/whole-word.svg` from the installed set (the resolver); the toggle paints no fill quad at rest or after
  a click (both engines); its icon's colour, a sprite, is read on GPUI Fast alone with CN's `WidgetIcons` as the test
  app's asset source (a test window draws no upstream icon otherwise; if it cannot take one, the report says the
  colour is held by the claim gate alone). On GPUI Fast 0.1.23 a focus moved by Ctrl+F shows no focus ring (M7); the test asserts the ring per
  engine. *As built:* the icon's colour is held by the claim gate alone: a test window's asset source is `()`, which no
  setter replaces, so the served icon draws nothing there; `the_whole_word_icon_comes_from_the_installed_set` checks
  the path served from the installed set (Material). Ctrl+F moves the focus to the panel's query field, which
  upstream builds `focus_bordered(false)`, so it is marked on neither engine and cannot show GPUI Fast's missing ring;
  `ctrl_f_opens_the_editor_search_with_the_whole_word_toggle` asserts no mark there, not a ring per engine. Since G12
  (`cbdc449f7`) the build with the `widgets` feature opens the connector's own panel (`widgets::CodeEditor`), whose
  toggle is filled once a click turns it on; the test asserts no fill at rest for both panels, the unmarked field and
  no fill once on for component's, and a fill once on for the connector's.
- **The alerts' heading** on Feedback ("all 4 variants with icons") is true again once G17's `Message` draws the
  three icons Breeze has only in several colours, through G11's `WidgetIcons::icon` (rationale §1.6); U4 changes no icon. The alert with `on_close` stays component's `Alert`
  whatever G17 does with the page's other alerts, so that component's close button stays shown; the KDE
  specification's G17 says so.
- **Indent guides** (`GB100 input/base/element.rs:5073-5080`; the editor style takes `border` and `muted_foreground`
  from the theme, `GC100 input/input.rs:705-711`, both set by the connector): claims on the editor: the guides in
  `border` at 0.85, the guide of the block at the cursor in `muted_foreground` at 0.6. They are paths
  (`window.paint_path`), which `CN/src/widgets/scene_read.rs` does not read yet: it gains a paths reader on GPUI Fast.
  Test on GPUI Fast: with the cursor inside an indented block of the sample, both guides are in the scene in those
  colours; on the default engine, which gives a test no paths, the test asserts nothing of them and says so.
- **Keyboard focus rings of Rating, Accordion, Stepper** (`GC100 rating.rs:152-200`, `accordion.rs:311-367` with
  `styled.rs` `focus_ring_inside`, `stepper/trigger.rs:108-123`), and of `ColorSwatch` if it draws one
  (`GB100 color_picker.rs`, `ColorSwatch::track_focus`; the builder reads it first): Widget Info for each ring
  (Rating: a box shadow in `ring`, spread 2 px, the theme's radius; Accordion: a band inside the header, where the
  theme's `focus_ring` is on `FOCUS_RING_WIDTH` wide in `ring` at `FOCUS_RING_OPACITY` (0.5), where it is off 1 px in
  `ring`; Stepper: the outer ring). Tests: Accordion's band and Stepper's ring are quads, read on both engines; Rating's
  is a shadow, read on GPUI Fast alone; each: no ring after a click, the ring after Tab, in its colour. The docs of
  `focus_band` and `ring_colour` (`CN/src/colors.rs`) and of `FocusBand` (`CN/src/lib.rs`), where they list upstream's
  ring users, add these. *As built:* `ColorSwatch` draws no ring: an open `ColorPicker`'s swatches are Tab stops with no
  focus look, which the Widget Info states and the limits list (`57e7851ba`).
- **Done when:** the batch's tests on both engines; `check_widget_coverage.py`, `check_connector_parity.py`,
  `check_showcase_parity.py` over a fresh layout dump on the hidden display; the report lists the recorded parts of
  rationale M6 with their reasons for the backlog (D1 writes them). *As built:* `check_showcase_parity.py` over a fresh
  dump was left to the lanes' merge (the ledger, 15:54).

## Changes to the KDE lane's specification

Made in [todo_v0.8.3_kde-spec-gpui.md](todo_v0.8.3_kde-spec-gpui.md) together with this document (rationale M9):
its header names GPUI Kit 1.0.0 as what the units build on; G3's accessibility line; G6's 4741 and its tests; G12's
"Decided" and the dialog refinement's shadow; G13's text on component's toggle group; G18's fallback list per engine.

## Recorded, nothing to build

For the backlog through D1, each with its reason (rationale M6, M7): the ring missing after a Ctrl or Cmd shortcut on
GPUI Fast and its snapped corner radii, `[toolkit]`; the backlog entries `facts-backlog-and-versions.md` parts 2.1 and
2.4 list as changed by the move, which U1b's report carries to D1; white and black tags; the segmented toggle group's ring
layer; the hover popover's ring; `Settings::searchable(false)`; `Button::active`; disabled `Link` and `Slider`; `Kbd`'s
`fn`; `Avatar`; the charts' layout fixes; the dock; `gpui_kit::driver`. The `gpui_platform_web` copy as a `[toolkit]`
entry with its removal condition.

*As built:* the list went to the session's notes for the shared documents with U3 and U4's report; none of these
entries is in `docs/todo.md` at the heads checked, nor on the docs lane (`02889dc97`). At `496a39f72` they are, one
entry each, the `gpui_platform_web` copy as a `[toolkit]` entry with its removal condition (`453f0d70a`).

## Where each decision is built

| decision | unit |
|---|---|
| M1 target, floors | U1 |
| M2 the lock's patch | U1a; its removal in the close-out if upstream has released |
| M3 names | U1 |
| M4 minimum Rust | U1 (comments) |
| M4b packaging | U1a |
| M5 `WholeWord` | U0, U1; U4 shows the toggle |
| M6 parts | U3 (stated), U4 (shown), D1 (recorded) |
| M7 GPUI Fast | U1 (the gradient changes nothing) |
| M8 citations | U2 |
| M9 KDE units | the KDE spec's text (done with this document); built in G3, G6, G12, G13, G18 |
| M10 placement | the plan |

## As built: GPUI Kit 1.1.0

No unit of this document built it. On 2026-12-26 the session took GPUI Kit 1.1.0 into 0.8.3 (rationale M1's note), in
one round of the gpui lane, written by gpui writer 8 without a compile and built in the gpui rounds after it:

- **The floors and the lock** (`47bb69536`): as U1's *As built* note under "Manifests and lock" says; the README as
  U1's last item's note says; `.cargo/audit.toml`'s paths.
- **The overlays' layers** (`0ea73d3b5`): 1.1.0 paints a dialog of layer n at (n + 1) × 1000 + 10, so our menus,
  submenus, drop-down lists and the date field's calendar take `gpui_base::layer_priority(POPUP_PRIORITY)` and paint
  over the dialog they open in, and our toasts take `TOP_PRIORITY`, over every dialog; three tests.
- **A disabled striped table** (`e603a4523`, `a36f2cd00`): 1.1.0 no longer asks the delegate for the rows below its
  data and paints that room in the enabled stripe; in a disabled view `TableParts::header` paints it, and
  `TableParts::filler`, new in 0.8.3 and dead under 1.1.0, was removed.
- **Citations** (`830b10437`, `08774e479`): U2's note.
- **Behaviour** (`93d6aca85`, `39ea8b524`, `7b535562c`, `cc05440b1`): tests that Enter on a toggle in our Qt dialog
  accepts the dialog (K234), that Shift+F10 opens the selected table row's menu, that Ctrl+Insert, Shift+Insert and
  Shift+Delete copy, paste and cut (KQ-63.1), and that a closed expander item's content leaves the Tab order
  (KQ-63.7); 1.1.0's dialog Enter, which goes to the control a dialog focused first, tested and stated in the docs;
  gpui-component's own dock edge handle kept, since only it reports `DockToggleEvent`.
- **A multiple selection's rows** (`8ccad910c`): `ListRow` takes its selected neighbours; under a theme each selected
  row is drawn apart, as KDE draws them (KQ-63.2), joined only in gpui-component's own row.
- **Not in 0.8.3:** 1.1.0's new variants, neither themed nor shown (rationale M6's note; the maintainer's ruling of
  2026-12-27 puts them in 0.8.4); KDE's selection modes in tables, lists and trees and the tabs' drag (`[error 0.8.4]`
  entries); the minimum Rust measured again on 1.1.0's closure.
- **Not compatible with 1.0.0:** the trial on 1.0.0 (2026-12-27) did not build (rationale M1's note), so 0.8.3
  requires 1.1.0.
