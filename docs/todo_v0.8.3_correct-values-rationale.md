# v0.8.3 to v0.8.5 (every known error fixed, KDE first): rationale

Status: written 2026-12-13 against `main` at `41ce9e823`, from six fact files made that day by
opening the platforms' own sources (§1.1). Reviewed in two parts (`doc-review`) and checked as a
whole (`design`), then checked again against the code at the maintainer's request. Widened at the
maintainer's order, "all errors fixed in the next release": nothing known to be wrong is left for
a later release (C1), and the backlog, the exceptions and the admitted limits were sorted for
errors (§1.4). The widened parts were checked once more (`design`) and the findings applied.
**Approved by the maintainer 2026-12-13** (C1 to C14, and the one `unsafe` call of C13). Checked
again at the maintainer's request on 2026-12-14, against the code and the platforms' current
versions, and a second time that day, when the rows the first checks had passed over were read; §7
lists what both changed. **Split into three releases the same day, at the maintainer's word** (C1):
0.8.3 corrects KDE, 0.8.4 the other desktops, 0.8.5 iOS and Android. No code existed then.
**0.8.3's part was built from 2026-12-15** (its plan approved by the maintainer at 11:17 that day, the ledger) and
checked on 2026-12-26 against the lane heads core `80c50b6d6`, gpui `aa06b84a6`, egui `067d6b118` and iced
`c04583095`, still in rounds: kde-breeze's values and KDE's reader corrected, each value of the builder citing its fact
row and source; the list of values `docs/value-findings.toml` and C7's release check, `scripts/check_known_errors.py`,
run by the release check, `publish_release.sh`, the publish workflow and CI; C7's checks 2 and 3 for kde-breeze in
`scripts/check_preset_citations.py`; the required numbers of C5; KDE's shadows drawn by all three connectors (C11);
and beside them GPUI Kit 1.0.0 in the gpui connector (`archive/todo_v0.8.3_gpui-kit-1.0.0-rationale.md`). Where 0.8.3 did
otherwise than written below, or a clause was decided later, it is marked *As built*. This document stays until
0.8.5; the parts of 0.8.4 and 0.8.5 are still to come.

The values themselves are in the fact files, not here: every row has the value today, the value
the source gives, the source's line and the visible effect. This document says what went wrong,
which rule settles the rows that are not plain, what the release holds and what it does not.

| file | holds |
|---|---|
| [kde.md](todo_v0.8.3_correct-values-facts/kde.md) | `kde-breeze` and its reader |
| [kde-more.md](todo_v0.8.3_correct-values-facts/kde-more.md) | KDE again, read on 2026-12-14: shadows, the segmented control, marks, animations, and kde.md's open rows |
| [gnome.md](todo_v0.8.3_correct-values-facts/gnome.md) | `adwaita` and its reader |
| [windows.md](todo_v0.8.3_correct-values-facts/windows.md) | `windows-11` and its reader, the contrast themes |
| [material.md](todo_v0.8.3_correct-values-facts/material.md) | `material-3` |
| [macos.md](todo_v0.8.3_correct-values-facts/macos.md) | `macos-monterey`, `macos-tahoe` and their reader |
| [ios.md](todo_v0.8.3_correct-values-facts/ios.md) | `ios-13` |
| [backlog.md](todo_v0.8.3_correct-values-facts/backlog.md) | all 323 open entries of the backlog, sorted |
| [exceptions.md](todo_v0.8.3_correct-values-facts/exceptions.md) | the 138 listed exceptions of the showcases, sorted |
| [limits.md](todo_v0.8.3_correct-values-facts/limits.md) | the 183 limits the READMEs, the roadmap and the code's comments admit, sorted |

A row is named by its file and number: KDE D17, GNOME 3.6, Windows X11, macOS 100, iOS 41.

Words used below. A **builder** is the Rust file that states one preset's values; a **reader**
lays the user's live desktop settings over them; a **connector** gives the result to one toolkit
(gpui, egui, iced). A **snapshot** is a file with every value a preset resolves to, compared in
the tests. The **asset run** makes every published screenshot again. A value is **stated** or
**unstated**; for an unstated one the toolkit draws its own.

## 0. Why this release exists

0.8.2 shipped preset values that were on record as disagreeing with their platforms' sources, and
the maintainer was not told before it shipped. How that came about:

| date | event |
|---|---|
| October 2026 | reviews for 0.7.0 record disagreements; some are fixed, the rest go to `docs/todo.md`, many under `[1.0]` |
| 2026-11-22 | 0.8.0's plan asks for value-for-value equality with 0.7.2, so differing values are recorded, not corrected, and checking the values 0.7.2 left uncited is put outside 0.8.0 |
| 2026-11-29 | a check for 0.8.0 lists several dozen concrete differences in `docs/todo.md`; the progress report names two of them and does not say that 0.8.0 ships with all |
| 2026-11-30 | 0.8.0's release page says "each value cited to its platform source", while more than 600 citations in its builders say `(uncited)`: the sentence is untrue |
| 0.8.1, 0.8.2 | the equality rule no longer holds, nothing prevents the corrections, and nobody raises the list |

Four causes, and each needs its own remedy (C7):

1. **A backlog line counted as settling a wrong value.** Nothing in the release check looks at it.
2. **`(uncited)` was an accepted kind of citation.** `scripts/check_preset_citations.py` counts it
   and passes.
3. **Values taken from a shared default carry no comment at all**, so no count shows them. Many of
   the 86 rows that were on no list (§1.2) are of this kind: a list got the window's border, a
   progress track the secondary text's colour.
4. **A value the builder leaves out is seen by nobody.** A toolkit then draws its own look where
   the platform has one: the corners of a highlighted menu item, the caret's blink.

## 1. What was read and measured

### 1.1 The readings

Each file opened the upstream source at a named version, or the evidence in `docs/evidence/` and
on the parked branches. New measurements: Breeze 6.8.4 offscreen (KDE M1, M2); fits of corner
radii, the caret's blink and the tooltip's delay from recordings that had never been read (macOS).
A sample of the rows was checked again at the source by the author of this document: 11 of
Material, 11 of GNOME, 8 of Windows, 8 of KDE, and all held. The review of this document then
recomputed 27 macOS and 27 iOS rows at their evidence and compared at least eight values per
platform with the snapshots: all held.

### 1.2 The result

Rows whose verdict is WRONG, a row that stands in two tables counted once (Material's third table
gives its verdict in words: 10 of its 11 rows are counted):

| preset | wrong | of these, neither in the backlog nor marked `(uncited)` |
|---|---|---|
| `kde-breeze` | 57 | 18 |
| `adwaita` | 67 | 24 |
| `windows-11` | 38 | 11 |
| `material-3` | 27 | 10 |
| `macos-monterey`, `macos-tahoe` | 43 | 13 |
| `ios-13` | 45 | 10 |
| all | 277 | 86 |

"Wrong" holds two cases: the preset states a value the source contradicts, or it states none where
the source has one, so the toolkit draws its own. A row may cover several single values (both
schemes, several states).

What a user sees most, per platform:

- **KDE:** progress and slider grooves are a mid grey instead of a faint one (D17, B1); check
  boxes and radio buttons are 20 px instead of 16 (U35); on a live desktop the caret is blue
  instead of the text's colour (R4) and disabled text is as strong as secondary text (R3); the
  title bar takes the wrong colour set (D33, R1).
- **GNOME:** the selected sidebar row is blue instead of grey (3.6) and a selected list row solid
  blue instead of a pale tint (1.6); button labels are not bold (3.1); dark menus and dialogs have
  the window's colour (3.2, 3.3); the empty check box is filled (1.16).
- **Windows:** text is 12 px where Windows 11's own controls draw 14 (V1); scroll bars never hide
  (D16); a focused field has a frame instead of an underline (D22); the accent button does not
  answer the pointer (X11).
- **Material:** lists have a frame (10); links are not underlined (21); the scroll bar is 12 px
  and always there (14, 17).
- **macOS:** the progress track is the secondary text's grey (100, 101); selected rows are neither
  rounded nor inset (110); text fields are round where macOS 12-15 draws them square (45).
- **iOS:** the selected segment and selected rows are blue instead of white and grey (41, 7);
  disabled controls are dimmed twice (1, 2).

### 1.3 What the readings do not prove

- No connector was built or drawn with a new value. "Visible effect" is read from the values.
- A cited value that nobody disputed was not read again as a rule, so errors may be left among the
  values that do carry a citation. A count over the six builders finds some 500 uses of a shared
  default in their functions, about 300 of them without a comment in the six lines above (by text,
  so rough: two counts gave 530 and 324, 502 and 305). C7 covers these; it does not cover a wrong
  citation.
- macOS 12 and 13 have no machine in CI, and every iOS number is from iOS 18.6.

### 1.4 The errors that are not values

The fact files hold wrong values. Other known errors (wrong drawing, wrong behaviour, untrue texts,
checks that pass when they must fail) stood in three more places: the backlog, `docs/todo.md`; the
exceptions listed for the showcases; and the "Limits" of the READMEs, the roadmap and the code's
comments. All were read whole and compared with today's code, then sorted once more by the strict
rule of C13:

| class | backlog | exceptions | limits (not in the two others) |
|---|---|---|---|
| an error in what we ship | 178 | 90 | 121 (71) |
| a value the fact files already cover | 34 | 6 | 5 |
| perhaps the toolkit's doing: to be tried first (C13) | 2 | 12 | 1 |
| not known without a measurement | 34 | 0 | 25 (19) |
| already fixed, or no longer true | 34 | 0 | 9 |
| a wish: nothing is wrong without it | 41 | 30 | 22 |

The rows sorted as the toolkit's doing, as fixed or as a wish fall out of the release, so all of
them were read once more at the code on 2026-12-14: fifteen were errors after all, and two were open
questions. Among them: on an iPhone or an Android device nobody reads whether the user chose light
or dark; the list of presets can leave out the one `detect` gives; code text has the wrong font in
iced and egui on a Mac.

So 249 errors beside the wrong values: 178 of the backlog and 71 more from the limits. The
exceptions mostly show the same errors in a picture, or widgets the showcases do not show. By size
the 249 are 91 of under an hour, 97 of under half a day and 61 larger ones. These are estimates made
by reading, and some errors share a cause. The larger ones a user meets most:

- **All platforms:** each has its own check mark, and we draw the toolkit's; animations run at the
  toolkit's speed, since no preset states one; the focus ring goes round the wrong part of check
  boxes and radio buttons.
- **macOS and Windows:** GPUI Kit's own widgets show Lucide icons beside the native ones, or none.
- **Windows:** the lines between and under tabs are missing; a change of the fonts, of high
  contrast or of the caret is not reported to a running application.
- **KDE:** Breeze's icons keep Breeze's colours under another scheme; a background window is not
  recoloured where the scheme asks for it.
- **The user's settings:** font hinting and antialiasing, the button layout, and macOS's bold text
  and button shapes have no effect.
- **gpui:** menu rows keep the kit's look; drop-downs do not answer the pointer.

## 2. Decisions

### C1 — Every known error fixed, in three releases: KDE, the other desktops, the phones

First decided as one release with everything in it. On 2026-12-14 the maintainer changed that: the
fixes are urgent and too many for one step, so "this time, we can do it in more steps", KDE first,
then the other desktops, the phones last.

| option | for | against |
|---|---|---|
| a. One release with every known error fixed | no release ships an error we know of; one asset run | nobody gets a fix until the last one is done, and the least certain work, iOS and Android, holds up all the rest |
| **b. Three releases: 0.8.3 KDE, 0.8.4 the other desktops, 0.8.5 the phones** | KDE's users get a correct look first; what is learned there goes into the rest; a delay holds up one part only | 0.8.3 and 0.8.4 ship with errors we know of in the other platforms (all of them in 0.8.2 already); the close-out comes three times |
| c. One release per preset | smaller steps still | the close-out comes six times, and most errors in the connectors show under several presets |
| d. The values first, the other errors later | many visible corrections at once | a corrected value that the connector does not draw corrects nothing (C10) |
| e. Call it 0.9.0 | applications get the changed layouts only when they ask for them; types may change | every user of 0.8 keeps the errors; and no type has to change (C6) |
| f. Withdraw (yank) 0.8.0 to 0.8.2 as well | nobody new takes the errors | 0.7.2, the version before, has the same values but for a few, so nothing correct is left to fall back to; Cargo picks the newest 0.8 by itself |

**b.** One rule gives each error its release, so that none is put where it is convenient:

1. **0.8.3:** it shows in an application under `kde-breeze`, or comes from KDE's reader, whatever
   its cause. An error every preset shows is one of these, so most of the connectors' errors are.
2. **0.8.4:** it shows under `adwaita`, `windows-11` or the macOS presets, or on those systems; or
   it is only in a showcase's own code, in a script, a test or a document.
3. **0.8.5:** it shows only under `ios-13` or `material-3`, or only on iOS or Android.

An error with a part in several releases is fixed in each for its part. A correction that ends the
same error on other platforms at no extra cost is not held back there. The column `release` of the
three sorted fact files gives each row's answer; the values' rows follow their file (kde.md 0.8.3;
gnome.md, windows.md and macos.md 0.8.4; ios.md and material.md 0.8.5).

Three things keep this from becoming the mistake of §0 again:

- **Within a release nothing is put off.** 0.8.3 is out when its list is empty, not on a date. An
  error found meanwhile gets its release by the same rule.
- **An entry moves to a later release only by the maintainer's word,** and the release check sees
  it (C7).
- **The release says what is still wrong:** 0.8.3's CHANGELOG entry, its release page and the
  README name the presets that are not corrected yet and the release that corrects them. *As built:* not in 0.8.3's
  CHANGELOG entry at the heads checked, which names 0.8.4 and 0.8.5 only beside single values ("every other preset
  states none (0.8.4 and 0.8.5 measure theirs)"), not the presets left uncorrected; the close-out writes it.

A wish is in none of them: it changes nothing that is wrong (§5). Below, "the release" is the one a
row belongs to.

### C2 — Which source decides where two sources disagree

1. **The platform's own control, as it is drawn or measured, beats a page about it**, because an
   application is seen beside the platform's own windows, not beside the page. So the
   Windows line height is 1.3301, what WinUI draws at every size measured, not the published 14/20
   (Windows D2: this document overrules the fact file, which prefers the page); the four
   text-scale steps follow it. The macOS line is 16 pt (macOS 53, 54).
2. **One generation and one toolkit per preset.** `windows-11` is WinUI 3, `ios-13` is UIKit,
   `material-3` is Material 3 as Compose 1.5.0 draws it (below), `adwaita` is libadwaita, the macOS
   presets are AppKit, `kde-breeze` is Breeze as Qt Widgets draws it and, where Widgets has no such
   control, Kirigami. The version is the newest stable one (below).
3. **Another source only where that toolkit has no such control or states nothing:** WebKit for
   iOS's check box and radio button, the Windows Community Toolkit for the segmented control, the
   splitter and the card, kirigami-addons for KDE's segmented control (C12), Qt Quick for the KDE
   tooltip's greatest width (U43: Qt Widgets has none, which the model cannot say, and a width of
   KDE's own beats the toolkit's) and Kirigami for the link (D10, D11: Qt Widgets has link text
   inside a label, not a link control with states).
4. **The user's setting beats the preset** where the platform's own controls follow that setting.
5. A toolkit that is not the platform's (Firefox) is no source (C5).
6. **A control the platform does not have** (Material's expander) is composed from one named
   control of the same platform, whole: Material's is a full-width list row, so its hover fill,
   its height 56 and its arrow 24 are all the row's (Material 29, 30, 89, 90). Its citation says
   so. Where no such control fits (iOS's tooltip), nothing is stated.

**The newest stable version counts.** Some fact files read a version that was no longer the newest,
among them WinUI 3 at its release 2.5.1 (2.7.2 is out), the Windows Community Toolkit 8.2 (8.3), KDE
Frameworks 6.31 (6.33) and kirigami-addons 1.10.0 (1.16.2). For these four, and for Qt (6.11 and
6.12.1) and GTK, the files the facts cite were compared between the two versions on 2026-12-14. One
value differs: KDE's `SegmentedButton` now joins its segments, where 1.10.0 left a gap between them
(C12). Each part of the specification makes this comparison again for its own platforms when it is
written, and names the versions.

**Material moves to Compose 1.5.0.** Today's preset follows Google's web components and their
`v0_192` tokens. Android applications are drawn by Compose, whose Material 3 of this generation is
stable since 2026-11-18, and an application on Android gets our preset. So where the two differ,
Compose is right, also where the fact file says "keep" or RIGHT after the old tokens: the backlog
had planned this step and waited only for the stable release. The fact file knows some 50 differing
values, the slider's shape the largest; they are read once more at the stable version and become
rows like the others. Two steps, the old tokens first and then Compose, would correct some values
twice. The livelier look Compose offers beside its default (`MaterialExpressiveTheme`) is another
theme and stays a wish.

Every CHOICE row is settled by these rules; where they leave a row open, the fact file's "better"
reading is taken. These rows depart from one or the other:

| row | taken | why |
|---|---|---|
| Windows D2 | 1.3301 (the file: 1.43) | rule 1 |
| Windows D14 | a least handle length of 24, as drawn (the file: 30) | rule 1; its width is stated as drawn too |
| macOS 69, 70 | measured, not Firefox's | rule 5, C5 |
| macOS 111 | measured: the tool bar's own height below a title bar. 52 counts the title bar in, 38 has no record | C5 |
| macOS 29 | the colour AppKit gives, against rule 1 | the drawn one changes with the user's wallpaper, and the reader reads the same colour |
| iOS 36, the fill in 112 | the opaque colour, #ffffff / #1c1c1e, against rule 1 | iOS blurs what lies behind; without a blur the translucent colour lets text show through |
| GNOME 4.2 | the user's accent as given | rule 4, C4 |
| macOS 40 | the colour drawn, worked out from the user's accent (the file: the accent as read) | rules 1 and 4: AppKit paints its switch, slider and check box a little off the accent; six accents are measured and the relation taken from them |
| macOS 35, and a pressed check box and radio button | the gradient AppKit draws (the file: unstated) | captured already; its colours are read from the captures before the specification, and follow the accent as in macOS 40. The model holds gradients |
| KDE D8, U22, U84 | `SegmentedButton` (the file: the tab bar) | rule 3, C12 |
| Material 28 | Compose's 0.38 | the paragraph above |
| Material 4, 5, 41, 64, 70, 72, 78, 83, C4, C5 and the drawer's row in "Body size" | Compose's value (the file: keep the old one) | the paragraph above |
| Windows D23, U28 | the Toolkit's splitter whole: 8 px wide, no fill at rest, its hover and pressed fill over the 8 px, a grip of 4 x 24 with a radius of 2 in the strong control colour (the file: a line of 1 px) | rule 3 |
| Windows D17 | what C11's run measures, in both schemes (the file: 14 %) | rule 1 |
| Windows V9 | all WinUI does: a time of 0 counts as 500, the cap at 10000, the time-out by D37's rule, and no blinking where Windows has it off, read through the wrapper the reader has | rule 4 |
| macOS 109 | no fill, as drawn | rule 1 |
| iOS 109 | the tab bar's fill as it looks over the window's background, opaque | as iOS 36 |

Some rows name two numbers or two readings. Taken: iOS 2 the fade of 0.5 over the enabled colours,
so iOS 26, 56, 62 and 65 state no disabled colour of their own (both would fade twice), and iOS 5's
1.0 for the rest; iOS 30 derived from an accent the application gives, with the dark pressed label
measured under two more accents; iOS 67 by C5; GNOME 1.11 a line height of 1.21 everywhere; Windows
V4 12 px for the status bar too, stated by the builder; Windows D2's 1.3301 for the text font alone,
while the code font's is measured in the same way; iOS 74 a line of 1/3; iOS 85 a gap of 3; iOS 86 a
box of 16; macOS 49 a radius of 17, the circle that fits, since the toolkits draw circles; macOS 60
the highlight inset by 10 and the label 8 inside it; macOS 97 a height of 24; Windows D27 a margin
of 24, the one for a window wider than 640 px.

GNOME 3.23 needs no new field, as its row fears: a button has one disabled fade, 0.5, for all its
kinds, so the flat button, where it is not checked, states its disabled label and icon at 0.6 of
their colour's alpha, which together is the source's 0.3. Under high contrast the fade is 0.4, so
there it is 0.75. The tool bar's button has no fade; its disabled colour is the text at 0.3, or
where it is checked at 0.5, under high contrast at 0.4.

The choices that change the look most:

| row | taken | why |
|---|---|---|
| GNOME 1.6 | selected rows: the accent at 25 %, text unchanged | what every libadwaita list draws; the solid colour is a compatibility name no widget reads |
| Windows V1–V4 | controls and menus 14 px; captions, tooltips, tabs, the status bar and the title bar 12; the family by WinUI's rule | C3 |
| Windows X2 | the dialog has its two areas: title and content #ffffff / #2b2b2b, the button row #f3f3f3 / #202020 | what WinUI draws; C6 adds the second area |
| Material 1 | body text 16 px, line height 1.5; the parts that draw 14 state 14 | the only default Google states |
| Material 9 | the default border is `outline-variant`; fields, selects and the segmented control state `outline` | the role of a container's border |
| macOS 43 | no line round push and pop-up buttons, but their shadow | what the platform draws; the shadow is measured and drawn (C11) |
| iOS 106, 107 | controls as high as UIKit draws them (34), UIKit's field edge | 44 is the size of the touch target, which the application lays out; it was used as the drawn height |
| KDE D10, D11 | a disabled and a pressed link as Kirigami's `LinkButton` | the preset's link is that control already |

### C3 — Windows: the reader stops replacing WinUI's text size

The reader lays the message font of the Win32 settings, Segoe UI 12 px, over the preset. WinUI 3
does not read it: its controls draw 14 px, and every other size of the preset (32 px buttons, 40
px rows) is made for 14.

| option | for | against |
|---|---|---|
| a. Keep the Win32 font | Win32 dialogs use it; nothing changes for applications | text 2 px too small in every control, against the preset's own source |
| **b. WinUI's 14 px; the family from the system** | the look of Windows 11's own applications | the text of most controls grows by a sixth, so layouts change; captions, tooltips and the title bar stay at 12 px |
| c. 14 px and the preset's own "Segoe UI", nothing read | the simplest | Japanese, Korean and Chinese Windows lose their own font |
| d. Leave the size to the application, by a new setting | nobody is surprised | the default stays wrong, and the setting exists already (below) |

**b.** The family follows WinUI's own rule, by the user's default language: for Japanese and Korean
the interface font Windows recommends for that language (`LanguageFontGroup`, Windows D1); for a
language written in the Latin script alone "Segoe UI Variable" on Windows 11 (the reader knows the
version; Windows 10 lacks the font); for every other "Segoe UI". Three WinRT calls give the
language, its `Language.Script` and that font; like those the reader makes already they need no
`unsafe` of ours, only one more feature of the `windows` crate. WinUI itself tests the locale's list
of scripts; that the two agree for every language is not verified. The specification names the call
for the language after WinUI's source, since Windows has more than one such list.

"Segoe UI" has no Chinese letters: WinUI leaves them to Windows' fallback, and so does each toolkit
in its own way. gpui draws through DirectWrite, which falls back by itself; iced's text engine has
its own list for Windows; egui asks the system since 0.38.0, where the application uses eframe, and
one without it adds the provider by one call, which the connector's README will say. So nothing is
added to the model. The Windows run draws Chinese text in each toolkit (C5); one that fails there is
an error of its connector.

The reader states the family WinUI uses. Whether a toolkit finds the font under that name is a
matter of the toolkit: the font answers to one name in Windows' older font list and to another in
the newer. The Windows run gives the name each one needs (C5), and a connector whose toolkit needs
another name, or the file itself, hands it that, as it does today for Apple's "SF Pro". The
builder's own constant stays "Segoe UI", which both Windows versions have; only the reader upgrades
it.

For the size of the running text only the reader changes: the builder still follows a size it is
given. So an application that wants the old 12 px takes the settings the reader found
(`system_overrides()`), sets the size of `ui_font` in a copy and hands the copy back
(`with_system_overrides`). A fresh one would lose the user's accent and the rest. The sizes of
captions, menus, tooltips and the title bar follow WinUI's as their rows say. The scroll bar's Win32
width and handle length are likewise no longer laid over WinUI's (V5, V6).

Enlarged text follows WinUI's measured formula instead of a plain multiplication (V11): at 150 % a
68 px heading becomes 71 px, not 102.

### C4 — The live desktop: derive, do not freeze

A corrected constant is of no use where the reader overwrites it or where the user has another
colour scheme. So each correction that a platform derives from a colour the reader already reads
is derived the same way:

- **KDE** (R1, R3–R9): title bar from `[Colors:Header]`, disabled colours from each set and
  `[ColorEffects:Disabled]`, caret from the view's text, tabs, borders, grooves and hover fills from
  their sets. Under a scheme other than Breeze these show Breeze's greys today. The same holds for
  the rows that no reader row names (D11, B2, B3, B9, D39); the switch's outline needs one more
  colour read, the Button set's `DecorationHover` (D39). One new file is read and watched, `kwinrc`,
  for the border size that decides the tool bar's colour (R9).
- **GNOME**: the link, the visited link and both selection tints follow the accent, and the
  sidebar's selection and the spinner no longer do (3.6, 3.10); the title always takes the interface
  font in bold, since nothing on GNOME follows `titlebar-font` (4.1); the accent falls back to its
  setting where the portal gives none (4.3). The setting gives a name, whose colour comes from
  libadwaita's source.
- **Windows**: the overlay setting of scroll bars is read (V8), by a safe call beside the ones the
  reader makes.

Not taken: GNOME's snapping of a free accent to nine named ones (4.2). It changes nothing on
GNOME; on another desktop it would replace the user's colour.

### C5 — What has no source: measure once, then state nothing

| option | for | against |
|---|---|---|
| a. Keep today's number | nothing moves | it is nobody's value, which is how this began |
| b. Take the nearest thing (Firefox's tooltip colour, a list row for a menu) | looks plausible | a guess with a citation is still a guess |
| **c. Measure it; what a run does not give is left unstated** | the project's own rule | more runs |

**c.** "State nothing" has an exact meaning, because the connectors treat the two cases
differently:

- **The platform draws none** (a table's stripes on GNOME, Windows and iOS; a list's frame; a
  button's shadow on Windows): the builder states "none". Left unstated, the toolkit would draw
  its own stripes.
- **No source gives the value** (an alert's icon on iOS): the builder leaves it out, and the
  toolkit's own holds. A greatest size the platform does not have is left out too: the model has no
  other way to say "no limit". A least size it does not have is stated as 0.

This replaces "leave unstated" and "keep" in the fact files' NO SOURCE rows wherever they differ.

None of the runs is needed for 0.8.3: KDE is read from its sources and drawn on this machine. They
are made for 0.8.4 and 0.8.5, before the values they touch are built. The tools exist and get new
specimens, but two are not on this branch: the WinUI host (`tools/winui-host` and its job in
`os-probe.yml`) and `tools/gnome-host` are on the parked branch `v0.8.0-tools-hosts-m1b`. They are
brought over, not written again, and the WinUI host is built with the newest stable WinUI (C2).

| run | gives |
|---|---|
| `tools/os-probe`, macOS | the tooltip's window (colour, padding, greatest width), an open menu, an alert's layout, a disabled pop-up button and text field, the resting overlay scroll handle, the default link look, a tool bar below a title bar; the shadows of button, pop-up button, selected segment, menu and popover (C11); the controls under six accents, under bold text, button shapes, differentiate without colour and reduced transparency; small and mini controls; the text area's padding; macOS 27 |
| `tools/ios-host` | an open menu, a field with the focus, `UIProgressView`, a split view, a touched link, the large spinner, two list sections, a pressed and a selected bar button, a pressed checked button under two more accents (iOS 30); iOS 26 and 27, each also with Increase Contrast on (C8, C14) |
| `tools/winui-host` | the dark menu's fill; the shadows of menu, dialog and tooltip in both schemes, shape and colour (C11, Windows D17); whether a text box shows a focus ring; the line height of the code font (D2); the controls with reduced transparency |
| `tools/os-probe`, Windows | the font name each of the three toolkits finds, and Chinese text in each (C3); the title bar with the accent option on |
| this machine, offscreen | GNOME's dark hovered link and greatest tooltip width (GTK 4.24.2 and libadwaita 1.10.0 are installed) |

The probe code stays inside the grant for read-only AppKit calls in `tools/os-probe`. The KDE
title bar is read from KWin's source and checked by one window capture on the desktop, which is
announced first. GitHub has the machines (looked up 2026-12-14): its `xcode-27` image is out of
preview, runs macOS 27.0.1 and holds the simulators of iOS 27.0 to 27.2; `macos-26` holds those of
iOS 26.2 to 26.5. Four questions seem to need a Mac or a PC in use (does a change of the accent
reach a running application, and does the iced showcase follow it; are the system's icons sharp at
150 and 200 %; is the gpui showcase's extra redraw on a Retina display still needed). They are
tried in CI all the same: a script changes the setting while the program runs, and the icon's size
in pixels is compared with the size asked for.

A run is repeated until it gives the value or shows why it cannot. What cannot be had at all is
left unstated and becomes `[unknown]` in the backlog, with the evidence (C7); the maintainer is
told before the release. It is then not a known error but something unknown.

Where the model requires a number and no source has one (the spinner's ring on KDE, macOS and iOS,
Material's warning and success colours, its monospace family and the gap between a check box and
its label, a few sizes), the type stays, since Cargo hands each of these releases to every user of 0.8.2 as
compatible. The widget gets a new field beside the number that says which of its numbers the
theme states, as every part and every text style has already (`stated`); the colour roles get the
same.

Where the mark is not set, the connector draws the toolkit's own, where the toolkit has one. The
number itself is then a default the specification names, the same under every preset (a colour once
for light and once for dark). It is not made up: it is the number of one platform that does state
it, and its documentation names that platform and says that this one states none. If no platform
states a number at all, the runs above measure it on one. It is not 0 and not transparent:
applications space a check box from its label by `checkbox.label_gap` and colour text with the
warning colour themselves, and after a patch release the two would touch and the text be gone.
(Optional fields such as `layout.section_gap` need none of this: they are left out, as above.) Nor
is it today's number of each preset, because that is how it came to look like the platform's own.

A number somebody else states must not be lost by this. So a number that differs from the named
default counts as stated whatever the mark says: only a palette, a patch, a transform or the
application's own code can have put it there. The mark is needed for one case alone, a stated value
that equals the default; presets, palettes and patches (a theme file is one) set it with the number.
An application written for 0.8.2 that sets exactly the default cannot be told from one that sets
nothing; the CHANGELOG names this case. Tests: a palette, a patch, a transform, and a field changed
after `resolve`. A method gives the answer, mark and comparison in one, and the connectors use it;
an application that wants only the platform's numbers asks it too.

0.8.3 builds the mark and uses it in `kde-breeze`. The other builders set it for every number they
state today, so nothing changes under them until their own release takes the unsourced ones out.

*As built* (the KDE specification §2.1, `native-theme/src/required.rs`): the mark is one set on the resolved theme, not
a field per widget, and names the values a preset leaves unstated: `RequiredValue` (the spinner's stroke width and least
diameter, the text on each of the four status colours) and `ResolvedTheme::states`, which answers `false` only where
the value is in that set and equals the crate's named default (`RequiredValue::DEFAULT_*`, libadwaita 1.10.0's); a
palette, a patch or a theme file that sets the value makes it stated, also at the default. kde-breeze states none of
the six.

### C6 — Additions to the model, no change of a type

The three releases add fields and parts to the model; they remove none and change no type. That is enough:
the model's structures are open to new fields (`#[non_exhaustive]`), so an application that
compiles with 0.8.2 compiles with each of them. `check_release.sh` only warns of a break today; for a
patch release it has to fail. What is added for the values:

| addition | for |
|---|---|
| the dot in a slider's handle | Windows X10 |
| the button row of a dialog, with its own fill | Windows X2 |
| the area behind a pop-up button's arrow | macOS 112 |
| the ring under a spinner's arc, and what a spinner is: an arc, spokes, or a turning icon | GNOME 3.10; macOS 19; iOS 103; KDE D21 |
| the grip of a splitter | macOS 77, Windows U28 |
| which of a widget's plain numbers are stated | C5 |

The errors of §1.4 add more, such as the lines of a tab bar. Another is the part a focus ring goes
round. Breeze rings a check box's indicator alone, which the indicator's own `focus` says already;
libadwaita and WinUI ring the indicator and its label together, with a radius and margins of that
ring's own (backlog 5784, 5875), and for that the model needs a part for the whole control. A
release adds only the fields its platforms need. But once it is out a field cannot be changed any
more, so before one is added for KDE, the fact files of the other platforms are asked whether it
can hold their values too.

**No longer a rule (the maintainer, 2026-12-31):** before 1.0.0 no release owes the one before it compatibility. 0.8.3
was built under the three limits below; from 0.8.4 on a public type is changed where that is the better model, and the
CHANGELOG marks it **breaking**.

Three limits keep it compatible: a public constructor keeps its parameters, so new fields are set
by methods of their own; the closed types (`ShadowLayer`, `Stroke`, `Paint` and the like) get no
new field or variant; and theme files written for 0.8.2 still load. Core and connectors have to be
updated together, because 0.8.2's gpui connector stops at a value it does not know (C10): the
connectors of each release ask for that release's core, and the CHANGELOG says to update both.

The other way, to change the types now and call the release 0.9.0, would be cleaner in a few
places (an optional number instead of a number and a mark), but then no user of 0.8 gets the
corrections without asking.

*As built* (the heads checked): `check_release.sh` fails a patch version on a break that `semver-checks` or
`scripts/check_api_compat.py` reports. Two type changes made during 0.8.3 were undone on 2026-12-23: the gpui
connector's `TabLook::padding_left` and `padding_right` are 0.8.2's `Pixels` again, the stated value beside them
(`e9396e112`), and the iced connector's `at_least` keeps 0.8.2's `iced::Size`, the new form being `at_least_axes`
(`160ef127f`); egui-widgets' `Spinner` is still 0.8.2's struct with no fields. One break stays, which this decision
did not foresee: the gpui connector requires GPUI Kit 1.0.0, marked **breaking** in the CHANGELOG (an application on
GPUI Kit 0.13 stays on 0.8.2), a move the maintainer put into 0.8.3 on 2026-12-14
(`archive/todo_v0.8.3_gpui-kit-1.0.0-rationale.md` §0). Whether both checks pass on the merged tree is the close-out's
reading of what a release cannot take back; it was not run for this note.

### C7 — What stops this from happening again

Four mechanical checks, one per cause (§0). Checks 1 to 3 are built in 0.8.3 and take one preset at
a time, from the release on that corrects it, so nobody goes through a builder twice. Check 4
compares corrected presets with each other, so it comes in 0.8.4, when there is more than one.

1. **A list of values the release check reads**, `docs/value-findings.toml`. An entry names its
   fact row, the preset, the scheme, the part with its state and kind, the context where it is not
   the usual one (contrast, an inactive window, a reader's test data), the final value and the
   source. This list *is* the specification's table of final values, so nothing is written twice.
   Each release builds its presets' entries first.
   - *Nobody marks an entry as done.* A test resolves the preset as an application does and
     compares; the entry is open until the two agree. A few values only Windows itself can give
     (C3, V8): there the entry names its own test, and the check prints how many do. The final
     value may also be "none" or "unstated" (C5), and it may stand outside a widget (the layout, the
     typography, a duration).
   - *No row is forgotten:* for the presets of the release the check counts the wrong rows of the
     fact files, the new ones included, the CHOICE rows C2 settles and the NO SOURCE rows C5
     settles, and finds each on the list.
   - *No release with an open entry of its own*, and there is no way past it: no acceptance, no
     exception. An entry's class names its release until 0.8.5 is out (`[error 0.8.4]`), and the
     check stops a version while an entry of that version, of an earlier one or of none is open.
     An entry whose release became a later one than at the last release, or than in the fact files'
     first sorting, is printed with the request to release, so that it cannot happen unseen. From
     0.8.5 on no entry may name a later release. One script makes this check, for the values and for the classes below. Today
     nothing would force it: `publish_release.sh` and the gate in `publish.yml` look at the stamps
     and at CI, not at the release check. So all three run the script: the full release check,
     `publish_release.sh` before the tag, and the gate. While the work goes on, CI, `--quick` and
     `--commit` read only the form of the two files and print how many entries are open; otherwise
     every run would be red for weeks.
   - *After the release* the list stays as it is. Its entries then guard the values that were wrong
     once, with nothing to clean up. A difference found later goes into this file, not into
     `docs/todo.md`; the entries there that list values move here. Where a platform changes a value
     later, its entry gets the new value together with the new source.
   - *A right value nobody draws is an error too.* Where a connector does not draw a corrected
     value, `docs/todo.md` gets an entry that names the connector.
   - *The errors that are not values* stay in `docs/todo.md`. Those that stand only in the other two
     places come into it first: 71 errors and 19 measurements from the limits, and each exception
     that is an error names its entry or gets one. So do the 13 rows outside the backlog that are
     only perhaps the toolkit's doing (12 exceptions, one limit; C13). Otherwise the check would not
     see them. Every open entry there carries its class from now on: `[error]`, `[measure]`,
     `[toolkit]` (with what stopped the attempt), `[unknown]` (with the run that failed) or
     `[wish]`. An `[error]`, a `[measure]` or an entry without a class stops its release.
   - *An entry does not vanish.* It leaves `docs/todo.md` in one of three ways, written with it in
     `docs/archive/todo_closed.md`: *fixed*, with the name of a test that exists or, where only an
     eye can judge, the two pictures, committed, or where a text was wrong, the commit that
     corrected it; *moved*, with its entry in `docs/value-findings.toml`; or *no longer true*, with
     the code or the commit that shows it. The script compares `docs/todo.md` with the last
     release's and fails for an entry that is gone and has none of the three. From
     `docs/value-findings.toml` none may go.
   - *A new label is no way out.* The script prints every entry that became `[toolkit]`, `[unknown]`
     or `[wish]` or was closed as *no longer true* since the last release, and the request to
     release shows that list to the maintainer.
2. **`(uncited)` is refused.** A citation names a source, or says `no platform source` with a
   reason. The second may stand only beside a value left unstated, beside "none", or beside one made
   by a rule of C2, never beside a number stated as the platform's. Each release's CHANGELOG entry states
   how many of its presets' values say the second (C9), and the check compares the two numbers, since C9's untrue sentence
   was one nobody compared. This rewrites the 661 citations that say `(uncited)` today; the fact
   files give the source or its absence for each.
3. **A shared default needs a citation where it is used.** In a widget's function, each property
   that takes a shared default (a colour role, the layout's radius or line) carries a comment that
   names the part's property and its source. Writing the missing ones, about 300, is also how each
   is checked: the builder of a platform opens the source for each. Values that pass through a
   helper function count too.
4. **A property one preset leaves out and another states needs a reason.** The check compares the
   presets' snapshots. Today some 80 of about 300 properties of widget parts are left out by one
   preset or more, over 300 cases in all, some 25 to 75 per preset (two counts by different rules
   agree that far); the corrections settle a part of them. One reason may stand for a whole part
   ("Material has no status bar"). A few values outside the parts, such as the caret's blink, are
   compared too.

Weighed for each, and not taken:

- *For 1, a list closed by hand.* Somebody then has to say that a value is fixed, and that is the
  kind of statement that failed here.
- *For 1, taking agreed entries out after a release.* A shorter file, but a script to write that
  changes the repository after the tag, and the guard is gone.
- *For 1, only a rule that the maintainer is told.* 0.8.0's report did name two values, out
  of several dozen.
- *For 4, one reading instead of a check.* The fact files are that reading; the next widget or
  preset would have none.
- *For 4, a reason for every property no preset states.* Most are things no platform has.
- *For all, a file beside each preset with every stated property, its value and its source* (about
  630 to 780 per scheme). It would also catch a changed value whose comment was not changed. It
  means some 4,000 entries to write and keep beside the comments that say the same, and the
  snapshots already show a changed value in review.

### C8 — Contrast themes

Windows' contrast themes and GNOME's high contrast are in 0.8.4 (Windows D33–D35, GNOME
1.37): for a user who needs them, a missing outline is worse than a wrong grey, and both tables
are complete.

Apple's Increase Contrast is in it too. It was measured on macOS 14, 15 and 26 (run 40348854007,
`increase-contrast-on/`; on macOS 15, 85 of the readings of AppKit's named colours differ from the
normal ones, light and dark counted apart, the separator's among them) and for iOS 18.6's colours
(run 45230061151), but nobody has turned the readings into rows. That is done beside the work on
0.8.3, macOS's for 0.8.4 and iOS's for 0.8.5; it needs no new run. The presets C14 adds get the level from their own runs, made with the
setting and without it. The macOS reader reports the setting already (`Contrast::Increased`), but
the macOS and iOS presets know only the normal contrast, so their own constants do not follow. This
adds the level to them, which changes nothing public (C6). It is not among the 277 rows. It is an
error all the same, because the readings exist, so the difference is known.

Adding the level alone would do harm: the reader files the user's colours under the normal contrast
whatever the setting, and the preset asks for exactly the level it resolves. Every Mac user with
Increase Contrast would lose the accent, the selection and the label colours of their system. So the
reader files them under the level they were read at, and a preset that finds nothing there takes
from the normal entry what the user chose, the accent and the selection, and nothing else: the
normal label and line colours would undo the level. A reader test with the setting on and an accent
of the user's own proves it. On iOS the contrast is read with the other settings C14 names.

### C9 — The untrue sentence

0.8.0's release page and its CHANGELOG entry say that each value is cited; the CHANGELOG says it of
the values per state. A note in 0.8.3's entry corrects it; the sentence on the GitHub page was
corrected on 2026-12-14. Each release's own text says how many values of the presets it corrects
have no platform source, and which presets are not corrected yet.

*As built* (the heads checked): 0.8.3's CHANGELOG entry has the count, "0 values of kde-breeze … are cited in its
builder as `no platform source`", which `scripts/check_known_errors.py` compares with the counted one; the note that
corrects 0.8.0's sentence and the presets not corrected yet (C1) are not in it, for the close-out.

### C10 — The connectors must accept what the presets now say

The review found that some correct values would break a connector as it stands:

- **A missing value can cost the whole gpui theme.** Its theme is built only if every value it
  asks for is there: the stripe's fill, the window's and the status bar's line. Several widgets
  ask in the same way for a least width, a tooltip's greatest width or an icon size. Each such
  read gets the toolkit's own value as its way out. Material's monospace family, which C5 leaves
  unstated, is one of them.
- **A gradient is refused** by gpui and iced, and C2 states some for macOS (macOS 35). Each draws
  it, or goes round it (C13).
- **A line on one edge only** (KDE's status bar, GNOME's side pane, the accent under a focused field
  on Windows, the dark field of macOS 12-15) cannot be given to a toolkit that draws one line round
  a part; gpui and iced report an error for it. The preset states what the platform draws. A
  connector that can draw a single edge draws it. Where the toolkit's own widget cannot, our widget
  or a thin box laid on that edge does (C13). A focused field never loses its accent.
- **The look of a window in the background** (KDE B17, D41, GNOME 3.14) reaches the screen only
  where the connector passes that state on; egui does so for the title bar's fill alone, gpui in
  part. The specification checks it per row.
- **A stated shadow stops gpui's tooltip** (C11): its mapping has no form for one and reports an
  error. It already builds a list of layers of its own, so it takes the preset's instead.

So that none is forgotten, one test per connector maps every preset in every scheme, contrast and
window state, and every reader's test data, and fails on the first value the connector refuses.

A correct value that a connector does not draw corrects nothing for the user, so each of them is
followed to the screen in all three connectors.

### C11 — Shadows: stated for every platform and drawn by every connector

The geometry of the shadows is stated by the sources of GNOME and Material, and by KDE's in its own
measure (GNOME 3.9, 3.13, 3.19, 3.21; Material C10; KDE B20, D31). For Windows one flyout was
fitted, in the light scheme, and not exactly; for macOS the pixels beside a button were read, not
a shape.

| option | for | against |
|---|---|---|
| a. State the known ones and leave the others | less to measure | Windows and macOS stay wrong for good |
| **b. Measure Windows' and macOS's in C5's runs, state all, draw all** | right everywhere; macOS 12-15's buttons lose the line the platform does not draw (macOS 43) | new drawing in three connectors |
| c. Approximate the last two without a measurement | no run | invented values |

**b,** in the order of C1: 0.8.3 teaches the three connectors to draw what KDE states, 0.8.4 measures
and states the others. The model's shadow is that of CSS: a blur of 10 is a Gaussian with a sigma of 5. A measured
shadow is fitted with as few such layers as it takes, drawn over the recording's background and
compared with it, until no pixel differs by more than one step of 255. A shadow that layers of this
kind cannot reach is an error like any other: the model gets an addition that can describe it,
beside the shadows (C6), or it is shown not to be possible.

What the connectors draw today, and what they have to learn:

| connector | draws a stated shadow on | to be added |
|---|---|---|
| egui | window, dialog, menu, popover, tooltip, card, expander (one layer, but all on the expander) | further layers and inner ones; handles of slider and switch, button, combo box |
| iced | menu, the segmented control's track, expander (one layer, no spread) | the same, and window, dialog, popover, tooltip, card |
| gpui | nothing | all; its toolkit draws lists of layers, inner ones too |

Each connector draws all layers, its own drawing beside the toolkit's where the toolkit has one
layer or no spread. 0.8.0's rule that such a toolkit takes the first layer alone is dropped. *As built* (0.8.3, KDE's
shadows): each connector draws them by a drawing of its own: gpui as a mesh, as the fit of its own layers missed by
more than one step (`92e2db51a`); egui as a mesh (its lane's E10); iced as a nine-slice of cells computed per physical
pixel (`42904aac0`). Three things it must get right:

- *The blur means something else in each toolkit:* gpui takes it as the Gaussian's sigma, egui draws
  a straight ramp, iced a smooth step. Each connector converts, and its picture is compared with the
  model's definition by the same measure, one step of 255. Where one layer of the toolkit's cannot
  reach that, several of them or a drawing of our own do (C13).
- *No outer shadow shows through the part.* Many fills are translucent (libadwaita's buttons,
  Windows' card), and gpui and egui paint the whole shape under them. There the connector cuts the
  box out of the shadow.
- *A layer without blur has a sharp edge.* It is the box itself, moved by the offset and grown by
  the spread, with the box cut out as above. With a spread of 1 and no offset that is a ring of 1
  px; with an offset of 1 px down and no spread it is the one line under Breeze's buttons (KDE B20,
  D31).

**KDE:** its menu and tooltip are Qt Widgets' (C2, rule 2), so they take the shadow of Breeze's own
helper; the popover, card and dialog take Kirigami's. Both were read (kde-more.md). Breeze's blur is
CSS's. Kirigami's is another curve, whose width also depends on the element's size, so no list of layers
meets it at every size. Each of its shadows is one layer, fitted at one size; the difference there (at most 1.6
steps of 255) and at other sizes is stated.

**Lines outside a box.** libadwaita and macOS 26 draw some outlines just outside a part's box
(GNOME 1.37, 3.9, 3.13, 3.21, macOS 105). A shadow layer with a spread of 1 and no blur *is* that line,
and it is how libadwaita's own source writes it. The model also has a stroke that lies outside
(`StrokeAlign::Outside`), which `windows-11` states and keeps. GNOME's second, inner line (3.13) is the same as an inner layer. So every size
stays as the platform has it, and the line lies where the platform draws it.

### C12 — KDE's segmented control

The preset takes Breeze's tab bar in its place (KDE D8, U22, U84). But KDE has a control of its
own, `SegmentedButton` of kirigami-addons. Neither Qt Widgets nor Kirigami has one, so C2's third
rule allows this source, and a real control beats a stand-in. Keeping the tab bar would save the
work, but the two differ under the pointer, and a difference we know of is an error. So the widget
follows `SegmentedButton` whole. The fact file holds only part of it, read at version 1.10.0: the
QML file is read once more, at the newest version, before the specification. In 1.16.2 the segments
overlap by 1 px, so that they share one line, and the highlighted one lies on top; in 1.10.0 they
stood apart. Its colours are derived from the user's scheme, as C4 does.

### C13 — Errors whose cause lies in a toolkit

Many errors are drawn by the toolkit's own widget and not by our code. Three ways:

| option | for | against |
|---|---|---|
| a. Ask upstream and wait | no code of ours | the error stays for an unknown time |
| **b. Go round it in our connector: a setting, a layer of our own, or a widget of our own** | fixed now | code to keep; a widget of our own is checked at each upgrade |
| c. A changed copy of the toolkit | everything is possible | applications would have to use the copy, and each upgrade is a merge |

**b,** by the smallest means that gives the right picture: a setting before a layer, a layer before
a widget. The connectors do this already for gpui's check box, switch, slider and tab bar. More
widgets of our own will be needed: gpui's menu and segmented control, iced's tab bar and sidebar
are the large ones known today. An upstream request is written beside each where the toolkit
should change, and sent only with the maintainer's word.

When is an error the toolkit's doing? Only where its cause lies *below* the widget (how the toolkit
shapes text, rounds to pixels, renders, or talks to the window system), or where the fix needs
something this project forbids (new `unsafe`, a changed copy of the toolkit). The work it takes is
no reason. And it counts only after somebody has tried and written down what stopped it. Nobody has
for the 15 rows of §1.4 that stand in this class, so until their trial each is an open `[error]` of
its release.
One candidate already matters: gpui draws bold Adwaita Sans at normal weight on Linux, so GNOME's
bold button labels (GNOME 3.1) would not show in gpui.

A widget the showcases do not show counts as an error as well, since nobody has seen whether it is
drawn rightly.

One needs more than work: on Windows the native title bar stays in the system's mode when an
application shows a theme of the other one. gpui offers no call for it. A way round it needs one
new `unsafe` call to Windows' window manager, which the maintainer has allowed (§6); it is looked
first whether a crate offers it as a safe call.

### C14 — What has to be measured or read first

The entries that nobody could judge by reading are measured or read at their source, with the runs
of C5, before the release they belong to is built: an entry then becomes an error, and is
fixed, or is closed. The large errors need facts too: the check marks, the durations of animations,
a dialog's place, the half-checked mark, a search match and the submenu's arrow, on every platform.

macOS 27 (0.8.4), iOS 26 and iOS 27 (0.8.5) belong here; both 27s are out since the autumn. A Mac with macOS 27 gets
the look of macOS 26 today, and applications on iOS 26 and 27 that of iOS 13 to 18. One can call
each a new platform and so a wish; but the user sees a wrong look, so they are treated as errors.

Their values are read by the probes, on the machines C5 names. macOS 27 gets a preset of its own: a
trial run on its preview already showed other widths, heights and disabled colours. So does iOS 26.
iOS 27 gets one only if a value differs from iOS 26's; if none does, the preset covers both and says
so. The detection has to choose them: for macOS that is one more row, but on iOS it answers `ios-13`
whatever the version, so there it has to read the version first. That is a safe call to Apple's own
library, for which the crate has no dependency on iOS yet; it must not hang on a feature an
application can leave off.

**On iOS and Android the user's settings are read too** (0.8.5), every one the model's context holds and the
platform has: light or dark, contrast, reduced motion and the size of text, and on iOS also bold
text, button shapes, differentiate without colour and reduced transparency. `detect` gives a preset
there, but `Theme::from_system_or_default` then shows a light theme at the normal size whatever the
user chose. One can call a reader for a new platform a wish; but these are settings the model holds
already and fills wrongly, so it is an error. Colours need no reader there: iOS lets the user choose
none, and Material's from the wallpaper are a wish. The same holds for iOS's own icons, which
`detect` promises and nothing loads. Both are done by safe calls. The specification of 0.8.5 found some for
every read, on iOS through the comparison of two trait collections and on Android through `jni` 0.22;
they were read, not run. If a run shows that one does not work, the maintainer is asked with the
`unsafe` call named. Each read is run before it counts as
built: in the iOS simulator job, which has switches for these settings, and on an Android emulator
if CI can run one; a read that can be run nowhere is `[unknown]` (C5).

## 3. What a change touches

| touched | how it is kept right |
|---|---|
| builders and readers, their tests | tests that state an old value are changed with the value, its source named; a test that fails otherwise is a finding |
| golden snapshots of every preset and reader fixture | made again per platform; the difference is compared with the fact file's rows, and a changed property no row names is a fault |
| connectors | no value is written there. A connector that reads another role than the part's own (a track from the muted text, a menu from the popover) is corrected to read the part; the ones that demand a value learn to do without it (C10) |
| connector contract tables, Widget Info, `docs/showcase-exceptions.toml` (138 entries: 79 groups of differences, 59 widgets not shown) | follow the values; an exception the corrected values end is removed. A value left out makes the three showcases differ, each in its toolkit's own look, so each value the platform has is stated, and what is left gets its reason. The 90 exceptions that are errors end with their causes |
| `docs/platform-facts.md` | the cells the fact files list as wrong; iOS has no column, and gets its values by citation, not a new column |
| screenshots and stamps | one full asset run at the end of each release |

## 4. Order, cost and risk

Each release has its own specification and plan:

| release | holds | specification | plan |
|---|---|---|---|
| 0.8.3 | KDE | [spec](archive/todo_v0.8.3_kde-spec.md) | [plan](archive/todo_v0.8.3_kde-plan.md) |
| 0.8.4 | GNOME, Windows, macOS; showcases, documents, scripts | [spec](todo_v0.8.4_desktops-spec.md) | [plan](todo_v0.8.4_desktops-plan.md) |
| 0.8.5 | iOS and Android | [spec](todo_v0.8.5_phones-spec.md) | [plan](todo_v0.8.5_phones-plan.md) |

**The result that could refute this comes first: KDE's values through all three connectors.** Breeze
can be drawn on this machine, so the corrected preset is set beside Breeze's own pixels, with the
values that need nothing new. If the showcases then do not look nearer to Breeze, the fault is in
the connectors or the model, and it is found before the larger work and before five more presets
are changed. The comparison lists every difference that is left and the entry that explains it: a
difference no entry explains is what this step is meant to find.

**0.8.3** runs in four lanes side by side, since they touch different crates: the core (model,
preset, reader), gpui, egui and iced. Each lane has one builder in a working tree of its own; the
four share the two build slots this machine allows, as a builder mostly reads and writes. The core
lane corrects the values and adds what KDE needs to the model; the connector lanes start at once
with the errors that need no new value and no new field, and take each addition as soon as it is
there. The runs for the next releases are made on GitHub's machines meanwhile, as they need no
builder here. *As built:* the four lanes ran with more working trees beside them: second trees of the three connector
lanes, trees for the values, the checks, the lanes' merge and the documents, and later writers' trees of their own
(the ledger; the second trees and those of the values and the checks were removed, merged, on 2026-12-22).

**0.8.4** starts with GNOME: its translucent colours are the hardest for the toolkits that take only
opaque ones, and libadwaita can be drawn here too. Windows and macOS follow, each in files of its own,
then the errors only in showcases, documents and scripts.

**0.8.5** has the new iOS presets, the settings read on both systems and the corrections of `ios-13`
and `material-3`, which moves to Compose (C2).

Errors with one cause or in one widget are fixed together and tested and reviewed once. A button of
our own for gpui, for one, ends several entries at once.

**Tests:** while a fix is made, only the tests of its crate that the change reaches. The quick check
runs once per batch of fixes, the commit check when lanes are merged, the full check once, at the end
of a release.

The list of values is made from the fact files by a script, not written again. A specification
describes what has more than one way to be built: new fields, new widgets, shadows, readers. An error
whose entry already says what is wrong and where needs no more text than that entry. The
maintainer approves each plan. The specifications and plans of 0.8.4 and 0.8.5 hold what is settled
now; what waits for a run says which run, and both are looked through once more when their release is
about to be built. The new specimens in the probes are no product code and can be built now.

**Every platform's part ends with pictures:** the three showcases under that preset before and
after, compared with what the rows promise. A layout nobody looked at is the most likely way for
these releases to go wrong.

**Cost: one to two weeks of building for all three, as a rough estimate,** from what this project
has measured and not from guessed sizes added up: 0.8.0, a new model with three connectors, took
nine days with about a thousand commits; 0.8.2's move to egui 0.38 took six hours from its approved
plan to its last fix. A check costs little beside that: 3 to 20 minutes for a batch. The split adds
two close-outs. 0.8.3 is the largest of the three, as most of the connectors' errors show under KDE,
and gpui's lane, with a third of all errors, decides its length. 0.8.5 is the least certain. The
first comparison with Breeze gives the first real figure. *As built:* the first comparison was made on the first
day, 2026-12-15 (76 minutes, done at 13:19, the ledger). 0.8.3 alone was built from 2026-12-15 at 11:22 and was still
in rounds on 2026-12-26 at the heads checked, eleven days later, most of what the estimate gave all three releases.
Meanwhile kde-more.md's highest row went from K138, at the build's first commit (`5259ef7af`), to K1163 on the core's
head.

**If it takes longer, the date moves, not the list.** The order puts what users see most first.

**Risks.**

- *Applications look different after a patch release.* Cargo gives each one to every user of 0.8. That
  is the purpose, and it must not come as a surprise: each CHANGELOG entry opens with the changes
  that move layouts, which are KDE's check boxes (20 to 16 px) in 0.8.3, Windows' text (12 to 14) and
  floating scroll bars in 0.8.4, and Material's body text (14 to 16) and iOS's control heights (44 to
  34) in 0.8.5. 0.8.4's says how an application keeps the old text size on Windows (C3). Each also
  names the numbers no platform states, which become the same default under every preset (C5).
- *A correction in one part spoils another that shared its value* (KDE's border, GNOME's muted
  text, Windows' disabled fill). The fact files name these; parts get their own value before the
  shared one changes, and the snapshot comparison shows the rest.
- *A thin bar is hard to grab* (Material's 4 px scroll bar). The drawn width follows the source; a
  toolkit's pointer area is checked in the showcase and kept as wide as today.
- *Something from outside forces a release before* (an advisory, a toolkit's patch that breaks the
  released version). The finished parts therefore join the release branch (`v0.8.3-rc1`, then
  `v0.8.4-rc1` and `v0.8.5-rc1`), and `main` stays at the last release: the one fix can then be
  released from `main` without half of this work. Only the maintainer can decide such a release; it
  takes the next number, and the work after it the following ones.
- *A shared change made for KDE spoils another preset.* The connectors and the model are shared, and
  the other presets are corrected later. So 0.8.3 compares the snapshots and the pictures of all
  seven presets: what changes under another one has to be nearer to its source or is undone.
- *New toolkit versions appear meanwhile.* They wait until the release in work is out, unless one
  fixes one of its errors.
- *So many changes hide a new error.* Every part ends with its pictures and the snapshot
  comparison, and the audit before the asset run reads the whole difference once more.

## 5. What is in none of the three

No known error that our code can correct:

| left out | why |
|---|---|
| the entries sorted as wishes (41 of the backlog, 30 exceptions, 22 limits) | nothing that ships is wrong or unseen without them; layout helpers that paint nothing are among them |
| a KDE style other than Breeze: Union (issue #4), Oxygen, Fusion | a look of its own, for which we have no preset and claim none; `kde-breeze` says in its name which it is. Union waits until KDE makes Union its default and a style exists that does not look like Breeze, as the reporter was told |
| macOS 12 and 13, iOS 13 to 17, where they may differ from the versions measured | none of the runs so far had such a machine or simulator, so no difference is known. Whether one can be had is looked up with the runs of C5: where one can, it is measured, and what differs is an error of its release; only where none can is it left out, as `[unknown]` with what was tried |
| what a toolkit draws and our code was shown, by a trial, unable to change (C13) | not ours to fix; the list, with what was tried, is given to the maintainer before the release, and the README names each |

## 6. Approval

The maintainer approved the decisions C1 to C14 and the correction of 0.8.0's release page on
2026-12-13, and in the same message the one new `unsafe` call of C13 (Windows' dark or light title
bar), nothing beyond it. The split into three releases is the maintainer's word of 2026-12-14. Code
for a release starts after its plan is approved.

## 7. What the checks of 2026-12-14 changed

No decision was turned round. What was wrong, missing or contradictory:

| where | was | is |
|---|---|---|
| C2, C12 | nothing said which version of a source counts; KDE's segmented control was read at an old one | the newest stable version; the sources that were behind compared, one value differs |
| C14, C5 | iOS 27 was not named; whether machines exist was open | iOS 27 is in; GitHub has macOS 27 and the simulators of iOS 26 and 27 |
| C5 | four questions were given up untried | they are tried in CI |
| C5 | numbers no platform states would have become 0 or transparent, so controls would touch and text vanish in applications; an application's own number could be lost behind the new mark | they get a named default; a number that differs from it counts as stated |
| C5 | two measuring tools are not on this branch | they are brought over from the parked one |
| C7 | nothing forced the release check to run before a release; the errors of the limits were on no list it reads; a closed entry could vanish unseen; rows without a source were not counted | one script in all three places; they come onto the list; a vanished entry stops the release; they are counted |
| C7 | a script that takes entries out after a release | the list stays |
| C8 | the new contrast level would have cost Mac users their own colours | the reader and the preset are changed with it; macOS 27 and the new iOS presets get the level too |
| C10 | gradients and Material's monospace family were missing from what a connector refuses | named, and a test for all presets |
| C11 | the line under Breeze's buttons would have vanished; at most four layers, else told to the maintainer | the rule is corrected; as many layers as it takes |
| §4 | step 1 needed what steps 2 and 3 build; finished parts in `main` would have blocked an urgent fix | KDE's part builds what it needs; the parts join the release branch |

The second check that day:

| where | was | is |
|---|---|---|
| §1.4 | fifteen errors stood among the wishes, the fixed entries and the toolkit's doing | 249 errors instead of 236 (two of the fifteen are exceptions, which are not added); the 15 rows left as the toolkit's doing are errors until somebody has tried, and they are on the list the release check reads |
| C2 | Material's rows still said "keep" for ten old values; splitter, tab bars, caret and a few more had two possible values | each has one |
| C2 | disabled sliders and switches on iOS would have been faded twice, GNOME's flat buttons too much under high contrast | one fade; 0.75 there |
| C3 | the font rule was WinUI's for Japanese and Korean only, and the way back to 12 px lost the user's accent | WinUI's rule whole, Chinese letters by each toolkit's own fallback, checked in the Windows run; the way back keeps the settings |
| C5 | where the default of an unsourced number comes from | one named platform that states it |
| C7 | a corrected text had no way to be closed; three checks came only at the end, so each builder would have been gone through twice | by its commit; per preset, with its part |
| C14 | light or dark was not read on iOS and Android | it is |
| §4 | the first comparison waited for the largest work | it comes first, with the values that need nothing new |
| §4 | two builders at most, the connectors one after the other; ten weeks | four lanes side by side; one to two weeks, after what earlier releases really took |

After the second check the maintainer split the release (C1). C5 to C9, C11, C14, §4 and §5 follow
it: what was "the release" is now each error's own one. The decisions about the values did not
change.
