# v0.8.3 (KDE): implementation plan

Status: written 2026-12-14 and reworked for speed the same day, not yet approved. It builds [todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md)
(the shared part, "S") and its three lane parts ([gpui](todo_v0.8.3_kde-spec-gpui.md), units G1 to G18;
[egui](todo_v0.8.3_kde-spec-egui.md), E1 to E22; [iced](todo_v0.8.3_kde-spec-iced.md), I1 to I21). Why and by
which rules: the [rationale](../todo_v0.8.3_correct-values-rationale.md). GPUI Kit 1.0.0, which the maintainer put into
0.8.3 on 2026-12-14, has a plan of its own that runs inside this one:
[todo_v0.8.3_gpui-kit-1.0.0-plan.md](todo_v0.8.3_gpui-kit-1.0.0-plan.md) (units U0 to U4).

Approved by the maintainer on 2026-12-15 at 11:17 ("implement v0.8.3", both plans; the ledger). Built from 2026-12-15
on the lane branches, from `9a09e373b` (N1a) and `180baafd2` (N3, on `v0.8.3-values`) in the core, `c120cb0c2` (U1a) in
gpui, `b77cc6ee6` (T0) in egui and `ce87ea18b` (T0) in iced, and not finished: steps 1 and 2 are built, step 3 and the
close-out are to come. Checked on 2026-12-26 against the ledger and the heads core `80c50b6d6`, gpui `aa06b84a6`, egui
`067d6b118` (pushed; a round was running), iced `6ed977c28`, facts `v0.8.3-rc1` `bd9da5cb6` and the integration branch
`v0.8.3-merge` `d357e46bd`: what the build did otherwise than written below is marked *As built*. Checked again on
2026-12-28 against the ledger and `v0.8.3-merge` `496a39f72`, which holds every lane at its last round (core round 92
`37b263435`, gpui round 37k `ffa7e8500`, egui round BE `18c8cc699`, iced round 72b `094b7de54`) and the merge's fix
round M1: steps 1 and 2 are built, step 3 was not made, and of the close-out only item 1 is done.

## 0. The cost check

| question | answer |
|---|---|
| What single result could refute the design? | Two. *That corrected values bring the showcases nearer to Breeze:* the first comparison, after N3. *That each toolkit can draw a stated shadow within 1/255:* one small test per toolkit, before any widget uses it (T1 to T3). |
| Are they first? | Yes: N3, T1 and T3 start on the first day beside N1, T2 right after it. That KDE's own controls can be drawn for the comparison, Kirigami's too, was tried 2026-12-14 (S §6). |
| What waits for them? | The units that draw shadows wait for T1 to T3. The values that need the model's additions (N4) wait for the first comparison. |
| What is built twice? | Nothing. Only the values are worked out twice on purpose, once for the preset and once for the list that tests it (§2, N2). |
| What runs side by side? | Four lanes on separate crates, one builder each; reviews, facts, scripts and documents beside them without a builder. While a batch is reviewed its builder goes on with the next one. |
| What does an agent read? | Its batch's units, S by the headings they name, the fact rows they name, the code. Not the rationale, this plan or the other lanes. |
| Which tests, when? | §3: in a batch only the crate it changes; the gate of the whole workspace seven times, the last of them the full run, each on what several lanes have ready; the full run once more on the release commit. |
| What did 0.8.2 show? | The egui move's units U1 to U4 took 2 h 55 min (05:01 to 07:56 on 2026-12-03), of which the gates named in its ledger took 93 min. Its agents wrote a unit or a fix in 10 to 16 min. So the number of gates decides the pace, and it is cut from about fifty to seven. |
| Where is the conversation compacted? | Before step 1, after it, in the middle of step 2, before the close-out; and whenever it passes 300 k tokens. |

*As built:* the refuting results came first, as planned, all on 2026-12-15: T3 (iced, `260e51e7e`: plain quads on cells
of physical pixels, at most 0.76 steps of 255), T2 (egui, `0a9356537`: the mesh within one step at rings 0.09 sigma
apart, not at 0.18), T1 (gpui, `fb6ecd129`: gpui's own shadow missed by up to 26.17 steps, so a mesh of its own, within
0.71), and the first comparison at 13:19 (the shared part, §6). None refuted the design. What the table did not foresee
was the work after the units: the rows measured on KDE's own controls during the build (kde-more.md K279 to K1163,
probes Q1 to Q62, on the core lane) and the datums decided from them (the shared part's §2.6, *As built*), which the
lanes built in rounds (§2, *As built*).

## 1. Places

- **Release branch:** `v0.8.3-rc1`, the main checkout. Nobody builds product code there: it is where the session merges,
  runs the gates and makes the pictures, so a gate never meets a half-made edit and its step cache stays warm. `main`
  stays at 0.8.2.
- **Lane branches:** `v0.8.3-core`, `v0.8.3-gpui`, `v0.8.3-egui`, `v0.8.3-iced`, each in a worktree under
  `.claude/worktrees/`, made from `v0.8.3-rc1`; `v0.8.3-values` for N3 alone, which merges into `v0.8.3-core` once T0 is in
  all three lanes; `v0.8.3-checks` for A1, which builds nothing. Each builds with `-p` its own crates. The worktree and its
  build folder go when its work is merged.
- **What a lane needs from the core** it takes from `v0.8.3-core` as soon as that batch's own tests and review are done.
  It does not wait for a gate. The lane's builder corrects what its own tests expected of the old values, as gpui's
  `toolkit/geometry.rs` expects the tooltip's shadow in `colors.shadow`.
- **Limits:** two cargo processes at a time, through `slot.sh` and `lowprio.sh`; four agents, six with two that
  do not build; one Fable agent.
- **Ledger:** `record.md` in the maintainer's scratch-keep folder, `todo_v0.8.3_correct-values/`.
- **CI:** one draft pull request from `v0.8.3-rc1`, opened with the first gate, closed or merged with the release.

*As built:* more branches than these. Second builders worked on `v0.8.3-gpui-b`, `v0.8.3-egui-b` and `v0.8.3-iced-b`, all of
whose work is in their lanes (gpui-b's head `f42dd2b5c`, 2026-12-22; egui-b merged on 2026-12-22, `9672814f0`), held work on
`v0.8.3-iced-held`, agents that wrote code without cargo on `v0.8.3-gpui-w6`, `-w7`, `v0.8.3-egui-w10` to `-w13`,
`v0.8.3-iced-w3` and `v0.8.3-core-p2`, and the documents on a docs lane (`v0.8.3-docs-sync`, then `v0.8.3-docs`). From
2026-12-23 the merges and gates run on an integration branch, `v0.8.3-merge` (made at 01:00 in its own worktree; its
first merge pushed at 02:20, `87a823f08`), and not on `v0.8.3-rc1`, which since holds the measured facts alone. The
limit of four agents went on 2026-12-15 at 13:06: the maintainer allowed any number that do not build, the builds
staying at two cargo processes (the ledger). On 2026-12-23 at 05:57 no pull request was open and CI had not run on
`v0.8.3-merge` (the close-out checklist beside the ledger, its §3); not checked here since.

*As built (checked 2026-12-28):* the lanes' last merges into `v0.8.3-merge` were made from 2026-12-27 at 22:34 (core,
`cdd634121`) to 2026-12-28 at 03:54 (gpui, `99ce3145c`); egui and iced at 03:47 (`1741df745`, `77624e63e`). On
2026-12-28 at 06:11 the build folders of the converged worktrees (core, egui, egui-w14, gpui, iced) were removed for a
full disk, and every later fix is made on the merge tree (the ledger). The worktrees and branches themselves, a pull
request and CI on `v0.8.3-merge` were not checked here.

## 2. Order

**Step 1: start.**

| unit | what (specification) | size | agent, review |
|---|---|---|---|
| N1 | all additions of S §2 but the five widgets of §2.7 (N10), as types and fields that nobody fills, with patches and theme file keys; `states` with its set, which no snapshot shows; `StatusBusy`'s and `StatusCheck`'s icon names and the core's turning cog (S §2.2); `IconColors` and the loader's method of S §3.4, which loads as today until N7; in the snapshots only new empty entries appear, no line changes. **First commit, given to the lanes at once:** the private feature with the readers' data (S §7) and the shadow's formula in `tools/test-fixtures` (S §4). **Last:** the comparing test (S §5, 2) | M | `implement`; `review-hard` for `states`, `review` for the rest (public API) |
| N2 | `docs/value-findings.toml` for KDE (S §5, 1), worked out from the fact rows and S. Its writer does not see the preset's new values and N3's and N4's builders do not see the list, so the comparing test checks two separate readings of the source. The session keeps the list beside the ledger, runs the test, settles the differences, and commits each part of the list after the values it tests | L | `worker`, no cargo |
| N3 | the values that need no addition (S §3.1), from the fact rows, each group as the specification keeps them together, each with its source (C7); the snapshots; **the first comparison with Breeze** (S §6). Built beside N1, as it needs none of its names | L | `implement`; `review`, which also opens the fact rows and checks that each citation supports its value |
| T0 | in each connector, before N3's values reach it: a line on one edge, a missing least width and a stated tooltip shadow no longer cost the theme (G1's and I2's part on C10), and the test that maps every preset in every context (E1, I2, G1). As no preset of today holds such values, the test also maps each preset patched with them: a line on one edge of every part, no least width, a shadow of two layers on every panel and the tooltip. A one-edge line may be drawn on that edge later, but never fails | S each | the lanes' builders; the session |
| T1 | gpui: G1's shadow test on both engines | S | `implement` |
| T2 | egui: O1 and O2 | S | `implement` |
| T3 | iced: O1 and O2; two ways, plain quads, and four unstretched corner pictures with the straight edges as strips of quads; the cheaper one that meets S §4 on both renderers is taken (a stretched picture is misplaced on tiny-skia) | S | `implement` |
| A1 | `scripts/check_known_errors.py` with its self-test, the classes in `docs/todo.md`, the gates, the citation check, the hard semver check (S §5, 3 to 7) | M | `worker`, no cargo but the last; the session |
| A2 | **done 2026-12-14:** the state before, kept beside the ledger: 0.8.2's three showcases as built programs, so any page can still be drawn, and their Basic page under `kde-breeze`, light and dark, with the layout dumps | - | - |
| U0, U1a, U1b, U2 | GPUI Kit 1.0.0 ([its plan](todo_v0.8.3_gpui-kit-1.0.0-plan.md)): U0, the two icon files, on `v0.8.3-rc1` before the lane branches are made; U1a and U1b, the move, and U2, the line map, as the gpui lane's first work | S, M, M, M | the session; `implement` |
| A3 | the sheets of KDE's own controls (S §6): Qt Widgets by the recipe first, Kirigami by QML; their scripts under `docs/evidence/breeze-offscreen/` | M | `worker`, no cargo |

Started together: N1 and N3, with N2 and A3 as the two that do not build, since the first comparison needs A3's sheets; the
gpui lane with U1a, U1b and U2 of GPUI Kit 1.0.0 at once and T0 and T1 at N1's first commit, and the iced lane (T0, T3) at
N1's first commit. The egui lane (T0, T2) follows when N1 is through, A1
when N2 or A3 is. If the comparison is not there when N3 is merged, the core goes on with N7, which does not depend on it. T0 is each lane's first work, and no lane
takes N3's values before it: today a line on one edge makes the whole gpui theme fail. N1 and N3 change the same snapshots; the
one merged later makes them anew. A lane whose tests are through goes on with its batches.

**Stop and think** after step 1, if the comparison shows a difference that no row explains, or if a test of T1
to T3 fails in every way its part names. One `design` agent looks at the cause before more is built. This is
not a question to the maintainer unless a decision of the rationale falls.

**Step 2: the lanes.** One batch is one fresh agent, one brief and one review. Nothing in a batch waits for a later one
(checked by a script against the units' "waits for").

| lane | batches, in order |
|---|---|
| core (6) | N4 the values of the new fields: marks, motion, timings, segmented control, shadows with the fitting script (S §2, §3.1, §4) **L** · N7 font rendering read, icons in the user's colours (S §3.3, §3.4) **M** · N10 the five new widgets, types and values (S §2.7) **L** · N5 derived from the user's scheme, `kwinrc`, the background window (S §3.2) **L** · N6 reader and detection errors by their rows (S §3.3) **L** · N9 backlog 5727, with N8, the citations N3 to N5 did not touch: no `(uncited)`, no bare default in `presets/kde.rs`; its commit puts `kde-breeze` on the list of `check_preset_citations.py`, which until then stays empty **M** |
| gpui (13) | G1 · U3 · U4 · G5 G6 · G11 G10 · G2 G3 · G4 G7 · G13 G14 · G8 · G16 G9 · G12 · G17 G15 · G18 |
| egui (11) | E1 E5 E8 · E9 E4 · E12 E6 · E3 · E2 E21 · E10 · E7 · E11 E13 · E14 E15 E17 E18 · E16 · E19 E22 E20 |
| iced (13) | I1 · I3 I12 I21 I17 · I6 · I4 I5 · I13 · I7 I2 · I8 · I9 · I14 I10 · I11 · I15 · I16 I18 · I19 I20 |

- The core's order follows what the others wait for: N7 is needed by G11, G16, E15, E17 and I17, N10 by G17, E22 and I19. A
  unit whose values come later is built with a patched theme and looked at when they are in.
- When the core lane is through, its builder takes batches of the longest lane that lie on files of their own, in a
  worktree of its own.
- **Documents all lanes would change** (`docs/todo.md`, ROADMAP, the `[parity]` part of `docs/showcase-exceptions.toml`,
  CHANGELOG) are not touched by the connector lanes. The part on widget coverage is: a batch that shows a widget removes
  its line there, as the gate refuses a line for a widget that is shown. So is `scripts/connector_parity_exceptions.toml`. A batch's report names the rows it ended, and D1 writes them once. Each crate's README and its
  showcase stay the lane's own.
- A trial that fails is reported as `[toolkit]`, with what was tried (rationale, C13).
- An error found on the way gets its release by C1's rule and, if it is 0.8.3, a line in the lane's table.

**Step 3: together.**

| unit | what | agent |
|---|---|---|
| D1 | one layout dump of the three showcases for all lanes, for the eleven exceptions S §6 names; then the shared documents from the batches' reports | `worker` |
| D2 | the second comparison with Breeze, every page; the window capture of KWin's title bar, announced first; the other six presets' snapshots and Basic pages read for changes no row explains; the contrast report over all presets and palettes (backlog 3649) | the session |
| D3 | what D1 and D2 leave over, fixed | the lanes' builders |

*As built:* step 1 on 2026-12-15, as the table has it: N1 in two parts, N1a (`9a09e373b`) and N1b (`6579388b7` to
`0329d2a3f`); N3 on `v0.8.3-values` (`180baafd2`, 11:55, 34 minutes); A3's sheets on `v0.8.3-checks` (`f55434a80`,
`113f07162`, 11:33); N2's list beside the ledger (830 entries, 11:37); A1 with its review's fixes (`f16cdfc54`,
`3454199ea`, `d1a6d7bbb`, 12:15); T0 to T3 (§0, *As built*). Step 2's batches followed on 2026-12-15 and 2026-12-16:
every unit of the core (N4 to N10), of the three lanes (G1 to G18, E1 to E22, I1 to I21) and of GPUI Kit 1.0.0 (U1a to
U4) has its first commits, which name it, in those two days, the second builders of §1 beside the first. A batch took 22 to 39 minutes with its review, against the 45 to 60 of §6
(measured 2026-12-15, 13:04). The work then went on otherwise than planned: after a pause for the weekly limit
(2026-12-16, 22:16, to 2026-12-21) the lanes worked in **rounds**, one agent (fresh, but for rounds resumed after an interruption), one brief and one
review each, the
review's findings riding with the next round, until core round 80, gpui round 35, egui round AQ and iced round 59 at the
heads checked. The rounds built what the measurements during the build and the decisions after the units asked for
(§0, *As built*), with the core's rounds first and the lanes merging the core's pushes. Step 3 has not begun: the
layout dump D1 and the second comparison D2 at the end are to come (the shared part, §6, *As built*).

*As built (checked 2026-12-28, `496a39f72`):* the rounds went on to core round 92 (converged 2026-12-27), gpui 37k,
egui BE and iced 72b (converged 2026-12-28 between 03:03 and 03:54). On 2026-12-27 at 10:12 the maintainer ruled that
0.8.3 fixes only the defects it brought in, the older ones going to 0.8.4, with no more probes; the lanes' open entries
were then triaged in three parts and applied on 2026-12-28 (`a789f1c7a`: 64 closed, 83 moved to 0.8.4 and 13 to
`[measure 0.8.4]`, 3 `[toolkit]`, 5 split; the ledger). The code agents' branches `v0.8.3-gpui-w14` to `-w16` and the
gpui lane's GPUI Kit 1.1.0 showcase work (w12) went to 0.8.4 (§7). Step 3 was not made: no layout dump (D1), no second
comparison (D2) and so no D3; the exceptions D1 was for are closed with corrected reasons or `[error 0.8.4]` (the
shared part, §6, *As built*).

**Step 4: the close-out** (§4).

## 3. How a batch runs

1. **Brief:** the units' headings in their part, S's headings they name, their fact rows, the files. Also: no search outside
   the repository, no sub-agents, no hook worked around, no code from LGPL or GPL sources, report once.
2. **Test first** where the unit names one; then the code.
3. **The batch's own tests,** minutes instead of the workspace's: formatting, `clippy`, `cargo nextest run`, `cargo test --doc`
   and `check_strict_panic.sh` with `-p` the crate it changes and the features its code stands under;
   `check_connector_parity.py` and `check_widget_coverage.py` where it adds a function or a sample; gpui's on both engines.
   N1 and N10 also run `cargo semver-checks` on the core, since a break of the public API has to show before the lanes
   build on it.
4. **Review:** the session reads a diff of up to a few hundred lines itself; a larger one gets a `review` agent.
   `review-hard` gets the theme's resolution (N1's `states`, N5), G1, E10 and I1. The findings go into the lane's next batch
   as its first commit (measured 2026-12-15: a fix round as its own agent took 11 to 16 minutes and 130 to 280 k tokens,
   mostly reading in again); a batch is merged only with its fixes. A separate fix agent only where another lane is about
   to build on the reviewed code, or for a lane's last batch.
5. **The gates.** The session merges what the lanes have ready into `v0.8.3-rc1`, runs one gate on the result, then
   pushes, which starts CI. A gate that finds an error holds back only the lane whose crate it is in;
   that lane's fix runs the steps it reaches again.

   | gate | when | run |
   |---|---|---|
   | 1 | the end of step 1 | `--commit`, the docs.rs emulation (N1's private feature has to build on its three targets) |
   | 2, 3, 4 | step 2, at about a quarter, a half and three quarters of the batches | `--quick` |
   | 5 | the end of step 2, with the dependencies refreshed, so that no gate is needed for them alone | `--commit` |
   | 6 | the end of step 3 | `--quick`; the comparing test prints no open entry of 0.8.3 |
   | 7 | after the documents and the version of the close-out | full |

   Gates 1 to 6 also run what both modes leave out: gpui's tests on GPUI Fast, and `cargo semver-checks` on the published
   crates (4 min 18 s for six, as `check_release.sh` records).

   `--quick` runs the same steps as `--commit` and skips a step only where nothing it reads has changed since it last
   passed. So `--commit` adds something only now and then, and the project's rule "`--quick` per task, `--commit` every
   third" is replaced by this table for this plan. What it costs: an error that only the whole workspace shows is found
   some hours later than today. It is then in one of at most four lanes, whose crates are apart.
6. **A look** at each gate: the changed pages of the three showcases under `kde-breeze`, light and dark, beside Breeze's
   sheet, and the Basic page under `adwaita` and `windows-11`, since the connectors are shared. **On a hidden display**
   (Xvfb, the window focused with `xdotool`), so the maintainer's desktop is not touched. Tried 2026-12-14 with 0.8.2's
   three showcases: 5 s a picture, and at most 0.13 % of the pixels differ from the released pictures (the spinner's phase,
   the caret, the icon theme's label, KWin's rounded lower corners, and iced's check marks and arrows, whose cause was not
   looked for). `check_showcase_parity.py` reads those dumps too, so the parity check is clean before the asset run.
7. A batch that fails its tests twice for the same reason goes to `implement-hard` or is specified again.

*As built:* item 3 was narrowed twice at the maintainer's word (2026-12-23 at 01:00 and 19:31, and once more on
2026-12-24 at 18:56): a lane's round runs the tests its change reaches, GPUI Fast only for engine code; the whole set and
both gpui engines run on the merged tree, once for a batch of merges; the core keeps its whole suite, as the lanes take
its pushes. Item 5's seven numbered gates were not run as numbered. Gate 1's list was read against the branches on
2026-12-22 (`prep/gate-1-status.md` beside the ledger); from 2026-12-23 the lanes were merged into `v0.8.3-merge`, the
first time with `--commit` (25 failing steps, sent to their lanes), then batch by batch with the merge gate on the
merged tree, the last merge pushed on 2026-12-25 (`d357e46bd`). Gate 5's refresh and gate 7's full run belong to the
close-out and have not been run. The CHANGELOG is written once at the close-out from the rounds' reports, not by the
lanes (2026-12-24, 18:56; the ledger).

*As built (checked 2026-12-28, `496a39f72`):* on the tree with every lane at its last round, the merge gate
(`check_release.sh --commit`, 2026-12-28 03:57 to 07:40) failed 23 of 158 steps, from nine causes; the merge's fix round
M1 (nine commits, `4205c16bc..496a39f72`, reviewed by the session) fixed all but one: egui's
`the_basic_tool_buttons_are_one_size` fails in the build without default features. It also put the zbus advisory
RUSTSEC-2026-0724 on the ignore list with its reason and an `[error 0.8.4]` entry. The regression reviews of
2026-12-28 (one per crate, v0.8.2 against `496a39f72`) found must-fixes in the core and egui and a missing CHANGELOG
entry for gpui (the shared part, §7, *As built*). After `496a39f72` came rounds M2 (`812639a67`, `0f0ee8263`,
`ee053f5d7`, `81fc95843`, `1397d1d50`) and M3 (`7e6a55ec3`, `8b3f0db91`, `6daa328b4`, `444d608b8`, `0912dff6a`, and
the tool buttons' least size, `b41ee1c2e`, `ebc5a590d`, `085aae90c`, `863788a61`), then the integration fixes
(`7e2b0e5f9`, `3cef72556`, `7ff0653c0`), to `d405c5aef`: they decided egui's tool button sizes behind the failing test
(`812639a67`), fixed the core's and egui's must-fixes, and the final CHANGELOG section holds gpui's entry (the shared
part, §7, *As built*). Whether the merge gate ran again on the merged tree was not checked here.

## 4. The close-out

1. `check_known_errors.py --version 0.8.3` finds nothing open. What ended as `[toolkit]`, `[unknown]`, `[wish]` or *no longer
   true* is listed for the maintainer.
2. Documents: CHANGELOG (first what moves in layouts; how many of KDE's values have no source; which presets are
   corrected later and in which release; the sentence of 0.8.0 that was untrue), README, release notes, ROADMAP,
   the platform-facts cells of kde.md's section 6.
3. What a release cannot take back, read once more by one `design` agent: the difference of the public API and of the theme
   file's keys since 0.8.2. The rest of the code was reviewed batch by batch and is not read again.
4. The specification and this plan move to `docs/archive/`, with the two KDE fact files; the check finds them there. The
   rationale and the other fact files stay until 0.8.5.
5. Version 0.8.3, which makes the comparing test strict. Compatibility run, full check (gate 7), CI green.
6. The asset run, with the desktop unlocked and untouched for some minutes, the one time it is needed besides the title bar's
   capture; then the release commit, and on it the full check and CI. Nothing changes the tree after it.
7. **The maintainer approves the release.** Only then `scripts/publish_release.sh`.
8. Lane branches, worktrees and their build folders removed; `sweep-target.sh`; `v0.8.4-rc1` from `main`.

*As built:* not begun at 2026-12-26; its steps are listed in `prep/close-out-checklist.md` beside the ledger. Of
item 2, the CHANGELOG and the platform-facts cells of kde.md's section 6 are the docs lane's work in progress. Item 4,
decided on 2026-12-26 (`prep/release-decisions-1226.md`, option A): the two KDE fact files stay in
`docs/todo_v0.8.3_correct-values-facts/` with the other fact files until 0.8.5, when the whole folder moves to
`docs/archive/` as one. `check_known_errors.py` reads the fact files from exactly one folder, and the KDE entries of
`docs/value-findings.toml` name kde.md's and kde-more.md's rows, which it reads in every later release's check.

*As built (checked 2026-12-28, `496a39f72`):* item 1 is done: `check_known_errors.py --version 0.8.3` finds nothing
open (`4205c16bc`, 2026-12-28 04:18), after the triage of §2's *As built*; its list for the maintainer was not
found as a document of its own. At `496a39f72` items 2 to 8 were not reached: `CHANGELOG.md` held an unreleased 0.8.3
section, its final text a draft beside the ledger (`prep/changelog-0.8.3-final-section.md`), and the version was not
set. At `d405c5aef`: of item 2, the CHANGELOG's final 0.8.3 section is committed (`9cc1990dd`, with later lines in
`14640a570`, `f8709c717` and `69899c388`), still headed unreleased, and the ROADMAP gives 0.8.3 as built
(`ffd4b4f26`); the README, the release notes and the platform-facts cells were not checked here. Item 3 was not
checked here. Item 4 is done (`87767aac2`): the specification, its three lane parts and this plan are in
`docs/archive/`, the two KDE fact files staying by option A above. Of item 5, the version is 0.8.3 (`ca19958c5`),
which makes the comparing test strict, and `d405c5aef` records it green at 0.8.3. The compatibility run, the full
check, CI, the asset run, the release commit, the maintainer's approval, the release and item 8 are still to come.

## 5. Beside it, for 0.8.4 and 0.8.5

No builder is needed for these, so they run on GitHub's machines and by `worker` agents while the lanes build: the
measuring runs those plans name, the readings of Increase Contrast, Compose 1.5.0's values. They stop when they would
take a slot or an agent from 0.8.3.

## 6. Size and time

Some 50 batches: the core's 8 (N1 and N3 in step 1, six in step 2), the lanes' 37 and GPUI Kit 1.0.0's U1a, U1b and U2
in step 1, and the sheets, list and scripts beside them. The longest lanes, gpui and iced, have 13 in step 2. A batch is thought to take 45 to 60 minutes with its review, as its units are larger than
0.8.2's; nobody has measured that figure. With it the longest lane needs 10 to 13 hours of work, step 1 two or three
before it, step 3 half a day. The close-out takes about 5 hours, as 0.8.2's did from its dependency refresh to the first
commit of its assets (21:36 to 02:11), and longer where an asset run has to be repeated. Together **about two to four
days**. The end of step 1 gives a measured figure, and the maintainer gets it then.

*As built:* the batches were shorter than thought (22 to 39 minutes, §2), and steps 1 and 2's batches were done in two
days, 2026-12-15 and 2026-12-16. The build as a whole was not: from 2026-12-15 at 11:22 to 2026-12-26 it has run eleven
calendar days, with the pause of 2026-12-17 to 2026-12-20, and is not finished. The time went to the rounds after the
units (§2): about 80 in the core, 35 in gpui, 43 in egui (A to AQ) and 59 in iced at the heads checked.
*As built (checked 2026-12-28):* the lanes converged on 2026-12-27 (core, round 92) and 2026-12-28 (gpui 37k, egui BE,
iced 72b), thirteen calendar days after the start; by then the rounds were 92 in the core, 37 in gpui (with lettered
sub-rounds to 37k), A to BE in egui and 72 in iced (to 72b). The close-out was not finished at `496a39f72`, nor at
`d405c5aef` (§4, *As built*).

## 7. Risks

- **The shadow test fails in one toolkit.** Then that lane goes on with everything else, and the shadows there get a
  decision of their own; the values stay stated.
- **Two lanes need the same core change.** Only the core lane changes the core crate. A lane that lacks something
  asks for it in the ledger, and gets it with the core's next merge.
- **Four builds fill the disk.** Each worktree has its own build folder, some tens of GB; the work drive normally has
  1 TB free (the maintainer, 2026-12-14). Folders of finished lanes go at once all the same.
- **A toolkit releases a new version meanwhile.** It waits for after 0.8.3, unless it fixes one of the errors or the
  maintainer puts it in, as GPUI Kit 1.0.0 (2026-12-14; its own plan).
  *As built:* GPUI Kit 1.1.0 was published on 2026-12-21; the gpui lane stays on 1.0.0, and a survey of 1.1.0 runs
  beside the build (the ledger, 2026-12-26). Its caret requirement lets the close-out's `cargo update` take 1.1.0, so
  the close-out decides it.
  *As built (checked 2026-12-28):* the gpui lane moved to 1.1.0 the same day (`47bb69536`, 2026-12-26 10:48: the
  floors and the lock to 1.1.0, GPUI Fast 0.1.24), and on 2026-12-27 at 13:03 the maintainer ruled that 0.8.3 supports
  GPUI Kit 1.1.0 alone; drawing 1.1.0's new widgets stays for 0.8.4 (w12's showcase work, reverted from the lane by
  `0ba47bd20`).
