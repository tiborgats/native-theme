# macOS: what the measurements change in 0.8.4

Compared on 2026-12-31 with the release 0.8.3. A row R corrects the row or the sentence it names and beats it; a
row A answers a question of the [specification](../../todo_v0.8.4_desktops-spec.md) of 2026-12-14; a row O is open.
The section numbers (§) in these tables are that specification's as it stood then. What was left to
decide is decided in today's specification. The measured rows themselves: [macos-rows.md](macos-rows.md).

Written 2026-12-31 against release 0.8.3 (tag v0.8.3, 10dde1d9a). Nothing was built or run. Run E came after it: section 9,
and the states of O1, O2, O4, O9, O10 and of section 7.

Short names. M = `macos-monterey` (12 to 15, measured on 15.8), T = `macos-tahoe` (26, measured on 26.7). L / D = light / dark.
RT = Reduce Transparency, RM = Reduce Motion, IC = Increase Contrast, FKA = Full Keyboard Access. "FM n" = row n of the fact
file `macos.md`. "bn" = backlog entry n, "Ln" = limits entry n. Row ids: `MAC-n.m` in `rows.md`; `MAC-CTL`, `MAC-CTC`,
`F2D`, `EVENTS`, `F2F`, `F2I`, `MENUS`, `TEXT`, `TEXTC`, `MAC-RDS`, `RUNA`, `F2W` in the `f2-*-rows.md` files.
"October run" = os-probe run 40348854007 (2026-10-26) under `docs/evidence/os-probe/`.

All December rows are at scale 1 unless the row says 2x. The runners have RT and RM on by default, except where a pass turned them off.

## 1. REFUTED

| item | state | evidence (row id and value) | what the spec has to say instead |
|---|---|---|---|
| R1. §6 "`macos-tahoe`'s large radius is stated once: 17, or 16 with the continuous curve"; §1 row macOS 48 (popover and dialog take the window's radius) on T; FM 49 | REFUTED | T, light, as circles: window plain, expanded, tab group 16.5 to 17.0; compact 20.5 to 21.0; unified 26.5 to 27.25 (F2W-6.2, MAC-43.2). Alert 26.0 to 26.25 (F2D-4.4), sheet 26.25 to 26.75 (MAC-18.8), popover 20.5 to 21.0 (MAC-18.9), menu 12.0 to 12.75 (MENUS-1.3) | T needs its own corners for `window.frame`, `dialog.panel`, `popover.panel` and `menu.panel`. `corner_radius_lg` stays the plain window's. Which toolbar style the one window radius stands for has to be named. The D fits come out 1 to 2 larger because of the 1 px dark outline outside the body (MAC-43.2): state the L radius for both |
| R2. The focus ring's width. `platform-facts.md` §2.1.5 and both presets state 3; no FM row, no unit | REFUTED | 4 px, 3 outside and 1 inside, on every ringed control, 15 and 26, L and D (MAC-3.1, F2F-3.3). Offset -1 confirmed | `focus_ring.stroke.width` 4 in both presets (M1), drawn by K3. L91 (E1) then loses its macOS half: field and general ring are both 4 |
| R3. §5 "the status colours' text becomes white, if RM3 confirms it on a destructive button" (b1005) | REFUTED | A destructive button letters in red: #ff3b30 (15 L), #ff383c (26 L), #f01e14 (D, both). On 15 its bezel is Cancel's; 26 tints it, #fbc9ca / #c69495 (L) and #865657 / #4b1c1d (D), over white / black. It has no Return key (MAC-27.1) | The spec's own other branch: the four `foreground`s are unstated and hold the named default `StatusForeground`. The destructive button's label colour and 26's bezel are new facts; no unit holds them |
| R4. §2.2 `progress_bar.indeterminate_stripes` "run RM6" | REFUTED | No stripes. 15: one segment of 38 to 53 px slides from end to end and back, squeezed to 6 px at each end, about 1.33 s each way, period about 2.67 s. 26: the fill grows from one end and shrinks into the other, period about 1.90 s (MAC-49.1, MAC-CTL-9.5) | macOS leaves `indeterminate_stripes` unstated and states `indeterminate_period_ms` 2670 (M), 1900 (T). The model has no field for the motion's form: §2.1 needs one (two forms), or the limit is written down |
| R5. §2.2 `dialog.entrance_distance`, `entrance_transition` | REFUTED (the distance) | No slide on any. 15, 26 and 27: a fade and a scale about the sheet's own middle, from 0.900 over a peak of 1.01 to 1.02 to 1, the scale in 183 ms on a curve of its own, the fade linear in 133; out to 0.9, both linear in 260 (MAC-60.36 to 60.38, which beat MAC-28.2's fade in place and MAC-28.3's 0.84). The overshoot rules out every named curve. With RM on: one frame each way (MAC-28.1, 37.3) | `entrance_distance` unstated. `DialogEntranceStyle::ScaleFade` from 0.9 on all three, none under RM; `entrance_transition` the scale's curve, `entrance_fade_transition` the fade's, `exit_transition` the exit's |
| R6. §2.1 `spinner.timing`: "`Timing::Steps(n)` says that the wheel jumps from spoke to spoke" | REFUTED for macOS | A new drawing every 33.3 ms, repeating after 800 ms (MAC-33.4). By arithmetic that is about 24 drawings a turn for 8 fins (FM 19), so three per fin | Drop "jumps from spoke to spoke" for macOS. `spinner.period_ms` exists already and takes 800. Whether `spinner.timing` is still needed at all depends on the other platforms |
| R7. §2.2 `timings` cell: "macOS 32 has a first reading (8 and 17 ms, 300 ms after the last tip)" | REFUTED | The first tip was still on screen (MAC-5.2). A return after 100 or 300 ms keeps the tip; after 600 ms or more the full delay runs again, 1508 to 1575 ms. The tip lingers at least 1022 ms (15: gone at 1269; 26: still up at 1501) (EVENTS-1.3) | macOS has no short reshow delay. Strike "8 and 17 ms". The cut-off lies between 300 and 600 ms, on 26 between 475 and 500 (MAC-64.8), on 15 the same with the tip already going from about 325 on (MAC-65.32; run 53232084855, 2027-01-02) |
| R8. The presets' dialog width 320, height 140 to 600; FM 88 (NO SOURCE, unstate) | REFUTED (320) | An alert is 260 wide in every case, 262 with 26's suppression box; heights 176 to 378 (MAC-2.1, F2D-1). No greatest width was reached | Least width 260. 560, 140 and 600 keep no source: unstated |
| R9. FM 89: "20 as the guess" all round (M) | REFUTED (sides, bottom) | Top 20, sides 16, bottom 16; icon to message 20 (15) / 16 (26); message to informative 10; text to buttons 16. The same on 26 (F2D-2.3) | M and T: panel padding top 20, sides and bottom 16. `header_padding` and `footer_padding` come from the same row |
| R10. FM 90: button gap 12 | REFUTED | 8 side by side; stacked 6, and 16 before Cancel on 15 (F2D-2.4) | `dialog.button_gap` 8 in both presets. The stacked gap has no field |
| R11. FM 69, 70: "better Firefox's opaque #dddddd / the window's background" | REFUTED | RT off: 15 L #d9d9d9 at 0.90, D #292929 at 0.82; 26 L #e0e0e0 to #dadada at 0.90 to 0.91, ink #3f3f3f; 26 D #2b2b2b / #292929 at 0.82 to 0.86, ink #ededed (MAC-31.1) | State these fills. The opaque RT-on fill was not solved: OPEN |
| R12. FM 71: greatest tooltip width 300 | REFUTED | The text wraps at 247 pt or a little more (under one "a " advance more); panels 253 to 263 wide (MAC-42.1; supersedes MAC-31.2 "still open") | The greatest text width is about 247; `MaxSize` 300 goes. With R8 to R10 this answers b4421 |
| R13. FM 13: disabled field on M "leave unstated"; the stated D #2d2d2d80 | REFUTED | 15 L #ffffff80, D #ffffff06, text #999999a0 in L (MAC-CTL-4.1) | M states L #ffffff80 (stands), D #ffffff06. The edge halves too |
| R14. §2.2 `sidebar.width`; FM 116 | REFUTED (one width) | Least 140, no greatest, preferred fraction 0.15 of the window (MAC-RDS-5.3) | macOS has no fixed width; `sidebar.width` stays unstated unless the model gets a least width and a fraction (K6 decides) |
| R15. §2.2 `combo_box.list`: "a pop-up's list is a menu" | REFUTED for `NSComboBox` | True for `NSPopUpButton`: a menu as wide as the button, the selected row over it (MENUS-5.1). `NSComboBox` opens a list of its own: rows of 18, 5 visible, spacing 17 x 0 (MENUS-5.2); fill as a menu's; bottom radius 9.5 (15) / 11.5 (26) (MAC-40.1, 40.2) | Say which control the model's `combo_box` is on macOS (the presets' field values are the pop-up's). The editable box's list is a second set of values |
| R16. FM 111 (M height 38, CHOICE); the preset's `toolbar_bar_height` 38 | REFUTED as the default | 38 is the unified compact style alone. 15: plain 28, unified 52, expanded 56. 26: plain 32, unified 52 (66 with labels), compact 40, expanded 68 (F2W-1.1, 1.2, MAC-6.2, 43.3) | State the default (unified) bar: 52 with the title bar in it, both presets; 28 under a title bar (expanded, 15), 36 by arithmetic on 26 (68 less 32) |
| R17. §5 "Whether a machine with 12 or 13 (or 14) can be had is looked up with the runs" | REFUTED as a run | GitHub lists macOS 15, 26 and Xcode 27 only (MAC-15.1). The one way named is a VM on a Mac (MAC-15.2, 35.4) | "No runner has 12, 13 or 14. They stay `[unknown]`; the README says measured on 14 and 15" |
| R18. FM 81 `menu.icon_text_gap` 4: two sources disagree | REFUTED or confirmed, not decided | By ink MENUS-4.3 refutes 4 on 15 (7 to 9 less the side bearing). By frames MAC-46.1 has image x 14 to 31 and label x 35 on 15, image 16 to 30 and label 34 on 26: 4 on both (arithmetic on its frames) | Take the frames: the gap stays 4. `menu.icon` size is 16 on 15 and 14 on 26 (T states 16: wrong) |
| R19. L97 (F1): "the underline of text being composed" | REFUTED for macOS | AppKit draws no underline. It fills the text's box: #ffeda6 (L), #8e7a14 (15 D), #8e7a0f (26 D) (TEXT-3.1) | macOS has no composition underline. The background needs a field of its own, or the limit is written down |
| R20. §5 (M3) "A preset that finds no entry for its level takes from the normal one the accent and the selection" | REFUTED as a picture of macOS | Under IC AppKit itself reports another accent: `controlAccentColor` #0040dd / #1774da against #007aff, selection the same two colours against #0064e1 / #0059d1, focus ring #0022af / #469af5 opaque against #0067f47f / #1aa9ff7f (October run, 15 and 26). Drawn on 26: #003bca / #297fdd (MAC-CTC-3.5) | The `Increased` rules of both presets state their own accent, selection and ring. The fallback to the normal accent may only serve an accent the application gives |

## 2. Errors without a place

The rows E1 to E22 of [macos.md](../macos.md), section *Measured in December 2026*.

## 3. OPEN

"Visible" says whether a user of the preset would see the missing part.

| item | state | evidence | what the spec has to say instead |
|---|---|---|---|
| O1. RM7, the accents: §5's fit within 2 of 255 (FM 35, 40; b5821, b5863, L189 to L191, L201) | ANSWERED by run E: E1 to E7 | Until run E: only blue and red were ever read (October run; runs 45345116763, 45456990497, 45663039135). No December row has another accent or a highlight colour. The menu highlight under another accent is not read either (MENUS-3.1) | The fits: [fits-accents.md](../fits-accents.md) |
| O2. RM8, differentiate without colour; toolbar button shapes; bold text (b5923, L105, L194) | ANSWERED by run E: E12 to E14; on 27 "Show borders" stands in their place (E18, MAC-65.1) | MAC-53 to MAC-55, 56.3 to 56.5 | Section 9 |
| O3. RM9 (b322, b331, b1041, b4847, b5947) | OPEN | Not run. No runner shows the system's windows at scale 2 (MAC-35.1), so the 2x parts need a Mac | Split it: what a runner can do (live changes, the version without the feature), and what needs a Mac (2x) |
| O4. RM10, macOS 27 (b858, M4) | ANSWERED by runs E, F and G: E15 to E18, sections 10 and 11, MAC-57 to MAC-60 | No December pass but run E's used `xcode-27`. See section 6 | RM10 repeats the December passes on 27: window, menus, dialogs, events, focus-rings, motion, controls-more, their contrast and RT variants |
| O5. §6, the continuous corner's formula (FM 2, 49) | ANSWERED: [fits.md](../fits.md) C1 to C7 | Captures of 26 exist (F2W-6, MAC-18, MENUS-1, MAC-RDS-2.1 at 2x). Circle fits leave rms 0.3 to 1.0. No formula was fitted | It is a fit on existing captures, no run. It comes before P1, E1, I1 |
| O6. The shadows' layers: menu, window, popover, sheet, tooltip (K4; b5936; FM 25 to 27; L196; §1 row macOS 27) | ANSWERED: [fits.md](../fits.md) S9 to S23, MAC-60.42 to 60.45 | The profiles are measured: menu MENUS-1.4; window MAC-43.1 (alpha at 2, 16, 32 px; reach 30 to 33 above, 66 to 72 below, 46 to 54 at the sides); tooltip MAC-31.1; popover and sheet MAC-18. No blur, offset or spread was fitted. The controls' shadows have only older captures | K4's fit can start now; it waits for no run. The valid layers are run A's (51930202540, 51934081229, 51936668253), run C's (52053201519) and 51695951352, 51709888734, 51712932105. The menu and dialog layers of run 51667813609 (contrast, RM off) lack the white backdrop: do not use them |
| O7. §2.2 `marks.check`, `marks.arrow` points; `SpinnerSpokes` opacities; `segmented_control.segment_gap` | ANSWERED: [fits.md](../fits.md) M9 to M17; macos.md E29 (the spokes), E30 (no gap) | Sizes known: menu check 9 wide (MENUS-4.2), submenu chevron 6 x 9, sort chevron 7 x 4, fin 3.8 x 9.5 of 32 (FM 19). Points and opacities not read. No row names a gap between segments | Read them from the 2x renders in the October run, the gap from the K captures; no new run |
| O8. Curves: 26's sheet spring, 26's switch, check mark, menu fade, focus ring | ANSWERED but for the check mark: MAC-60.32 to 60.41 | MAC-37.2, 38.2, 38.3, RUNA-3.3: durations bounded, curves not settled | The curves of the sheet, the switch, the menu, the popover and the focus ring as fitted there; the check mark's stays unstated |
| O9. RM1's rest: a pressed segment's sides (L199), a pressed slider's fill on 15 (L193), the toolbar button over two backgrounds (L195) | ANSWERED by run E: E8 to E10 | MAC-51.1 to 51.3 | Section 9 |
| O10. The tooltip with RT on: opaque fill | ANSWERED by run E: E11, E16; 27 in dark by run 53230238216 (E17) | MAC-52.1, 52.2, 56.6, 66.2; MAC-31.1 is RT off | Section 9 |
| O11. The menu section heading's colour and font | ANSWERED for the colour (macos.md E31); its font's size and weight are `[unknown]` | The heading exists; label not read (MAC-23.1) | Read from the capture of run 52053201519 |
| O12. The blur of 26's and 15's translucent panels (`MaterialSpec`) | OPEN | MAC-29.1, 39.1: the stripes are blurred nearly away; no radius | The materials' blur stays unstated or `[unknown]` |
| O13. §2.2 `dialog.button_icons`, `message`, `badge` for AppKit | ANSWERED: macos.md E32, E33, E35 | No row. A menu item's badge is a capsule, not measured (MENUS-4.10) | F1 answers from Apple's pages |
| O14. Find bar's steady highlight; trackpad overscroll; double-click distance; radius per size on 15 | OPEN | MAC-47.2 (needs approval for a call that acts), MAC-35.3, 35.2, 44.3 | Named as `[unknown]` with the reason |
| O15. IC on the checked box and radio's marks, the progress fill, the tooltip, the window | OPEN, visible under IC | The "not measured" columns of MAC-CTC-3.3, 4.3; no contrast pass of tooltip or window found | F2's contrast rows name them as missing |
| O16. FM 29's rule for the desktop tint | OPEN | One other picture only (MAC-41.1) | See A5: state the untinted fill, no rule |

## 4. ANSWERED

| item | state | evidence | what the spec has to say instead |
|---|---|---|---|
| A1. §1 row macOS 34 (RM1; b1571) | ANSWERED | Pressed, not checked, 15: fill #d2d2d2 / #4e4e4e, icon #3c3c3c / #e5e5e5; 26: fill #e6e6e6 / #484848 (MAC-34.1, which gives no icon value for 26) | The row gets the verdict UNSTATED with these values. The fills are what the presets state |
| A2. §1 row macOS 48, on 15 | ANSWERED | Alert 9.25, sheet 9.75, popover 9.25, window 9.75 to 10 (F2D-4, MAC-18.3, 18.4, 43.2) | M keeps 10 for all three. Its menu is 5.0 to 5.5. T: see R1 |
| A3. §2.2 `marks.mixed` | ANSWERED | 15: 8.5 x 2; 26: 6 x 2, round ends; centred; white, #dce8fa in 15 D (MAC-10, MAC-RDS-3.1, 3.2) | Value named; `Lines` with `round` says it |
| A4. §2.2 `menu.submenu_arrow`, `check_column`, `submenu_offset`, `section_label` | ANSWERED | Chevron 6 x 9 in the label's colour (MENUS-4.4). A check column adds 8 (15) / 6 (26) (4.2). The submenu overlaps by 5, first items level (4.5). A heading exists (MAC-23.1) | Values named; L71 and b2600 get the overlap 5 |
| A5. FM 29 and b877: the window's fill, another wallpaper | ANSWERED | A yellow desktop picture tints 15 by up to 16 (L) and 26 (D) levels, 26 D by 25 to 26, 26 L not at all; RT off (MAC-41.1). RT on: content #f6f6f6 / #282828 on 15 (MAC-25.1) | The tint is the desktop's and is not stated. C2 still chooses between the reported #ececec and the drawn #f6f6f6 |
| A6. §2.2 `spinner.room`, period | ANSWERED | No room beyond the 32 px frame (MAC-33.5); period 800 ms (MAC-33.4) | `room` unstated; `period_ms` 800 |
| A7. §2.2 `dialog.placement`, `header_padding`, `footer_padding` | ANSWERED | A sheet is centred in its parent, 15 and 26 (MAC-18.1, 18.6). Paddings: R9 | `DialogPlacement::Centered` |
| A8. §2.2 `layout.overscroll`, `scroll_edge_fade`, `scroll_chaining` (RM5; L43, L96, b4741) | ANSWERED | Elasticity automatic (MAC-RDS-5.2). No fade below the bar; under 26's toolbar the content shows blurred (MAC-34.3). A wheel line at an inner area's end does not move the outer one (F2I-8.3) | `overscroll` true; `scroll_edge_fade` false; `scroll_chaining` false. The wheel line is posted; a trackpad was not tested |
| A9. §2.2 `transition` of menu and popover panels | ANSWERED (durations) | Menu close: a fade of 200 to 240 ms (MAC-23.3; RUNA-2.1 saw none with the window poll). Popover with RM off: grows from the arrow's tip with a fade, alpha 1 by 200 to 227 ms, overshoot, at rest near 500 ms; RM on: 15 fades in 188 to 292 ms, 26 at once (F2D-5.1 to 5.4) | Exit fade for menus. The popover's zoom from its arrow has no style in the model |
| A10. §2.2 `motion_tokens`, `transition` of parts (RM6; b3815, b5858) | ANSWERED in part | Default 250 ms, five named curves, no tokens named fast or emphasized (MAC-4). 15's switch: the default curve or ease-out, 200 to 338 ms (MAC-38.1). A segment does not slide (MAC-33.3) | One default transition; no tokens. The rest is O8 |
| A11. §2.2 `toolbar.button_takes_focus` (b2214) | ANSWERED | Only with FKA (MAC-30.1) | It follows a setting, so it is not one value: E19 |
| A12. §2.2 `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` (b2530) | ANSWERED | Both off (MAC-34.2); an up-pointing 7 x 4 chevron (MAC-CTL-11.4) | `false`, `false`, `true` |
| A13. §2.2 `timings`, `tooltip.glides` (RM4; FM 32; b2540, L175) | ANSWERED | First show 1504 to 1591 ms (EVENTS-1.1). No hide within 30 s (1.2). The same panel moves to the neighbour in 339 / 327 ms (1.4). It stands 19 below the cursor, at its x (2.1) | Show 1500 to 1600 stands; `glides` true; no greatest duration. Linger: R7 |
| A14. §2.2 `colors.find_highlight` | ANSWERED | #ffff00, a plain rectangle, both schemes (MAC-47.1) | As the cell says, now measured |
| A15. §2.2 `colors.spelling_error` (b2502) | ANSWERED | Ten dots of 3 px with 1 px gaps under "brwon"; #ff6c64 / #ff736b (L), #dc7b7b / #d37676 (D) (MAC-32.1) | The colour and the dotted form |
| A16. §2.2 `group_box` (b829) | ANSWERED | 15: line #00000013 / #ffffff26, radius about 4.75; 26: no line, radius about 12; fill #00000008 / #ffffff08 (MAC-CTL-13, MAC-44.2) | Its values equal the presets' `card` (M 5, T 12) |
| A17. §2.2 `tag`, `breadcrumb`; the calendar (b4148) | ANSWERED; the calendar in part | Token #b2d7ff / #2491ff56 (15), #b2dbff / #133e60 (26), 15 high, radius 4 (MAC-CTL-6.1). Path items in one grey with a chevron 3 wide (7.1). Graphical picker 139 x 148 (8.1), its cells by MAC-61.15 | Values named |
| A18. §2.2 and §5 `typography.rendering`, font smoothing (the default; the reader's part is not built) | ANSWERED | Greyscale, no subpixel order; `AppleFontSmoothing` absent by default (MAC-7) | Antialiasing greyscale. An absent key means unstated |
| A19. §2.1 `CaretSpec::fade_ms` (about 120); FM 31; b1689 | ANSWERED | 100 to 133 ms each way; period 1000 to 1067 ms (MAC-22.1) | 120 stands, macOS now has its row |
| A20. b2122, `FocusIndicator::timeout_ms`; where the ring goes (b558) | ANSWERED | No time-out within 10 s (MAC-30.2). Round the box alone, the radio's circle, the slider's knob, the selected segment (F2F-3.1, 3.2) | macOS states the ring on the indicator, thumb and segment; no time-out. b558 has no unit: K3 |
| A21. §5 the contrast level: "F2 turns the readings into rows" (M3, L216) | ANSWERED for the most part | Controls MAC-CTC-1 to 5, text TEXTC-1, menus and dialogs RUNA-1, radii MAC-44.1. In short: a 1 px black line just outside and a lighter one inside; 26's glass nearly opaque; hover still nothing; corners unchanged | F2's work is done for these parts. The `NSColor` changes of the October run (82 on 26, 81 on 27) are readings, not rows |
| A22. §5 table, reduced transparency; L138 | ANSWERED | Every panel turns opaque (MAC-23.5, 25.1, 26.1) | "Materials are opaque: M3 states both looks" instead of "may change" (E10) |
| A23. RM1's small, mini and large controls (L215, b3183) | ANSWERED | Heights 13 / 16 / 20 / 28 for a push button on 15, 16 / 20 / 24 / 28 on 26 (MAC-RDS-1, 45.1). On 26 the radius follows the size: 4.125, 5.25, 6.125, 14 (MAC-RDS-2.1) | The data are there. Whether they enter 0.8.4 is a decision; radius per size on 15 is O14 |
| A24. RM5: b812, FM 64, L230 | ANSWERED | Text area 5 at the sides, 0 above and below (TEXT-1.1). A link is underlined (TEXT-2.2). One colour fails, `scrubberTexturedBackgroundColor`, which the reader does not ask for (MAC-20.1) | Values named; L230 closes as no error |
| A25. L197, L198; FM 21 to 24, 117 | ANSWERED | Overlay knob in a scroll 7 (15) / 6 (26) wide (MAC-CTL-10.1). Hovered colour 15 #6a6a6a at 0.875 / #f8f8f8 at 0.576, 26 #000000 at 0.522 / #ffffff at 0.569 (MAC-34.5). Legacy 8 / 11. Least length 20, stated 40 (10.3) | L198's value is 20 in both styles read |
| A26. FM 12 | ANSWERED | 15 disabled pop-up #ffffff80 / #ffffff20 (MAC-CTL-3.1), stated #e8e8ed80 / #3a3a3c80 | Choice (b), the push button's |
| A27. FM 28, FM 93 | ANSWERED | Icon view 64 (MAC-1.1); message bold 13 (F2D-3.1) | Both confirmed; source named |
| A28. FM 30, 80, 81; b351, b2329 | ANSWERED | Highlight radius 3.75 to 4 (15), 6.75 to 7 (26), inset 5 (MENUS-3.1). Rows 22 / 24 (MENUS-2.1). Labels start 12 from the panel on 15, at 34 beside an icon on 26 (MAC-46.1) | Values named; T's row height 24 |
| A29. FM 47, 68, tooltip | ANSWERED | Corners square (MAC-31.1). Padding 2 above and below on both (EVENTS-2.2) | Corners 0, padding 2, both presets |
| A30. `popover.arrow` (b5549) | ANSWERED | Depth 12, base 28 (15); depth 10, base 24 to 25 (26) in L (MAC-18.5, 18.10) | K2 has its numbers |
| A31. The room round a menu separator (exceptions 189) | ANSWERED | 11 high, line 1 px in the middle, 14 (15) / 16 (26) in from the sides (MENUS-4.8) | K6 has its numbers |
| A32. L194, the ring of a titled toolbar button | ANSWERED (the value) | #0000000d / #ffffff0d at rest, 15 (MAC-17.2) | State it for titled buttons; what the button-shapes switch does is O2 |
| A33. §1 rows macOS 73, 77, 95 | ANSWERED by `macos.md`, no new row | Tick 2 wide; grip 6 x 6 #0000001a / #ffffff1a; divider 12 (15) / 14 (26) high, #00000026 / #0000002a | Unchanged; each still needs its verdict WRONG or UNSTATED (F1) |

## 5. BUILT

| item | state | evidence | what the spec has to say instead |
|---|---|---|---|
| B1. §2.1 `checkbox.container`, `radio.container` | BUILT | In the model since 0.8.0 (`widgets.rs`) | Only their meaning is new |
| B2. §2.1 `spinner.timing`, its period half | BUILT | `SpinnerWidget::period_ms` | Strike it, or say what it adds (R6) |
| B3. §2.2, every field in the table's first column | BUILT, empty on macOS | The fields exist in 0.8.3; both presets leave them unstated | "The fields exist; F2's rows fill them" |
| B4. FM 47's toolbar part | BUILT | `toolbar()` and `status_bar()` state no corners and no line | M1 leaves it out |
| B5. The styles and curves K5 needs | BUILT | `DialogEntranceStyle::{Fade, ScaleFade}`, `Timing::{CubicBezier, Spring}` | No model work for 15's sheet, or for 26's once fitted |

Not built, checked in the code: `spinner.spokes`, `SpinnerKind::Spokes`, `CaretSpec::fade_ms`, `FocusIndicator::timeout_ms`,
`combo_box.arrow_button`, `splitter.grip`, `combo_box.chevron_shape`, `MarkShape::Filled`; `Preset::MacosGoldenGate`; a second contrast level
in the macOS presets; the reader's contrast filing (it files under `Contrast::Normal`), its read of `AppleFontSmoothing` and of
differentiate without colour, its conversion beyond sRGB. `RequiredValue` still has 0.8.3's three variants. All stay in A1 and M2 to M4.

## 6. What is known of macOS 27

- **Run E (53059862067, 53068466399): accents, settings, the tooltip with RT on:** section 9, E15 to E18.
- **December before run E: nothing.** The 20 run folders hold `macos-15` and `macos-26` artifacts only.
- **October: five runs on `xcode-27` read 27.0.1 (26A434):** 38129819806, 38478334574, 40320895749, 40324458365, 40348854007.
  The last has the passes main, red accent, IC on, RT off, not key, tinting off, app bundle, and renders.
- **26.6.2 against 27.0.1 in that run, main pass:** 320 of 2994 readings differ, nearly all geometry.
  - Colours the reader asks for: none differ. `underPageBackgroundColor` L is #f6f6f6 (26: #969696e5), and under IC `systemFillColor` differs.
  - Regular segmented control 98 wide (91); stepper 24 high (26).
  - A disabled on switch is #4b9df5 / #1162ba (26: #8ec0f9 / #164880).
  - A disabled slider's fill is #d9d9d9 / #3d3d3d (26: #dfdfdf / #393939).
  - RT off, D: title bar and list header #232323 (26: #1b1b1b).
  - Other drawn accents and tracks differ by one level.
  - Offscreen 2x renders: text, combo and search field fill #fffffff9 / #171717f9 (26: #ffffff / #1e1e1e). The push button's fill is the same.
- **IC on 27:** 81 `NSColor`s change (26: 82). The accent, selection, ring and separator are 26's.
- **Red accent on 27:** drawn accents within one level of 26's.
- **Not known on 27 from these runs** (the December runs F and G answer them: sections 10 and 11, MAC-57 to MAC-60)**:** menus but for the highlighted row, alerts, sheets, popovers, tooltips with RT off, window corners and title bar heights, toolbar buttons, focus rings, scroll knobs,
  every motion, every timing, keys and pointer.
- **So `macos-golden-gate` differs from Tahoe in at least** the disabled on switch, the disabled slider fill, the field's fill and the RT-off dark title bar.
- **Preview or not: two sources disagree.** `todo.md` (b858), `os-probe.yml`'s comment and its `continue-on-error` say preview; the 0.8.3 rationale and the 0.8.4 plan's
  R1 (both 2026-12-14) say it is out of preview. Not verified here (no network).

## 7. State of the runs RM1 to RM10

| run | state | left |
|---|---|---|
| RM1 controls | ANSWERED | - |
| RM2 menus | ANSWERED | the size and weight of a section heading's font (O11) |
| RM3 alert | ANSWERED | - |
| RM4 tooltip | ANSWERED | - |
| RM5 reads and scrolling | ANSWERED | trackpad (O14) |
| RM6 motion | ANSWERED in durations | O8 |
| RM7 accents and focus | ANSWERED | not under the accents: a window that is not key, a pressed source-list row, macOS 12 to 14 |
| RM8 settings | ANSWERED | 27: E18 |
| RM9 live and scaled | OPEN | O3 |
| RM10 macOS 27 | ANSWERED by runs E, F and G (sections 9 to 11) | E17, E18 |

## 8. Lines left out because nothing changes: 63

- 53 of the 93 `macos.md` rows that §10 gives to M1, M2, M3 and K1: 1, 3 to 6, 11, 14 to 18, 36, 39, 41 to 43, 45, 46, 51,
  53, 54, 58 to 60, 63, 65, 67, 75, 79, 82, 83, 85, 86, 91, 94, 97 to 110, 112 to 114, 118. Of these the December rows confirm
  18 (MAC-CTL-2.2), 100 and 101 (MAC-CTL-9.1, 9.2) and 106 (MAC-RDS-2.3).
- 6 backlog and limits entries of M1 to M4: b1025, b1243 (its two open cells are R13 and A26), b5892, L155, L180, L192.
- 4 statements of §5: palettes; the error below macOS 11; colours beyond sRGB; the two places that must learn the new preset.

## 9. Run E: accents, settings, controls left over, macOS 27

Added on 2027-01-01. Raw rows: MAC-50 to MAC-56 in [macos-rows.md](macos-rows.md); the colours as data:
[macos-run-e-accents.toml](macos-run-e-accents.toml) (painted) and [macos-run-e-nscolors.toml](macos-run-e-nscolors.toml)
(reported). The constants made from them: [fits-accents.md](../fits-accents.md). "27" is macOS 27.0.1. All at scale 1.

| item | unit | state | evidence | what is to be built |
|---|---|---|---|---|
| E1. The reported accent (O1) | M2 | ANSWERED | Eight different values per scheme, the same on 15, 26 and 27; multicolour paints as blue (MAC-50.1, 50.2, 56.1) | Nothing new to read |
| E2. What is painted from it, 26 (O1; FM 40; b877) | M2 | ANSWERED | MAC-50.3 | Formulas within 2 for every part but the highlighted menu row, which is a table: fits-accents.md 2.2, 3.1 |
| E3. What is painted from it, 15 (O1; FM 29, 40; b877, L190) | M2 | ANSWERED | MAC-50.3, 50.5; graphite in dark is white layers | No formula holds: tables, the gradients as stops per accent: fits-accents.md 3 |
| E4. Parts that take no accent | M2 | ANSWERED | 15: selected segment, toolbar button switched on, disabled check box and radio button. 26: a pop-up's arrows. 27: the arrows, disabled check box and radio button. The disabled slider's filled part on all (MAC-50.4, 56.2) | They keep the preset's colour under every accent |
| E5. Selection, selection of text, focus ring, caret (b5821) | M2 | ANSWERED; the ring in light is a question | MAC-50.8, 50.6 | fits-accents.md 2.1; the ring's graphite: its section 6 |
| E6. A highlight colour of the user's own (b5821) | M2 | ANSWERED | It changes the selection of text and the caret, no control and not the menu's row; the colour used was the red accent's, not the one written (MAC-50.7) | The reported colours are taken as read |
| E7. The checked toggle of 15 (FM 35, b5863) | M2 | ANSWERED | The default button's gradient (MAC-50.9) | `button.body(CHECKED)` takes the default button's stops |
| E8. A pressed slider's filled part, 15 (O9, L193) | M3 | ANSWERED | Unchanged by the press, under every accent (MAC-51.1) | `slider.active_track(PRESSED)` is the rest fill |
| E9. A pressed segment's edges, 15 (O9, L199) | M3 | ANSWERED | MAC-51.2 | The sides and edges as read |
| E10. The rim of 26's toolbar button (O9, L195) | M3 | ANSWERED: no fixed layer | It follows what lies under the glass (MAC-51.3) | Only the value over the window can be stated |
| E11. The tooltip with RT on, 15 and 26 (O10) | M3 | ANSWERED | Opaque: L #f6f6f6, text #4a4a4a; D #383838, text #ebebeb, lines #565656 and #3e3e3e inside the edge; sizes as without (MAC-52.1, 52.2) | The opaque look |
| E12. Differentiate without colour (O2, b5923) | M3 | ANSWERED | Only the switches change. On: a bar, 1 x 6 (15), 2 x 8 (26). Off: a ring, 6 x 6. 15 leaves the bar out when disabled, 26 draws it (MAC-53.1 to 53.3). 27 as 26 (MAC-56.3) | The marks, places and colours of the rows |
| E13. The shapes of toolbar buttons, 15 and 26 (O2, L194) | M3 | ANSWERED | User default `com.apple.universalaccess`, `showToolbarButtonShapes`, 1 is on, absent before; an application can read it (MAC-54.1; MAC-65.22, run 53232084855, 2027-01-02). 15: a button with only an icon gets the 1 pt outline of a titled one (MAC-54.2). 26: no visible effect (MAC-54.3) | The outline on 15 alone |
| E14. Bold text (O2) | M3 | ANSWERED: none found | No switch in Accessibility, Display, no name in AppKit's headers, 15, 26 and 27 (MAC-55.1, 56.5); the other panes were not listed | The flag's documentation |
| E15. 27: what is painted from the accent (O4) | M4 | ANSWERED | As 26 within 1, the switch 2, but: the menu's row is the accent, opaque; the disabled check box and radio button take no accent; the disabled switch has alpha b4 (26: 72 in the fit, 71 in the row); a pressed toolbar button changes less (MAC-56.2) | fits-accents.md 2.2, the rows for 27 |
| E16. 27: the tooltip with RT on, light | M4 | ANSWERED | #f6f6f6, text #4a4a4a, corners 4.75, 2 higher than on 26: 28 x 20 (MAC-56.6) | The preset's own corner and height |
| E17. 27: the tooltip with RT on, dark | M4 | ANSWERED | No tooltip window showed within 8000 ms in runs 53059862067 and 53068466399; in run 53230238216 (2027-01-02) it did, three times: #383838, a line #484848 inside its edge and #3b3b3b within that, text #ebebeb (MAC-66.1, MAC-66.2) | The preset's own line |
| E18. 27: the shapes of toolbar buttons (L194) | M4 | ANSWERED | "Show toolbar button shapes" is gone; a switch "Show borders" (`AX_SHOW_BORDERS`) exists (MAC-56.4). It writes `ButtonShapesEnabled` and draws a line of 1 inside the edge of every control, a tool button's too, and of menus, popovers and alerts (MAC-65.1 to MAC-65.9, run 53230247411, 2027-01-02). 15 and 26 have no such switch (MAC-64.14, run 53230247411, 2027-01-02) | The lines, where the key is 1 |

## 10. Run G: macOS 27 against 26: windows, dialogs, menus, tooltips, text

Added on 2027-01-01. Raw rows: MAC-58.1 to MAC-58.61 in [macos-rows.md](macos-rows.md), which also names each run and lists
what stayed the same, by part and state. 27 is 27.0.1 (run 53051111562); 26 is 26.7.3, and 26.6.2 where a row says so. "27" below is
`macos-golden-gate`, which starts as Tahoe's values. Each pair of runs had the same settings, so nothing here is a setting's doing.

**The October notes:** a field's fill is confirmed (MAC-58.42) and so is the dark title bar without reduced transparency (MAC-58.25). So are the
segmented control's width, the stepper's height, the disabled switch that is on, the disabled slider's fill, `underPageBackgroundColor`
and `systemFillColor`.

| item | unit | state | evidence | what is to be built |
|---|---|---|---|---|
| G1. Translucent panels: alert, sheet, popover, menu | M4, with M3's two looks | ANSWERED | More of the backdrop shows: alpha 0.53 to 0.54 in light (26: 0.70 to 0.73); dark panels brighten over white (MAC-58.1 to 58.3, 58.12) | `dialog.panel`, `popover.panel`, `menu.panel` fill, translucent look. The solved layers: L alert #fdfdfd89, sheet #ffffff87, popover #fdfdfd87, menu #fbfbfb87; D #313131a6, #7676764b, #313131a6, #48484872 |
| G2. The same, opaque look (RT on) | M4 | ANSWERED | L #fffffffa, not #f2f2f2; D #141414 as on 26 (MAC-58.5, 58.14) | the same fields, opaque look |
| G3. The same under IC | M4 | ANSWERED | Fills MAC-58.6, 58.15; **the contrast line of 26 is gone** (MAC-58.7, 58.15) | fill and stroke, contrast scheme |
| G4. The light line inside a panel's edge | M4 | ANSWERED for top and left | Fainter at the sides; in dark the top is lit and runs out over four pixels (MAC-58.4, 58.13) | the stroke takes the side's colour; the lit top: no field |
| G5. An alert's short text | M4 | ANSWERED | Icon and texts are centred where 26 leads, and lead with an accessory field where 26 centres (MAC-58.8) | no field holds it; the 400-character text leads on both, where the change lies is `[unknown]` |
| G6. The menu's highlighted row | M4 | ANSWERED | The accent, opaque, with RT off and on (26: a layer, or a darker blue); IC #0040dd, #1774da (MAC-58.16) | `menu.item(HOVER)` fill: `roles.accent`, no table |
| G7. The menu's texts and line | M4 | ANSWERED | MAC-58.17 to 58.19 | `menu.item_label`, its disabled rule, `menu.shortcut`, `menu.section_label`, `menu.separator` |
| G8. The menu's columns | M4 | ANSWERED | 6 more for the check mark (MAC-58.20); the probe's item image is not drawn (MAC-58.21) | no field for either; 27 leaves out every image, a folder's picture too (MAC-63.28, run 53230257929, 2027-01-02) |
| G9. The window's corner | M4 | ANSWERED | Every window has the plain one's corner, the same contour as 26's plain window, line by line in light (MAC-58.24) | `window.frame` corners as Tahoe's plain window: the value does not change, and on 27 it is right for the unified tool bar too |
| G10. The dark title bar, RT off | M4 | ANSWERED | #232323, content #1b1b1b, key and not (MAC-58.25). RT on: #1e1e1e as 26 | `window.title_bar`, `toolbar.bar` fill, translucent look (`title_bar_background`, and inactive) |
| G11. The line under the title bar | M4 | ANSWERED | L #e5e5e5; D #2b2b2b (RT off), #2e2e2e (RT on); first row below the bar; IC #595959, #b0b0b0 (MAC-58.26, 58.27, 58.54) | `window.title_bar` stroke |
| G12. The window's inner line, dark; the shadow when not key | M4 | ANSWERED | MAC-58.29, 58.30 | `window.frame` stroke; its inactive shadow: one shadow serves both states today |
| G13. The traffic lights | M4 | ANSWERED at rest | Shaded, a pale ring in light (MAC-58.31, 58.32) | a flat colour (the centre's) is the nearest our fields hold |
| G14. The tool bar's button | M4 | ANSWERED | MAC-58.33 to 58.35; hover and press: MAC-57 | `toolbar.button` fill, stroke, padding; `toolbar.button_label` |
| G15. The window's own tabs | M4 | ANSWERED | MAC-58.36, 58.37 | `tab.bar`, `tab.tab(SELECTED)` only if they stand for window tabs, which Tahoe's do not |
| G16. The tooltip, RT off | M4 | ANSWERED | 2 higher, corners 5.0, a darker line in dark (MAC-58.39 to 58.41) | `tooltip.panel` corners, stroke, `tooltip_padding_vertical` 1 more; with MAC-56.6 the same corner and height with RT on |
| G17. Fields | M4 | ANSWERED | Fill #fffffff9 / #171717f9, outline #00000026 / #ffffff17; IC fill #fffffff9 / #0d0d0df9, outline #00000046 / #ffffff30 (MAC-58.42, 58.43, 58.53) | `input.field` fill and stroke |
| G18. Segmented control's width | M4 | ANSWERED | 1.3 to 1.5 more per segment (mini, small), 3.3 to 3.5 (regular, large) (MAC-58.46) | the segment's horizontal padding, which `segmented_control` does not state today |
| G19. Disabled switch that is on, disabled slider, table header | M4 | ANSWERED | MAC-58.50 to 58.52 | `switch_disabled_checked_alpha`, `slider_disabled_fill`, `list_header_background` and its line |
| G20. Controls under IC | M4 | ANSWERED against 26.6.2 | **No contrast outline round any control** (MAC-58.53) | the strokes of `button`, `checkbox`, `radio`, `switch`, `slider`, `segmented_control`, contrast scheme: none. System Settings does not turn "Show borders" on with the contrast on 27 (MAC-65.1, run 53230247411, 2027-01-02); with both on 26's outlines stand there (MAC-65.8). (On 15 and 26 it turns Reduce Transparency on with it, and on 26 the button shapes, MAC-64.14) |
| G21. Arrows of the pop-up button | M4 | ANSWERED | Softer and lighter strokes in the same box (MAC-58.49) | the arrow's strength |
| G22. Stepper, search field's width, font cascade, route picker, an `NSComboBox`'s list | none | ANSWERED | MAC-58.22, 58.23, 58.47, 58.48, 58.56, 58.57 | nothing: no field |
| G23. The tooltip with RT on, dark | M4 | ANSWERED | No pass of this run shows it (MAC-58.58); run 53230238216 does (MAC-66.2): E17 | As E17 |
| G24. When a drag of text starts; whether typing hides the pointer in light | none | the drag `[unknown]`, the pointer ANSWERED | The trials of 27 are the same in a second run and give no start (MAC-58.59, MAC-63.33). Typing hides the pointer as on 26; in light no letter had arrived (MAC-63.34, run 53230269449, 2027-01-02) | nothing: Tahoe's drag stays, unproven for 27 |

**What no field holds:** glass that answers its backdrop (one layer stands for it); the lit top of a dark panel; the
shading and ring of the traffic lights; the alert's rule for centred or leading text; the check mark's column; whether menus show images; a
second shadow for a window that is not key.

**Rows of 26 found wrong:** none.

## 11. Run F: macOS 27 against 26: the controls, their states and motion

Added on 2027-01-01. Raw rows: MAC-57.1 to MAC-57.39 in [macos-rows.md](macos-rows.md), which also names each run, lists what
stayed the same by part and state, and the fields. 27 is 27.0.1 (run 53051111562); 26 is 26.7.3, 26.7.2 or 26.6.2, per pass as
the table there says. Both runs of a pair had the same settings. "27" below is `macos-golden-gate`, which starts as Tahoe's
values; where no row stands, 26's value holds, and the list of what stayed the same is its source.

**The October notes:** a field's fill, the dark title bar without reduced transparency and the stepper's height are confirmed
(MAC-57.1, 57.13, 57.11); the segmented control's width for a control sized to fit, 131 → 141, while one with set segment widths is 2
narrower (MAC-57.5). The disabled switch that is on and the disabled slider are in none of these passes.

| item | unit | state | evidence | what is to be built |
|---|---|---|---|---|
| F1. Fields | M4 | ANSWERED | RT off: one fill, #ffffffd9 / #161616d9, enabled, disabled and read-only; a slightly stronger line; the token too (MAC-57.1 to 57.4) | `input.field` fill and stroke, no disabled fill; `tag` has no macOS value today |
| F2. Segmented control | M4 | ANSWERED | No gap between segments, wider to fit, a stronger dividing line, a lighter press (MAC-57.5 to 57.7) | the segment's padding, `segment_gap`, the separator's fill, `segment_pressed` |
| F3. Selected tab | M4 | ANSWERED | A raised neutral shape, no accent, no white label; no line between tabs (MAC-57.8, 57.9) | `tab.tab(SELECTED)`: fill, side line, shadow, label; `tab_selected_on_accent` false |
| F4. Held tab | M4 | ANSWERED; its shape has no field | A clear lens larger than the strip (MAC-57.10) | the fill inside it, #0000001d / #a4a4a41c, is the nearest `tab_pressed` holds |
| F5. Stepper, textual date picker | M4 | ANSWERED | 24 high, 20 (MAC-57.11, 57.12) | nothing: the preset states no stepper, the model no such field |
| F6. Title bar and table header, RT off | M4 | ANSWERED | D #232323; line #e5e5e5 / #2b2b2b, one row lower; two lines under the table header (MAC-57.13 to 57.15) | `title_bar_background`, `list_header_background` (dark), both lines |
| F7. Toolbar button | M4 | ANSWERED | 4 more on each side of a title, half the distance, an image alone is a circle; shaded body, black or white label; held as hovered in dark (MAC-57.16 to 57.20) | `toolbar.button` padding, fills and strokes, `toolbar_item_gap`, the label and icon colours |
| F8. Chosen item of a preference tool bar | none | ANSWERED | MAC-57.21 | nothing: no field |
| F9. A held row | M4 | ANSWERED | Nothing changes before the button is released (MAC-57.22) | `sidebar_pressed` none; `list.row(PRESSED)` as at rest |
| F10. Disabled accent button and toggle | M4 | ANSWERED | Alpha b0 to b4 (26: 6d, 70) (MAC-57.23) | `BUTTON_CHECKED_DISABLED_ALPHA` 0.70; the primary button's disabled fill |
| F11. Glass button | M4 | ANSWERED on 27; on 26 RT off `[unknown]` | MAC-57.24, 57.25, 57.39; with RT off on 27 by run 53230238216 (MAC-66.14, 2027-01-02), on 26 no pass draws it so | Not stated: a limits row (decided 2027-01-02) |
| F12. Combo button | none | ANSWERED | 1 to 29 wider (MAC-57.26) | nothing: no part |
| F13. Increase Contrast | M4 | ANSWERED | No rim round any control, bodies the same, weaker field lines, black and white dividing lines, lines of title bar and header stronger (MAC-57.27 to 57.32, 57.39) | the strokes under contrast: none. "Show borders" brings them back (MAC-65.8) |
| F14. Focus ring | M4 | ANSWERED | The same but on a toolbar button, half a point further out (MAC-57.33) | that button's ring offset -0.5 |
| F15. Motion: check box, switch, segments, spinner, focus ring, caret | M4 | ANSWERED | Within 26's spread | Tahoe's values |
| F16. A click on a half-shown row | M4 | ANSWERED from one run | 27 selects the row and does not scroll it whole (MAC-57.37) | no row reveal; a second run would settle it |
| F17. Disabled check box and radio button, on: the mark | M4 | ANSWERED | MAC-57.38 | `checkbox_disabled_mark` |
| F18. `underPageBackgroundColor`, light | none | ANSWERED | #969696e5 → #f6f6f6 (MAC-57.34) | nothing: no field |

**Rows of 26 found wrong:** MAC-CTL-6.1 (the token has no rim: the colour read is the corner's half-covered pixels) and MAC-CTC-3.1 (the
rim's top is #000000d2 / #ffffffd3 as its sides; #000000bd was read inside the corner's curve). Neither changes a value of the preset.
