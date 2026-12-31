# v0.8.4 (GNOME, Windows, macOS; showcases, documents, scripts): implementation plan

Status: written 2026-12-14, not yet approved. It is looked through once more when 0.8.3 is out, then
shown to the maintainer for approval; no product code before that. It builds
[todo_v0.8.4_desktops-spec.md](todo_v0.8.4_desktops-spec.md) ("the specification"), whose §9 names the units
(F, A, G, W, M, K, P, E, I, S) and whose §7 names the runs (RM, RW).

## 1. The cost check

Read again at the end of each phase.

| question | answer |
|---|---|
| What single result could refute the design, and is it first? | GNOME's translucent colours through all three connectors, set beside libadwaita's own sheet on this machine: text, fills and borders that keep their alpha are the hardest for toolkits that take opaque colours. It is phase 1, with the values that need no new field (G1). If the showcases do not come nearer to the sheet, the fault is in the connectors or the rule "the source's alpha is kept", and it is found before Windows and macOS are touched |
| What waits for it? | A1, G2 to G4, W1, M1 and every K unit's drawing. The runs, F1, W4, A2, the S units and P3 do not |
| What is built twice? | Nothing planned. The large radius of macOS 26 is stated for circles only while a connector draws circles (specification, §6). Probe specimens for macOS 26 serve 27 unchanged |
| What runs in parallel? | Four lanes on separate files: core (`native-theme`), gpui, egui, iced; one builder and one worktree each, at most four builders, two cargo slots for all. F1 and S5 need no cargo. At most one Fable agent at a time |
| What does an agent read? | Its unit's row in §9 and its rows of §10 in the specification, the section of its platform or §6, the shared specification's section it extends, and those rows in the fact files. Not the rationale, not this plan |
| Which tests per round, which once? | As in [0.8.3's plan](archive/todo_v0.8.3_kde-plan.md), §3: in a batch the tests of the crate it changes; at the middle and the end of each phase what all lanes have ready is merged and pushed, and CI is the gate of the workspace; before the push, the legs of CI that the changed crates have, in the runners' environment. Each leg runs once per state of the code: nothing CI has passed is run again here. At the close-out only the checks CI has not |
| Where is the conversation compacted? | After phase 1, after each platform's pictures, before the close-out; and whenever it passes about 300 k tokens. The ledger is brought up to date first |

## 2. Before 0.8.3 is out: what needs no builder

The probes are no product code (rationale, §4). They are built on a branch `v0.8.4-probes` from the state of
`v0.8.3-rc1`, with the smallest share of the machine, and run on GitHub's.

| step | what | agent |
|---|---|---|
| R1 | Bring `tools/winui-host`, `tools/gnome-host` and their jobs over from `v0.8.0-tools-hosts-m1b`; WinUI to 2.7.2; `xcode-27` is no preview any more, so its failure counts | `worker` |
| R2 | New specimens for RM1 to RM9 and RW1 to RW6; one `review` of the probe code that changes settings or posts events | `implement`, `review` |
| R3 | The runs, side by side: Windows, macOS 15 and 26, then RM10 on 27 with the same code. A red run is repeated with its cause fixed | orchestrator |
| R4 | The evidence folders with their READMEs; a row per reading in the fact files: F2, F3 | `worker`, one per platform |
| R5 | F1, the readings, the fifteen rows of the specification's §1 first; GNOME's first, since phase 1 needs them | up to three `worker` agents, one per platform |
| R6 | The sheet of libadwaita's widgets drawn here; G1 is compared with it | `worker` |
| R7 | The specification looked through with the results; its open values filled in; one `design` agent for what the results leave to decide, and the confirming check | orchestrator, `design` |

Asked of the maintainer with the approval of this plan: the window calls of W4 (specification, §8).

## 3. The units in order

Branch `v0.8.4-rc1`, made from `main` after 0.8.3. Each lane works in a worktree of its own and merges into
it; `main` stays at 0.8.3.

| phase | core lane | gpui lane | egui lane | iced lane | beside them |
|---|---|---|---|---|---|
| 1 GNOME | G1, then A1, G2, G3, G4 | P2, then K3 | E1's one-edge lines and curves, then K3 | I1's, then K3 | S5, S6 |
| pictures of GNOME | | | | | the comparison with libadwaita's sheet |
| 2 Windows | A2, W1, W2, W3, W4 | K1, P1, W5 | K1, rest of E1 | K1, rest of I1 | |
| pictures of Windows | | | | | in CI's `screenshots.yml` |
| 3 macOS | M1, M2, M3, M4, A3 | K2, K4, K5, K6, P3 | K2, K4, K5, K6 | K2, K4, K5, K6 | |
| pictures of macOS | | | | | in CI |
| 4 showcases | - | S1, S2, S7 | S3, S7 | S4, S7 | |

A connector lane that is done early takes its showcase units. The core part of a K unit is built just
before the first lane needs it. GNOME's share of K2, K4, K5 and K6 goes with phase 1's core work where its
facts are there; the drawing then comes once, with all three platforms' values in hand.

| units | agent | review | gate |
|---|---|---|---|
| A1, K1 to K6 (core part) | `implement` | `review`; `review-hard` for A1, which changes how a theme is resolved and patched | reached tests, then `--quick` |
| G1, G2, W1, W2, M1 (values) | `implement` | the orchestrator compares the snapshots with the rows; `review` for derived colours | the value list: each entry closed; `--quick` per batch |
| G3, G4, W3, M3, M4 | `implement` | `review` | `--quick`; for W3, M3, M4 also CI's job on that system |
| M2 | `implement`, after a `worker` has the fit | `review` | the fit's script; `--quick` |
| W4, W5 | `implement` | `review-hard` (`unsafe`, threads) | CI on Windows |
| A2, P1 to P3, E1, I1, K units in the lanes | `implement` | `review` per unit | reached tests, then `--quick` |
| S1 to S4, S7 | `implement` | `review` above a few hundred lines, else the orchestrator | `--quick`; `check_showcase_parity.py` |
| A3, S6 | `implement` | `review`: a check that passes when it must fail is this unit's own subject | each script's `--self-test` |
| S5 | `worker` | the orchestrator | `check_readme_versions.py`, `check_todo_citations.py` |

**Rules of a round.** A brief names the unit, its rows and the files; it says that no file system search
outside the repository is made, that a blocked write is not done another way, and that code under the
LGPL is read for facts only. A decision the specification does not make comes back as a question. A unit
that fails the same gate twice is taken over, written anew, or sent once as `implement-hard`. Findings of
a review are fixed before the lane merges.

**Batches and merging.** As in 0.8.3's plan, §1 and §3: small units go together in one batch; the main checkout is for
merges, gates and pictures only; a lane takes the core's work from the core's branch without waiting for a gate. Where
the table above says `--quick`, the batch runs its own crate's tests, and CI on the
phase's push does the rest. Windows and macOS parts count
as built only when their CI jobs are green.

**Pictures.** Every platform's part ends with the Basic page and each changed page of the three showcases,
light and dark, before and after, looked at beside what the rows promise; GNOME's and Windows' contrast
themes and macOS's Increase Contrast too. They are drawn on the hidden display (0.8.3's plan, §3); a capture on the
desktop itself is announced first. What nobody
expected gets a row and is fixed in this release.

## 4. The close-out

1. The difference of the public API and of the theme file's keys since 0.8.3 is read once more by one `design` agent, since a
   release cannot take it back. The rest was reviewed batch by batch.
2. `cargo update` for compatible releases, before the last phase's gate, so that it needs none of its own; no toolkit moves unless it fixes a row.
3. Documents: `docs/new-os-version-guide.md`, the READMEs and ROADMAP brought up to date, `macos-golden-gate` included.
   The CHANGELOG entry opens with what moves in layouts: Windows' text from 12 to 14 px, with the way back, and
   floating scroll bars; then GNOME's bold labels and 24 px scroll bar column, macOS's rows and fields. It states how
   many values of these presets have no platform source, names what is `[unknown]`, says that core and connectors are
   updated together, and that `ios-13` and `material-3` are corrected in 0.8.5.
4. `check_known_errors.py --version 0.8.4` finds nothing open. What ended as `[toolkit]`, `[unknown]`, `[wish]` or *no
   longer true*, and any entry that changed its release, is listed for the maintainer.
5. The specification and this plan move to `docs/archive/`; links to them are corrected in the same commit. The
   rationale and the fact files, `gnome.md`, `windows.md`, `macos.md` and `desktops-more.md` among them, stay in
   `docs/todo_v0.8.3_correct-values-facts/` until 0.8.5: the check reads one folder (0.8.3's close-out).
6. The version, 0.8.4, which makes the comparing test strict. The compatibility run; beside it the checks CI has not (packaging, the
   emulated documentation build, the ignored tests, outdated dependencies);
   CI green.
7. The asset run, with the desktop unlocked and untouched; then the release commit, which changes only
   pictures, stamps and the date, and CI on it.
   Nothing changes the tree after it.
8. The request to release, with the list of step 4. **Nothing is tagged or published without the maintainer's
   word.** Only then `scripts/publish_release.sh`.
9. docs.rs looked at, merged branches and worktrees removed with their build folders, `sweep-target.sh`;
   `v0.8.5-rc1` from `main`.

## 5. When to stop and ask

- The comparison of phase 1 shows no gain.
- A run cannot give a value that a visible part needs, after its cause was looked for.
- A fix needs an `unsafe` call the specification does not name. A change of a public type needs no question: before
  1.0.0 no release owes the one before it compatibility (the maintainer, 2026-12-31); the CHANGELOG marks it
  **breaking**.
- A toolkit's new version or an advisory forces a release in between (rationale, §4).
