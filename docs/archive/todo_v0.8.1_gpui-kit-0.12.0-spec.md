# v0.8.1 (GPUI Kit 0.12.0 & KDE Breeze polish): specification

- **Target release and branch:** `v0.8.1`, developed on `v0.8.1-rc1`, branched from `main`
  at or after `e8c07e7c4` (the `v0.8.0` tag). GPUI Kit goes from `0.10.0` to `0.12.0` in one
  step; `0.11.0` gets no release. Parts 1 to 4 cover GPUI Kit `0.12.0`; Part 7 covers the KDE
  Breeze polish items folded into `0.8.1`; Part 5 covers lint sweep, backlog, scripts, docs
  and release metadata for both; Part 6 covers stamps, visual assets and release gates.
- **Self-contained:** every requirement, contract, file target and gate needed to build is
  stated below. The builder reads neither rationale
  (`docs/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`, decisions D1 to D12;
  `docs/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`, decisions K1 to K17). This document
  replaces the 0.11.0 draft specification, which was never approved or committed.
- **Abbreviations:** `GC`, `GB`, `GP`, `GF` are the `src/` directories of
  `gpui-component 0.12.0`, `gpui-base 0.12.0`, `gpui-pre 0.3.15` and `gpui-fast 0.1.20` in
  Cargo's registry. `CN` is `connectors/native-theme-gpui`; `SC` is
  `CN/examples/showcase-gpui`. Upstream lines carry their crate version and were read at
  it on 2026-12-01; repository targets are named by path and symbol or quoted phrase.
- **Status:** written and checked on 2026-12-01: Parts 1 to 6 by two first-pass reviews and
  the batch's confirming check; then, with Part 7 added, a second check of the whole
  (three reviews, an independent re-measurement of every Breeze value, five trial
  measurements), and a third (two end-to-end reviews, four more measurements); their
  findings are applied. Approved by the maintainer on 2026-12-01. Built on 2026-12-01
  (`9d0430d9e`, R, then `394d5c6be` to `90c794351`) and checked again after the build on 2026-12-02: a
  statement the build found false is corrected in place, and what the build settled
  otherwise is marked *As built*.
- **What was measured:** a trial build on 2026-12-01 (the 0.12.0 rationale, §1.7) and
  offscreen probes of Breeze `6.8.3` on Qt `6.12.0` that day (§1.8 there). The records
  are outside the repository, in the maintainer's scratch-keep folder,
  `~/.claude/projects/<project>/scratch-keep/`:
  `todo_v0.8.1_gpui-kit-0.12.0-plan/` there is "the record folder" below (`trial-0.12.0/`,
  `facts/`, `kde-probe-2026-12-01/`, `refresh-2026-12-01/`).
  Where a section says "measured", it is those results; everything else is read from
  source and is confirmed by the section's own gate.

## Standing constraints

- **No runtime panics or `unsafe` outside tests:** no `unwrap`, `expect`, `panic!`,
  `unreachable!`, `unimplemented!`, `todo!`, slice indexing, unchecked arithmetic or
  `unsafe` in library or example non-test code. Failures in tests use `assert!`.
- **Three build forms:** every connector and showcase change compiles and, at the end of
  each Part, except as its Done-when allows, passes tests on the default core
  (`--features native,watch`), on GPUI Fast (`--features gpui-fast,native,watch
  --all-targets`) and with the library's least features (`--lib --no-default-features
  --features gpui-pre`); clippy (`-D warnings`) runs on all three.
- **Public surface & semver (`0.8.0 → 0.8.1`):**
  - `native-theme`: no public item changes. Part 7 changes what the `kde-breeze` preset
    states and nothing else. `native-theme`,
    `native-theme-build` and `native-theme-iced` stay on Rust `1.88.0`; `native-theme-egui`
    and `native-theme-egui-widgets` stay on Rust `1.95`; only `native-theme-gpui` moves,
    to Rust `1.100.0`.
  - Connectors: no new public function in `native-theme-gpui`, `native-theme-iced` or
    `native-theme-egui` (`scripts/check_connector_parity.py` needs no new exception). The
    only public additions on `native-theme-gpui` are the Cargo feature `gpui-pre` (§1.1) and
    what four existing builders return (Part 3). `0.12.0` adds no `ThemeColor`, `Theme`,
    `ScrollbarTheme` or `ResizableTheme` field and one public widget, `LiveRegion` (§4.3).
- **Clean-room KDE/Qt rules:** no LGPL source code is copied from Breeze, Qt or Plasma; all
  KDE arithmetic uses the existing clean-room kernels in `native-theme/src/platform/`. Every
  `platform-facts.md` citation in `native-theme/src/presets/kde.rs` uses the section form
  `platform-facts.md (§2.X)`, never a line number (`scripts/check_preset_citations.py`).
- **New Widget Info citations name their crate:** every upstream citation added to
  `SC/info/` names its crate (`gpui-component/…`, `gpui-base/…`) so
  `every_prose_citation_still_exists` cannot flag an ambiguous bare path.
- **A versioned citation is relabelled only after its line is re-read at the new version.**
  A citation that names an older version and is not gate-read stays as it is.
- **`docs/todo.md` closing format:** move closed entries verbatim into
  `docs/archive/todo_closed.md` with `- [x]` and a two-space-indented dated line
  `  *Closed <YYYY-MM-DD> in <sha>:* …` under `### Closed items from <heading>`.
- **Reading a painted colour in a test:** quads and underlines are read on both cores
  (`scene_quads`, `scene_underlines` of `CN/src/widgets/scene_read.rs`); shadows
  (`scene_shadows`) and glyph colours are read on GPUI Fast alone, the glyphs in
  `SC/tests.rs`, through `scene_glyphs` and the `PaintedGlyphs` text system, as
  `the_select_draws_its_match_in_the_highlight_colour` does: a test that asserts a text's
  colour is `#[cfg(feature = "gpui-fast")]`. The widget tests have no glyph reader.
- **A decision this document does not make is not the builder's:** stop and report.

---

## Part 1 — The move to a green tree

### 1.0 The dependency refresh (before everything else; the code unchanged)

A full `cargo update` on `main`'s manifests, GPUI Kit still `0.10.0`. Measured on
2026-12-01 (`refresh-2026-12-01/` in the record folder): it moves 174 packages, patch
releases; no GPUI Kit, gpui-pre, iced or egui release among them (GPUI Fast moves
`0.1.16 → 0.1.17`, `iced_winit` `0.14.0 → 0.14.1`, `wgpu-core`, `wgpu-hal`, `wgpu-types` and `naga` a patch
release each); `cargo audit` passes; the whole workspace checks clean
with every target; the `1.88` checks and the egui connectors on `1.95` pass.

- **Commands:** `cargo update`, then `cargo update -p gpui-fast-macros --precise 0.1.19`.
  The hold is needed: the update takes `gpui-fast-macros 0.1.20`, which `gpui-fast
  0.1.17` accepts; `0.1.20` uses `str::trim_prefix` (Rust `1.100`) and declares no
  `rust-version`; with it the gpui connector's GPUI Fast form fails on its minimum, Rust
  `1.95.0` (measured), and at `0.1.19`, the version the compatibility stamp verified, it
  passes. §1.1 lifts the hold when the GPUI family and the minimum Rust move.
- **Read what moved** against `refresh-2026-12-01/cargo-update.txt`; a crate that has
  moved further since is noted in the report.
- **The step cache's reviewed build code (`scripts/check_release.sh`,
  `CACHE_REVIEWED_REGISTRY_CODE`):** the list names, by version, each registry package
  with a build script or a procedural macro in the cached steps' reach; a version the
  lock moved is refused until it is reviewed, and the gate prints the names (on
  2026-12-01 ten: `libc 0.2.191`, `crc32fast 1.5.6`, `serde_json 1.0.154`, `ahash 0.8.15`,
  `zerocopy 0.8.66`, `thiserror 2.0.21`, `async-recursion 1.2.0`, `zvariant_derive 5.15.1`,
  `bytemuck_derive 1.12.1`, `thiserror-impl 2.0.21`). Each is reviewed as the comment above the list says (the
  programs its build code runs, the files and variables it reads, against the version
  listed before) and the list follows. The same holds for §1.1's lock step.
- **`cargo audit`** passes; an advisory it did not report before follows
  `.cargo/audit.toml`'s own rule.

**Done when:** `scripts/check_release.sh --commit` is green on the refreshed lock, and the
GPUI Fast test leg with it; the step cache keys every crate set it keyed before.

### 1.1 Manifests, the engine feature and the lockfile

GPUI Kit `0.12.0` makes the engine a feature: `gpui-pre` is a default feature of
`gpui-kit`, `gpui-base`, `gpui-component` and `gpui-kit-assets`, their `gpui` dependency is
optional, `gpui-base` refuses to compile with neither engine (`GB/lib.rs:7-10`), and with
both on GPUI Fast is the engine (`gpui-kit 0.12.0 src/lib.rs:100-103`). The connector
mirrors it, so an application on GPUI Fast can build without upstream GPUI.

- **`CN/Cargo.toml`, `[features]`:**
  - `default = ["gpui-pre", "widgets", "material-icons", "lucide-icons", "system-icons",
    "svg-rasterize", "system-fonts"]`
  - `gpui-pre = ["dep:gpui", "gpui-kit/gpui-pre", "gpui-component/gpui-pre"]`, with a
    comment: the default engine, upstream GPUI through the `gpui-pre` crates; turn the
    default features off and enable `gpui-fast` to build without it; with both on, GPUI
    Fast is the engine (the line above).
  - `gpui-fast = ["gpui-kit/gpui-fast", "gpui-component/gpui-fast"]` unchanged; its comment
    no longer says "instead of gpui-pre" without the condition: it builds on GPUI Fast, and
    without upstream GPUI where `gpui-pre` is off.
- **`[dependencies]`:**
  - `gpui = { package = "gpui-pre", version = "0.3.15", optional = true }`
  - `gpui-component = { version = "0.12.0", default-features = false }`
  - `gpui-base = { version = "0.12.0", default-features = false }`
  - `gpui-kit = { version = "0.12.0", default-features = false }` (no `x11` and no
    `web-threads` feature on the connector: an application's own `gpui-kit` dependency
    decides both)
  - `image = { version = "0.25.10", default-features = false }` stays (both cores ask for
    `image 0.25.1`).
- **`[dev-dependencies]`:** `gpui-kit = { version = "0.12.0", features =
  ["tree-sitter-rust", "test-support"] }`, with its default features, so the showcase and
  every test build keep both `x11` and the `gpui-pre` engine.
- **`[package.metadata.docs.rs]`:** `features` gains `"gpui-pre"`; its comment says the page
  documents the crate on its default engine and lists every feature but `gpui-fast`.
- **`CN/src/compat.rs`:** no test changes: the docs.rs test compares the list with
  `[features]` less `default` and `gpui-fast`, so it passes once `gpui-pre` is in both.
  Only the doc comment of `dependency_on` moves its two examples to `0.12.0` / `0.3.15`.
- **Comments in `CN/Cargo.toml`:** correct the ones the upgrade makes false (the `gpui`
  dependency's "`gpui-component 0.10.0` pins `=0.3.12`" and "this dependency stays for the
  doctests": no doctest names `gpui`; the reason that remains is that it states the
  `gpui-pre` floor the README and `compat.rs` hold, and it is on only with the `gpui-pre`
  feature; the `gpui-component` comment's "the code and
  tests are of 0.10.0"; the `gpui-kit` comment, which now says the engine comes from the
  two features; the `image` comment's versions). The `rust-version` note is §1.2's.
- **`Cargo.lock`:** `cargo update -p gpui-kit -p gpui-component -p gpui-base -p gpui-pre`.
  Measured: it resolves first time; inside the GPUI closure it adds
  `gpui-fast-scheduler 0.1.20`, outside it `base64 0.23.1`, `fontdb 0.24.0`, `notify
  9.0.0`, `xxhash-rust 0.8.21` and the `jiff 1.0` crates; it removes `imagesize 0.14.0`, and moves `notify-types` to
  `2.3.1` and `resvg`/`usvg` to `0.49.0`. That was measured on `e8c07e7c4`'s lock;
  the branch's lock has had a full `cargo update` since (the plan's unit R), so some of
  these crates are there already, and `gpui-fast-macros`, held at `0.1.19` by R, moves to
  `0.1.20` with its family here. Verify from this update's own output that nothing
  outside the GPUI closure moves but what the list names, and that `cargo tree -d -p
  native-theme-egui` changes in nothing but `notify-types` (`2.3.1`, which the egui tree
  shares through `native-theme`'s `notify`). The lock holds exactly
  `0.12.0` / `0.3.15` / `0.1.20` for every crate of the GPUI family, the versions every
  line of this document was read at: where the update takes a newer patch of one, set it
  back with `cargo update -p <crate> --precise <version>`. Newer patches are Part 6's.
  `cargo audit` runs on the new lock: an advisory it did not report before follows
  `.cargo/audit.toml`'s own rule (fix it, or an entry with its reason), in this Part.
- **Measured forms** (the manifest above): the library checks clean with the default
  features, with `--no-default-features --features gpui-pre`, with `--no-default-features
  --features gpui-fast` alone and with every other feature beside it; with no engine it
  fails in `gpui-kit-assets` (E0432) before the connector is compiled, so the connector
  adds no `compile_error!` of its own.
- **Measured (2026-12-01):** an application that takes the connector with
  `default-features = false` and names no engine on it still builds where its own
  `gpui-kit` dependency turns one on with gpui-kit's `component` feature, as gpui-kit's
  defaults do: gpui-kit then gives gpui-base and gpui-component their engine. `cargo
  check -p native-theme-gpui --all-targets --no-default-features`, which stands for such
  an application (the dev-dependency on gpui-kit keeps its defaults), passes. So the
  breaking case is narrow: the connector's defaults off and no engine from the
  application's own gpui-kit. And a build without upstream GPUI needs the defaults off on
  both, since gpui-kit's own defaults hold `gpui-pre`. Also measured: with the old
  `A11yDisabled` impl in place (§1.5) the default core fails with E0119 on `0.12.0`, and
  `cargo audit` passes on the new lock.

### 1.2 Minimum Rust `1.100.0`

Both cores use `std::mem::DropGuard` (`gpui-pre 0.3.15 src/app.rs:7, :3794, :3802`;
`gpui-fast 0.1.20 src/app.rs:8, :3809, :3817`) and `str::trim_prefix`
(`gpui-pre-macros 0.3.15 src/derive_inspector_reflection.rs:169`, the same line in
`gpui-fast-macros 0.1.20`), both stable since Rust `1.100.0` (the standard library's
documentation; `trim_prefix` also measured, E0658 on `1.99.0`). Measured: `cargo +1.95.0
check -p native-theme-gpui --locked` fails on both cores and `cargo +1.99.0 check` on the
default core (E0658, `trim_prefix_suffix`); stable `1.100.1` builds.

- **Measure first**, after §1.1 and §1.5's deletion (without it the default core fails
  with E0119 on every toolchain) and before `rust-version` changes (afterwards Cargo
  refuses the connector itself on an older toolchain without compiling anything): `cargo
  +1.100.0 check` passes in the three forms of the `msrv` job below, and `cargo +1.99.0
  check -p native-theme-gpui --locked` fails as measured. Rust `1.99.0` is installed;
  `1.100.0` is installed by the orchestrator before the unit starts. If `1.100.0` fails
  or `1.99.0` passes, stop and report.
- **`CN/Cargo.toml`:** `rust-version = "1.100.0"`; rewrite the note above it as the new
  measurement: the date, the `0.12.0` closure, `1.100.0` builds, and the error `1.99.0`
  reports, with its line (the build stops at the first crate that fails:
  `gpui-pre-macros`, on `str::trim_prefix`).
- **`.github/workflows/ci.yml`, job `msrv`:** three toolchains. After the two `1.88.0`
  steps (§1.3) and the egui step on `1.95.0`, a third `dtolnay/rust-toolchain@1.100.0`
  step precedes the three `native-theme-gpui` checks, which keep their arguments. The
  comment at the job says which crates each toolchain is the `rust-version` of.
- **`scripts/msrv_checks.sh`:** a third toolchain, `GPUI_TOOLCHAIN`, read from
  `CN/Cargo.toml`'s `rust-version`; checks 4 to 6 run on it, check 3 stays on the
  connectors' toolchain read from the job. `msrv_ci_check` accepts the job's new shape and
  fails where the job's third toolchain is not `CN/Cargo.toml`'s `rust-version`. The
  header comment and the six descriptions follow.
- **Statements:** `CN/README.md` (*Compatibility*: `rust-version 1.100.0`), the root
  `README.md` (the connector table's gpui row), `CONTRIBUTING.md` (the gpui connector needs
  `1.100.0`, so `cargo test --workspace` needs `1.100.0` or newer; the egui crates still
  need `1.95`). Every description of the `msrv` job as two toolchains ("the workspace's
  `rust-version` and the connectors' toolchain") says three: `CONTRIBUTING.md`'s gate
  description, `scripts/README.md`'s sections on `check_release.sh` and `msrv_checks.sh`,
  and the comments in `scripts/check_release.sh` at its MSRV section and its `--commit`
  description. `native-theme`, `native-theme-build`, `native-theme-iced` and the egui
  connectors keep their `rust-version`. The literal `1.95.0` in the three connectors'
  `compat.rs` test fixtures is synthetic and stays.

### 1.3 The `1.88` checks and `notify-types`

`gpui-component 0.12.0` requires `notify 9.0.0`, which requires `notify-types ^2.3.1`
(`rust-version = "1.91"`); `native-theme`'s `watch` feature takes `notify 8.2`, which
requires `notify-types ^2.0.0`; one lock holds one. Measured: the job's first `1.88.0`
check (the workspace but the gpui and egui crates, all features) is refused for
`notify-types@2.3.1` alone, and so is `-p native-theme --all-features`; with
`--ignore-rust-version` and `-D warnings` `native-theme` compiles on `1.88.0` with every
feature. The job's second check, `-p native-theme --locked` with the default features,
does not build `notify` (it is behind `watch`): measured, Cargo does not refuse it and it
passes on `1.88.0`. It stays a plain `cargo check`. An application
without the gpui connector resolves `notify-types 2.2.0` (`rust-version = "1.88"`), so
`native-theme`'s `rust-version` stays.

- **New `scripts/check_msrv_floor.sh`:**
  - `check_msrv_floor.sh [+<toolchain>] <cargo check arguments…>` and
    `check_msrv_floor.sh --self-test`.
  - It holds a list of excepted packages, each with its reason; the list is
    `notify-types`: "forced to `2.3.x` in the workspace's lock by `gpui-component`'s
    `notify 9`; `native-theme`'s `notify 8.2` accepts `2.2.0` (`rust-version` 1.88),
    which Cargo's version-aware resolver takes on Rust 1.88 and which an application on
    the older resolver pins".
  - Step 1: `cargo [+toolchain] check <arguments>` as given. Exit 0: the script fails if
    the list is not empty, naming each entry as stale; with an empty list it passes.
  - Step 1 refused. Cargo's text, as measured:
    ```
    error: rustc 1.88.0 is not supported by the following package:
      notify-types@2.3.1 requires rustc 1.91
    Either upgrade rustc or select compatible dependency versions with
    `cargo update <name>@<current-ver> --precise <compatible-ver>`
    where `<compatible-ver>` is the latest version supporting rustc 1.88.0
    ```
    (`package` or `packages`; one line of the form `  <name>@<version> requires rustc
    <version>` per package.) the refused names must be exactly the listed ones; an unlisted
    name fails, a listed name Cargo did not refuse fails as stale. Any other failure of
    step 1 is passed through with Cargo's output.
  - Step 2, only after an exact match: the same command with `--ignore-rust-version`; the
    script exits with its status and, on success, prints each exception it applied.
  - The script sets `CARGO_TERM_COLOR=never` for its Cargo runs: CI forces colour, and
    the parsing reads Cargo's lines from their first character (as
    `scripts/check_features.sh` does for the same reason).
  - `--self-test` runs the parsing on canned Cargo outputs: the measured refusal (one
    package; its text is in the trial's record), a two-package refusal, an unrelated
    compile error, and an empty output.
  - The script reports which step failed.
- **`.github/workflows/ci.yml`, job `msrv`:** the first step on `1.88.0` becomes `bash
  scripts/check_msrv_floor.sh` with the same arguments; the second stays as it is. The
  `parity` job, which runs the other scripts' self-tests, gains a step `bash
  scripts/check_msrv_floor.sh --self-test`.
- **`scripts/msrv_checks.sh`:** check 1 runs through the script (`+<toolchain>` and the
  `--target-dir` argument as today); the script is an input of its `--quick` key;
  `msrv_ci_check` accepts the first step's new form. The function `msrv_checks` runs
  `check_msrv_floor.sh --self-test` first, in every mode that runs the section (also
  where `--quick` skips check 1 as unchanged).
- **`scripts/README.md`:** an entry for the script.

### 1.4 The engine in scripts and CI

- **`scripts/check_features.sh`:** `native-theme-gpui` gets an engine notion beside
  `backend_switches`, which stays `gpui-fast` (putting `gpui-pre` there would take it out
  of the "all features but" run and leave that run without an engine). Every combination
  of that crate names an engine: "no default features" is `--no-default-features --features gpui-pre`;
  "feature F alone" is `--no-default-features --features gpui-pre,F` for every other
  feature; `gpui-fast` alone is `--no-default-features --features gpui-fast`; "all
  features but gpui-fast" stays, and "all features but gpui-pre" is added, the form a
  GPUI Fast application builds. One more combination, for §5.6's claim that an
  application's own switch still works: `--features gpui-kit/gpui-fast,gpui-kit/component`
  with the connector's defaults. And one check for the GPUI Fast-only form: `cargo tree
  -p native-theme-gpui --no-default-features --features gpui-fast -e normal --prefix none`
  with `--target x86_64-unknown-linux-gnu --target x86_64-apple-darwin --target
  aarch64-apple-darwin --target x86_64-pc-windows-msvc` lists none of `gpui-pre`,
  `gpui-pre-platform`, `gpui-pre-linux`, `gpui-pre-macos`, `gpui-pre-windows`,
  `gpui-pre-wgpu`, `gpui-pre-scheduler` (the helper crates `gpui-pre-collections`,
  `-util`, `-sum-tree` and the like stay: GPUI Fast depends on them). Measured on
  2026-12-01: none with the four `--target` flags together, none on each of the four, nor
  on `wasm32-unknown-unknown`,
  `aarch64-apple-ios` and `aarch64-linux-android` taken one at a time. `--target all` is
  not the check: it joins every target's conditions and shows `gpui-pre` through
  `gpui-fast-platform`'s iOS dependency `gpui-pre-ios`, a path the connector's tree has
  on no single target (gpui-kit takes `gpui-fast-platform` only off iOS and Android). An
  iOS application that brings GPUI Fast's platform crate itself still builds `gpui-pre`
  through it, so §5.5 and §5.6 make the claim for Linux, macOS and Windows. The header comment says so, and so do `scripts/README.md`'s section on the
  script and `CONTRIBUTING.md`'s sentence on the feature combinations.
- **Every `--no-default-features` invocation of `native-theme-gpui`** gains `--features
  gpui-pre`: `.github/workflows/ci.yml` (the gpui connector's clippy step and its "no
  features" test step), `.github/workflows/dependency-canary.yml` (its test step) and
  `scripts/check_release.sh` (the clippy and the test step, with their descriptions and
  the step-cache label). `scripts/update_compatibility.sh` has none. Confirm the list with
  `grep -rn -- '--no-default-features'` over `scripts` and `.github`; the iced, egui and
  `native-theme` invocations do not change.

### 1.5 `A11yDisabled`

- **`CN/src/widgets/mod.rs`:**
  - Delete `#[cfg(not(feature = "gpui-fast"))] impl<E: Element> IntoElement for
    A11yDisabled<E>`: both cores provide `impl<T: Element> IntoElement for T`
    (`GP/element.rs:145`, `GF/element.rs:146`). No non-test `#[cfg(...gpui-fast...)]`
    remains in `CN/src/`.
  - Rewrite `A11yDisabled`'s doc comment concisely (no padding to keep line numbers): it
    is the connector's own wrapper because gpui-base's is not offered as public API: at
    `0.12.0` `A11yDisabled` and `A11yDisabledExt` are `pub` in a private module
    (`gpui-base 0.12.0 src/a11y_disabled.rs:13, :28`), the trait is re-exported hidden
    under "not a public API" (`src/lib.rs:124-127`), the struct is not exported and its
    constructor is `pub(crate)` (`src/a11y_disabled.rs:19`). Remove the sentence about
    gpui-base gating an `IntoElement` impl (false since `0.11.0`). The connector keeps its
    copy.
- **Re-point the references to `RingHomes::GLOBAL`'s stroke lines in
  `CN/src/widgets/mod.rs`** (today `:506`, `:507`; moved by the deletion and the rewrite):
  the two `stated_claim` citations in `SC/info/inputs.rs`, the two in `SC/info/layout.rs`
  (`tab_bar_ring`), and `SC/tests.rs` `ring_findings`' expected literal with the doc
  comment above it.

### 1.6 The widget coverage gate (`scripts/check_widget_coverage.py`)

- Extend `RENDER_IMPL` from `(?:RenderOnce|IntoElement)` to
  `(?:RenderOnce|IntoElement|Element)`; update the script's docstring, the `rendered()`
  and `gpui_widgets()` docstrings and `--self-test` (a case for an `Element`-only public
  struct with no `impl IntoElement`). Relabel the docstring's `gpui-component-macros
  0.10.0, derive_into_plot.rs:20` to `0.12.0` after re-reading the line (the macros' `src/`
  is identical); the self-test's `gpui-base 0.10.0 plot/element.rs:50` stays.
- **Verification (computed with the script's own functions on the registry sources):**
  the rule discovers **160** `gpui-component` widgets and 9 `gpui-base` re-exports
  (`GridLayout`, `PlotAppearScope`, `PlotElement`, `ResizablePanel`, `ResizablePanelGroup`,
  `ResizeHandle`, `ScrollableMask`, `Scrollbar`, `VirtualList`), the 159 + 9 of `0.10.0`
  and `LiveRegion`. `--self-test` passes; the full run reports no stale exception and
  exactly one missing widget, `LiveRegion`, until §4.3 shows it.

### 1.7 `widgets::TabBar` pointer focus and the zero-size focus probe

`gpui-base 0.12.0` (`GB/tabs.rs:196-207`, byte-identical to `0.11.0`) focuses an enabled
`Tab` on left mouse down (`window.focus(handle, cx)` and `window.prevent_default()`,
unless the default was already prevented, `:200`). `widgets::TabBar` follows it.

- **`CN/src/widgets/tab_bar.rs`:**
  - Keep the `MouseButton::Right` and `MouseButton::Middle` `window.prevent_default()`
    guards; update their comment (the `gpui-base 0.10.0 src/tabs.rs:194` reason becomes
    `gpui-base 0.12.0 src/tabs.rs:196-207`: a left press focuses the tab, right and
    middle presses move no focus).
  - Change each tab's focus-probe child from
    `.size(px(1.)).track_focus(probe).on_any_mouse_down(...)` to
    `.size(px(0.)).track_focus(probe)` and remove the listener. Prepaint registers the
    probe's focus handle whatever its size (`GP/elements/div.rs:2417-2418`,
    `GF/elements/div.rs:2446`), and a zero-size hitbox never contains the pointer
    (`Bounds::contains`, `GP/geometry.rs:1500-1505`, the same lines in `GF`), so a press
    at the tab's top-left corner reaches the tab and focuses it. Rewrite the probe's
    comment, which describes the removed listener.
  - Update `TabBar`'s struct doc: a left click on an enabled tab activates and focuses
    it; right and middle presses move no focus; under `FocusTrigger::KeyboardOnly`
    (kde-breeze, windows-11, material-3) and an unstated trigger (adwaita, the macOS
    presets, resolved through `OwnTrigger::KeyboardOnly`) a click draws no focus ring and
    clears a keyboard ring on another tab; under `FocusTrigger::Always` (ios) a click
    focuses and rings the tab; the arrow keys, Home and End move focus from the focused
    tab and draw the ring.
  - Update `TabBar::track_scroll`'s doc: remove "the handler still sees the old offset
    and the tab's old bounds"; a press focuses the tab, so the focus-follow reveal
    scrolls the strip before `on_click` runs (and on a click with no `on_click`), while a
    reveal the handler asks for itself still replaces the bar's.
- **`CN/src/widgets/tests.rs`**, the four affected tests and the ring tests:
  1. `a_click_keeps_the_focus_and_the_keys_move_it` (renamed to its new contract, for
     example `a_click_focuses_the_tab_and_the_keys_move_it`): keep, before the first
     click, `focus_next` from nothing focused asserting `focused_tab == Some(2)`; then a
     click on `tab1` activates and focuses it, the arrow keys, Home and End move focus
     from there, and a click on `tab1` while `tab0` is focused moves focus to `tab1`.
     Rewrite its doc.
  2. `the_keyboard_focused_tab_draws_the_ring_inside` (`gpui-fast` only): after a
     keyboard focus on `tab1` (ring on `tab1`) a click on `tab2` under KDE Breeze moves
     focus to `tab2` and no ring is painted over the bar (`painted.is_empty()`). Also
     assert, in `a_tab_focused_without_a_key_draws_no_ring_where_the_theme_says_keyboard_only`
     or a test of its own, that under `FocusTrigger::Always` a click draws the ring.
  3. `a_press_on_a_tabs_scroll_probe_moves_no_focus` (doc and name updated): at the tab's
     top-left padding corner (`border_width + 0.5`), the Right and Middle presses first,
     asserting they activate nothing and move no focus; then a Left click there activates
     and focuses `tab1`.
  4. `a_click_asks_for_the_reveal_before_the_handler`: the press focuses the half-hidden
     tab, so the reveal scrolls the strip before the handler runs; assert `seen.get() ==
     Some(bar.right() - tab.right())` (the reveal as
     `a_tracked_tab_bar_scrolls_its_handle_on_a_click_only` asserts it) and that the
     handler's own `h.scroll_to_item(0)` still replaces it (`handle.offset().x ==
     px(0.)`). Rewrite its doc.
  5. Confirm `a_focused_tab_draws_the_second_ring_inward_from_the_first`,
     `the_strip_scrolls_the_focused_tab_into_view`,
     `focusing_an_element_round_the_bar_keeps_the_strip_where_it_is`,
     `a_right_or_a_middle_press_moves_no_focus` and the three `gpui-fast` ring tests
     (`the_keyboard_focused_tab_draws_the_ring_inside`,
     `a_tab_focused_without_a_key_draws_no_ring_where_the_theme_says_keyboard_only`,
     `a_tab_ring_with_no_trigger_stated_rings_a_keyboard_focus_only`) pass with the
     `px(0.)` probe. On `gpui-fast 0.1.20` a focus handle registered twice in one frame is
     one tab stop at its last registration (`gpui-fast 0.1.20 src/fast/tab_stop.rs:118-124`):
     a ring or tab-order test that fails only on GPUI Fast is read against that change
     first.

### 1.8 Split-quad scene reconstruction (`CN/src/widgets/scene_read.rs` and the tests)

Since `gpui-pre 0.3.14` and `gpui-fast 0.1.19`, `Window::insert_quad` records a quad with a
border or a corner radius as an optional interior piece (`corner_radii = 0`, `border_widths
= 0`, mask cut to the interior) and up to four strips; empty pieces are dropped
(`Scene::try_insert_primitive`, `GP/scene.rs:225-229`). At `0.3.15` / `0.1.20` the code is
unchanged: `paint_quad` `GP/window.rs:5140`, `insert_quad` `:5159-5247`; `GF/window.rs:5200`
and `:5219-5311`, which also snaps the interior with `snap_inside` (`:5247`;
`GF/fast/layers/paint.rs:686`); `GF/fast/scene.rs:564-612`.

- **Rebuild split quads inside `CN/src/widgets/scene_read.rs`** (shared by `#[path]` with
  `CN/src/widgets/tests.rs` and `SC/tests.rs`):
  - Add `rebuild_quads(&[gpui::Quad]) -> Vec<gpui::Quad>`, backed by a checked helper that
    returns each rebuilt quad with a `clipped_plain_border: bool` flag, so unit tests can
    assert the detection without `scene_quads` failing on an unrelated clipped widget of
    a scrolled page.
  - `scene_quads(window)` calls `rebuild_quads`: on `window.painted_quads()` for
    `gpui-pre` (paint order kept) and per clip group's `scene.quads` inside
    `for_each_clip_group_scene` for `gpui-fast` (pieces of different clip groups never
    merge). The rebuild is thus the default for every reader of both test modules. Reason:
    on raw pieces a plain border is recorded as fills with `border_widths` 0, so absence
    assertions (`edges_inside(..) == 0` in `a_hovered_drop_down_takes_the_hover_border`,
    `painted_edges(..).is_empty()` in `a_hovered_drop_down_stroked_as_none_draws_no_edge`)
    and the `gpui-fast`-only readers (`painted_bands`) would pass vacuously.
  - Add a raw reader, `scene_quad_pieces(window)` (the same walk without the rebuild), for
    the helper's own tests and any reader that needs pieces. The file is included by
    `#[path]` in two test modules, so a helper one of them does not use carries the
    `#[allow(dead_code, reason = …)]` the file already uses.
  - `gpui-fast` shrinks the interior to a grid of 1/256 device pixel before splitting, so
    its strips can be thicker than the border by less than one grid step per side; the
    rebuild accepts that. Criterion: the helper's tests pass on both cores.
  - **Grouping invariants** (mirroring `GP/window.rs:5159-5247`, `GF/window.rs:5219-5311`):
    1. Pieces of one paint share `bounds`, `border_color` and `border_style`, need not be
       adjacent in `painted_quads()`, and have pairwise interior-disjoint clipped masks
       (`piece.bounds.intersect(&piece.content_mask.bounds)`). Disjointness, not mere
       inequality, keeps an unsplit full-bounds quad apart from a split one at the same
       bounds, and two identical paints apart (the slider's box and disc in
       `a_band_without_a_colour_takes_the_thumbs_hover`).
    2. **Non-plain split quad** (`corner_radii != 0`, a dashed border, or a translucent
       border over a fill): every strip carries the original `corner_radii`,
       `border_widths` and `background`; the interior piece has `corner_radii = 0`,
       `border_widths = 0` and the same `background`. Grouping requires the same
       `background` on every piece; the rebuilt quad takes radii and widths from a strip.
    3. **Plain border split quad** (`corner_radii == 0`, `BorderStyle::Solid`, a border
       colour that is not transparent, and no fill or an opaque border colour): up to four
       strips are fills with `background == Background::Solid(border_color)`,
       `border_widths = 0`, `corner_radii = 0`, each clipped mask smaller than `bounds`
       and touching an outer edge of it; an optional interior fill shares `bounds`,
       `border_color` and `border_style`, has its own `background` and a mask disjoint
       from the strips. Classify the strips by the interior piece where there is one,
       else by their geometry against `bounds` (`GP/window.rs:5216-5237`: top and bottom
       span the full width when unclipped; left and right lie between them), and read
       each border width from its strip's thickness. Where an enclosing `content_mask`
       cuts a strip so that its width is ambiguous, set `clipped_plain_border = true`:
       the group is still rebuilt into one quad, each border width the visible thickness
       of its strip (0 for a strip cut away), and the flag says the widths are lower
       bounds. Where the interior is empty (`GP/window.rs:5200-5203`) upstream
       records one solid fill in `border_color`, indistinguishable from an unsplit
       rectangle: leave it unsplit.
    4. **Rebuilt `content_mask`:** the bounding box of the grouped pieces' masks (the
       quad's visible part).
    5. **Order:** a rebuilt quad takes its last piece's position and the greatest `order`
       of its pieces; readers pick by `(order, idx)` within one scene. A reader does not
       rely on `q.order` alone to tell overlapping quads apart: overlapping quads can
       share an order (`BoundsTree::insert`, `GP/bounds_tree.rs:202-234`;
       `PrimitiveKind::max_shared_kind`, `GP/scene.rs:475-482`), and ties keep insertion
       order.
  - **Tests of the helper** in `CN/src/widgets/tests.rs`, reading the window through
    `scene_quad_pieces`, on both cores: an unsplit rectangle; a rounded fill with no
    border; a rounded fill with a border; a plain border with a fill; a plain border with
    no fill; plain borders on one, two and three sides; a clipped plain border asserting
    `clipped_plain_border`; two stacked quads at the same `bounds` with different fills;
    two identical paints at the same `bounds`; a square solid translucent border over a
    fill (non-plain, radii 0); a rounded border with no fill (strips only); a non-plain
    quad with an empty interior (recorded whole).
  - Correct the docs of `SC/tests.rs`'s `painted_edges` and `last_edge_inside`, which say
    a box with a border and no fill is painted as four quads over its whole bounds.
- **The 14 scene-reading tests that fail on split quads pass through the rebuilt quads**
  (measured failing at `0.12.0` as at `0.11.0`; 13 through `scene_quads(window)`, and
  `the_flares_are_painted_after_every_tab` moved from raw `window.painted_quads()` to
  `scene_quads(window)`):
  - `CN/src/widgets/tests.rs`: `the_selected_tab_curves_out_at_its_feet`,
    `the_flares_outlast_a_frame_with_nothing_changed`,
    `a_bottom_indicator_reaches_the_bottom_of_a_tab_that_curves_out`,
    `the_flares_are_painted_after_every_tab`,
    `at_a_fractional_scale_no_seam_opens_between_fill_and_outline`,
    `a_band_without_a_colour_takes_the_thumbs_hover`,
    `an_indeterminate_checkbox_draws_the_checked_box_and_a_dash`.
  - `SC/tests.rs`: `a_hovered_table_row_takes_the_hover_border`,
    `no_row_is_outlined_where_the_hover_stroke_is_0_wide_or_none`,
    `the_row_fills_are_rounded_where_they_meet_the_frame`,
    `the_tables_header_sections_take_the_hovered_and_pressed_fills`,
    `the_area_charts_hover_marks_are_its_line_colour`,
    `the_radar_charts_hover_dots_are_its_series_colours`,
    `adwaitas_segmented_control_and_expander_are_drawn_as_stated`.
  - `the_row_fills_are_rounded_where_they_meet_the_frame` and
    `the_tables_header_sections_take_the_hovered_and_pressed_fills` read the Data page's
    bordered table, whose header parts at the top corners are rounded at `radius` less
    1 px since `0.12.0` (`GC/table/state.rs:2093-2097`), and whose body cells one element
    per row lays out (`:191-302`); the chart tests read `0.12.0`'s charts, of which the
    candlestick's candles are painted in one layer. These tests stopped at the split
    quads in the trial, so `0.12.0`'s changes behind them are unmeasured: where one still
    fails with rebuilt quads, read the failure against these changes before the helper.
- **Make tie-breaking explicit at the three `max_by_key(|q| q.order)` border readers of
  `SC/tests.rs`** (`a_hovered_checkbox_takes_the_hover_border`'s `edge_of`,
  `last_edge_inside`, and the tree row's `outlined` reader): select by `(q.order, idx)`.
- *As built:* `rebuild_quads_checked`' doc lists the rebuild's limits, which invariants 1
  and 3 above do not state. Two paints at one bounds, in one border colour and style,
  whose pieces fit together as one quad are read as one: disjointness does not separate
  them, and paint order does not either (on GPUI Fast one hover halo's five pieces carried
  orders 6, 6, 7, 7, 7, so grouping by order split a real quad). A fill equal to its
  opaque border colour with fewer than four sides is read with its interior as a strip.
  Where a mask leaves so little that two strips claim one side, the group stays as its
  recorded pieces, not one quad (against invariant 3's "still rebuilt"). No widget the
  tests read hits them. A plain-border strip cut by a mask inside its thickness reads as
  a strip, not as the interior; tests
  `a_plain_border_a_mask_cuts_inside_its_strips_keeps_its_sides` and
  `a_plain_border_at_a_fractional_scale_is_rebuilt_to_its_width` were added.

### 1.9 `gpui::Shadow` in the `gpui-fast` tests

Since `gpui-pre 0.3.14` / `gpui-fast 0.1.19`, `gpui::Shadow`'s `element_bounds` and
`element_corner_radii` are `shape_bounds` and `shape_corner_radii`, `inset` is a
`PaddedBool32`, and the fields changed meaning (`paint_drop_shadows` `GP/window.rs:5007-5042`,
`paint_inset_shadows` `:5047-5087`; `GF/window.rs:5067-5147`; unchanged at `0.3.15` /
`0.1.20`). Measured: 10 errors in `gpui-fast`-only test code (9 in
`CN/src/widgets/tests.rs`, 1 in `SC/tests.rs`).

- **Inset shadows:** the element's bounds are `s.bounds` (was `s.element_bounds`), its
  radii `s.corner_radii`; the hole is `s.shape_bounds` (was `s.bounds`) with
  `s.shape_corner_radii`; the flag is `s.inset.as_bool()` (was `s.inset == 1`).
- **Drop shadows:** the element's bounds are no longer stored; `s.shape_bounds` is
  `cover_bounds((element_bounds + shadow.offset).dilate(shadow.spread_radius))`;
  `s.bounds` is `s.shape_bounds.dilate(blur_radius * 3.)`; `s.inset.as_bool()` is false.

Adapt every site by meaning, not by name:

- **`CN/src/widgets/tests.rs`** (the TabBar's inset focus-ring shadows):
  - `shadows_over`: filter on `s.bounds.intersects(&bar)` alone, with no inset condition
    (the ring is the only shadow its callers' windows paint, and an inset filter would
    let the absence assertions pass on a ring drawn as a drop shadow).
  - `the_keyboard_focused_tab_draws_the_ring_inside`: `assert!(ring.inset.as_bool())`;
    the element is `ring.bounds`; **the hole is `ring.shape_bounds`** (`let hole =
    ring.bounds` still compiles and reads the element).
  - `a_tab_focused_without_a_key_draws_no_ring_where_the_theme_says_keyboard_only` and
    `a_tab_ring_with_no_trigger_stated_rings_a_keyboard_focus_only`: `s.element_bounds`
    becomes `s.bounds`.
- **`SC/tests.rs`** (`adwaitas_segmented_control_and_expander_are_drawn_as_stated`):
  Adwaita's expander casts two drop shadows (`EXPANDER_SHADOWS` in
  `native-theme/src/presets/adwaita.rs`), so `s.shape_bounds != item`. Filter
  `scene_shadows(window)` to the shadows that are not inset and whose `shape_bounds` is
  one of the theme's expander layers' expected shape (from `item`, each layer's offset
  and spread and the scale factor, with `cover_bounds`' rounding: floor the origin, ceil
  the far corner; `cover_bounds` is `GF/window.rs:3763`, `GP/window.rs:3735`), then assert
  `cast.len() == 2`
  and the theme's order.

### 1.10 README floors

In Part 1, so `CN/src/compat.rs`' `the_readme_states_the_manifest_floors` and
`the_quick_start_states_the_manifest_floors` pass: `CN/README.md`'s **Compatibility** table
(`gpui-component 0.12.0`, `gpui-base 0.12.0`, `gpui-pre 0.3.15`, `gpui-kit 0.12.0`,
`rust-version 1.100.0`; no row for `gpui-fast`, which is no dependency of the connector),
the sentence under it ("With feature `gpui-fast`, builds on GPUI Fast (`gpui-fast`)
0.1.16+, which `gpui-kit` 0.10.0 requires." becomes `0.1.20+` and `0.12.0`) and **Quick
start** (`gpui-kit = "0.12.0"` in the snippet, and `0.3.15` in the prose under the
example, `gpui = { package = "gpui-pre", version = "0.3.12" }`).

### 1.11 The missing-icon warning

Since `gpui-component 0.11.0`, debug builds warn through `tracing` when
`cx.asset_source().load(path)` is `Ok(None)` for a resolved icon path (`warn_missing_icon`,
`GC/icon.rs:115-133`, from `Icon::resolved`, `:238-246`). The connector answers an icon a
set lacks with `EMPTY_PATH` (`CN/src/icons/widget.rs`) and `WidgetIconAssets::load`
returns `Ok(None)` for it, so every debug application with a subscriber gets a false "Add
`.with_assets(gpui_kit::assets::Assets)`" warning.

- **`CN/src/icons/widget.rs`:** `WidgetIconAssets::load(EMPTY_PATH)` returns
  `Ok(Some(..))` of a constant empty SVG, `<svg xmlns="http://www.w3.org/2000/svg"
  viewBox="0 0 1 1"/>`, which gpui rasterizes transparent (`render_alpha_mask`,
  `GP/svg_renderer.rs:289`; `rasterize_tree`, `:328`): the icon still shows nothing and
  the warning's condition cannot hold. The scene does change: an icon that was skipped is
  now recorded as a sprite with an empty mask, so the readers that count sprites or
  glyphs (`scene_glyphs`' callers in `SC/tests.rs`, GPUI Fast) are run and a count that
  moves is corrected to what is painted. (Not chosen: documenting the warning; answering
  `""`, which relies on the warning's early return.)
- Update the docs that say the empty path is answered with nothing (`EMPTY_PATH`,
  `WidgetIconAssets::load`, `the_asset_source_answers_only_its_own_paths`) and the two
  tests that assert `Ok(None)` for it (`lucide_is_served_and_star_fill_kept`,
  `the_asset_source_answers_only_its_own_paths`) to assert the constant bytes.

### 1.12 The fallback stack's lines

The cores' font fallback list is unchanged and moved one line down (measured:
`the_fallback_stack_copy_is_gpuis` reads nine of the ten names at the old range).

- **`SC/tests.rs` (`the_fallback_stack_copy_is_gpuis`):** the table reads `("gpui-pre",
  "0.3.15", 262, 273)` and `("gpui-fast", "0.1.20", 263, 274)`; its doc follows.
- **`SC/inspector.rs` (`GPUI_FALLBACK_STACK`'s doc):** the same two ranges and versions;
  re-read and re-cite the alias lines it names (`gpui::font_name_with_fallbacks`: the
  `match` is at `gpui-pre 0.3.15 src/text_system.rs:1281-1286`; read `gpui-fast 0.1.20`'s
  before citing it).

**Part 1 is done when:** the measurement of §1.2 holds; build, clippy (`-D warnings`) and
tests are green on the three forms; `scripts/msrv_checks.sh`'s six checks pass (the first
through `check_msrv_floor.sh`, the three gpui checks on `1.100.0`);
`scripts/check_features.sh` passes with the GPUI Fast-only form; `check_msrv_floor.sh
--self-test` and `check_widget_coverage.py --self-test` pass; every `gpui-fast`-only scene
reader passes on `gpui-fast`. The only failures allowed are the upstream citations of the
two claim gates (`every_colour_claim_is_read_at_the_line_it_cites`,
`every_prose_citation_still_exists`), which Part 2 fixes, and the coverage gate's one
missing widget, `LiveRegion` (§4.3); the 4 claims at `native-theme-gpui/widgets/mod.rs`
(§1.5) pass in Part 1.

---

## Part 2 — Gate-read citations and statement corrections

### 2.1 Re-pointing the gate-read citations

- Re-point every upstream colour claim and prose citation the two gates fail. Measured at
  `0.12.0` on `e8c07e7c4`: 242 upstream colour claims of 993 (by cited file:
  `button/button.rs` 76, `diff/mod.rs` 18, `tab/tab.rs` 16, `input/input.rs` 16,
  `theme/mod.rs` 15, `table/state.rs` 12, `title_bar.rs` 9, `label.rs` 9,
  `command/state.rs` 9, `switch.rs` 9, `tab/tab_bar.rs` 7, `sidebar/menu.rs` 5,
  `chart/candlestick_chart.rs` 5, `text/mod.rs` 4, `dialog/dialog.rs` 4, 25 over twelve
  more gpui-component files, 3 in gpui-base) and 93 prose citations of 1332.
  - Compute a line map from the diff of each cited upstream file between the version the
    citation was read at (`0.10.0`) and `0.12.0`; apply it; read by hand every citation
    that lands inside a changed hunk. A moved line and a changed meaning look the same to
    the gates.
  - Leave doc-comment line numbers no gate reads untouched unless their prose is edited
    by this document.
  - A citation inside a statement a later Part rewrites (`CUSTOM_NO_HOVER_TEXT` in
    `SC/info/leaves.rs`, which Part 3 replaces) is re-pointed here like the others; its
    statement is corrected there.
- The header comments that pin a file's citations to an older version (`SC/info/leaves.rs`'
  module doc) are relabelled only where every citation of the file was re-read.

### 2.2 `Input` sets its text colour (`GC/input/input.rs:950`)

`Input::render` calls `.text_color(cx.theme().foreground)` before
`.refine_style(&self.style)` (`gpui-component/input/input.rs:950`), so an unrefined
`Input`, `Textarea` or `Editor` takes `foreground` from `Input` itself, not from the
window; `geometry::input` and `geometry::text_area` still override it through
`refine_style`. The `input_style` read that keeps only the fill is at `:841`.

Update every stale claim and statement:

1. `SC/info/inputs.rs` (`input`): the unrefined text colour's source `"showcase"` becomes
   `"gpui-component/input/input.rs:950"` and its role `"text, inherited"` becomes
   `"text"`; rewrite the comment above it ("Input takes only the fill from input_style
   and drops its foreground (input/input.rs:715) …"), the `"text"` instance note, the
   `"text colour"` not-themeable note and the `"disabled text colour"` note.
2. `SC/info/inputs.rs` (`textarea`): the same source and role where `!taken.builder`, and
   the comment above it.
3. `SC/info/inputs.rs` (`number_input`, `native_number_input`): in `number_input` the same
   source and role, and the comment above it ("The digits are the inner Input's, which
   drops input_style's foreground (input/input.rs:715)."); in `native_number_input` the
   `"text"` instance note that says `Input` sets no text colour of its own.
4. `SC/info/typography.rs` (`editor`): the same source, the role `"unhighlighted text,
   inherited"` becomes `"unhighlighted text"`, and the `"text colour"` not-themeable note
   and its comment.
5. `SC/info/leaves.rs`: the field-text `HOW` line that cites `input/input.rs:729,
   input_style` takes the form `gpui-component/input/input.rs:950, text_color`.
6. `CN/src/mapping/geometry.rs`: the module doc and the public `input` builder's doc
   (published on docs.rs) state that `Input` sets `foreground` before `refine_style`. In
   the module doc's list of what each builder's text colour displaces, "`input` and
   `text_area` the window's `foreground`, which a field's text inherits" goes: the two
   join the four that displace `foreground` (six then).
7. `CN/src/toolkit/geometry.rs`: the doc and the assertion message of
   `a_field_draws_its_text_in_the_platforms_input_colour`.
8. `SC/info/mod.rs`: the geometry notes' `"input"` entry ("… the root sets none of its
   own …").

No test names the changed role strings.

### 2.3 `Editor` line numbers, folding and the active line

- **`SC/info/typography.rs` (`editor`):**
  - `"line numbers"` cites `"gpui-component/input/gutter_style.rs:81"`
    (`muted_foreground`) and `"current line number"`
    `"gpui-component/input/gutter_style.rs:78"` (`foreground`).
  - The `"style block"` not-themeable note keeps what is true (`set_editor_style` builds
    the one `InputEditorStyle`, `gpui-component/input/input.rs:705`, with the selection,
    the caret, the border that paints the indent guides and the placeholder's
    `muted_foreground`), names `GutterStyle`, and says the block's `foreground` reaches no
    line number. It and the inline comment (formerly citing `element.rs:3592`) state that
    an `Input` holds a `GutterStyle`, the default one unless `Editor::gutter_style` gives
    another (`gpui-component/input/gutter_style.rs, GutterStyle`), which
    `Input::render_editor` installs as the editor's line-number renderer
    (`gpui-component/input/input.rs, render_editor`) and which shapes line numbers in
    `foreground` (active) and `muted_foreground`.
  - Beside the fold-chevron note: `EditorState` also offers programmatic folding
    (`fold_all`, `unfold_all`, `fold_at_level`, `set_folded`) and
    `active_line_only_when_focused` (`gpui-base/input/base/state.rs`); since `0.12.0` a
    fold hides its node's last row unless that row closes the bracket the first row opens
    (`gpui-component/highlighter/input_adapter.rs, extract_fold_ranges_in_rows`).

### 2.4 `TitleBar`: the Linux button layout and the controls' corners

- **`SC/info/chrome.rs` (`title_bar`, `title_bar_sample`):** in `title_bar`'s Linux
  `"window controls"` note: upstream reads the desktop's button layout with
  `cx.button_layout()` (else `WindowButtonLayout::linux_default()`: Minimize, Maximize,
  Close at the right), follows its changes, and renders the controls at the start
  (`window-controls-start`), at the end (`window-controls`) or both
  (`gpui-component/title_bar.rs, window_button_layout`). A short note on
  `title_bar_sample`'s Linux `"window controls"` that under client-side decorations the
  placement follows `cx.button_layout()`.
- **`SC/info/chrome.rs` (`title_bar_colours`):** the outermost control's hover and pressed
  fill is rounded to its share of the window's corner
  (`gpui-component/title_bar.rs, control_corner_radii`); the radius is the window's, not a
  theme value of the control.

### 2.5 `Dialog`: the frame inset, the focus and the name

- **`SC/info/overlays.rs` (`dialog`'s `"closes"` note) and `SC/info/chrome.rs` (the command
  palette's `"closes"` note):** re-point `title_bar.rs:16` to `:20` (`TITLE_BAR_HEIGHT`),
  `dialog/dialog.rs:739` to `:795` (`.dismiss_below_y(TITLE_BAR_HEIGHT)`) and
  `gpui-base/dialog.rs:623` to `:641`; add that under client-side decorations upstream
  anchors the dialog host and backdrop inside `window_paddings`
  (`gpui-component/dialog/dialog.rs:783-789`).
- **`SC/info/overlays.rs` (`dialog` and the alert dialog's info):** two notes. Focus: after
  the dialog's first frame upstream moves focus to its first tab stop unless the
  application focused something itself, and gives it back on close only if nothing else
  took it (`gpui-component/root.rs, schedule_initial_focus`). Name: upstream names a
  dialog for assistive technology from a plain-text title
  (`gpui-component/dialog/dialog.rs, Dialog::title`); the showcase's titles are elements,
  which carry their Widget Info, so its dialogs have no such name.
- **`SC/chrome.rs` (`open_command_palette`'s comment)** stays true; add that the explicit
  focus on the query pre-empts upstream's move to the first tab stop.

### 2.6 `ResizablePanel`, `ResizableState::clear` and the handles

- **`SC/app.rs` (`Showcase::rearrange`'s doc):** keep the implementation. The doc no
  longer claims that a hidden `ResizablePanel` keeps its bounds counted in drags or that
  `clear()` leaves `resizing_panel_ix` set: gpui-base fixed both
  (`gpui-base 0.12.0 resizable/mod.rs:214-232, :314-318, :336-354`). Keep the true reason
  (the state keeps its sizes by panel position and `sync_panels_count` truncates them)
  and say the new state is kept because the change would have no visible effect.
- **`docs/showcase-exceptions.toml` (`[gpui]` `ResizeHandle`):** the reason says each
  visible `ResizablePanel` after a previous visible one adds a handle
  (`gpui-base 0.12.0 resizable/panel.rs:338, :398-422`; `previous_visible_panel`,
  `resizable/mod.rs:240`); its other citations read the same at `0.12.0` except
  gpui-component's `lib.rs:116`, now `:117`. `VirtualList`, `ScrollableMask`,
  `WindowBorder` and the file's header stay.
- **`SC/tests.rs` (`drag_handle`'s doc):** "the first move starts the drag, the second is
  the one that lands" is no longer true: the move that starts the drag resizes to the
  pointer (`gpui-base/resizable/panel.rs, on_drag`). `dragging_the_handle_resizes_both_panels`'
  doc names `on_drag` beside `ResizePanelGroupElement::paint`. The assertions stay.

### 2.7 Scrollbar placement

- **`SC/info/layout.rs` (`scroll_area`):** a note that `Scrollbar::placement`
  (`gpui-base/scrollbar.rs, ScrollbarPlacement`, re-exported at
  `gpui-component/scroll/mod.rs`) offers `BottomLeft`, `TopRight` and `TopLeft` beside the
  default `BottomRight` with the same themed track and thumb, and that `Scrollable`
  (`overflow_*_scrollbar`) has no placement setter.

### 2.8 The table header, the frame shadow, the context menu, the radio group

- **`SC/info/data.rs` (`data_table_header`):** a bordered `DataTable` rounds the header
  parts at its top corners at the theme's `radius` less 1 px
  (`gpui-component/table/state.rs:2093-2097`); the Data page's table is bordered.
- **`SC/inspector.rs` (the frame facts' `"frame shadow"` row):** the two literal shadows
  are cast by a box of the frame's size inside clips around the frame
  (`gpui-component/window_border.rs, frame_shadow`), so they do not show through
  translucent content.
- **`SC/info/overlays.rs` (`context_menu`'s `"trigger"`):** besides a right click and a
  long press, Shift+F10 opens the menu of a trigger that holds the focus
  (`gpui-component/menu/context_menu.rs, ShowContextMenu`); the showcase's area takes no
  focus, so the first two are its ways.
- **`CN/src/widgets/checkbox.rs`:** the docs of `RadioGroup`, `Radio::tab_stop`,
  `Radio::tab_index`, `Radio::on_change` and `Parts::new` say what gpui-base's group now
  does: inside a `RadioGroup` the group is one Tab stop, a radio's own `tab_index` and
  `tab_stop` are not used, and an arrow key moves focus to the next enabled radio and
  calls its `on_change(true)` (`gpui-base 0.12.0 src/radio_group.rs:15-32, :188-252`;
  `src/radio.rs:203-218`). Standalone radios keep their own settings.
- **`SC/info/inputs.rs` (`radio_group`, `radio_column`, `native_radio_column`):** one
  instance note, the same on each: one Tab stop, the arrow keys move focus and selection
  (`gpui-base/radio_group.rs, RadioGroup`). *As built:* the note is on `radio_group` and
  on both `native_radio_column` branches; `radio_column` is laid out Radio by Radio, has
  no `RadioGroup`, and drops the note.

**Part 2 is done when:** both claim gates pass and the three forms' tests are green. The
coverage gate still names `LiveRegion` until §4.3 is built; the plan builds §4.3 with this
Part, so that `scripts/check_release.sh`, which stops at its first failure, runs to its
end from then on.

---

## Part 3 — The connector: a custom variant's hover label

`ButtonCustomVariant::hover_foreground` (`GC/button/button.rs:135`) sets a custom variant's
label colour under the pointer; unset, the hovered label keeps `foreground` (`:1264`). The
pressed label keeps `foreground` in both cases. The four public variants of
`native_theme_gpui::variants` now draw the theme's hovered label.

- **`CN/src/mapping/builders.rs`:** four readers, each with `mapping::state_text_color`
  (`CN/src/mapping.rs`; the reader `button_checked` and `toolbar_button_checked` already
  use): `Some` where a rule of the theme states the label's colour for the hovered
  state, `None` where no rule states it for the hovered state, the `Unmapped` error where
  it is stated in a form gpui cannot take.
  - the push button's hovered label, `button.label(HOVER).color`;
  - the flat button's, `button.label(HOVER; variant=Flat).color` (a rule that names no
    variant is the flat button's too, as for `ghost_hover_border`);
  - the default button's own, `button.label(DEFAULT|HOVER).color`, asked for both
    states (`ButtonQuery::new(WidgetState::DEFAULT | WidgetState::HOVER)
    .asking(WidgetState::DEFAULT | WidgetState::HOVER)`, `native-theme/src/query.rs`,
    `StyleQuery::asking`): `Some` only where a rule that requires both wrote the colour.
    A rule for `DEFAULT` alone is the rest label the variant already has, and the push
    button's rule for `HOVER` alone does not count either: the variant keeps the default
    fill under the pointer (`default_button`'s doc), and a label stated for the plain
    hovered button belongs to that button's hovered fill, not to this one. *As built:* a
    rule for `HOVER` alone that comes after one for both still writes the colour and
    keeps the mark (`StateMark::Keep` in `native-theme/src/rules.rs`; later rules win),
    so the reader then returns that rule's colour, as the theme resolves the hovered
    default button; no bundled preset has a label rule for `DEFAULT|HOVER`, and the
    reader's doc says so;
  - the toolbar button's, `toolbar.button_label(HOVER).color`.
- **`CN/src/toolkit/variants.rs`:** `bordered_button_from`, `default_button_from`
  (`DefaultButtonStates` gains the field) and `toolbar_button_from` (`ToolbarButtonStates`
  gains the field) take the optional hovered label and call `.hover_foreground(c)` only
  where it is `Some`. `toolkit::variants::ghost_button(cx)` is unchanged: it reads the
  installed theme alone, and `ThemeColor` has no token for the value; its doc says so in
  place of "The label keeps its colour on hover, as docs/platform-facts.md records …".
- **A variant that is not built stays unbuilt.** `bordered_button` returns `None` where no
  rule states the hovered stroke, and `default_button` where none states the default
  fill; a theme that states only the hovered label there gets `None` as before, and the
  caller's stock variant keeps its text colour. A custom variant draws its colour as a
  border, so building one for the label alone would add an edge the theme does not
  state. The two builders' docs say so.
- **`CN/src/mapping/variants.rs`:** `bordered_button`, `default_button`, `toolbar_button`
  and `ghost_button` pass their reader's value; signatures unchanged. Their docs name the
  home each reads. `default_button`'s doc no longer says "A custom variant has one
  foreground for every state": hovered it takes the stated label, pressed it keeps the
  rest label, which is the difference that remains. `toolbar_button`'s
  `own_toolbar_states` gives no hover label.
- **Tests** (`CN/src/mapping/variants.rs`, `CN/src/toolkit/variants.rs`):
  - for each of the four variants, a theme patched to state a hovered label colour
    different from the rest gives a variant equal to the old one with
    `.hover_foreground(that colour)`; for the default button, on a theme whose default
    button is built (`default_button` is `Some`, as on `kde-breeze`), a patch that states
    only the `DEFAULT` label, or only the plain `HOVER` label, gives a variant with no
    `hover_foreground`. (No painting test: upstream draws
    the variant's value, `gpui-component 0.12.0 src/button/button.rs:1264`, and its own
    test covers the pressed label.)
  - for every bundled preset and scheme, each variant equals what the readers return
    (`every_variant_is_built_from_the_internal_mappings_values` extended); the test
    records, by assertion, which presets state a hovered label for which home. No value is
    assumed: `docs/platform-facts.md` (§2.3, `hover_text_color`) records that four
    platforms keep the label's colour and that Material states a hover token.
- **`SC/info/leaves.rs`:** `CUSTOM_NO_HOVER_TEXT` goes. Its six entries become route
  lines, one home each where an entry lists two:
  - `button.label(HOVER; variant=Flat).color` on `chrome.page_tabs.menu` and
    `chrome.status_bar.toggle`: `gpui: native_theme_gpui::variants::ghost_button's
    hover_foreground, where a rule states the colour for the state`;
  - `toolbar.button_label(HOVER).color` on `chrome.toolbar.` and `basic.icons.`: the same
    line with `toolbar_button`;
  - `button.label(HOVER).color` on the elements of the two lines above, which draw a ghost or a toolbar
    variant and not a push button: the line says which home the element's variant reads
    in its place (the flat button's, the toolbar button's) and that the push button's is
    not drawn there.
  Each line adds that with no theme installed, or a home gpui cannot take, the variant is
  `toolkit::variants::ghost_button` (`SC/support.rs`, `toolbar_variant`, `ghost_variant`)
  and the hovered label keeps the rest colour. `PRESSED_KEEPS_TEXT` stays.
  - The generic entry for `button.label(HOVER).color` ("not reachable: a hovered Button
    keeps its variant's text colour …"): twelve elements of `docs/showcase-elements.toml`
    list the home, the nine above and `basic.buttons.default`, `basic.buttons.tooltip`
    and `basic.buttons.toggle_off`, whose Button is `ButtonKind::Bordered`
    (`SC/pages/basic.rs`). The generic entry stays the line of those three, with its text
    rewritten: `variants::bordered_button`'s `hover_foreground` where the variant is built
    and a rule states the colour for the state; where the theme states no hovered stroke
    the Button is the stock Default variant, which keeps its text colour. No entry of
    their own is added (`every_how_entry_is_shown` fails on an entry no element shows).
- **`CN/src/mapping/builders.rs` and `SC/info/leaves.rs`:** an untinted `Icon` takes its
  Button's text colour, so under the pointer it follows the hovered label where the
  variant has one: one clause in the docs of `toolbar_button_icon_color` and
  `ghost_button_icon_color`, and in `TOOL_ICON_REST`.
- **`SC/info/mod.rs`:** the `toolbar_button_checked` geometry note's "letters every state
  in its one foreground" becomes: one foreground at rest and pressed, the stated hover
  label under the pointer, which a selected Button does not take (it has no hover style).
- **`SC/info/buttons.rs`:** where a tool or flat button's info states its label's colour
  under the pointer, it follows the variant; so do the `ButtonKind::Bordered` "variant"
  note ("the Default Button's text, hover and press colours") and the dialog's default
  button's label note.
- **`CN/README.md`:** in *Native button variants*, each of the four variants' lines names
  the hovered label among what it draws; in *Limits*, the "Buttons" bullet's sentence on
  custom variants ("with one border colour for hover and press, so a pressed stroke
  stated apart from the hovered one is not drawn") adds that a custom variant draws the
  hovered label and keeps the rest label pressed, and that a hovered label stated without
  the stroke or fill that builds the variant is not drawn; the sentence that a button's
  `Icon` "keeps it under the pointer and pressed" holds for a tinted icon, and an untinted
  one follows the hovered label.

**Part 3 is done when:** the three forms' tests and clippy are green,
`scripts/check_connector_parity.py` passes with no new exception, and the claim gates
pass.

---

## Part 4 — New showcase parts

Each new sample sits where it moves no self-test probe (the `PROBE_*` targets of
`SC/main.rs`), carries a debug selector constant in `SC/main.rs`, and has Widget Info
whose colour claims pass `every_colour_claim_is_read_at_the_line_it_cites`.
`the_omission_report` names nothing new for a sample. `docs/showcase-elements.toml` lists
only `basic.*` and `chrome.*` ids, so no sample needs an element entry, exception or
parity key.

### 4.1 `Input::list` (Inputs page)

- **Placement:** the lower section of `SC/pages/inputs.rs`, after `Input with an inline
  token` and before `Calendar`, below `PROBE_RATING`.
- **State and delegate (`SC/app.rs`, `SC/demo.rs`, `SC/main.rs`):**
  - `INPUTS_LIST_INPUT = "inputs-list-input"`.
  - An `InputState` (placeholder such as `"Type an icon theme or press Down…"`) and an
    `Entity<ListState<…>>` over a `ListDelegate` on `demo::HIGHLIGHT_SELECT_ROWS`
    (`["Adwaita", "Breeze", "Breeze Dark", "Papirus", "Yaru"]`) that filters
    case-insensitively in `perform_search` (all five rows on an empty query, so Down
    opens the popup) and writes the confirmed row into the `InputState` with
    `InputState::replace_all` in `confirm` (as `GC/input/input.rs:399-401` describes).
  - `demo::list_input`, in the form of `demo::token_input`: built through
    `demo::text_field` (so `RefinedField::of`, `FieldGround` and `FieldTaken`), which
    takes a `list` parameter as it takes `tokens`, and attaches `.list(list_state)`.
    Heading: `"Input with suggestion list (Input::list): type or press Down"`.
  - The delegate's `render_item` returns a `ListItem` refined by `geometry::list_item`.
- **Widget Info (`SC/info/inputs.rs`):** the field's info is `info::inputs::input(t,
  InputField::Refined, taken)` plus the popup's lines, added by
  `info::inputs::with_list(info, t)` (as `with_token`): `popover` fill
  (`"gpui-component/styled.rs:190"`), `popover_foreground` text (`:191`), the 1 px shadow
  ring in `foreground` at 10 % that stands for a border (`t.foreground.alpha(0.1)`,
  `"gpui-component/styled.rs:37"`; say that `popover_style` draws no border), `radius`
  corners (`gpui-component/styled.rs, popover_style`), and the rows: hovered `list_hover`
  (`"gpui-component/list/list_item.rs:233"`), the selected row `list_active` (`:262`)
  where `theme.list.active_highlight` (`:261`), else `accent` (`:264`) with
  `accent_foreground` text (`:265`), one claim per line. A not-themeable line: the popup
  has no hook for `geometry::popover`, and its padding is a literal
  (`gpui-component/sizing.rs, DROPDOWN_LIST_PADDING`). No `input/list_popup.rs` citation:
  it reads no theme value.
- **Test (`SC/tests.rs`):** `without_motion` first; before, no quad filled
  `cx.theme().popover` lies in the area directly below the field; focus
  `INPUTS_LIST_INPUT`, send Down, `run_until_parked`, draw; such a quad is there, as wide
  as the popup, and the hovered or selected row's fill lies inside it.
  `interactive_controls_respond` still passes.

### 4.2 Spell checking (Inputs page)

`InputBaseState::spell_checker` (`GB/input/base/spelling.rs:72`) gives an input a
`SpellChecker` (`:17-27`: `misspelled_words(text) -> Vec<Range<usize>>`,
`guesses(word)`, `learn(word)`). In an `Input` or `Textarea` each misspelled word, except
the one the caret ends while typing, gets a wavy 1 px underline
(`GB/input/base/element.rs:39-57, :3361-3379`) in the editor style's diagnostics error
colour, which gpui-component fills from `cx.theme().highlight_theme.style.status.error(cx)`
(`GC/input/input.rs:713-714`): the highlight scheme's `status.error`, else
`ThemeColor::red` (`GC/highlighter/registry.rs:360-362`), which the connector writes from
the theme's danger colour (`CN/src/colors.rs`, `tc.red = c.danger`). The context menu
opened on such a word lists the guesses, *Learn Spelling* and the default items
(`GC/input/input.rs:180-208`).

- **Placement:** directly after §4.1's sample.
- **Checker (`SC/demo.rs` or `SC/support.rs`):** a `SpellChecker` over a fixed table,
  `SAMPLE_MISSPELLINGS: [(&str, &str); 2] = [("teh", "the"), ("recieve", "receive")]`,
  and a set of learned words:
  - `misspelled_words` returns, in order, the byte range of every whole word of the text
    that equals a table key and no learned word, both compared ignoring ASCII case. Words are found by
    walking `char_indices` (a word is a run of alphabetic characters), so every range
    lies inside the text on character boundaries: upstream slices the text at these
    ranges unchecked (`gpui-base 0.12.0 src/input/base/spelling.rs:127`), and a bad range
    would panic.
  - `guesses` returns the table's correction for the word, else nothing; `learn` adds the
    word to the learned set, which the checker owns behind interior mutability
    (`try_borrow_mut`; a failed borrow learns nothing and panics nowhere).
- **State (`SC/app.rs`, `SC/main.rs`):** `INPUTS_SPELLING_INPUT = "inputs-spelling-input"`;
  an `InputState` with `.spell_checker(...)` and the value `"Teh parcel will recieve a
  label."` (both table words, neither at the caret's end).
- **Demo (`SC/demo.rs`):** `demo::spelling_input`, built through `demo::text_field` as
  §4.1's. Heading: `"Input with spell checking (SpellChecker): a fixed word list"`.
- **Widget Info (`SC/info/inputs.rs`):** the field's info plus `with_spelling(info, t)`:
  a colour claim `"misspelling underline"`, token `red`, value `t.red`, citing
  `"gpui-component/highlighter/registry.rs:361"` (`self.error.unwrap_or(cx.theme().red)`);
  an instance note that the installed highlight scheme states no `status.error`
  (upstream's default scheme states only its error fills, and the connector replaces only
  the editor's two fills: `CN/src/config.rs`,
  `the_config_carries_the_installed_highlight_style_for_its_mode`), so the underline is
  `red`, which the connector writes from the theme's danger colour; an instance note that
  the underline is wavy and 1 px, literals (`gpui-base/input/base/element.rs,
  diagnostic_highlight_style`), and that the checker here is a fixed list of two words; a
  not-themeable note that the model states no spelling colour.
- **Test (`SC/tests.rs`, both cores):** draw the Inputs page; `scene_underlines(window)`
  inside the field's bounds holds two wavy underlines in `t.red`, 1 px thick, one under
  each word. Then put the caret at offset 1, inside `Teh` and not at its end (upstream
  does not underline the word the caret ends, so a caret there would hide the underline
  without learning anything), and dispatch `gpui_component::input::LearnSpelling` (the action learns the word at the caret and
  clears the input's cached ranges; calling the checker's `learn` directly would leave
  the cache); after a redraw, one underline.

### 4.3 `LiveRegion` (Feedback page)

`LiveRegion::new(id, text)` (`GC/live_region.rs:40-63`) is an element that draws its text
in a `div`, has the accessibility role `Status` (`:123-124`) and writes AccessKit's `live`
property, polite by default, so assistive technology announces the text when it changes
(`:127-133`). It reads no theme value.

- **Placement:** the last section of `SC/pages/feedback.rs`, after `Notification (push via
  WindowExt)`, so `PROBE_NOTIFICATION` and every sample above keep their place.
- **State (`SC/app.rs`, `SC/main.rs`):** `FEEDBACK_LIVE_REGION = "feedback-live-region"`,
  `FEEDBACK_LIVE_BUTTON = "feedback-live-button"`; a counter in `Showcase`.
- **Demo (`SC/demo.rs`):** `demo::live_region`: a Button (the page's secondary button
  look) labelled `"Count"` that increments the counter, and `LiveRegion::new(
  FEEDBACK_LIVE_REGION, format!("Counted {n}"))`, empty text before the first press.
  `LiveRegion` is an `Element` with no debug selector of its own: the selector and the
  Widget Info go on the `.info(..)` wrapper, as for any element.
  Heading: `"LiveRegion: a status that screen readers announce"`.
- **Widget Info (`SC/info/feedback.rs`):** `live_region(t)`: the text colour and font are
  inherited (the window's, as the page's plain text states them; the claim's source is
  the showcase's window, in the form the existing inherited-text infos use); instance
  notes for the role `Status` and the polite announcement
  (`gpui-component/live_region.rs, LiveRegion`); a not-themeable note that it reads no
  theme value and is styled as a `div`.
- **Tests (`SC/tests.rs`):** on both cores, a click on `FEEDBACK_LIVE_BUTTON` raises the
  showcase's counter by one and the page still draws; on GPUI Fast, the wrapper's bounds
  hold no glyph before and the glyphs of `"Counted 1"` after, in the theme's text colour.
  No test reads the role: gpui-kit's test API reaches only elements registered through
  its `TestSupportExt`, which `LiveRegion` is not, and upstream's own test covers it
  (`gpui-component 0.12.0 src/live_region.rs:146-155`).
- `python3 scripts/check_widget_coverage.py` then passes with no missing widget and no new
  exception.

### 4.4 `SettingSection` (Layout page)

`Settings::section(SettingSection::new(heading).page(..))` (`GC/setting/settings.rs:97-103,
:320-345`) lists a section's pages in the sidebar under a heading, a `SidebarGroup` label
row: `text_xs` in `cx.theme().sidebar_foreground.opacity(0.7)`
(`GC/sidebar/group.rs:97`). The row is also given `rounded(cx.theme().radius)` (`:95`),
which rounds nothing: it has no fill, border or hover.

- **Demo (`SC/demo.rs` `settings`):** the two pages go in by `.section(..)`: `Appearance`
  under the heading `"General"`, `Keyboard` under `"Input"`. Pages, groups, items, the row
  probe (`PROBE_SETTINGS_ROW`) and the `scrollbar_gutter` refinement stay. The doc comment
  says two sections of one page each.
- **Widget Info (`SC/info/layout.rs` `settings`):** a colour claim `"section heading"`,
  `t.sidebar_foreground.opacity(0.7)`, citing `"gpui-component/sidebar/group.rs:97"`; an
  instance note that a heading hides while the search leaves none of its pages
  (`gpui-component/setting/settings.rs, Settings::section`).
- **Test (`SC/tests.rs`, GPUI Fast):** on the Layout page the glyphs of `"General"`
  inside the settings' sidebar are painted in the claimed colour. On both cores the
  existing settings tests (`PROBE_SETTINGS_ROW`'s among them) pass.
- The Preferences sheet (`Settings::new("preferences")`, one page) takes no section.

### 4.5 A danger menu item (Overlays page)

`PopupMenuItem::danger()` (`GC/menu/popup_menu.rs:229`) draws an item's text in `danger`
at rest (`GC/menu/menu_item.rs:173`) and, hovered or keyboard-selected, `danger` text on
`danger` at 12 % (`:162-163`).

- **Demo (`SC/demo.rs`):** `SAMPLE_MENU` gains a third part, the danger item's label
  `"Delete"`; `sample_menu` appends a second separator and
  `menu.item(PopupMenuItem::new("Delete").action(Box::new(gpui::NoAction)).danger())`.
  Both menus of the page share it.
- **Widget Info (`SC/info/overlays.rs`, the menus' info, whose `let (first, last) =
  SAMPLE_MENU` follows the third part):** two colour claims, `"danger item text"`
  (`t.danger`, `"gpui-component/menu/menu_item.rs:173"`) and `"danger item, hovered"`
  (`t.danger.opacity(0.12)`, `"gpui-component/menu/menu_item.rs:163"`), the 12 % a
  literal in the not-themeable alphas note; the items' list names the new item.
- **Tests (`SC/tests.rs`):** no existing test opens the Overlays page's menus. A new one
  opens the context menu (a right click on its area) and the dropdown menu (a click on
  its button); on both cores, with the keyboard selection on the last item, a quad in
  `t.danger.opacity(0.12)` lies inside the menu; on GPUI Fast, the glyphs of `"Delete"`
  are painted in `t.danger`.

### 4.6 `Kbd::label` (Typography page)

- **Demo (`SC/demo.rs`, `SC/pages/typography.rs`):** after the keystroke `Kbd`s, one
  `Kbd::label("Click")` (a hint that is not a keystroke), built by a `demo::kbd_label` in
  the form of `demo::kbd`, with its selector constant in `SC/main.rs`.
- **Widget Info (`SC/info/typography.rs`):** a `kbd_label(t, text)` beside `kbd`: the
  keystroke `Kbd`'s colour claims (`muted_foreground`, `tokens.muted`), and in place of
  `kbd`'s "keys … drawn as …" note (false for a label) an instance note that the text is
  drawn verbatim (`gpui-component/kbd.rs, Kbd::label`).
- **Test (`SC/tests.rs`, GPUI Fast):** the label paints glyphs, and paints them in
  `t.muted_foreground`.

### 4.7 `DiffSpanHighlight` and the pinned header (Typography page's `Diff`)

- **Constants (`SC/support.rs`):** beside `DIFF_DECORATED_PATH` and `DIFF_DECORATED_LINE`
  (`7`): `DIFF_SPAN_LINE: usize = 6` (the modified side's line `fn install(cx: &mut App)
  -> Result<(), Box<dyn std::error::Error>> {`) and `DIFF_SPAN_RANGE: Range<usize> =
  3..10` (`"install"`).
- **Demo (`SC/demo.rs` `diff`):** chain `.span_highlights([DiffSpanHighlight::new(
  DiffLinePosition::new(DIFF_DECORATED_PATH, DiffSide::Modified, DIFF_SPAN_LINE),
  DIFF_SPAN_RANGE)])` beside `.decorations([…])`, with upstream's default fill.
- **Widget Info (`SC/info/typography.rs` `diff`):**
  - a colour claim `"span highlight, warning at 50%"`, `t.warning.opacity(0.5)`, citing
    `"gpui-component/diff/mod.rs:1876"`; the `"alphas"` note gains the 50 %; a `"span
    highlight"` instance note built from the two constants with `format!` (line 6,
    `"install"`; above syntax, inline emphasis and `DiffDecoration`, below the text
    selection; `gpui-component/diff/decoration.rs, DiffSpanHighlight`);
  - the pinned header: a colour claim `"pinned header"` for `t.background`, citing
    `"gpui-component/diff/mod.rs:716"`, and an instance note that as soon as a file's
    header row is scrolled at all a copy of it is pinned at the top of the list
    (`gpui-component/diff/mod.rs, pinned_file`), with the header's rule, counts and
    collapse button, and that `Diff::sticky_header(false)` turns it off
    (`gpui-component/diff/mod.rs, Diff::sticky_header`); where the not-themeable notes
    cite `render_file_header` for the bar's parts, they cite `file_header_bar`, which
    builds both.
- **Tests (`SC/tests.rs`):**
  - beside `the_diff_samples_file_is_the_decorated_one`: the modified side's line
    `DIFF_SPAN_LINE` of `DIFF_SAMPLE`, sliced by `DIFF_SPAN_RANGE`, is `"install"`;
  - beside `the_diffs_decorated_line_is_painted_in_its_claim`: a quad inside
    `"typography-diff"` is painted in `t.warning.opacity(0.5)`, apart from the 20 %
    decoration quad;
  - the pinned header: the `Diff` itself is filled `t.background`, as the pinned bar is,
    so the test counts the quads filled `t.background` inside the `Diff` that are as wide
    as it and shorter than it: none before a scroll, one at its top edge after a wheel
    scroll over it (as the nested-scroll tests scroll it);
  - `diff_lines_down_the_middle`: measure the pinned bar's height in the test and correct
    the doc's "whose header lies above the quarter point" to what holds; if a click at
    the quarter point can now land on the pinned bar's collapse button, move the click
    below the bar and say why.

### 4.8 The hovered Markdown link (Typography page)

`TextView` lays a link out in `link_hover` while the pointer is over it
(`GC/text/mod.rs:54`; `gpui-base 0.12.0 src/text/inline.rs:1373-1385`); the connector
writes `link_hover` from `link.label(HOVER).color` (`CN/src/colors.rs`).

- **Widget Info (`SC/info/typography.rs`):** `markdown` gains a colour claim `"link,
  hovered"`, `t.link_hover`, citing `"gpui-component/text/mod.rs:54"`. `link_states`'
  note that a `Button::link()` reads `link_hover` and "this widget is the one place that
  does not" names `TextView` among the readers; `Link` still does not read it.
- **Test (`SC/tests.rs`, GPUI Fast):** with the pointer over the Markdown sample's link
  ("project README"), on a theme whose `link_hover` differs from `link`, the link's glyphs are
  painted in `link_hover`; away from it, in `link`. Where no bundled preset states the
  two apart, the test patches the theme.

### 4.9 The fallback switch's label side

`Switch::label_side(Side)` (`GC/switch.rs:74`) puts the label before or after the track;
the default is `Side::Right` (`:47`). The connector's `widgets::Switch` already follows
`switch.label_side`. The showcase's upstream `Switch`, in a build without the `widgets`
feature, now does too.

- **`SC/demo.rs` (`switch`, the non-`widgets` path):** where the installed theme states
  `switch.label_side`, `.label_side(Side::Left)` for `Leading` and `Side::Right` for
  `Trailing` (upstream mirrors the sides right to left); unstated, no call. The settings
  switch of the Preferences sheet has no label and is unchanged.
- **`SC/info/inputs.rs` (`switch`):** a `"label side"` instance note in the form of
  `native_switch`'s, naming `gpui-component/switch.rs, Switch::label_side`.
- **`CN/README.md`:** in *Native button variants*, the `variants::switch_color(r)` line
  adds that the label's side is the application's to set with gpui-component's
  `Switch::label_side` from `switch.label_side`; `widgets::Switch` does it itself.
- **Gate:** `cargo clippy -p native-theme-gpui --all-targets --no-default-features
  --features gpui-pre -- -D warnings` builds this path.

**Part 4 is done when:** the three forms' tests and clippy are green, both claim gates
pass, `check_widget_coverage.py` passes with no missing widget, and
`interactive_controls_respond` passes.

---

## Part 5 — Panic sweep, backlog, scripts, documents and release metadata

### 5.1 `CN/clippy.toml`

- Re-verify the 19 entries at `gpui-pre 0.3.15`, `gpui-fast 0.1.20` and `gpui-base 0.12.0`.
  Read on 2026-12-01: every path exists in both cores and still panics on its argument
  (*as built*: but `RopeExt::char_at`, whose trait doc states a panic,
  `gpui-base 0.12.0 src/input/base/rope_ext.rs:187`, while the only implementation returns
  `None`, `:358-364`; the build removed it by the rule below)
  (`KeyBinding::new` `src/keymap/binding.rs:32`; `TextSystem::resolve_font` doc
  `gpui-pre 0.3.15 src/text_system.rs:351`, `gpui-fast 0.1.20 :353`, where GPUI Fast now
  returns an already resolved font when no fallback loads and still panics when none has;
  `Window::paint_image` doc `gpui-pre 0.3.15 src/window.rs:5568`, `gpui-fast 0.1.20
  :5622`; the six `gpui_base` entries' lines read the same as at `0.10.0`). Each entry's
  versioned citation stays: it is true of the version it names and no gate reads it. An
  entry that no longer panics on its argument is removed, with the reason in the sweep
  paragraph.
- **Add two entries** (21 in all; *as built*: three added, `StyledText::with_font_family_overrides`
  too, which debug-asserts its ranges' char boundaries, `gpui-pre 0.3.15
  src/elements/text.rs:472-473`, and one removed, so 21):
  - `gpui_component::diff::DiffFile::excerpts`: `debug_assert!` when excerpt parts are out
    of file order or overlap (`gpui-component 0.12.0 src/diff/conflict.rs:155`).
  - `gpui_base::slider::SliderState::mapping`: asserts, for a logarithmic mapping, that
    `min` is above zero and `max` above `min` (`gpui-base 0.12.0 src/slider.rs:265-272`).
    The deprecated `SliderState::scale` forwards to it (`:280-284`) and gets no entry: a
    call of it already fails the `-D warnings` builds.
- **The remaining sweep** for caller-input panics (`panic!`, `assert!`, `debug_assert!`,
  `unreachable!`, `expect`, `unwrap`, indexing and slicing in public non-test functions):
  the steps not read yet are `gpui-fast`'s core `0.1.16 → 0.1.17`, the `gpui-fast-*`
  sub-crates `0.1.16 → 0.1.19`, the `gpui-pre-*` sub-crates `0.3.12 → 0.3.14`, and the
  new `gpui-fast-scheduler`, diffed against `gpui-pre-scheduler 0.3.12`. (Read already,
  with nothing found but the entries above: `gpui-pre`'s core `0.3.12 → 0.3.15`,
  `gpui-fast`'s core `0.1.17 → 0.1.20`, every sub-crate `0.3.14 → 0.3.15` and `0.1.19 →
  0.1.20`, `gpui-base` and `gpui-component` `0.10.0 → 0.12.0`; `gpui-kit`'s and
  `gpui-kit-assets`' `src/` did not change in either step.) A function
  found is added under the same criterion.
- The header's summary sentence names `gpui-component` beside the three crates; the sweep
  paragraph records the `0.12.0` sweep, what it added, and that each reason's line is of
  the version it names.
- **Planted-call verification:** one temporary call per entry in a source file of `CN`;
  every entry gives one `disallowed_methods` error in each of the three clippy runs
  (default core, `--features gpui-fast`, `--no-default-features --features gpui-pre`): 21
  per run, more or fewer as the sweep adds or removes entries; then remove the calls.

### 5.2 The GPUI family lists

Add `gpui-fast-scheduler` to `scripts/update_compatibility.sh` (`family_of`, `gpui)`, in
alphabetical place), `scripts/README.md` (the same list) and
`.github/workflows/dependency-canary.yml` (the "Resolved GPUI stack" loop, after
`gpui-fast-platform`; add the missing `gpui-kit-assets` there too).

### 5.3 `scripts/check_release.sh` and `.cargo/audit.toml`

- **`scripts/check_release.sh`:** the `--exclude gpui` comment and status line say `GPUI
  Kit 0.12.0 requires it at =0.3.15`, and the removal condition is "when GPUI Kit stops
  pinning gpui-pre exactly".
- **`.cargo/audit.toml`:**
  - `RUSTSEC-2026-0543` (`chrono`): only `gpui-pre 0.3.15` and `gpui-pre-scheduler 0.3.15`
    still depend on `chrono` (`gpui-base`, `gpui-component` and `gpui-fast` use `jiff
    1.0`), so on Linux, macOS and Windows a build without the connector's and gpui-kit's
    `gpui-pre` feature holds none.
  - `RUSTSEC-2026-0192` (`ttf-parser`): name every path `cargo tree -i ttf-parser` shows on
    the new lock.
  - `RUSTSEC-2024-0384`, `RUSTSEC-2024-0436`, `RUSTSEC-2025-0134`: relabel their comments'
    `0.9.1` to what `cargo tree -i` shows on the new lock for `instant`, `paste` and
    `gpui-pre-reqwest`.
  - `RUSTSEC-2026-0206` (`rustybuzz`): its comment names `usvg 0.46.0`, "native-theme-gpui's
    resvg", which the new lock no longer holds (GPUI's is `usvg 0.49`); relabel it from
    `cargo tree -i rustybuzz`.
  - Every other comment of the file that names a path through a GPUI crate is read
    against `cargo tree -i` on the new lock and corrected where it no longer holds.
  - `cargo audit` passes; a new advisory follows the file's own rule.

### 5.4 The backlog (`docs/todo.md`, `docs/archive/todo_closed.md`)

- **Close `Document gpui_kit::GPUI_FAST`** (under *Upstream PRs to gpui-component*): both
  cores provide the blanket `IntoElement` impl, so `CN` has no non-test engine gate left.
- **Close `### GPUI Kit 0.11.0 (released 2026-11-23)`:** `0.8.1` takes GPUI Kit `0.12.0`
  (released 2026-11-30) directly; `0.11.0` got no release.
- **`### Dependencies: the newer releases the outdated check did not show`:** a dated line:
  GPUI Kit `0.12.0` and `gpui-pre 0.3.15` are taken in `0.8.1`; `notify 9.0.0` is in the
  lock through `gpui-component 0.12.0` while `native-theme` stays on `8.2` (Rust `1.88`),
  so a gpui application with `watch` builds both, and `notify-types 2.3.1` is the one
  exception of `scripts/check_msrv_floor.sh`; a workspace minimum of Rust `1.91` would
  let `native-theme` take `notify 9.0`, empty the exception list and remove the second
  `notify`; `fontdb 0.24.0` and `resvg 0.49` are in the GPUI graph (`usvg 0.49`) beside
  `fontdb 0.23.0` (cosmic-text 0.19, `native-theme`) and `native-theme`'s `resvg 0.50`.
- **The `A11yDisabledExt` entry:** a `*GPUI Kit 0.12.0 (<date>):*` line: the trait is
  `pub` and re-exported hidden as "not a public API", the struct is not exported, so the
  request for a public way stands; the `0.10.0` E0119 reason is gone.
- **The `Link` entry** ("the `Link` widget should read `link_hover` and `link_active`"): a
  dated line: `TextView` reads `link_hover` since `0.12.0`; `Link` still reads neither.
- **A new platform-facts entry**, in the form of *platform-facts: a search match's
  emphasis*: the model states no look for a misspelled word (the underline's colour,
  wave and thickness), so gpui-component's is drawn in the editor's error colour (§4.2);
  what each platform draws is to be collected.
- **A new upstream entry:** a way to name a `Dialog` for assistive technology when its
  title is an element (`Dialog::title` names it only from plain text at `0.12.0`); the
  showcase's dialogs have none.
- **`*GPUI Kit 0.12.0 (<date>):*` check lines** on these nine open upstream entries (the
  ones the upgrade's sections touch; the backlog's other upstream entries are not
  re-read here), each after re-reading its subject at `0.12.0` / `0.3.15` / `0.1.20`: `Textarea` padding,
  the `Tabs` focus callback (the line restates the connector's probe as a zero-size
  child), `highlight_matches`, the `reduce_motion` getter, the `Settings` and dock
  splitter handle, `gpui-fast`'s `Window::painted_quads()`, `gpui-pre`'s rounded clip,
  `TextSystem::try_resolve_font` (which exists in neither core at these versions), and
  the editor's status colours. An entry `0.12.0` settles is closed.
- **KDE entries (Part 7).** The entries stay; each settled bullet gets a dated
  `*0.8.1 (<date>):*` line saying what settled it and where the evidence is
  (`docs/evidence/breeze-offscreen/2026-12-01/`), in the backlog's dated-line convention.
  - Under `### KDE: what 0.8.0's KDE unit left open (2026-11-23)`:
    - `S3 under another colour scheme` and `S4 in the view that has the focus`: settled,
      derived (§7.2).
    - `S1 for a horizontal bar and under right-to-left`: settled, measured (§7.1).
    - `L2's fill`: explained, not changed: Qt composites the 16-bit Inactive Highlight in
      16 bits, and an 8-bit colour reproduces it within one step.
    - `TintFactor` / `TitlebarIsAccentColored`: stays open, with its text corrected:
      Plasma's `applyScheme()` reads the two options and the colours before tinting from
      the colour scheme file that `[General] ColorScheme` names; `kdeglobals` holds its
      tinted results, and whether it carries the two keys is not established; applying an
      explicit accent as Plasma does needs the reader to read the scheme file.
    - The other bullets (`L4` beyond 7/3 px, reduced motion, a palette's Button set, the
      remaining uncited constants) are untouched.
  - Under `### KDE: what a Qt application under Breeze shows that native-theme does not
    (issue #4)`, entry **`A menu's shortcut text`**: the dated line says `kde-breeze` states
    `menu.shortcut` in four states (the label's colour at 0.7), which the egui connector's
    menu role and the gpui and iced showcases draw; it corrects the entry's "The model has
    no field for it in any state" (the field exists since `0.8.0`); the other platforms'
    shortcut colours (MAC-MN04, W1-048, MAT-M4) stay open.
- **A new upstream entry: `gpui-fast-macros 0.1.20` needs Rust `1.100`** (`str::trim_prefix`,
  `src/derive_inspector_reflection.rs:169`) and declares no `rust-version`, while
  `gpui-fast 0.1.16` to `0.1.19` accept it (`^0.1.17` and the like). So a fresh resolve of
  GPUI Kit `0.10.0` or `0.11.0` on GPUI Fast fails below Rust `1.100` (measured on
  `0.10.0` with Rust `1.95.0`); held at `0.1.19` it builds. The request: declare the
  `rust-version`, or keep such a change out of a patch release.

### 5.5 `CN/README.md`

Sections as they stand at `e8c07e7c4`:

- *What it does*, *Widget icons* and *Showcase*: the three "106" (`IconName`s, the icon
  gallery) after re-counting `gpui-kit-assets 0.12.0`'s `default-icons.txt` (106 at
  `0.11.0`; its `src/` is identical).
- *Theme-drawn widgets*: the sentence "with an `on_click` handler a clicked tab the bar
  clips is scrolled into view" becomes: a click focuses a tab and reveals it, with or
  without `on_click`. The table's `Checkbox`, `Radio`, `RadioGroup` row or the text under
  the table says that a `RadioGroup` is one Tab stop and the arrow keys move focus and
  selection in it.
- *Features & backends*:
  - the table: a `gpui-pre` row (default: yes; builds on upstream GPUI, `gpui-pre`), and
    the `gpui-fast` row reads "GPUI Fast (`gpui-fast` 0.1.20+) is the engine; with the
    default features off here and on gpui-kit, a desktop build holds no upstream GPUI";
  - the "GPUI backends" bullet: `gpui-kit 0.12.0`; the engine is a feature of gpui-kit,
    gpui-component, gpui-base and this crate; this crate's default `gpui-pre` turns on
    `gpui-kit/gpui-pre` and `gpui-component/gpui-pre`, its `gpui-fast` the two
    `gpui-fast` ones, and with both on GPUI Fast is the engine; an application that takes
    this crate with `default-features = false` names one of the two unless its own
    `gpui-kit` already turns one on with `component` (gpui-kit's defaults do); with the
    defaults off on both and `gpui-fast` named, the build holds no upstream GPUI on
    Linux, macOS and Windows (on iOS, GPUI Fast's own platform crate builds on it); `gpui-kit/gpui-fast` with gpui-kit's `component`
    feature still switches every crate without this crate's feature. One sentence: Linux
    `x11` (since gpui-kit `0.11.0`) and `web-threads` (`0.12.0`) are default features of
    gpui-kit, which this crate does not turn on; an application that turns gpui-kit's
    defaults off asks for what it needs there;
  - the "Keyboard focus" bullet: a click on a `TabBar` tab focuses it and, where the
    theme shows the ring for keyboard focus only, draws no ring.
- *Common recipes*, *Apply user overrides*: the alpha caps (0.3, 0.2 and 0.2) after
  re-reading `gpui-component 0.12.0 src/theme/schema.rs:1043-1074` (read the same on
  2026-12-01).
- (The Compatibility table and its sentence are §1.10's; the variants' hover label and
  the "Buttons" limit Part 3's; the switch's label side §4.9's.)

### 5.6 Version, `CHANGELOG.md`, `ROADMAP.md`

- **Version commit**, before the asset run: `0.8.1` in `Cargo.toml` (`[workspace.package]
  version`, `[workspace.dependencies] native-theme`),
  `connectors/native-theme-egui-widgets/Cargo.toml` (its `native-theme-egui` requirement)
  and `Cargo.lock`. The crate READMEs say `"0.8"` and stay.
- **`CHANGELOG.md`:** the entry is `## [0.8.1] - unreleased`. Where `main` holds an
  `## [Unreleased]` heading (the release script's entry), that heading becomes it and its
  compare link becomes `[0.8.1]: …/compare/v0.8.0...HEAD`; the release commit points it at
  `...v0.8.1` (Part 6, step 4).
  Under `### Changed`:
  - `native-theme` (`kde-breeze`): the scrollbar handle of a focused view, and of a
    focused view with the pointer on the bar, is derived from the view's focus colour over
    the window colour (0.35 and 0.5), so it follows a custom colour scheme, a palette and
    an explicit accent; `menu.shortcut` is stated at rest, hovered, pressed and disabled
    (the item label's colour at 0.7).
  - `native-theme-egui`: the menu role writes `visuals.weak_text_color` from
    `menu.shortcut(NONE).color` where the theme states it, which egui's menu shortcuts
    (and other weak text inside a menu) take.
  - `showcase-gpui` and `showcase-iced` draw `menu.shortcut` where stated.
  - `native-theme-gpui` requires GPUI Kit `0.12.0` (`gpui-pre 0.3.15`; on the `gpui-fast`
    feature GPUI Fast `0.1.20`) and **Rust `1.100.0`** (was `1.95.0`), which GPUI Kit
    `0.12.0` itself needs. Cargo keeps a GPUI Kit `0.10.0` application on
    `native-theme-gpui 0.8.0` through the `gpui-pre` pin (or pin `native-theme-gpui =
    "=0.8.0"`). GPUI Kit `0.11.0` has no matching release.
  - **Breaking:** the engine is a feature. `gpui-pre` is a default feature; an application
    that takes `native-theme-gpui` with `default-features = false`, and whose own
    `gpui-kit` does not turn an engine on with `component` (gpui-kit's defaults do), adds
    `gpui-pre` or `gpui-fast`. With the defaults off on the connector and on gpui-kit and
    `gpui-fast` named, a Linux, macOS or Windows build holds no upstream GPUI.
  - Enabling `gpui-kit/gpui-fast` with gpui-kit's `component` feature and without the
    connector's feature compiles again (`0.7.2`'s E0119 is gone).
  - A note for applications that stay on `native-theme-gpui 0.8.0` with its `gpui-fast`
    feature and a Rust below `1.100`: upstream's `gpui-fast-macros 0.1.20` needs Rust
    `1.100`, and a fresh resolve takes it; `cargo update -p gpui-fast-macros --precise
    0.1.19` holds the version `0.8.0` was verified with.
  - `widgets::TabBar` follows gpui-base: a left click on an enabled tab focuses it (the
    ring's rules by `focus_ring.trigger` are unchanged); `widgets::RadioGroup` is one Tab
    stop with arrow-key movement, as gpui-base `0.12.0`'s group.
  - `variants::bordered_button`, `default_button`, `ghost_button` and `toolbar_button`
    draw the label colour the theme states for the hovered button.
  - The empty widget icon no longer triggers gpui-component's missing-asset warning.
  - `showcase-gpui`: `Input::list`, spell checking, `LiveRegion`, sectioned `Settings`, a
    danger menu item, a labelled `Kbd` and `DiffSpanHighlight`; built without the
    `widgets` feature, its `Switch` follows `switch.label_side`; Widget Info for the
    pinned diff header, the hovered Markdown link, `GutterStyle`, the Linux title bar's
    button layout and corner, `Dialog` framing, focus and naming, the table header's
    corners, the window frame's shadow, the radio group's keys, Shift+F10 and
    `ScrollbarPlacement`.
  - Development: `scripts/check_widget_coverage.py` discovers `Element`-only widgets;
    `scripts/check_msrv_floor.sh`; `CN/clippy.toml` adds `DiffFile::excerpts` and
    `SliderState::mapping` (*as built*: and `StyledText::with_font_family_overrides`, and
    removes `RopeExt::char_at`, §5.1).
- **`ROADMAP.md`:** `## v0.8.1 — GPUI Kit 0.12.0 & KDE Breeze polish`, in the form of
  `v0.7.1`'s entry, after `## v0.8.0`.

**Part 5 is done when:** the planted-call counts hold, `cargo audit` passes, the
documentation checkers pass (`check_todo_citations.py` among them), and the three forms
are green.

---

## Part 6 — Stamps, visual assets and the release gates

In order, after Parts 1 to 5 and Part 7 are green on `v0.8.1-rc1`:

0. **Archive first.** The four documents (both rationales, this specification, the plan)
   move to `docs/archive/` with the archive index's entry, and every path that cites them
   follows, before any stamp is taken: the asset stamp hashes the crates' sources, so a
   citation re-pointed after the asset run would stale it. The documentation checkers
   pass.
1. **Before the capture:**
   - `scripts/update_compatibility.sh run` for all connectors (the version commit changed
     an egui stamp source): it records `docs/COMPATIBILITY.toml` (with
     `gpui-fast-scheduler`) and `CN/README.md`'s `compat:begin..end` line.
   - `cargo audit` clean.
   - The full `scripts/check_release.sh` with two warnings left: "Visual assets" (stale
     until step 2) and the standing "Outdated dependencies" (native-theme's own major
     moves, in the backlog's *Dependencies* entry); "Compatibility claims" is ok after
     the run above.
   - Push; CI green on Linux, macOS, Windows, the `msrv` job and GPUI Fast.
2. **Visual assets** (needs the maintainer's "capture now": the desktop unlocked and
   untouched until the run ends; the session's rust-analyzer stopped first, since the run
   rewrites `Cargo.lock`; the three showcases built beforehand):
   `scripts/generate_assets_release.sh`. It writes `docs/assets/PROVENANCE.toml` and ends
   with `update_compatibility.sh run`, whose stamp is the one committed. Commit the
   assets, both stamps and the READMEs it rewrote. Compare the captures with
   `e8c07e7c4`'s for:
   - seams along borders and rounded corners (split quads, `GP/window.rs:5159`) and the
     drop shadows' falloff (`gpui-pre-wgpu`'s `fs_shadow`);
   - text that wraps or measures differently (`gpui-pre 0.3.15 src/elements/text.rs:702-707`;
     the Markdown paragraph with inline code), and icons (`resvg 0.49`);
   - the Linux title bar: the button layout and the close button's hover corner;
   - the dialogs: a focus ring on the first control where the capture opens one;
   - the page tabs' trailing space, the Data table's header corners, the window frame's
     shadow;
   - the new parts: the Inputs page (`Input::list`, spell checking, below
     `PROBE_RATING`), the Feedback page (`LiveRegion`), the Layout page (the settings'
     headings), the Overlays page's menus (the danger item), the Typography page (the
     labelled `Kbd`, the span highlight on line 6 beside the decoration on line 7);
   - the `kde-breeze` Theme menu, in a run of its own in the same capture window (the
     asset run captures at rest only, and `e8c07e7c4` has no such capture): each
     showcase under `kde-breeze` light and dark with `--capture --open-menu theme
     --dump-layout <dir>/<kind>-kde-breeze-<variant>.json`, captured by a scratch script
     through `capture_showcase` of `scripts/capture_window.sh` (`--screenshot` works on
     macOS and Windows only), the capture and its offset written beside the dump as
     `.png` and `.offset`; `python3 scripts/check_showcase_parity.py menu=<dir>` passes
     (geometry), and the `Preferences…` shortcut's colour, which the elements file gives
     no sample, is read on the captures against `menu.shortcut(NONE).color`. The asset
     sources (`capture_window.sh` among them) are not edited for it.
   A difference that is not one of the changes this document describes is a finding:
   root-cause it and fix it on the branch, then make the assets again.
3. **The full release gate and CI:** the full `scripts/check_release.sh` again (every
   section: the GPUI Fast tests, `check_features.sh`, `check_widget_coverage.py`,
   `check_showcase_parity.py`, `check_todo_citations.py`, `cargo audit`, the docs.rs
   emulation, packaging). "Visual assets" and "Compatibility claims" print ok; the
   standing "Outdated dependencies" warning stays. The full
   run leaves the `msrv` checks to `--commit` and CI: CI's `msrv` job is green on the same
   commit. CI green. The merged documents branch `v0.8.1-docs`, its worktree and its
   build folder are removed.
4. **The builder stops here.** Dating `[0.8.1]` and the release commit
   (`chore(release): v0.8.1`, which also points the compare link at
   `compare/v0.8.0...v0.8.1`) are the maintainer's, or made on his word; on that commit
   the full `scripts/check_release.sh` (its stamp checks are hard once the entry is
   dated) and CI green; then `scripts/publish_release.sh` (`scripts/README.md`; on `main`
   since pull request #13, `cc48ac653`) checks them and CI and does the rest (`main`, the
   tag, the publish, the GitHub release, the branch). The script takes the GitHub
   release's `--title` and `--notes` file: the builder drafts them from the `[0.8.1]`
   entry for the maintainer's approval. The script accepts only today's date on the
   entry, so the release commit, its full check, CI and the publish fall on one day.

**Compatibility stamp versions:** the run records the newest compatible releases at run
time. A patch release newer than `0.12.0` / `0.3.15` / `0.1.20` that resolves and fails a
gate is a finding fixed on the branch, not a stamp edited by hand. A new minor GPUI Kit
release is not taken: it is the next upgrade.

---

## Part 7 — KDE Breeze (`native-theme`, the egui connector, the three showcases)

Every `native-theme` edit of this Part compiles on Rust `1.88.0` and changes no public
item; every `native-theme-egui` edit compiles on Rust `1.95`. A `platform-facts.md`
citation in `native-theme/src/presets/kde.rs` takes the section form
`platform-facts.md (§2.X)` (`scripts/check_preset_citations.py`). A citation of Breeze's
source takes the form and the pin the file's comments already use, after the builder has
read the lines in the kept copy (`todo_v0.7.3/leftovers/breeze-src-l/` in the
scratch-keep folder the header names); no line of that source is copied.

### 7.1 The evidence folder (`docs/evidence/breeze-offscreen/2026-12-01/`)

The measurements exist: `kde-probe-2026-12-01/` in the record folder holds the scripts, the text outputs and `RESULTS.md` of 2026-12-01, made on `breeze 6.8.3`,
`plasma-integration 6.8.3`, `qt6-base 6.12.0`, `pyside6 6.12.0`.

- Commit them as `docs/evidence/breeze-offscreen/2026-12-01/`, in the form of
  `2026-11-20/`: a `README.md` (the versions, the offscreen environment with its private
  configuration folders, how to run the scripts again; from `RESULTS.md`, with what each
  output file shows), the scripts, the text outputs. No images.
- Before committing, run the scripts once more and compare with the kept outputs. A
  difference is reported, not smoothed (the installed Breeze may have moved again; the
  README names the versions of the run that is committed).
- What the folder shows, and what §7.2, §7.3 and §7.6 cite it for:
  1. the scrollbar's 1 px line: at `x = 0` (vertical, left to right), `x = width - 1`
     (vertical, right to left), the top row (horizontal, both directions); its colour is
     `Text` at `frameContrast` over what lies behind (`#c6c8c9` / `#4c4e50` over `Window`,
     `#d3d4d4` / `#424445` over `Base`, light / dark);
  2. the handle's centre in five states for light, dark and a custom scheme, and the
     chain that reproduces all of them through `kcu_overlay`: `WindowText` from 0.5, the
     focus and hover colours from 1.0, times 0.7 off the bar or 1.0 on it, overlaid at 0.5
     over `Window`; the focused handle's colour is View's `DecorationFocus`;
  3. the menu shortcut's colour in four states: the item label's colour at a painted alpha
     of 178/255 (Breeze sets 0.7);
  4. `L2`: the measured fills (`#ecf5fb` light, `#16232b` dark) come out exactly from the
     16-bit Inactive Highlight composited in 16 bits; from the 8-bit colours the light
     one is one step off and the dark one exact;
  5. `MenuItemDrawStrongFocus=false`: a 1 px line under the hovered item's label.

### 7.2 The scrollbar handle (`native-theme/src/presets/kde.rs`)

Measured (§7.1, item 2): the focused view's handle is `DecorationFocus` at 0.35 over
`Window` with the pointer off the bar (`S3`: 1.0 × 0.7 × 0.5), and at 0.5 with the pointer
on the bar but off the handle (`S4` focused: 1.0 × 1.0 × 0.5), both with the focus
colour's outline. `0.8.0` holds `S3` as two constants, clears it under the system's
colours, a palette or an accent, and states no focused `S4`.

- **A constant** `SCROLLBAR_FOCUSED_HANDLE_ALPHA: f32 = 0.35`, its doc giving the chain,
  `platform-facts.md (§2.8)` and the evidence folder. The pointer-on-bar alpha is the
  existing `SCROLLBAR_HANDLE_ALPHA` (0.5).
- **`SchemeColors`:** `scrollbar_thumb_focused` stays, with Breeze's two measured constants
  (`#b1d9ef`, `#2a546b`); a new `scrollbar_thumb_focused_bar_hover: Option<Color>` holds
  `#96cfed` (light) and `#2f6888` (dark), the measured values, as constants in the same
  way.
- **`lay_system_over` and `lay_layer_3_over`** no longer clear
  `scrollbar_thumb_focused`.
- **`derive(c, s, rule)`**, beside `scrollbar_thumb_bar_hover` and with its guard: where
  `rule.given([s.window_bg, s.focus])` gives both inputs, `scrollbar_thumb_focused =
  overlay(bg, focus, SCROLLBAR_FOCUSED_HANDLE_ALPHA)` and
  `scrollbar_thumb_focused_bar_hover = overlay(bg, focus, SCROLLBAR_HANDLE_ALPHA)`; where
  it gives none and the rule is `Recompute::WhereEveryInputIsLaid`, both become `None`
  (the plain handle), so a system that states only one of the two inputs never pairs its
  focus colour with Breeze's stock window colour.
- **`scrollbar()`:** a rule `RuleSelector::on(WidgetState::HOVER_WITHIN)
  .except(WidgetState::UNFOCUSED_VIEW)` filling with `scrollbar_thumb_focused_bar_hover`
  where it is `Some`, keeping the base rule's focus-colour pen, placed before the
  `UNFOCUSED_VIEW`, `HOVER_WITHIN | UNFOCUSED_VIEW`, `HOVER` and `PRESSED` rules.
- **Docs that become false and are corrected:** the module doc's paragraph on the handle
  ("Under the system's colours, a palette or an explicit accent the …"), its precedence
  bullet, and its `S4` bullet under "Issue #4's states" ("the handle of a view without the
  focus…"), which now names the focused case too; `SchemeColors::scrollbar_thumb_focused`'s doc ("no derivation …
  reproduces"); `lay_layer_3_over`'s doc ("S3 is unstated"); `scrollbar()`'s doc, which
  also records the line's position for a horizontal bar and right to left (§7.1, item 1).
- **Tests (`native-theme/src/presets/kde/tests.rs`):**
  - the derivation reproduces Breeze's four constants from Breeze's own colours, to the
    byte (`#b1d9ef`, `#2a546b`, `#96cfed`, `#2f6888`), and the custom scheme's measured
    `#eaa3a3` and `#e88890` from `Window=#f0e0d0`, `DecorationFocus=#e03050`;
  - the existing `S3`, `S4`, layer-3 and custom-scheme tests assert the derived values
    under the system's colours, a palette and an explicit accent; a system that states no
    `window_bg` keeps the plain handle (`None`);
  - with `DecorationFocus` and `DecorationHover` distinct: `thumb(NONE)` is filled
    `overlay(window_bg, focus, 0.35)` with the focus pen; `thumb(HOVER_WITHIN)`
    `overlay(window_bg, focus, 0.5)` with the focus pen, not the hover pen; `thumb(HOVER)`
    and `thumb(HOVER | HOVER_WITHIN)` `overlay(window_bg, hover, 0.5)` with the hover pen;
    `thumb(HOVER_WITHIN | UNFOCUSED_VIEW)` `overlay(window_bg, window_fg, 0.25)` with the
    window-text pen; `dead_rules()` is empty.
- **`L2` (`list()`'s comment, the module doc, the doc of
  `a_hovered_row_in_a_view_without_the_focus_is_drawn_from_the_inactive_group`):** "a
  residual not explained" becomes the explanation (§7.1, item 4): Qt composites the 16-bit
  Inactive Highlight at 0.3 in 16 bits; the builder holds both in 8 bits, which gives the
  measured fill within one step. The texts' `#edf6fc / #16232a` are the test's floating
  compositing; through `kcu_overlay` at the stored values the light fill is `#edf6fc`
  against Qt's `#ecf5fb` and the dark one `#16232b`, exact: the texts no longer imply that
  both schemes are one step off. No value changes and no test asserts 0 steps.

### 7.3 `menu.shortcut` in `kde-breeze` (`native-theme/src/presets/kde.rs`)

Measured (§7.1, item 3) and read in Breeze's menu-item code (the accelerator is drawn at
painter opacity 0.7 in the label's role): the shortcut is the menu's font in the item
label's colour at 0.7.

- **A constant** `MENU_SHORTCUT_ALPHA: f32 = 0.7`, its doc citing Breeze's source (form and
  pin as the file's other citations), `platform-facts.md (§2.6)` and the evidence folder,
  and saying that Breeze's shortcut measures 178/255 where `translucent` stores 179.
- **`menu()`:** the empty rule set passed as `shortcut` to `MenuWidget::new` becomes: at
  rest `label(font, Some(translucent(c.window_foreground, MENU_SHORTCUT_ALPHA)))`; a
  `HOVER` rule with the same colour; a `PRESSED` rule with
  `translucent(roles.accent.foreground, MENU_SHORTCUT_ALPHA)`; a `DISABLED` rule with
  `translucent(c.disabled_text, MENU_SHORTCUT_ALPHA)`; in `item_label`'s order of
  precedence (`DISABLED` over `PRESSED` over `HOVER`). Each colour is the one `item_label`
  takes in that state: where `item_label` reads another field than named here, follow
  `item_label`.
- **Tests:** `menu.shortcut(state).color` equals `item_label(state)`'s colour at
  `MENU_SHORTCUT_ALPHA` for `NONE`, `HOVER`, `PRESSED`, `DISABLED` and
  `DISABLED | PRESSED`, on light, dark, a custom system, a palette and an explicit accent;
  `dead_rules()` is empty.
- **Golden snapshots:** regenerate (`NATIVE_THEME_UPDATE_SNAPSHOTS=1 cargo test -p
  native-theme --all-features`) and read the diff. In `kde-breeze.{light,dark}.json` only
  `scrollbar.thumb` (the focused pointer-on-bar rule) and `menu.shortcut` move. In the
  reader fixtures' snapshots (`native-theme/src/presets/kde/snapshots.rs`,
  `each_reader_fixture_s_theme_is_its_snapshot`, over `tests/fixtures/kde/*.ini`) the
  handle's fill at rest moves too, in every fixture that states both `[Colors:Window]
  BackgroundNormal` and `[Colors:View] DecorationFocus` (six of the seven; `minimal.ini`
  states no focus colour and keeps the plain handle): `0.8.0` cleared the focused handle
  there, and it is now derived. Anything else that moves is a finding.

### 7.4 (not built) `TintFactor` and `TitlebarIsAccentColored`

Deferred (the 0.12.0 rationale, K14). No `OsColors` field, no reader change, no `[WM]`
function restored. The backlog's bullet is corrected in §5.4.

### 7.5 Drawing `menu.shortcut` in the three toolkits

No public function is added to a connector. A preset that leaves `menu.shortcut` unstated
is drawn as in `0.8.0`.

- **`native-theme-egui`:**
  - The menu's cell (`src/style/cells.rs`) gains the shortcut's colour, in the type its
    other colours have, filled in `src/mapping/build.rs` from `menu.shortcut(NONE)`'s
    colour where stated.
  - `src/style/roles.rs`, the menu role: where the cell has it, `visuals.weak_text_color`
    is set to it; unstated, the base style's stays. egui's `Button::shortcut_text` draws
    its text weak (`egui-0.37.0/src/widgets/button.rs:253-260`).
  - `mapping.toml`: an entry `menu.shortcut(NONE).color`, verdict scoped, sink
    `visuals.weak_text_color` in the menu scope, with a probe colour. Its note starts with
    the prefix `mapping_tests.rs` requires of a model-only home ("a home of the 0.8.0 model
    alone: ") and says: egui holds one weak colour for a style, so the hovered, pressed
    and disabled shortcut colours are not mapped, and inside the menu's scope other weak
    text (`RichText::weak()`, a text field's hint) takes the colour too; an application
    gets it where it applies the connector's menu role.
  - `src/mapping_tests.rs`: `MODEL_ONLY` gains the home (100 to 101; 752 to 753 homes).
    `menu` belongs to the **Surfaces** group (`src/mapping_doc.rs`, `GROUPS`): its
    expected counts go from `[8, 62, 40, 16]` to `[8, 63, 40, 16]`; Chrome's stay. The
    doc comment of `verdict_totals_match_the_specification` follows (the model-only
    breakdown's scoped Surfaces count).
  - `src/mapping.md` is regenerated by the crate's ignored generator test (`cargo test -p
    native-theme-egui --lib -- --ignored regenerate_mapping_md`).
  - `showcase-egui`: where its Widget Info resolves the element's homes, the new home
    resolves (an arm, if it dispatches by match).
- **`showcase-gpui`:**
  - `SC/demo.rs`: the menu rows' look (`MenuRowsParts`, `MenuRowsLook`) holds the
    shortcut's colour at rest, hovered and pressed, each `menu.shortcut(state).color`
    where stated, else the row's text colour of that state (the fields the look already
    has, `active_text` for the pressed one). `MenuBar::popup` draws the shortcut `Kbd` in
    it: the rest or hovered colour by the row's highlight, the pressed one by
    `.group_active(MENU_ROW_GROUP, …)`; a `Kbd` built with `appearance(false)` ignores a
    style of its own, so the colour sits on an element around it. The element record
    (`THEME_MENU_PREFERENCES_SHORTCUT`) and the test probe `menu-row-shortcut-{name}`
    move onto the element that carries the colour, so a test reads the shortcut's own
    colour.
  - `SC/info/leaves.rs`: `chrome.menu.theme.preferences.shortcut` gains a line for
    `menu.shortcut(NONE).color` (the route: `MenuLook`, `MenuBar::popup`; the fallback
    where unstated); the pressed-label line no longer says the shortcut always takes
    `menu.item_label(PRESSED).color`.
  - `SC/tests.rs` (GPUI Fast, by the Standing constraint on glyph colours): on
    `kde-breeze` the `Preferences…` shortcut's glyphs are painted in
    `menu.shortcut(NONE).color` at rest, `(HOVER)` on the highlighted row and `(PRESSED)`
    while pressed; on a preset that states none (`adwaita`) in the row's text colour. The
    existing pressed-row test follows.
- **`showcase-iced` (`connectors/native-theme-iced/examples/showcase-iced.rs`):**
  - `tagged_entry`: where `menu.shortcut(NONE)` states a colour, the shortcut's `text`
    takes it explicitly; unstated, no colour is set and the row button's text colour
    applies as before.
  - Widget Info: the home's route line, and on the shortcut's note the limit: iced's
    `button` gives its status to its own text colour, not to a child with a colour of
    its own, so the shortcut keeps the rest colour while the row is pressed (where
    `0.8.0` let it inherit the pressed label's colour).
  - A test of the route: on `kde-breeze` the shortcut's colour is
    `menu.shortcut(NONE).color`; on a preset that states none, the row's.
  - *As built:* the iced contract lists the new home as unread
    (`connectors/native-theme-iced/src/contract/homes.rs`, `UNREAD_HOMES`: iced's menu
    style has no shortcut colour) and `contract-homes.toml` was regenerated (318 homes),
    which the iced showcase's gate requires.
- **`docs/showcase-elements.toml`:** `chrome.menu.theme.preferences.shortcut`'s `homes`
  gain `menu.shortcut(NONE).color`, and `model_only_homes` names it with its reason, as
  the file's header requires of a home with no `0.7.2` field.

### 7.6 The facts and the issue's rationale

- **`docs/platform-facts.md`:**
  - §2.6 (menu): a `shortcut` row. KDE: the menu's font in the item label's colour at
    0.7, in four states (`WindowText` at rest and hovered, `HighlightedText` pressed,
    Disabled `WindowText` disabled), citing Breeze's source and the evidence folder; the
    other platforms not collected, with their gap-map ids.
  - §2.8 (scrollbar): KDE's handle cell gives the chain (the focus colour starts at 1.0;
    0.35 off the bar, 0.5 on it, over `Window`; the focus colour is View's
    `DecorationFocus`) and cites the folder; the track cell says the line's position is
    measured for a horizontal bar and right to left.
- **`docs/issues/0004_kde-leftovers-rationale.md`:** a dated `*0.8.1 (<date>):*` note on
  `L2`: explained as §7.2 says, one step from Qt's pixel, no value changed; and one on
  the scrollbar handle and the shortcut, settled.

**Part 7 is done when:** `cargo test -p native-theme --all-features` passes with the
regenerated `kde-breeze` snapshots; `python3 scripts/check_preset_citations.py` passes;
the egui connector's mapping, contract and probe tests pass; the iced connector's and its
showcase's tests pass, its contract's walk listing the new home; the gpui connector and its showcase pass in the three forms with
both claim gates; `scripts/check_connector_parity.py`, `scripts/check_showcase_parity.py
--self-test` and `scripts/check_todo_citations.py` pass. The `msrv` checks are the
unit's gate's (`check_release.sh --quick` and `--commit` run them).

---

## Out of scope (do not add)

- New fields in `native-theme`'s model or readers (an editor gutter, a diff highlight, a
  search match, a spelling or line-decoration colour, a settings heading; `OsColors`
  fields for the scheme's tint and title-bar options).
- New public functions in any connector (`geometry::scrollbar_gutter_for`,
  `geometry::editor_gutter`, a mapping for `Switch::label_side`, anything for `LiveRegion`, a
  public helper for `menu.shortcut` or `dialog.icon.size`).
- An `x11` or `web-threads` Cargo feature on `native-theme-gpui`.
- Using gpui-base's hidden `A11yDisabledExt`, or `App::text_scale_factor`.
- Raising the `rust-version` of `native-theme`, `native-theme-build`, `native-theme-iced`
  or the egui connectors; moving `native-theme` to `notify 9.0`.
- A platform spell checker in the showcase.
- Showcase samples for `SettingsState`, `TabBar::context_menu`, `Popover::boundary`,
  `ValueMapping`, line decorations, spacer rows, gutter side and order, `DiffFile::excerpts`,
  `Diff` pointer links, a custom-coloured `GutterStyle`, a left scrollbar, `DockArea`'s
  hidden hairline, `SelectableText::reveal_range`, programmatic folding buttons.
- Refactoring `SC/app.rs` `Showcase::rearrange` to `ResizablePanel::visible`.
- A redesign of the line-number citation gates.
- Dropping `chrono` from `Cargo.lock`.
- KDE: an explicit accent under a tinting scheme (`TintFactor`,
  `TitlebarIsAccentColored`, the accent kernel's `[WM]` function); reading or watching
  `breezerc`; the showcases reading `dialog.icon.size`; the table's vertical padding;
  the other platforms' `menu.shortcut` values; reduced motion on KDE; a palette's Button
  set; the remaining uncited `kde.rs` constants; a stored value changed to hit `L2`'s
  pixel.
