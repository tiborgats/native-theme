# v0.8.2 (GPUI Kit 0.13.0): implementation plan

Status: written 2026-12-09 with the specification it builds; reviewed once that day
(`doc-review`), the findings applied; then checked with the rationale and the specification as
one batch (`design`), its corrections applied; checked again that day against the screen (the
looks and a page comparison, rationale §1.7), which moved the looks that were to come first
into the record as made, added the last look and U2's share of the citations; then the line
map Z was made, and probe tests and a comparison of every page's whole scene were run on the
trial branch (rationale §1.8), so that the stops U3, U4a and U4b would have met are settled;
those parts were reviewed once more (`doc-review`), the findings applied; checked once more after the compaction. Approved by the maintainer on 2026-12-09. Built
that day (P1 `d8c533b69` to the reviews' fixes, head `d527d0bea`, pushed) and checked
against the build on 2026-12-09: what the build did otherwise than written below is marked
*As built*.

It builds `docs/todo_v0.8.2_gpui-kit-0.13.0-spec.md` ("the specification": units U1, U2, Z, U3,
U4a, U4b, U5, the looks, and "K — this move's share of the close-out"), which states what
the rationale decided (`docs/todo_v0.8.2_gpui-kit-0.13.0-rationale.md`, H1 to H15). Names as in
the specification's Part A: `CN` is `connectors/native-theme-gpui`, `SC` its showcase, "the
three forms" and "the gates" as it defines them.

v0.8.2 holds two toolkit moves. The egui move is built and pushed (`v0.8.2-rc1`, draft pull
request #15). This plan builds the GPUI Kit move on the same branch. It plans no refresh, no
version commit and no close-out: those are the egui plan's
(`docs/todo_v0.8.2_egui-0.38-plan.md`, its row "The refresh, V, K"), run once after this
plan's last unit; what this move adds to them is the specification's section "K — this move's
share of the close-out", which the close-out's session reads beside the egui specification's
K.

## 0. How this plan saves time and tokens, and what it does not save on

Nothing is pushed before a whole `--commit` run and the GPUI Fast legs are green; every diff
that changes behaviour is reviewed; no fact's standard is lowered. The savings:

1. **The results that could refute the design come first** (§8): the showcase was run on both
   engines on the trial's build, and every page compared with `0.12.0`'s, before anything is
   built (2026-12-09); the default engine's run is repeated when U1 is built, before any
   statement is rewritten; the first push is made as
   soon as the tests are whole again, after U3, and the screenshot workflow is started on it
   by hand, which is the first run of the showcase on macOS and Windows.
2. **One builder, one tree, the warm build folder; no worktree, no merge.** Every unit changes
   `CN` or `SC`, which compile into each other, and five of them change `SC/tests.rs`.
3. **The line map was made without cargo, before the build.** U3 re-points 134 citations
   from a list, and the gates check every one.
4. **Gates at the gate script's own cadence** (`scripts/check_release.sh`, its header): U1
   `--commit`, since the lock moved; U2 and U4a their *Done when* commands only (U2 because
   the gates fail by design until U3; U4a because its *Done when* runs the showcase's whole
   test file on both engines, and the whole run follows one unit later); U3 and U4b each a
   whole `--commit`. Two whole runs for seven units.
5. **The root documents beside the samples.** U5's three files are no file of U4a's or U4b's:
   a `worker` writes them while the samples are built, and they go through U4b's gate and push.
6. **Three reviews, each of committed code, each reading while the next work runs** (§3).
7. **Short briefs.** The documents are committed at P1, so a brief names the unit's section of
   the specification by its heading, Part A (which holds the names) and the points of
   `code-facts.md` the section lists; it copies no text of them. No agent reads the rationale,
   this plan, the upstream fact files or the rest of the specification.
8. **A new session for the build** (§3): it starts without this session's history.
9. **No Fable agent is planned.** No unit touches a resolver, validation, a runtime,
   concurrency or `unsafe`. A design question that comes up goes to one `design` agent.
10. **Sized from the 0.8.1 and egui ledgers**: a unit of this kind took an `implement` agent 15
    to 45 minutes, a `--quick` 8 to 14, a whole `--commit` 27 to 38 (§4).

What limits the speed and cannot be planned away: two cargo slots on the machine, of which the
gate takes one; CI's runners; the two looks still to make, which each need the unlocked
desktop for a few minutes.

## 1. Places

- **Branch:** `v0.8.2-rc1`, as it stands (`6feaebdec`). Pushed with an explicit refspec, first
  after U3's gate. Draft pull request #15 carries both moves; its title and description are
  brought up to that at each of the two pushes.
- **The build tree:** the main checkout, on `v0.8.2-rc1`. Its build folder is the workspace's.
- `<work>` is `.superpowers/sdd/todo_v0.8.2_gpui-kit-0.13.0-plan/` in the main checkout:
  `tools/` (`slot.sh`, `lowprio.sh`, there already), `z/` (the line map), the gate logs.
- `<record>` is `todo_v0.8.2_gpui-kit-0.13.0-plan/` in the maintainer's scratch-keep folder
  (`/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/`), outside the
  repository: `record.md`, the ledger (made at P1); `facts/` and `trial/`, there already;
  `look/` with the captures and the account of the looks of 2026-12-09 (`README.md`), and
  `look.sh` and `look-tall.sh`, which made them; `scene-compare/` with the whole-page scene
  comparison; `trial/probes.md`. Only the orchestrator writes `record.md`.
- The trial branch `trial/gpui-kit-0.13` stays local, is never pushed and never merged; it is
  deleted in K.

## 2. The units

| Unit | What (specification) | Agent, review | Gate |
|---|---|---|---|
| P1 | The three documents committed with their status lines; the audit repair (the specification's U1, change 1) as a commit of its own, with the step cache's four reviewed entries; `<record>/record.md` started; a look at crates.io, recorded: the newest GPUI Kit, gpui-pre and GPUI Fast versions (a patch newer than the trial's is not taken by U1: it is the refresh's, in K) | orchestrator | `scripts/check_todo_citations.py`; `cargo audit`; `cargo check --workspace --all-targets` |
| U1 | The move, mechanical part | `implement`; reviewed with U2 | `--commit` (the lock moved): green up to the gpui connector's first test step, where it stops on the tests the specification names; after it the unit's *Done when* by the orchestrator, and the other crates' tests (`cargo nextest run --workspace --exclude native-theme-gpui`), which the stopped run does not reach and the `serde` move does. Then the default engine's look again (below) |
| Z | The line map: made on 2026-12-09 (`<work>/z/line-map.md`: 134 rows moved, 5 changed, none gone) | `worker`, no cargo; the gates check its result in U3 | none |
| U2 | The connector: the focus fallback, the restore, its documents, and the claims that cite the lines it moves | `implement`; one `review` agent for U1's and U2's commits | its *Done when* commands (the gates' failing claims cite upstream files only), then `cargo fmt --all`; no script gate |
| U3 | The showcase: citations and statements | `implement`; one `review` agent for its commit, the re-pointed lines left to the gates | `--commit`, whole, then the GPUI Fast legs. Then the first push, CI, and the screenshot workflow (below) |
| U4a | Samples: the sort priority, the token outside an input, footnotes and scripts | `implement`; reviewed with U4b | its *Done when* commands, then `cargo fmt --all`; no script gate |
| U4b | Samples: inlay hints, the revealed setting; the lint list | `implement`; one `review` agent for U4a's and U4b's commits | with U5's files: `--commit`, whole; two commits after it, each unit's own files; then the GPUI Fast legs. Then the reviews' must-fixes, the last look (below), the push |
| U5 | The root documents, written while U4a and U4b are built | `worker`, no cargo; the orchestrator reads the diff | U4b's gate and push |

After U4b's push the egui plan's close-out follows: the refresh, V, K.

**The GPUI Fast legs** are two commands through `slot.sh` and `lowprio.sh`, run by the
orchestrator on the head it is about to push, after each whole `--commit` (which skips both)
and again after the last fix made before a push:
`cargo nextest run -p native-theme-gpui --features gpui-fast,native,watch --all-targets`, and
`scripts/run_in_runner_env.sh test -p native-theme-gpui --features gpui-fast,native,watch
--example showcase-gpui`, the showcase's tests in CI's runner environment. Only they assert the
painted focus band and every painted text colour, and CI runs the same tests, so no push is
made on `--commit` alone.

**The looks** are the specification's section "The looks". Those that were to come first
were made on 2026-12-09 on the trial branch's build, with a comparison of every page between
`0.12.0` and `0.13.0`; they refuted nothing of the port, and what they found is in the three
documents (rationale §1.7). Two remain, each announced first, since the showcase's window
takes the focus for some seconds, and each waiting for an unlocked desktop (`look.sh` refuses
on a locked one):
- **After U1's gate:** the default engine's run on U1's build (one run, some 15 s). A window
  that does not come, a dump that is not written or a pointer that is not held is
  root-caused and fixed in a commit of its own, with `--quick`'s steps up to the gpui tests,
  before U2 starts. On a locked desktop U2 is started and the look is made as soon as the
  desktop is free, before U3's push at the latest. *As built:* at 17:42 the window was
  captured and the dump written (183 elements), but the Button under the held pointer was not
  drawn hovered; the trial's own build, rebuilt, failed the same way then, so it was not U1's
  code, and U2 went on. The check passed at 21:01, on `d527d0bea` with the real pointer
  resting mid-screen: the Button hovered, Widget Info naming it, the capture identical to the
  trial's. The cause was the real pointer lying outside the window. It came after the push,
  which the locked screen did not hold back (§4).
- **On the head that is to be pushed after U4b**, so after the last must-fix of R2 and R3 and
  the legs: the last look: 22 captures, some five minutes; `<record>/look-compare.py`
  compares them, and the orchestrator looks at the four pages the samples change.
  A difference no unit explains stops the push until it is root-caused. On a locked desktop
  the push is made (CI does not wait for it) and the close-out does not start before the
  look. *As built:* the screen was locked at the push, so the look was made after it (20:54
  to 20:57, on `d527d0bea`), and before the close-out; the tall window was 2044 px (the
  desktop's free area that day, 2072 px in the morning), so the pages were compared on their
  common 1280 × 1970. It found no difference that no unit explains.

**The screenshot workflow (after the first push).** CI compiles the showcase for macOS and
Windows on GPUI Fast only (`ci.yml`, `gpui-fast-build`) and runs it on neither. The first run
of the showcase there, on the default engine, with its window found by name on Windows and
its screenshot path, is `screenshots.yml`, which only a hand start runs. The orchestrator
starts it on the branch once the push's CI is green (`gh workflow run screenshots.yml --ref
v0.8.2-rc1`), announced first as a diagnostic run, since a red job there mails the
maintainer. Its gpui jobs' captures are looked at; nothing of them is committed (the release's
assets are K's). A gpui job that hangs or captures a blurred or empty window is a stop (§6).
*As built:* started once, after the one push (§4): run 48386257516 on `d527d0bea`. The gpui
jobs passed on macOS and Windows; their captures differ from `0.8.1`'s assets only in the
title's glyphs and, on Windows, in the window's 1 px edge, glyph edges, the spinner's phase
and the caret, with no box moved and no blurred or empty window. The egui macOS job was
cancelled, no runner acquired.

## 3. How a unit runs

- **The brief** names: the unit's section of the specification by its heading and Part A, to
  be read from the committed file, and nothing else of the three documents; the points of
  `<record>/facts/code-facts.md` the section lists, by their headings; for U3 also
  `<work>/z/line-map.md`; for U3, U4a and U4b the probe tests (`git show 479cf4b43:<path>`)
  and `<record>/trial/probes.md`; the registry folders for upstream lines; the absolute paths of `<work>/tools/slot.sh` and
  `lowprio.sh`; and the report wanted: the files changed, each *Done when* command with its
  summary line, every stop and every departure from the section.
- **A decision the section does not make** is not the agent's: it stops and reports. The
  orchestrator settles it from the rationale, or sends it to one `design` agent.
- **Tests in the unit:** the named tests of what the unit changes, and its *Done when* as the
  last step. No gate.
- **The gate** is the orchestrator's, on the staged change: the script run §2 names, and those
  *Done when* commands the script run does not reach. The tree is committed with the author's
  message once the gate is as §5 states it. A red gate goes back to the author with the
  failing part; after two failures of the same gate the orchestrator takes the task over,
  re-specifies it, or sends it once as `implement-hard`.
- **The reviews.** Each is one `review` agent that gets commits and their units' sections,
  reads files as `git show <sha>:<path>`, and runs no cargo:
  - R1, U1's and U2's commits, started after U2's commit, reading while U3 is built: the port
    (`SC/main.rs`, `open_set_up`, the two doc examples), the fallback and its tests, the
    restore and its tests, the README's rewritten passages; the citations U2 re-pointed are
    the gates' and the tests'.
  - R2, U3's commit, started after it, reading while U4a is built: `flat_focus_stroke` and
    its test, the new tests, the rewritten statements; the re-pointed lines are the gates'.
  - R3, U4a's and U4b's commits, started after U4b's commit, reading while the legs run: the
    five samples, their info and tests, the lint entry.
  A must-fix is made by a fresh `implement` agent with the finding, on a clean tree: R1's
  after U3's commit; R2's and R3's after U4b's commit. Each is a commit of its own, with the
  named tests of the fix and `--quick`; the orchestrator reads its diff. The first push waits
  for R1 and carries U3 unreviewed; the second waits for R2 and R3. The legs are run on the
  head after the last fix before each push. *As built:* R1 found no must-fix of behaviour;
  its five findings (documents only), with two stale citations, were fixed by the
  orchestrator in `0b837f963`. R2's must-fix (the text scale test) and its minor findings
  were made by one `implement` agent and R3's three minor findings by the orchestrator, both
  in one commit, `d527d0bea`; its first `--quick` was red on that test, which the
  orchestrator fixed before the commit (the specification's U3, change 7).
- **Agents are fresh per unit.**
- **Sessions.** The documents were written on Fable in one session; once they are approved,
  nothing of that session is in use (no agent, no worktree; the facts are in `<record>`). The
  build is started in a new session, on Opus at high effort (the maintainer sets the model),
  which reads this plan, the specification's head and Part A, each unit's section when its
  turn comes, and `<record>/record.md`; not the rationale. It is compacted after U3's push,
  with the record and the project memory brought up to date first. At U4b's push the record,
  the memory and the pull request's description are brought up to date again, and the memory
  names the specification's K section as what the close-out adds. The close-out is the egui
  plan's session. *As built:* the build ran in the documents' session, compacted, where the
  maintainer said "implement it", not in a new one.

## 4. Order, and the units' sizes

```
[made: the looks on the trial branch, the page comparison, the line map Z]
   -> P1 -> U1 -> the default engine's look again -> U2 -> U3
   -> push, CI, the screenshot workflow
   -> U4a -> U4b (U5 beside both) -> the reviews' fixes -> the last look -> push, CI
   -> [the egui plan: the refresh -> V -> K]
```

*As built:* one push, not two. After U3 the push waited for the held-pointer check, so U4a
and U4b were built first (U5 beside U4b, 19:05 to 19:10); the screen was locked when the
reviews' fixes were committed, and by §2 the push was made at 19:56 without the looks:
`6feaebdec..d527d0bea`, every unit at once. Then CI, the screenshot workflow, the last look
and the held-pointer check, all on `d527d0bea`:

```
P1 -> U1 -> [the look: no hover drawn, the desktop's state] -> U2 -> U3 -> U4a
   -> U4b (U5 beside it) -> the reviews' fixes -> push, CI, the screenshot workflow
   -> the last look -> the held-pointer check -> [the refresh]
```

At most three agents at once (the builder, and two of U5 and the reviews); only the builder and
the gate use cargo.

Estimates in hours of wall time; a unit at twice its figure is a stop (§6):

| Unit | Estimate | Compared with |
|---|---|---|
| P1 | 0.2 | the egui move's P1 |
| U1, with its gate and the look | 1 to 1.75 | 0.8.1's U1a (0.5): manifests and scripts; here also the port, measured in the trial, the version statements, a `--commit` on a moved lock (27 minutes in the egui move) |
| Z | made (six minutes of a `worker`) | 0.8.1's Z, which mapped 339 citations; here 134, in 139 rows |
| U2 | 1 to 1.5 | 0.8.1's U3 (0.4) for one role function; here two small code changes, some ten tests, the README, and the citations of the lines it moves (up to 286 in `SC/info/` and `SC/tests.rs`, re-pointed by their text) |
| U3, with its gate and the legs | 2 to 3 | 0.8.1's U2 (the citations, 0.7) and U4a (0.55): here both kinds and four new tests, then a whole `--commit` (38 minutes in the egui move) and the legs |
| U4a | 0.75 to 1.25 | 0.8.1's U4a and U4b (1.1 together) for five samples; here three |
| U4b, with U5 beside it, its gate, the legs and the last look | 1.5 to 2.5 | the same; here two samples that each need new state, the lint count, a whole `--commit` and the legs |

About six and a half to ten hours for this move, before the shared close-out. *As built:* P1
to the reviews' fixes took under three hours of wall time on 2026-12-09 (17:10 to 19:55, the
ledger): U1 with its gate 27 minutes, U2 18, U3 with its gate 38, U4a 14, U4b with U5 and its
gates 29; a whole `--commit` 11 to 15 minutes. A next plan sizes its units from these.

## 5. The gates, counted

- U1: `--commit`. The script stops at its first failure, and its test section runs
  `native-theme`, the test fixtures and `native-theme-build` before the gpui connector; so it
  is green through its check, MSRV, feature-combination, cross-target, formatting, clippy and
  strict-panic sections and those three crates' tests, and stops at the gpui connector's
  first test step, by design. It does not reach the other crates' tests, the examples, the
  coverage, parity and README-version checks, the documentation build or the audit: the audit
  is in U1's *Done when*, and the rest is first run by U3's whole `--commit`. Then the *Done
  when*: the failing tests are exactly the named set (one of U2's, the two gates, and on GPUI
  Fast the band's test); any other failure is red, and so is any step before the test
  section.
- U2: its *Done when* commands: the connector's library tests in the three forms, the gates
  alone failing and naming no claim that cites `native-theme-gpui/` (the specification's U2,
  change 10); the showcase's failing
  tests recorded by name, each one that U3 rewrites.
  `cargo fmt --all` before the commit.
- U3: `--commit`, whole, and the GPUI Fast legs: the first whole run of this move, and the
  first that builds the documentation and runs `scripts/check_readme_versions.py` and
  `scripts/check_connector_parity.py` on it. Then R1's must-fix, if there is one, with its
  `--quick` and the legs again; then the first push.
- U4a: its *Done when* commands. `cargo fmt --all` before the commit.
- U4b with U5: `--commit`, whole, and the GPUI Fast legs. Then the must-fixes of R2 and R3,
  each with its `--quick`, and the legs again; then the last look (§2); then the push.
- CI: at each of the two pushes. A red run mails the maintainer, so nothing is pushed before a
  whole run and the legs are green. `--commit` checks no stamp and CI checks none, so the
  stale compatibility and asset stamps do not turn a push red. The first push is the first
  compile of the port on macOS and Windows; its jobs are read before U4a's commit, and a red
  job there is root-caused before anything else is built on it. *As built:* the one push
  (§4) came after U4b; its CI run (48379774842) was green but for one macOS test job that
  GitHub cancelled, no runner acquired; that job was rerun and passed (20:32).
- Not run before K: the full run of `scripts/check_release.sh`, with `cargo semver-checks`,
  the docs.rs emulation and the packaging checks. This move adds no public item and changes
  no feature, so none of the three is expected to move; K's first full run is where they are
  read.

## 6. Stops

The orchestrator root-causes every stop first; most end there, with a fix on the branch and a
line in the record. These go to the maintainer, each with the analysis:

- A gpui job of the screenshot workflow hangs at the showcase's start, or captures an empty or
  blurred window, and the cause is not one the port's placement of the after-open work
  explains (rationale H3).
- H7's premise fails: gpui-component `0.13.0` caps a stated `selection` on some path. The
  restore then keeps its three colours, and the rationale's H7 is rewritten.
- A newer GPUI Kit, gpui-pre or GPUI Fast release that upstream's pins force into U1's lock.
- A gate that is red with the code unchanged, whose cause is a dependency that cannot be held
  back.
- A unit at twice its estimate.

These stop a unit and are the orchestrator's to settle, with a `design` agent where the
specification does not decide:

- Any stop a unit's section names (the specification's *Stops*). The six that the probe
  tests could settle are settled (rationale §1.8); what is left of those is a test that does
  not find on the branch what its probe found on the trial's, which is root-caused against
  the probe. The stops no probe covered stay as their sections state them (U4a's Markdown
  lines, U4b's second copy of `lsp-types`).
- An advisory `cargo audit` reports in a gate after U1: that one crate is updated in the unit
  at hand, and the move recorded.
- A capture or a look shows a difference no change of the specification explains.
- A red CI job at a push that the Linux gate did not show.

## 7. What is the maintainer's

- Approving the rationale, the specification and this plan.
- The desktop left alone during the two looks still to make (§2), each announced, a few
  minutes.
- After this plan, as the egui plan states: the capture window of the asset run, dating the
  CHANGELOG entry, the release commit, the release's title and notes,
  `scripts/publish_release.sh`.

Branch pushes with an explicit refspec and the draft pull request are standing grants. The
hand start of `screenshots.yml` on the branch publishes nothing (it reads the repository and
keeps its captures as the run's artifacts); it is the same start the asset run makes in K, made
once earlier. `trial/gpui-kit-0.13` is never pushed. Nothing is posted upstream.

## 8. Cost check

- **What could refute the design, and is it first?** Five results.
  (1) That the showcase starts, dumps its layout, holds its pointer and is captured with the
  after-open work in a task: every capture and the parity gate of the release rest on it.
  Shown on 2026-12-09 on the trial's build; the run is repeated when U1 is built, before any
  other unit, since U1 writes the port in the specification's form.
  (2) That the showcase runs on GPUI Fast `0.1.22` on this desktop, with a tooltip, a hover
  card and a popover on surfaces of their own: shown on 2026-12-09. With it, what no reading
  had found: `taffy 0.16.1` shortens the description list's label cells, seen by comparing
  every page with `0.12.0`'s (rationale §1.7).
  (3) That the port compiles and runs on macOS and Windows. No local check shows it. CI
  compiles it there on GPUI Fast, and CI must not be red, so the first push is after the
  first whole green run, which is U3's: U2 and U3 are what turns the tests green, and nothing
  else is built before that push. The run itself is the screenshot workflow, started right
  after. A push after U1 would give the compile two units sooner at the price of a red run
  and a mail; not taken.
  (4) That gpui-component `0.13.0` keeps the connector's `selection` on every path: U2's own
  test; confirmed by reading for `apply_config` and by the trial for a theme change.
  (5) That the samples and statements with new state can be built and tested as described:
  shown on 2026-12-09 by eleven probe tests on six questions on the trial branch, which corrected three statements
  of the specification before any unit was briefed.
- **What waits for it?** On (1)'s repeat: U2, or on a locked desktop U3's push. On (3): U4a and U4b are built while CI and the
  workflow run, and a red job stops them. On U3: U5 (its lines name what U3
  states). On the last look: the second push, or on a locked desktop the close-out.
- **What is built twice?** The tests the probes anticipate (eleven probes: three for the
  hints, three for the sort keys, two for the sidebar, one each for the tint, the toggle and
  the description list; the units write nine): written
  once as probes on the trial branch, and again by their units in the specification's form,
  with Widget Info, ids and names. The reason: each could have refuted a sample or a
  statement, and three did correct one; the units read the probes, so the second writing is
  short. Nothing else. `SC/tests.rs` is opened by U1 (the window, the fallback
  stack), U2 (the line numbers of expected citations), U3 (the statements' tests), U4a and
  U4b (the samples' tests), each for its own tests; `CN/README.md` by U1 (versions, the quick start) and U2 (the statements), in
  different passages; `CN/Cargo.toml` by U1 (the requirements) and U4b (one dev-dependency).
  The refresh, the compatibility stamp, the assets and the CHANGELOG's heading are made once,
  in the egui plan's close-out.
- **What is looked at twice?** The pages: on 2026-12-09 against `0.12.0`, and in the last
  look against that day's `0.13.0` captures. The first is what the design rested on; the
  second is the only time anyone sees the new samples and the pages no unit should change.
- **What is run twice?** A unit's *Done when* by its builder and, where no script run reaches
  it, by the orchestrator: machine time of some minutes, kept so that a commit rests on the
  orchestrator's own run. The whole workspace's tests run twice, before each push. The
  screenshot workflow runs once here and once in K: the first run is evidence, on code that
  the samples then change.
- **What runs in parallel?** R1 beside U3; R2 and U5's `worker` beside
  U4a and U4b; R3 beside the last legs. One builder: more would need a worktree and a merge
  in `SC/tests.rs`.
- **What does each agent read?** Its section of the specification with Part A; the points of
  `code-facts.md` the section lists (the file has 3,030 lines; no unit needs more than a
  quarter of it); the upstream files it cites. Z: the trial's two lists, the registry and the
  notes it maps. A reviewer: the commits and their sections.
- **Which tests run when?** Named tests in the unit; `--commit` to the gpui test step and the
  *Done when* at U1; the *Done when* at U2 and U4a; `--commit`, whole, with the GPUI Fast legs
  at U3 and at U4b; `--quick` per must-fix, and the legs before each push; the full run in K.
- **Where is the conversation compacted?** The build starts in a new session; it is compacted
  after U3's push. The close-out is a session of its own.
- **What this check leaves for later.** Whether the refresh's `--commit` and K's first full run
  can be one is the egui plan's open point, read when the close-out starts.

## 9. The record

`<record>/record.md` holds, per unit: the commit, the gate's log and time, the review's
outcome, each stop and its answer; from P1 the look at crates.io; from U1 what the audit
repair and the lock moved against the trial's lists, and what the look on its build showed; from Z
the counts of moved, changed and gone rows; from U2 the showcase's failing tests by name; from
U3 CI's first result on macOS and Windows and the screenshot workflow's; from U4b the planted
counts and the last look's result, page by page.
