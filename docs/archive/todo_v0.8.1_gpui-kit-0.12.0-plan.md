# v0.8.1 (GPUI Kit 0.12.0 & KDE Breeze polish): implementation plan

Status: written 2026-12-01 and checked that day with the rationale and the specification it
builds (three first-pass reviews, one confirming check; their findings are applied); extended
the same day with units `U5a` and `U5b` for the KDE part (Part 7), and checked again as a
whole twice (reviews of the final text, the Breeze values re-measured, trial
measurements; findings applied). Unit R, the dependency refresh the maintainer proposed on
2026-12-01, was done that day on `v0.8.1-rc1` (commit `9d0430d9e`, pushed: the per-commit gate
green twice, 136 of 136, the second time with the step cache keying again; the GPUI Fast
legs 1008 and 454 tests green; logs in `<record>/refresh-2026-12-01/`). Approved by the
maintainer on 2026-12-01, with the rationale and the specification; the same day pull request
#13 was merged and `main` merged into `v0.8.1-rc1`, and Rust `1.100.0` installed. The build
started at P1 that day; its ledger is `<record>/record.md`. Built through V that day and
checked again after the build on 2026-12-02: what the build did otherwise than written
below is marked *As built*.

It builds `docs/todo_v0.8.1_gpui-kit-0.12.0-spec.md` ("the specification", Parts 1 to 7),
which states what the two rationales decided
(`docs/todo_v0.8.1_gpui-kit-0.11.0-rationale.md`, D1 to D12;
`docs/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`, K1 to K17). Names as in the specification:
`CN` is `connectors/native-theme-gpui`, `SC` its showcase.

## 0. How this plan saves time, and what it does not save on

Nothing here lowers a gate, a review of code or a fact's standard. The savings:

1. **Built once, on `0.12.0`.** One lock move, one re-pointing of the citations, one
   close-out. No step on `0.11.0` (the 0.12.0 rationale, K1 (c): the trial fails the same
   20 tests on both, and one more on `0.12.0`).
2. **The unmeasured result first.** The GPUI Fast test legs have not run since `0.10.0`;
   they need only the lock, one deleted impl and the ten `Shadow` reads to compile. U1a
   does those three first and runs the legs before it touches a script (§8).
3. **One builder, one tree, the build folder that is warm.** The work is one lane: U1a to
   U4b change `CN` or `SC`, U5a changes `native-theme`, and U5b changes `native-theme-egui`,
   `showcase-iced` and `SC` over U5a's `menu.shortcut`, so two builders would wait on each
   other. It runs in the main checkout, whose build folder already holds the workspace; no
   second build folder is made.
4. **The documents beside the code, without cargo.** The backlog and the connector's
   README are a `worker`'s in a worktree that never compiles (§1), merged once; the lint
   sweep's reading is another's, with no tree at all.
5. **Each mechanical job once, by script.** The 242 colour claims and 93 prose citations
   are re-pointed from line maps a `worker` computes without cargo while U1a and U1b are
   built.
6. **Tests where the change reaches.** A builder runs the named tests of its unit;
   `check_release.sh --quick` at a unit's end; `--commit` five times (§5); the full run
   only in the close-out, beside CI. `check_release.sh` stops at its first failure, so
   it is first used where the tree is whole (U2); before that the gate is named commands.
7. **A brief is a unit's sections of the specification.** No agent reads a rationale or
   the whole specification.
8. **No Fable agent is planned.** U5a changes what the `kde-breeze` preset states, by
   measured rules and the existing clean-room kernel, and gets a `review` agent; no unit
   touches a resolver, validation, a runtime, concurrency or `unsafe`. A design question
   that comes up goes to one `design` agent.

What limits the speed and cannot be planned away: two cargo slots on the machine, of
which the gate takes one; the capture window, which is the maintainer's; CI's runners.

## 1. Places

- **Branch:** `v0.8.1-rc1`, made from `main` for R (before P1). Pull request #13 (the
  release script, open on 2026-12-01) is merged by the maintainer before the release
  (*as built*: merged on 2026-12-01, `cc48ac653`, before P1): the script the
  release runs is its content, and it checks that `main` fast-forwards to the release
  commit. Whenever `main` moves, the orchestrator merges `main` into `v0.8.1-rc1` (the
  `[Unreleased]` heading it brings is folded into `[0.8.1]`, §5.6). The maintainer is
  asked to merge it before V; a merge after K's last full run is followed by the fold
  and that run again.
- **The build tree:** the main checkout, on `v0.8.1-rc1`. Its build folder is the
  workspace's, already built.
- **The documents worktree:** `.claude/worktrees/v081-docs`, branch `v0.8.1-docs`, made at
  U2's commit (*as built*: at U4a's, `55f67f2f7`, as D started after U4a; it took
  `v0.8.1-rc1` once before M, `d3c42a876`); no cargo runs there, so it has no build
  folder. Removed with its branch in K (*as built*: once M had merged it, on 2026-12-02).
- `<work>` is `.superpowers/sdd/todo_v0.8.1_gpui-kit-0.12.0-plan/` in the main checkout
  (`tools/` with the copies of `slot.sh` and `lowprio.sh`, the gate logs, the line maps).
- `<record>` is `todo_v0.8.1_gpui-kit-0.12.0-plan/` in the maintainer's scratch-keep
  folder, which is outside the repository: `/home/tibi/.claude/projects/-home-tibi-Rust-native-theme/scratch-keep/`.
  Every brief gives that absolute path. It holds `record.md`, the ledger (made at P1);
  `trial-0.12.0/` and `trial-0.11.0/`, the trials' outputs (the failing tests by name, the
  gates' lists of failing citations, the dependency trees, the feature experiment's
  manifest `CN-Cargo.toml.trial-b-engine-feature`); `facts/`, the three readers' fact
  files with every upstream line the specification cites; `kde-probe-2026-12-01/`, the
  Breeze measurements; `refresh-2026-12-01/`, the measured `cargo update`. The kept copy
  of Breeze's source is in the same scratch-keep folder, under
  `todo_v0.7.3/leftovers/breeze-src-l/`.

## 2. The units

| Unit | What (specification) | Agent, review | Gate |
|---|---|---|---|
| P1 | The branch; the four documents committed with their status lines; `<work>` made, with the copies of `slot.sh` and `lowprio.sh`, and `<record>/record.md` started; Rust `1.100.0` installed (the maintainer's permission for `~/.rustup` first; `1.99.0` is installed already); the throwaway worktree `.claude/worktrees/v081-trial` and its build folder confirmed gone; a look at crates.io, recorded: the build stays on `0.12.0` / `0.3.15` / `0.1.20` whatever is newer (§1.1), and a new GPUI Kit minor is reported (§6) | orchestrator | the documentation checkers |
| R | §1.0, the dependency refresh (K17), before any code: `cargo update` with `gpui-fast-macros` held at `0.1.19`; what moved read against `<record>/refresh-2026-12-01/`; the step cache's list of reviewed build code brought up to the moved versions (a `worker` reads each moved build script and procedural macro; the orchestrator edits the list); `cargo audit` | orchestrator; `worker` | `--commit` with the GPUI Fast legs |
| Z | Without cargo and without a tree of its own, while U1a and U1b are built: a line map `0.10.0 → 0.12.0` for every upstream file the failing citations name (the lists are in `<record>/trial-0.12.0/claims-*.txt`), each citation classed as moved or inside a changed hunk; the lint sweep's reading (§5.1's remaining steps), reported as a list of functions with their lines | `worker` | none |
| U1a | Part 1, in this order: §1.1 (the manifests, the engine feature, the lock), §1.5 (`A11yDisabled`: without its deletion the default core does not compile) and §1.9 (the `Shadow` reads); then the GPUI Fast legs, run as they are, their failures listed in the record; then §1.2 (the minimum Rust, its measurement first), §1.3 (`check_msrv_floor.sh`), §1.4 (the engine in scripts and CI), §1.10, §1.12 | `implement`; a `review` agent on the scripts and CI | `check_release.sh --commit`, green through its MSRV, feature-combination and clippy sections; it then stops in its test section, which is U1b's (the script stops at its first failure, and those three sections come first). Beside it: `cargo check -p native-theme-gpui --features gpui-fast,native,watch --all-targets`; `check_msrv_floor.sh --self-test`; `cargo audit` on the new lock |
| U1b | Part 1, §1.6 to §1.8 and §1.11: the coverage rule, the tab bar's focus, the scene reader, the empty icon; the failures U1a's GPUI Fast run listed are its worklist beside the default core's | `implement`; a `review` agent (the scene reader and the test changes) | `check_release.sh --commit`, green up to its test section as for U1a, and named commands for the tests: those of the three forms, where the failing tests are exactly `showcase::every_colour_claim_is_read_at_the_line_it_cites` and `showcase::every_prose_citation_still_exists`; clippy `-D warnings` in the three forms; `check_widget_coverage.py --self-test`, and its full run missing `LiveRegion` alone |
| U2 | Part 2 (the citations from Z's maps, then §2.2 to §2.8) and §4.3 with Part 4's opening paragraph, the `LiveRegion` sample, which closes the coverage gate | `implement`; the gates check the citations, the orchestrator reads the prose and the sample | `--commit` with the GPUI Fast legs, timed: the branch's first run of `check_release.sh`, on the new lock. Then the push and the draft pull request, so CI's macOS, Windows and `msrv` jobs run on `0.12.0` before U3 |
| U3 | Part 3: the hover label of the four variants | `implement`; a `review` agent (public builders change what they return) | `--quick` with the GPUI Fast legs |
| U4a | Part 4, §4.1, §4.2, §4.4: the Inputs page's two samples, the settings' headings | `implement`; review by size (§3) | `--quick` with the GPUI Fast legs |
| U4b | Part 4, §4.5 to §4.9: the danger item, the labelled `Kbd`, the span highlight and the pinned header, the hovered link, the fallback switch | `implement`; review by size (§3) | `--commit` with the GPUI Fast legs (the third code unit since U2) |
| U5a | Part 7, §7.1 to §7.3 and §7.6: the evidence folder committed from `<record>/kde-probe-2026-12-01/` after one more run; in `native-theme/src/presets/kde.rs` the two derived handle colours, `menu.shortcut`, the corrected comments; the golden snapshots; `docs/platform-facts.md` and the issue's rationale | `implement`; a `review` agent (a core preset's values) | `--quick` (a core change, so every connector's tests run; it runs the `msrv` checks and `check_preset_citations.py`) |
| U5b | Part 7, §7.5: `menu.shortcut` drawn in `native-theme-egui` (the menu role, `mapping.toml`, `mapping_tests.rs`, `mapping.md`), `showcase-gpui`, `showcase-iced`, and `docs/showcase-elements.toml` | `implement`; a `review` agent (three connectors' trees) | `--commit` with the GPUI Fast legs |
| D | Part 5, §5.4 and §5.5 (the backlog, with Part 7's KDE entries once U5a and U5b are committed, and `CN/README.md`), and a draft of a follow-up reply to issue #4 on what `0.8.1` settles, written to `<record>/issue-4-reply-draft.md`, outside the repository, kept for the maintainer and never posted unapproved, in the documents worktree, drafted while U3 to U5b run and finished when U5b is committed (its README sentences on the tab bar's click focus, the radio group and the engine features need the code's final wording, and the KDE backlog lines need U5a's commit sha) | `worker`; the orchestrator reads the diff | none of its own |
| M | The documents branch merged into `v0.8.1-rc1`, once, with no review open. `CN/README.md` is the one file both lanes change (U1a, U3 and U4b each a named paragraph, D the others): a conflict there is resolved by hand | orchestrator | with L |
| L | Part 5, §5.1 to §5.3, in the build tree: the lint entries from Z's reading with the planted-call verification in the three clippy forms; the family lists; `check_release.sh`'s comment; `.cargo/audit.toml` from `cargo tree -i` and `cargo audit` | `implement` | the planted counts; `cargo audit`; then `--quick` |
| V | §5.6: the version commit, `CHANGELOG.md` (GPUI Kit `0.12.0` + KDE Breeze polish), `ROADMAP.md` | `worker` | `--commit` with the GPUI Fast legs |
| K | Part 6, in its order: the four documents archived first; the compatibility run, the full check, the push and CI, the asset run in its capture window (the session's rust-analyzer stopped and the three showcases built first; the maintainer's "capture now"; the desktop unlocked and untouched until the run ends), the `kde-breeze` Theme menu run of the three showcases in the same window (`--capture --open-menu theme` and a layout dump each, captured through `scripts/capture_window.sh`'s `capture_showcase`; `check_showcase_parity.py menu=<dir>`; the shortcut's colour read on the captures), the captures compared, the full check again. Then `~/.claude/scripts/sweep-target.sh`, and the documents worktree and its branch removed; draft pull request #14 shows merged once `main` takes the release commit, else it is closed | orchestrator; `implement` for a finding | the full run |

**The GPUI Fast legs** are `cargo nextest run -p native-theme-gpui --features
gpui-fast,native,watch --all-targets` through `slot.sh` and `lowprio.sh`, run by the
orchestrator beside the gate: `--quick` and `--commit` skip that step. The
runner-environment leg stays the full run's and CI's.

In every unit a change that moves a line of the connector's own files that a claim cites
re-points that claim in the same commit.

## 3. How a unit runs

- **The brief** is the unit's sections of the specification, its Standing constraints,
  and the working rules: spawn no sub-agents; long commands in the foreground, one report
  at the end; no search of the whole file system (`find /` included) and nothing outside
  the named paths; no content a hook refused written another way; `.rs` files changed
  only with the edit tools; no `unsafe`, no panic-prone code, no invented value, no code
  from LGPL sources; cargo only through `<work>/tools/slot.sh` and `lowprio.sh`. For
  upstream lines the brief names `<record>/facts/`; the agent reads its sections and the
  code, not the rationales.
- **A decision the section does not make** is not the agent's: it stops and reports. The
  orchestrator settles it from the rationales, or sends it to one `design` agent.
- **Tests in the unit:** the named tests of what the unit changes, on the default core
  and, where the unit's gate has the GPUI Fast legs, on GPUI Fast. No whole suite, no
  gate.
- **The gate** is the orchestrator's, on the staged change; the tree is committed with
  the author's message once it is green. A red gate goes back to the author with the
  failing part; after two failures of the same gate the orchestrator takes the task over,
  re-specifies it, or sends it once as `implement-hard`.
- **The review** starts when the unit's commit exists and reads while the next unit is
  built. It is the orchestrator's where the diff is within a few hundred lines, a
  `review` agent's above that and where §2 names one. The reviewer gets the commit and
  the unit's sections of the specification, reads files as `git show <sha>:<path>`, and
  runs no cargo. A must-fix is made by the reviewed unit's author after the running unit's
  commit and before the unit after it starts, so the tree has one builder at a time; the
  orchestrator reads its diff and gates it with `--quick`. No review is open when M runs.
- **Agents are fresh per unit.** U4a's agent is not resumed for U4b; an author is resumed
  only for a must-fix to its own unit.
- **Sessions:** the orchestrator is on Opus at high effort from P1 on (the documents were
  written on Fable). The conversation is compacted after U2, after U4b and before K,
  with the record and the memory brought up to date first.

## 4. Order, and the units' sizes

```
R -> P1 -> U1a -> U1b -> U2 -> U3 -> U4a -> U4b -> U5a -> U5b -> M, L -> V -> K
        \-> Z (maps, sweep reading) --^                      ^
                       \-> D (documents) --------------------/
```

At most three agents at once: one builder, and Z or D with a reviewer, neither with
cargo.

Estimates in working days of agent time, by comparison with the `0.7.2` plan's GPUI lane
and not measured; a unit at twice its figure is a stop (§6):

| Unit | Estimate | Compared with |
|---|---|---|
| U1a | 0.75 to 1.25 | no counterpart: manifests, three scripts, CI, ten test edits |
| U1b | 1.25 to 2 | `0.7.2`'s G-A (1 to 1.5), plus the scene reader |
| U2 | 0.75 to 1.25 | G-A's citations, with Z's maps ready, and one sample |
| U3 | 0.5 | four readers and four builders |
| U4a, U4b | 1.5 to 2.5 together | `0.7.2`'s G-C (1.5 to 2), with seven samples for its four |
| U5a | 0.5 to 0.75 | the evidence folder (measured already), two derived colours, four shortcut rules, snapshots, two facts rows |
| U5b | 0.5 to 1 | `menu.shortcut` in `egui` (1 `MODEL_ONLY` row + `mapping.md`), `gpui` and `iced` showcases, `showcase-elements.toml` |
| Z, D, L | 1 to 1.5, beside the lane but for L | the documents' share of `0.7.2`'s D |
| V, K | 1 to 1.5 | `0.7.2`'s close-out |

The lane's rows (all but Z and D; L at a quarter to half a day of its row, R at a quarter)
add to about 7 to 11.5 days. *As built:* P1 to V's gate took under six hours of wall time on
2026-12-01 (05:28 to 10:56, the ledger): a next plan sizes its units from the ledger's
measured unit and gate times, not from `0.7.2`'s.

## 5. The gates, counted

- U1a and U1b: `--commit` up to its test section, and named test commands (the tree's
  tests are not whole yet, and `check_release.sh` stops at its first failure).
- `--commit`: R, U2, U4b, U5b, V: five (R moves the lock); U1a and U1b run it as far as
  its test section. U2 is the first gate after the lock and the toolchain
  changed; U4b is the third code unit since it (U3, U4a, U4b); U5b ends the code of Part 7,
  which reaches all three connectors; V changes the lock.
- `--quick`: U3, U4a, U5a, L: four, and one per must-fix.
- The GPUI Fast legs: once inside U1a, as a measurement; then with U1b's commands, U2,
  U3, U4a, U4b, U5b and V.
- The full run: twice in K (before and after the asset run), as Part 6 orders, and once
  on the release commit (§7). The `msrv`
  checks are `--quick`'s, `--commit`'s and CI's, not the full run's.
- CI: from U2's push on, every push; a red run mails the maintainer, so nothing is pushed
  before U2's gate is green.

## 6. Stops

The orchestrator root-causes every stop first; most end there, with a fix on the branch
and a line in the record. These go to the maintainer, each with the analysis:

- Rust `1.100.0` does not build the connector (§1.2): K2 changes.
- A new GPUI Kit minor before U2 starts (crates.io is looked at in P1 and again when U2
  starts): the build goes on with `0.12.0` unless the maintainer moves the target (K1). After U2 has started it is noted and is the next
  upgrade.
- A unit at twice its estimate.

These stop a unit and are the orchestrator's to settle, with a `design` agent where the
specification does not decide:

- A GPUI Fast failure with none of Part 1's named causes (the `Shadow` reads, the split
  quads, the tab's click focus, the claim gates, the one-tab-stop rule, the README
  floors, the fallback stack's lines, the empty icon's sprite).
- In U5a: the scripts' new run differs from the kept outputs (§7.1), the derivation
  does not reproduce one of Breeze's four constants to the byte (§7.2), or a snapshot
  moves that §7.3 does not name.
- In R: the gate is red on the refreshed lock with the code unchanged.
- A capture difference or `check_showcase_parity.py` failure in K that none of the
  specification's changes explains (Part 6, step 2: root-caused and fixed on the branch, the
  assets made again).
- A red CI job at U2's push that the three Linux forms did not show.
- A decision a section does not make (§3).

## 7. What is the maintainer's

- Approving the 0.12.0 rationale, the specification and this plan.
- The permission to install Rust `1.100.0` under `~/.rustup` (write; one toolchain, for
  the measurement of §1.2 and the `msrv` checks; it stays installed).
- The capture window of the asset run.
- Approving, changing or dropping the draft reply to issue #4 (D).
- Merging pull request #13 before the release (§1; done 2026-12-01).
- After K: dating the `CHANGELOG` entry and the release commit (`chore(release): v0.8.1`,
  with the compare link pointed at `compare/v0.8.0...v0.8.1`), or his word to make them;
  on that commit the full `scripts/check_release.sh` (its stamp checks are hard once the
  entry is dated) and CI green, all on the publishing day (the script accepts only today's
  date); approving the GitHub release's title and notes, which the builder drafts from the
  entry; then `scripts/publish_release.sh`, which checks them and CI
  and does the rest (`main`, the tag, the publish, the GitHub release, the branch);
  sending any upstream request.

The draft pull request at the first push and branch pushes with an explicit refspec are
standing grants.

## 8. Cost check

- **What could refute the design, and is it first?** Four results. That the connector's
  tests hold on GPUI Fast `0.1.20`, unmeasured for two upstream releases: U1a's fourth
  step, after the three edits it needs to compile and before any script. That Rust
  `1.100.0` builds the connector (`1.99.0` does not, measured): U1a's next step. That the engine
  feature holds in the tests' forms (the trial checked the library only): U1a's checks
  compile them and U1b's commands run them. That macOS and Windows build and pass on
  `0.12.0`: CI at U2's push, before U3. The trial
  answered the rest: the lock resolves, the default core's 21 failures have known causes,
  the `1.88` refusal is one package that compiles.
- **What waits for it?** Everything after U1b, but U5a, which depends on none of it. The
  KDE part's own refuters, the Breeze measurements and the accent design's premise, were
  taken before this plan was approved: the measurements were made again and kept, and
  the accent work was deferred (K14). U5a stays after U4b all the same: it changes the
  core crate, which every connector's tests then rebuild, and the GPUI move's first gates
  are read against the trial's lists, made on the unchanged core.
- **What is built twice?** Nothing. The citations are re-pointed once, at `0.12.0`.
  `SC/info/inputs.rs` and `SC/info/typography.rs` are opened by U2 (statements) and by
  U4a and U4b (new lines), each for its own part; `SC/demo.rs` and `SC/info/leaves.rs` by
  U2/U3/U4b (GPUI Kit `0.12.0`) and U5b (`menu.shortcut`), on disjoint items; `CN/README.md`
  by four units (U1a, U3, U4b, D), each for a named paragraph. `scripts/` and `.github/` are
  changed in the build tree only (U1a, L), and `docs/platform-facts.md` /
  `docs/issues/0004_kde-leftovers-rationale.md` / `docs/showcase-elements.toml` in the build
  tree only (U5a, U5b), while `D` touches `docs/todo.md`, `docs/archive/todo_closed.md` and
  `CN/README.md`, so M has no conflict outside `CN/README.md`.
- **What runs in parallel?** Z beside U1a and U1b; D beside U3 to U5b; reviews beside the
  next unit. One builder.
- **What does each agent read?** Its sections of the specification, the files they name,
  `<record>/facts/` for upstream lines; Z's maps for U2.
- **Which tests run when?** Named tests in the unit; named commands at U1a and U1b;
  `--quick` four times; `--commit` five times; the full run twice in K and once on the
  release commit.
- **Where is the conversation compacted?** After U2, after U4b, before K.

## 9. The record

`<record>/record.md` holds, per unit: the commit, the gate's log and time, the review's
outcome, each stop and its answer; from P1 the GPUI Kit patch decision; from U1a the
measured toolchains and the GPUI Fast legs' first result; from U2 CI's first result
on macOS, Windows and the `msrv` job; from U5a the scripts' second run against the kept
outputs and the snapshot diff (the preset's two files and the six reader fixtures'); from K the captures' comparison (including the
`kde-breeze` Theme menu parity check).
