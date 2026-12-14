# v0.8.5 (iOS and Android, with Material): specification

Status: written 2026-12-14, not yet approved. It holds what is settled now. It is looked through once
more when 0.8.4 is out and 0.8.5 is about to be built, with what the releases before really built and
what the runs of §7 gave. The plan is [todo_v0.8.5_phones-plan.md](todo_v0.8.5_phones-plan.md).

It builds on the [rationale](todo_v0.8.3_correct-values-rationale.md) (C1 to C14), on
[0.8.3's specification](todo_v0.8.3_kde-spec.md) ("the shared specification": rules, model additions, shadows,
release check) and on [0.8.4's](todo_v0.8.4_desktops-spec.md) (its additions in §2.1). Nothing of them is repeated. Rows
are named as there: iOS 41, Material C3, backlog 5463, exceptions 937, limits L209.

## 1. Scope

A row belongs to 0.8.5 where its column `release` names 0.8.5, or where it stands in
[ios.md](todo_v0.8.3_correct-values-facts/ios.md) or
[material.md](todo_v0.8.3_correct-values-facts/material.md) with a verdict WRONG, CHOICE (as C2 settles it) or
NO SOURCE (as C5 settles it). The rows units F1 to F3 add (§2.1) belong to it with these verdicts and with
UNSTATED. Of a row with several releases only the part of `ios-13`, `material-3`, iOS and Android is built.

A row called RIGHT or FIXED ALREADY belongs to it too where it names a second state, size or part that the
preset does not have, or where it is right only until another row is corrected. These are all of them in
the two files:

| row | what is left |
|---|---|
| iOS 21 | a selected tab has no fill; today it has the bar's old colour, which shows once the bar gets its own (109) |
| iOS 44 | the label of a filled button fades to #ffffffbf while it is pressed |
| iOS 89 | the pop-up's two chevrons are 14.67 high, 4 after the title |
| iOS 101 | the line between segments is 18 high, and hidden beside the selected one |
| Material 74 | the 4 px are the width of the drag handle's grip, in a container 24 wide; the preset draws them as a line of full length |

Not counted is the margin of 16 on narrower phones (iOS 82): Apple's guide allows 16 and 20. The release check
reads past a row called RIGHT or with a verdict in other words. So F1 first gives these five a row of their own
in the file of §2.1, with the verdict WRONG or UNSTATED, and F3 does it for the ten that the table below names
last for material.md.

| file | rows | of these |
|---|---|---|
| ios.md | 102 | 51 WRONG, 19 CHOICE, 28 NO SOURCE, 4 of the table above; 16 others only point at another row |
| material.md | 57 | 22 WRONG by the word, 7 CHOICE, 17 NO SOURCE, 1 of the table above; C4, C5 and C8 to C11, whose verdict is in words; 64, 70, 78 and 83, called RIGHT there and overruled by C2 |
| backlog.md | 36 | 26 errors, 10 to be measured; 10 belong to 0.8.5 alone |
| exceptions.md | 43 | 35 errors, 8 a toolkit's rounding; 11 belong to 0.8.5 alone |
| limits.md | 17 | 11 errors, 6 to be measured; 8 belong to 0.8.5 alone |
| all | 255 | each has its unit in §10 |

No row yet have: the 50 values in which Compose differs from Google's web components (C2; they stand as
M2d-01 to M2d-50 in [the 0.7.0 review's findings](archive/todo_v0.7.0_code-review-findings.md)), Increase Contrast
on iOS (C8), and iOS 26 and 27 (C14). Turning them into rows is the first work of F2 and F3.

**Decisions that apply:** C2 (UIKit for `ios-13`, WebKit only for check box and radio button; Compose for
`material-3`; the tables of departures settle every CHOICE row), C5, C6, C7 (from here on no entry may name a
later release), C8, C10, C11, C13, C14.

**Versions** (newest stable, looked up 2026-12-14): Compose Material 3 1.5.0 (1.6.0 is an alpha); iOS 18.6, 26.5
and 27.2 in the simulators C5 names; Android 17 in the emulator of `tools/android-host`.

## 2. Additions to the model

| addition | type | filled by | for |
|---|---|---|---|
| `checkbox.state_layer(query)`, `radio.state_layer`, `switch.state_layer`, `slider.state_layer` | part rules: the circle round the box or the handle under the pointer, pressed and with the focus; its size in `min_size` = `max_size`, centred on the box or handle, under it | Material | L209 |
| `slider.track_gap`, `progress_bar.track_gap` | `Option<f32>`: the space left between the filled part, the handle and the rest of the groove | Material | Material 70; the 0.7.0 review noted that the model could not say it |
| `slider.stop_dot(query)`, `progress_bar.stop_dot(query)` | part rules: the dot at the groove's far end | Material | the same |
| `Preset::Ios26` (`ios-26`, "iOS 26") | variant, in `ALL` after `Ios13` | - | backlog 944 |
| `Preset::Ios27` | only if a value differs from iOS 26's (C14) | - | C14 |
| `IconRole::DropDownArrow` | the caret of a drop-down; each icon set names its own | all sets | backlog 534 |
| variants of `RequiredValue` | one per required value that the NO SOURCE rows of the two files name and the releases before have no variant for. Each has its named default (shared specification, §2.1), the value of a platform that states it; F1 writes down which. `StatusForeground` stands for all four status texts at once, so it is used only by a preset that states none of them | - | C5 |

What the two releases before added holds the rest: `spinner.kind` is `Spokes` on iOS and `Arc` for Material;
`spinner.spokes` for iOS's wheel, `splitter.grip` for Material's drag handle
and its pressed size (L210), `combo_box.chevron_shape` for iOS's two chevrons, `FocusIndicator` and `CaretSpec`
with their times.

### 2.1 The fields and controls 0.8.3 added: what is still to be looked up

As in 0.8.4's §2.2: unit F1 reads the sources, F2 and F3 make the runs, and the answers become rows of a
fact file `phones-more.md`. "Parked facts" are those of the branch `v0.8.0-rc1`, checked once more. Names of
files that stand in no fact row, and "whether", are meant as there.

| field | iOS | Material |
|---|---|---|
| `marks.check`, `marks.mixed` | WebKit's `RenderThemeIOS.mm`, the source of the check box | Compose's `Checkbox.kt`, where the mark's points are drawn |
| `marks.arrow` | `chevron.up.chevron.down` at 12.33 x 14.67 (iOS 89), the disclosure chevron at 14 x 10.33 (96); their shapes from the captures | `ExposedDropdownMenu.kt`, the trailing icon |
| `menu.submenu_arrow` | run RI2 | `Menu.kt`; whether Material has a submenu there at all |
| `menu.check_style`, `check_column_width` | run RI2, a chosen item | `Menu.kt`, the items that can be selected |
| `combo_box.list` | a pop-up's list is a menu: run RI2 | `ExposedDropdownMenu.kt`, `Menu.kt` |
| `menu.submenu_offset` | run RI2 | `Menu.kt`, if it has a submenu |
| `menu.section_label` | run RI2, a menu's title | `Menu.kt` |
| `segmented_control.segment_gap` | none to see: one track with a thumb in it (iOS 108) | `SegmentedButton.kt`, how neighbours share a line |
| `progress_bar.indeterminate_stripes` | run RI2; `UIProgressView` has no such state by Apple's page, so "none" is expected | `ProgressIndicator.kt` |
| `spinner.room` | the view's 20 x 20 (iOS 102) against the spokes' extent, run RI2 | `ProgressIndicator.kt`: a box of 48 round a ring of 40 (Material C6), if Compose draws it so |
| `dialog.entrance_distance`, `entrance_transition` | run RI4, a recording of an alert | `AlertDialog.kt` and Android's dialog window |
| `dialog.header_padding`, `footer_padding` | the alert's views are read (iOS 112) | `AlertDialog.kt` |
| `dialog.button_icons` | none: an alert's action has a title only (ios.md 22) | `AlertDialog.kt` |
| `dialog.placement` | run RI2: the alert's frame in the screen | `AlertDialog.kt` |
| `layout.overscroll` | `UIScrollView.bounces` (Apple's page) | Compose's overscroll effect for Android |
| `layout.scroll_edge_fade` | runs RI2 and RI5 | Compose's scroll modifiers |
| `layout.scroll_chaining` | run RI2, a scrolled area inside another | Compose's nested scrolling |
| `transition` of menu, tooltip and popover panels | run RI4 | `Menu.kt`, `Tooltip.kt`; a popover is composed from the menu |
| `motion_tokens`, `transition` of parts | the parked facts have the default of a change without its own time; the controls' own from run RI4 | `MotionTokens.kt` and the motion scheme (parked facts) |
| `toolbar.button_takes_focus` | run RI2 on the iPad with full keyboard access | `IconButton.kt` |
| `list.grid_shown`, `alternate_rows` | none (iOS 24) | none in Compose; the web components' table has row lines (material.md, *Body size*) |
| `list.ascending_arrow_up` | none: no sorted header | none in Compose |
| `timings` of tooltip (`tooltip_reshow_ms` and `tooltip_reshow_delay_ms` too) and submenu | no tooltip (iOS 16); run RI4 for a submenu | `Tooltip.kt`, `Menu.kt` |
| `tooltip.glides` | no tooltip | `Tooltip.kt` |
| `sidebar.width` | run RI2, a split view | `NavigationDrawer.kt` |
| `colors.find_highlight` | #ffdd00 (parked facts) | none among its colours (parked facts) |
| `colors.spelling_error` | run RI2, a misspelled word | what Android's text field draws |
| `group_box` | the grouped list's section with its header: run RI2 | whether it has one; if not, C2's rule 6 |
| `message` | whether UIKit has one | `Snackbar.kt` |
| `tag` | whether UIKit has one | `Chip.kt` |
| `badge` | the tab bar's: run RI2 | `Badge.kt` |
| `breadcrumb` | whether UIKit has one | whether it has one; if not, C2's rule 6 |
| `typography.rendering` | none: the system draws | none |

## 3. iOS

**`ios-13`** (I1): the rows, with C2's paragraph for the ones that name two numbers. Three groups change
together: a widget's disabled fade with its enabled colours (1, 2, 26, 56, 62, 65); the check box's size,
corner, outline and mark (27, 86); the controls' height, padding, corner and edge (72, 84, 106, 107). The shared
corner becomes 6 only after every part that inherits it states its own.

**Contrast and the other settings** (I2):

- The readings of `UIColor` under Increase Contrast (run 45230061151) become rows and the rules of
  `Contrast::Increased`. How the controls are drawn then comes from run RI3.
- Bold text, button shapes, differentiate without colour, reduced transparency, reduced motion: each flag
  changes what run RI3 shows, on this preset and on iOS 26's; a flag that changes nothing there is said to
  in the builder's documentation.

**`ios-26`** (I3) is UIKit's on iOS 26, from run RI5 and the readings kept already
(runs 45516795085 and 45635339524, folder `ios-host-macos-26`). Its glass is stated as the colour it shows over
the window's background, opaque, as C2 takes it for iOS 36 and 109: no toolkit of ours can draw what lies
behind it. A value no run gives is left unstated (C5), never taken from `ios-13`: the 38 fields that
`docs/todo.md` lists as missing are checked off one by one. iOS 27 is compared value by value; if nothing
differs, the preset's documentation says that it covers both, with the run.

**Reading the user's settings** (I4; backlog 5463). All calls were looked up in `objc2-ui-kit` and
`objc2-foundation` 0.3.2, which mark them safe; none was compiled or run. So the crate needs no `unsafe` for iOS:

| setting | call |
|---|---|
| the version, for `Preset::detect` | `NSProcessInfo::operatingSystemVersion` |
| light or dark | `UIScreen::mainScreen`, its `traitCollection`, and whether that contains `traitCollectionWithUserInterfaceStyle(Dark)`. (`userInterfaceStyle` itself is the `unsafe` one) |
| contrast | `UIAccessibilityDarkerSystemColorsEnabled` |
| motion, transparency, bold text, button shapes, differentiate without colour | `UIAccessibilityIsReduceMotionEnabled`, `…IsReduceTransparencyEnabled`, `…IsBoldTextEnabled`, `…ButtonShapesEnabled`, `…ShouldDifferentiateWithoutColor` |
| text size | the same `traitCollection`, and which of the twelve `traitCollectionWithPreferredContentSizeCategory(…)` it contains. Each category is an `NSString` made from its raw value (`UICTContentSizeCategoryL` and the others, all twelve in `docs/evidence/ios-host/2026-11-23-run-45230061151/`). The scale is the category's body size over the default's, from the table the preset has already (`platform::dynamic_type`) |

- `UIApplication` is not asked for the text size. It would have to exist already, and objc2 ends the program
  with a panic where a call like `sharedApplication` returns nothing; UIKit's constants for the categories can be read
  only with `unsafe`. Run RI6 also reads once before the application starts, since `mainScreen` has the same form.
- The two crates become dependencies for the target iOS, without a feature an application could leave off.
- `Theme::read_system` gets an arm that sends `Ios13` and `Ios26` (and `Ios27`, if there is one) to this reader.
  The compiler does not ask for it, since the last arm answers `PlatformUnsupported` for every other preset; a
  test names the presets that have a reader.
- UIKit answers on the main thread only. Called on another, the read returns `Error::ReaderFailed` and
  says so.
- Two of the calls are marked as deprecated by Apple; each is used in one place, with the reason.
- `Theme::from_system` gives the snapshot; nothing is watched. The documentation says where an
  application reads again: when it becomes active and when its traits change.

**Icons on iOS** (I4; L154). `detect` promises SF Symbols there, and nothing loads them.
`UIImage::systemImageNamed_withConfiguration` and `UIImage::png_representation` are safe; the PNG is decoded by
the core's own decoder, and coloured as on macOS. The decoder, `decode_png_to_rgba`, stands in `freedesktop.rs`, which is
compiled on Linux only, and `png` is a dependency of Linux only: it moves to a module both targets compile, and
`png` becomes a dependency on iOS too. Run RI6 shows whether the picture has the
asked size in pixels.

## 4. Android

**Reading the user's settings** (D1; backlog 5464). Java's side has to be asked. Options:

| option | for | against |
|---|---|---|
| **a. Java's static methods through `jni::JavaVM::singleton()`** (jni 0.22.4, safe) | no `unsafe`, nothing for the application to do | works only where the application's `android-activity` uses the same jni 0.22 (0.6.1 does); where not, the call returns an error and we the default context with a diagnostic |
| **b. The application hands over its Java environment and activity**: `Theme::from_android(env, activity)` | works with every version that shares jni 0.22; gives the contrast too | the application has to call it, and has to turn `AndroidApp::activity_as_ptr` into the object it hands over, which is an `unsafe` cast in its own code (android-activity 0.6.1 documents it) |
| c. The raw pointers of `ndk_context` | nothing for the application to do | two `unsafe` calls of ours (`JavaVM::from_raw`, `JObject::from_raw`), and `ndk_context::android_context()` panics where nothing was set, which this project forbids |

**a and b.** `from_system` uses a; an application that wants the contrast, or whose jni differs, uses b. c is
not taken, so the crate needs no `unsafe` for Android. `Theme::read_system` sends `Material3` on Android to this reader
(as §3 says for iOS).

| setting | Java | way |
|---|---|---|
| light or dark | `Resources.getSystem().getConfiguration().uiMode` | a, b |
| text size | the same object's `fontScale`; sizes then follow `platform::android_non_linear`, which the preset has | a, b |
| bold text | its `fontWeightAdjustment`, from Android 12 | a, b |
| motion | `ValueAnimator.areAnimatorsEnabled()` | a, b |
| contrast | `UiModeManager.getContrast()`, from Android 14 | b |

The Java names are from general knowledge and not verified: F1 reads Android's pages, and run RA2 reads
each setting on the emulator after changing it. A setting whose method does not follow the change moves to
way b, where the activity's own resources are asked. Which contrast each number of Android means for
`Contrast` is decided with the reading of Material's contrast schemes (L217).

## 5. Material

**`material-3` is what Compose's `MaterialTheme` draws at 1.5.0** (C2). Order of work in unit T1:

1. F3 reads the 50 differing values at the stable version and writes them as rows beside material.md's. The
   slider is the largest: a groove of 16 and a handle of 4 x 44 (Material 70). The same list notes what the
   model could not hold: the gaps and the stop dot (§2), and a button that changes its shape when pressed;
   F3 reads whether the plain `MaterialTheme` draws that last one at all.
2. Every value the builder cites from the web components' older tokens (`v0_192`) is compared with Compose's;
   where they agree, the citation names Compose, where not, it is a row. What Compose lacks (a table, a
   text button's disabled look) keeps the web components' newest tokens, and its citation says so.
3. The body text becomes 16 px at 1.5; the parts that draw 14 state it first (material.md, *Body size*).
4. The default border becomes `outline-variant` after fields, selects, the segmented control and the splitter
   state `outline` (Material 9).

**Controls Material does not have** (C2, rule 6; T2; exceptions 148, 243, 937): the menu bar's titles are text
buttons, whole; its bar, the tool bar and the window's title are the small top app bar; a status bar has no
counterpart and stays unstated; the expander is the full-width list row. Each citation says what it is
composed from.

**The display name** becomes "Material 3"; the key stays `material-3`. The livelier theme is a wish.

**Warning and success** (Material 7, 8) are unstated: fill and text hold their named defaults (C5; §2). `info` is
marked as a stand-in, and none of the three calls itself harmonised (Material C11).

**A 4 px scroll bar** (Material 14): the drawn width follows Compose; the area that takes the pointer stays as
wide as today in each showcase.

## 6. What the connectors have to learn

| subject | gpui | egui | iced |
|---|---|---|---|
| the state layer | a circle in our own check box, radio, switch, slider | in the widgets crate, beyond the widget's own box | drawn by our own widgets; where the toolkit's clips, the trial is written down |
| a handle that is a bar 4 x 44, a groove of 16, its gaps and stop dot (numbers: F3's rows) | our slider | our slider | the slider's style; if it has no such shape, our own |
| a line of a third of a pixel | an accordion with the stated width (L40); one device pixel at least | as stated | as stated |
| a link without a line | - | the text is painted by our widget (L109) | - |
| the looks of `iced_aw`'s six controls on the phones' presets | - | - | styles as in 0.8.4 |

No showcase runs on a phone. The presets are drawn by the desktop showcases, as today.

## 7. Measurements

The rule of 0.8.4's §7 holds: no value before its run, a run until it gives the value or shows why not.

**iOS** (`tools/ios-host`, `os-probe.yml`'s job `ios-host`; `macos-15` for iOS 18.6, `macos-26` for 26.5, `xcode-27` for
27.2):

| run | specimens | decides |
|---|---|---|
| RI1 | the settings the host cannot set yet, added to `run.sh`: reduced motion, reduced transparency, differentiate without colour, dark; the app writes down what UIKit then reports | whether each switch works in the simulator |
| RI2 controls, iOS 18.6 | an open menu with icon, shortcut, chosen item, submenu; a field with the focus; `UIProgressView`; a split view; a link at rest and touched; the large spinner and its spokes; two grouped sections with headers; a tab with a badge; a misspelled word; a pressed and a selected bar button; a long list while it scrolls; a scrolled area inside another; a pressed checked button under two more accents; on the iPad a row, a tab and a push button under the pointer | iOS 17, 18, 30, 35, 39, 46, 59, 60, 83, 97 to 99, 102 to 104, 115, 116; backlog 1592, 2369, 2502, 4148, 5838, 5866; L211 |
| RI3 settings | the controls under each setting of §3 | backlog 5923; L105, L216, L218 |
| RI4 motion | recordings of alert, menu, switch, segment, spinner | backlog 385, 3815; §2.1 |
| RI5 | all sets and passes on iOS 26, then on 27, each also with Increase Contrast | backlog 944; unit I3 |
| RI6 reader | a small Rust program with UIKit's own main function, started in the simulator under each setting; it writes the context, the preset and two icons, and reads once before UIKit's main function. First it makes the calls of §3 itself, then, once I4 is built, through the crate | unit I4 |

**Android** (`tools/android-host` with its emulator job, on the branch `v0.8.0-tools-hosts-m1b`; brought over and
moved from material3 1.5.0-beta02 to 1.5.0):

| run | specimens | decides |
|---|---|---|
| RA1 | check box, radio, switch, slider, menu, dialog, tooltip, segmented button, list, text field in their states, light and dark | what the source leaves open; the pictures `material-3` is set beside |
| RA2 reader | a small program with `android-activity`; dark, text size, bold text, animations and contrast changed with `adb` before each start. First with the calls of §4 made by itself, then through the crate | unit D1. A setting that cannot be changed in the emulator is `[unknown]` |

Earlier iOS versions (13 to 17) have no simulator on these machines as far as is known; RI1's run lists what
each image offers. What cannot be had stays `[unknown]`, with what was tried (rationale, §5).

## 8. `unsafe`

The crates need none: §3 and §4 name safe ways for every read. The two test programs of RI6 and RA2 need some. They
are tool code that is never published, but the grant for `tools/os-probe` does not cover them:

| program | `unsafe` in it | why |
|---|---|---|
| iOS (RI6) | a delegate class: `#[unsafe(super(NSObject))]`, `#[unsafe(method(…))]` and `#[unsafe(method_id(init))]` on its methods, `msg_send![super(this), init]`, `unsafe impl` of `NSObjectProtocol` and `UIApplicationDelegate` | `UIApplication::main` runs our code only through a delegate; these are the uses in objc2-ui-kit 0.3.2's own example |
| Android (RA2) | `#[unsafe(no_mangle)]` on `android_main`; `env.as_cast_raw` on `AndroidApp::activity_as_ptr` | android-activity 0.6.1 starts a program only through that function; way b needs the activity as an object |

**To be asked** with the approval of this release's plan, before its step R3. The project's write hook refuses `unsafe`
outside its list of files, so the two programs' files are put on it then.

If RI6 or RA2 shows that a safe call of the crate does not do it, the question goes to the maintainer with the call
named (`UITraitCollection::userInterfaceStyle`; a call to `mainScreen` of our own that may return nothing;
`jni::JavaVM::from_raw` and `jni::objects::JObject::from_raw`), and that read waits.

## 9. Units

Sizes as in 0.8.4. Every value unit writes its entries in `docs/value-findings.toml` first and ends with them closed; a row
that gets no value gets a `[[not_taken]]` with the reason.

| unit | lane | holds | means and test | waits for | size |
|---|---|---|---|---|---|
| F1 readings | - | the five rows of §1; §2.1's sources; Android's pages; Material's contrast levels; reduced motion | `phones-more.md`, a verdict per row, in the words of the other fact files and UNSTATED; a wrong one joins the unit of its widget | - | M |
| F2 iOS | - | runs RI1 to RI6; rows for Increase Contrast, iOS 26, iOS 27 | the evidence, then rows | - | L |
| F3 Material | - | the 50 values at Compose 1.5.0; the ten rows §1 gives it; runs RA1, RA2 | the same | - | M |
| B1 model, icons | core | §2; Material's glyphs for maximize and restore | an old theme file loads; every icon set answers the new role | - | M |
| I1 `ios-13` | core | §3 | the rows; snapshots change only where a row says so | run RI2 for its rows | L |
| I2 contrast, settings | core | §3 | each flag changes exactly the rows it names | F2; unit I1 | M |
| I3 `ios-26` | core | §3 | detection by version; `read_system`'s arm; the list of the 38 fields, each with its source or unstated | run RI5; unit I1 | L |
| I4 iOS reader, icons | core | §3 | run RI6 under each setting, through the crate; on the desktop a test of the mapping | run RI6 with the calls made directly | L |
| D1 Android reader | core | §4 | run RA2, through the crate | run RA2 with the calls made directly | L |
| T1 `material-3` | core | §5 | the rows; every citation names the version | F3 | L |
| T2 composed controls | core, then all | §5; paddings, gaps and separators `material-3` leaves out | the three showcases measure alike in the layout dump | T1 | M |
| K1 marks, layers, spokes | core, then all | marks, state layers, spokes, caret width, divider, segment track | each connector's picture against the stated shape | B1, T1, I1 | L |
| K2 shadows, motion | core, then all | Material's levels, iOS's handle and popover; durations | the shared test for each layer; stated numbers arrive | F1; run RI4 | M |
| K3 small values | core, then all | shortcut text, focus on tool buttons, a dialog's place, a search match, the handle's radius, the side bar's width, a submenu's offset, a heading in a menu, the dialog's two paddings, a tooltip that glides, a scrolled area's edge and end, the misspelled word's colour; the five controls of the shared specification's §2.7 | a test per property and connector | F1, run RI2 | L |
| P1, E1, C1 | gpui, egui, iced | §6, last three rows | a test each | T1, I1 | M, S, M |
| S1 exceptions | all | keys that end with the values; reasons that are untrue | `check_showcase_parity.py`, with no key that meets no difference | all above | M |

## 10. Every row and its unit

A row stands once, at the unit that closes it; other units may do a part of it before. `a-b` names every key
from a to b.

| unit | rows |
|---|---|
| F1 | backlog 2502, 2540, 2589, 2600, 4148; limits L71, L105, L177, L217, L218 |
| B1 | backlog 534, 5295 |
| I1 | iOS 1-19, 21-27, 30-32, 34-36, 38-42, 44-50, 52-61, 63-69, 71, 72, 74-80, 83-89, 91-94, 96-99, 102-117; backlog 1592, 2369, 4421, 5838, 5866; limits L211-L213 |
| I2 | backlog 5923; limits L216 |
| I3 | backlog 944; limits L179 |
| I4 | backlog 5463; limits L154 |
| D1 | backlog 5464 |
| T1 | Material 1-15, 17-19, 21, 23-26, 28-31, 36, 39-41, 44, 59, 61-65, 70, 72, 75, 78, 83, 89, 90, C1-C11; backlog 933, 3649 |
| T2 | Material 74; backlog 5832; limits L210; exceptions 148, 167, 189, 196, 203, 209, 227, 236, 243, 524, 825, 843, 862, 937, 951, 1004 |
| K1 | iOS 101; backlog 177, 191, 385, 1649, 2445, 2478, 3737; exceptions 670; limits L209 |
| K2 | backlog 226, 3815, 5858, 5936; limits L176 |
| K3 | backlog 2074, 2214, 2229, 2461, 3813, 4220; limits L41 |
| P1 | limits L40 |
| E1 | limits L109 |
| C1 | exceptions 101, 103, 104, 106, 108, 109 |
| S1 | exceptions 249, 256, 267, 409, 424, 474, 493, 510, 537, 548, 569, 600, 615, 644, 651, 705, 790, 917, 930, 978 |

Checked by a script against the fact files on 2026-12-14: 255 rows, each once, none missing.

## 11. Done when

- `check_known_errors.py --version 0.8.5` finds nothing open, and no entry names a later release.
- `detect` gives `ios-13` up to iOS 18 and `ios-26` from 26 on; both readers were run under every setting they
  read, or the setting is `[unknown]` with its run.
- Every preset, scheme, contrast and window state maps in all three connectors without an error.
- The pictures before and after were looked at: iOS beside the simulator's, Material beside the emulator's.
- No `(uncited)` is left in any builder, and `check_preset_citations.py` refuses it everywhere.
- The snapshots of the desktop presets changed only where a row says so.
- The full release check, the asset run and CI are green.
- CHANGELOG, release notes and README name what moves in layouts (Material's body text from 14 to 16 px, iOS's
  controls from 44 to 34), how many values of these presets have no source, what stays `[unknown]`, and what a
  toolkit draws that our code was shown, by a trial, unable to change.
