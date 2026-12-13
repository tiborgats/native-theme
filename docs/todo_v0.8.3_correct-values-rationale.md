# v0.8.3 (correct preset values): rationale

Status: written 2026-12-13 against `main` at `41ce9e823`, from six fact files made that day by
opening the platforms' own sources (§1.1). Reviewed that day in two parts (`doc-review`: the
facts, the decisions) and then checked as a whole (`design`), the findings applied. Checked
again against the code at the maintainer's request: the shadows came into the release (C11) and
C7 became simpler. Not yet approved. No specification, plan or code exists.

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

## 2. Decisions

### C1 — One release for all six platforms

| option | for | against |
|---|---|---|
| **a. One release, 0.8.3, with every platform's corrections** | no release ships a known wrong value unannounced (what is left is in §5 and guarded by C7); one asset run, one set of release checks | the first correction reaches users some days later |
| b. Call it 0.9.0 | applications get the changed layouts only when they ask for them | every user of 0.8 keeps the wrong values; these are corrections, not new behaviour |
| c. One release per platform | KDE's fixes are out first | five releases that each ship known wrong values of the others, and the costly close-out five times |
| d. Withdraw (yank) 0.8.0 to 0.8.2 as well | nobody new takes the wrong values | 0.7.2, the version before, has the same values but for a few, so nothing correct is left to fall back to until 0.8.3 is out; after that Cargo picks 0.8.3 by itself |

**a.** c repeats the very mistake, five times. The work is still built platform by platform, which
also gives a safe cut if it runs over (§4).

### C2 — Which source decides where two sources disagree

1. **The platform's own control, as it is drawn or measured, beats a page about it**, because an
   application is seen beside the platform's own windows, not beside the page. So the
   Windows line height is 1.3301, what WinUI draws at every size measured, not the published 14/20
   (Windows D2: this document overrules the fact file, which prefers the page); the four
   text-scale steps follow it. The macOS line is 16 pt (macOS 53, 54).
2. **One generation and one toolkit per preset.** `windows-11` is WinUI 3, `ios-13` is UIKit,
   `material-3` is the `v0_192` token set, `adwaita` is libadwaita, `kde-breeze` is Breeze as Qt
   Widgets draws it and, where Widgets has no such control, Kirigami.
3. **Another source only where that toolkit has no such control or states nothing:** WebKit for
   iOS's check box and radio button, the Windows Community Toolkit for the segmented control, the
   splitter and the card, Compose for Material's body text, scroll bar, link and text selection,
   Qt Quick for the KDE tooltip's greatest width (U43) and Kirigami for the link (D10, D11: Qt
   Widgets has link text inside a label, not a link control with states).
4. **The user's setting beats the preset** where the platform's own controls follow that setting.
5. A toolkit that is not the platform's (Firefox) is no source (C5).
6. **A control the platform does not have** (Material's expander) is composed from one named
   control of the same platform, whole: Material's is a full-width list row, so its hover fill,
   its height 56 and its arrow 24 are all the row's (Material 29, 30, 89, 90). Its citation says
   so. Where no such control fits (iOS's tooltip), nothing is stated.

Every CHOICE row is settled by these rules; where they leave a row open, the fact file's "better"
reading is taken. These rows depart from one or the other:

| row | taken | why |
|---|---|---|
| Windows D2 | 1.3301 (the file: 1.43) | rule 1 |
| Windows D14 | a least handle length of 24, as drawn (the file: 30) | rule 1; its width is stated as drawn too |
| macOS 69, 70 | measured, not Firefox's | rule 5, C5 |
| macOS 111 | measured: the tool bar's own height below a title bar. 52 counts the title bar in, 38 has no record | C5 |
| macOS 29 | the colour AppKit gives, against rule 1 | the drawn one changes with the user's wallpaper, and the reader reads the same colour |
| iOS 36, the fill in 112 | the opaque colour, against rule 1 | iOS blurs what lies behind; without a blur the translucent colour lets text show through |
| GNOME 4.2 | the user's accent as given | rule 4, C4 |

Some rows name two numbers. Taken: iOS 2 the fade of 0.5 over the enabled colours; iOS 74 a line
of 1/3; iOS 85 a gap of 3; iOS 86 a box of 16; macOS 49 a radius of 17, the circle that fits,
since the toolkits draw circles; macOS 60 the highlight inset by 10 and the label 8 inside it;
macOS 97 a height of 24; Windows D27 a margin of 24, the one for a window wider than 640 px.

GNOME 3.23 needs no new field, as its row fears: a button has one disabled fade, 0.5, for all its
kinds, so the flat button, where it is not checked, states its disabled label and icon at 0.6 of
their colour's alpha, which together is the source's 0.3. The tool bar's button has no fade; its
disabled colour is the text at 0.3, or at 0.5 where it is checked.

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

**b.** The family is the message font's, so Japanese or Korean Windows keeps its own, with one
exception, WinUI's own rule: "Segoe UI" becomes "Segoe UI Variable" on Windows 11 (the reader
knows the version; Windows 10 lacks the font) where the default language is written in the Latin
script alone. Two WinRT calls give that, the default language and its `Language.Script`; like
those the reader makes already they need no `unsafe` of ours, only one more feature of the
`windows` crate. WinUI itself tests the locale's list of scripts; that the two agree for every
language is not verified, and where they do not, the family is one of two that both exist. Without
the upgrade every text has other letter shapes than the windows beside it.

The name is taken only if all three toolkits find the font under it. That is not known yet: the
font answers to one name in Windows' older font list and to another in the newer, and egui would
fall back to its own built-in font, not to Segoe UI. The Windows run settles it (C5); a toolkit
that does not find it makes the family stay "Segoe UI" for all. The size changes in every case.
The builder's own constant stays "Segoe UI", which both Windows versions have; only the reader
upgrades it.

Only the reader changes: the builder still follows a font size it is given. So an application that
wants the old 12 px hands it over as `ui_font` and `menu_font`
(`Theme::with_system_overrides`). The sizes of captions, menus, tooltips and the title bar follow
WinUI's as their rows say. The scroll bar's Win32 width and handle length are likewise no longer
laid over WinUI's (V5, V6).

Enlarged text follows WinUI's measured formula instead of a plain multiplication (V11): at 150 % a
68 px heading becomes 71 px, not 102.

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

**c.** "State nothing" has an exact meaning, because the connectors treat the two cases
differently:

- **The platform draws none** (a table's stripes on GNOME, Windows and iOS; a list's frame; a
  button's shadow on Windows): the builder states "none". Left unstated, the toolkit would draw
  its own stripes.
- **No source gives the value** (an alert's icon on iOS): the builder leaves it out, and the
  toolkit's own holds. A least or greatest size the platform does not have is left out too: the
  model has no other way to say "no limit".

This replaces "leave unstated" and "keep" in the fact files' NO SOURCE rows wherever they differ.

Four runs, all with tools the repository has, before the values they touch are built:

| run | gives |
|---|---|
| `tools/os-probe`, macOS | the tooltip's window (colour, padding, greatest width), an open menu, an alert's layout, a disabled pop-up button and text field, the resting overlay scroll handle, the default link look, a tool bar below a title bar |
| `tools/ios-host` | an open menu, a field with the focus, `UIProgressView`, a split view, a touched link, the large spinner, two list sections |
| `tools/os-probe`, Windows | the font name each of the three toolkits finds (C3); the dark menu's fill and its shadow (the colour for Windows D17; its shape is kept for 0.8.4); the title bar with the accent option on |
| this machine, offscreen | GNOME's dark hovered link and greatest tooltip width (GTK 4.24.2 and libadwaita 1.10.0 are installed) |

The probe code stays inside the grant for read-only AppKit calls in `tools/os-probe`. The KDE
title bar is read from KWin's source and checked by one window capture on the desktop, which is
announced first. Each run gets two attempts; a value that neither gives is left unstated, becomes
an entry of the findings list (C7) and is named to the maintainer before the release. This
document accepts none of them in advance, since nobody knows yet which they will be.

Where the model requires a number and no source has one (the spinner's ring on KDE, macOS and iOS,
Material's warning and success colours, its monospace family and the gap between a check box and
its label, a few sizes), 0.8.3 keeps the value and its citation says `no platform source`, with
the reason. Making such fields optional would change their type, and Cargo hands 0.8.3 to every
user of 0.8.2 as compatible: that waits for 0.9.0.

### C6 — No public type changes

0.8.3 changes values and adds rules. No field is removed or changes its type, for the reason just
given. `check_release.sh` only warns of such a break today; for a patch release it has to fail. A
row that needs a new part of the model is not in this release (§5).

### C7 — What stops this from happening again

Four mechanical checks, one per cause (§0):

1. **A list of values the release check reads**, `docs/value-findings.toml`. An entry names its
   fact row, the preset, the scheme, the part with its state and kind, the context where it is not
   the usual one (contrast, an inactive window, a reader's test data), the final value and the
   source. For 0.8.3 this list *is* the specification's table of final values, so nothing is
   written twice, and it is built first.
   - *Nobody marks an entry as done.* A test resolves the preset as an application does and
     compares; the entry is open until the two agree. A few values only Windows itself can give
     (C3, V8): there the entry names its own test, and the check prints how many do.
   - *No row is forgotten:* the check counts the wrong rows per preset against §1.2; the CHOICE
     rows C2 settles are on the list too.
   - *The release check fails while an entry is open*; the quick check, which runs after every
     task, only reads the file's form. The only other way past it is the maintainer's acceptance,
     written into the entry with its date and for one version: what §5 leaves is accepted for
     0.8.3, so 0.8.4's own check fails on it until it is fixed or accepted again.
   - *After a release* the script itself removes the entries that agree, as the snapshots hold
     their values from then on; nobody deletes one by hand. A difference found later goes into this
     file, not into `docs/todo.md`; the entries there that list values move here.
2. **`(uncited)` is refused.** A citation names a source, or says `no platform source` with a
   reason. 0.8.3's CHANGELOG entry states how many say the second (C9), and the check compares the
   two numbers, since C9's untrue sentence was one nobody compared. This rewrites the 661
   citations that say `(uncited)` today; the fact files give the source or its absence for each.
3. **A shared default needs a citation where it is used.** In a widget's function, each property
   that takes a shared default (a colour role, the layout's radius or line) carries a comment that
   names the part's property and its source. Writing the missing ones, about 300, is also how each
   is checked: the builder of a platform opens the source for each. Values that pass through a
   helper function count too.
4. **A property one preset leaves out and another states needs a reason.** The check compares the
   presets' snapshots. Today one preset or more leaves out 73 of the 268 properties of widget
   parts, 316 cases in all, 25 to 69 per preset; the corrections settle a part of them. One reason
   may stand for a whole part ("Material has no status bar"). A few values outside the parts, such
   as the caret's blink, are compared too.

Weighed for each, and not taken:

- *For 1, a list closed by hand.* Somebody then has to say that a value is fixed, and that is the
  kind of statement that failed here.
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

Windows' contrast themes and GNOME's high contrast are in the release (Windows D33–D35, GNOME
1.37): for a user who needs them, a missing outline is worse than a wrong grey, and both tables
are complete.

Apple's Increase Contrast is in it too. It was measured on macOS 14, 15 and 26 (run 40348854007,
`increase-contrast-on/`; on macOS 15, 85 of the readings of AppKit's named colours differ from the
normal ones, light and dark counted apart, the separator's among them) and for iOS 18.6's colours
(run 45230061151), but nobody has turned the readings into rows. That is the first task after
approval; it needs no new run. The reader reports the setting already (`Contrast::Increased`) and
brings the colours it reads live, but the macOS and iOS presets know only the normal contrast, so
their own constants do not follow. This adds the level to them, which changes nothing public (C6).
It is not among the 277 rows and not in the estimate (§4).

The other way was to leave Apple's to 0.8.4, since its rows do not exist yet. But the readings do,
so the difference is known, and a known difference is what this release is about. It is the first
to go if time runs out (§4).

### C9 — The untrue sentence

0.8.0's release page and its CHANGELOG entry say that each value is cited; the CHANGELOG says it
of the values per state. A note in 0.8.3's entry corrects it; the sentence on the GitHub page is
corrected when this document is approved. 0.8.3's own text says how many values have no platform
source.

### C10 — The connectors must accept what the presets now say

The review found that some correct values would break a connector as it stands:

- **A missing value can cost the whole gpui theme.** Its theme is built only if every value it
  asks for is there: the stripe's fill, the window's and the status bar's line. Several widgets
  ask in the same way for a least width, a tooltip's greatest width or an icon size. Each such
  read gets the toolkit's own value as its way out.
- **A line on one edge only** (KDE's status bar, GNOME's side pane, the accent under a focused
  field on Windows, the dark field of macOS 12-15) cannot be given to a toolkit that draws one
  line round a part. The preset states what the platform draws. A connector that can draw a single
  edge draws it; one that cannot keeps the frame it draws today, and the difference is listed in
  `docs/showcase-exceptions.toml`. A focused field never loses its accent.
- **The look of a window in the background** (KDE B17, D41, GNOME 3.14) reaches the screen only
  where the connector passes that state on; a search finds that in egui, and in gpui in part. The
  specification checks it per row.
- **A stated shadow stops gpui's tooltip** (C11): its mapping has no form for one and reports an
  error. It already builds a list of layers of its own, so it takes the preset's instead.

This is part of 0.8.3: a correct value that stops a connector corrects nothing. A value a connector
merely does not draw yet harms nothing, but the user sees no correction; §5 names those.

### C11 — Shadows: state the known ones now

The geometry of the shadows is stated by the sources of GNOME and Material, and by KDE's in its own
measure (GNOME 3.9, 3.13, 3.19, 3.21; Material C10; KDE B20, D31). For Windows one flyout was
fitted, in the light scheme, and not exactly; for macOS the pixels beside a button were read, not
a shape.

| option | for | against |
|---|---|---|
| a. Leave all shadows to 0.8.4 | one subject less; the three showcases are changed once | known values stay wrong or unstated, though their source is open on the table |
| **b. State the three platforms' known ones now, Windows' and macOS's when measured** | the presets say what is known; the rule for toolkits that can draw less exists | the showcases differ in how much of a shadow they draw |
| c. State all five, the last two by approximation | complete | two invented geometries |

**b.** It is the same rule as for a line on one edge (C10): the preset states what the platform
draws, and 0.8.0's specification says what a toolkit with one shadow layer does: it takes the
first outer one. What reaches the screen in 0.8.3 is what the connectors read today, and no more:

| connector | draws a stated shadow on |
|---|---|
| egui | window, dialog, menu, popover, tooltip, card, expander |
| iced | menu, the segmented control's track, expander |
| gpui | the tooltip (made to accept it here, C10); elsewhere the kit draws its own |

The shadows of slider and switch handles, buttons and combo boxes, and every inner shadow, are
drawn by none. Drawing them is the same work as for Windows and macOS, so it is done once, in
0.8.4, and §5 says so.

**KDE** needs one look at the source before the specification. Its menu and tooltip are Qt
Widgets' (C2, rule 2), so they take the shadow of Breeze's own helper, which the fact file names
but does not quote; the popover, card and dialog take Kirigami's. Kirigami's `size` need not be a
blur radius: its shader is read, and a blur is stated only if the shader falls off as one. If not,
those shadows join Windows' in §5 and are named to the maintainer. The push button's and the combo
box's (no blur) are stated in either case.

**Lines outside a box.** libadwaita and macOS 26 draw some outlines just outside a part's box
(GNOME 3.9, 3.13, 3.21, macOS 105). In the model a line never leaves the box, so the box is stated
as drawn, line included, as Windows U24 does for its slider's handle: GNOME's slider handle is 22,
not 20, and a card, popover or dialog simply has its line. Two cannot grow: a window ends at its
own edge, and macOS 26's text field would no longer be as high as the button beside it. There the
line takes the outermost pixel inside (§5). GNOME's second, inner line (3.13) is an inner shadow.

## 3. What a change touches

| touched | how it is kept right |
|---|---|
| builders and readers, their tests | tests that state an old value are changed with the value, its source named; a test that fails otherwise is a finding |
| golden snapshots of every preset and reader fixture | made again per platform; the difference is compared with the fact file's rows, and a changed property no row names is a fault |
| connectors | no value is written there. A connector that reads another role than the part's own (a track from the muted text, a menu from the popover) is corrected to read the part; the ones that demand a value learn to do without it (C10) |
| connector contract tables, Widget Info, `docs/showcase-exceptions.toml` (79 entries) | follow the values; an exception the corrected values end is removed. A value left out makes the three showcases differ, each in its toolkit's own look, so new exceptions are added, each with its reason |
| `docs/platform-facts.md` | the cells the fact files list as wrong; iOS has no column, and gets its values by citation, not a new column |
| screenshots and stamps | one full asset run at the end |

## 4. Order, cost and risk

**The result that could refute this comes first: KDE, through all three connectors.** Breeze can
be drawn on this machine, so the corrected preset is set beside Breeze's own pixels. If the
showcases then do not look nearer to Breeze, the fault is in the connectors or the model, and it
is found before five more presets are changed. GNOME is second: its translucent colours are the
hardest for the toolkits that take only opaque ones, and libadwaita can be drawn here too.

1. The measuring runs (C5) and the rows for Increase Contrast (C8), beside the KDE slice.
2. The findings list and its check (C7, 1), then KDE and its comparison with Breeze.
3. GNOME and Windows, then macOS, iOS and Material, at most two builds at a time, each platform in
   files of its own.
4. The other checks of C7, documents, one asset run.

**Every platform's part ends with pictures:** the three showcases under that preset before and
after, compared with what the rows promise. A layout nobody looked at is the most likely way for
this release to go wrong.

**Cost:** an estimate, not a measurement: six to eight working days, two of them for the
connectors (C10) and the checks (C7). The KDE slice gives the first real figure, and the plan is
corrected by it. Increase Contrast (C8) is not in it, because its rows do not exist yet, and the
shadows (C11) came in after it was made: a few constants in three presets and gpui's tooltip.
Nothing is built twice.

**If it runs over:** Increase Contrast is left out first. If the KDE part shows that the whole
would take much longer, the finished platforms are released. In both cases what is left out goes
on the findings list, and the release waits for the maintainer to accept it by name.

**Risks.**

- *Applications look different after a patch release.* Cargo gives 0.8.3 to every user of 0.8.
  That is the purpose, and it must not come as a surprise: the CHANGELOG opens with the changes
  that move layouts, which are Windows' text (12 to 14 px) and floating scroll bars, Material's
  body text (14 to 16), iOS's control heights (44 to 34) and KDE's check boxes (20 to 16), and
  says how an application keeps the old text size on Windows (C3).
- *A correction in one part spoils another that shared its value* (KDE's border, GNOME's muted
  text, Windows' disabled fill). The fact files name these; parts get their own value before the
  shared one changes, and the snapshot comparison shows the rest.
- *A thin bar is hard to grab* (Material's 4 px scroll bar). The drawn width follows the source; a
  toolkit's pointer area is checked in the showcase and kept as wide as today.

## 5. What 0.8.3 does not correct

This list is the disclosure §0 was missing. Approving this document accepts it for 0.8.3, and each
row goes on the findings list (C7). Of the 277 wrong rows:

- **2 stay whole:** the accent dot in Windows' slider handle (Windows X10) and the blue square
  behind the arrow of macOS's pop-up button (macOS 112).
- **5 are corrected in part:** GNOME 3.10 (the spinner gets its colour without the faint ring),
  GNOME 3.13 and the same outline in high contrast, GNOME 1.37 (the window's line lies one pixel
  further in, its inner line is not drawn), macOS 105 (the field's line lies inside its box), and
  macOS 25 (the combo box gets a shadow, but the toolkit's own).
- **3 are right in the preset, but their shadow is not drawn yet by any connector:** GNOME 3.9 and
  3.19 (the handles of slider and switch) and KDE D31 (the combo box). KDE B20, GNOME 3.21 and
  Material C10 are drawn where C11's table says.

What the measuring runs (C5) or KDE's shader (C11) do not give is not on this list and is named
before the release.

| left out | why | when |
|---|---|---|
| the shape of Windows' and macOS's shadows (macOS 25, 26) | not measured well enough to state (C11). Where a platform casts none, 0.8.3 says so; where it casts one, the toolkit's own is drawn | 0.8.4, after a measurement |
| drawing the shadows of handles, buttons and combo boxes, the inner shadows, and gpui's and iced's remaining ones | new drawing in three connectors, done once for all platforms (C11) | 0.8.4 |
| the line round macOS 12-15's push and pop-up buttons (macOS 43), which the platform does not draw | it stands in for their shadow, without which a white button vanishes on white | 0.8.4, with that shadow |
| parts the model lacks: the accent dot in Windows' slider handle (Windows X10), the second area of its dialog (Windows X2), the grip of macOS's splitter, the blue square behind the arrow of macOS's pop-up button (macOS 112), the faint ring under GNOME's spinner (GNOME 3.10) | new parts and new drawing in three connectors | 0.8.4 |
| Material as Compose 1.5.0 draws it (stable since 2026-11-18) | another look, not a correction. Each value taken from Compose here is already the new look's | a release of its own |
| KDE's own segmented control | it replaces the whole widget's look | with the next change of that widget |
| macOS 12 and 13; iOS 13 to 17 | no machine or simulator for them in the runs | when there is a source |
| a required field with no platform source | needs a changed type (C5) | 0.9.0 |

## 6. Approval

Approval covers the decisions C1 to C11, the list in §5 and the correction of 0.8.0's release
page. The specification, with each row's final value, and the plan follow; code starts after the
plan is approved.
