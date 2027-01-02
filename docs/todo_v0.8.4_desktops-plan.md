# v0.8.4 (GNOME, Windows, macOS; GPUI Kit 1.2.0; showcases, documents, scripts): implementation plan

Status: written 2026-12-14; brought up to date on 2026-12-31 with 0.8.3 as released. Approved by the maintainer on
2027-01-01. It builds [todo_v0.8.4_desktops-spec.md](todo_v0.8.4_desktops-spec.md) ("the specification"), whose §9 names the units
with their batches and tests, and whose §7 names the runs.

## 1. The cost check

Read again at the end of each phase.

| question | answer |
|---|---|
| What single result could refute the design, and is it first? | Two, both first. **GNOME's text and fills through the three connectors**, beside libadwaita's own sheet: the values that keep their alpha are the hardest for toolkits that take opaque colours (G1 holds them, and needs no new field). If the showcases do not come nearer to the sheet, the fault is in the connectors or in the rule "the source's alpha is kept". **T1**, the pins of GPUI Kit 1.2.0 with all tests on both engines: it refutes "nothing breaks" and gives the true size of U1 |
| What waits for them? | For the first: the drawing of K1, K2 and K4 to K6. For the second: compiling every other gpui unit, not writing it. G2 follows G1, as both write one file; W1 and M1 do not wait, since their values come from the platforms' own sources whatever the connectors draw |
| What is built twice? | Nothing. The gpui branches w14 to w16 are compiled once, at 1.2.0. macOS 26's corners are stated as circles until all three connectors draw the curve (specification, §6) |
| What runs in parallel? | Core with two builders (GNOME and macOS; Windows and scripts), gpui three, egui two, iced two, each in a worktree of its own on separate files; two cargo slots for all. Beside the builders, writers who run no cargo: they write units and their tests on branches of their own, and each lane's one integrator compiles and tests them together. `slot.sh` writes down how long each caller waits: where builders wait more than a quarter of their time, the next one is not started. Documents, readings and fits need no cargo. At most one Fable agent at a time |
| What does an agent read? | Its unit's row in §9, its rows (§10, the column `unit` of the measured tables, the open-entries file), its platform's section or §6, and those rows in the fact files. Not the rationale, not this plan |
| Which tests per round, which once? | In a batch the tests the change reaches. At the end of each phase the lanes are merged and pushed, and CI is the gate of the workspace; before that push, the legs of CI the changed crates have, in the runners' environment. Each leg runs once per state of the code: nothing CI passed is run again here |
| Where is the conversation compacted? | After each phase, and whenever it passes about 300 k tokens; the ledger is brought up to date first |

**Time,** from 0.8.3's measured averages (specification, §9), 30 % added for the fixes of reviews (an assumption), builders busy 70 % of the
time (measured in 0.8.3):

| lane | batches | builder hours | builders | elapsed |
|---|---|---|---|---|
| gpui | 48.5 | 79 | 3 | 38 h (56 h with two) |
| egui | 24.5 | 47 | 2 | 34 h |
| iced | 23.5 | 40 | 2 | 29 h |
| core, scripts | 50 | 27 | 2 | 19 h |
| documents, readings | 10 | 5 | 1 | 8 h |

Beside the longest lane: pictures, merges and CI about 8 h, the comparison of every page and its fixes 8 to 16 h, the close-out 5
to 8 h. In all 59 to 88 hours of running. A weekly limit that is reached comes on top: about 200 builder hours are planned,
the reviews not counted.

## 2. Done before the approval

Probes for the three platforms (branch `v0.8.4-probes`) and their runs; libadwaita's sheet, drawn here; the rows of
December in the fact files; every open entry sorted into a unit; the survey of GPUI Kit 1.2.0. What still runs or waits stands in
the specification's §7.

## 3. The units in order

Branch `v0.8.4-rc1`, made from `main` at 0.8.3; `main` stays there. CI starts on pull requests and on `main` only, so a
draft pull request from `v0.8.4-rc1` to `main` is opened with the first push.

| phase | core | gpui | egui | iced | beside them |
|---|---|---|---|---|---|
| **1** | one builder R0, S6's first row, G1, C1, A2; the other A1 | T1 alone; then P7, the rest of U1, P4, P5, P8, and K3 as soon as A1 is there | E2; then K3 | I2; then K3 | D0, F1, F4, F5, S5 |
| | *GNOME's text and fills compared with the sheet* | | | | |
| **2** | one builder G2, G3, G4, M1, M2, M3, M4; the other W1, W2, W3, W4, S6; last A3 | P1, W5, P6, P9, then K1, K2, K4 to K6, P2, P3; the third builder T9, S1, S2 | E1, W5's share, K1, K2, K4 to K8, E3; the second builder S3 | I1's drawing, W5's share, K1, K2, K4 to K8; the second builder S4; last I1's looks | F2, F3 as the runs end |
| | *pictures of the three platforms, before and after* | | | | |
| **3** | what the pictures show | the continuous corner; P10, S7 | the continuous corner; S7 | the continuous corner; S7 | S5's rest |
| | *every page of the three showcases under every preset beside 0.8.3's* | | | | |

Fixed orders: K3 before a preset states a ring on `container`; P1, E1 and I1 before K1; values before a picture is judged. W4 before M3. M2,
M3's settings and M4 wait for runs RM7, RM8 and RM10; a run that gives nothing by the end of phase 2 ends as the
specification's §7 says. A lane that is done early takes the next unit of its crate.

| units | agent | review | gate |
|---|---|---|---|
| A1 | `implement` | `review-hard`: it changes how a theme is resolved and patched | the core's tests |
| values (G1, G2, W1, W2, M1) | `implement` | the orchestrator compares the snapshots with the rows; `review` for derived colours | the core's tests; each entry of the value list closed |
| readers (G3, G4, W3, M3, M4), A2 | `implement` | `review` | the core's tests; the core's CI legs on that system |
| W4, W5, and W3's title bar function | `implement` | `review-hard` for W4 (threads) and W3's function (`unsafe`), `review` for W5 | W4: its test in CI's Windows leg. W5: run RW7 on the Windows image, as CI only builds gpui there |
| M2 | `implement`, after a `worker` made the fit | `review` | the fit's script; the core's tests |
| C1, U1, T9, P1 to P9, E, I and K units | `implement` | `review` per unit | the crate's tests the change reaches |
| R0, A3, S6 | `implement` | `review`: a check that passes when it must fail is their own subject | each script's `--self-test` |
| S1 to S4, S7 | `implement` | `review` above a few hundred lines, else the orchestrator | the showcase's tests; `check_showcase_parity.py` |
| D0, F1 to F5, S5, P10 | `worker` | the orchestrator | §9's test |

iced is built on Windows and macOS by `screenshots.yml` alone; it is started by hand on each phase's push.

**Rules of a round.** A brief names the unit, its rows and the files, and says: no file system search outside the
repository; a blocked write is not done another way; no code of Qt, KDE, GTK, libadwaita or FreeType is opened. A
decision the specification does not make comes back as a question to the orchestrator. A unit that fails the same gate twice is
taken over, written anew, or sent once as `implement-hard`. An area with many inputs gets its full table of cases before
it is built, and is reviewed once against that table. Findings of a review are fixed before the lane merges.

**Pictures.** The Basic page and each changed page of the three showcases, light and dark; GNOME's high contrast, Windows'
contrast themes and macOS's Increase Contrast too. They are drawn on the hidden display; parity at rest runs after every
change of look. What nobody expected gets a row and is fixed in this release.

## 4. The close-out

1. One `design` agent reads the changes of the public API and of the theme file's keys since 0.8.3, for their design: names,
   types, what is missing.
2. `cargo update` for compatible releases, before the last phase's gate. No toolkit moves beyond GPUI Kit 1.2.0, unless a new
   version fixes a row.
3. Documents: `docs/new-os-version-guide.md`, the READMEs and ROADMAP, `macos-golden-gate` included. The CHANGELOG entry as
   the specification's §11 says; it also says that core and connectors are updated together.
4. `check_known_errors.py --version 0.8.4` finds nothing open. What ended as `[toolkit]`, `[unknown]`, `[wish]` or closed, and
   any entry that changed its release, is listed for the maintainer.
5. The specification, this plan, the open-entries file and the survey move to `docs/archive/`, links corrected in the same
   commit. The rationale and the fact files stay until 0.8.5, since the check reads one folder.
6. The version, 0.8.4. Beside CI: the compatibility run, once, and R0's mode for the steps CI does not have.
7. The asset run, with the desktop unlocked; it is announced, then started.
8. The request to release, with the list of step 4. **Nothing is tagged or published without the maintainer's word.** After
   it the release commit, which changes only pictures, stamps and the CHANGELOG's date (`publish_release.sh` wants the day it
   runs), CI on it, and `scripts/publish_release.sh`. Nothing changes the tree after that commit.
9. docs.rs looked at; merged branches, worktrees and their build folders removed; `sweep-target.sh`; `v0.8.5-rc1` from
   `main`.

## 5. When to stop and ask

- One of §1's two first results refutes the design.
- A fix needs an `unsafe` call the specification does not name.
- A toolkit's new version or an advisory forces a release in between (rationale, §4).

A run that cannot give a value is no reason to stop: the value becomes `[unknown]`, and the list of step 4 names it.
