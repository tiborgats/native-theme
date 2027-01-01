# Evidence

Recorded outputs that `docs/platform-facts.md` and the presets cite, kept in
the repository: GitHub deletes a workflow run's artifacts after 90 days, and a
run by hand leaves no record anywhere else. Each run directory holds that
run's artifacts and a `README.md` of its own that states what produced them
(the runner images, or the machine's versions for a run by hand) and what the
run reported. A recorded file is not edited after it is added: a later
reading is a new run directory. A recorded file's own
`docs/platform-facts.md:N` citations (the Windows `probe.toml`s' notes, for
one) refer to the facts file at that run's commit.

## `os-probe/`

What each GitHub runner image's OS reported to `tools/os-probe`
(`native-theme-os-probe`, never published), dispatched by hand through
`.github/workflows/os-probe.yml`: one directory per image, holding
`probe.toml` and, on macOS, the control renders under `renders/aqua/` and
`renders/darkAqua/` (and, from run 40320895749, the key window's captures under
`renders/key_window/` and one directory per extra pass).

From the 0.8.0 controls pass on (the runs of 2026-11-23 and after), a run's raw PNG captures are not kept in the
tree: they would add some 320 MB to the repository's history. Their directory holds `CAPTURES.sha256` instead, the
SHA-256 and path of every capture, beside the `probe.toml` reads, the analysis scripts and their outputs; the
captures themselves are on the branch `m2-fs4c` (at `354f4166`), those of the switch-label runs 45210835145 and
45214606115 on the branch `m2-fs4d` (at `6a92d76f`), until 0.8.0 is released, and a run of the workflow at the probe
commit its README names takes them again (the rest captures were the same pixel for pixel from run to run,
2026-11-24). An analysis script that reads captures needs them in place to run.

| Run | Date | Commit | Why |
|-----|------|--------|-----|
| [`2026-10-11-run-38129819806/`](os-probe/2026-10-11-run-38129819806/) ([run](https://github.com/tiborgats/native-theme/actions/runs/38129819806)) | 2026-10-11 | `05f6c11d` on `v0.7.0-rc1` | the platform-fidelity review, M2 Step 3 of `docs/archive/todo_v0.7.0_code-review-plan.md` |
| [`2026-10-14-run-38478334574/`](os-probe/2026-10-14-run-38478334574/) ([run](https://github.com/tiborgats/native-theme/actions/runs/38478334574)) | 2026-10-14 | `5ce19fcd` on `v0.7.0-rc1` | two more readings, the macOS table header height and the Windows hover time (§6 of the GPUI Kit 0.7.3 specification); every value the first run reported is the same |
| [`2026-10-26-run-40320895749/`](os-probe/2026-10-26-run-40320895749/) ([run](https://github.com/tiborgats/native-theme/actions/runs/40320895749)) | 2026-10-26 | `96199f83` on `v0.7.0-rc1` | a key window on macOS (the sidebar material, the title bar, the list header and the selected segment, with a calibration strip) and passes with Reduce Transparency off, Increase Contrast on and the probe as an app bundle (the D round of `docs/archive/todo_v0.7.0_code-review-plan.md`); every value the previous run reported is the same |
| [`2026-10-26-run-40324458365/`](os-probe/2026-10-26-run-40324458365/) ([run](https://github.com/tiborgats/native-theme/actions/runs/40324458365)) | 2026-10-26 | `891e66dd` on `v0.7.0-rc1` | three more macOS readings: the window when it is not key, the passes with wallpaper tinting off, and the wallpaper itself (solid black on every image); every value the previous run reported is the same |
| [`2026-10-26-run-40348854007/`](os-probe/2026-10-26-run-40348854007/) ([run](https://github.com/tiborgats/native-theme/actions/runs/40348854007)) | 2026-10-26 | `d14ce711` on `v0.7.0-rc1` | disabled and enabled switches and sliders in the macOS key window, disabled renders of the push button, checkbox, radio, switch and slider, and a pass with a red accent (D10, D12 of the D round); every value the previous run reported is the same |
| [`2026-10-31-run-41195846264/`](os-probe/2026-10-31-run-41195846264/) ([run](https://github.com/tiborgats/native-theme/actions/runs/41195846264)) | 2026-10-31 | `18d2a5d8` on `v0.8.0-tools-probe-m2` | the unemphasized table selection on macOS 26, for the label colour on an unfocused selection (issue #4, step 7); only `probe.toml`, the two unemphasized renders and the README are kept here |
| [`2026-11-06-run-42215651196/`](os-probe/2026-11-06-run-42215651196/) ([run](https://github.com/tiborgats/native-theme/actions/runs/42215651196)) | 2026-11-06 | `20d56259` on `v0.8.0-tools-probe-m2` | the unemphasized table selection on macOS 15, for the label colour on an unfocused selection (issue #4, step 7); only `probe.toml`, the two unemphasized renders and the README are kept here |
| [`2026-11-23-run-45198750893/`](os-probe/2026-11-23-run-45198750893/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45198750893)) | 2026-11-23 | `c4f33eef` on `m2-fs4c` | the controls pass on macOS 15 and 26: check boxes, a pop-up, disclosure buttons, a text field, tables, a segmented control, a slider, a switch, a tab view, a split view, a box and a toolbar button, hovered and pressed (M2.FS4 of the 0.8.0 plan) |
| [`2026-11-23-run-45208260830/`](os-probe/2026-11-23-run-45208260830/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45208260830)) | 2026-11-23 | `63257682` on `m2-fs4c` | the controls pass again, its parts read once the window is settled, the pop-up highlighted without its menu and the titled disclosure button widened (M2.FS4); macOS 26 captured nothing (every `screencapture` exited 1); `analysis/` holds the measuring script, with the label taken out of a translucent fill, and its re-reading of run 45198750893 |
| [`2026-11-23-run-45210835145/`](os-probe/2026-11-23-run-45210835145/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45210835145)) | 2026-11-23 | `70c80753` on `m2-fs4d` | the switch-label job: SwiftUI's `Toggle` with the switch style on macOS 15 and 26, at rest, hovered and pressed, off and on, enabled and disabled, with reference labels (M2.FS4 of the 0.8.0 plan) |
| [`2026-11-23-run-45214606115/`](os-probe/2026-11-23-run-45214606115/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45214606115)) | 2026-11-23 | `53b749a8` on `m2-fs4d` | the switch-label job again, with a SwiftUI `DisclosureGroup` (the expander's header) hovered and pressed on macOS 15 and 26 (M2.FS4 of the 0.8.0 plan) |
| [`2026-11-23-run-45217592058/`](os-probe/2026-11-23-run-45217592058/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45217592058)) | 2026-11-23 | `39ce861d` on `m2-fs4c` | the controls pass on macOS 26 only, repeating run 45208260830's macOS 26 job, which captured nothing; this one captured (M2.FS4); `analysis/` holds its comparison with run 45198750893 and the pressed slider's layer diff |
| [`2026-11-23-run-45226132792/`](os-probe/2026-11-23-run-45226132792/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45226132792)) | 2026-11-23 | `a9c0e2ee` on `m2-fs4c` | the controls pass on macOS 15 and 26 with the text field and the split divider pressed, two scroll views (both legacy on the runners) and the toolbar sheet (the toolbar button over the backdrops; on macOS 26 in the overflow menu) (M2.FS4); `analysis/measure_controls.py` reads the text field's focus ring and the toolbar sheet |
| [`2026-11-23-run-45231684209/`](os-probe/2026-11-23-run-45231684209/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45231684209)) | 2026-11-23 | `08b46ea5` on `m2-fs4c` | the controls pass again on macOS 15 and 26, the overlay scroller now in the overlay style and the toolbar sheet 900 pt wide, its button in the toolbar on macOS 26 too (M2.FS4) |
| [`2026-11-23-run-45242497701/`](os-probe/2026-11-23-run-45242497701/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45242497701)) | 2026-11-23 | `2250ca76` on `m2-fs4c` | the controls pass on macOS 15 and 26 with Reduce Transparency turned off, which every earlier controls run had on (the images' setting) |
| [`2026-11-23-run-45252258079/`](os-probe/2026-11-23-run-45252258079/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45252258079)) | 2026-11-23 | `0a98826c` on `m2-fs4c` | the controls pass again on macOS 15 and 26, Reduce Transparency off, the scrollers shown before each capture of a knob: the overlay knob hovered and pressed |
| [`2026-11-24-run-45345116763/`](os-probe/2026-11-24-run-45345116763/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45345116763)) | 2026-11-24 | `3edfe19e` on `m2-fs4c` | the controls pass on macOS 15 and 26, with the default and the red accent: what lies behind each part recorded, the radio buttons and the disabled check boxes and radio buttons added |
| [`2026-11-24-run-45456990497/`](os-probe/2026-11-24-run-45456990497/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45456990497)) | 2026-11-24 | `7dc853dd` on `m2-fs4c` | the same passes on macOS 15 and 26, every cursor move checked on the probe's own window and the accent the probe sees recorded |
| [`2026-11-24-run-45489450935/`](os-probe/2026-11-24-run-45489450935/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45489450935)) | 2026-11-24 | `60ac80e4` on `m2-fs4c` | the button, motion, events and focus-transition passes on macOS 15 and 26, every move and post point checked on the probe's window; the folder holds run 45476265646's records too |
| [`2026-11-25-run-45512794102/`](os-probe/2026-11-25-run-45512794102/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45512794102)) | 2026-11-25 | `73a0b08d` on `m2-fs4d` | the switch-label job again on macOS 15 and 26, the delivery of every hover and press recorded |
| [`2026-11-25-run-45537062519/`](os-probe/2026-11-25-run-45537062519/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45537062519)) | 2026-11-25 | `8fb4e706` on `m2-fs4e` | the button and controls passes on macOS 15 and 26, the button pass with three ways of moving the cursor (`hover_moves`) |
| [`2026-11-25-run-45541327663/`](os-probe/2026-11-25-run-45541327663/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45541327663)) | 2026-11-25 | `e1140cda` on `m2-fs4e` | the button pass with `hover_moves` again, with the inputs of the two runs that lost the macOS 26 glass hovers (45476265646, 45489450935) |
| [`2026-11-25-run-45542850219/`](os-probe/2026-11-25-run-45542850219/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45542850219)) | 2026-11-25 | `1b9affae` on `m2-fs4e` | the controls pass on macOS 15 and 26 with the toolbar items sheet |
| [`2026-11-25-run-45634379188/`](os-probe/2026-11-25-run-45634379188/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45634379188)) | 2026-11-25 | `4d453fbd` on `m2-fs4h` | the controls pass on macOS 15 and 26 with the toolbar states sheet |
| [`2026-11-25-run-45663039135/`](os-probe/2026-11-25-run-45663039135/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45663039135)) | 2026-11-25 | `c29b57c42` on `m2-fs4i` | the controls pass on macOS 15 and 26, with the default and the red accent, four more specimens in the toolbar states sheet |

A citation links the run directory it reads, with the file and, for
`probe.toml`, the line (`evidence/os-probe/<run>/<image>/probe.toml#L29-L33`),
so each cell states which run it cites.

## `breeze-offscreen/`

What the installed Breeze style painted when Qt drew its widgets offscreen, read back
from the pixels, and how Qt and the egui showcase size a font on a private X server with
`Xft.dpi` set; runs by hand, one directory per date, with the scripts and their printed
output. Breeze's colour scheme files are not copied; each README says how to rebuild
the configuration the run read.

| Run | Date | Why |
|-----|------|-----|
| [`2026-11-13/`](breeze-offscreen/2026-11-13/) | 2026-11-13 | issue #4's second comment ([rationale](../issues/0004_kde-hand-overrides-rationale.md) §9): the menu's, the list's and the scroll bar's colours, the header, the grid, the default button, the menu's metrics and the message icon in the facts' KDE cells |
| [`2026-11-14/`](breeze-offscreen/2026-11-14/) | 2026-11-14 | the readings 2026-11-13 did not save: the combo box popup, Qt's scale on X11, and the egui showcase's text before and after the font DPI of 0.7.1 |
| [`2026-11-18/`](breeze-offscreen/2026-11-18/) | 2026-11-18 | decision 10 of the 0.7.2 KDE steps 4 and 5: a combo box's own frame closed and open, with the pointer away and over it (the pen and the fill) |
| [`2026-11-20/`](breeze-offscreen/2026-11-20/) | 2026-11-20 | issue #4's leftovers ([rationale](../issues/0004_kde-leftovers-rationale.md)): popup-menu items and menu-bar titles in their states, the menu bar and tool bar at rest, a hovered view row, a slider handle, a checked flat tool button, and the pixel size Qt Quick gives a point-sized font |
| [`2026-11-24/`](breeze-offscreen/2026-11-24/) | 2026-11-24 | a disabled text-only button in a main window's top tool bar |
| [`2026-12-01/`](breeze-offscreen/2026-12-01/) | 2026-12-01 | 0.8.1's items: the scroll bar's handle in five states and its 1 px line, the menu shortcut's colour, the hovered row of a view without the focus, Breeze's weak menu focus |
| [`2026-12-14/`](breeze-offscreen/2026-12-14/) | 2026-12-14 | where a row's text stands in a combo box's open list and in a `QListWidget` (`kde-more.md` K132), and a trial of KDE's Qt Quick controls drawn offscreen |
| [`2026-12-15/`](breeze-offscreen/2026-12-15/) | 2026-12-15 | the sheets of KDE's own controls the showcases are compared with under `kde-breeze`, light and dark |
| [`2026-12-16/`](breeze-offscreen/2026-12-16/) | 2026-12-16 | 0.8.3: every frame of Breeze's hover, press and focus fades, which the connectors' tests replay their fades against (`kde-more.md` K186, K193 to K207) |

A citation links the file and its line (`evidence/breeze-offscreen/2026-11-13/out_light.txt#L27`).

## `widget-icons/`

What the installed freedesktop icon themes and the bundled Lucide and Material sets give
gpui-component's 106 `IconName`s through the gpui connector's lookup, at 16 and 24 px,
whether a mask of one colour carries each, and how long the lookup takes beside the gpui
showcase's own reload of its icons: the measurement before the connector's widget icons
were built ([specification](../archive/todo_v0.7.2_gpui-widget-icons-spec.md), Part C). Runs by
hand, one directory per date, written by the gpui showcase's ignored test
`widget_icons_listing`, which was removed once its run was recorded (commit `c89dfe85` holds
it); each holds `listing.md`, a table, and a `README.md`. No drawing of
an installed icon theme is kept: each icon is named, with its size, whether it is one colour
and a hash of its bytes; the sheets of a run were read in the repository's `target/` and
are not kept.

| Run | Date | Why |
|-----|------|-----|
| [`2026-11-19/`](widget-icons/2026-11-19/) | 2026-11-19 | the seven stop conditions of the specification's C.5 |

## `winui-host/`

What `tools/winui-host` (on the parked branch `v0.8.0-tools-hosts-m1b`,
never published), a WinUI 3 application dispatched through that branch's
`.github/workflows/os-probe.yml` (its winui-host job, which this branch's
workflow does not have), read on a GitHub Windows runner. Kept here: the file a citation reads, with the run's own `README.md`
and `run.toml`, copied unchanged from this repository's commit `efbffffe`.
The run's README describes the run as the evidence repository keeps it, and
names recordings, a text-scale run and the OS probe's run of the same day
(`docs/evidence/os-probe/2026-11-06-run-42307873328/`) that are not kept here.

| Run | Date | Commit | Why |
|-----|------|--------|-----|
| [`2026-11-06-run-42308526155/`](winui-host/2026-11-06-run-42308526155/) ([run](https://github.com/tiborgats/native-theme/actions/runs/42308526155)) | 2026-11-06 | `7bad463f` on `v0.8.0-tools-hosts-m1b` | `GetCaretBlinkTime`, windows-11's caret blink ([specification](../archive/todo_v0.7.2_caret-blink-spec.md) Part 0) |

A citation links the file and its line
(`evidence/winui-host/2026-11-06-run-42308526155/winui-host-windows-11-arm/frames.toml#L248`).

## `ios-host/`

What `tools/ios-host` (on the parked branch `v0.8.0-tools-ios-m2`, never
published), an iOS application run in the iOS Simulator by that branch's
`.github/workflows/os-probe.yml` (its ios-host job, which this branch's
workflow does not have), read on a GitHub macOS runner. Kept here, copied
unchanged from this repository's commit
`72fcf6a7`: the run's own `README.md` and `run.toml`, the script that derives
the cited values (`analysis/behavior_values.py`, its docstring the method),
and of the image `ios-host-macos-15` (the iOS 18.6 simulator, preset
`ios-13`) the cited `behavior_values.toml` and the inputs the script reads
(`measure1/index.toml` and the two caret crops). The run's other image,
`ios-host-macos-26`, is the parked `ios-26` preset's and is not kept, nor are
the image's other crops and `measure-differ-levels.txt`, which the run's
README lists as kept, nor the README of run 42268160866 it links to: they
are in the evidence repository and in this repository's commit `b38c1795`
(on `v0.8.0-tools-ios-m2`).

| Run | Date | Commit | Why |
|-----|------|--------|-----|
| [`2026-11-06-run-42267206298/`](ios-host/2026-11-06-run-42267206298/) ([run](https://github.com/tiborgats/native-theme/actions/runs/42267206298)) | 2026-11-06 | `1f30fc2e` on `v0.8.0-tools-ios-m2` | the measurement campaign's button looks on iOS 18 (ios-13): every configuration style and the system type in their states, sizes and corner styles; the iOS 26 files are not kept |
| [`2026-11-06-run-42269041636/`](ios-host/2026-11-06-run-42269041636/) ([run](https://github.com/tiborgats/native-theme/actions/runs/42269041636)) | 2026-11-06 | `3fc2d9bf` on `v0.8.0-tools-ios-m2` | the measurement campaign's colour roles, fonts and symbols on iOS 18 (ios-13); the iOS 26 files are not kept |
| [`2026-11-06-run-42275028573/`](ios-host/2026-11-06-run-42275028573/) ([run](https://github.com/tiborgats/native-theme/actions/runs/42275028573)) | 2026-11-06 | `7bb1e784` on `v0.8.0-tools-ios-m2` | ios-13's caret blink ([specification](../archive/todo_v0.7.2_caret-blink-spec.md) Part 0) |
| [`2026-11-23-run-45230061151/`](ios-host/2026-11-23-run-45230061151/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45230061151)) | 2026-11-23 | `befc13ab` on `m2-fs4d` | the list set on iOS 18 (ios-13): a table row, a segment, a sidebar row, a tab bar item, an outline header, a slider's thumb and a switch row pressed, the inset-grouped card, and the labelled switch (a UIKit list row and SwiftUI's `Toggle` in a `Form`) (M2.FS4 of the 0.8.0 plan); the iOS 26 job failed and is not kept |
| [`2026-11-25-run-45516795085/`](ios-host/2026-11-25-run-45516795085/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45516795085)) | 2026-11-25 | `fb04b1fb` on `m2-fs4d` | the list set on iOS 18 and iOS 26, every specimen pressed |
| [`2026-11-25-run-45622616324/`](ios-host/2026-11-25-run-45622616324/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45622616324)) | 2026-11-25 | `a1310abe7` on `m2-fs4f` | the iPad pointer's hover (U113): not measured, red on both images |
| [`2026-11-25-run-45635339524/`](ios-host/2026-11-25-run-45635339524/) ([run](https://github.com/tiborgats/native-theme/actions/runs/45635339524)) | 2026-11-25 | `a15fd2727` on `m2-fs4g` | the iPad pointer's hover (U113) again, read by the application |

`python3 -I docs/evidence/ios-host/2026-11-06-run-42275028573/analysis/behavior_values.py docs/evidence/ios-host/2026-11-06-run-42275028573/ios-host-macos-15`
writes `behavior_values.toml` again from the kept inputs (Pillow). A citation
links the file and its line
(`evidence/ios-host/2026-11-06-run-42275028573/ios-host-macos-15/behavior_values.toml#L11`).

From run 45230061151 the host is this repository's own `tools/ios-host`, run
by the ios-host job of `.github/workflows/os-probe.yml` at the run's commit.
That run's folder keeps of the image `ios-host-macos-15` the inputs its
scripts read (the indexes, the crops over the system background, the solved
layers) and their outputs, `measure_lists.toml` and `changed_parts.toml`;
its README gives the commands.

From run 45230061151 on, a run's raw PNG captures are not kept in the tree,
as in the os-probe runs from the 0.8.0 controls pass on: the run's directory
holds `CAPTURES.sha256` instead, the SHA-256 and path of every PNG it had
(the crops and the solved layers above among them), beside the indexes, the
analysis scripts and their outputs. Run 45230061151's PNGs are on the branch
`m2-fs4d` (at `6a92d76f`) until 0.8.0 is released. An analysis script that
reads them needs them in place to run.
