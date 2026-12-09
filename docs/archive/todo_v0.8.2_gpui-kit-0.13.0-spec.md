# v0.8.2 (GPUI Kit 0.13.0): specification

Status: written 2026-12-09 from the rationale, from a fact sheet of the code as it is on
`v0.8.2-rc1` at `6feaebdec`, and from the trial build of that day; reviewed once that day in
two parts (`doc-review`), the findings applied; then checked with the rationale and the plan as
one batch (`design`), its corrections applied; checked again that day against the screen (the
two looks and a page comparison, rationale §1.7), which added the rule on the connector's own
cited lines, U2's changes 9 and 10, U3's change 9, the last look, and corrected K's step 4;
then the line map was made and eleven probe tests on six questions were run on the trial branch (rationale §1.8),
which turned stops of U3, U4a and U4b into facts and corrected three statements (the
sidebar's Tab stops, the revealed tint's test, the description list's figure); those parts
were reviewed once more (`doc-review`), the findings applied; checked once more after the compaction. Approved by the maintainer on 2026-12-09. Built
that day (the audit repair `d5c1c4dd5`, then U1 `dc186359d` to the reviews' fixes, head
`d527d0bea`) and checked against the build on 2026-12-09: what the build did otherwise than
written below is marked *As built*. It states
what the rationale decided, unit by unit; the reasons are the rationale's.

The rationale is `docs/todo_v0.8.2_gpui-kit-0.13.0-rationale.md` (decisions H1 to H15; rows 1 to
25 of its §1.3, with 17b; statements S1 to S15 of its §1.4). The plan,
`docs/todo_v0.8.2_gpui-kit-0.13.0-plan.md`, orders the units and holds their gates, reviews and
sessions. This specification covers the GPUI Kit move alone. The release's dependency refresh,
the version commit V and the close-out K are the egui move's
(`docs/todo_v0.8.2_egui-0.38-spec.md`, "K — the close-out"); the section "K — this move's
share of the close-out" here adds this move's share to K's steps.

## Part A. What holds for every unit

**Names.** `CN` is `connectors/native-theme-gpui`; `SC` is `CN/examples/showcase-gpui`. `GC13`,
`GB13`, `GK13` are the `src/` folders of gpui-component, gpui-base and gpui-kit `0.13.0` in
Cargo's registry (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`); `GP16` is
`gpui-pre-0.3.16/src`, `GF22` is `gpui-fast-0.1.22/src`; `GC12` and the like are the versions
before. Upstream lines carry their version. Repository files are cited by path and item, never by
line. `<record>` is `todo_v0.8.2_gpui-kit-0.13.0-plan/` in
`/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/` (outside the
repository). `<facts>` is `<record>/facts/`: `code-facts.md` (the code as it is, quoted, in 13
numbered points), the four upstream fact files (`facts-gc.md`, `facts-gb.md`,
`facts-gpui-pre.md`, `facts-gpui-fast.md`), `facts-backlog-and-versions.md`. `<trial>` is
`<record>/trial/` (`report.md`, `port.diff`, every output). `<work>` is the plan's work folder.
"The three forms" are the connector on the default engine (`--features native,watch`), on GPUI
Fast (`--features gpui-fast,native,watch`) and on gpui-pre alone (`--no-default-features
--features gpui-pre`); tests run the last form on the library only, clippy runs all three with
`--all-targets`, as `scripts/check_release.sh` does. The connector's doctests are run with
`--features native,watch`: the README's examples are compiled only with `watch` on. "The gates" are the two claim gates of `CN/src/showcase.rs`,
`every_colour_claim_is_read_at_the_line_it_cites` and `every_prose_citation_still_exists`.

**How to read a section.** *Starts from*: the commit the unit builds on. *Files*: what the unit
changes. *Changes*: numbered; each names the file and the item, the result, and in brackets the
decision it comes from. *Done when*: the tests and commands that prove it. *Stops*: when the
unit stops and reports. *Not here*: what another unit holds.

- The brief is the unit's section, these rules and the points of `code-facts.md` the section
  names. Spawn no sub-agents; long commands in the foreground, one report at the end; no search
  of the whole file system (`find /` included), nothing outside the named paths; no content a
  hook refused written another way; `.rs` files changed only with the edit tools; no `unsafe`,
  no panic-prone code, no invented value, no code from LGPL sources.
- Tests: the named tests of what the unit changes, through `slot.sh` and `lowprio.sh` in the
  plan's work folder (the brief gives their absolute paths), and the unit's *Done when* as its
  last step. No workspace suite, no gate: the gate is the orchestrator's.
- Nothing of the trial is applied as a patch. `<trial>/port.diff` is read for what compiled; the
  forms this specification states are built. The same holds of the probe tests on the trial
  branch (`trial/gpui-kit-0.13`, commit `479cf4b43`: the tests named `probe_…` and their
  helpers at the end of `SC/tests.rs`, read with `git show 479cf4b43:<path>`;
  what each found is `<trial>/probes.md`): a section that names one says what it showed, and
  the unit writes its own test in the form the section states.
- A test that fails because upstream changed gets its decided form, stated in the unit's
  section. An expected value is read from the theme, from upstream's own constant or from this
  specification, never written as a literal that only repeats what the test saw.
- A decision this document does not make is a stop: report it, do not choose.
- Citations [H12]. A new citation of an upstream line names the `0.13.0` (or `0.3.16`,
  `0.1.22`) file and a symbol, or a line of that version. In Widget Info, where the gates read
  the line in the version the lock resolves, the line is `0.13.0`'s; where such a citation
  carries a version in its text and its line is re-pointed, the version becomes the one read.
  A comment or document outside Widget Info that cites an upstream line with an earlier
  version is left as it is: it is true of the version it names. It is rewritten only where a
  section here says so.
- The connector's own cited lines [H12]. The showcase also cites lines of `CN/src`
  (`native-theme-gpui/colors.rs:<line>` and the like): in `SC/info/`, where the gates read
  them in the working tree, and in `SC/tests.rs`, where tests hold the citation an info must
  carry. A unit that adds or removes a line above a cited line in a file of `CN/src`
  re-points what it moved, in both places and in the same commit: the line cited before the
  unit (`git show <the unit's start>:<path>`) is found in the file as the unit leaves it, and
  the citation takes that line's number; where the unit changed the cited line itself, the
  claim is read again against the new code. Until U3 the gates fail on upstream lines; no
  claim or citation of `native-theme-gpui/` may be among the failing ones at any unit's end,
  and no test may fail on an expected citation.
- Widget Info is written as the files around it are: `claim(role, field, value, cited_at)` for a
  colour, `.config`, `.not_themeable` and `.instance` for the rest, each `what` a string
  literal (`code-facts.md`, point 6). A new sample is built in `SC/demo.rs`, reports itself with
  `.info(ui, id, …)` and carries the same id as its `debug_selector`; an id a test reads is a
  `pub(crate) const` in `SC/main.rs` (`code-facts.md`, point 9). A sample that only the gpui
  showcase has gets no entry in `docs/showcase-elements.toml` or
  `docs/showcase-exceptions.toml`.
- A test that reads a text's colour is `#[cfg(feature = "gpui-fast")]` and opens its window
  over the `PaintedGlyphs` text system, as `the_kbd_label_paints_its_text_in_muted_foreground`
  does (`code-facts.md`, point 7). A test that reads a fill or an edge runs on both engines.

## U1 — the move, mechanical part

**Starts from:** `v0.8.2-rc1` with the plan's P1 made: the three documents committed, and the
audit repair of change 1 committed by the orchestrator.

**Files:** `Cargo.lock`; `CN/Cargo.toml`; `CN/README.md`; `CN/src/icons/widget.rs` (the doc
example); `CN/src/compat.rs` (one doc comment); `SC/main.rs`; `SC/tests.rs`; `SC/inspector.rs`
(one doc); `scripts/check_release.sh`; `scripts/check_msrv_floor.sh`;
`scripts/check_features.sh` and `scripts/README.md` (one example each); `.cargo/audit.toml`.
`code-facts.md`: points 1 and 12.

**Changes:**
1. **The audit repair, made before this unit as a commit of its own (the plan's P1; stated
   here so that the unit knows the lock it starts from).** `cargo update -p serde -p serde_core
   -p serde_derive -p serde_json`. Expected: the three `serde` crates at `1.0.230`, `serde_json` at `1.0.157`
   or newer; nothing else moves. `cargo audit` then reports none of RUSTSEC-2026-0649, -0650,
   -0659 and no yanked `serde`. What moved is in the report. The same commit brings the four
   entries of `CACHE_REVIEWED_REGISTRY_CODE` (`scripts/check_release.sh`) to the versions
   taken: the gate's step cache refuses every reach that holds a build script or procedural
   macro the list does not name, so without it native-theme's cached steps would run in full
   at every gate until the close-out. Their build code was compared with the reviewed
   versions on 2026-12-09 (`<trial>/serde-build-review.md`: no new program, file or variable
   outside the list's comment; `serde_json` now writes two files into `OUT_DIR`); a version
   newer than those read is compared the same way first. The GPUI closure of change 3 moves
   no package the list names. [H13]
2. **The manifest.** `gpui-component`, `gpui-base`, `gpui-kit` (both the dependency and the
   dev-dependency) to `0.13.0`; `gpui` (package `gpui-pre`) to `0.3.16`. `rust-version` stays
   `1.100.0`. The comments that explain them are brought to what holds now: the exact pin
   upstream makes is `=0.3.16`; the code and tests are of `0.13.0`; gpui-pre `0.3.16` and
   gpui-fast `0.1.22` each ask `image` `0.25.1` and up; the engine's `cfg` lines the
   `gpui-pre` feature's comment cites are `gpui-kit 0.13.0 src/lib.rs:103-106`; and the
   minimum Rust's comment states the measurement of 2026-12-09 on the `0.13.0` closure:
   `1.100.0` builds both engines; `1.99.0` stops at `gpui-pre-macros 0.3.16` (E0658,
   `trim_prefix_suffix`, `src/derive_inspector_reflection.rs:169`), and GPUI Fast alone also at
   `gpui-fast 0.1.22` (`drop_guard`, `src/app.rs:10`). [H1, H2]
3. **The lock.** `cargo update -p gpui-kit -p gpui-component -p gpui-base`, each held with
   `--precise` at the trial's version where a newer patch has appeared since (gpui-kit,
   gpui-component, gpui-base `0.13.0`; gpui-pre `0.3.16`; GPUI Fast `0.1.22`): this
   specification's lines are of those versions, and a newer patch is the refresh's, in K. A
   package that the update takes at a newer patch, the GPUI Fast crates included, is set back
   with `cargo update -p <package> --precise <the trial's version>`.
   Expected: the moves of `<trial>/update-1.txt`. The report lists every difference from that
   file. [H1]
4. **The showcase's window** (`SC/main.rs`, the `run` closure; `code-facts.md`, point 1). The
   builder passed to `gpui_kit::open_window` captures a clone of the arguments (`CliArgs` is
   `Clone`) and nothing borrowed. The returned task is awaited in a task spawned from the
   application and detached. What follows the call today runs there, in today's order and with
   today's conditions: on an error, `cli::refuse` with today's message; then, inside one
   application update, the window's name, the layout dump and the held pointer; then, outside
   any update, the macOS size nudge (both calls, under its `cfg`, with its comment brought to
   say where it now runs and why); then, inside a second update, the activation and the
   screenshot with its macOS font-name lines. The work is in functions of their own where that
   keeps `main` readable. No Linux build compiles a line under `#[cfg(target_os = "macos")]`,
   and the gate checks nothing of the gpui showcase for another target, so the first compile
   of such a line is CI's macOS job at the first push. Two things keep that job from finding
   what Linux could have found: the font-name lines, which use nothing that only macOS has,
   stand under `if cfg!(target_os = "macos") { … }` in place of the attribute, their body
   unchanged, so every build type-checks them where they now stand; and the two nudge calls,
   whose function exists on macOS alone (`tools/showcase-support/src/capture.rs`), stay under
   the attribute as they are, two statements that use nothing of their surroundings. [H3]
5. **The tests' window** (`SC/tests.rs`, `open_set_up`). The task `gpui_kit::open_window`
   returns is driven with `cx.foreground_executor().block_test(…)`; the result is unwrapped by
   the line that is there today, kept as it is. [H3]
6. **The two doc examples** (`CN/README.md`, *Quick start*; `CN/src/icons/widget.rs`, the
   example in `WidgetIcons`' doc). In place of the `let opened = …; if let Err(error) = opened`
   lines:

   ```rust
   let opening = gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| MyView));
   cx.spawn(async move |_| {
       if let Err(error) = opening.await {
           eprintln!("could not open the window: {error}");
       }
   })
   .detach();
   ```

   Imports are added only where the doctest needs one. The README's *Setup rules* gain one
   item after "Open windows with `gpui_kit::open_window`": the call returns a task; await it or
   detach it, since a pending task that is dropped cancels the window; the builder is `'static`
   and cannot borrow locals. [H3]
7. **The README's versions** (`code-facts.md`, point 12): the *Compatibility* table's rows for
   `gpui-component`, `gpui-base`, `gpui-kit` (`0.13.0`) and `gpui-pre` (`0.3.16`); the GPUI Fast
   sentences and the features table's engine row (`0.1.22`, which `gpui-kit` `0.13.0`
   requires); the quick start's dependency lines and the sentence after the *Setup rules* that
   names `gpui = { package = "gpui-pre", version = "0.3.15" }`; "GPUI backends: gpui-kit
   0.13.0"; and, in the engine paragraph, the helper crate named as an example of what GPUI
   Fast keeps: `gpui-pre-collections` left the lock, `gpui-pre-util` stays. The same example in
   `scripts/check_features.sh`'s header comment and in `scripts/README.md` is corrected with
   it. The "Verified against" line between the `compat` markers is not touched: the compatibility run
   writes it, in K. [H14]
8. `CN/src/compat.rs`, the doc of `dependency_on`: the two shapes it shows name `0.13.0` and
   `0.3.16`. [H14]
9. `scripts/check_release.sh`: the comment and the printed line that name GPUI Kit `0.12.0` and
   `=0.3.15` name `0.13.0` and `=0.3.16`. `scripts/check_msrv_floor.sh`: its comment names
   gpui-component `0.13.0` and the measurement's date, 2026-12-09 (it still forces
   `notify-types` above the floor; the trial's floor check refused that crate alone). [H14]
10. `.cargo/audit.toml`: the entry for `chrono` (RUSTSEC-2026-0543) is removed, once `cargo
    tree -i chrono` shows the crate is gone; the four other reasons that name GPUI Kit versions
    are written again from `cargo tree -i <crate>` on the new lock. An entry whose crate the
    new lock no longer holds is removed the same way. [H13]
11. `SC/tests.rs`, `the_fallback_stack_copy_is_gpuis`: its table holds `("gpui-pre", "0.3.16",
    264, 275)` and `("gpui-fast", "0.1.22", 265, 276)`, and its doc names those versions and
    ranges; the doc of `GPUI_FALLBACK_STACK` in `SC/inspector.rs`, which cites the same lines,
    follows. The list itself is unchanged upstream. [H12] *As built:* the same doc's lines of
    `font_name_with_fallbacks` were brought to gpui-pre `0.3.16` `:1283-1288` and GPUI Fast
    `0.1.22` `:1275-1280` too (`dc186359d`).

**Done when:**
- `cargo check -p native-theme-gpui --all-targets` in the three forms and with GPUI Fast alone
  (`--no-default-features --features gpui-fast`), and `cargo check --workspace --all-targets`:
  no error, no warning.
- `cargo clippy -D warnings` in the forms `scripts/check_release.sh` uses for the connector.
- `cargo test -p native-theme-gpui --doc --features native,watch`: all pass (the trial: 22
  passed, 1 ignored).
- The connector's tests, without fail-fast, in the release check's forms: the failing tests
  are exactly `mapping::observer_tests::theme_change_caps_the_three_without_the_restore`
  (U2's), the gates (U3's) and, on GPUI Fast,
  `widgets::tests::upstreams_band_shows_after_a_key_only_where_the_theme_says_so` (U2's). The
  two `compat` README tests and `the_fallback_stack_copy_is_gpuis` pass.
- `cargo audit` passes. `cargo +1.100.0 check -p native-theme-gpui --locked` passes on both
  engines.

**Stops:** the lock cannot be held at the trial's GPUI Kit, gpui-pre and GPUI Fast versions; a
compile error that is not the asynchronous `open_window`; a failing test outside the
named set; an `.rs` edit a hook refuses.

**Not here:** every statement about focus, the cap, images and popups (U2, U3); the claims'
lines (U3); `docs/COMPATIBILITY.toml` (K).

## U2 — the connector: the focus fallback, the restore, its documents

**Starts from:** U1's commit.

**Files:** `CN/src/widgets/mod.rs`, `checkbox.rs`, `switch.rs`, `separator.rs` (one doc),
`tests.rs`; `CN/src/colors.rs`;
`CN/src/lib.rs`; `CN/src/mapping.rs`; `CN/src/mapping/observer_tests.rs`; `CN/src/icons.rs`;
`CN/README.md`; and in `SC/info/*.rs` and `SC/tests.rs` the line numbers of change 10 alone.
`code-facts.md`: points 2, 3, 4, 10.

**Changes:**
1. **The fallback trigger.** Two `OwnTrigger::AnyFocus` arguments become
   `OwnTrigger::KeyboardOnly`: the one in `checkbox.rs` (`Parts::render`, which the check box
   and the radio share) and the one in `switch.rs`; the slider's stays. `OwnTrigger`'s docs say what holds at `0.13.0`: `AnyFocus` is the slider's
   (`gpui-component 0.13.0 slider.rs:240`); `KeyboardOnly` is the tab's and, since `0.13.0`,
   the check box's, the radio's and the switch's (`styled.rs:255-257`, `is_focus_visible`;
   `checkbox.rs:292`, `radio.rs:191`, `switch.rs:191`). Every doc comment of `CN/src/widgets/`
   that says when a theme-drawn check box, radio or switch rings says: for a focus that
   followed a key press where the theme says keyboard only or states no trigger; on any focus
   where it says always. [H5, item 1]
2. **The tests of the fallback** (`CN/src/widgets/tests.rs`; the table in `code-facts.md`,
   point 2). A test that focuses a theme-drawn check box, radio or switch without a key, under
   a ring whose trigger is unstated, and expects the ring, presses a key first
   (`a_key_that_moves_no_focus`): the adwaita branch of
   `every_focused_control_draws_the_ring`, `a_focused_control_draws_a_next_themes_ring`
   (whose doc no longer says adwaita rings on any focus),
   `a_part_that_states_its_own_ring_draws_it` and
   `a_mixed_box_draws_the_ring_stated_for_the_indeterminate_state`, in each window they open,
   for every control whose ring states no trigger (a patched ring without one, and the
   unpatched radio and checked box, which take the global ring).
   `a_part_that_states_no_ring_or_one_gpui_cannot_draw_draws_none` presses the key first in
   both of its loops too: it expects no ring, and without the key the fallback alone would
   give that, whatever the patch states. `a_control_focused_without_a_key_shows_no_ring_where_the_theme_says_keyboard_only`
   asserts, for the unstated trigger: no ring on the check box and the switch without a key, a
   ring on both after a key, and a ring on the slider without one. The tab bar's and the
   slider's own tests are not changed. [H5, item 1]
3. **The band's test** (`upstreams_band_shows_after_a_key_only_where_the_theme_says_so`).
   Under kde-breeze, in place of the one step "a mouse move" on the switch:
   - with the switch focused by Tab: after a pointer move `Theme::focus_ring` is still on and
     no band is painted, with a comment that this is upstream's rule for a switch
     (`gpui-component 0.13.0 styled.rs:255-257`);
   - with the text field focused by a key (Shift+Tab or Tab, whichever reaches it): the band is
     painted round the field, and after a pointer move the flag is still on and the band is
     still round the field.
   The test's other steps and its adwaita parts stay. Its doc says which controls the plugin
   still decides for. [H5, item 4] *As built:* the text field's step stands at the end of the
   kde-breeze part, reached by a second Shift+Tab, so that the unchanged step that clicks into
   the field again still holds (`0fdd55081`).
4. **The focus documents.** `colors.rs`, `focus_band`; `lib.rs`, `FocusBand`; and the three
   docs that read "Whether gpui-component's focus band is on for any focus" (a field doc in
   `lib.rs`, one in `colors.rs`, and `focus_band_of`'s in `mapping.rs`): gpui-component draws the band on any focus round a text field,
   a `Select` and a `Combobox`, and since `0.13.0` round a `Button`, `Checkbox`, `Radio`,
   `Switch` and `Toggle` only while the last input was the keyboard; the plugin is what keeps
   the first three without a band after a click under a keyboard-only theme. No code of the
   plugin or of `focus_band` changes. [H5, item 2]
5. **`selection` leaves the restore** (`colors.rs`; `code-facts.md`, point 4).
   `SELECTION_ALPHA_CAP` is removed. `CappedNatives` holds `list_active` and `table_active`;
   `capped_natives_of` takes the selected row's colour alone, and its caller in `mapping.rs`
   follows. `restore_capped` restores those two. The docs of these items, of
   `repair_base_palette` and `restore_capped_colors` (`lib.rs`) and the paragraph of
   `mapping.rs` on why the colours are written directly say: since gpui-component `0.13.0` a
   `selection` the config states is kept as given (`theme/schema.rs:1069-1079`);
   `list_active` and `table_active` are capped at 0.2 whenever a `ThemeConfig` is applied
   (`:1057-1067`), a colour the config states included. The same is said wherever else a doc
   or comment of `CN/src` counts three restored colours or names `selection` among them:
   the public `apply`'s doc (its step on the restore, with "0.3, 0.2 and 0.2"), and
   `install_observer_once`'s doc and comment in `lib.rs`. The restore still writes through
   `Theme::update`, as today, so the observers are notified as often as before and the
   tests' delivery counts hold; its doc's reason is brought to what holds without
   `selection`: `Theme::update` keeps the tokens in step and ends in `sync_base`. [H7]
6. **The restore's tests.** `colors.rs`: `capped_natives_are_the_colours_to_theme_assigns` and
   `restore_capped_undoes_the_cap_and_nothing_else` cover the two colours.
   `observer_tests.rs`: `theme_change_caps_the_three_without_the_restore` becomes
   `theme_change_caps_the_two_without_the_restore` and asserts, for each preset it runs, that
   after `GpuiTheme::change` `selection` is the native colour as given and that `list_active`
   and `table_active` hold the cap; `a_mode_switch_restores_the_three_capped_colours` becomes
   `…_the_two_capped_colours`; the helpers `three`, `natives` and `assert_three` hold two
   colours and are named for it; `tahoe()`'s precondition names a row colour the cap changes.
   `a_value_equal_to_the_cap_is_replaced` writes `list_active` at the cap of 0.2 where it
   writes `selection` at 0.3 today. A test that compares `selection` after a change under an
   installed theme compares it with the native colour. The two tests
   `a_mode_without_a_stored_variant_keeps_upstreams_colours_…` are not changed: no config
   states a `selection` there, and upstream still caps its own fallback at 0.3
   (`theme/schema.rs:1076-1079`). [H7] *As built* (`0fdd55081`): the helpers are `two`,
   `two_natives` and `assert_two`, with `selection_of` and `assert_selection` for the
   `selection` checks; a helper `selection_and_two` keeps the three colours for the two
   unchanged `a_mode_without_a_stored_variant_…` tests.
7. **The README** (`code-facts.md`, points 3, 4, 5, 10):
   - *What it does*: "uncapped `list_active` / `table_active` alphas" (no `selection`).
   - *Keyboard focus* (Features & backends): the plugin keeps gpui-component's band off a
     clicked text field, `Select` and `Combobox` under a keyboard-only theme; gpui-component's
     own `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` show their focus look only after
     a key press, under every theme; the theme-drawn `Checkbox`, `Radio` and `Switch` ring by
     the theme's trigger, and for a focus that followed a key press where it states none; the
     theme-drawn `Slider` rings on any focus where it states none. *As built:* "only while
     the last input was the keyboard, under every theme (see *Limits*)", in place of "only
     after a key press", which said less than *Limits* (R1, `0b837f963`).
   - *Apply user overrides*: the connector keeps `list_active` and `table_active` where they
     hold the alpha cap of the native colour (0.2); `selection` is not named.
   - *Limits*, the first bullet: the unchecked border of gpui-component's check box and radio
     takes `muted_foreground`. [H6]
   - *Limits*, "Focus look": what is drawn is as today; when: a text field, `Select` and
     `Combobox` on any focus, the band while `Theme::focus_ring` is on; a `Button`,
     `Checkbox`, `Radio`, `Switch` and `Toggle` only while the last input was the keyboard: not
     at a click, also under a theme whose ring shows on any focus; at the next key press,
     whichever way the focus arrived (under a keyboard-only theme the 1 px line or border in
     `ring` then, since the band is off for a focus that arrived by a click); and no longer
     once the pointer moves. [H5, item 3]
   - *Role icons & custom icons*, the note on `App::drop_image`: since gpui-pre `0.3.16` and
     GPUI Fast `0.1.22` gpui frees an image's atlas tiles once its last handle is dropped and
     no frame paints it; `App::drop_image` frees them where a handle is kept: at once where
     no frame paints the image, else once frames stop painting it. [H15]
8. `CN/src/icons.rs`, the module doc's paragraph, `to_image_source`'s "# Memory" section and
   `rgba_to_render_source`'s doc: the same statement, with a `0.3.16` and a `0.1.22` citation
   (`window.rs`, `WindowImageAtlasCache`) in place of "nothing releases it on its own". [H15]
   *As built:* the module doc also says that a kept image's tiles go when the window's tiles
   that no frame paints pass 64 MiB (`MAX_INACTIVE_IMAGE_ATLAS_BYTES`): without it, "held
   until `App::drop_image`" was false (R1, `0b837f963`). `rgba_to_render_source`'s
   `image_cache.rs` lines name their versions, and two unversioned `drop_image` line
   citations went with the rewritten statement.
9. `CN/src/widgets/separator.rs`, the doc of `Separator::vertical`: the line is as tall as
   its container's height, so in a row whose height comes from its content it takes no height
   unless it, or a box round it, stretches to the row (`self_stretch`); gpui-component's own
   vertical separator is `h_full` too. Measured on GPUI Kit `0.12.0` and `0.13.0` alike
   (rationale §1.7). No code changes; one claim of `SC/info/` cites a line of this file, and
   change 10 covers it. [H14]
10. **The connector's own cited lines** (Part A) [H12]. The showcase cites lines of the files
   this unit changes (counted on `v0.8.2-rc1`). In `SC/info/`: 134 of `CN/src/colors.rs`, 50
   of `widgets/checkbox.rs`, 26 of `widgets/switch.rs`, 7 of `mapping.rs`, 4 of
   `widgets/mod.rs`. In `SC/tests.rs`, as expected citations (`checkbox_homes`,
   `switch_homes`, `ring_findings`' expectation, the `stated_homes` of
   `a_switchs_info_reads_its_label_at_its_own_homes`, and one doc comment): 35 of
   `widgets/checkbox.rs`, 28 of `widgets/switch.rs`, 2 of `widgets/mod.rs`. The one citation
   of `widgets/separator.rs` (`SC/info/layout.rs`, its line 32) stands above change 9's doc
   and does not move. Every one of
   them that changes 1 to 9 moved takes its new line, in both files; nothing else of
   `SC/info/` or `SC/tests.rs` is changed here. A claim whose cited line no longer holds the
   claimed token is a stop.

**Done when:** `cargo nextest run -p native-theme-gpui --lib` in the three forms: the gates
alone fail, and no claim they list is one `at native-theme-gpui/…`: in the default form
their "N of M" lines and their entries are those of `<trial>/claims-colour-default.txt` (112
of 1008) and `<trial>/claims-prose-default.txt` (22 of 1365), all of upstream files. `cargo clippy -D warnings` in the three forms. `cargo test -p native-theme-gpui
--doc --features native,watch`. The showcase's tests are run once on each engine, without
fail-fast, and the failing ones are listed by name in the report: none may fail on a citation
of `native-theme-gpui/`, and each must be one whose
statement U3's section rewrites.

**Stops:** under an installed theme `selection` is not the native colour after a theme change
on some path the observer tests run (upstream then caps it there, and H7's premise is false); a theme-drawn control's
test that fails for a reason other than the fallback; the band is not painted round the text
field after a key focus in the test window.

**Not here:** the showcase's Widget Info on focus and on the border, and every upstream line
it cites (U3); `docs/todo.md` (U5).

## Z — the line map (no cargo)

**Made on 2026-12-09**, before the build, since U3's size rests on it: `<work>/z/line-map.md`.
139 rows (the 112 colour claims; 27 ranges of the 22 prose citations): 134 moved, 5 changed,
none gone, none left unsettled. The changed rows are the three border claims below and the
two notes of `SC/info/leaves.rs` on the list header's hover and press fill, whose cited range
of `render_th` grew by three lines for `th_bg` and whose statement holds. The map also names
what the gates did not list and U3 re-points with the rest: a second range in a note the
gate flagged for its first (`select.rs:596-598`, now `597-599`), and the notes that carry a
version word in their text (`diff/mod.rs`, `select.rs`). What follows is the task as it was
given.

**Starts from:** nothing in the tree; it reads the registry and `<trial>`.

**Output:** `<work>/z/line-map.md`. No file of the repository.

For every claim in `<trial>/claims-colour-default.txt` (112) and every citation in
`<trial>/claims-prose-default.txt` (22): the cited file and line at `0.12.0` (or `0.3.15`), the
line or range that holds the same code at `0.13.0` (or `0.3.16`), and its class:
- **moved**: the cited code is unchanged and stands at the new line;
- **changed**: a hunk of the upstream diff touches the cited code; the old and the new code are
  quoted, with what the claim or note would have to say now;
- **gone**: the code is not in the file any more; the map says where it went, or that it is
  no longer drawn.

One row per cited range: a prose citation that holds several ranges gets a row for each. For a
"changed" row the map quotes the claim or note as it stands in `SC/info/` (read with `git
show v0.8.2-rc1:<path>`), so that what it has to say now can be stated.

The three claims of `SC/info/inputs.rs` on the unchecked and unselected border are class
"changed" (`input` became `muted_foreground`, `gpui-component 0.13.0 checkbox.rs:260-262`,
`:294`, `:299`, `radio.rs:202`). The map's last section lists every "changed" and "gone" row.

## U3 — the showcase: citations and statements

**Starts from:** U2's commit, and Z's map.

**Files:** `SC/info/*.rs`; `SC/demo.rs`; `SC/support.rs` (one doc); `SC/pages/buttons.rs`;
`SC/main.rs` (ids); `SC/tests.rs`. `code-facts.md`: points 3, 5, 6, 7, 8e to 8h, 10.

**Changes:**
1. **The cited lines** [H12]. Every "moved" row of the map takes its new line, and so does
   every other range the map names in a note it lists. Every "changed"
   row is read at `0.13.0` and its claim or note says what that code does; the three border
   claims name `muted_foreground` (`t.muted_foreground`, at half for the disabled box) and
   cite `gpui-component/checkbox.rs:261`, the one line that names the field
   (`unchecked_border_color`; the check box's and the radio's own lines call it). A "changed"
   row whose right statement the map does not settle is a stop. The header of
   `SC/info/leaves.rs` names gpui-component `0.13.0`, gpui-base `0.13.0` and gpui-pre
   `0.3.16`. Both gates then pass with no failing claim.
2. **The flat button's focus stroke** (`SC/info/buttons.rs`, `flat_focus_stroke`; the test
   `a_ghost_buttons_info_reports_a_focus_stroke_ring_does_not_draw`) [H5, item 5]. What
   upstream draws: after a key press, what the function computes today; for a focus that
   followed no key, nothing. So:
   - the colour comparison of the `FOCUS_VISIBLE` stroke is unchanged;
   - the trigger line is added where the theme gives `button.body(FOCUSED; variant=Flat)` a
     visible stroke (a colour whose alpha is above 0), and says that a focus that did not
     follow a key, whose stroke is that colour, is not drawn; it is no longer added where that
     state gives no stroke or a transparent one;
   - the note's text says the focus look is drawn only while the last input was the keyboard
     (`gpui-component/styled.rs, is_focus_visible`), in place of "on any focus".
   The function's doc says the same. The test's four cases (`code-facts.md`, point 3) then
   expect:
   1. a rule for `FOCUSED`, bordered, band off and on: with the ring in the stated colour, a
      note that holds the trigger line ("did not follow a key") and not "is drawn nowhere";
      with the ring in another colour, a note that holds both;
   2. a rule for `FOCUS_VISIBLE` alone, the ring in the stated colour: no note;
   3. a rule for `FOCUSED` with no border at rest: with the band off, a note that holds
      "1 px line", "is drawn nowhere" and the trigger line; with the band on, a note that
      holds the trigger line and not "is drawn nowhere";
   4. the unpatched theme: no note, as today.

   *As built:* a fifth case holds the rule on a visible stroke: `FOCUSED` stated with no
   stroke and `FOCUS_VISIBLE` with a green one, the ring green: no note; it fails without the
   alpha filter. The function's and its note's upstream lines were brought to `0.13.0`
   (`styled.rs:261-309`, `focus_style`; `button/button.rs:673-679`; `:957-959`) (R1
   `0b837f963`, R2 `d527d0bea`).
3. **Upstream's five controls** [H5, item 6]. Every Widget Info that states the focus look of
   an upstream `Button`, `Toggle` or switch says when it is drawn: only while the last input
   was the keyboard, so after a key press and until the next pointer move or press
   (`gpui-component/styled.rs, is_focus_visible`). The places: `SC/info/inputs.rs`, `switch`
   (its band claim's note); `SC/info/mod.rs`, `own_ring_not_drawn`; the three `Button` lines
   of `SC/info/leaves.rs` on a ring that is not drawn or not reachable; `flat_focus_stroke`
   (change 2); the toggles (change 5). The upstream `checkbox` and `radio_group` infos claim
   no focus look and gain one line each that says the same. The two general lines that
   describe the band for every control (`SC/info/theme_map.rs`, the focus ring's "derived"
   line; `SC/info/leaves.rs`, the line beginning "gpui: when gpui-component's band is drawn")
   say it of those five. A text field's, a `Select`'s and a `Combobox`'s lines are
   unchanged. *As built:* the `Button` lines of `SC/info/leaves.rs` were four, not three, and
   their version words became `0.13.0` (R2). `own_ring_not_drawn` takes a `keyboard_only`
   argument that adds the trigger to its note; for the expander and the theme-drawn segmented
   control, which draw no focus look at all (upstream's accordion has none; the showcase's
   segments take no focus), a new `own_focus_not_drawn` says so in its place (R2,
   `d527d0bea`).
4. **The theme-drawn controls' ring line** (`SC/info/inputs.rs`, the "focus ring" config whose
   text ends ", for a focus that followed a key press only, {at}.trigger …") [H5, item 1]. For
   a check box, a radio and a switch whose ring states no trigger it says: for a focus that
   followed a key press only, since the theme states no trigger and gpui-component's own
   control rings a keyboard focus only (as the tab bar's line in `SC/info/layout.rs` says of
   the tab). For the slider with no stated trigger it says: on any focus, gpui-component's own
   slider's rule. The function that writes the line (`info::inputs::focus_ring`) takes which
   control it is for, since the slider differs. The two tests that call `ring_findings`
   (`a_theme_drawn_controls_info_prints_its_look`, `a_theme_drawn_sliders_info_prints_its_look`)
   gain one assertion per control on the trigger's wording, under a theme that states no
   trigger and under one that says keyboard only. *As built:* `focus_ring` takes a
   `RingControl` (`Checkbox`, `Radio`, `Switch`, `Slider`), and the two tests assert the
   wording through a helper, `trigger_findings` (`e6d0e7a47`).
5. **The toggles** (`SC/pages/buttons.rs`, `SC/demo.rs`, `SC/info/buttons.rs`) [H5, item 6;
   row 2]. The two icon-only toggles each get a tooltip that names them (the icon's name).
   `toggle`, `toggle_group` and `toggle_notes` state: the keyboard focus look, drawn after the
   caller's style with no switch (`gpui-component/button/toggle.rs, Toggle`): while
   `Theme::focus_ring` is on, the 3 px band in `ring` at alpha 0.5; otherwise a 1 px line at
   the edge, or an outlined toggle's border, in `ring` (`gpui-component/styled.rs,
   focus_style`); and the accessible name, the label, or the tooltip for an icon-only toggle.
   A test on the Buttons page takes the mark it expects from the installed theme's
   `Theme::focus_ring` flag, read after the key press, since the plugin sets it as the focus
   moves (the band where it is on, the line where it is off, each in the colour stated
   above): after a click on a toggle no such mark is
   painted at it; after a key press that moves no focus there is one; after a pointer move
   there is none. The probe `probe_a_toggle_marks_its_focus_after_a_key_only` showed it
   under five presets: after the click and the key the flag is off under kde-breeze,
   windows-11 and material-3 (the focus arrived by a click), so the mark is the line there,
   and the band under adwaita and macos-tahoe. The test runs under kde-breeze and under
   adwaita.
6. **The `Settings`' sidebar** (`SC/info/chrome.rs`, `settings`; `SC/info/layout.rs`,
   `sidebar_item`) [H9, row 4]. The shared `settings` info states: the sidebar's search box is a Tab stop, and after it
   the rows of each section are one (`gpui-component/setting/settings.rs, Settings`: one
   `SidebarMenu` per section);
   Up, Down, Home and End move the focused row, Enter and Space choose it
   (`gpui-component/sidebar/menu.rs, navigate_menu`); the focused row is marked as a focused
   control is (the band in `ring` at alpha 0.5 while `Theme::focus_ring` is on, else a 1 px
   line in `ring`), only while the last input was the keyboard. A test on the Layout page brings the keyboard focus to a sidebar row of the
   `Settings` sample by keys and finds the mark in the claimed colour at that row, and none
   after a pointer move. Its form is the probe
   `probe_the_settings_sidebar_is_reached_by_tab_alone`: from the window's first focus, Tab
   until a mark shows in the sidebar that is not the search box's; then Down, which moves the
   mark a row; then a pointer move. No count of Tabs is written: U4b adds a Tab stop before
   the `Settings`. (The trial's other sidebar probe starts from a `settings_state` field,
   which the showcase gets only in U4b.) `sidebar_item`'s info states that an expanded item's label ends in an
   ellipsis where it does not fit. *As built:* the `settings` info states the keys as an
   instance line and the focused row as a `.not_themeable` line, `ring` named in its text, no
   colour claim; the test, `the_settings_sidebar_is_reached_by_tab_and_marks_its_focused_row`,
   finds the band or the line in `ring` by `Theme::focus_ring`, and since R2 (`d527d0bea`)
   also checks that the first mark is round the search box (it holds the box's centre).
7. **The number field at a bound** (`SC/info/chrome.rs`, `preferences_settings`;
   `SC/info/inputs.rs`, the number input's info; `SC/demo.rs`, `number_input`'s doc) [H9, row
   16]. The Preferences sheet's info claims the step button's glyph at a bound:
   `muted_foreground` at half (`gpui-component/input/number_input.rs:150`), and says that the
   field's bounds are 1.0 and 2.25, so at a text scale of 1 the minus button is disabled. The
   number input's info and `number_input`'s doc say that a field with bounds disables its step
   button at the bound, and that the showcase's two number samples state no bounds. No test
   reads the glyph's colour: a test window draws no upstream icon (its asset source is empty)
   and gpui keeps no record of a sprite's colour. The claim is the gate's; a test holds the
   behaviour: with the Preferences sheet open at a text scale of 1, a click on the minus
   button leaves the requested text scale at 1, and a click on plus raises it by the step.
   *As built:* the bounds line stands in both number inputs' infos. The test,
   `the_text_scale_field_steps_from_its_bound_up_only`, runs with motion off. As U3 left it,
   it did not show that the minus button is disabled (upstream's step clamps at the bound
   anyway), so R2 rewrote it (`d527d0bea`): it reads each step button's disabled state
   (`ElementSnapshot::disabled`) and clicks plus, then minus, then minus again, finding only
   visible step buttons (the first lookup had hit an invisible copy 0 px wide). It opens the
   sheet over the Charts page and asserts that the page holds no step buttons: over the Basic
   page, once the raised scale moved it, that page's own stepper lay inside the sheet's bounds
   and was found first.
8. **The remaining statements** [H8, H9, H15]:
   - `SC/info/feedback.rs`, `tooltip`, the "position" line of a `Button::tooltip` tooltip
     ("beside its trigger, flipping to stay in the window …"): on the default engine it flips
     to stay in the window; with GPUI Fast it is shown on a surface of its own, beyond the
     window where the platform can (`gpui-base/tooltip.rs`, `gpui-base/beyond_window.rs,
     ExtendBeyondWindow`; seen on this desktop, rationale §1.7). The "position" line of a
     tooltip the application builds (gpui's own, a pixel off the pointer) gains: in the
     window on both engines.
   - `SC/demo.rs`, `MENU_POPUP_WINDOW_MARGIN`'s comment and the menu-bar popup's: placed as
     upstream's `AppMenu` popup on the default engine; with GPUI Fast upstream's extends
     beyond the window (`gpui-component/menu/app_menu_bar.rs:312`) and the showcase's stays in
     it.
   - `SC/info/chrome.rs`, `title_bar`, the controls line: `TitleBar::window_controls(false)`
     hides them on Windows and Linux (`gpui-component/title_bar.rs, window_controls`).
   - `SC/support.rs`, `release_sources`' doc: as U2, change 8; its body is not changed.
   - `SC/info/layout.rs`, `separator`, the vertical line's "length": it is the row's height
     because the sample's box stretches to the row (`demo::separator`, `self_stretch`); a
     vertical `Separator` is `h_full`, which alone takes no height in a row as tall as its
     content (as U2's change 9 says of the theme-drawn one).
   - The Data page's sort lines, the token's, the editor's, the Markdown sample's and the
     Layout `Settings`' new parts are U4's.
9. **The description list's label cell** (`SC/info/data.rs`, `description_list`) [H9, row
   25]. A `.not_themeable` line "label height": since GPUI Kit `0.13.0` a label cell is as
   tall as its own text, so its fill and its divider end short of a row that a taller value
   makes (the line states no figure: the gap is the two lines' difference in height, 3 px on
   the screen at scale 1 under kde-breeze, 2.5 px in a test window at scale 2 under each of
   five presets); the label and
   its item are `h_full` in a centred row
   (`gpui-component/description_list.rs, DescriptionList`), and `taffy 0.16.1` no longer
   resolves a percentage against a height that comes from the box's own content
   (`taffy 0.16.1 src/compute/flexbox.rs, known_cross_size_is_definite`). A test on the Data
   page holds it: in the sample's first row the quad filled `description_list_label` is less
   tall than the row (the distance from that quad's top to the next row's label quad's top,
   less the row's 1 px line; the probe read 26.5 px in a row of 29 px). Its doc says that it
   states upstream's defect, and that the line and the test are taken out when it fails.

**Done when:** the connector's tests in the release check's three forms (on gpui-pre alone the
library only): all pass, the gates with no failing claim. `cargo clippy -D warnings` in the three
forms. `python3 scripts/check_widget_coverage.py`.

**Stops:** a claim or note that still fails a gate after its row of the map is applied; a
test of changes 5, 6 or 9 that does not find what its probe found.

**Not here:** the new samples and their info (U4a, U4b); `docs/todo.md` (U5).

## U4a — samples: the sort priority, the token outside an input, footnotes and scripts

**Starts from:** U3's commit.

**Files:** `SC/app.rs`, `SC/support.rs`, `SC/demo.rs`, `SC/pages/inputs.rs`, `SC/info/data.rs`,
`SC/info/inputs.rs`, `SC/info/typography.rs`, `SC/main.rs`, `SC/tests.rs`. `code-facts.md`:
points 7, 8a, 8b, 8d, 9.

**Changes:**
1. **Several sort keys** [H9, row 5]. The Data page's `TableState` is built with
   `.multi_sort(true)` (`gpui-component 0.13.0 table/state.rs:594`), and its Status column is
   sortable beside Role (the comment "One sortable column shows the table's sort button"
   follows).
   `SampleTableDelegate` implements `perform_multi_sort`: an empty slice restores the rows as
   given; otherwise the rows are ordered by the keys in order, each key found among the
   delegate's columns by its key, each by its `ColumnSort`. The delegate's `perform_sort` is
   removed: with `multi_sort` on upstream calls `perform_multi_sort` alone
   (`table/state.rs:1735-1753`), and the docs that name it (the delegate's, the sort tests')
   name the new method. No column is added. `SC/info/data.rs`, `data_table`: a claim for the sort
   control's keyboard-focus fill, `secondary_active` (`gpui-component/table/state.rs:2299`);
   a note for the priority number (the sort key's place, `text_xs`, in the header cell's own
   text colour, shown while the column is sorted: `table/state.rs, render_sort_icon`); the
   "sortable" line says that Role and Status sort, that the table sorts by several keys, that
   Shift+click adds one, and that each control is a Tab stop. Tests: the existing sort tests
   hold for the Role column (where one finds "the sortable column", it names Role); a new
   test, on both engines, clicks Status's control and Shift+clicks Role's (the sample's
   Status values repeat, its Role values do not) and finds the rows ordered by Status and,
   where the Status is equal, by Role; a second, on GPUI Fast alone (Part A), does the same
   and finds one glyph more in each of the two header cells, in the cell's text colour, than
   at rest; a test finds a quad filled `secondary_active` at a control after
   the control has the keyboard focus, and none after a pointer move. The probes showed each
   of these (`<trial>/probes.md`, P2): the existing table tests pass unchanged; a first click
   sorts descending; after a click on Role's control one Tab puts the fill on Status's.
   *As built* (`a9f8b6e7b`): `perform_multi_sort` skips a key that no column holds. The tests
   are `a_shift_click_on_a_second_sort_button_sorts_by_both_columns`,
   `a_sort_keys_place_is_one_glyph_in_the_header_text_colour` (GPUI Fast) and
   `a_sort_button_is_filled_while_it_has_the_keyboard_focus`. The existing "sort button" note
   gained the opacity of 1 on keyboard focus beside 7 hovered and 1 pressed
   (`render_sort_icon`; R3's finding, fixed in `d527d0bea`).
2. **`InputToken::label`** [H9, row 7]. The Inputs page gains, below the token input, the
   heading "Token outside an input (InputToken::label)" and one sample: `demo::token_label`,
   an `InputToken::label("@native-theme")` selected (`Selectable::selected(true)`), with an id
   const. `SC/info/inputs.rs`, `token_label`: the selected chip's fill `selection` and its
   edge `selection` made opaque, the text `foreground`, the radius, each cited at the
   `0.13.0` line of `input/token.rs` that reads it; a note that the chip is the one an input
   draws for its tokens, one line of the surrounding text tall. A test finds the sample's
   painted fill and edge equal to the claims. *As built:* the test,
   `the_token_label_paints_its_claimed_fill_and_edge`, finds a filled and an edged quad of
   the same bounds, since gpui-pre records the fill and the edge as two quads (`a9f8b6e7b`).
3. **Footnotes and scripts** [H9, rows 10 and 11]. `MARKDOWN_SAMPLE` (`SC/support.rs`) gains,
   between the block quote and the table:

   ```markdown
   The model's lengths are logical pixels (px<sub>logical</sub>), its areas px<sup>2</sup>.[^1]

   [^1]: A footnote: its number links here, and the arrow links back.
   ```

   `SC/info/typography.rs`, `markdown`: a note for the footnote (the reference is a superscript
   number in the link's colours, the notes are listed at the end with a back link each:
   `gpui-base/text/format/markdown.rs, footnote_list`) and one for the scripts (0.75 of the
   size, raised 0.5 em or lowered 0.25 em, literals: `gpui-base/text/node.rs`, the function
   that holds them). The existing link claims cover the reference's colour. A test finds the
   footnote reference's glyph painted in `link`. The existing Markdown tests keep their claims.
   `the_markdown_link_is_lettered_in_link_hover_under_the_pointer` hovers the README link, and
   the sample now holds two more links (the reference's number and the note's back arrow), so
   it expects: at rest, the README link's glyphs and two more in `link`; under the pointer, the
   README link's glyphs in `link_hover` and exactly two in `link`; after the pointer leaves, as
   at rest.

**Done when:** the showcase's tests (`--example showcase-gpui`) on both engines, the new ones
among them; the gates; `cargo clippy -D warnings` in the three forms.

**Stops:** an existing table test fails with `multi_sort` on (the probe found none); the
Markdown lines above do not render a footnote, a subscript and a superscript.

**Not here:** frozen rows, `th_bg`, a broken image, inline HTML tags (recorded in the
rationale, not built).

## U4b — samples: inlay hints, the revealed setting; the lint list

**Starts from:** U4a's commit.

**Files:** `CN/Cargo.toml` (one dev-dependency), `Cargo.lock` only if the dev-dependency
changes it; `CN/clippy.toml`; `SC/app.rs`, `SC/demo.rs`, `SC/pages/layout.rs`,
`SC/info/typography.rs`, `SC/info/layout.rs`, `SC/main.rs`, `SC/tests.rs`. `code-facts.md`:
points 7, 8c, 8e, 9, 11.

**Changes:**
1. **Inlay hints** [H9, row 8]. `CN/Cargo.toml`, `[dev-dependencies]`: `lsp-types = "0.97.0"`,
   with a comment: the showcase's inlay provider returns `lsp_types::InlayHint`, which
   gpui-component does not re-export; the version is the one gpui-base and gpui-component
   `0.13.0` require, so the lock holds one copy. `SC/demo.rs`: `SampleInlayHints`, an
   `InlayHintProvider` (`gpui_component::input::InlayHintProvider`) that answers with a fixed
   list for the text it is given, as `SampleSpellChecker` answers from its table. Its hints
   come from an inherent function `hints(&self, text: &Rope) -> Vec<InlayHint>`, which the
   trait's `inlay_hints` returns as a ready task (`Task<gpui::Result<Vec<InlayHint>>>`:
   `anyhow` is no dependency of the connector), so a test can call it without a window.
   `Rope`, `RopeExt`, `Position` and `InlayHintProvider` come from `gpui_component::input`;
   `InlayHint`, `InlayHintKind` and `InlayHintLabel` from `lsp_types`. Two
   hints: `: Theme`, a type hint (`InlayHintKind::TYPE`) at the end of the name in the
   sample's `let theme`, the type `Theme::from_system()?` gives it; and `r:`, a parameter hint
   (`InlayHintKind::PARAMETER`, `padding_right`) before `&resolved` in the sample's
   `apply(&resolved, cx)`, the parameter's name in `native_theme_gpui::apply`. Each position is
   found in the given text by searching for the code it belongs to, never a literal offset,
   and made a `Position` with `RopeExt::offset_to_position` (its `character` counts
   characters); a text that does not hold that code gets no hint for it. The
   provider is installed where `editor_state` is built (`SC/app.rs`), after its
   `default_value`, through `EditorState::lsp_mut().inlay_hint_provider`; the probe showed
   that the provider is then asked for the sample's first text without an edit. `SC/info/typography.rs`, `editor`: a claim
   "inlay hint", `muted_foreground` (`gpui-base/input/base/element.rs:3317-3321`); notes: at
   half opacity in a disabled editor; in the editor's own font, with no fill, edge or radius;
   the provider is the showcase's fixed list of two (`demo::SampleInlayHints`). A test lets the
   fetch's 100 ms pass on the test clock (`gpui-base/input/editor/lsp/inlay_hints.rs`, the
   timer before the fetch; then `run_until_parked` and a draw, as the probe does) and finds, on the first hint's line and right of the code it follows (`let theme`, whose
   place `EditorState::range_to_bounds` gives), that the first glyphs are in the claimed
   colour, as many as the hint's label has characters other than spaces, and that the code
   after them is in another; a
   second test, without a window, holds `hints` to the sample: both hints are answered for
   `EDITOR_SAMPLE`, each at the position of the code it belongs to.
   *As built* (`767b6091a`): the two hints are the table `demo::SAMPLE_INLAY_HINTS`, and the
   tests are `the_first_inlay_hint_is_lettered_in_its_claimed_colour` (GPUI Fast) and
   `the_sample_inlay_hints_sit_at_their_code`. The first counts every character of the label,
   7 glyphs for `: Theme`, the space included: the test text system draws a glyph for a space
   (as the code's indentation shows), so "other than spaces" holds only for a real text system.
   `<trial>/probes.md` (P1) said six; its filter had dropped the colon, whose glyph starts
   just left of the code's right edge (x 969 against 969.6); the test allows half a
   character. The test takes the glyph row nearest the code's bottom edge, not a band
   of y. The offset sum in `hints` is a `checked_add`: U4b's first `--commit` was red at the
   strict-panic step on a plain `+`.
2. **A revealed setting** [H9, row 15]. `Showcase` owns the Layout sample's state: a field
   `settings_state: Entity<SettingsState>` built in `Showcase::new` (`SettingsState::new`).
   `demo::settings` takes it and hands it to `Settings::state`
   (`gpui-component 0.13.0 setting/settings.rs:141`). The item "Word Wrap" gets
   `SettingItem::id` with an id const. Above the sample's frame the Layout page gains a
   `Secondary` button "Reveal Word Wrap" (a sample of `SC/demo.rs` with its own info and id
   const) whose click calls `SettingsState::reveal_item` with that id (it notifies by itself). The call
   carries `#[allow(clippy::disallowed_methods, reason = …)]`, the reason: the panic is a
   `debug_assert!` in the `Settings`' next render where two items carry the id, and the sample
   gives the id to one item. `SC/info/layout.rs`, `settings`: a claim "revealed item tint",
   `selection` (`gpui-component/setting/reveal.rs:209`); notes: the tint's corners are the
   theme's `radius`, it reaches 0.5 rem beyond the item on every side, it fades in over
   `Theme::motion`'s `duration_normal` and out over `duration_slow`, also under reduced
   motion, and it holds until a key, a press or a scroll in the settings, at most 10 s
   (`setting/reveal.rs, HIGHLIGHT_MAX_HOLD`). A test on the Layout page clicks the button and
   finds the tint as the probe does: the quad filled with the claimed colour, wholly inside
   the `Settings` frame, that encloses another quad of that colour (Word Wrap's checked box).
   At rest there is none such, after the reveal exactly one. A plain search for the colour
   would not do: other quads of the `Settings` are `selection` at rest (the sidebar's marked
   row among them). It steps the test clock by a quarter of
   `duration_normal` until the tint is whole, three times `duration_normal` at most: GPUI
   Fast draws no frame of the fade in a test window, and a single step of `duration_normal`
   fails there (the probe `probe_a_revealed_setting_is_tinted_in_selection`).
   *As built:* the test is `the_reveal_button_tints_word_wrap_in_selection` (`767b6091a`).
   The note on the hold cites where each end comes from: a key fades the tint in
   `setting/settings.rs` (`capture_key_down`, `fade_highlight`), a press or a scroll in
   `setting/reveal.rs` (`interaction_listener`), and the 10 s count only while the window is
   active (`hold_highlight`); each of the two ids in `SC/main.rs` has a doc of its own (R3,
   `d527d0bea`).
3. **The lint list** [H11]. `CN/clippy.toml` gains the entry
   `gpui_component::setting::SettingsState::reveal_item`, its reason: the `Settings`' next
   render panics, a `debug_assert!`, where two items carry the revealed id
   (`gpui-component 0.13.0 src/setting/reveal.rs:50-53`). The header's record gains the sweep
   for GPUI Kit `0.13.0`: gpui-pre `0.3.15` and gpui-fast `0.1.20` and their sub-crates
   diffed against `0.3.16` and `0.1.22`, gpui-base, gpui-component and gpui-kit `0.12.0`
   against `0.13.0`; it added `reveal_item`, whose panic is in a later render and not in the
   function; `SliderState::set_min`, `set_max` and the builders `min` and `max` get no entry,
   since each panics only under a logarithmic mapping, which only the listed `mapping` (and
   its deprecated alias) sets. The planted-call count is redone: one temporary call per entry
   in a source file of `CN`, 22 `disallowed_methods` errors in each of the three clippy forms,
   then the calls removed.

**Done when:** the showcase's tests (`--example showcase-gpui`) on both engines, the new ones
among them; the gates; the planted counts (22, 22, 22), recorded in the report; `cargo clippy -D
warnings` in the three forms after the calls are removed; `cargo tree -d -p native-theme-gpui`
shows one `lsp-types`.

**Stops:** `lsp-types` resolves to a second copy; a test of change 1 or 2 does not find what
its probe found.

**Not here:** diagnostics, completions and the editor's other language-server parts; the
Preferences sheet (no reveal there).

## U5 — the root documents

**Starts from:** U3's commit. Its files are none of U4a's or U4b's, so it is written while they
are built and gated with U4b.

**Files:** `CHANGELOG.md`, `ROADMAP.md`, `docs/todo.md`. No code, no cargo. `code-facts.md`:
point 13; `<facts>/facts-backlog-and-versions.md`, part 1a.

**Changes:**
1. `CHANGELOG.md`, under the existing `[Unreleased]`, in the form of the lines there [H14]:
   - *Changed*: (**breaking**) `native-theme-gpui` requires GPUI Kit 0.13.0 (`gpui-component`,
     `gpui-base` and `gpui-kit` 0.13.0, `gpui-pre` 0.3.16; with the `gpui-fast` feature, GPUI
     Fast 0.1.22). An application on GPUI Kit 0.12 stays on `native-theme-gpui = "=0.8.1"`.
     `gpui_kit::open_window` returns a task there, which the quick start awaits.
   - *Changed*: the theme-drawn `Checkbox`, `Radio` and `Switch` show the theme's focus ring
     for a focus that followed a key press where the theme states no trigger (adwaita and the
     macOS presets), as gpui-component's own now do; the `Slider` still rings on any focus
     there.
   - *Changed*: the connector restores `list_active` and `table_active` after a theme rebuild;
     gpui-component 0.13.0 keeps `selection` by itself.
   - *Changed*, the limits a user can meet: gpui-component's `Button`, `Checkbox`, `Radio`,
     `Switch` and `Toggle` show their focus look only after a key press and until the pointer
     moves, also under a theme whose ring shows on any focus.
   - *Added*, **Showcases (gpui)**: the Data table's sort priority; a token outside an input;
     inlay hints in the code editor; a footnote, a subscript and a superscript in the Markdown
     sample; a revealed setting; a tooltip that names each icon-only toggle.
   - *Changed*, **Showcases (gpui)**, as the egui showcase's repairs are listed there: the
     Charts page's Sankey chart draws its links in the chart; under GPUI Kit 0.12.0 they were
     drawn at the top of the page (gpui-component 0.13.0 builds them at the chart's own
     origin).
   No migration section.
2. `ROADMAP.md`: the v0.8.2 entry's heading names both moves, and the entry gains the GPUI Kit
   paragraph, in the form of v0.8.1's "Delivered" paragraph. [H14] *As built:* the heading is
   "v0.8.2 — egui 0.38 and GPUI Kit 0.13.0", the paragraph opens "**Also delivered:**"
   (`2f32b71ed`).
3. `docs/todo.md` [H14; rationale §1.5]. Each entry below gains a dated line in the form the
   file uses (`code-facts.md`, point 13), "*GPUI Kit 0.13.0 (2026-12-09):*", with what
   `facts-backlog-and-versions.md` (1a) found:
   - *GPUI Kit, from issue #4*: request (3) is met for `selection`, open for `list_active` and
     `table_active`; request (4) is met for five controls and is replaced by the request below.
   - the entry on the unchecked border's token; the `Button::icon` entry's part on a nested
     `TitleBar`; the gpui-fast-macros issue draft; "PR: let a scroll container keep the wheel
     to itself"; the theme-drawn slider's entry; the editor's status colours.
   - *Dependencies: the newer releases the outdated check did not show (2026-11-14)*: `taffy` 0.16.1 and
     `tree-sitter` 0.27.2 came with GPUI Kit 0.13.0; `jiff` 0.2 beside 1.0 is gpui-pre's.
   New entries, each a fact and a request or a piece of work, no design:
   - **gpui: the focus look of upstream's five controls** (H5, item 3): what cannot be reached
     (`is_focus_visible` is private; the look needs the keyboard as the last input, so never
     after a click under a theme that says `Always`, and it ends at the next pointer move,
     where Breeze and WinUI keep the ring until the focus moves); the request to upstream, not
     sent: let the application decide whether a focused control shows its focus look.
   - **gpui showcase: the menu-bar popup stays in the window on GPUI Fast** (H8); with it,
     what was seen on 2026-12-09: a capture of a GPUI Fast window leaves out the popups that
     are on a surface of their own (popover, hover card, `Button::tooltip`), so
     `scripts/capture_window.sh` cannot capture them.
   - **gpui: the description list's label cells end short of their rows** (H9, row 25): the
     fact and its cause as U3's change 9 states them; the report for upstream, not sent: the
     label and its item need a height that does not rest on a percentage (a stretched item).
   - **gpui: the theme-drawn vertical separator takes no height in a row as tall as its
     content** (rationale §1.7): measured on GPUI Kit 0.12.0 and 0.13.0 alike, 0 px in such a
     row, the row's height in a row of stated height or inside a `self_stretch` box;
     gpui-component's own is `h_full` too. U2 says so in the widget's doc; the work left:
     whether the line should stretch by itself, which a row wants and a column does not.
   - **gpui showcase: a number sample with bounds** (H9, row 16): its disabled step button
     drawn in the theme's disabled colours.
   - **Model: a tooltip that moves between neighbours** (H10): no platform fact read;
     `TooltipDefaults::with_move_transition` is the route once the model states it.
   - **gpui showcase: what `0.13.0` draws that no sample shows** (H9): frozen rows, `th_bg`,
     diagnostic tags, the Markdown inline tags, `align`, `<dt>` and `<dd>`, the broken image,
     a submenu, an avatar's picture.

**Done when:** `scripts/check_todo_citations.py` and its self-test.

## The looks (the orchestrator's)

Not units of code. Each is announced first, since the showcase's window takes the focus for
some seconds, and is made with `<record>/look.sh` and `<record>/look-tall.sh`; two sets of
captures are compared with `<record>/look-compare.py`. A look needs an unlocked desktop;
where it is locked the work goes on and the look is made as soon as it is free, by the time
stated below.

**Made on 2026-12-09, on the trial branch's build** (rationale §1.7; the captures and the
account are `<record>/look/`): the showcase on the default engine with `--capture`,
`--dump-layout` and a held pointer [H3]; the showcase on GPUI Fast with a tooltip, the hover
card, the popover and its own menu [H8]; and every page at rest on the default engine,
`0.12.0` against `0.13.0`. They found no defect of the showcase's port. What they showed of
upstream is in this specification already: U3's changes 8 and 9, U5's entries.

**After U1, the default engine's run again** [H3], on U1's commit (the showcase runs although
some tests still fail): `--theme kde-breeze --variant light --tab basic --capture
--dump-layout <file> --pointer 352,162`. It must show what the trial's build showed: the
window is captured at 1280 × 720, the dump is written and is valid, and the Button under the
pointer is drawn hovered. A defect is fixed in a commit of its own before the next unit
starts. On a locked desktop U2 is built meanwhile (it changes no file of the port); the look
is made before U3's push at the latest. *As built:* the first run (17:42) captured the window
and wrote the dump, but did not draw the Button hovered; the trial's own build failed the
same way then, so not U1's code. With the real pointer resting mid-screen the run passed at
21:01 on `d527d0bea` (the plan's §2 and §4: after the one push).

**The last look, on the head that is to be pushed after U4b** (after the last must-fix of the
reviews) [H9]. The eleven pages, on the default engine under kde-breeze light, at rest, at 1280 × 720 and in the tall window,
compared pixel by pixel with the `0.13.0` captures of 2026-12-09 (`<record>/look/pages/`,
`look/tall/`):
- Basic, Buttons, Feedback, Overlays, Charts, Icons and Theme Map: identical but for the
  animated parts (the loading buttons, the indeterminate progress bar). No unit changes them
  at rest.
- Data, Inputs, Typography and Layout differ where U4a and U4b add to them, and only there
  and in what the addition moves down. Each addition is looked at: the two sort icons in the
  Data table's header; the token row; the editor's two hints and the Markdown sample's new
  line with its footnote; the button above the `Settings`.
- What only a click or a key brings up (the sort priority's numbers, the revealed item's
  tint, a toggle's focus mark) cannot be shown from the command line; those rest on their
  tests, and the record of the look says so.
A difference no unit explains, or an addition that is drawn wrong (clipped, misplaced, in the
wrong colour), is root-caused and fixed before the push. On a locked desktop the push is
made, since CI does not depend on the look, and the look is made before the close-out
starts; what it finds is then fixed and pushed before the close-out.
*As built* (20:54 to 20:57, after the push, on `d527d0bea`): the tall window was 2044 px, so
the pages were compared on their common 1280 × 1970. Status's new sort icon (drawn as
Role's), the editor's two hints and the Markdown line with its footnote were looked at; the token row and the reveal button
lie below 1970 px and were not seen, and rest on their tests. Beyond the additions only
animated parts, the scroll bar's thumb (the pages grew) and the content the additions moved
down differed. Nothing was found to fix.

## K — this move's share of the close-out

Added to the steps of the egui specification's K, in its order; nothing here is done before the
egui plan's refresh and V.
1. Step 1 (the refresh): the `serde` and `serde_json` moves of the audit repair (the plan's
   P1, U1's change 1) are part of what the refresh
   finds already taken. A newer GPUI Kit `0.13.x`, gpui-pre or GPUI Fast patch that the refresh
   offers is taken only with its diff read against U1 to U4b; upstream's exact pin decides for
   gpui-pre. *As built:* the refresh of 2026-12-09 (21:06) moved no GPUI Kit, gpui-pre or
   GPUI Fast version: none newer within the manifests' requirements.
2. Step 3 (the documents): this rationale, specification and plan are checked against what was
   built, get *As built* notes, and are archived with the egui move's.
3. Step 4 (the compatibility run) writes the gpui stamp of `docs/COMPATIBILITY.toml` and the
   README's "Verified against" line for GPUI Kit `0.13.0`.
4. Step 5 (the asset run): the gpui captures are of the Basic page, which no unit of this
   move changes at rest and on which the page comparison of 2026-12-09 found no pixel moved
   under kde-breeze light (rationale §1.7). They are compared with `0.8.1`'s; a difference
   other than the version in the window's title is root-caused before the assets are kept. Parity is rest-only; this move adds no element the
   three showcases share, so no new key is expected, and one that appears is added by hand in
   `--merge`'s form.
5. Step 6: `trial/gpui-kit-0.13` is deleted with `trial/egui-0.38`.

## Recorded, nothing to build

- `DialogId`, `close_dialog_by_id`, `SettingItem`'s and `Lsp`'s `#[non_exhaustive]`, the text
  model's new fields, tree-sitter 0.27 types, the engines' changed traits: no use site (H4).
- `FocusBand` and `focus_band`: no code change (H5, item 2).
- No new connector API, feature or model field (H10); `TooltipDefaults::with_move_transition`
  and `TitleBar::window_controls` are not set by the connector.
- `SliderState::set_min`, `set_max`, `min`, `max`: no lint entry (H11).
- `release_sources` and the README's `drop_image` advice stay (H15).
- The showcase's menu-bar popup stays a plain layer (H8).
- Rows 6, 9, 12, 13, 20, 22 and 23 of the rationale's §1.3: recorded there; rows 14, 17, 17b
  and 24 were measured on 2026-12-09 (rationale §1.7) and need no change but the CHANGELOG's
  line on the Sankey chart (U5); row 19 was not measured at another rem. The bar chart's
  Widget Info (`SC/info/charts.rs`, `bar_chart`) states nothing about its scale, so nothing
  there is corrected for row 17.
- The minimum Rust and CI's jobs are unchanged (H2).

## Where each decision is built

| Decision | Unit |
|---|---|
| H1, H2 (target, floors, minimum Rust) | U1; U5 (the CHANGELOG, for H1) |
| H3 (the asynchronous `open_window`) | U1 |
| H4 (no code) | — |
| H5 (the focus look) | U2 (the fallback, the band's test, the README), U3 (Widget Info, the toggles), U5 (the backlog) |
| H6 (the unchecked border) | U2 (the README), U3 (the claims), U5 |
| H7 (`selection` leaves the restore) | U2; U5 |
| H8 (popups beyond the window) | the look on GPUI Fast (made), U3 (statements), U5 |
| H9 (shown, stated or recorded) | U3 (rows 1, 2, 4, 16, 21, 25), U4a (rows 5, 7, 10, 11), U4b (rows 8, 15), U5 (rows 17b, 25), the last look (the pages, the new samples) |
| H10 (nothing new to reach) | U5 (the backlog's tooltip entry) |
| H11 (the lint list) | U4b |
| H12 (cited lines) | Z, U1 (the fallback stack), U2 (the connector's own lines), U3 |
| H13 (the lock, the audit) | the plan's P1 (the audit repair), U1 |
| H14 (manifests, documents, scripts, assets) | U1, U2, U4b (the dev-dependency), U5, K |
| H15 (images in the atlas) | U2 (the connector's documents), U3 (`release_sources`' doc) |
