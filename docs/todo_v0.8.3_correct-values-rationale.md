# v0.8.3 (correct preset values): rationale

Status: written 2026-12-13 against `main` at `41ce9e823`, from six fact files made that day by
opening the platforms' own sources (§1.1). Not yet reviewed, not yet approved. No specification,
plan or code exists.

The values themselves are in the fact files, not here: every row has the value today, the value
the source gives, the source's line and the visible effect. This document says what went wrong,
which rule settles the rows that are not plain, what the release holds and what it does not.

| file | holds |
|---|---|
| [kde.md](todo_v0.8.3_correct-values-facts/kde.md) | `kde-breeze` and its reader |
| [gnome.md](todo_v0.8.3_correct-values-facts/gnome.md) | `adwaita` and its reader |
| [windows.md](todo_v0.8.3_correct-values-facts/windows.md) | `windows-11` and its reader, the contrast themes |
| [material.md](todo_v0.8.3_correct-values-facts/material.md) | `material-3` |
| [macos.md](todo_v0.8.3_correct-values-facts/macos.md) | `macos-monterey`, `macos-tahoe` and their reader |
| [ios.md](todo_v0.8.3_correct-values-facts/ios.md) | `ios-13` |

A row is named by its file and number: KDE D17, GNOME 3.6, Windows X11, macOS 100, iOS 41.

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

Three causes, and each needs its own remedy:

1. **A backlog line counted as settling a wrong value.** Nothing in the release check looks at it.
2. **`(uncited)` was an accepted kind of citation.** `scripts/check_preset_citations.py` counts
   it and passes.
3. **Values taken from a shared default carry no comment at all**, so no count shows them. Many of
   the 83 rows that were on no list (§1.2) are of this kind:
   a list got the window's border, a progress track the secondary text's colour.

## 1. What was read and measured

### 1.1 The readings

Each file opened the upstream source at a named version, or the evidence in `docs/evidence/` and
on the parked branches. New measurements: Breeze 6.8.4 offscreen (KDE M1, M2); fits of corner
radii, the caret's blink and the tooltip's delay from recordings that had never been read (macOS).
A sample of the rows was checked again at the source by the author of this document: 11 of
Material, 11 of GNOME, 8 of Windows, 8 of KDE, and all held. The macOS and iOS rows were not
sampled.

### 1.2 The result

Rows whose verdict is WRONG, a row that stands in two tables counted once (Material's third table
gives its verdict in words: 10 of its 11 rows are counted):

| preset | wrong | of these, neither in the backlog nor marked `(uncited)` |
|---|---|---|
| `kde-breeze` | 58 | 20 |
| `adwaita` | 67 | 24 |
| `windows-11` | 38 | 11 |
| `material-3` | 27 | 10 |
| `macos-monterey`, `macos-tahoe` | 43 | 10 |
| `ios-13` | 45 | 8 |
| all | 278 | 83 |

"Wrong" holds two cases: the preset states a value the source contradicts, or it states none where
the source has one, so the toolkit draws its own. A row may cover several single values (both
schemes, several states).

What a user sees most, per platform:

- **KDE:** progress and slider grooves are a mid grey instead of a faint one (D17, B1); check boxes
  and radio buttons are 20 px instead of 16 (U35); on a live desktop the caret is blue instead of
  the text's colour (R4) and disabled text is as strong as secondary text (R3); the title bar takes
  the wrong colour set (D33, R1).
- **GNOME:** the selected sidebar row is blue instead of grey (3.6) and a selected list row solid
  blue instead of a pale tint (1.6); button labels are not bold (3.1); dark menus and dialogs have
  the window's colour (3.2, 3.3); the empty check box is filled (1.16).
- **Windows:** text is 12 px where Windows 11's own controls draw 14 (V1); scroll bars never hide
  (D16); a focused field has a frame instead of an underline (D22); the accent button does not
  answer the pointer (X11).
- **Material:** lists have a frame (10); links are not underlined (21); the scroll bar is 12 px
  and always there (14, 17).
- **macOS:** the progress track is the secondary text's grey (100, 101); selected rows are neither
  rounded nor inset (110); the pop-up button lacks its blue arrow (112).
- **iOS:** the selected segment and selected rows are blue instead of white and grey (41, 6);
  disabled controls are dimmed twice (1, 2).

### 1.3 What the readings do not prove

- No connector was built or drawn with a new value. "Visible effect" is read from the values.
- A cited value that nobody disputed was not read again as a rule, so errors may be left among the
  values that do carry a citation. A count over the six builders finds 526 uses of a shared default
  in their functions, 324 of them without a comment in the six lines above (a rough count, by
  text). C7 covers these 324; it does not cover a wrong citation.
- macOS 12 and 13 have no machine in CI, and every iOS number is from iOS 18.6.

## 2. Decisions

### C1 — One release for all six platforms

| option | for | against |
|---|---|---|
| **a. One release, 0.8.3, with every platform's corrections** | no further release ships a value known to be wrong; one asset run, one set of release checks | the first correction reaches users some days later |
| b. One release per platform | KDE's fixes are out first | five releases that each ship known wrong values of the others, and the costly close-out five times |

**a.** b repeats the very mistake, five times. The work is still built platform by platform.

### C2 — Which source decides where two sources disagree

1. **The platform's own control, as it is drawn or measured, beats a page about it.** So the
   Windows line height is 1.3301, what WinUI draws at every size measured, not the published 14/20
   (Windows D2: this document overrules the fact file, which prefers the page); the four
   text-scale steps follow it. The macOS line is 16 pt (macOS 53, 54).
2. **One generation and one toolkit per preset.** `windows-11` is WinUI 3, `ios-13` is UIKit,
   `material-3` is the `v0_192` token set, `adwaita` is libadwaita, `kde-breeze` is Breeze as Qt
   Widgets draws it and, where Widgets has no such control, Kirigami.
3. **Another source only where that toolkit has no such control or states nothing:** WebKit for
   iOS's check box and radio button, the Windows Community Toolkit for the segmented control, the
   splitter and the card, Compose for Material's scroll bar, link and text selection.
4. **The user's setting beats the preset** where the platform's own controls follow that setting.
5. A toolkit that is not the platform's (Firefox) is no source (C5).

Every CHOICE row is settled by these rules. Where the fact file names the better reading, that
reading is taken, except the two rows this document changes: Windows D2 (above) and macOS 69, 70
(C5). The ones that change the look most:

| row | taken | why |
|---|---|---|
| GNOME 1.6 | selected rows: the accent at 25 %, text unchanged | what every libadwaita list draws; the solid colour is a compatibility name no widget reads |
| Windows V1–V4 | 14 px and Segoe UI Variable | C3 |
| Windows X2 | the dialog's panel is #ffffff / #2b2b2b | the model has one panel fill; this is the larger of the dialog's two areas (§5) |
| Material 1 | body text 16 px, line height 1.5; the parts that draw 14 state 14 | the only default Google states |
| Material 9 | the default border is `outline-variant`; fields, selects and the segmented control state `outline` | the role of a container's border |
| macOS 43 | the line round push and pop-up buttons stays until the shadow's shape is stated | without either, a white button vanishes on white |
| iOS 106, 107 | controls as high as UIKit draws them (34), UIKit's field edge | 44 is the size of the touch target, which the application lays out; it was used as the drawn height |
| KDE D10, D11 | a disabled and a pressed link as Kirigami's `LinkButton` | the preset's link is that control already |

### C3 — Windows: the reader stops replacing WinUI's text size

The reader lays the message font of the Win32 settings, Segoe UI 12 px, over the preset. WinUI 3
does not read it: its controls draw 14 px, and every other size of the preset (32 px buttons, 40 px
rows) is made for 14.

| option | for | against |
|---|---|---|
| a. Keep the Win32 font | Win32 dialogs use it; nothing changes for applications | text 2 px too small in every control, against the preset's own source |
| **b. WinUI's 14 px; the family from the system** | the look of Windows 11's own applications | every text on Windows grows by a sixth, so layouts change |

**b.** The family is the message font's, so Japanese or Korean Windows keeps its own, except that
"Segoe UI" becomes "Segoe UI Variable" where that font is installed (Windows 11). Two things
depend on a test first (C5): under which name GPUI finds the font, and how to tell that it is
there. If GPUI does not find it, the family stays "Segoe UI" and the size still changes. The sizes
of captions, menus, tooltips and the title bar follow WinUI's as their rows say. The scroll bar's
Win32 width and handle length are likewise no longer laid over WinUI's (V5, V6).

Enlarged text follows WinUI's measured formula instead of a plain multiplication (V11): at 150 %
a 68 px heading becomes 71 px, not 102.

### C4 — The live desktop: derive, do not freeze

A corrected constant is of no use where the reader overwrites it or where the user has another
colour scheme. So each correction that a platform derives from a colour the reader already reads
is derived the same way:

- **KDE** (R1, R3–R9): title bar from `[Colors:Header]`, disabled colours from each set and
  `[ColorEffects:Disabled]`, caret from the view's text, tabs, borders, grooves and hover fills
  from their sets. Under a scheme other than Breeze these show Breeze's greys today. One new file
  is read and watched, `kwinrc`, for the border size that decides the tool bar's colour (R9).
- **GNOME**: the link, the visited link and both selection tints follow the accent; the title
  takes the interface font in bold (4.1); the accent falls back to its setting where the portal
  gives none (4.3).
- **Windows**: the overlay setting of scroll bars is read (V8), by a safe call beside the ones the
  reader makes.

Not taken: GNOME's snapping of a free accent to nine named ones (4.2). It changes nothing on
GNOME; on another desktop it would replace the user's colour.

### C5 — What has no source: measure once, then state nothing

| option | for | against |
|---|---|---|
| a. Keep today's number | nothing moves | it is nobody's value, which is how this began |
| b. Take the nearest thing (Firefox's tooltip colour, a list row for a menu) | looks plausible | a guess with a citation is still a guess |
| **c. Measure it; what a run does not give is left unstated** | the project's own rule | four measuring tasks |

**c.** Four runs, all with tools the repository has, before the values they touch are built:

| run | gives |
|---|---|
| `tools/os-probe`, macOS | the tooltip's window (colour, padding, greatest width), an open menu, an alert's layout, a disabled pop-up button and text field, the resting overlay scroll handle, the default link look |
| `tools/ios-host` | an open menu, a field with the focus, `UIProgressView`, a split view, a touched link, the large spinner, two list sections |
| `tools/os-probe`, Windows | which font name GPUI's call finds; the dark menu's fill and shadow; the title bar with the accent option on |
| this machine, offscreen | GNOME's dark hovered link and greatest tooltip width (GTK 4.24.2 and libadwaita 1.10.0 are installed) |

The probe code stays inside the grant for read-only AppKit calls in `tools/os-probe`. The KDE
title bar is read from KWin's source and checked by one window capture on the desktop, which is
announced first. Each run gets two attempts; a value that neither gives is left unstated, and is
named in the release report (C7).

Where the model requires a number and no source has one (the spinner's ring on KDE, macOS and iOS,
Material's warning and success colours, a few gaps and sizes), 0.8.3 keeps the number and its
citation says `no platform source`, with the reason. Making such fields optional would change
their type, and Cargo hands 0.8.3 to every user of 0.8.2 as compatible: that waits for 0.9.0.

### C6 — No public type changes

0.8.3 changes values and adds rules. No field is removed or changes its type, for the reason just
given; `cargo semver-checks` against 0.8.2 has to stay clean. A row that needs a new part of the
model is not in this release (§5).

### C7 — What stops this from happening again

Three mechanical checks, one per cause (§0), all in the quick gate:

1. **A list of findings the release check reads**, `docs/value-findings.toml`: preset, part, value
   today, the source's value, the source, the date. `check_release.sh` fails while an entry is
   open. An entry leaves the list by a fix, or by the maintainer's written acceptance with its
   date, for that version only. Differences are no longer written into `docs/todo.md`, and the
   entries there that list values move to this file or are closed by it.
2. **`(uncited)` is refused.** A citation names a source, or says `no platform source` with a
   reason. The release script prints the count and the list of the second kind before it asks for
   the go-ahead.
3. **A shared default needs a citation where it is used.** In a widget's function, each property
   that takes a shared default (a colour role, the layout's radius or line) carries a comment that
   names the part's property and its source. Writing those 324 comments is also how each is
   checked: the builder of a platform opens the source for each.

Considered and not taken: a file beside each preset with every stated property, its value and its
source (about 630 to 780 per scheme), compared with the snapshots. It would also catch a changed
value whose comment was not changed. It means some 4,000 entries to write and keep beside the
comments that say the same. The snapshots already show a changed value in review.

### C8 — Contrast themes

Windows' contrast themes and GNOME's high contrast are in the release (Windows D33–D35, GNOME
1.37): for a user who needs them, a missing outline is worse than a wrong grey, and both tables
are complete. Apple's Increase Contrast was not looked up and is named in §5.

### C9 — The untrue sentence

0.8.0's release page and its CHANGELOG entry say that each value is cited. The CHANGELOG is
corrected with a note in 0.8.3's entry; the sentence on the GitHub page is corrected when this
document is approved. 0.8.3's own text says how many values have no platform source.

## 3. What a change touches

| touched | how it is kept right |
|---|---|
| builders and readers, their tests | tests that state an old value are changed with the value, its source named; a test that fails otherwise is a finding |
| golden snapshots of every preset and reader fixture | made again per platform; the difference is compared with the fact file's rows, and a changed property no row names is a fault |
| connectors | no value is written there. A connector that reads another role than the part's own (a track from the muted text, a menu from the popover) is corrected to read the part |
| connector contract tables, Widget Info, `docs/showcase-exceptions.toml` (79 entries) | follow the values; an exception the corrected values end is removed |
| `docs/platform-facts.md` | the cells the fact files list as wrong; iOS has no column, and gets its values by citation, not a new column |
| screenshots and stamps | one full asset run at the end |

## 4. Order, cost and risk

**The result that could refute this comes first: KDE, through all three connectors.** Breeze can be
drawn on this machine, so the corrected preset is set beside Breeze's own pixels. If the showcases
then do not look nearer to Breeze, the fault is in the connectors or the model, and it is found
before five more presets are changed. GNOME is second: its translucent colours are the hardest for
the toolkits that take only opaque ones, and libadwaita can be drawn here too.

1. The measuring runs (C5) beside the KDE slice.
2. KDE, then its comparison with Breeze.
3. GNOME and Windows, then macOS, iOS and Material, at most two builds at a time, each platform in
   files of its own.
4. Checks of C7, documents, one asset run, the release report.

**Cost:** an estimate, not a measurement: four to six working days. The KDE slice gives the first
real figure, and the plan is corrected by it. Nothing is built twice.

**Risks.**

- *Applications look different after a patch release.* That is the purpose. Windows' text (C3) is
  the largest change and stands first in the CHANGELOG.
- *A correction in one part spoils another that shared its value* (KDE's border, GNOME's muted
  text, Windows' disabled fill). The fact files name these; parts get their own value before the
  shared one changes, and the snapshot comparison shows the rest.
- *A thin bar is hard to grab* (Material's 4 px scroll bar). The drawn width follows the source; a
  toolkit's pointer area is checked in the showcase and kept as wide as today.

## 5. What 0.8.3 does not correct

This list is the disclosure §0 was missing. Approving this document accepts it.

| left out | why | when |
|---|---|---|
| the shape of shadows (known for GNOME, Material and KDE, partly for Windows and macOS) | the toolkits' own shadows are drawn today, and each connector has to learn to draw a given one. Where a platform casts none, 0.8.3 says so | 0.8.4 |
| parts the model lacks: the accent dot in Windows' slider handle, the second area of its dialog, the grip of macOS's splitter, the list highlight of macOS if no rule can inset it | new parts and new drawing in three connectors | 0.8.4, with the shadows |
| GNOME's fainter fade of disabled flat buttons (3.23), if the model cannot say it by colour | one fade per button widget | 0.8.4 |
| Material as Compose 1.5.0 draws it (stable since 2026-11-18) | another look, not a correction. Each value taken from Compose here is already the new look's | a release of its own |
| KDE's own segmented control | it replaces the whole widget's look | with the next change of that widget |
| macOS under Increase Contrast; macOS 12 and 13; iOS other than 18.6 | not measured | when there is a source |
| a required field with no platform source | needs a changed type (C5) | 0.9.0 |

## 6. Approval

Approval covers the decisions C1 to C9, the list in §5 and the correction of 0.8.0's release page.
The specification, with each row's final value, and the plan follow; code starts after the plan is
approved.
