# v0.8.3 (KDE): implementation plan

Status: written 2026-12-14, not yet approved. It builds [todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md)
(the shared part, "S") and its three lane parts ([gpui](todo_v0.8.3_kde-spec-gpui.md), units G1 to G18;
[egui](todo_v0.8.3_kde-spec-egui.md), E1 to E22; [iced](todo_v0.8.3_kde-spec-iced.md), I1 to I21). Why and by
which rules: the [rationale](todo_v0.8.3_correct-values-rationale.md).

## 0. The cost check

| question | answer |
|---|---|
| What single result could refute the design? | Two. *That corrected values bring the showcases nearer to Breeze:* the first comparison, after N3. *That each toolkit can draw a stated shadow within 1/255:* one small test per toolkit, before any widget uses it (T1 to T3). |
| Are they first? | Yes: T1 to T3 follow the lanes' small T0, N3 is the core's third unit. That KDE's own controls can be drawn for the comparison, Kirigami's too, was tried 2026-12-14 (S §6). |
| What waits for them? | The units that draw shadows wait for T1 to T3. The values that need the model's additions (N4) wait for the first comparison. |
| What is built twice? | Nothing on purpose. What the showcases draw by themselves today moves into the crates. |
| What runs side by side? | Four lanes on separate crates, one builder each; the facts, scripts and documents beside them without a builder. |
| What does an agent read? | Its unit's section, S by the headings the unit names, the fact rows the unit names, the code. Not the rationale, this plan or the other lanes. |
| Which tests, when? | While fixing: the tests the change reaches. At a batch's end: `--quick`. At every merge into `v0.8.3-rc1`, the core's included: `--commit`. Once, at the end: the full run. |
| Where is the conversation compacted? | After step 1, at each lane's halfway merge, before the close-out; and whenever it passes 300 k tokens. |

## 1. Places

- **Release branch:** `v0.8.3-rc1`, the main checkout, the core lane's tree. `main` stays at 0.8.2.
- **Lane branches:** `v0.8.3-gpui`, `v0.8.3-egui`, `v0.8.3-iced`, each in a worktree under
  `.claude/worktrees/`, made from `v0.8.3-rc1` and brought up to it after each merge of the core lane. Each
  builds with `-p` its own crates. Its build folder and the worktree go when the lane is done.
- **Limits:** two cargo processes at a time, through `slot.sh` and `lowprio.sh`; four agents, six with two that
  do not build; one Fable agent.
- **Ledger:** `record.md` in the maintainer's scratch-keep folder, `todo_v0.8.3_correct-values/`.
- **CI:** one draft pull request from `v0.8.3-rc1`, opened with the first code merge, closed or merged with
  the release.

## 2. Order

**Step 1: start.** All four lanes at once.

| unit | what (specification) | size | agent, review |
|---|---|---|---|
| N1 | all additions of S §2 but the five widgets of §2.7 (N10), as types and fields that nobody fills, with patches and theme file keys; `states` with its set, which no snapshot shows; `StatusBusy`'s and `StatusCheck`'s icon names and the core's turning cog (S §2.2); `IconColors` and the loader's method of S §3.4, which loads as today until N7; in the snapshots only new empty entries appear, no line changes | M | `implement`; `review` (public API) |
| N2 | `docs/value-findings.toml` for KDE, its generator and the comparing test (S §5, 1 and 2). Most entries are written by hand, as the fact rows are prose, and N3 builds what stands there. So a second agent, which does not see the list, works each value out again from its row and the rationale's C2 and C5, and the differences are settled before N3 starts | L | `implement`; `worker` |
| T0 | in each connector, before N3's values reach it: a line on one edge, a missing least width and a stated tooltip shadow no longer cost the theme (G1's and I2's part on C10), and the test that maps every preset in every context (E1, I2, G1). As no preset of today holds such values, the test also maps each preset patched with them: a line on one edge of every part, no least width, a shadow of two layers on every panel and the tooltip. A one-edge line may be drawn on that edge later, but never fails | S each | the lanes' builders; the session |
| N3 | the values that need no addition (S §3.1), each group as the specification keeps them together; the snapshots; **the first comparison with Breeze** (S §6) | L | `implement`; `preset-validator` and `review` |
| T1 | gpui: G1's shadow test on both engines | S | `implement` |
| T2 | egui: O1 and O2 | S | `implement` |
| T3 | iced: O1 and O2; two ways, plain quads, and four unstretched corner pictures with the straight edges as strips of quads; the cheaper one that meets S §4 on both renderers is taken (a stretched picture is misplaced on tiny-skia) | S | `implement` |
| A1 | `scripts/check_known_errors.py` with its self-test, the classes in `docs/todo.md`, the gates, the citation check, the hard semver check (S §5, 2 to 6) | M | `implement`, no cargo but the last |
| A2 | the state before: layout dumps and pictures of the three showcases under `kde-breeze`, light and dark, kept beside the ledger. Before N1's builder compiles in the same tree | S | the session, the capture announced |
| A3 | the sheets of KDE's own controls (S §6): Qt Widgets by the recipe, Kirigami by QML; their scripts under `docs/evidence/breeze-offscreen/`; after A2, the exceptions with a `?` settled | M | `worker`, no cargo |

N1 goes in first, within hours: every lane waits for its names. Its first commit is the private feature that gives
T0's tests the readers' data (S §7) and the shadow's formula in `tools/test-fixtures` (S §4). The comparison after N3 is the
session's, with the capture announced. T0 is each lane's first work, and N3 merges after
it: today a line on one edge makes the whole gpui theme fail. A lane that has finished its test goes on with
the units of its part that wait for nothing.

**Stop and think** after step 1, if the comparison shows a difference that no row explains, or if a test of T1
to T3 fails in every way its part names. One `design` agent looks at the cause before more is built. This is
not a question to the maintainer unless a decision of the rationale falls.

**Step 2: the lanes.**

| lane | order |
|---|---|
| core | N4 the values of the new fields: marks, motion, timings, segmented control, shadows with the fitting script (S §2, §3.1, §4) **L** · N7 font rendering read, icons in the user's colours (S §3.3, §3.4) **M** · N10 the five new widgets, types and values (S §2.7) **L** · N5 derived from the user's scheme, `kwinrc`, the background window (S §3.2) **L** · N6 reader and detection errors by their rows (S §3.3) **L** · N9 backlog 5727 **M** · N8 citations: no `(uncited)`, no bare default in `presets/kde.rs` **M** |
| gpui | G1, G5, G6, G11 → G2, G3, G4, G7, G10, G13, G14 → G8, G9, G16 → G12, G17 → G15 → G18 |
| egui | E1, E8, E5, E9, E4 → E12, E3, E6, E2 → E10, E7, E11, E13 → E14, E17, E18, E21, E15 → E16, E19, E22 → E20 |
| iced | I1, I3, I6, I12, I21 → I4, I5, I7, I13 → I2, I8, I9 → I10, I11, I14, I17 → I15, I16, I18, I19 → I20 |

- Inside a lane a small unit goes with its neighbour in one batch: one brief, one gate, one review.
- The core's order follows what the others wait for: N7 is needed by G11, G16, E15, E17 and I17, N10 by G17, E22 and I19.
- The core lane merges after each unit, as the others need its values. A lane merges about three times: after its
  first column, in the middle, at the end.
- **Every merge into `v0.8.3-rc1` runs `--commit` first**, the core's too, so that no red run reaches the pull request. Where a
  core unit changes a value a connector's test expects (gpui's `toolkit/geometry.rs` expects the tooltip's shadow in
  `colors.shadow`, for one), the session corrects the expectation in that merge. A merge that needs more than that waits
  for the lane.
- gpui has the most work. When the core lane is through, its builder takes gpui units that are not started yet and
  lie on files of their own, in a worktree of its own.
- A trial that fails is written down in `docs/todo.md` as `[toolkit]`, with what was tried (rationale, C13).
- An error found on the way gets its release by C1's rule and, if it is 0.8.3, a line in the lane's table.

**Step 3: together.** The second comparison with Breeze; the window capture of KWin's title bar, announced first;
the other six presets' snapshots and pictures read for changes no row explains; the contrast report over all
presets and palettes (backlog 3649); what is left over, fixed.

**Step 4: the close-out** (§4).

## 3. How a unit runs

1. **Brief:** the unit's heading in its part, S's headings it names, its fact rows, the files. Also: no search outside
   the repository, no sub-agents, no hook worked around, no code from LGPL or GPL sources, report once.
2. **Test first** where the unit names one; then the code; then the tests the change reaches.
3. **Review:** the session reads a diff of up to a few hundred lines itself; a larger one gets a `review` agent.
   `review-hard` gets the theme's resolution (N1's `states`, N5), G1, E10 and I1.
4. **Gate:** `--quick` per batch, `--commit` before a merge. A unit that fails the same gate twice goes to `implement-hard` or is specified again.
5. **A look:** each lane's merge has pictures of the changed widgets under `kde-breeze`, light and dark, beside
   Breeze's, and one look at `adwaita` and `windows-11`, since the connectors are shared.

## 4. The close-out

1. `check_known_errors.py --version 0.8.3` finds nothing open. What ended as `[toolkit]`, `[unknown]`, `[wish]` or *no longer
   true* is listed for the maintainer.
2. Dependencies refreshed, with a `--commit` run after it.
3. Documents: CHANGELOG (first what moves in layouts; how many of KDE's values have no source; which presets are
   corrected later and in which release; the sentence of 0.8.0 that was untrue), README, release notes, ROADMAP,
   the platform-facts cells of kde.md's section 6.
4. The specification and this plan move to `docs/archive/`, with the two KDE fact files; the check finds them there. The
   rationale and the other fact files stay until 0.8.5.
5. A check of the whole difference by one `design` agent. Version 0.8.3, which makes the comparing test strict.
   Compatibility run, full check, CI green.
6. The asset run, with the desktop unlocked and untouched for some minutes; then the release commit, and on it the full
   check and CI. Nothing changes the tree after it.
7. **The maintainer approves the release.** Only then `scripts/publish_release.sh`.
8. Lane branches, worktrees and their build folders removed; `sweep-target.sh`; `v0.8.4-rc1` from `main`.

## 5. Beside it, for 0.8.4 and 0.8.5

No builder is needed for these, so they run on GitHub's machines and by `worker` agents while the lanes build: the
measuring runs those plans name, the readings of Increase Contrast, Compose 1.5.0's values. They stop when they would
take a slot or an agent from 0.8.3.

## 6. Size and time

N1 to N10, T0 to T3, A1 to A3 and the lanes' 61 units are some 70 pieces of work, about 20 a lane. 0.8.2's move to egui
0.38 took about an hour and a half for each unit, with its reviews, checks and CI. Four lanes that share two build slots
therefore need **about four to seven days**. This is an estimate from one earlier case. The end of step 1 gives a measured
figure, and the maintainer gets it then.

## 7. Risks

- **The shadow test fails in one toolkit.** Then that lane goes on with everything else, and the shadows there get a
  decision of their own; the values stay stated.
- **Two lanes need the same core change.** Only the core lane changes the core crate. A lane that lacks something
  asks for it in the ledger, and gets it with the core's next merge.
- **Four builds fill the disk.** Each worktree has its own build folder, some tens of GB; the work drive normally has
  1 TB free (the maintainer, 2026-12-14). Folders of finished lanes go at once all the same.
- **A toolkit releases a new version meanwhile.** It waits for after 0.8.3, unless it fixes one of the errors.
