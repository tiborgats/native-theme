# Windows: what the measurements change in 0.8.4

Compared on 2026-12-31 with the release 0.8.3. A row R corrects the row or the sentence it names and beats it; a
row A answers a question of the [specification](../../todo_v0.8.4_desktops-spec.md) of 2026-12-14; a row O is open.
The section numbers (§) in these tables are that specification's as it stood then. What was left to
decide is decided in today's specification. The measured rows themselves: [windows-rows.md](windows-rows.md).

Read for this: rows W-1 to W-105 and goal.md (platform-measure/windows), windows.md, the spec, the rationale's C2, C3 and C11,
`native-theme/src/presets/windows.rs`, `src/windows.rs`, `src/reader/`, `src/watch/windows.rs`, the model's structs, all at
branch v0.8.4-rc1. Nothing was built or run.

- Two values with a bar between them are light | dark. "(computed)" is alpha arithmetic done here over the window #f3f3f3 | #202020
  unless another ground is named. "By source" is a row that read WinUI's files, not a capture.
- prep/v084-spec-windows.md is an earlier look-through (rows to W-74). Where it says "to run", rows W-75 to W-105 now answer
  most of it. Its text must not be copied as it stands.

## 1. REFUTED

"Decision" marks a line that changes a decision or a unit.

| id | item | state | evidence | what the spec has to say instead |
|---|---|---|---|---|
| R1 | §4, Text, step 3: "We ask `Language::Script`"; a locale that differs "is listed in the reader". **Decision** | REFUTED | W-82, 927 locales: `Language.Script` answers `Zyyy` for 140 and rejects 15 sort-order names. Of the locales written in Latin alone 107 differ (103 `Zyyy`, 4 rejected). It never names a wrong script | The exception list would hold 107 names, whose users would get "Segoe UI" for "Segoe UI Variable". Either `GetLocaleInfoEx(LOCALE_SSCRIPTS)`, as W-82 recommends and WinUI does (an `unsafe` call of ours that §8 does not list, so it has to be asked for), or the list of 107 |
| R2 | §4: "Each connector hands its toolkit the name run RW4 finds"; windows.md D1, one family name. **Decision** | REFUTED | No single name works in all three. gpui (W-94): "Segoe UI Variable" silently draws static Segoe UI at 400 for every weight; "Segoe UI Variable Text" (also Display, Small) has real 400, 600, 700. egui (W-96, W-102): "Segoe UI Variable" is right at every weight through `wght`; Text, Display, Small are unknown. iced (W-95): "Segoe UI Variable" only at 400; 600 and 700 fall to the static Semibold and Bold; Text, Display, Small are unknown | A table: gpui "Segoe UI Variable Text", egui "Segoe UI Variable", iced "Segoe UI Variable" at 400 with the static faces above it. If the reader hands out "Segoe UI Variable" and gpui's connector does not translate it, gpui loses its bold and semibold. Iced's mix of two faces is a choice to make: accept it, or keep "Segoe UI" there. Today all three draw static Segoe UI because the theme's body says "Segoe UI" 12 px (W-94 to W-96) |
| R3 | §4, watcher: "Fonts, high contrast, its colours and the caret are announced to top-level windows only"; windows.rs, *Sources not watched*. **Decision** | REFUTED in part | W-100 (two runs, two images): with no window of its own the watcher already calls back for high contrast on (0.6 to 1.5 s) and off, for dark mode and for transparency (about 0.3 s), with the right context. Never for the fonts, the caret time or the animation switch. Fonts: `WM_SETTINGCHANGE` 0x2A or 0x22 to top-level windows within 60 ms, nothing to a message-only window | W4 is smaller: high contrast is done. Option a (hidden window, new `unsafe`) would add the fonts and the animation switch, not the caret. Option b (timer) would add all three. After W3 the message, menu and status fonts give no size and the family follows WinUI's rule, so what a font change still alters must be named before option a is asked for |
| R4 | windows.rs module text: reduced motion is reported by `UISettings::AnimationsEnabledChanged`; the spec does not name the animation switch at all. **Decision** | REFUTED | W-100: `SPI_SETCLIENTAREAANIMATION` broadcasts 0x1043 in 13 ms, but the event never fired in the unpackaged process, on both images; the cause is not known | W4 gets a fourth source: the animation switch. The module text is corrected |
| R5 | §9, W4's test: "a setting changed, the callback comes once" | REFUTED | W-100: high contrast on gives two callbacks (623 and 1,406 ms; 606 and 1,457; windows-2025 619 and 1,079; 585 and 914), off gives one or two | The test asks for at least one callback, and that the theme read after the last one is right |
| R6 | §2.1, `tab.separator`: "the rule under the bar needs nothing new: it is the bar's stroke on its lower side". **Decision** | REFUTED in part | W-89, W-68: the rule is 1 px (#0F000000 \| #19000000) in the tabs' last row. It is open under the selected tab, and joins that tab's outline by 4 x 4 arcs | A plain lower stroke draws a line under the selected tab. Say who opens it: the connector always under the SELECTED tab, or a field. Unit K1 |
| R7 | windows.md D31, W1: segment 30 high; the preset has 28 | REFUTED | W-53: items 59 x 32 fill the 32 high control, 1 px apart. The selected item's own outline takes the place of the track's | 32 for the item and for the control. The preset's track line lies outside (`StrokeAlign::Outside`), so with 32 the control would become 34: the line has to lie inside the 32 |
| R8 | windows.md D11 leaves the transparent track as it is | REFUTED | W-55: the expanded track is #f9f9f9 \| #2c2c2c, 12 wide. Collapsed, no track is seen | `scrollbar.track` has a fill, drawn while expanded only. Also line E3 |
| R9 | windows.md X5: a menu item is 28 high | REFUTED in part | W-45, W-88: 29 for plain, icon, shortcut and disabled items, 28 for toggle and sub items, each in a 4,2,4,2 margin. W-36 saw 36 in one pass, cause not established | One height for all is off by one for some. Say 28 as the least height with the item's own content deciding, or 29. The separator is 1 px in a 3 px element, 3 px from each item box (W-45), which X5 lacks |
| R10 | `dialog.entrance` `ScaleFade` in the preset; §2.2's entrance cell; K5, limits L173. **Decision** | REFUTED for the usual dialog | W-59, W-77, W-98, W-103: a popup dialog's first show is drawn full at once, in every variant tried. The scale 1.05 to 1 (250 ms, opacity in about 83 ms) runs only for `Placement` `InPlace`, or when the same object is shown again. With animations off it never runs. The exit does run in the usual dialog: it grows to 1.05 and fades, gone 111 to 159 ms after `Hide`; at once with animations off from the start (W-81) | Decide which one the preset copies. If the first show: no entrance for `windows-11`, and K5 needs no scaling dialog for Windows. If the authored motion: start scale 1.05, 250 ms, fade 83 ms. The exit is stated either way (line E18) |
| R11 | windows.md D17 and `colors.shadow`: one colour per scheme, about 14 % black. **Decision** | REFUTED | W-37, W-57: three geometries. Reach up / side / down: tooltip 1 / 4 / 8, menu and combo list 2 / 10 / 18 to 20, dialog 13 / 43 to 45 / 76. Dark is about twice light at the edge; none under high contrast. First pixel below, light: 11 % for tooltip and menu in W-37, 16 % and 12 % in W-57, over different backgrounds; not reconciled | Shadow layers per part and scheme. The layers are not fitted; that is O2 |
| R12 | windows.md D2: one line height for body and code text | REFUTED for code text | W-61: Cascadia Mono 1.162 x the size (16.27 px at 14, computed). Body: 1.3301 at every size from 10 to 68 px (W-41) | `typography.monospace` gets a line height of its own, 1.162. Body 1.3301 stands (C2) |
| R13 | windows.md V10: reading the hover time needs new `unsafe` | REFUTED | W-85: `UISettings.MouseHoverTime` gives 400, and 200 at once after a change, also on an object kept from before | Section 4's reader row stands as written |

## 2. Errors without a place

The rows E1 to E30 of [windows.md](../windows.md), section *Measured in December 2026*.

## 3. OPEN

| id | item | state | evidence | what the spec has to say instead |
|---|---|---|---|---|
| O1 | §2.2 `marks.check`, `marks.mixed`, `marks.arrow`: the drawn shapes | ANSWERED: [fits.md](../fits.md) M5 to M8, M18 | W-7 and W-49 give colours and boxes; the glyph of a menu's check is E73E (W-4). No row gives the outline of the animated check, dash or chevron | F1 reads the animated icons' code, or takes the outline from kept captures. No new run needed |
| O2 | The shadows' layers (C11, K4; R11) | ANSWERED: [fits.md](../fits.md) S5 to S8 | W-37, W-57 hold the profiles, not a fit | A fit on the kept captures, before K4. No run |
| O3 | `spinner`: ring, room, U31's stroke 3 (preset 4) | OPEN, **visible** | goal.md G257 open; no W row measures it | U31 by source stands for the stroke. One capture for the ring and `spinner.room` |
| O4 | `progress_bar` of unknown length | OPEN, **visible** | goal.md G218 unknown | F1, as written |
| O5 | D23, U28, `splitter.grip`; the Toolkit's sizer and card at 8.3 | OPEN, **visible** | no W row; values by source at 8.2.251219 | F1, as written |
| O6 | Hovered segment under high contrast (backlog 1636) | OPEN, **visible** there | no W row | W2, as written |
| O7 | The dialog's dark areas (X2: #2b2b2b over #202020) | OPEN, **visible** | W-39 is light only; no drawn dark value found in the rows | By source until a dark capture is read |
| O8 | Opening and closing motion of menu, tooltip, popover and combo list; the parts' motion | OPEN, visible as motion | goal.md G79, G120, G145, G191, G211, G267 unknown; the host's recorder has frames 30 to 60 ms apart (W-44) | By source (F1). A faster recorder only if the source does not say it. Measured on 2027-01-02: the tooltip, the popover, the calendar and the progress bar (W-136 to W-139; in dark too, W-166); the menu and the combo list were not in that run |
| O9 | Corners of the combo box's list | OPEN, **visible** | W-11: not read | F1 |
| O10 | `menu.section_label`; `group_box` in the Toolkit; `dialog.button_icons` | OPEN | goal.md G190 unknown; WinUI has no group box (rows.md, *What stays open after this work*), the Toolkit was not checked; no row says a dialog's buttons have no icon, and windows.md D30 is about the dialog's own icon | F1, as written |
| O11 | `layout.overscroll`, `scroll_edge_fade`, touch at an inner area's end | OPEN | rows.md: not attempted | F1. The wheel is answered: A24 |
| O12 | `colors.spelling_error` | OPEN, **visible** in text fields | rows.md: not attempted | F1 |
| O13 | `typography.rendering` in the three toolkits; optical size there | OPEN, **visible** | WinUI: greyscale, gamma 1.8, contrast 1, DirectWrite's greyscale one (W-42; 0.5 is ClearType's). No capture of a toolkit's text was read. Default optical size is 10.5 in egui's and iced's lookup (W-95, W-96) | F1's "checks that" stays; the claim "holds in all three toolkits" is not verified |
| O14 | RW4's Chinese line drawn by each toolkit | OPEN, **visible** for those users | WinUI's own is read (W-61). W-94 to W-96 asked for Latin names only | One line per toolkit on the runner; the probes exist |
| O15 | Another accent than #0078d4, on controls and title bars | OPEN | not settable on the image (W-71, W-93, W-97) | The derived shades stay by source |
| O16 | Which events or messages report `AutoHideScrollBars`, hover time, double click, the title-bar switch | OPEN | W-100 did not change them | Section 4 says "its event watched" for V8: not verified. Try it in W4's test |
| O17 | W5's test: the system's mode switched while the gpui showcase runs | OPEN | W-87 kept the system light and sent a broadcast: the bar stayed light under a dark theme, attribute 0. The mode can be set on the image (W-93, W-97) | The test stands and can be run |
| O18 | A display language other than en-US | OPEN | W-83: the override does not reach an unpackaged host | Step 2's font names are read (A6); the drawn result is not |
| O19 | D37, V9: the caret's time-out of 4,240 ms as drawn | OPEN | read from code only; W-70 gives blink time 530 | By source, as written |
| O20 | Backlog 5798: an explicit accent's `colors.info` origin; contrast colours under a palette | OPEN | no measurement concerns it | W1, as written |

## 4. ANSWERED

| id | item | state | evidence | what the spec has to say instead |
|---|---|---|---|---|
| A1 | §1 D7 | ANSWERED | W-49: a disabled empty box is #f3f3f3 \| #202020, the window itself | Stands: alpha 0, a constant of its own |
| A2 | §1 D15; D11 to D13 | ANSWERED | W-55: 2 px thumb collapsed, also while the pointer is over the content; 6 px only once the pointer is on the bar. #868686, expanded #8a8a8a \| #9a9a9a, #9f9f9f: one brush on two grounds (computed) | "6 only with the pointer on the bar". One colour, no hover colour |
| A3 | §1 U33 | ANSWERED | W-89: rounded at the top, flares of 4 at the bottom | Stands. See E5 for the line |
| A4 | §1 U37 | ANSWERED | W-28: 14 hovered, by source; W-54: 17 x 14 pressed, drawn | Add the pressed size |
| A5 | §4 "The size is the builder's"; V1, U19, V5 | ANSWERED | W-41: 14 px, "Segoe UI Variable" 400; today's theme 12 px (W-94). Bar 12 wide (W-55) | Stands |
| A6 | §4 step 2, `ja` and `ko` | ANSWERED | W-83: `LanguageFontGroup` gives Yu Gothic UI and Malgun Gothic | Stands |
| A7 | §4 V11, enlarged text | ANSWERED | W-43: 25.82 px line at 14 px and 150 %, 94.79 at 68; the formula times 1.3301 gives both (computed) | Stands |
| A8 | §4 reader: V8, D16 | ANSWERED | W-31: true on both images; W-99: the bar hides | Stands. `overlay_scrollbars` true |
| A9 | §4 reader: hover time (backlog 5467) | ANSWERED | W-60, W-85: tooltip after 2 x the hover time, live | Stands. Add the next tooltip: 1 x the hover time, so the reader fills the reshow delay too; `SystemOverrides` has a field for neither |
| A10 | §4 reader: double click, drag distance (L181) | ANSWERED | W-70: 500; W-31: `SM_CXDRAG` 4 | Stands |
| A11 | §4 reader: the caret (V9) | ANSWERED | W-70: blink 530, `UISettings` caret width 1; the system's own `CaretTimeout` 5000 is not read by WinUI (D37) | Stands |
| A12 | §4: is a change of the caret time announced (RW6) | ANSWERED: no | W-100: `SetCaretBlinkTime` 800 read back; no message to any window, no callback | "Read again whenever another message arrives" is the only way without a timer. An input to R3's choice |
| A13 | §4, focused field (D22, backlog 576): no ring | ANSWERED | W-51: by Tab and by click no pixel outside the box changes; W-12 by source | Stands. Connectors must draw no ring round a field |
| A14 | §4, contrast themes; D33 to D35 | ANSWERED | W-80: a second theme (High Contrast White) can be set; every colour follows the system colours, the parts are the same. Hyperlink and disabled field have no line of their own in that row | W2's test can use both themes |
| A15 | §4, title bar in the application's scheme (W5) | ANSWERED | W-97: `DWMWA_USE_IMMERSIVE_DARK_MODE` 1 gives #202020 with white text. Without it an unpackaged window keeps a light bar even in the system's dark mode | Stands, with one more reason: a window that sets nothing is light under a dark system |
| A16 | §4, accent on title bars (V13, backlog 1130, RW5) | ANSWERED | W-86, W-97: the active bar is the plain accent #0078d4 with white text in both schemes; the inactive bar does not change. The switch is `HKCU\Software\Microsoft\Windows\DWM`, `ColorPrevalence` | The reader reads the switch by `windows-registry` and lays the accent over the active title bar. How W4 hears of it: O16 |
| A17 | §2.1 `slider.thumb_dot` (X10); U24 | ANSWERED | W-52: about 10, 14 and 8 at rest, hovered, pressed, in the accent, 0.9 and 0.8 of it; W-10: handle 22 as drawn | Data ready |
| A18 | §2.1 `dialog.button_row`; X2 in light | ANSWERED | W-39: row 80 high, #f3f3f3; line #e5e5e5; content #ffffff | Only the fill is missing: `area_line`, `header_padding`, `footer_padding` exist (B2) |
| A19 | §2.1 `tab.separator` | ANSWERED | W-89: 1 x 16, #0F000000 \| #15FFFFFF, hidden beside the selected and the hovered tab | The hiding rule goes to K1 |
| A20 | §2.1 `segmented_control.indicator` (L204); §2.2 `segment_gap` | ANSWERED | W-53: 16 x 3, accent, 1 px above the bottom; gap 1. W-14 by source: 8 x 3 pressed | Data ready |
| A21 | §2.2 `menu.submenu_arrow`, `submenu_offset` | ANSWERED | W-3, W-46, W-76: glyph E974 at 12, 24 before it, mirrored; #9E000000 \| #C5FFFFFF, pressed the same; disabled #5C000000 \| #5DFFFFFF. W-47: overlap 4 | Data ready |
| A22 | §2.2 `menu.check_style`, `check_column` | ANSWERED | W-4: E73E at 12; column 28, 56 with an icon too | Data ready |
| A23 | §2.2 `combo_box.list`, `row_padding` | ANSWERED | W-56, W-93: #f9f9f9 \| #2c2c2c; W-11: outline 1 px, room 4, items 11,5,11,7, least width 80 | Data ready but the corners (O9) |
| A24 | §2.2 `layout.scroll_chaining` | ANSWERED | W-30, by source: the wheel does not chain | State none |
| A25 | §2.2 `dialog` paddings, `placement` | ANSWERED | W-16, W-39: 24; title 12 above the content; centred | Data ready |
| A26 | §2.2 tooltip times, `tooltip.glides` | ANSWERED | W-60: closes 201 to 225 ms after leaving; the next one waits 1 x the hover time after a gap up to 122 ms, 2 x from 253 ms, either between; no time-out in 10 s; no glide at 400. A hover time of 200 was not settled | The model counts the window from the last show, WinUI from the leaving: say so in F1 |
| A27 | §2.2 `toolbar.button_takes_focus` | ANSWERED | W-67: Tab visits every button, a click takes no focus | One `Option<bool>` cannot say both; a second field, or a stated limit |
| A28 | §2.2 `sidebar.width` | ANSWERED | W-23, W-66: 320 | Data ready |
| A29 | §2.2 `StatusForeground` | ANSWERED | W-19: glyphs in `TextFillColorInverse`; the preset states #ffffff \| #000000e4 already | Nothing to add |
| A30 | §2.2 `message`, `badge`, `breadcrumb`, `tag` | ANSWERED | W-19, W-64: message 48 at least, drawn 50, icon 16, 14 to the title; W-20, W-64: badge 16 high, no gap between icon and text; W-21, W-63: breadcrumb 26 high. WinUI has no tag (rows.md) | Data ready; `tag` stays unstated |
| A31 | D8, D9 | ANSWERED | W-90: a disabled row's label at opacity 0.3 | Stands |
| A32 | D21, backlog 1615; L138 | ANSWERED | W-56, W-93: dark menu, tooltip and list #2c2c2c, opaque; reduced transparency changes no drawn value | D21 is no longer NO SOURCE. L138 closed for Windows |
| A33 | X4 | ANSWERED | W-45: dark line #3d3d3d, which is #15FFFFFF over #2c2c2c (computed) | Stands |
| A34 | Backlog 1555 | ANSWERED | W-67: checked #1875c5 hovered, #3183cb pressed \| #47b2e9, #43a1d2 | Data ready |
| A35 | L208 | ANSWERED | W-50: disabled dot #ffffff \| #000000, as the preset states | Close it |
| A36 | RW1 popups | ANSWERED | W-36, W-37, W-45, W-56, W-57, W-76, W-93 | Made. Left: O2 |
| A37 | RW2 controls; backlog 55, 2489 | ANSWERED | W-49: a checked box hovered has outline and fill at 0.9 of the accent; W-50, W-51, W-55, W-93, W-99 | Made |
| A38 | RW3 code font | ANSWERED | W-61 (R12) | Made |
| A39 | RW4 fonts; backlog 5961 | ANSWERED | W-82, W-85, W-94 to W-96, W-102 (R1, R2) | Made. Left: O14 |
| A40 | RW6 live; backlog 277, 1041 | ANSWERED | W-100; W-101, W-104: stock icons are 48 and 64 px at 150 and 200 % in a DPI-aware process, 32 in an unaware one; glyphs as asked | Made. Left: O17. Backlog 1041 needs no change for Windows in an aware application |
| A41 | §8, the hidden window's calls | ANSWERED | W-100 (R3): needed only for the fonts and the animation switch | Ask only if option a is still wanted. A second question joins it: `GetLocaleInfoEx` (R1) |

## 5. BUILT

| id | item | state | evidence | what the spec has to say instead |
|---|---|---|---|---|
| B1 | §2.1 `checkbox.container`, `radio.container` | BUILT, the model | `CheckboxWidget` and `RadioWidget` have the part; `windows-11` passes it empty | Data only: ring 7 px out at the sides, 3 above and below, by keyboard only (W-8, W-51) |
| B2 | §2.1's line and padding of the button row; most fields of §2.2 | BUILT, the model | `DialogWidget`: `area_line`, `header_padding`, `footer_padding`, `placement`, `button_icons`, `exit_transition`; `MenuWidget`: `check_style`, `check_column`, `submenu_offset`; also `segment_gap`, `glides`, `sidebar.width`, `spinner.room`, `Marks`, the timings | Data only for Windows |
| B3 | `SystemOverrides::overlay_scrollbars`, `double_click_ms`, `drag_threshold_px`, `caret_blink_timeout_ms` | BUILT, the model | the struct in `reader/mod.rs`; the Windows reader fills none of the first three | W3 fills them. `tooltip_show_ms` does not exist yet |
| B4 | `SpinnerKind`, `StrokeAlign::Outside`, `RequiredValue::StatusForeground` | BUILT, the model | `widgets/spinner.rs` (`Arc`, `Icon`), the preset's outside strokes, `required.rs` | `windows-11` does not state `Arc` yet |
| B5 | Backlog 5798's first part: the checked tool button's label | BUILT | preset `toolbar()`; windows.md D50 | Keep only O20 in the row |
| B6 | §7's host at WinUI 2.7.2 | BUILT, outside this branch | W-75: every value equal at 2.7.2 and 2.5.1 | The host is on `v0.8.4-probes-winui`; `tools/winui-host` is not on v0.8.4-rc1 |

Not built, checked in the code: `slider.thumb_dot`, the button row's fill, `splitter.grip`, `tab.separator`,
`segmented_control.indicator`, `SystemOverrides::tooltip_show_ms`, `MarkShape::Filled`, W5's DWM call (it appears in no Rust file).

## 6. Counts

| state | lines |
|---|---|
| REFUTED | 13 |
| errors with no place | 30 (10 stated wrong or missed, 20 unstated) |
| OPEN | 20 |
| ANSWERED | 41 |
| BUILT | 6 |

Left out because nothing changes, 39:

- 33 rows of windows.md that no measurement contradicts and that 0.8.4 builds as planned. W1: D3 to D6, D10, D18, D24 to D30, D32,
  D40, U9, U12, U43, U44, U46, X1, X3, X6 to X9, X11, X12 (28). W3: D14, V2, V3, V4, V6 (5).
- 3 cells of section 2.2: `list.grid_shown` with `alternate_rows`, `list.ascending_arrow_up`, `colors.find_highlight`.
- 3 rows of section 8: the DWM call, `tools/os-probe`, the two hosts.
