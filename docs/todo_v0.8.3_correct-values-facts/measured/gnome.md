# GNOME: what the measurements change in 0.8.4

Compared on 2026-12-31 with the release 0.8.3. A row R corrects the row or the sentence it names and beats it; a
row A answers a question of the [specification](../../todo_v0.8.4_desktops-spec.md) of 2026-12-14; a row O is open.
The section numbers (§) in these tables are that specification's as it stood then. What was left to
decide is decided in today's specification. The measured rows themselves: [gnome-rows.md](gnome-rows.md).

Sources. "GN-n" is a row of `platform-measure/gnome/{rows,gn81-rows,gn82-rows,gn83-rows,gn84-rows}.md`.
"sheet: case" is a node dump of the same probe, `probe/out/sheet/summary_{light,dark}_normal_t1.txt` (or `_hc_`), "gn83: case" one of
`probe/out/gn83/run1/`, "dialog: case" one of `probe/out/dialog/`; I read these dumps where no row states the value.
"gnome.md n.m" is a row of `docs/todo_v0.8.3_correct-values-facts/gnome.md`. L = light, D = dark, fg = the text colour (#000006 at 80 % / #ffffff).
`flat.py`'s summaries convert `oklab` colours wrongly (`rows.md` says so); such colours are taken from the rows, not from the summaries.

## 1. REFUTED

| # | item | state | evidence | what the spec has to say instead |
|---|---|---|---|---|
| R1 | §3 reader table, line 1: `font-antialiasing`, `font-hinting`, `font-rgba-order` fill `typography.rendering`; §2.2 `typography.rendering`; G3 (backlog 31, 2552) | REFUTED | GN-6, GN-71 (Wayland), GN-84.21: with GTK's default `font-rendering` 'automatic' the text ignores the three keys; it stays grayscale, slight hinting, metrics not hinted. GN-6: under MANUAL the hint style and metrics follow, rgb still draws grayscale | GNOME states fixed values: grayscale, slight, metrics off. The reader reads `font-rendering`; only under 'manual' does it apply the hinting key. `font-rgba-order` is not read. Limit: the hinting key together with 'manual' through gsettings has no case (GN-84.21); GN-6 set GTK's own properties |
| R2 | §2.2 `motion_tokens`, `transition` of parts: "buttons, rows, switches 200 ms, ease-out quad"; K5 | REFUTED | GN-30, GN-73: a list row's hover and the expander's arrow have no transition; a switch's thumb jumps, only the track's colour fades. Buttons, check fill, switch track: about 200 ms, nearest standard curve ease-out quadratic (error up to 0.027) | 200 ms ease-out quad for the fill of button, check box, switch track (radio not read), focus ring (GN-84.13) and close button (GN-84.9); none for rows, expander arrow, switch thumb, and for the panels of menu, popover and tooltip (GN-84.1, GN-84.2). `Timing` has no variant named ease-out quad: say `CubicBezier` or add one. **The curve since measured: cubic-bezier(0.25, 0.46, 0.45, 0.94), and a scroll bar's linear (gnome-rows.md GN-92.16)** |
| R3 | K5's gate "none under reduced motion" | REFUTED for GNOME's reduced-motion setting | GN-31: under REDUCE the switch, check mark and button hover still animate and the spinner turns. GN-84.15, GN-84.17: spinner and pulse run even with `enable-animations` false | A decision: keep "none" as the project's own rule and say so, or take over GNOME's. The spinner and the pulse must keep running either way. libadwaita's dialog under REDUCE: not measured |
| R4 | §2.2, last paragraph: "the shadows of a sheet and a toast are the card's and the popover's" | REFUTED for the sheet | GN-56, GN-68: dialog and bottom sheet have #00000608 blur 14 spread 2, #0000061a blur 5 spread 2, #0000000d spread 1, and an inner 1 px #ffffff12 line; the card's are other layers (GN-53) | GNOME's sheet has the dialog's shadows (gnome.md 3.13). The toast has two layers of its own (gnome.md E56) |
| R5 | gnome.md 2.26, called RIGHT; so not in the spec: slider track 10 high | REFUTED | GN-43 and sheet: `scale__rest`, L, D and both high contrasts: trough 216 x 4, radius 2; thumb 20 is right | `slider.track` 4 high, corners 2. A new row in G2 (E1) |
| R6 | gnome.md 1.5 (G1): a disabled link is the accent at half, #0461be80 / #81d0ff80 | REFUTED | sheet: `linkbutton__disabled`, both runs: rgba(0,0,6,0.4) L / rgba(255,255,255,0.5) D under opacity 0.3, so the text's colour, not the accent | `link.label(DISABLED)`: #000006 at 12 % L / #ffffff at 15 % D (0.4 x 0.3, 0.5 x 0.3; computed). Measured on a link button; a disabled link inside a label has no case |
| R7 | §2.1 `checkbox.container`, `radio.container` (K3, backlog 5784; gnome.md *Backlog questions*: radius 9, padding 3 for both) | REFUTED in two values | GN-15, GN-41; sheet `check_off__focus`, `radio_off__focus`: ring box 79 x 28 round a 20 box at 4; radius **9** check box, **14** radio | padding 4 in both; corners 9 (check box), 14 (radio) |
| R8 | §2.1 `spinner.timing: Option<Timing>` (K2, backlog 385) for GNOME | REFUTED as sufficient | GN-84.15: the arc turns at about 290 to 307 degrees a second and at the same time grows and shrinks between 2.4 and 103.5 degrees in a cycle of about 1.6 s | One `Timing` holds no second movement. Decide: a turning arc of constant length (a stated simplification), or fields for the arc's least and greatest length and its cycle |
| R9 | §2.2 `menu.submenu_offset` (K6) | REFUTED as GNOME's default form | GN-83.3, GN-84.7: a submenu slides into the same panel and opens on activation, not on hover. Only `NESTED` opens beside, at (0, 0) from the item's top end corner, 6 px over the parent panel | State -6 for toolkits that open beside, and write down that GNOME's default form is not modelled |
| R10 | §2.2 `sidebar.width` (K6, backlog 4220), an `f32` | REFUTED as one number | GN-83.10: 25 % of the window, at least 180 sp, at most 280 sp (197 in 790, 280 in 1390; 270 at text scale 1.5) | Decide: a fraction with a least and a greatest width, or one number with its window named |
| R11 | §2.2 `layout.scroll_edge_fade`: "`_scrolling.scss`, its undershoot" | REFUTED | GN-83.9: a plain scrolled window draws none; a 1 px line and a 4 px fade come only with the classes `undershoot-*` | GNOME states none |
| R12 | backlog 1649 (K3): GNOME's read-only field shows no caret, the caret stays solid while typing | REFUTED | GN-34, GN-74: a focused read-only entry draws its caret; the blink goes on while typing | `caret.shown_in_read_only` true; typing does not restart the blink |
| R13 | gnome.md 3.14 (G1): the title alone fades in an inactive window | REFUTED as complete | GN-5, GN-66: the header bar's whole content is at 0.5 (title, subtitle, buttons, icons); the window's content is unchanged. GN-64: the frame's shadows change too (E4) | G1 also sets caption buttons and their icons at half in an inactive window |
| R14 | gnome.md 2.43's side note: the wide alert is 600 sp | REFUTED | GN-83.4: `prefer-wide-layout` gave 372 / 558 / 342 at text scale 1 / 1.5 / 2 | Nothing in the spec (§1 does not count that form); the note in gnome.md is wrong |

## 2. Errors without a place

The rows E1 to E35 of [gnome.md](../gnome.md), section *Measured in December 2026*.

## 3. OPEN

"Visible" says whether something a user sees at rest or in normal use needs it.

| # | item | state | evidence | visible | what the spec has to say |
|---|---|---|---|---|---|
| O1 | the popover's arrow, size and shape (K2, backlog 5549) | OPEN | GN-55: a cairo node, not read | yes | a measurement, before K2 |
| O2 | 2.22 `tooltip.max_width` (G2) | OPEN in its exact value | GN-22, GN-69: a long text wrapped in a panel 468 wide, so 360 is wrong; gnome.md computes about 496 for 50 characters. One text read | yes | state the computed limit as computed, or measure one line without spaces |
| O3 | §2.2 `dialog.entrance_transition` (K5) | ANSWERED: [fits.md](../fits.md) T1, and T2 as `Timing::Spring` | GN-84.4: scale 0.812 at 33 ms, peak 1.0166 at 200 ms, plain at 350 ms; fade about 150 ms; exit 133 ms | yes | the fitted curve, its error stated there. `entrance_distance` is 0: it scales about its centre |
| O4 | §2.2 `marks.check`: `MarkShape::Lines` or `Filled` (K2) | ANSWERED: `Lines`, round ([fits.md](../fits.md) M1, M4) | GN-17: a filled outline, 12.23 x 10.15 in the 20 box | yes | the drop-down's and menu's mark is an outline too (gn83: `dropdown30`) |
| O5 | the toast's shadow | ANSWERED | GN-85; gnome.md E56 | yes | two layers of its own, not the popover's |
| O6 | §2.2 `colors.find_highlight` | OPEN | parked facts only: none | little | none, by the parked facts |
| O7 | §2.2 the status colours' text (1.10) | OPEN | style sheet only | yes | keep gnome.md 1.10 |
| O8 | G4: keys of Cinnamon, MATE, Xfce, LXQt (backlog 1155; L51, L153) | OPEN | nothing measured | yes, on those desktops | F1 reads their schemas, as planned |
| O9 | G4: the text scale drawn twice under Xwayland (backlog 5500) | OPEN | nothing measured | yes | as planned |
| O10 | §3 bold faces in gpui (P2) | OPEN | a toolkit trial, not a GNOME fact; GN-8 confirms that GNOME's labels are bold | yes | the trial stays first |
| O11 | §3 icon theme in both schemes (backlog 1671); preset without `portal`; palettes in high contrast (backlog 5777) | OPEN: code to write | not questions a measurement answers | yes | as planned |
| O12 | exceptions 174 | OPEN: not verified | I found no entry text under that number | not verified | - |
| O13 | rows whose value rests on the style sheet alone: 1.8, 1.9, 1.13 (panel), 2.3, 2.14, 2.15, 2.16, 3.4 (pressed item), 3.7 (39 %), 3.11 (the handle's edge line), 3.20 | OPEN, not contradicted | no row and no dump shows them | 2.3 and 2.16 yes, the rest little | keep the values; 2.3 agrees with a hovered card's fill (GN-53) |

## 4. ANSWERED

### 4a. §1's five rows

| item | state | evidence | what the spec has to say |
|---|---|---|---|
| 1.34 | ANSWERED | GN-57: stroke 2 / 4 / 8 at 16 / 32 / 64 | right as written |
| 2.18 | ANSWERED | GN-49: a column view's rows 34 = 18 + 2 x 8 | right as written |
| 2.20 | ANSWERED | GN-26, GN-84.19: handle 3 wide at rest, 8 under the pointer; bar 11 and 24 | right; the widening takes about 200 ms |
| 2.30 | ANSWERED | GN-83.1: 32 / 32 / 36 at text scale 1 / 1.5 / 2 | right: least height only |
| 2.43 | ANSWERED | GN-83.4: 372 / 558 / 600 at 1 / 1.5 / 2 | grows with the text to 1.5; at 2 it is 600, not 744, cause unknown |

### 4b. §2.1

| item | state | evidence | what the spec has to say |
|---|---|---|---|
| `spinner.ring_color` | ANSWERED | GN-57, GN-84.15 | the text's colour at 15 % |
| `FocusIndicator::timeout_ms` | ANSWERED | GN-32, GN-84.13: gone after 2.8 to 3.7 s, on a whole-second clock (an inference) | 3000; an entry's ring also shows after a click |
| `CaretSpec::fade_ms` "GNOME, to be read" | ANSWERED | GN-33, GN-74, GN-83.17 | 300, linear, in and out |

### 4c. §2.2

| item | state | evidence | value |
|---|---|---|---|
| `marks.mixed` | ANSWERED | GN-17; sheet `check_mixed__rest` | 12 x 4 at (4, 8) in the 20 box, round ends |
| `marks.arrow` | ANSWERED | GN-18 | 10.2 x 6.2; expander row 12 x 7, line 2 |
| `menu.submenu_arrow` | ANSWERED | GN-18, GN-47 | 8 x 14.2, opacity 0.3 |
| `menu.check_style`, `check_column` | ANSWERED | GN-47 | no box; mark at 12.9, 18 px radio ring at 10, label at 34; gap 6, which confirms 2.31 |
| `combo_box.list`, `row_padding` | ANSWERED | GN-28, GN-83.6; gn83: `dropdown30__open_row1_hover` | panel directly under the button (0 px), radius 15, padding 6; rows 36, radius 9, text 12 in; hovered fg 10 %; selected: a check mark at the end. Limited by 400 px, not by a number of rows: `max_rows` cannot say it |
| `menu.section_label` | ANSWERED | GN-47 | Bold 11 at 0.55 |
| `segment_gap` | ANSWERED | GN-83.7 | 3 |
| `progress_bar.indeterminate_stripes` | ANSWERED | GN-44, GN-84.17 | none: a block of 20 %, back and forth, about 130 px a second when pulsed every 100 ms |
| `spinner.room` | ANSWERED | GN-83.8 | 0 |
| `dialog.header_padding`, `footer_padding` | ANSWERED | GN-56, GN-83.13, GN-92.18 | alert: 24 at the sides and below, 12 between buttons, the room between its areas GN-92.18; a dialog's header bar 46 high, 6 round its buttons |
| `dialog.button_icons` | ANSWERED | GN-56 | none |
| `dialog.placement` | ANSWERED | GN-14 | centred; an AdwDialog in a 360 wide window is a bottom sheet |
| `layout.overscroll` | ANSWERED | GN-84.18 | no bounce; an edge glow up to 50 px, which no field holds |
| `layout.scroll_chaining` | ANSWERED | GN-25 | at once |
| `toolbar.button_takes_focus` | ANSWERED | GN-83.18 | true |
| `list.ascending_arrow_up` | ANSWERED | sheet `columnview__sorted_asc`, `_desc` | true: up when ascending |
| `timings`: tooltip, submenu | ANSWERED | GN-21, GN-84.2, GN-84.3, GN-84.7 | shows after 500; no time-out; next tip about 75 to 100 after a glide; submenu 0 to open (nested), about 97 to close |
| `tooltip.glides` | ANSWERED | GN-84.3 | false |
| `colors.spelling_error` | ANSWERED | GN-83.25 | #e01b24, a straight 1 px line |
| `group_box` | ANSWERED | GN-60 | GtkFrame: 1 px fg 15 %, radius 12 |
| `message` | ANSWERED | GN-60 | AdwBanner: 46 high, #d4d4d7 / #3d3d42, no icon |
| `badge` | ANSWERED | GN-60 | only the view switcher's: 14 x 13, radius 6.5, accent, Bold 6.6 pt white |
| `tag`, `breadcrumb` | ANSWERED | GN-60 | GNOME has none |

### 4d. §3, §7 and rows with a remark

| item | state | evidence | what the spec has to say |
|---|---|---|---|
| nine accents; 4.3's fallback colours | ANSWERED | GN-2, GN-3, GN-72 | blue #3584e4, teal #2190a4, green #3a944a, yellow #c88800, orange #ed5b00, red #e62d42, pink #d56199, purple #9141ac, slate #6f8396 |
| side bar and spinner do not follow the accent | ANSWERED | GN-50, GN-57 | right as written |
| 4.2, the portal's accent snapped to nine names | ANSWERED | GN-72 | libadwaita snaps; no change on GNOME; the row's low priority stands |
| cursor theme and size, `button-layout` | ANSWERED | GN-1, GN-72 | defaults Adwaita, 24, 'appmenu:close' |
| high contrast, 1.37 | ANSWERED | GN-4 | the table is right but not complete: E29 |
| 3.23, disabled opacity | ANSWERED | sheet `button_flat__disabled`, `toolbar__btn_disabled`, `toolbar__checked_disabled`; GN-76, GN-77 | 0.3 for a flat button, 0.5 for one with a fill. GN-51's 0.5 is the checked one, so no conflict |
| 1.12, caption | ANSWERED | GN-8 | column titles 9.02 pt; subtitles 9.167 pt at 0.55 are another size |
| 1.52, line colour | ANSWERED | GN-46, GN-78 | #dcdcdd / #434346 drawn; gnome.md says #dcdcde / #434347 |
| §7: the dark hovered link | ANSWERED | GN-59 | #ccedff; no run needed |
| §7: the sheet of all widgets | ANSWERED | `probe/out/sheet/` | drawn: light, dark, high contrast, text scale 1.5, right to left, accents; G1 and G2 compare with it |
| §7: a long tooltip | ANSWERED in part | GN-22, GN-69 | see O2 |

## 5. BUILT

| item | state | evidence in `adwaita.rs` | what the spec has to say |
|---|---|---|---|
| 1.17, 1.23 | BUILT | `frame` #0000061f / #ffffff26 | leave G1 |
| 1.27; §2.2 `list.grid_shown`, `alternate_rows` | BUILT | no alternate fill, both false | leave G1, F1 |
| 3.16 | BUILT | `radio()`, PRESSED | leave G1 |
| 2.2 | BUILT | the selected tab has no fill | leave G1 |
| 1.29, 2.34, 2.36 | BUILT | `TAB_ITEM_GAP` 8, `TAB_MIN_HEIGHT` 37, `TAB_PADDING_BOTTOM` 4 | leave G2 |
| 2.33 | BUILT in part | 64 is gone, no least width is stated | G2 states 54 (GN-83.5) |
| 3.22 | BUILT in part | the status bar has no line (sheet `statusbar__rest` agrees) | G2: the side bar's inner edge alone, #00000612 / #0000065c (gn83: `split_nav_800__rest`) |
| 1.37 | BUILT in part | lines at 50 %, disabled 0.4, ring 80 % | G3: the inset lines, tracks, dim text, column title, E29 |

## 6. Left out: nothing changes

Forty-seven rows are confirmed by a measurement and stay in their unit as written.
G1 (24): 1.1, 1.2, 1.4, 1.16, 1.18, 1.19, 1.20, 1.21, 1.22, 1.35, 1.36, 2.4, 2.5, 2.7, 2.9, 3.1, 3.2, 3.3, 3.5, 3.8, 3.12, 3.15, 3.17, 3.19.
G2 (18): 1.11, 1.14, 1.15, 1.24, 1.25, 1.26, 1.28, 1.30, 1.31, 1.32, 1.33, 2.19, 2.44, 2.46, 2.50, 2.54, 3.9, 3.21.
G3 (5): 1.3, 1.6, 1.7, 3.6, 3.18.
Five more are confirmed and named above for another reason: 2.31 (4c), 3.4, 3.10 (4b), 3.11, 3.13. Row 4.1 (`titlebar-font` ignored) is by source only; the reader still reads the key.
