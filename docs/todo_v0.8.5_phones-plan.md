# v0.8.5 (iOS and Android, with Material): implementation plan

Status: written 2026-12-14, not yet approved. It is shown to the maintainer for approval before step R3, together
with the `unsafe` of the two test programs (specification, §8). It is looked through once more when 0.8.4 is
out, and what that changes is shown to the maintainer; no product code before that. It builds
[todo_v0.8.5_phones-spec.md](todo_v0.8.5_phones-spec.md) ("the specification"), whose §9 names the units and whose §7
names the runs (RI, RA). What it does not say is done as in
[0.8.4's plan](todo_v0.8.4_desktops-plan.md): the rules of a round, merging, when to stop and ask.

## 1. The cost check

Read again at the end of each phase.

| question | answer |
|---|---|
| What single result could refute the design, and is it first? | That the user's settings can be read on both systems without `unsafe` in our crates. The two small reader programs (runs RI6 and RA2) ask exactly that, on GitHub's simulators, while 0.8.4 is built. If a call fails, the maintainer is asked early, and nothing has been built on it |
| What else could go wrong late? | iOS 26's values: without a run that gives them the preset would be mostly unstated. RI5 comes before I3 is begun |
| What waits for these? | I4 and D1 for the reader programs; I3 for RI5; T1 for F3. `ios-13`'s values and B1 wait for nothing but RI2's rows |
| What is built twice? | One thing, the calls of the two readers. At R3 the programs make them directly: the crate's functions do not exist yet, and whether the calls work has to be known before they are written. In I4 and D1 the calls move into the crate and the programs call the crate; they are then the test of both units and stay in the repository |
| What runs in parallel? | Four lanes: core, gpui, egui, iced, one builder and worktree each, two cargo slots for all. In the core `presets/ios.rs`, `presets/material.rs` and the two readers are separate files, but one builder works through them: they share the model and the tests |
| What does an agent read? | Its unit's row in §9 and its rows of §10, the section of its platform or §6, the sections of the two earlier specifications these name, and those rows in the fact files |
| Which tests per round, which once? | As in 0.8.4's plan: in a batch the tests of its crate, CI on the push as the gate of the workspace at each phase's middle and end, and at the close-out only the checks CI has not |
| Where is the conversation compacted? | After phase 1, after phase 2, before the close-out; and whenever it passes about 300 k tokens, with the ledger brought up to date first |

## 2. Before 0.8.4 is out: what needs no builder of product code

| step | what | agent |
|---|---|---|
| R1 | Bring `tools/android-host` and its job over from `v0.8.0-tools-hosts-m1b`; material3 to 1.5.0; a first run as it is | `worker` |
| R2 | `tools/ios-host`: the missing settings and specimens (RI1 to RI4) | `implement`, `review` |
| R3 | After the maintainer's word on their `unsafe`: the two reader programs, which make the calls of the specification, §3 and §4, themselves, in a branch of their own; the hook's list gets their files; runs RI6 and RA2 | `implement`, `review` |
| R4 | The runs RI2 to RI5 and RA1, side by side: iOS 18.6, 26.5, then 27.2 with the same code | orchestrator |
| R5 | Evidence folders and rows: F2; the 50 values at Compose 1.5.0 and the ten rows of the specification's §1: F3; the readings, that section's other five rows first: F1 | three `worker` agents |
| R6 | The specification looked through with the results; one `design` agent for what they leave to decide, and the confirming check | orchestrator, `design` |

If R3 shows that a crate needs an `unsafe` call, the maintainer is asked then, with the call named.

## 3. The units in order

Branch `v0.8.5-rc1`, made from `main` after 0.8.4; `main` stays at 0.8.4.

| phase | core lane | gpui lane | egui lane | iced lane |
|---|---|---|---|---|
| 1 values | B1, T1, T2, I1 | the state layer, the slider's new shape (K1), then P1 | the same, then E1 | the same, then C1 |
| pictures of `material-3` and `ios-13` | | | | |
| 2 systems | I4, D1, I2, I3 | K2, K3 | K2, K3 | K2, K3 |
| pictures of `ios-26` and of both with more contrast | | | | |
| 3 lists | - | S1 | S1 | S1 |

Material comes first, since its body text moves the most. The core part of a K unit is built just before the
first lane needs it.

| units | agent | review | gate |
|---|---|---|---|
| B1 | `implement` | `review` | reached tests, then `--quick` |
| T1, I1, I3 (values) | `implement` | the orchestrator compares the snapshots with the rows; `review` for what is computed | the value list: each entry closed; `--quick` per batch |
| T2, I2 | `implement` | `review` | `--quick`; for T2 the layout dump of the three showcases |
| I4, D1 | `implement` | `review`; `review-hard` should any `unsafe` be needed and allowed | runs RI6 and RA2 with the programs calling the crate; a build for `aarch64-apple-ios` and `aarch64-linux-android` in CI from then on |
| K1 to K3, P1, E1, C1 | `implement` | `review` per unit | reached tests, then `--quick` |
| S1 | `implement` | the orchestrator | `check_showcase_parity.py` |

**Pictures.** The Basic page and each changed page of the three showcases under the preset, light and dark,
before and after, looked at beside the simulator's and the emulator's captures. They are drawn on the hidden display
(0.8.3's plan, §3).

## 4. The close-out

As in 0.8.4's plan, with these differences:

1. The version is 0.8.5. The CHANGELOG entry opens with what moves in layouts: Material's body text from 14 to
   16 px, iOS's controls from 44 to 34 (the touch target of 44 is the application's), its check boxes from 22
   to 16. It says how an application on Android hands over its activity where it wants the contrast, and that
   this takes an `unsafe` cast in its own code.
2. `check_known_errors.py --version 0.8.5` finds nothing open of any release, and refuses from now on an entry
   that names a later one. `check_preset_citations.py` covers every preset.
3. The READMEs: what is read on iOS and Android, the sentence that no value is invented (true from here on),
   and the list of what a toolkit draws that our code was shown, by a trial, unable to change. The maintainer sees
   that list, and what is `[unknown]`, with the request to release.
4. ROADMAP: the three releases are done; what is left are wishes.
5. To `docs/archive/` move all that is left, before the release commit as there: the rationale, the specification, this
   plan, and the folder `docs/todo_v0.8.3_correct-values-facts/` whole (to
   `docs/archive/todo_v0.8.3_correct-values-facts/`, which the check reads), with every path that cites it
   corrected in the same commit.
