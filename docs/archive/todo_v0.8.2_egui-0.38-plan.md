# v0.8.2 (egui 0.38): implementation plan

Status: approved, written 2026-12-02 with the specification it builds; reviewed once that day
(`doc-review`) and checked once (`design`), the findings applied; planned again for cost the
same day (§0, items 2, 5, 6, 7, 8 and 9), and that part reviewed once (`doc-review`), the
findings applied. Approved by the maintainer on 2026-12-03, with the release not to be started
after U5: more work goes into v0.8.2 the week after. Built on 2026-12-03 (`v0.8.2-rc1`,
`de1d764de` P1, then `d548f188c` to `6feaebdec`) and checked against the build on 2026-12-09:
what the build did otherwise than written below is marked *As built*.

It builds `docs/todo_v0.8.2_egui-0.38-spec.md` ("the specification", units U1 to U5 and K),
which states what the rationale decided (`docs/todo_v0.8.2_egui-0.38-rationale.md`, G1 to G13).
Names as in the specification: `CN` is `connectors/native-theme-egui`, `CW` its widgets crate,
`SC` its showcase.

v0.8.2 holds two toolkit moves. This plan builds the egui move, and it owns the release's
shared steps, all of them after both moves: the dependency refresh, V (the version commit) and
K (the close-out). GPUI Kit 0.13.0 is not released (2026-12-02); its move gets its own
rationale, specification and plan when it is. That plan's units are built on this plan's branch
after U5 and before the refresh, and add their share to K's lists; it plans no refresh, version
commit or close-out of its own.

## 0. How this plan saves time and tokens, and what it does not save on

Nothing is pushed before a whole `--commit` run is green; every diff that changes behaviour is
reviewed; the release's full runs are 0.8.1's; no fact's standard is lowered. The release's
date is set by GPUI Kit 0.13.0, not by this move (rationale §3), so where wall time and tokens
pull apart, tokens are saved first. The savings:

1. **The egui move does not wait for GPUI Kit 0.13.0.** It touches no file of the gpui
   connector, so it is built now, and the release then waits only on the second move.
2. **No refresh at the start.** 0.8.1's full refresh is of 2026-12-01 (`9d0430d9e`, 174
   packages). On 2026-12-02 a full `cargo update` would move eight packages (`cargo update
   --dry-run`: byteorder, http, image-webp, rustls, wgpu, and jiff with its two parts from
   1.0.3 to 1.1.0). The release follows this move by about a week, so its refresh is made at
   the close-out whatever is done now; a first one would cost a whole gate with every step
   run again, and the GPUI Fast legs, for eight compatible releases (rationale G1).
3. **The refuting result first.** What only a build can confirm is how egui_extras 0.38 lays
   out and paints a table under the connector's style. U3 makes its geometry changes and then
   runs its table tests, the new one among them, before it writes a note or a doc comment (§8).
4. **One builder, one tree, the warm build folder; no worktree, no merge.** U1 to U4 change
   `CN`, `CW` and `SC`, which compile into each other. U4 could be built beside U2 and U3 only
   in a worktree with a build folder of its own: a second build of the egui tree and a merge in
   `SC/tests.rs` and `SC/pages/data.rs`, to save half an hour of wall time that is not scarce.
5. **Gates at the gate script's own cadence** (`scripts/check_release.sh`, its header:
   `--commit` after a lock change and on the last code unit, `--quick` at a unit's end): U1
   `--commit`, U3 `--quick`, U4 and U5 together one whole `--commit`. U2 has no script gate,
   a departure from that header made on purpose: its *Done when* is the connector's whole
   library suite and clippy, the showcase's tests fail there by design until U3, and U3's gate
   runs the script's checks, lints and tests on U2's code an hour later. The steps behind the
   widget coverage step (docs, parity, README versions, the data documents, the audit) run
   first in U4's whole run, which is before anything is pushed.
6. **The root documents beside the last code unit.** U5's three files are no file of U4's and
   need U3's outcome, not U4's (but one CHANGELOG line, corrected if U4 stops on its premise):
   a `worker` writes them while U4 is built, and both go through U4's one gate and one push.
7. **One review agent for the table.** U2 (the style the scope installs) and U3 (the two
   tables that read it) are one design; one `review` agent reads both commits after U3's look
   at the screen, with both sections of the specification. U2's contract is held meanwhile
   by T2, T3, T10, T10b and T10c.
8. **Short briefs.** The documents are committed at P1, so a brief names the unit's section of
   the specification by its heading, Part A, the one fact file the unit needs and the paths of
   §1; it copies no text of them. No agent reads the rationale, the plan or the rest of the
   specification.
9. **A new session for the build** (§3): it starts without this session's history.
10. **No Fable agent is planned.** No unit touches a resolver, validation, a runtime,
    concurrency or `unsafe`. A design question that comes up goes to one `design` agent.
11. **Sized from the 0.8.1 ledger**, not from older plans: there a unit of this kind took an
    `implement` agent 15 to 30 minutes and a gate 8 to 14 minutes (§4).

What limits the speed and cannot be planned away: two cargo slots on the machine, of which the
gate takes one; the release date of GPUI Kit 0.13.0; the capture window, which is the
maintainer's; CI's runners.

## 1. Places

- **Branch:** `v0.8.2-rc1`, made from `main` at P1. Pushed with an explicit refspec, first after
  U4's gate (§5). The GPUI Kit move continues on it.
- **The build tree:** the main checkout, on `v0.8.2-rc1`. Its build folder is the workspace's.
- `<work>` is `.superpowers/sdd/todo_v0.8.2_egui-0.38-plan/` in the main checkout (`tools/`
  with the copies of `slot.sh` and `lowprio.sh`, the gate logs).
- `<record>` is `todo_v0.8.2_egui-0.38-plan/` in the maintainer's scratch-keep folder, outside
  the repository: `/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/`.
  It holds `record.md`, the ledger (made at P1), the gate logs' names and `look.sh` (§2). Only
  the orchestrator writes there.
- `<facts>` is `egui-0.38/` in the same scratch-keep folder: `facts/connector-facts.md`,
  `facts/showcase-facts.md` (the code as it is on `main`, quoted), `report-upstream.md`,
  `trial/`, `diagnosis/`.
- The trial branch `trial/egui-0.38` stays local, is never pushed and never merged; it is
  deleted in K.

## 2. The units

| Unit | What (specification) | Agent, review | Gate |
|---|---|---|---|
| P1 | The branch; the three documents committed with their status lines; `<work>` made with the copies of `slot.sh` and `lowprio.sh`; `<record>/record.md` and `look.sh` started; a look at crates.io, recorded: the newest egui 0.38.x and whether GPUI Kit 0.13.0 is out | orchestrator | `scripts/check_todo_citations.py` |
| U1 | The egui move, mechanical part | `implement`; the orchestrator reads the diff of the files that carry behaviour (§3) | `--commit` (the lock moved): green through its check, MSRV, feature, cross-target, formatting, clippy and strict-panic sections; it then stops in its test section at the egui connector's tests, as designed. After it every command of the specification's *Done when* |
| U2 | The table's style in the «list» cell | `implement`; reviewed with U3 | the commands of its *Done when*, then `cargo fmt --all`; no script gate |
| U3 | The showcase's tables | `implement`; one `review` agent for U2's and U3's commits together | `--quick`: green through its tests, connector configurations, runner-environment and examples sections; it then stops at the widget coverage step, with `EmbeddedView` missing alone. After it `scripts/check_showcase_parity.py --check-list`. Then the look at the tables (below), then the review starts |
| U4 | `EmbeddedView`, the remaining statements, the two crates' documents | `implement`; review by size (§3) | with U5's files: `--commit`, whole; two commits after it, each unit's own files. Then the first push and the draft pull request, so CI's macOS, Windows and `msrv` jobs run on egui 0.38; the look at the Containers page |
| U5 | The root documents, written while U4 is built (from U3's commit on: the CHANGELOG's sentences on tables need U3's outcome) | `worker`, no cargo; the orchestrator reads the diff | U4's gate and push |
| The refresh, V, K | The close-out, once, after the GPUI Kit move's units (§7 for the case that the release goes without them): the release's one refresh with its gate (the specification's K, step 1), then V, the version commit (step 2), then the rest of K | orchestrator, in a session of its own (it reads this row, §5 and the specification's K); a `worker` compares each moved build script and procedural macro for the step cache's list; `implement` for a finding | `--commit` and then the GPUI Fast legs on the refreshed lock; the full run twice in K and once on the release commit, as 0.8.1's Part 6 |

**The GPUI Fast legs** are `cargo nextest run -p native-theme-gpui --features
gpui-fast,native,watch --all-targets` through `slot.sh` and `lowprio.sh`, run by the
orchestrator after the gate of K's refresh (`--quick` and `--commit` skip that step; the
runner-environment leg stays the full run's and CI's). They are not run for U1 to U5, which
change no file the gpui connector compiles; and of the crates the trial's `cargo update -p egui`
moved or added (`<facts>/trial/lock-moves.txt`), none is in the gpui connector's tree
(`cargo tree -p native-theme-gpui --features gpui-fast,native,watch --target all`, read on
2026-12-02: its harfrust, read-fonts, skrifa and jiff are the versions that update keeps). U1
records its own lock moves; where they differ from the trial's (an egui 0.38.x), the tree is
read again, and the legs are run after U4's gate if a crate of it moved. *As built:* U1's
lock moves were the trial's; the legs were run once, after U4's gate (1038 passed, 4
skipped), since that gate updated `pin-project-lite`, which is in the gpui tree (§5).

**The look at the screen.** Twice: after U3's gate the Data, Theme Map and Basic pages, after
U4's the Containers page; each under kde-breeze and material-3 (the presets this Linux desktop
offers; a preset of another platform is refused by the showcase, so windows-11 and the macOS
presets are seen in the tests and in CI's screenshots at K). `<record>/look.sh`, written at P1
after 0.8.1's `menu-run.sh`, starts the showcase with `--capture --theme <preset> --tab <page>`
and captures it through `scripts/capture_window.sh`'s `capture_showcase`. It is announced
first, since the window takes the focus for some seconds. The captures are looked at beside
0.8.1's and beside the Basic page's painted table. The tests do not replace this: a table can
pass every assertion and still look wrong. What the look finds is root-caused and fixed in the
unit it belongs to.
*As built:* one look, not two: the screen was locked after U3's gate, so U4, U5 and the
review of U2 and U3 went on first, and the look was made once (08:13 to 08:14), on the tree
with U4 and the review's fixes: the Data, Theme Map, Basic and Containers pages under
kde-breeze and material-3, light; `look.sh` takes a built showcase. `EmbeddedView` was seen
on a hidden Xvfb display in a tall window. It found the scroll fade greying the Theme Map's
last rows (fixed in `70fa5ff00`, test `the_theme_map_paints_no_fade_over_its_rows`) and gaps at
the bottom corners of the Theme Map's and the Basic list's rounded frames under material-3,
which the maintainer asked to be fixed in this work (one `design` agent, then `ed9f24b0d`,
seen on the hidden display under both presets, light and dark).

## 3. How a unit runs

- **The brief** names: the unit's section of the specification by its heading and Part A, to
  be read from the committed file, and nothing else of the three documents; the fact file for
  the code as it is (U1 both, U2 `connector-facts.md`, U3 and U4 `showcase-facts.md`); the
  registry folders the specification names for upstream lines; the absolute paths of
  `<work>/tools/slot.sh` and `lowprio.sh`; and the report wanted: the files changed, each
  *Done when* command with its summary line, every stop and every departure from the section.
  The working rules are Part A's.
- **A decision the section does not make** is not the agent's: it stops and reports. The
  orchestrator settles it from the rationale, or sends it to one `design` agent.
- **Tests in the unit:** the named tests of what the unit changes, and its *Done when* as the
  last step. No gate.
- **The gate** is the orchestrator's, on the staged change: the script run §2 names, and those
  *Done when* commands the script run does not reach. U1: every one of them, since the script
  stops at the egui connector's tests, before `CW`'s tests, the all-features clippy runs, the
  `cargo tree -d` check and the coverage script; the connector's tests are run without
  fail-fast and the failing set is compared with the specification's. U2: every one of them.
  U3: `scripts/check_showcase_parity.py --check-list`, which lies behind the coverage step.
  U4 and U5 are gated by one run and committed as two commits, each of its own files. The tree is
  committed with the author's message once the gate is as §5 states it. A red gate goes back
  to the author with the failing part; after two failures of the same gate the orchestrator
  takes the task over, re-specifies it, or sends it once as `implement-hard`.
- **The reviews.** U1: the orchestrator reads the diff of `CN/src/style_diff.rs`,
  `CN/src/tripwires.rs`, `CN/src/style/base.rs`, `SC/tests.rs`, `CW/src/tests.rs` and the
  `[unwritten]` rows; the manifests, the version statements and the regenerated `mapping.md`
  are held by the build, `scripts/check_readme_versions.py` and `mapping_md_is_current`.
  U2 and U3: one `review` agent, started after U3's look at the screen (so that a fix the look
  causes is in what it reads), reading while U4 is built; it gets the two commits and the two
  sections, reads files as `git show <sha>:<path>`, and runs no cargo. U4: the orchestrator
  where the diff is within a few hundred lines, a `review` agent above that. U5: the
  orchestrator. A must-fix is made by the reviewed unit's author (or by a fresh `implement`
  agent with the finding, where the author's context has grown large), and never on a tree
  that holds another unit's uncommitted change: a must-fix of the review of U2 and U3 is made
  after U4 and U5 are gated and committed, with the fix's named tests and `--quick`, as a
  commit of its own. The first push waits for that review's report: it follows the must-fix,
  or U4's gate where the review asks for none.
  *As built:* the review of U2 and U3 started before the look (§2) and asked for no must-fix;
  its two "should" findings and four notes were all fixed after U4 and U5 were committed, in
  one commit with its `--quick` (`60c116733`). U4's diff (386 lines) was the orchestrator's.
- **Agents are fresh per unit.**
- **Sessions.** The documents were written on Fable in one session; once they are approved,
  nothing of that session is in use (no agent, no worktree; the facts are in `<facts>`). The
  build is started in a new session, on Opus at high effort (the maintainer sets the model),
  which reads this plan, the specification's head and Part A, each unit's section when its
  turn comes, and `<record>/record.md`; not the rationale. It is compacted after U3's look
  (the table work's end) with the record and the memory brought up to date first. The GPUI
  Kit move's documents are another session's, and so is the close-out, a week later.

## 4. Order, and the units' sizes

```
P1 -> U1 -> U2 -> U3 -> U4 (U5 beside it) -> [the GPUI Kit 0.13.0 move's units] -> the refresh -> V -> K
```

At most three agents at once (U4's builder, U5's `worker` and the review of U2 and U3); only
the builder and the gate use cargo.

Estimates in hours of wall time, from the 0.8.1 ledger's measured units; a unit at twice its
figure is a stop (§6):

| Unit | Estimate | Compared with (0.8.1's ledger, start to commit) |
|---|---|---|
| P1 | 0.25 | the branch, the record and `look.sh` |
| U1 | 0.5 to 1 | U1a (0.5): manifests and scripts; here two walkers, a tripwire, a clock helper |
| U2 | 0.75 to 1.5 | U3 (0.4) for one role function; here also fourteen contract sinks, one formula and the route entries |
| U3 | 1 to 2 | U4a and U4b (1.1 together, a fix round each): two tables, five re-derived tests, one new |
| U4, with U5 beside it | 0.5 to 1 | U4a (0.55); D's first pass (0.2) runs inside it |
| The two looks | 0.25 | the Theme menu run in 0.8.1's K |

About 3.5 to 6 hours for this move, before the second move and the close-out.

*As built:* within the estimates. The builders took 17 minutes (U1), 9 (U2), 26 with two stops
(U3) and 10 (U4); from P1's commit (05:01) to the fade fix's gate (08:38), before the first
push, about three and a half hours, and to CI green on the macOS and Windows job (11:23) about
six and a half, the corner fix and that job included (the ledger).

## 5. The gates, counted

- U1: `--commit`, which stops in its test section at the egui connector's tests, and the
  *Done when* commands. The showcase's four table tests fail by design, and T10b, naming
  exactly the fourteen paths U2 declares; any other failure is red, and so is any step before
  the test section.
- U2: its *Done when* commands. The connector's library tests are green; the showcase's two
  tables take the new style before U3 lays them out for it, so its failing tests are recorded
  by name, each must be one that opens the Data or the Theme Map page, and all are green at
  U3. `cargo fmt --all` before the commit.
- U3: `--quick`, which stops at the widget coverage step with `EmbeddedView` missing alone;
  every step before it green, the lints and checks of U2's code among them; then
  `scripts/check_showcase_parity.py --check-list`.
- U4 with U5: `--commit`, whole: the one whole run of this move. Then a must-fix of the review
  of U2 and U3, if there is one, with its `--quick`; then the first push and the draft pull
  request.
- Per must-fix: the named tests of the fix, then `--quick`.
- The close-out: `--commit` and the GPUI Fast legs on the refreshed lock. The full run: twice
  in K, and once on the release commit; not before.
- CI: from U4's push on, every push. A red run mails the maintainer, so nothing is pushed before
  U4's gate is green; U1 to U3 stay local. `--commit` checks no stamp and CI checks none, so the
  stale compatibility and asset stamps do not turn that push red.

That is two partial script runs and one whole one before the push, where an earlier draft of
this plan had two whole runs (one on a refreshed lock, with the GPUI Fast legs), three partial
ones and a `--quick`.

*As built:* U4's first `--commit` stopped at `cargo audit`: `pin-project-lite` 0.2.18 yanked.
That one crate was updated (§6), with `.cargo/audit.toml`'s rustybuzz comment corrected
(egui_extras 0.38.0 takes resvg and usvg 0.50.0), and the second whole run was green (137 of
137), then the GPUI Fast legs (§2). Three commits followed it: the lock (`bd6ee4678`), U5
(`658b47ca5`), U4 (`39e3d0006`). Before the first push came two more `--quick` runs, the review's
fixes (`60c116733`) and the look's fade fix (`70fa5ff00`); the push and draft pull request #15
were at `70fa5ff00`, and the corner fix (`ed9f24b0d`) had a `--quick` of its own.

## 6. Stops

The orchestrator root-causes every stop first; most end there, with a fix on the branch and a
line in the record. These go to the maintainer, each with the analysis:

- U3's tests refute the model: a table under the connector's style cannot be given the theme's
  row height, or its header and body cannot share one margin under a bundled preset. G3 or G10
  then changes, the rationale with it, and U2's sinks for the field concerned are redone (§8
  gives the cost).
- GPUI Kit 0.13.0 is not released by 2026-12-08, the day after the date its weekly pattern
  gives (rationale §0: three releases a week apart, the last on 2026-11-30), or its move cannot
  be built in time for the release: the release's date or its content is his. Until then the
  wait is planned: the branch stays built, gated and pushed.
- The close-out's gate is red on the refreshed lock with the code unchanged, and the cause is a
  dependency that cannot be held back.
- A unit at twice its estimate.

These stop a unit and are the orchestrator's to settle, with a `design` agent where the
specification does not decide:

- Any stop a unit's section names (the specification's *Stops*).
- A new egui 0.38.x before U1 starts is taken by U1; one that appears later is taken by the
  close-out's refresh, with its changelog read against the units.
- An advisory `cargo audit` reports in a gate before the close-out: that one crate is updated
  in the unit at hand, and the move recorded.
- A capture or the look at the screen shows a difference no change of the specification
  explains.
- A red CI job at U4's push that the Linux gate did not show.

*As built:* of these, the build met the `cargo audit` stop (a yanked crate, U4's gate, §5), a
look that showed a difference (§2) and red tests in the macOS and Windows job added after the
push (§8); a table test the model did not explain stopped U3 (the specification's U3,
*Stops*). No stop that goes to the maintainer was hit; he asked for the corner gaps to be
fixed, and was asked about the new CI job and agreed.

## 7. What is the maintainer's

- Approving the rationale, the specification and this plan.
- The release's content if GPUI Kit 0.13.0 is late: either v0.8.2 waits for it, or it goes out
  with the egui move alone (the refresh, V and K then follow U5 here, in 0.8.1's Part 6 order)
  and GPUI Kit 0.13.0 becomes the next release.
- The capture window of the asset run (K), and the desktop left alone during the two looks at
  the screen (§2), which are announced.
- After K: dating the CHANGELOG entry and the release commit, approving the GitHub release's
  title and notes, then `scripts/publish_release.sh`.

The draft pull request at the first push and branch pushes with an explicit refspec are
standing grants. `trial/egui-0.38` is never pushed.

## 8. Cost check

- **What could refute the design, and is it first?** Three results.
  (1) That a table under the connector's `visuals.table` is laid out and painted as G3 and G10
  assume. Most of it is settled before the build: egui_extras documents and computes inner
  sizes (`row_outer_height = row_inner_height + cell_margin.sum().y`), the trial's centring
  offsets are that margin exactly (2 px and 6 px from rows 4 px taller), and the frame is the
  per-call `list_frame` the Basic page already draws. What is left is the build's
  confirmation: U3 makes its geometry changes and runs its six table tests before anything
  else. A probe on the trial branch before U1 was weighed and not taken: it would need the
  table's style set by hand in the two pages and would answer only what the reading above
  already answers.
  (2) That the contract's tests can express the new sinks (two leaves for one colour, three
  `Option` fills, a margin's four sides): U2's own *Done when*; its stop is named.
  (3) That macOS and Windows build and pass on egui 0.38: from U1's gate on,
  `check_release.sh` checks the egui connector for macOS in its cross-target section, and the
  connector with its showcase for macOS and for Windows in its strict-panic section (both
  targets are installed here); their tests are first run in CI at U4's push.
  *As built (2026-12-03):* CI runs the egui crates' tests on Linux only; for macOS and Windows
  it compiles them. Later that day the maintainer agreed to a job that runs them on both, with
  every feature (`test-egui-platforms`, green on both at `bbf914135`). Its first run, which
  reported only (`66b53b2db`), failed six tests there, all for the tests' own assumptions and
  none for a showcase defect (`mapping_md_is_current` and
  `every_listed_home_moves_its_widgets_look` on Windows, the side panel's and the layout dump's
  tests on both, `the_code_view_follows_the_scheme` on Windows, `the_chrome_reports_itself` on
  macOS); `bbf914135` fixed them, and `6feaebdec` made the job count.
  The trial answered the rest: the lock resolves, the connector compiles and keeps one skrifa
  at 0.49.0, the mechanical fixes are five, six tests fail for named causes, the panic is the
  tests' clock.
- **What waits for it?** On U3's tests: U3's notes and doc comments, U4's README passage and
  U5's CHANGELOG lines. U2 comes before them because U3's tables read what U2 writes. If U3
  refutes a field of G3, U2's rows for that field are redone: at most a quarter of U2, an
  estimated 20 minutes.
- **What is built twice?** Nothing. `SC/tests.rs` is opened by U1 (the clock, one match arm), U2
  (one route test), U3 (the table tests) and U4 (one test), each for its own tests;
  `CN/mapping.toml` by U1 (the `[unwritten]` rows, the header) and U2 (the sinks and notes), and
  `CN/src/mapping.md` is regenerated by both; `SC/pages/data.rs` by U3 (the table) and U4 (the
  grids' note); `CN/README.md` by U1 (the versions) and U4 (the passages);
  `docs/showcase-exceptions.toml` by U3 (a reason, if one is found) and U4 (the header). U5
  touches `CHANGELOG.md`, `ROADMAP.md` and `docs/todo.md` only. The GPUI Kit move, built later
  on the same branch, redoes nothing of this: the refresh, the step cache's list, the
  compatibility stamps, the assets and the CHANGELOG's heading are made once, after it.
- **What is run twice?** A unit's *Done when* by its builder and, where no script run reaches
  it, by the orchestrator: machine time of some minutes, kept so that a commit rests on the
  orchestrator's own run. The connector's tests run at U1, U2, U3 and U4, each time on changed
  code. The whole workspace's tests run once before the push.
- **What runs in parallel?** U5's `worker` and the review of U2 and U3 beside U4's builder. One
  builder: more would need a worktree (§0, item 4).
- **What does each agent read?** Its section of the specification with Part A; the files it
  names; one fact file (U1 two); the registry folders for upstream lines. The reviewer: two
  commits and two sections.
- **Which tests run when?** Named tests in the unit; `--commit` to the test section and the
  *Done when* at U1; the *Done when* at U2; `--quick` at U3 and per must-fix; `--commit`,
  whole, at U4; the full run in K and on the release commit.
- **Where is the conversation compacted?** The build starts in a new session; it is compacted
  after U3's look. The close-out is a session of its own.
- **What this check leaves for later.** K's order is 0.8.1's Part 6 with the refresh put before
  it; whether the refresh's `--commit` run and K's first full run can be one is read again when
  the GPUI Kit move's plan adds its share to K, since that plan decides what K holds.

## 9. The record

`<record>/record.md` holds, per unit: the commit, the gate's log and time, the review's
outcome, each stop and its answer; from P1 the look at crates.io; from U1 the failing tests by
name and its lock moves against the trial's; from U2 the
showcase's failing tests by name; from U3 the six table tests' first results and what the look
at the screen showed; from U4 CI's first result on macOS, Windows and the `msrv` job; from the
close-out what the refresh moved and what was held back.
