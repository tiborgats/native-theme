# Archive

Design documents and development history from completed milestones. Nothing here
describes the current API — see the crate docs, `CHANGELOG.md`, and `ROADMAP.md`
for that. This directory is the record of how the crate got to where it is, and
why each fork in the road was taken the way it was.

## Consolidated planning history

Four cross-linked documents covering v0.1 through v0.5.7. They consolidate the
per-phase planning records that used to live outside the source tree, in
`.planning/` and `.paul/`, before those directories were removed.

| Document | What it holds |
|----------|---------------|
| [v0.5.7_planning-decision-log.md](v0.5.7_planning-decision-log.md) | Every recorded implementation decision and its reasoning, grouped by milestone, plus the curated project-level decision tables and standing constraints |
| [v0.5.7_planning-milestone-history.md](v0.5.7_planning-milestone-history.md) | What shipped in each milestone, milestone audit scores, and the full phase index |
| [v0.5.7_planning-deviations-and-deferrals.md](v0.5.7_planning-deviations-and-deferrals.md) | Where execution diverged from plan, what was deferred, accepted debt with current status, and principled deviations with re-evaluation triggers |
| [v0.5.7_planning-research-findings.md](v0.5.7_planning-research-findings.md) | Dependency choices and rejected alternatives, what not to hand-roll, platform pitfalls, and open questions with their resolutions |

Start with the decision log if you are asking "why is it built this way", and
the research findings if you are asking "why this crate and not that one".

## Milestone design documents

The specifications and critiques that drove each milestone, in version order.
These are the inputs; the consolidated documents above are the record of what
actually happened when they were implemented.

| Milestone | Documents |
|-----------|-----------|
| v0.2.0 | `v0.2.0-stale-publish-plan.md` |
| v0.3.x | `v0.3.0-extra-icons.md`, `v0.3.1-feature-simplification.md`, `v0.3.2-quality-improvements.md`, `v0.3.3-custom-icon-roles.md`, `v0.3.3-icon-gaps-and-fallback-removal.md` |
| v0.4.x | `v0.4.0-animated-icons.md`, `v0.4.0-finalize.md`, `v0.4.1.md` |
| v0.5.0 | `v0.5.0_resolution.md`, `v0.5.0_inheritance-rules.md`, `v0.5.0_theme-variant.md` |
| v0.5.1 | `v0.5.1_native-theme-API.md`, `v0.5.1_native-theme-build-API.md`, `v0.5.1_gpui-connector-API.md`, `v0.5.1_iced-connector-API.md` |
| v0.5.2 | `v0.5.2_native-theme_api.md`, `v0.5.2_native-theme_bugfix.md`, `v0.5.2_native-theme-build_api.md`, `v0.5.2_native-theme-gpui_api.md`, `v0.5.2_native-theme-iced_api.md` |
| v0.5.3 | `v0.5.3_native-theme.md`, `v0.5.3_native-theme-build.md`, `v0.5.3_native-theme-gpui.md`, `v0.5.3_native-theme-iced.md` |
| v0.5.4 | `v0.5.4_native-theme.md`, `v0.5.4_native-theme-build.md`, `v0.5.4_native-theme-gpui.md`, `v0.5.4_native-theme-iced.md` |
| v0.5.5 | `v0.5.5.md`, `v0.5.5_size-fix.md`, `v0.5.5_pt-px.md` |
| v0.5.6 | `v0.5.6_break-up-lib-rs.md`, `v0.5.6_gtk-icon-theme.md`, `v0.5.6_platform-reader-testing.md`, `v0.5.6_runtime-theme-change.md`, `v0.5.6_validate-derive-macro.md` |
| v0.5.7 | `v0.5.7_native-theme-api.md`, `v0.5.7_native-theme-api-2.md`, `v0.5.7_gaps.md`, `v0.5.7_icon-theme.md`, `v0.5.7_docs-overhaul-design.md`, `v0.5.7_docs-overhaul-plan.md` |
| v0.5.8 | `todo_v0.5.8_gpui-component-0.6-rationale.md`, `todo_v0.5.8_gpui-component-0.6-spec.md`, `todo_v0.5.8_gpui-component-0.6-plan.md` |
| v0.5.9 | `todo_v0.5.9_gpui-kit-0.6.4-{rationale,spec,plan}.md`, `todo_v0.5.9_theme-contracts-{rationale,spec,plan}.md`, `todo_v0.5.9_showcase-app-{rationale,spec,plan}.md`, `todo_v0.5.9_showcase-layout.md`, `todo_v0.5.9_widget-info-{rationale,spec,plan}.md`, `todo_v0.5.9_unstated-sizes-and-chrome-ux-{rationale,spec,plan}.md`, `todo_v0.5.9_pre-merge-fixes.md`, `todo_v0.5.9_second-review-fixes.md` |
| v0.6.0-rc1 | `todo_v0.6.0-rc1_gpui-kit-0.7-{rationale,spec,plan}.md` |
| v0.6.0 | `todo_v0.6.0_egui-connector-rationale.md`, `todo_v0.6.0_egui-connector-spec.md`, `todo_v0.6.0_egui-connector-plan.md` |
| v0.6.0 (egui widgets) | `todo_egui-widgets-{rationale,spec}.md` |
| v0.6.0 (gpui widgets) | `todo_gpui-widgets-spec.md` |
| v0.6.1 | `todo_v0.6.1_gpui-kit-0.7.1-{rationale,spec,plan}.md` |
| v0.7.0 | `todo_v0.7.0_gpui-kit-0.7.3-{rationale,spec,plan}.md`, `todo_v0.7.0_gpui-kit-0.8.0-{rationale,spec,plan}.md`, `todo_v0.7.0_gpui-kit-0.8.1-{rationale,spec,plan}.md`, `todo_v0.7.0_code-review-plan.md` and its finding ledger `todo_v0.7.0_code-review-findings.md` |
| v0.7.1 | `todo_v0.7.1_kde-hand-overrides-{spec,plan}.md`: the KDE fixes from issue #4's second comment; their rationale stays with the issue, at `docs/issues/0004_kde-hand-overrides-rationale.md`; `todo_v0.7.1_kde-open-items-step1-{spec,plan}.md`: step 1 of the open KDE items (the table's grid and the menu panel); their rationale stays with the issue, at `docs/issues/0004_kde-open-items-rationale.md`; `todo_v0.7.1_gpui-kit-0.9.1-{rationale,spec,plan}.md`: what the GPUI Kit 0.9.1 port left undone (the showcase's new parts, statements, the citations at 0.9.1, the coverage gate, the backlog's upstream entries and the two pins); `todo_v0.7.1_gate-speed-{spec,plan}.md`: `--quick`, nextest and the step cache ported from 0.8.0, and CI's MSRV checks in `--commit` and `--quick` of `scripts/check_release.sh` |
| v0.7.2 | `todo_v0.7.2_egui-0.37-and-gpui-kit-0.10.0-{spec,plan}.md`: egui 0.37 and GPUI Kit 0.10.0; `todo_v0.7.2_egui-0.37-rationale.md`: egui 0.37 in v0.7.2; `todo_v0.7.2_gpui-kit-0.10.0-rationale.md`: GPUI Kit 0.10.0 in v0.7.2; `todo_v0.7.2_kde-focus-ring-and-button-outlines-{spec,plan}.md`: steps 2 and 3 of the open KDE items (the focus ring; a button's border on hover and on keyboard focus); their rationale stays with the issue, at `docs/issues/0004_kde-open-items-rationale.md`; `todo_v0.7.2_kde-hover-outlines-and-toolbar-buttons-{spec,plan}.md`: steps 4 and 5 of the open KDE items (the hover outlines of the check box, the radio button and the combo box; a toolbar button's states); their rationale stays with the issue; `todo_v0.7.1_gpui-widget-icons-rationale.md` and `todo_v0.7.2_gpui-widget-icons-{spec,plan}.md`: gpui-component's own icons follow the theme's icon set; `todo_v0.7.1_caret-blink-rationale.md`, `todo_v0.7.2_caret-blink-{spec,plan}.md`: the text caret's blink; `todo_v0.7.2_kde-open-items-steps6-7-{spec,plan}.md`: steps 6 and 7 of the open KDE items (the default button; the table header's states and the unfocused selection); their rationale stays with the issue; `todo_v0.7.1_batch-speed-rationale.md`: the working rules of the batch of releases 0.7.1 and 0.7.2; `todo_v0.7.2_kde-leftovers-{spec,plan}.md`: issue #4's leftovers (the hover outlines of a menu item and a list row, the menu bar's titles, and the smaller Breeze details, E1 to E14); their rationale stays with the issue, at `docs/issues/0004_kde-leftovers-rationale.md` |
| v0.8.0 | `v0.8.0-{rationale,spec,plan}.md`: the theme model rebuilt (compiled presets, state queries, palettes and patches), built beside the 0.7.2 model and swapped in at the cut; `todo_v0.8.0_model-completeness-{rationale,spec,plan,gap-map}.md`, `todo_v0.8.0_model-completeness-gap-map-{gnome,ios,kde,macos,material,windows,seeds}.md` and `todo_v0.8.0_model-completeness-spec-{widgets,trace-gnome,trace-ios,trace-kde,trace-macos,trace-material,trace-windows}.md`: the first rebuild (written 2026-10-29, stopped 2026-11-13, its branch `v0.8.0-rc1` kept read-only): the gap map of what the six platforms draw that 0.7.2's model could not express, with where each value comes from, and that rebuild's rationale, specification and plan |
| v0.8.1 | `todo_v0.8.1_gpui-kit-0.11.0-rationale.md`: GPUI Kit 0.11.0 for 0.8.1 (decisions D1 to D12), approved, then extended by `todo_v0.8.1_gpui-kit-0.12.0-rationale.md`: 0.8.1 takes GPUI Kit 0.12.0 directly (the engine feature, Rust 1.100.0, the `notify-types` guard, the hover label of the custom button variants, the new parts in the showcase), the KDE Breeze polish of issue #4 (the focused scrollbar handle, `menu.shortcut`) and the dependency refresh (K1 to K17); `todo_v0.8.1_gpui-kit-0.12.0-{spec,plan}.md`: their specification and plan |
| v0.8.2 | `todo_v0.8.2_egui-0.38-rationale.md`: egui 0.38.0 for 0.8.2 (G1 to G13: the breaking changes, the table's style from the theme in the «list» scope, the grid, inline code, the hover fade, `EmbeddedView`, the scroll area's panic); `todo_v0.8.2_gpui-kit-0.13.0-rationale.md`: GPUI Kit 0.13.0 in the same release (H1 to H15: the asynchronous `open_window`, upstream's keyboard-only focus look, `selection` leaving the restored colours, the new parts in the showcase, the lint list, the lock and the refresh); `todo_v0.8.2_{egui-0.38,gpui-kit-0.13.0}-{spec,plan}.md`: their specifications and plans, each with *As built* notes |
| v0.8.3 | `todo_v0.8.3_kde-{spec,spec-gpui,spec-egui,spec-iced,plan}.md`: KDE, the first of the three releases that fix every known error (the rationale, `todo_v0.8.3_correct-values-rationale.md`, C1 to C14, and its fact files stay in `docs/` until 0.8.5): the specification all lanes share (scope, the model's additions, KDE's preset and reader, shadows, the release check, the comparison with Breeze), its parts for the gpui, egui and iced connectors, and the plan, each with *As built* notes; `todo_v0.8.3_gpui-kit-1.0.0-{rationale,spec,plan}.md`: GPUI Kit 1.0.0 in the same release (M1 to M10: official GPUI 0.3.0, the `gpui_platform_web` patch and the gpui connector packaged apart, `WholeWord`, the new parts in the showcase, GPUI Fast 0.1.23, the citations), built on GPUI Kit 1.1.0 in its place, with *As built* notes |
| backlog, no version | `todo_closed.md`: the closed items of `docs/todo.md`, which move there as they close (the first batch on 2026-10-11) |

The v0.5.7 pair `v0.5.7_docs-overhaul-{design,plan}.md` is the exception to
"inputs only": the plan carries an implementation record mapping each of its 16
tasks to the commit that delivered it. It documented the pre-release
documentation pass that produced the current READMEs, `ROADMAP.md`, the expanded
`CONTRIBUTING.md` and `SECURITY.md`, and the crate-relations diagram.

## A note on accuracy

File paths and line numbers throughout the archive were correct when written and
many have since drifted. Treat them as historical pointers. Where an archived
claim was later found to be wrong, the correction was appended in place rather
than overwriting the original — so a section may state something and then
contradict it further down. The later text wins.

The canonical, current sources of truth are `docs/platform-facts.md`,
`docs/property-registry.toml`, and `docs/inheritance-rules.toml`.
