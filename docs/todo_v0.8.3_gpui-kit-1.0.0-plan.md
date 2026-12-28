# v0.8.3 (GPUI Kit 1.0.0): implementation plan

Status: written 2026-12-15, checked (two first-pass reviews and a confirming check, then read again against the sources, its packaging path measured on GPUI Kit 1.0.0); approved by the maintainer on 2026-12-15 at 11:17 with the KDE plan
("implement v0.8.3"). Built that day (U0 `5259ef7af` on `v0.8.3-rc1`; U1a `c120cb0c2` to U4 `57e7851ba` and the
review's fixes, head `9652ad33a`, on `v0.8.3-gpui`; U3's last item `971efe6ff`) and checked on 2026-12-26 against the
lane heads core `80c50b6d6`, gpui `aa06b84a6`, egui `067d6b118` and iced `c04583095` (the lanes still in rounds): what
the build did otherwise than written below is marked *As built*. Checked again on 2026-12-28 against the merged tree
`496a39f72` (`v0.8.3-merge`): 0.8.3 builds on GPUI Kit 1.1.0 and requires it alone (`47bb69536`, the round after it
`0ea73d3b5` to `7b535562c`; the specification's part "As built: GPUI Kit 1.1.0"). It builds [the specification](todo_v0.8.3_gpui-kit-1.0.0-spec.md) (U0
to U4); why: [the rationale](todo_v0.8.3_gpui-kit-1.0.0-rationale.md). It is part of 0.8.3 and runs inside
[the KDE plan](todo_v0.8.3_kde-plan.md), whose places, limits, batch rules, gates and close-out hold unchanged; this
plan says only what the move adds to them.

## 0. The cost check

| question | answer |
|---|---|
| What single result could refute the design? | That the workspace builds and the tests pass on 1.0.0 with the patch: measured by the trial (rationale §1.5), green but for names, citations and two GPUI Fast behaviours. That no page looks different in a way no fact explains: the scene comparison (§1). That the gpui connector can be packaged as it will be uploaded while the patch exists: a trial script, measured on 1.0.0 locally and on GitHub's runner (rationale M4b) |
| Is it first? | Yes: the trial ran before these documents; the comparison and the packaging trial ran before approval on the trial branch |
| What waits for it? | U3's list of stated changes takes what the comparison finds |
| What is built twice? | Nothing. The KDE lane's units are built once, on 1.0.0, because the move comes first in the lane; their citations are written at 1.0.0, not moved later |
| What runs side by side? | U0 on `v0.8.3-rc1` before the lanes branch; U1 and U2 in the gpui worktree while the core lane builds N1 and N3; U3 and U4 in the gpui lane beside the other lanes |
| What does an agent read? | Its unit in the specification, Part A, the files it names, the code; for U2 the citation gates' output |
| Which tests, when? | The batch's own, on both engines (spec Part A); the workspace only in the KDE plan's gates |
| Where is the conversation compacted? | As the KDE plan says; this plan adds no phase |

## 1. Before approval: the scene comparison (done 2026-12-15)

Done: three differences, each explained by a fact (rationale §1.6), now in U3; and one old error seen in the captures,
the alerts' icons under Breeze, now in the KDE lane's G11 (U4 states that the page's heading holds once G11 is in).
What was planned:

On the trial branch, with 0.8.2's probe of every page's painted scene
(`scratch-keep/todo_v0.8.2_gpui-kit-0.13.0-plan/scene-compare/probe.rs`), the same source on `v0.8.3-rc1` (0.13.0) and on
the trial (1.0.0): the eleven pages at rest in a tall test window, under kde-breeze, adwaita, material-3, windows-11 and
macos-tahoe (light), on both engines; then the Basic, Layout and Feedback pages on the hidden display under kde-breeze,
light and dark, beside 0.13.0's. One `implement` agent, in the trial worktree, nothing committed but the probe on the
trial branch. What it finds that the rationale's §1.2 does not explain is added there and to U3 before the documents go
to the maintainer.

Beside it, one CI run of the trial branch (a draft pull request, closed when the run ends, announced as expected red for
the 11 known test failures): macOS and Windows are the targets no local build reaches, and a failure there would
change the design before any unit is built.

## 2. The units in 0.8.3

| unit | where | when | size | agent, review |
|---|---|---|---|---|
| U0 | `v0.8.3-rc1`, before the lane branches are made | the first commit after approval | S | the session; the data files are checked by their tests, a change to `icon_sources.rs` is reviewed by the session |
| U1a | gpui lane | step 1, first | M | `implement`; `review` (the manifest, the patch, the scripts, the workflow) |
| U1b | gpui lane | step 1, after U1a | M | `implement`; the session (the canary, the tables, the tests) |
| U2 | gpui lane | step 1, after U1b | M | `implement`; the session reads the report's list of changed citations |
| U3 | gpui lane | step 2, after G1 | M | `implement`; the session |
| U4 | gpui lane | step 2, after U3 | M | `implement`; `review` |

The gpui lane becomes: **step 1** U1a · U1b · U2 · T0 · T1 (T0 and T1 wait for N1's first commit as before); **step 2** G1 · U3 ·
U4 · G5 G6 · G11 G10 · G2 G3 · G4 G7 · G13 G14 · G8 · G16 G9 · G12 · G17 G15 · G18. U3 and U4 change the showcase's
`demo.rs` and `info/` files that later G units change too; they come early so that those units build on them.
*As built:* U1a, U1b, U2, T0 and T1 in that order; then U3 and U4 as one batch (14:21 to 15:54, the builder stopped by a
network outage at 15:38 and resumed with its uncommitted state), before G1's main part, whose builder started at 15:54. One
review read U3 and U4 together and asked for rework: the native expander's Widget Info claimed a focus ring it never
draws, the whole-word test asserted no toggled state, the close button's colour roles were not named for the button;
fixed in G1's batch (`0c2929228` to `9652ad33a`). U3's item on the fallback check box was not in that batch: a hook
refused upstream's formula, and it was built from named constants in the G5/G6 batch (`971efe6ff`).

- **Gate 1** (end of step 1) holds U0 to U2, so the first gate of the whole workspace is already on 1.0.0. Its
  `--commit` run skips packaging, so the session runs `scripts/publish_gpui_alone.sh --check` by hand at gate 1, on a
  throwaway commit whose version is not on crates.io, as U1a's done-criterion does. *As built:* the ledger records
  no gate at the end of step 1: the lanes went on in rounds, and "gate 1" became the list for the lanes' merge, not
  made at the heads checked. The script's check ran in U1a's done-criterion (the ledger, 11:50: the check, the run
  killed in the middle and the run after it passed); no run by hand at a gate is recorded. The close-out's full check
  runs it in the place of the gpui connector's packaging line.
- **CI:** the trial branch ran CI once before approval (§1): the 10 known name failures on Linux, the GPUI Fast showcase built on Windows and macOS (rationale §1.5). CI builds the default engine
  on Linux alone, as at 0.13.0; macOS and Windows build GPUI Fast.
- **The trial branch** stays until U1a is merged (U1a may take its commits, and the trial script from the record),
  then goes: the local branches `v0.8.3-gk1-trial` and `v0.8.3-gk1-base`, the worktree and its build folder (draft pull
  request #16 and its remote branch were removed when the CI run ended, the packaging trial's throwaway branch when
  its run ended). *As built:* the trial's worktree and its build folder were removed on 2026-12-22 (the ledger); the
  local branches `v0.8.3-gk1-trial` and `v0.8.3-gk1-base` were still there on 2026-12-26, left to the close-out.
  On 2026-12-28 they still are, with the 1.0.0 trial's `v0.8.3-gpui-k100` (local and on origin) and the gpui writers'
  branches not merged, `v0.8.3-gpui-w12` to `-w16` (local and on origin), which the 0.8.4 entries name.

## 3. In the KDE plan's close-out

- **Upstream's fix:** before the dependency refresh of gate 5 and again before close-out step 5 (before the
  compatibility and asset runs, whose stamps a floor move would stale), the session checks
  crates.io for a gpui-kit release whose `gpui_platform_web` has the relaxed pin. If there is one: the floor moves to
  it, the copy, the `[patch]`, the `exclude`, `scripts/publish_gpui_alone.sh` (and its calls: the release check's
  packaging line, its dirty-tree warning and its printed fallback, `publish.yml`'s `package` job and its gpui step,
  which also goes back before the egui crates, return to Cargo's own commands; its line in `scripts/README.md` and
  `CONTRIBUTING.md`'s sentence on the separate check go) and the README's
  limitation go, in one commit, tested as U1. If not: the CHANGELOG states the limitation, and the backlog keeps the `[toolkit]` entry.
- **CHANGELOG:** GPUI Kit 1.0.0 and official GPUI 0.3.0 by default, GPUI Fast 0.1.23; `WholeWord`; the new samples;
  the limitation if it still holds.
- **The compatibility run** writes the README's "Verified against" line; the asset run makes every picture anew (both
  were already in the close-out).
- These three documents move to `docs/archive/` with the KDE ones.

*As built (2026-12-26, at the heads checked):* none of the three steps is made yet. The upstream check is not: on
this machine Cargo's registry holds GPUI Kit 1.1.0 (its index entry written on 2026-12-23), whose manifest still asks
`gpui`, `gpui_platform` and `gpui_web` at `=0.3.0`, so it brings no relaxed pin; the registry's index entry of
`gpui_platform_web`, last written on 2026-12-14, lists 0.3.0 alone, and crates.io itself was not asked. The CHANGELOG
holds the move, marked **breaking**, with the limitation, and the workspace's patch under *Development*; `WholeWord`
and the new samples are not in it. The README's "Verified against" line is still 0.13.0's, for the compatibility run.

*As built (at `496a39f72`, 2026-12-28):* the floor is GPUI Kit 1.1.0 (rationale M1's note), which still depends on
`gpui_platform_web` 0.3.0 with the exact pin, so the copy and the script stay; the ledger records no check of
crates.io up to the documents step. The CHANGELOG's final 0.8.3 section names GPUI Kit 1.1.0, official GPUI 0.3.0 and
GPUI Fast 0.1.24, `WholeWord` and the new samples, and the limitation. The "Verified against" line is still 0.13.0's,
for the compatibility run. The three documents move to `docs/archive/` with the KDE ones at the archive step.

## 4. Size and time

Five batches in the gpui lane and one small commit before it. 0.8.2's GPUI Kit 0.13.0 move needed a trial, a line map
and seven units over one day; this move's trial is done and its port was one line. U1a, U1b and U2 fall in step 1,
where the gpui lane would otherwise wait for N1's first commit; U3 and U4 make the gpui lane 13 batches long in step 2,
as long as iced's was already. So the longest lane does not grow; what may grow is step 1, by as much as the three take
beyond N1's first commit: at the KDE plan's 45 to 60 minutes a batch, at most 2¼ to 3 hours, less the time N1's first
commit takes. The time per batch is not measured. *As built* (the ledger and the commits, 2026-12-15): U0 at 11:20;
U1a 26 minutes, U1b 22, U2 78; U3 and U4 one batch, 14:21 to 15:54 with the outage, 16 minutes after its resume; the
review's fixes 17:08 to 17:13. From the approval (11:17) to the review's fixes about six hours of wall time, beside the
other lanes. A next plan sizes its units from these.

## 5. Risks

- **A seam opens at the flare on GPUI Fast:** U1b's rule applies (the flare in whole device pixels); one more step in
  U1b, not a new unit. *As built:* none opened: after U1b only the two citation gates failed (the ledger), the flare
  tests finding the flare by its bounds (`205b20958`), so the flare is not laid out in whole device pixels.
- **Upstream releases 1.0.1 or 1.1 during 0.8.3:** rationale §3. *As built:* 1.1.0 is out (§3's note); by rationale §3
  it waits for 0.8.4 unless it fixes an error of ours. It was taken on 2026-12-26 all the same, in one round of the
  gpui lane (writer 8's six commits, then the builders' rounds 37a to 37k): a fresh resolve of `^1.0.0` takes it, and it
  broke our overlays' layers and a disabled striped table, which a release on 1.0.0 would have shipped as known errors
  (rationale M1's note). Its new variants wait for 0.8.4 (rationale M6's note).
