# v0.8.4: the open entries section 10 of the specification does not list, each with its unit

Sorted on 2026-12-31 at the release 0.8.3. Two sources: the entries of [todo.md](todo.md) of the classes
`[error 0.8.4]` and `[measure 0.8.4]` that came after the specification's table was made (179), and the faults found
while 0.8.3 was built that stand in no entry yet ("pending (N)", 122; unit D0 gives each an entry in todo.md, so that the
release check sees them). The units themselves, with their order: the
[specification](todo_v0.8.4_desktops-spec.md), section 9, and the [plan](todo_v0.8.4_desktops-plan.md). Where this file and
the specification disagree, the specification holds.

Decided on 2026-12-31: gpui sweep F7 and F8 are closed (a chart's grid takes the separator's colour and a table's foot the
window's: mappings chosen earlier, with their reason, and no platform has another value for either).

**Five entries neither part holds:** backlog 5875 (K3); 6024 (M1, with macOS 18); 5848 (G1 and W1, with GNOME 1.1, 1.4 and
Windows U37; Material's and iOS's part moves to 0.8.5); 5674 (I1, its sentence in S5); 5631 (E2, which first tries
`FontTweak::hinting`; if that changes nothing it becomes `[toolkit]`).

## Part 1: the gpui connector and its showcase

Read at v0.8.3 (10dde1d9a). Nothing was built, run or measured. "The kit" is gpui-component with gpui-base.

**How to read "still true".** (code): read at v0.8.3. (entry): the entry's text was taken, the code not read again. (30 Dec list): the pending list says so; not read again.
**The column 1.2.0.** "no" with a reason was read in the kit's 1.2.0 source. A plain "no" rests on the survey [the survey](todo_v0.8.4_gpui-kit-1.2.0-survey.md) (no public part removed, no new colour) or on the matter being ours alone.

Input: **76 entries** of docs/todo.md (gpui alone, or gpui's share of a shared one) and **40 items** of the pending list. the list of entries says 179 at its head; it holds 174.

| kind | entries | pending | sum |
|---|---|---|---|
| CODE | 23 | 11 | 34 |
| SHOWCASE | 9 | 12 | 21 |
| UPSTREAM | 30 | 4 | 34 |
| VALUE | 1 | 3 | 4 |
| MEASUREMENT | 5 | 4 | 9 |
| DOCUMENT | 0 | 5 | 5 |
| nothing left (built, or no defect) | 8 | 1 | 9 |
| sum | 76 | 40 | 116 |

### 1. Units

A batch is about 75 minutes. "+0": fits a batch the unit has anyway. "survey": a task of [the survey](todo_v0.8.4_gpui-kit-1.2.0-survey.md), a unit of its own in this release. The batches are estimated from the size of the items. An item that needs several units stands in each.

#### New units

| unit | scope | size | batches | items |
|---|---|---|---|---|
| **P4** | item views: selection modes of tables, lists and trees, Ctrl+Home/End where nothing is selected, the Menu key, the stated grid line. Branches w14 and w16 are brought onto 0.8.3 and compiled for the first time | L | 3; the least certain number here, since about 5 250 uncompiled lines meet files changed since | 4: KDE K809; the Menu key; one row selected; Ctrl+Home and Ctrl+End |
| **P5** | tabs and button pens: tab drag (branch w15), Ctrl keys, the fill under the line, outer corners, the Folder bar, icon and label places of push and tool buttons | L | 3 | 7: round 29 row 10; KDE K325; tab drag; the selected tab's fill; pending (499), (568), (567) Folder |
| **P6** | fields, drop-down and small colours: first row, the rows' label and icon, a press in the padding, the masked field, the selected token, the ghost label, the title bar's line, the check box's focus | M | 2, after A1 | 9: check box focus; sweep F9; first row; drop-down icon; KDE K862; pending (574), (571) press, (600), (557) |
| **P7** | icons: chevrons, minus and ellipsis, pixel icons, two-colour icons, Material's window glyphs. Together with T2, which writes the same files | M | 2, T2 included | 6: GNOME GN-77; backlog 5295; pending (563), (536), (567) Minus, (567) Ellipsis |
| **P8** | the letter of a group box's title; the tab's split label | M | 1 | 2: group box letter; marked letter in a fallback face |
| **P9** | gpui's share of K7 and K8 of part 2: keys and presses outside KDE (section 3) | L | 3, taken from egui's 1 + 2, not estimated from gpui's code; after A1 | the ten rows of section 3, not among the 116 |
| **P10** | the kit's own widgets: entries get their class, missing limits rows, two trials (window shadow, font hinting). For a `worker`, not a builder | M | 1, after T1 and T5 | 37: the 31 entries and 6 pending items marked P10 in section 2 |

New units together: 15 batches, T2 included.

#### Existing units that grow

| unit | scope added | batches | items |
|---|---|---|---|
| P3 | icons looked up at the size they are drawn; the trial of the Markdown box | +1 | 2: limits L48, L49 |
| K2 | spinner sizes | +0 | 1: sweep F10 |
| K5 | a dialog's start scale | +0 | 1: ScaleFade |
| S1 | tags, avatars | +0 | 2: D12, D24 |
| S2 | looks of the pictures of 30 December; the showcase without `widgets` | +2 | 13: the two entries without `widgets`; pending (576) Text, (297), (583) alert, (567) spinner texts, (547) groups, (571, 574), (567) Tree, (571, 576), (567) DataTable, (567) GroupBox, (567) badge |
| S5 | one sentence | +0 | 1: pending (265) |
| S7 | the table header's text; homes of tool buttons | +0 | 2: pending (534), (523) homes |
| T3 (survey) | segmented toggle sample | +0 | 1: D26 |
| T4 (survey) | page keys and Ctrl | +0 | 1: step 10 |
| T5 (survey) | disabled Link and Slider; the text of 3311 | +0 | 2: D29 and D30; backlog 3311 |
| T7 (survey) | the draft ids, with the citations | +0 | 1: pending (234) |
| T9b (survey) | the editor's providers | +1 | 1: D28 |
| T9d (survey) | the dock and 1.1.0's parts, starting from the code that revert 0ba47bd20 took out | +0 | 2: D32; GPUI Kit 1.1.0 |
| G1 | a look at a picture | +0 | 1: pending (588) |
| G2 | scrim; a look at the tab strip | +0 | 2: pending (521), (547) inspector |
| W1 | scrim; the flat button that is on | +0 | 2: pending (521), (530) |
| M1 | scrim; tool bar padding and gap | +0 | 2: pending (521); sweep F13 |
| F1 | a table right to left | +0 | 2: rows end at the far edge; pending (72) |
| F2 | the wheel on macOS | +0 | 1: a notch is 3 lines |
| F3 | the wheel on Windows; the ring after the window comes back | +0 | 2: a notch is 3 lines; pending (349) |

Growth together: 4 batches. In no unit: 11 closed, 1 unknown, 1 for 0.8.5.

**Order.** T1 (the kit's move) comes before P4 to P8: they are then compiled and reviewed once, at 1.2.0. P4 comes first, as its branches age. P4 and P5 mostly write different files (tables, lists, trees; tabs, buttons), but w15 also touches `table_parts.rs`. P6 and P9 share the drop-down and wait for A1. S1, S2 and T9a to T9d all write `demo.rs`: one after the other.

### 2. All items

#### Entries of docs/todo.md

| key | still true | 1.2.0 | kind | unit | size | why |
|---|---|---|---|---|---|---|
| GNOME GN-77 (gpui share) | yes (code) | no | CODE | P7 | S | The tab strip's scroll buttons (`tab_bar/scroll.rs`) draw the NavBack and NavForward icons. The core's chevron role comes first. |
| KDE K809 | part (code) | no | CODE | P4 | S | Menu bar, shortcut gap and placeholder are built. Left: the grid line is a constant 1 (`GRID_LINE` in `table_parts.rs`) instead of `list.grid_width` (written on w15), and the DataTable's header line. |
| KDE K811 (gpui share) | built (code) | no | NONE | closed | - | The showcase reads the stated menu bar padding, status bar gap, tab bar line and table lines. |
| KDE K152 | built (code) | no | NONE | closed | - | `demo::TableLook::of` reads the table variant. No key of kde-breeze's table header is left in docs/showcase-exceptions.toml. |
| (no key) limits, 2026-12-23: a press on a check box gives it no focus (gpui share) | yes (code) | no | CODE | P6 | S | `widgets/checkbox.rs` suppresses the focus at a press under every theme. Needs a core datum first. |
| gpui round 29, the audit's row 10 left | yes (code) | no | CODE | P5 | S | `keys_select` in `tab_bar.rs` returns on any modifier, so Ctrl+Left/Right and Ctrl+Tab do nothing. The wheel is built. |
| gpui sweep F7 | yes (code) | no | CODE | closed | S | The chart grid takes the separator's colour. That mapping was decided (issue #4, D2), and no platform states a chart grid. See section 6. |
| gpui sweep F8 | yes (code) | no | CODE | closed | S | The table foot takes the window's fill, decided in the v0.5.8 specification. See section 6. |
| gpui sweep F9 (gpui share) | yes (code) | no | CODE | P6 | S | `title_bar_border` is the window's border, although KDE states no line there (K848, K914). |
| gpui sweep F10 (gpui share) | yes (code) | no | CODE | K2 | S | `of_size` in `widgets/spinner.rs` scales three size classes by 0.75, 0.875 and 1.5, ratios with no source. |
| gpui sweep F13 | yes (code) | no | VALUE | M1 | S | The showcase's `TOOLBAR_PADDING` 8 and `TOOLBAR_GAP` 4 stand where a preset is silent. macos-tahoe's is M1's; ios-13's and material-3's are 0.8.5's. |
| backlog 2878 | yes (code) | no: `resolve_font` still panics in gpui 0.3.0 and GPUI Fast 0.1.25 | UPSTREAM | P10 | S | A request only. The showcase copes with a copy of the font stack's names, so nothing shipped is wrong. |
| KDE K325 (gpui share) | part (code) | no | CODE | P5 | M | The tab label is built. The push button's pen is written on w15 (f0f43245f). `qt_push_button_with_icon_x` and `qt_tool_button_with_icon_x` are used nowhere in gpui. |
| backlog 3008 | yes (code) | no | UPSTREAM | P10 | S | The kit's own PopupMenu takes one surface style. `widgets::Menu` draws the theme's. |
| backlog 3040 | yes (code) | no | UPSTREAM | P10 | S | The kit's selected row sets no letter colour for the selection's fill. Our list and table do. Needs a limits row. |
| backlog 3055 | yes (code) | no | UPSTREAM | P10 | S | The kit's Checkbox letters its label in `foreground`. `widgets::Checkbox` takes the theme's. Needs a limits row and a small test. |
| backlog 3077 | yes (code) | no: `shadow_size` is the one setting found; the body of `frame_shadow` not read | MEASUREMENT | P10 | S | The window's shadow is a literal. The trial on KWin (P/trials/g16_frame_trial.rs) comes first. |
| backlog 3089 | yes (code) | no | UPSTREAM | P10 | S | The kit's Input letters its placeholder in the muted colour. `widgets::TextField` draws the theme's. Needs a limits row. |
| backlog 3108 | yes (code) | no: 3 px at 0.5, as before | UPSTREAM | P10 | S | The kit's ring has a fixed width. Our widgets draw the theme's. |
| backlog 3139 | yes (code) | no | UPSTREAM | P10 | S | The kit's segmented tab bar fills the chosen segment with the window's colour. `widgets::SegmentedControl` draws the theme's. Needs a limits row. |
| backlog 3148 | yes (code) | no: `button_icon.rs` is unchanged | UPSTREAM | P10 | S | The kit's Button drops an icon's own size. Needs a limits row. |
| backlog 3209 | yes (code) | only the disabled look changes | UPSTREAM | P10 | S | The kit's Toggle has no colour of its own for "on". Needs a limits row. |
| backlog 3290 | yes (code) | no: `button.rs` is still the one reader | UPSTREAM | P10 | S | The kit's shadow switch reaches buttons only. |
| backlog 3311 | yes, its text is out of date | changes it: one common disabled look at half strength, still not the theme's | UPSTREAM | T5, P10 | S | The entry is written again with T5. Needs a limits row. |
| backlog 3370 | yes (entry) | not verified | UPSTREAM | P10 | S | The kit has no style for a menu row or a button's tooltip. Ours draw both. |
| backlog 3387 | yes (code) | no: tree, settings page and message scroller still lay the bar over the content | UPSTREAM | P10 | S | Rows run under the scroll bar in four of the kit's views. No setting found. |
| backlog 3499 | yes (entry) | not verified | UPSTREAM | P10 | S | Four requests from issue #4, each worked round. |
| backlog 3564 | yes (code) | no: no hover style in `select.rs` or `combobox.rs` | UPSTREAM | P10 | S | The kit's Select has no hovered look. `widgets::DropDown` has one; a test of its hovered field is to be added. |
| backlog 4626 | yes (entry) | not verified | UPSTREAM | P10 | S | A request to free drawn pictures from memory. Nothing drawn is wrong. |
| backlog 4718 | yes (entry) | not verified | UPSTREAM | P10 | S | The kit's inner sizes are out of reach. Our widgets have their own. |
| backlog 4734 | yes (entry) | not verified | UPSTREAM | P10 | S | The same request for a button's height and icon gap. Merge it into 4718. |
| backlog 4867 | yes (code) | no: the field still takes its own fill and border | UPSTREAM | P10 | S | The kit's ColorSelect ignores the caller's style. `widgets::ColorField` is ours. |
| backlog 5034 | yes (code) | no: the same three public parts, no getter | UPSTREAM | P10 | S | The connector sets the preference itself (`set_motion_preference`), so nothing is wrong. Needs a limits row. |
| backlog 5295 | yes (code) | no | CODE | P7 | S | Material's maximize and restore glyphs are the full-screen ones. Lucide's part is built. |
| backlog 5369 | yes (entry) | `is_focus_visible` is still there; the five controls not verified | UPSTREAM | P10 | S | Five of the kit's controls show the focus after a key only. Ours follow the theme. |
| GPUI Kit 1.0.0, D12 | yes (entry) | no | SHOWCASE | S1 | S | White and black tags are not shown: a sample, or the stated reason. |
| GPUI Kit 1.0.0, D26 | yes (entry) | the group becomes one Tab stop | SHOWCASE | T3 | S | No sample of a segmented toggle group. |
| GPUI Kit 1.0.0, D28 | yes (entry) | adds more of them | SHOWCASE | T9b | M | The editor's providers are not shown. The same page as T9b's work. |
| GPUI Kit 1.0.0, D18 | no defect | no | NONE | closed | - | The Settings search can be switched off. One sentence in its Widget Info, with T9d. |
| GPUI Kit 1.0.0, D29 and D30 | yes (entry) | changes both looks | SHOWCASE | T5 | S | No disabled Link and no disabled Slider is shown. Built once, at 1.2.0's look. |
| GPUI Kit 1.0.0, D25 | no defect | no | NONE | closed | - | The place of the fn key in a shortcut's text. Nothing of ours is wrong. |
| GPUI Kit 1.0.0, D24 | yes (entry) | no | SHOWCASE | S1 | S | No avatar with a failed picture or a free size. Goes with backlog 5445. |
| GPUI Kit 1.0.0, D22 | no defect | charts change again | NONE | closed | - | The charts' layout is the kit's. T9a reads the charts anyway. |
| GPUI Kit 1.0.0, D32 | yes (code) | not verified | SHOWCASE | T9d | S | The showcase has no DockArea at 0.8.3. The reverted code has one, see the next row. |
| GPUI Kit 1.1.0 | yes (code) | the same parts | SHOWCASE | T9d | M | The code exists: 84e160919, d06d5f069, d98db6e89 and e2baf0695 are in 0.8.3's history and were taken out again by 0ba47bd20 (17 files, 1114 lines). |
| (no key) gpui and egui: Alt and the letter of a group box's title (gpui share) | yes (code) | no | CODE | P8 | M | `FocusFirstChild` is nowhere in gpui's sources; gpui has no group box of its own. |
| (no key) gpui: the Menu key opens no context menu | yes (code) | no | CODE | P4 | S | Shift+F10 is built. The Menu key is written on w14 and w16, not compiled. |
| (no key) an open drop-down's rows all take one padding (gpui share) | yes (code) | no | CODE | P6 | S | `first_row_padding` is nowhere in gpui. |
| (no key) the core's drop-down has no icon field (gpui share) | yes (code) | no | CODE | P6 | S | A search of `drop_down.rs` shows only the arrow's icon. The core field (A1) comes first. |
| KDE K862 (gpui share) | yes (code) | no | CODE | P6 | S | `row_text` in `drop_down.rs` falls back to the list's label where the drop-down states none. |
| (no key) gpui's tables, lists and trees select one row | yes (code) | adds a cell range and a fill column to the kit's table; our part stays | CODE | P4 | L | Written on w14 and w16: about 5 250 lines in 15 files, never compiled. 0.8.3 changed the same files many times since. |
| (no key) gpui's tab bar cannot be dragged | yes (code) | the kit gets tab reordering of its own (T9d) | CODE | P5 | M | Written on w15 (`tab_bar/drag.rs`, 762 lines), not compiled. |
| (no key) gpui's text does not follow font hinting | yes (entry) | not verified | MEASUREMENT | P10 | S | One trial on the hidden display, then the text of the [toolkit] entry that exists. |
| (no key) showcase without `widgets`: menu bar titles | yes (entry) | no | SHOWCASE | S2 | S | The titles are lettered as menu rows (`MenuLook::of`, `demo::menu_bar`). |
| (no key) showcase without `widgets`: titles and fill when inactive | yes (entry) | no | SHOWCASE | S2 | S | They come from the active theme. The same functions as the row above. |
| limits L26 | built (entry) | no | UPSTREAM | P10 | S | `widgets::PartFrame` puts the line where the theme says. Left are the kit's own widgets. |
| limits L28 | built (code) | no | UPSTREAM | P10 | S | Our parts and bars draw a line per side. Left are the kit's own. |
| limits L48 | yes (code) | not verified | CODE | P3 | M | Icons in the kit's widgets are looked up for 16 px, whatever size they are drawn at (`WIDGET_ICON_SIZE`). |
| limits L49 | yes (entry) | no: `text/node.rs` draws the box itself, no setting found | UPSTREAM | P3 | S | The task box in Markdown. P3 makes one trial; without a way in it becomes [toolkit]. |
| limits, design run 15: a notch of the wheel is taken as 3 lines | yes (entry) | no | MEASUREMENT | F2, F3 | S | macOS and Windows. gpui's Windows code reads the system's line count itself (`events.rs`). macOS is still to be read. |
| limits, design run 15: the rows end at the last column's far edge | yes (entry) | not verified | MEASUREMENT | F1 | S | Right to left only. Code (about two rounds) follows only if a platform's table does otherwise. |
| limits, design run 15: Ctrl+Home and Ctrl+End change nothing | yes (entry) | no | CODE | P4 | S | A table that selects neither rows nor columns. Part of the selection modes on w14. |
| limits, design run 6: ScaleFade's start scale (gpui share) | yes (entry) | no | CODE | K5 | S | The core field comes first. |
| limits, design run 15: Ctrl with an arrow key and Page Up or Down step 10 (gpui share) | part (entry) | its number field takes the page keys | CODE | T4 | S | Built only where the theme names KDE's behaviour. GNOME: page keys ten, Ctrl nothing (GN-83.21, as part 2 reads it). |
| limits, 2026-12-23: the selected tab's fill runs under its whole line | yes (code) | no | CODE | P5 | S | The fallback path in `tab_bar.rs`. Seen only through a translucent line. |
| limits, 2026-12-23: a marked letter drawn in a fallback face (gpui share) | part (entry) | no | CODE | P8 | M | The fallback face is [toolkit] already. Left: the tab's split label and the group box. Arabic joins and combining marks: see section 6. |
| limits, 2026-12-23: the connector's menus on X11 | yes (entry) | no | MEASUREMENT | unknown | - | Needs an X11 session of KWin, which this machine does not have. |
| exceptions 221 (gpui share) | built | no | NONE | closed | - | The key is gone from docs/showcase-exceptions.toml. |
| exceptions 493 | yes (entry) | not verified | UPSTREAM | P10 | S | gpui lays boxes on whole pixels. The key is gone. The entry "gpui lays each length on a device pixel" is [toolkit] already. |
| exceptions 698 | yes (code) | no | UPSTREAM | P10 | S | Each renderer smooths a one-pixel ring its own way. The exceptions file gives that reason already. |
| exceptions 769 | built (entry) | no | UPSTREAM | P10 | S | Left is the kit's own Input, which halves a disabled text's colour. The key is gone. |
| exceptions 775 | built for KDE (entry) | no | UPSTREAM | P10 | S | Left is the kit's own Input and its ring. adwaita's key is gone. Our field's ring under adwaita was not looked at here: K3 checks it. |
| exceptions 831 | built (entry) | not verified | UPSTREAM | P10 | S | Left is the kit's own Select and its muted arrow. The key is gone. |
| exceptions 862 | built (entry) | no | NONE | closed | - | Without `widgets` the kit's own 4 px stand, as the README says. Material's key is 0.8.5's. |
| exceptions 869 | built (entry) | no | NONE | closed | - | The key stands with the capture's own reason. |
| backlog 5523 | yes (code) | no: `settings.rs`, `resizable.rs` and `dock.rs` are unchanged | UPSTREAM | P10 | S | The divider in Settings and the dock's outer edge have no setter. The draft for upstream (docs/issues/0004, settings divider) went with revert 0ba47bd20. |

#### Items of the pending list (the number is the input's)

| key | still true | 1.2.0 | kind | unit | size | why |
|---|---|---|---|---|---|---|
| pending (574) ghost button's label at rest | yes (code) | no | CODE | P6 | S | `ghost_button` in `toolkit/variants.rs` takes the secondary button's label colour. |
| pending (576) Text button's border vanishes | yes (code) | no | SHOWCASE | S2 | S | The sample's own border goes transparent under the pointer. |
| pending (523) date field's arrows 34 x 34 | yes (code) | no | NONE | closed | - | part 2 reads GN-61: the calendar's buttons are 34 x 34. So gpui is right. |
| pending (499) icon a fraction of a pixel off | yes (30 Dec list) | no | CODE | P5 | S | The same pens as KDE K325. |
| pending (297) stop button's width | yes (code) | no | SHOWCASE | S2 | S | `StopSquare::of` uses the button's least height as its width too. kde-breeze does not reach it. |
| pending (530) side panel button is grey | yes (code) | no | VALUE | W1 | S | windows-11 states no fill for a flat button that is on. The audit calls that intended (WinUI has none); W1 confirms it. |
| pending (583) alert's buttons 28 high | yes (30 Dec list) | no | SHOWCASE | S2 | S | The kit builds them, but `AlertDialog::footer` takes buttons of ours (1.1.0 and 1.2.0). |
| pending (563) pixel icons keep the text colour | yes (code) | no | CODE | P7 | M | `demo::icon_button` draws SF Symbols and Segoe pictures without a tint. iced's share is the other list's. |
| pending (536) trash icon in one colour | yes (README) | not verified | CODE | P7 | M | A Breeze icon with two theme colours. Drawing it as a picture in those colours was not tried. |
| pending (567) Minus and Dash show a cross | yes (code) | no | CODE | P7 | S | `list-remove` is a cross in Breeze. Which Breeze name is a plain minus: not verified. |
| pending (567) Ellipsis shows a menu icon | yes (code) | no | CODE | P7 | S | `overflow-menu` is asked for first; `view-more-horizontal` should be. |
| pending (567) texts beside spinners too high | yes (code) | no | SHOWCASE | S2 | S | `label`, `caption` and `printed_label` pin themselves to the top of the row. |
| pending (571) press in a field's padding | yes (30 Dec list) | not verified | CODE | P6 | M | The room belongs to our frame, not to the kit's input. |
| pending (600) disabled masked field drawn as selected | yes (code) | no | CODE | P6 | S | `masked_all` needs the focus, which a disabled field does not count as having. |
| pending (547) first two input groups without a frame | yes (30 Dec list) | not verified | SHOWCASE | S2 | S | The two are refined with `geometry::input`, the third is not. That is the lead; the cause was not traced. |
| pending (557) selected token's text | yes (code) | no: `token.rs` still letters it in `foreground` | CODE | P6 | S | A style of ours can letter it, since the caller's is applied last. |
| pending (588) token chip in adwaita dark | yes (30 Dec list) | no | MEASUREMENT | G1 | S | The fill is the tag's stated one. Look again with GNOME's pictures; no change before that. |
| pending (576) ColorSelect's Palette and HSLA | yes (code) | no | UPSTREAM | P10 | - | The kit's segmented tab bar again: backlog 3139. |
| pending (571, 574) last row rounded above empty room | yes (code) | no | SHOWCASE | S2 | S | `render_item` tells every last row that it ends the view. |
| pending (567) Tree has no icons | yes (code) | no | SHOWCASE | S2 | S | `demo::tree` passes the label alone. |
| pending (571, 576) tree row's looks | yes (code) | no | SHOWCASE | S2 | M | Hover, unfocused selection and arrow room are the sample's own. Build it from `ListRow`. |
| pending (567) DataTable text 2 to 3 px high | yes (30 Dec list) | not verified | SHOWCASE | S2 | S | The cause was not traced (`render_td`). |
| pending (72) tables right to left | yes (entry) | not verified | MEASUREMENT | F1 | - | The same as "the rows end at the last column's far edge". |
| pending (568) outer corners of unselected end tabs | yes (code) | no | CODE | P5 | M | kde states corners for the selected tab only, so a core value comes first. iced has the same. |
| pending (567) Folder tab bar: chosen tab not told | yes (code) | the bar paints its tabs, in the same colours | CODE | P5 | S | Both colours are #eff0f1 under kde. A fill given to the Folder bar solves it. |
| pending (547) inspector's tab strip is white | yes (30 Dec list) | no | MEASUREMENT | G2 | S | We draw `tab.bar`'s fill. Compare it with libadwaita's picture first. |
| pending (589, 605) popover text touches the edge | yes (30 Dec list) | no | VALUE | 0.8.5 | S | material-3 states no padding there. |
| pending (521) scrim outside KDE | yes (code) | no | VALUE | G2, W1, M1 | S | gpui reads `colors.scrim` already. |
| pending (567) GroupBox Outline under adwaita | yes (code) | no | SHOWCASE | S2 | S | `demo::group_box` gives every variant the card's look. |
| pending (583, 604) the kit's side bar: hover looks selected | yes (code) | no: hover is still the selected colour at 0.8 | UPSTREAM | P10 | S | One colour serves both states. `widgets::Sidebar` draws both. |
| pending (576) Settings: revealed row and arrow | yes (code) | no: the flash takes the text selection's colour | UPSTREAM | P10 | S | No setting found for it. |
| pending (567) badge: white on pale | yes (code) | no | SHOWCASE | S2 | S | `demo::badge` gives no colour. With `.color` the kit picks a readable one. |
| pending (576, 596) calendar's hovered day | yes (code) | no: `calendar.rs` is unchanged | UPSTREAM | P10 | S | The kit takes the push button's hover fill, one colour for many widgets. |
| pending (349) focus ring after the window comes back | yes (code) | not verified | MEASUREMENT | F3 | S | Windows 11 here. Android is 0.8.5's. |
| pending (234) draft ids `KQ-` | yes (code) | no | DOCUMENT | T7 | S | 36 left in 14 files. The mapping is P/kde-measure/batch/kq-mapping.md. |
| pending (370) limits row for the kit's Input and Select | yes (code) | no | DOCUMENT | P10 | S | The README has the sentence, the limits file has no row. |
| pending (534) text box of the table's header | yes (30 Dec list) | no | SHOWCASE | S7 | S | Not compared today. |
| pending (523) homes of the tool buttons | yes (30 Dec list) | no | DOCUMENT | S7 | S | Cells of docs/showcase-elements.toml. |
| pending (265) text of limits L218 (gpui share) | yes (30 Dec list) | no | DOCUMENT | S5 | S | A sentence out of date. |
| pending (373, 385) entries to give another class | yes (docs) | no | DOCUMENT | P10 | S | Done by section 5. |

### 3. gpui's share of entries the other list holds (unit P9)

part 2 builds these for egui and iced in its new units K7 and K8 and leaves gpui's share to this list. The entries name native-theme alone, so they are not among the 76. "What gpui has" is from a search of its sources for the datum's name, not from reading each path.

| entry | what gpui has |
|---|---|
| KDE K667, with the mnemonic underline mode of GNOME, Windows and macOS | `widgets/mnemonic.rs` draws the line; when it shows outside KDE is open |
| KDE K264 (number field's step) | `text_field.rs` reads the input's behaviour; see also T4 |
| KDE K759 (long press) | no reader found |
| KDE K705 (press outside a menu) | `widgets/menu.rs` |
| a macOS list takes the focus at a press | lists and tables read `list.interaction`; a new variant is needed |
| KDE K267 (list keys) | read by the drop-down, list row, keys, table and view frame |
| KDE K278 (side bar keys) | read by `sidebar.rs` |
| KDE K555 (menu keys) | read by `menu.rs` and `menu/scrollers.rs` |
| KDE K185 (drop-down keys) | `drop_down.rs` reads `combo_box.interaction` |
| KDE K503 (a half row) | read by `table_mirror.rs` |

### 4. The same fault twice

- exceptions 769 and 831 and pending (370): the kit's Input and Select. One limits row.
- exceptions 769 and backlog 3311: a disabled part at half strength in the kit.
- backlog 4734 is a part of backlog 4718.
- backlog 3139 and pending (576) ColorSelect: the kit's segmented tab bar.
- backlog 3108, backlog 5369 and exceptions 775: the kit's focus ring.
- pending (72) and the entry "the rows end at the last column's far edge".
- KDE K325 and pending (499): the pens of an icon and a label.
- KDE K809's spinner sizes and sweep F10.
- GPUI Kit 1.0.0 D32 and GPUI Kit 1.1.0: the dock.
- The group box's letter: an entry of its own, and a part of the entry on fallback faces.
- limits L26 and L28: the lines of the kit's own widgets.
- exceptions 493 and the [toolkit] entry "gpui lays each length on a device pixel".
- pending (571, 574) and pending (571, 576): rows built by hand in the showcase.
- KDE K264's number field and the entry on steps of ten.

### 5. What changes its class

The way looked for was the same each time: a public setter, a style the caller gives, or a colour of the theme that this part alone reads. Either none was found, or a widget of ours is the way and draws it. P10 reads the rows marked "not verified" once at 1.2.0 before it writes the class.

*2027-01-01, unit P10 read them all at GPUI Kit 1.2.0.* Three rows came out otherwise than sorted here: backlog 3209
is ours to draw (the caller's style reaches a `Toggle` that is on; built by unit P11), limits L28 no longer holds and is closed, and the
font hinting needs no trial, its entry closed into the `[toolkit]` one. The entries in docs/todo.md hold what was
read.

**Becomes [toolkit]: 28 entries.** Reason: the kit's own widget is what is left, and nothing of ours can reach the part.
- Menus and tooltips: backlog 3008, 3370.
- Letter colours: backlog 3040 (selected row), 3055 (check box), 3089 (placeholder).
- Fills and looks: backlog 3139 (segments), 3209 (toggle), 3290 (shadow switch), 3311 (disabled), 3564 (hovered Select).
- Focus: backlog 3108, 5369; exceptions 775.
- Sizes: backlog 3148, 4718, 4734, 4867.
- Lines and dividers: limits L26, L28; backlog 5523.
- Scroll bars over the content: backlog 3387.
- Fields: exceptions 769, 831.
- Drawing itself: exceptions 493 (whole pixels), 698 (smoothing).
- Only after a trial: backlog 3077 (shadow), the hinting entry, limits L49 (Markdown box, tried by P3).

**Becomes [toolkit]: 4 pending items**, each as a limits row: (576) ColorSelect, (583, 604) side bar, (576) Settings, (576, 596) calendar.

**Becomes [wish]: 4 entries.** Reason: nothing shipped is wrong without it.
- backlog 2878: the font check is worked round in the showcase.
- backlog 3499: four requests, each worked round.
- backlog 4626: memory only.
- backlog 5034: the connector sets the preference itself.

**Closed: 10 entries.**
- Built: KDE K811 (gpui share), KDE K152, exceptions 221, 862, 869.
- No defect: GPUI Kit 1.0.0 D18, D22, D25.
- Decided mappings, if section 6 is answered so: sweep F7, F8.

**Closed: 1 pending item**: (523) date field's arrows.

**Becomes [unknown]: 1 entry**: the connector's menus on X11. No such session can be started here.

The other 33 entries and 35 pending items keep their class until their unit is built.

### 6. Decisions, and what is not worth a change

- **sweep F7 and F8 need one line.** Either the mapping stands (chart grid = separator, table foot = window) and both close, as counted here. Or the kit's own value stands where the theme is silent, a small change that fits P6. For closing: both were decided earlier, with a reason. Against: F9 has the same shape and is treated the other way, because KDE is known to draw no line there.
- Not worth a change: Arabic joins and combining marks under a mnemonic's line (cost out of proportion); exceptions 698 (below what can be seen); pending (588) unless GNOME's pictures say otherwise (the theme's own value).
- backlog 2878: the pending list (373) says [toolkit], this list [wish]. The classes at the head of docs/todo.md speak for [wish].
- backlog 5295: the pending list (373) puts Material's half in 0.8.5. Here it goes with P7, which has the file open.

### 7. Against the specification and the prep papers

- The specification has no unit for the move to GPUI Kit 1.2.0 (T1 to T11). The plan's close-out says no toolkit moves unless it fixes a row.
- S1's backlog 5432, S7's exceptions 569 and K5's backlog 3815 have no open entry any more.
- S2's backlog 6108 is open in docs/todo.md but built (`Shown` in `tab_bar.rs`; backlog-verified-3, row 386).
- Section 6 says 106 icon names. It is 107 today and 108 at 1.2.0.
- docs/todo.md says 1.1.0's parts stand on branch v0.8.3-gpui-w12. That branch is gone; the code is in the history, under the revert 0ba47bd20.
- Section 10's limits rows L41, L45, L76, L98, L107, L110 and L176 have no entry of their own. The limits file names the backlog entry that holds each.

### 8. Not verified

- 1.2.0's state of backlog 3370, 3499, 4626, 4718, 4734 and 5369, exceptions 493 and 831, limits L48.
- Which Breeze icon is a plain minus.
- The causes of pending (547) input groups and (567) DataTable text.
- Whether w14, w15 and w16 compile. Their commits say they were not compiled.
- Our field's focus ring under adwaita (exceptions 775).

## Part 2: the core, egui, iced, their showcases, documents and scripts

Read at v0.8.3 (10dde1d9a). Nothing was built, run or measured. Sources: the list of entries, prep/pending-sorted-0.8.4.md, the rows under platform-measure, docs/todo_v0.8.3_correct-values-facts, the code.

**How to read "still true".** (code): the place was read at v0.8.3. (rows): a measured row says so. (entry): the entry's text and its date were taken, the code not read again. (30 Dec list): the pending list of 31 December says so, not read again. "Not verified": it rests on a picture of 30 December.

| | in a unit | [toolkit] | [wish] | [unknown] | closed | 0.8.5 | only gpui's left | sum |
|---|---|---|---|---|---|---|---|---|
| entries of docs/todo.md | 63 | 5 | 26 | 0 | 18 | 0 | 1 | 113 |
| items of the pending list | 75 | 3 | 0 | 1 | 2 | 1 | 0 | 82 |

The input holds 174 entries, not 179 (five have a second line). 61 of them are gpui's alone and are listed at the end; 113 are treated here. Four of the closed ones (KDE K811, the focus at a press, gpui sweep F9, KDE K862) are closed for the core, egui and iced only: gpui's share stays open in the gpui list.

### 1. Units

A batch is one builder's run: about 25 minutes in the core, 75 to 90 in egui and iced. "+0" means the item fits a batch the unit has anyway. An item that needs several units stands in each.

#### Core lane

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **A1** | grows | the delay of a mnemonic's line, a dialog's start scale, the icon of a drop-down's row, and the variants and fields K7 and K8 need | +1 (25 min) | S | 4: KDE K667; (no key) the drop-down has no icon field; limits, 2026-12-23: The mnemonic underline mode of GNOME, Windows and macOS; limits, design run 6: `ScaleFade`'s start scale is not stated |
| **G1** | grows | an inactive window, the hover fill of an expander and the hover lines; the citations of the values it takes | +0 | S | 6: backlog 604; backlog 624; backlog 835; backlog 1216; backlog 1538; pending (309) uncited lines, adwaita |
| **G2** | grows | the values that end iced's borrowing (menu item, separator, section, columns, open list, segments, dialog paddings, the calendar's popup), side bar metrics, table lines, rich text, a progress bar's label, check rows, scrim, expander's content | +1 | M | 20: backlog 835; GNOME GN-46; KDE K721; KDE K237; sweep 9; KDE K241; sweep O1; sweep O3; sweep O4; sweep O6; sweep O8; sweep O12; sweep O13; backlog 5481; pending (542) flat button on and disabled, adwaita; pending (522) check row's height; pending (522) grid and header lines; pending (521) a scrim's colour; pending (533, 547, 569) expander's content, adwaita; pending (309) uncited lines, adwaita |
| **G3** | grows | high contrast of GN-46; closes 1111 and 2295 last | +0 | S | 4: backlog 624; backlog 1111; GNOME GN-46; backlog 2295 |
| **W1** | grows | the same list for Windows, the disabled fills and lines, the scroll handle, the expander's padding | +1 | M | 25: backlog 413; backlog 604; backlog 624; backlog 1538; backlog 2321; sweep 9; KDE K241; backlog 3782; sweep O1; sweep O3; sweep O4; sweep O6; sweep O8; sweep O12; sweep O13; pending (606) tool button's padding; pending (522) check row's height; pending (586) a disabled progress bar; pending (522) grid and header lines; pending (587) a disabled tab bar's line; pending (599) titles of a disabled bar; pending (521) a scrim's colour; pending (564) expander's padding right, Windows; pending (531) a disabled side bar item; pending (587) a disabled scroll bar's handle |
| **W3** | grows | nothing new: its rows close two entries | +0 | S | 2: backlog 1702; backlog 2353 |
| **M1** | grows | the same list for macOS, the check box's corner read from the renders, disabled parts, hover fills removed | +1 | M | 28: backlog 413; backlog 604; backlog 835; backlog 904; backlog 915; backlog 1216; backlog 1538; backlog 2418; KDE K721; sweep 9; sweep O1; sweep O3; sweep O6; sweep O8; sweep O12; sweep O13; pending (606) tool button's padding; pending (522) check row's height; pending (586) a disabled progress bar; pending (522) grid and header lines; pending (581) a disabled chosen row, macOS; pending (580) alpha 217 and 216; pending (587) a disabled tab bar's line; pending (599) titles of a disabled bar; pending (521) a scrim's colour; pending (531) a disabled side bar item; pending (587) a disabled scroll bar's handle; pending (311) status_bar called native, macOS |
| **C1** | NEW | icons and KDE's leftovers in the core: black in a style attribute, a tint's alpha, Adwaita's names for check and busy, the disabled tool bar and caption glyph under unread colours | 1 (25 min) | M | 5: backlog 544; (no key) kde-breeze's disabled tool bar colour, unread Header; pending (14) black in a style attribute; pending (563) the colour's alpha in an icon; pending (594) a caption glyph under an unknown bar |

#### Units through all lanes

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **K1** | grows | segments' corners | +0 | S | 1: sweep O12 |
| **K2** | grows | icon roles for a chevron to the start and to the end, read by the three tab bars; the arc's sweep and period | +0 (inside its batches) | M | 3: GNOME GN-77; sweep O6; sweep O11 |
| **K3** | holds | the ring's part per platform is its own scope | +0 | - | 1: backlog 558 |
| **K5** | grows | the start scale, read by the three dialogs | +0 | S | 1: limits, design run 6: `ScaleFade`'s start scale is not stated |
| **K6** | grows | the dialog's paddings; GNOME's value above the progress bar (one variant) | +0 | S | 2: KDE K237; sweep O13 |
| **K7** | NEW | small behaviours whose reading exists: a press outside a context menu, a long press, a mnemonic's line while Alt is held, a macOS list's focus at a click, the number field's step of ten | egui 1, iced 1 (core in A1; gpui's share is the gpui list's) | M | 7: (no key) a macOS list takes the focus at a press; KDE K667; KDE K264; KDE K759; KDE K705; limits, 2026-12-23: The mnemonic underline mode of GNOME, Windows and macOS; limits, design run 15: Ctrl with an arrow key and Page Up or Down step 10 |
| **K8** | NEW | keys of lists, side bars, menus and drop-downs on GNOME and macOS (and Windows, once F1 has read WinUI's source, which is open and may be read) | egui 2, iced 2 (core in A1; gpui's share is the gpui list's) | L | 5: KDE K267; KDE K278; KDE K555; KDE K185; KDE K503 |

#### egui lane

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **E1** | grows | the line on one side only | +0 | S | 1: limits L61 |
| **E2** | NEW | faults of egui's own widgets as the connector styles them: slider and number box, check box, tab, drop zone, text field, the caret of TextEdit, parts not dimmed | 3 (75 to 90 min each) | L | 17: KDE K806; pending (573) Frameless' hover outline; pending (563) the colour's alpha in an icon; pending (572) pressed check box's white outline; pending (573) selected text in the slider's box; pending (573) the page moves 4 px at a click; pending (572) the number box shrinks 1 px; pending (595) the number box's corners; pending (548) the knob has the rail's colour; pending (566) the rail above the box's middle; pending (548) a disabled slider's value box; pending (548) a stray dot in the bar; pending (548) text at the field's top edge; pending (566) a DragValue's number and unit; pending (572) the chosen tab loses its side lines; pending (559, 566) the drop zone's colour; pending (544) parts not dimmed under kde-breeze |
| **E3** | NEW | native-theme-egui-widgets: the group box's letter, the drop-down's first row and icon, a menu's width, a title's click, a disabled bar, the expander's fill, PATIENCE, the Hebrew title | 2 | L | 10: (no key) Alt and the letter of a group box title; (no key) the drop-down's first row padding; (no key) the drop-down has no icon field; (no key) egui-widgets PATIENCE; limits, 2026-12-26: A Hebrew header title is measured narrower than Qt sizes its section; limits, 2026-12-23: A labelled control has no mnemonic; (no key) a menu's width, iced and egui; pending (593) a click beside a title sorts; pending (599) titles of a disabled bar; pending (564) expander.header's fill, egui and iced |

#### iced lane

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **I1** | grows | iced_aw's date picker and tab bar, an open list's corners, tiny-skia's translucent line | +1 | M | 5: KDE K241; limits L125; sweep O8; pending (549) an open list's square corners, iced; pending (549, 558, 565) no chosen tab in iced_aw's bar |
| **I2** | NEW | the iced connector's own faults: disabled tool button and placeholder, slider ends, carets, tab corners, table frame and rows, link box, submenus in context, a group box that can be checked, a menu's width, the expander's fill | 3 | L | 15: limits, 2026-12-24: Alt and a letter: no group box that can be checked, another toolkit's ; limits, 2026-12-23: A row of `context` opens no submenu; (no key) a menu's width, iced and egui; KDE, sweep K6; pending (538) fill of a checked, disabled tool button, iced; pending (565) a slider's square groove ends; pending (577) caret as high as the field, iced; pending (538) a disabled placeholder, iced; pending (524) a caret over two columns, iced; pending (565) fills over the frame, iced table; pending (577) row heights 20 and 30, iced; pending (526) focus frame under a hover line; pending (568) square outer corner of end tabs, iced; pending (564) expander.header's fill, egui and iced; pending (577) a link's square hover box, iced |

#### Showcases, documents, scripts

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **S3** | grows | the Basic list by the crate's widget; toggle, card and tool bar icons; five samples | +1 | M | 11: 2026-12-29, left by f82d33c0b; (no key) the egui showcase's Basic list by hand; pending (535, 560, 607) side-panel toggle's icon; pending (572) the colour list opens at its top; pending (572) the chosen tab loses its side lines; pending (566) text buttons 5 px higher, egui; pending (566) a label broken inside words; pending (566) a line not wider than its area; pending (575, 597) a click swaps First and Second; pending (572) a title under Copy; pending (575) on_native_hover_text |
| **S4** | grows | pixel icons, two dialogs, four samples, a control with a letter | +1 | M | 8: limits, 2026-12-24: Alt and a letter: no group box that can be checked, another toolkit's ; pending (563) icons made of pixels, iced showcase; pending (582) no arrow at Recent, iced; pending (601) dialogs reset the page's scroll, iced; pending (529) sections touch, macos-tahoe; pending (556) 0.5 printed as 0px; pending (565) the Grid sample's swatches; pending (549, 570) the empty Canvas sample |
| **S5** | grows | limits rows L20, L218 and one for gpui-component's own fields; draft probe numbers in comments; claims now measured; the cells of platform-facts | +1 (no build but the doc tests) | M | 10: backlog 624; backlog 2295; backlog 2321; backlog 2353; KDE K243; pending (234) draft probe numbers; pending (265) limits L218; pending (435) limits L20; pending (370) no limits row for gpui-component's own Input and Select; pending (373, 385) classes to change in todo.md |
| **S6** | grows | FILES of check_known_errors.py: a row's release by its section. First of all units, since new GN rows wait for it | +0 | S | 1: pending (350) gnome-black-box.md counts as 0.8.3's |
| **S7** | grows | keys for a corner, an icon's colour and a table title's box; two homes | +1 | M | 5: pending (532, 540) no key for a corner's radius; pending (537) no key for an icon's colour; pending (534) a table title's text box; pending (523) no home for the tool button's sizes; pending (82) no home for sidebar.item_focus |

#### Measuring

| unit | | scope added | batches | size | items |
|---|---|---|---|---|---|
| **F3** | grows | two questions for the Windows run: the ring after a return to the window; a press outside a context menu | +0 | S | 1: pending (349) the ring after a return to the window |
| **F4** | NEW | one offscreen KDE probe of three questions: the face and width of a Hebrew header title, the text's place in an editable drop-down, a disabled icon in a drop-down's list. No Plasma session | 1 run, no build | S | 3: (no key) the drop-down has no icon field; limits, 2026-12-26: A Hebrew header title is measured narrower than Qt sizes its section; KDE, sweep K6 |

**Added batches in all (my estimate):** core 5 (A1, G2, W1, M1, C1), egui 9 (K7 1, K8 2, E2 3, E3 2, S3 1), iced 8 (K7 1, K8 2, I1 1, I2 3, S4 1), documents and scripts 2 (S5, S7), one probe (F4). At the batch times given: core about 2 hours, egui 11 to 14, iced 10 to 12, side by side.

**Order.** S6's row first. A1 before K7 and K8. The values of G2, W1 and M1 before I1 and before judging the pictures of E2 and I2: several faults (the slider's square ends, the open list's corners, a menu's borrowed sizes) no longer show once the value is stated. F4 before E3's Hebrew title and drop-down icon.

**If time is short,** K8 is the one large piece. It is worth it: an application on GNOME or macOS whose list ignores Up and Down feels broken. Next to go would be E2's items marked "not verified", after one look at each picture.

### 2. The group "The other desktops' ..." (25 entries)

| entry | answered by a row? | does anything seen or felt depend on it? | what a connector does today, unstated | verdict |
|---|---|---|---|---|
| KDE K705 | GNOME, macOS yes; Windows no | felt: the press also clicks what lies under it | lets the press through | **state**, K7 |
| KDE K759 | GNOME, macOS yes; Windows no | felt: a long press does nothing in egui after 0.8 s | the toolkit's limit | **state**, K7 |
| KDE K667 | GNOME, Windows yes; macOS has none | seen: no letter works or is marked | strips the mark | **state the mode**, A1 and K7; the line's place stays the toolkit's |
| KDE K264 | GNOME, macOS yes; Windows no | felt: the number field's step only | text keys follow the system already | **state the step**, K7 |
| KDE K721 | GNOME, macOS yes | seen: the header's lines | draws none in egui | **state colour and width**, G2, M1; not the pixel rule |
| sweep 9 | yes, all three | seen: side bar, switch, step column | the toolkit's sizes | **state**, G2, W1, M1 |
| backlog 5481 | GNOME yes; Windows, macOS no | seen where Markdown is shown | the toolkit's look | **state GNOME's**, G2; the others [unknown] |
| KDE K237 | GNOME yes; the others show no value | seen where an application shows the value | no value or the toolkit's | **state GNOME's**, G2, K6 |
| KDE K267, K278 | GNOME, macOS yes; Windows no | felt: no keys in iced's and egui's lists and side bars | binds no key | **state**, K8 |
| KDE K555 | GNOME, macOS yes; Windows in part | felt | the toolkit's few keys | **state**, K8 |
| KDE K185 | GNOME, macOS yes; Windows no | felt: iced's list takes no key | iced none, egui its own | **state**, K8 |
| KDE K503 | GNOME yes; macOS no | felt a little: a half row stays half | never scrolls it whole | **state GNOME's** inside K8 |
| KDE K252 | GNOME yes: nothing is snapped | no | the same | the toolkit's own |
| KDE K558 | GNOME yes (GN-70) | at most one device pixel | the toolkit's rounding | the toolkit's own |
| KDE K412 | yes: centred | at most one pixel | centres | the toolkit's own |
| KDE K334, K269 | GNOME in part (GN-61) | at most one device pixel | the toolkit's grid | the toolkit's own |
| KDE K266, K181 | heights yes, the odd pixel no | one pixel | centres | the toolkit's own |
| KDE K251 | no | less than a pixel | its own shaper's width | the toolkit's own |
| KDE K178 | GNOME yes (no fade); the others no | a few frames | the toolkit's | the toolkit's own |
| KDE K123, K756, K757 | yes: the part does not exist | no | - | closed |

Worth stating: 13 (K705, K759, K667, K264, K721, sweep 9, 5481, K237, K267, K278, K555, K185, K503). The toolkit's own: 9. No such part: 3. No new measurement is needed on GNOME or macOS; Windows needs two questions to F3 and WinUI's key handling read in F1.

### 3. KDE's own entries

- **Closed:** K811 (egui, iced), K815, K969, K970, trace 699 (`icons.set`), exceptions 221, 831 and 869, pending (590).
- **[wish], nothing seen or felt rests on them:** K823 (no connector reads the key repeat), K913 at 1.25 to 2 (one device pixel), K973 and K984 (no connector uses the figure), `theme_change` (no reader), the selected row's edge at further scales, the busy bar's frames, K674's rest, the empty icon theme, a slanted double click, two taps.
- **Kept, F4:** the Hebrew header title, the editable drop-down's text place, a drop-down row's icon.
- **Code:** the unread Header value and the caption glyph (C1), K806 (E2), a menu's width (E3, I2), the group box's letter (E3).
- So no run on the real Plasma session is needed for any item of this list.

### 4. All items

#### Entries of docs/todo.md

| key | still true at v0.8.3 | kind | unit | size | why |
|---|---|---|---|---|---|
| backlog 413 | yes (code) | VALUE | W1, M1 | S | windows.rs states #c2c2c2/#a0a0a0, Windows D11 to D13 and W-55 give #00000072/#ffffff8b with no hover change; macos.rs' thumbs against MAC-CTL-10 and macOS 21 to 24, 117. |
| GNOME GN-77 | yes (code) | CODE | K2 | M | No icon role for a chevron to the start or the end exists in icons/types.rs; a role pair in the core, then the three tab bars' scroll arrows. |
| backlog 544 | yes (code) | VALUE | C1 | S | Answered by GN-83.26: Adwaita has object-select-symbolic for the check and no busy icon (libadwaita draws a spinner); the names today are dialog-ok and process-working-symbolic. |
| backlog 558 | yes (rows) | CODE | K3 | M | Answered by GN-15, GN-16, W-8, W-51 and F2F-3: on Windows the ring goes round box and label; K3's scope already. |
| backlog 604 | yes (entry) | VALUE | G1, W1, M1 | M | Answered for GNOME (GN-5, GN-64, GN-66) and macOS (window rows of run F2); Windows changes the title bar only in the rows read. |
| backlog 624 | yes (rows) | VALUE + DOC | G1, G3, W1 (rows of section 10); S5 for the cells | S | A collecting entry: every value in it is a row of section 10 (GNOME 1.1, 1.2, 1.3, 1.9, 1.10, 1.23, Windows D23); left are cells of platform-facts. |
| (no key) a macOS list takes the focus at a press | yes (entry) | CODE | K7 | S | Measured (F2F-2.3, F2F-4.1, F2I-3): a click gives an AppKit table the focus; one datum, read by the lists of egui and iced (and gpui). |
| backlog 835 | yes (rows) | VALUE | G1, G2, M1 | S | Same rows as GNOME 1.31, 1.33, 3.8 and macOS 46, 100, 101, 102: closes with them. |
| backlog 904 | yes (entry) | VALUE | M1 | S | Answered by MAC-CTL-1.1: the pointer draws nothing on these controls, so the unsourced hover fills go. |
| backlog 915 | yes (entry) | VALUE | M1 | S | Answered by MAC-CTL-2.1 to 2.4: a disabled, checked box; the dark mark of macOS 15 is unstated and wrong. |
| backlog 1111 | yes (entry) | CODE | G3 | S | What is left of it is GN-46's two entries: closes with them. |
| GNOME GN-46 | yes (entry) | VALUE | G3 | M | GN-46's dumps hold every value; G3's high contrast. |
| GNOME GN-46 | yes (rows) | VALUE | G2 | S | The unchecked outline is 2 px, not 1: the same fault as GNOME 1.18 (GN-41, GN-46). |
| backlog 1216 | yes (code) | VALUE | G1, M1 | S | GNOME 3 % of the text (platform-facts 2.27, GN-54), macOS none (MAC-CTL-1.1), Windows the arrow's button only (W-22, W-69); the community presets inherit; ios and material are 0.8.5's. |
| backlog 1538 | yes (entry) | VALUE | G1, W1, M1 | S | GN-41 (20 % off), W-7, macOS none; Material's part is 0.8.5's. |
| KDE K806 | yes (code) | CODE | E2 | S | Nothing in native-theme-egui reads caret.shown_in_read_only, input.caret_typing or caret.direction_mark for egui's own TextEdit; the crate's own fields do. |
| backlog 1702 | yes (entry) | CODE | W3 | S | Settled by Windows D37: 4240 ms at a blink time of 530, WinUI's own 5 s rule, not the system's CaretTimeout. |
| backlog 2295 | yes (rows) | VALUE + DOC | G3 (closes last); S5 for the cells | S | Every value is a row of gnome.md in section 10. |
| backlog 2321 | yes (entry) | DOC | S5, W1 | S | The card's line and Learn's gaps: cells of platform-facts 2.20 and 2.26; the card row is Windows U46, no shadow. |
| backlog 2353 | yes (entry) | CODE + DOC | W3; S5 | S | (1) is Windows V8, in W3; (2) is a sentence in a document. |
| backlog 2418 | yes (entry) | MEASUREMENT | M1 | S | No row states the box's radius; the renders exist (box 14 on macOS 15, 16 on 26), so it is read from them, no new run. |
| KDE K558 | yes (code) | MEASUREMENT | [wish] | S | A popup's rounding to a device pixel: at most one device pixel; GN-70 gives GTK's (nothing snapped), which is what None does. |
| KDE K412 | yes (code) | MEASUREMENT | [wish] | S | A dialog's half pixel: GN-14, GN-83.13, W-16 and MAC-18.1/18.6 say centred, which the connectors do. |
| KDE K721 | part (rows) | VALUE | G2, M1 | S | The header's lines and separators are visible and measured (GN-49, MAC-CTL-11.1, 11.2): stated as colours and widths; their device-pixel rule stays the toolkit's own. |
| KDE K252 | yes (code) | MEASUREMENT | [wish] | S | GN-70: GTK covers areas and snaps nothing, as the connectors draw at None; no new variant needed. |
| KDE K251 | yes (code) | MEASUREMENT | [wish] | S | How a platform measures a text's width: below one pixel, and each toolkit draws with its own shaper. |
| KDE K667 | yes (code) | CODE | A1, K7 | S | GNOME's line shows while Alt is held, after 300 ms (GN-11, GN-35, GN-84.14); Windows and macOS draw no line. The line's place stays the toolkit's own. |
| KDE K334 | yes (code) | MEASUREMENT | [wish] | S | The date table's device pixels: at most one. |
| KDE K269 | yes (code) | MEASUREMENT | [wish] | S | The same table's names' cell: at most one device pixel. |
| KDE K267 | yes (code) | CODE | K8 | M | Measured (GN-29, F2I-3; Windows not): at None the lists of iced and egui bind no key at all, so Up and Down do nothing. |
| KDE K278 | yes (code) | CODE | K8 | M | Measured (GN-83.19, F2I-3; Windows not): at None the side bars take presses only. |
| KDE K555 | yes (code) | CODE | K8 | M | Measured (GN-27, GN-84.7, F2I-11, MENUS-4.7; W-47, W-76 in part): at None iced's menus take only iced_aw's keys, egui's only egui's. |
| KDE K185 | yes (code) | CODE | K8 | M | Measured (GN-28, F2I-5; Windows not): at None iced's drop-down takes no key, closed or open. |
| KDE K264 | part (code) | CODE | K7 | S | Text keys follow the operating system in egui and iced already (egui cursor_range.rs, iced text_input.rs), so they stay the toolkits' own; left is the number field's step, the same as the entry of design run 15. |
| KDE K503 | yes (code) | CODE | K8 | S | GN-83.22: GTK shows the row at once, the connectors at None never; a line of GNOME's list variant. macOS not read. |
| KDE K759 | yes (code) | VALUE | K7 | S | GN-24 and F2I-6.1: a long press still clicks; egui drops a click after 0.8 s (max_click_duration), so a press of one second does nothing. egui's plugin reads the field already; `true` in adwaita and both macOS presets. Windows not measured. |
| KDE K266 | yes (code) | MEASUREMENT | [wish] | S | An odd pixel above or below a tool button. |
| KDE K181 | yes (code) | MEASUREMENT | [wish] | S | An odd pixel above or below a menu's label (MENUS-2.4, W-1 give the rows' heights). |
| KDE K123 | yes (code) | MEASUREMENT | closed | S | No such part: a badge holds text or an icon, never both (GN-60, W-20, W-64); AppKit has none. |
| KDE K756 | yes (code) | MEASUREMENT | closed | S | No such part: GTK, WinUI and AppKit have no removable tag of this form in the rows read. |
| KDE K757 | yes (code) | MEASUREMENT | closed | S | No such rule: AdwBanner has no icon, InfoBar's stands at a fixed place (16 at 17, 17: W-64), AppKit has none. |
| KDE K237 | yes (code) | VALUE | G2, K6 | S | GN-44: GTK writes the value above the bar; WinUI and AppKit write none. One layout variant and its two readers. |
| KDE K178 | yes (code) | MEASUREMENT | [wish] | S | GN-41 reads no fade of the mark; WinUI's animated mark and AppKit's are not read. A few frames; the toolkits' own. |
| sweep 9 | yes (entry) | VALUE | G2, W1, M1 | M | Visible and measured: GN-50, GN-54, W-23, W-28, W-66 and the macOS side bar rows. Values of fields the model has. |
| KDE K811 | no: built in egui and iced (code) | SHOWCASE | closed for these two | S | Both read menu_bar.bar's padding, iced its fill, both status_bar.item_gap. gpui's part is the gpui list's. Part (4), the page tabs' line, not verified. |
| KDE K815 | no: built (code) | CODE | closed | S | TabLayout's scroll buttons, toolbar.handle and extension_button, menu_arrow_room, list.item_check and drop_indicator, menu.scroller, input.password_mask, rich_text's headings, rule, table, link and task_box all exist. Whether each connector draws each is not verified. |
| KDE K241 | yes (code) | VALUE | G2, W1; I1 | S | Stating calendar.popup (GN-61 for GNOME, F1 for Windows) ends the borrowing; I1 takes iced_aw's own where none is stated. |
| KDE K823 | yes (code) | MEASUREMENT | [wish] | S | No connector and no showcase reads key_repeat_delay_ms or key_repeat_interval_ms: the system sends the repeats. |
| KDE K913 | yes (entry) | MEASUREMENT | [wish] | S | The offset is stated in logical pixels at every scale; a fault would be one device pixel at 1.25 and 1.5. |
| KDE K969 | no: checked (pending list, 348; row note of probe Q58) | MEASUREMENT | closed | S | The pending list says K969 was checked in the real session; the row of that check was not found, so the entry closes with that sentence as its source. |
| KDE K970 | no: checked (as above) | MEASUREMENT | closed | S | As K969; the two open schemes are K1143 and K1144. |
| kde-breeze, trace 699 | no: the value has its source (code) | DOC | closed; S5 one line | S | Only icons.set Freedesktop is left; ICON_SET cites the breeze-icons README. |
| kde-breeze, trace 699 | yes (entry) | MEASUREMENT | [wish] | S | No connector reads motion_tokens.theme_change; all three change the scheme at once. |
| KDE K973 | yes (entry) | MEASUREMENT | [wish] | S | Read twice without a window manager (K973, K1059, K1060); no reason seen for KWin to change it, and nothing visible rests on it. |
| KDE K984 | yes (entry) | MEASUREMENT | [wish] | S | 3 to 41 ms after a close: no connector uses the figure. |
| KDE K705 | yes (code) | VALUE | K7 | S | GN-84.8 and F2I-7.1: the press closes the menu and is used up, as in KDE; at None it goes on and clicks what lies under it. The variant exists. Windows: one question to F3. |
| limits, 2026-12-24: A selected row's edge is stated at twenty-two scales | yes (entry) | MEASUREMENT | [wish] | S | One device row's tint at scales nobody listed; the fill is the specified default. |
| limits, 2026-12-23: A press on a check box gives it no focus | core: no, built (code) | CODE | closed for the core; gpui's list | S | ButtonInteraction::QAbstractButton states that a press gives a check box the focus; left is gpui's Checkbox. |
| KDE K243 | part (rows) | DOC | S5 | M | K975, K976, K1081 to K1083, K1090, K1091 settle several claims; iced's comments do not cite the first five yet. What no row holds becomes [unknown] in one entry. |
| CI run 52315536292, 2026-12-28 | yes (toolkit's code) | UPSTREAM | [toolkit] | S | WidgetText::into_layout_job builds a plain text with TextFormat's default line height; looked for: style, plugin, font tweak. A row in limits.md, an ask upstream. |
| 2026-12-29, left by f82d33c0b | yes (entry) | SHOWCASE | S3 | S | The same with pending (528), the error card's icon. |
| gpui sweep F9 | core: no, built (code) | VALUE | closed for the core; gpui's list | S | kde.rs states window.title_bar's stroke, none, from K914; the other presets' in G2, W1, M1 with their title bars. |
| gpui sweep F10 | yes (code) | VALUE | gpui's list | S | SpinnerWidget has one size. No row reads a platform's small or large spinner, so the core has nothing to state: [wish] for the core. |
| backlog 3622 | yes (entry) | UPSTREAM | [toolkit] | S | iced_aw's own code; ways round are in the showcase. Same as pending (584); the report waits for the maintainer. |
| backlog 3782 | yes (code) | VALUE | W1 | S | control_fill_disabled is #f9f9f900 and #33333300, alpha 0, where Fluent has #4df9f9f9 and #0bffffff. |
| (no key) Alt and the letter of a group box title | yes (code) | CODE | E3 | M | egui-widgets' group_box.rs reads no mnemonic; iced has it. gpui's share is the gpui list's. |
| (no key) the drop-down's first row padding | yes (code) | CODE | E3 | S | Nothing in egui-widgets reads combo_box.first_row_padding; one pixel in KDE's first row. |
| (no key) the drop-down has no icon field | yes (code) | CODE | A1, F4, E3 | S | combo_box.rs still says the model has no icon field; the field, KDE's value from a probe, egui's rows. |
| (no key) egui-widgets PATIENCE | yes (code) | CODE | E3 | S | menu/current.rs PATIENCE 8; goes with the other menu work, not alone. |
| KDE K862 | core: no, built (code) | DOC | closed for the core; gpui's list | S | item_label's doc now says the toolkit's own, not the list's. |
| (no key) the egui showcase's Basic list by hand | yes (code) | SHOWCASE | S3 | M | pages/basic.rs still draws its list; about 105 test references move. |
| (no key) kde-breeze's disabled tool bar colour, unread Header | yes (code) | CODE | C1 | S | The stated rule follows although the Header pair is unread. |
| (no key) the iced Extra page's menu_title | no: built (code) | SHOWCASE | closed | S | menu_title reads menu_bar alone wherever the theme states a title's look; else a menu row's, documented. The values come with G2, W1, M1. |
| limits L61 | yes (entry) | CODE | E1 | M | A line on one side for egui's own frames: E1's edges. |
| limits, 2026-12-26: A Hebrew header title is measured narrower than Qt sizes its section | yes (code) | MEASUREMENT | F4, E3 | S | 62 against 57 px: the last letter of a Hebrew title can be cut. An offscreen probe of the face Qt takes. |
| limits, 2026-12-23: A press on a row scrolls the current item whole the double-click inter | yes (entry) | MEASUREMENT | [wish] | S | Left: a second press moved on a slant. |
| limits, 2026-12-23: The drop-down's field shows text alone | no: built (code) | CODE | closed | S | combo_box.rs has the field's image and grows by height_for. |
| limits, 2026-12-23: A labelled control has no mnemonic | part (code) | CODE | E3 | S | Button, CheckBox and RadioButton have mnemonic(); the group box is left: the same as the entry on its letter. |
| limits, 2026-12-23: At scale 1 and above a frame egui's own widget draws lies on egui's st | yes (entry) | CODE | [wish] | M | Half a device pixel and corner pixels of egui's own widgets; the crate's own lie right. |
| limits, 2026-12-23: Below scale 1 a table's titles and columns stand off KDE's whole logic | yes (entry) | CODE | [wish] | S | Half a point below scale 1. |
| limits, 2026-12-23: Below scale 1 the tab bar's last device row holds what iced's bar draw | yes (entry) | CODE | [wish] | S | One device row below scale 1; the same as pending (202, 221). |
| limits, 2026-12-23: A fading part whose fill and line are not laid as one set of cells sho | yes (entry) | CODE | [wish] | S | A few frames of a fade. |
| limits, 2026-12-24: Alt and a letter: no group box that can be checked, another toolkit's  | yes (entry) | CODE + SHOWCASE | I2, S4 | M | A group box that can be checked, and a control with a letter in the showcase. |
| limits, 2026-12-23: A row of `context` opens no submenu | yes (code) | CODE | I2 | M | A row with a submenu is drawn disabled in context; the same as pending (582). |
| limits L119 | yes (entry) | UPSTREAM | [toolkit] | S | winit gives light or dark only; the system draws the bar. |
| limits L125 | yes (entry) | CODE | I1 | M | Matters more in 0.8.4: GNOME's and Windows' lines are translucent. Look at one button on tiny-skia with I1's edges. |
| limits, 2026-12-23: A plain list's hovered line at its rounded corners | yes (entry) | CODE | [wish] | S | Single corner pixels, #e5e7e9 and #1d2124. |
| limits, 2026-12-24: Under an empty icon theme two colour icons differ from `Theme=breeze`' | yes (entry) | MEASUREMENT | [wish] | S | Two icons' shade under an icon theme set to nothing. |
| limits, 2026-12-23: A busy bar's short step durations at a real display's frame rate | yes (entry) | MEASUREMENT | [wish] | S | A busy bar's stripes only at an animation speed almost nobody sets. |
| limits, 2026-12-23: The mnemonic underline mode of GNOME, Windows and macOS | yes (code) | VALUE | A1, K7 | S | The same as KDE K667's mode. GNOME while Alt is held, 300 ms late; Windows never a line (W-29, W-62, W-84); macOS has none. |
| limits, 2026-12-23: Under a preset other than kde-breeze a line thinner than a device pixe | no: built (code) | CODE | closed | S | output_hook and pixels.rs lay thin pens only where layout.raster_rule is QtRaster. |
| KDE K674 | yes (entry) | MEASUREMENT | [wish] | S | Corners of a rule that answers None there; one device pixel. |
| limits L232 | no: counted (rows) | MEASUREMENT | closed | S | GN-83.26: Adwaita has 717 SVG, 51 PNG, no XPM. Other themes not counted. |
| limits, design run 6: `ScaleFade`'s start scale is not stated | yes (entry) | CODE | A1, K5 | S | GN-84.4, GN-84.5 and W-16 give scales; W-98: WinUI's popup dialogs come at full size, only those in place scale. |
| limits, design run 15: Ctrl with an arrow key and Page Up or Down step 10 | yes (code) | CODE | K7 | S | iced steps by ten with Control under every theme; egui already only under KDE. GN-83.21: Page Up and Down ten, Control nothing. |
| limits, 2026-12-23: A press on a row of a list, a table or a side bar scrolls nothing | yes (entry) | MEASUREMENT | [wish] | S | Left: two taps of a finger. |
| (no key) a menu's width, iced and egui | yes (code) | CODE | E3, I2 | S | Neither reads menu.width_columns; 186 against KDE's 205 wide. |
| exceptions 221 | no: built, key gone (exceptions file) | SHOWCASE | closed | S | The key is no longer in docs/showcase-exceptions.toml. |
| exceptions 698 | yes (entry) | UPSTREAM | [toolkit] | S | Each renderer smooths a 1 px ring its own way. |
| exceptions 831 | no: built, key gone (exceptions file) | SHOWCASE | closed | S | Left: gpui-component's own Select, a limits row: pending (370). |
| exceptions 869 | no: built (exceptions file) | SHOWCASE | closed | S | The key stays with the capture's reason, each toolkit's antialiasing. |
| KDE, sweep K6 | yes (entry) | MEASUREMENT | F4, I2 | S | One pixel in the text's place in every editable drop-down; an offscreen probe that did not run. |
| sweep O1 | yes (entry) | VALUE | G2, W1, M1 | S | GN-47 radius 9 (GNOME 1.26), W-45, MENUS-3. |
| sweep O3 | yes (entry) | VALUE | G2, W1, M1 | S | GN-47, W-1, MENUS-4.8 (11 high). |
| sweep O4 | yes (entry) | VALUE | G2, W1 | S | GN-47: Bold 11 at 0.55. WinUI in F1; macOS not read. |
| sweep O6 | yes (entry) | VALUE | G2, W1, M1; K2 | S | GN-47, W-3, W-4, MENUS-4.2, 4.4. |
| sweep O8 | yes (code) | VALUE | G2, W1, M1; I1 | S | list_look takes the menu's panel where combo_box.list is unstated; GN-28, GN-52, GN-55, W-11, MENUS-5. In I1's scope. |
| sweep O11 | yes (entry) | VALUE | K2 | S | GN-84.15; WinUI in F1; macOS has spokes. |
| sweep O12 | yes (entry) | VALUE | G2, W1, M1; K1 | S | GN-52, W-53, MAC-RDS-2.2. |
| sweep O13 | yes (entry) | VALUE | G2, W1, M1; K6 | S | GN-56, GN-83.13, W-16, W-39, F2D-2; K6 names the dialog's two paddings. |
| sweep O14 | yes (entry) | VALUE | [wish] | S | It reaches no bundled preset's plain combo box, by its own text. |
| backlog 5481 | yes (entry) | VALUE | G2 | S | GN-62, GN-83.16 for GNOME; WinUI and AppKit were not read: [unknown] until a reading exists. |
| backlog 5621 | yes (entry) | UPSTREAM | [toolkit] | S | egui's atlas; ThemeAtlas::text_size_cap keeps a theme's size below it. |

#### Items of prep/pending-sorted-0.8.4.md, classes [N] and [U], not gpui's

Left out, fixed in 8228b1fc9: (585), (582) the growing column, (592), and (591)'s widget side. Of (563) pixel icons and (568) end tabs only iced's share stands here.

| item | still true at v0.8.3 | kind | unit | size | why |
|---|---|---|---|---|---|
| pending (606) tool button's padding | yes (entry) | VALUE | W1, M1 | S | toolbar.button states no padding or size; material and ios are 0.8.5's. |
| pending (591) disabled button that is on, preset | yes (entry) | VALUE | 0.8.5 | S | The widget's side is in 8228b1fc9; the preset is material's. |
| pending (573) Frameless' hover outline | yes (code) | CODE | E2 | S | flat_cell passes no border, so egui's own hover line shows; the label's colour is material's. |
| pending (538) fill of a checked, disabled tool button, iced | yes (30 Dec list) | CODE | I2 | S | checked_disabled is laid as given; widgets::Button dims it. |
| pending (542) flat button on and disabled, adwaita | undecided | MEASUREMENT | G2 | S | No row of GTK's flat toggle disabled and on was found; GNOME's sheet here can draw it (G1's). |
| pending (523) 34 x 34 for small buttons | settled (rows) | VALUE | closed | S | GN-61: the calendar's buttons are 34 x 34; GN-56, GN-83.13: the close button's box 34, its circle 24. The circle goes to G2. |
| pending (14) black in a style attribute | yes (30 Dec list) | CODE | C1 | S | colorize_monochrome_svg changes attributes only. |
| pending (563) the colour's alpha in an icon | yes (30 Dec list) | CODE | C1, E2 | S | Matters for GNOME, Windows and macOS, whose disabled colours are translucent. |
| pending (563) icons made of pixels, iced showcase | yes (code) | SHOWCASE | S4 | S | recoloured_icon passes an Rgba image as it is. gpui's half is the gpui list's. |
| pending (535, 560, 607) side-panel toggle's icon | yes (code) | SHOWCASE | S3 | S | toggle_icon_colour; under material-3 only. |
| pending (572) pressed check box's white outline | yes (30 Dec list) | CODE | E2 | S | state_line at PRESSED asked without HOVER. |
| pending (522) check row's height | settled (rows) | VALUE | G2, W1, M1 | S | GN-41 28, W-8 32, MAC-RDS-1.8 11 to 18: state container's least height. |
| pending (565) a slider's square groove ends | yes (30 Dec list) | CODE | I2 | S | A look with round ends where no corners are stated; GNOME 1.31's 99 hides it once stated. |
| pending (573) selected text in the slider's box | yes (code) | CODE | E2 | S | One slot, selection.bg_fill, serves the rail and the text. |
| pending (573) the page moves 4 px at a click | not verified | CODE | E2 | S | Cause not traced; the builder traces it first. |
| pending (572) the number box shrinks 1 px | yes (code) | CODE | E2 | S | slider_geometry changes all five entries for the knob. |
| pending (595) the number box's corners | yes (code) | CODE | E2 | S | Cured only where the rail's radius is unstated. |
| pending (548) the knob has the rail's colour | yes (code) | CODE | E2 | S | The inactive entry's fill is the rail's; egui's Slider uses it for both. If no way round: the crate's own slider, and a limits row. |
| pending (566) the rail above the box's middle | not verified | CODE | E2 | S | From pictures of 30 December. |
| pending (548) a disabled slider's value box | not verified | CODE | E2 | S | From pictures of 30 December. |
| pending (586) a disabled progress bar | yes (entry) | VALUE | W1, M1 | S | State a look or say in the preset that there is none; material 0.8.5. |
| pending (548) a stray dot in the bar | not verified | UPSTREAM | E2 | S | egui's own ProgressBar; if it is egui's, a limits row. |
| pending (577) caret as high as the field, iced | yes (code) | CODE | I2 | S | in_theme_text raises the line to the field's least height. |
| pending (538) a disabled placeholder, iced | yes (code) | CODE | I2 | S | The disabled status takes the resting placeholder in both functions. |
| pending (549) an open list's square corners, iced | yes (code) | CODE | I1 | S | list_look takes the popover's line, not its corners: goes with sweep O8. |
| pending (548) text at the field's top edge | not verified | CODE | E2 | S | adwaita states no padding there; egui could centre the line in the least height. |
| pending (566) a DragValue's number and unit | yes (code) | CODE | E2 | S | mapping.md: drag_value_text_style is left at egui's Button style. |
| pending (524) a caret over two columns, iced | not verified | CODE | I2 | S | A whole device pixel for the text area's caret. |
| pending (572) the colour list opens at its top | undecided | SHOWCASE | S3 | S | No row read a GTK drop-down opened on a late row; a list that shows its chosen row needs no source. |
| pending (522) grid and header lines | yes (entry) | VALUE | G2, W1, M1 | S | GN-49, MAC-CTL-11.1, 11.2; Windows has no table control in the rows read. With KDE K721 and backlog 2530 (K6). |
| pending (581) a disabled chosen row, macOS | yes (entry) | VALUE | M1 | S | Contrast 1.8 and 2.0; whether a row of run F2 reads it was not found: else a line for RM1 to RM10. |
| pending (593) a click beside a title sorts | yes (code) | CODE | E3 | S | Hover and press test the title's box, the click does not. |
| pending (565) fills over the frame, iced table | not verified | CODE | I2 | S | macos-tahoe at scale 1, from pictures. |
| pending (577) row heights 20 and 30, iced | not verified | CODE | I2 | S | Two paddings where the theme states none. |
| pending (526) focus frame under a hover line | undecided | CODE | I2 | S | A rendered test at 1.25 and 1.5 decides it; no desktop needed. |
| pending (568) square outer corner of end tabs, iced | yes (30 Dec list) | CODE | I2 | S | Rounded by 5 in Breeze; the crate knows it (K249) and gives corners to the selected tab only. gpui's half is the gpui list's. |
| pending (572) the chosen tab loses its side lines | yes (30 Dec list) | CODE + SHOWCASE | E2, S3 | S | roles.rs tab and the showcase's tab_bar. |
| pending (580) alpha 217 and 216 | yes (entry) | VALUE | M1 | S | One source value rounded two ways, probably; cannot be seen, but costs a minute there. |
| pending (549, 558, 565) no chosen tab in iced_aw's bar | yes (code) | CODE | I1 | S | The style has no line; I1 holds iced_aw's six controls. |
| pending (587) a disabled tab bar's line | yes (entry) | VALUE | W1, M1 | S | Material 0.8.5. |
| pending (582) no arrow at Recent, iced | yes (30 Dec list) | SHOWCASE | S4 | S | The sample's own row. |
| pending (584) iced_aw's operate | yes (30 Dec list) | UPSTREAM | [toolkit] | S | The same as backlog 3622. |
| pending (599) titles of a disabled bar | yes (code) | CODE + VALUE | E3; W1, M1 | S | title_look lays item_label(DISABLED) only; the theme's disabled text should stand in. |
| pending (521) a scrim's colour | yes (code) | VALUE | G2, W1, M1 | S | GN-14 #00000624, W-39 and W-59 #4d000000, macOS #aaaaaa at 0.6 and about #141414 at 0.61 (macOS E12). |
| pending (601) dialogs reset the page's scroll, iced | yes (30 Dec list) | SHOWCASE | S4 | S | The stack stands only while a dialog is open. |
| pending (364) a dialog's parts fade one by one, iced | yes (entry) | UPSTREAM | [toolkit] | S | iced has no group opacity; a fraction of a second. No recording. |
| pending (533, 547, 569) expander's content, adwaita | yes (code) | VALUE | G2 | S | EXPANDER_CONTENT_INDENT 0, uncited; GN-54. |
| pending (564) expander's padding right, Windows | yes (code) | VALUE | W1 | S | EXPANDER_PADDING_RIGHT 0 where 2.27 gives 18. |
| pending (564) expander.header's fill, egui and iced | yes (30 Dec list) | CODE | E3, I2 | S | egui-widgets reads the header's fill at DISABLED only. |
| pending (531) a disabled side bar item | yes (entry) | VALUE | W1, M1 | S | The connectors stand in with the disabled text; ios and material 0.8.5. |
| pending (577) a link's square hover box, iced | yes (code) | CODE | I2 | S | button_link_from sets no corners. |
| pending (587) a disabled scroll bar's handle | yes (entry) | VALUE | W1, M1 | S | Windows' template has a Disabled state (D13); material 0.8.5. |
| pending (602) edge fade over a round corner, egui | not verified | UPSTREAM | [toolkit] | S | egui's paint_fade_areas. |
| pending (349) the ring after a return to the window | undecided | MEASUREMENT | F3 | S | One question for the Windows run; Android is 0.8.5's. |
| pending (594) a caption glyph under an unknown bar | yes (30 Dec list) | CODE | C1 | S | No shipped preset shows it; a condition in caption_icon. |
| pending (590) from the window's icon to its title | settled (rows) | MEASUREMENT | closed | S | K1051: Breeze centres the caption, so there is no fixed distance; only a title that fills the bar would show one. |
| pending (311) status_bar called native, macOS | yes (30 Dec list) | VALUE | M1 | S | The origin only. |
| pending (310) Windows' status bar line | undecided | MEASUREMENT | [unknown] | S | WinUI has no status bar; Win32's control is another family. The preset's silence is right. |
| pending (529) sections touch, macos-tahoe | yes (code) | SHOWCASE | S4 | S | section_gap is None for Tahoe, macOS row 59 found no source: the showcase takes its own gap. |
| pending (556) 0.5 printed as 0px | yes (code) | SHOWCASE | S4 | S | The values are written with no decimals. |
| pending (565) the Grid sample's swatches | not verified | SHOWCASE | S4 | S | From pictures. |
| pending (549, 570) the empty Canvas sample | undecided | SHOWCASE | S4 | S | The hidden display shows it with a real renderer; look there first. |
| pending (566) text buttons 5 px higher, egui | yes (30 Dec list) | SHOWCASE | S3 | S | The bar's row grows while it is laid. |
| pending (566) a label broken inside words | yes (30 Dec list) | SHOWCASE | S3 | S | The sample's room is interact_size. |
| pending (566) a line not wider than its area | yes (30 Dec list) | SHOWCASE | S3 | S | A longer line. |
| pending (559, 566) the drop zone's colour | yes (toolkit's code) | CODE | E2 | S | dnd_drop_zone fills with the inactive entry's bg_fill, which holds the scroll handle's colour. |
| pending (575, 597) a click swaps First and Second | yes (code) | SHOWCASE | S3 | S | The item is removed and pushed at the end. |
| pending (572) a title under Copy | yes (30 Dec list) | SHOWCASE | S3 | S | A long Widget Info title. |
| pending (575) on_native_hover_text | undecided | SHOWCASE | S3 | S | One look on the hidden display. |
| pending (544) parts not dimmed under kde-breeze | not verified | CODE | E2 | M | egui's own ComboBox line, Slider label and knob line, tabs, Label. |
| pending (532, 540) no key for a corner's radius | yes (30 Dec list) | SCRIPT | S7 | M | The same work as (537). |
| pending (537) no key for an icon's colour | yes (30 Dec list) | SCRIPT | S7 | S | Its strongest pixel, as for text. |
| pending (534) a table title's text box | yes (30 Dec list) | SCRIPT + SHOWCASE | S7 | S | In three showcases. |
| pending (523) no home for the tool button's sizes | yes (file) | DOC | S7 | S | showcase-elements.toml names fill, corners and stroke only. |
| pending (82) no home for sidebar.item_focus | yes (file) | DOC | S7 | S | The side bar sample is drawn by all three: the file covers it. |
| pending (350) gnome-black-box.md counts as 0.8.3's | yes (code) | SCRIPT | S6 | S | FILES in check_known_errors.py; must be first, new GN rows wait for it. |
| pending (234) draft probe numbers | yes (counted) | DOC | S5 | M | 346 lines under the connectors' src (iced 158, egui-widgets 152, gpui 36), 407 with examples and tests; the tables at each section's end map them. |
| pending (309) uncited lines, adwaita | yes (counted) | DOC | G1, G2 | M | 116 lines; each value's citation is written as its row is taken, not apart. |
| pending (265) limits L218 | yes (file) | DOC | S5 | S | One sentence. |
| pending (435) limits L20 | yes (file) | DOC | S5 | S | One word. |
| pending (370) no limits row for gpui-component's own Input and Select | yes (30 Dec list) | DOC | S5 | S | Holds what is left of exceptions 769, 813 and 831. |
| pending (373, 385) classes to change in todo.md | yes (30 Dec list) | DOC | S5 | S | 2878 to [toolkit], 5295's Material half to 0.8.5, 5631, 3622, L125, L61. |

### 5. The same fault twice

- GNOME GN-46 (the unchecked outline) = GNOME 1.18 in G1's rows (its size half is G2's).
- backlog 1111 = GNOME GN-46 (high contrast). backlog 2295 and 624 = rows of gnome.md and windows.md in section 10.
- backlog 835 = GNOME 1.31, 1.33, 3.8 and macOS 46, 100 to 102.
- backlog 2353 (1) = Windows V8. backlog 1702 = Windows D37.
- KDE K667's mode = the entry on the mnemonic underline mode.
- KDE K264's number field = "Ctrl with an arrow key and Page Up or Down step 10".
- "Alt and the letter of a group box's title" (egui) = "A labelled control has no mnemonic" (its rest).
- sweep O8 = pending (549) the open list's corners = I1's "row and panel of a drop-down apart".
- KDE K241 = the unstated `calendar.popup` of GNOME and Windows.
- KDE K721 = pending (522) grid and header lines, with backlog 2530 (K6).
- backlog 3622 = pending (584). "Below scale 1 the tab bar's last device row" = pending (202, 221).
- "A row of `context` opens no submenu" = pending (582) on `context`. The Basic list by hand = pending (506).
- pending (532, 540) and (537): one change to the parity script. pending (370) = the rest of exceptions 769, 813, 831.
- The toolbar icons' shape = pending (527) and (528).

### 6. Entries that leave the list of errors

#### Become [toolkit]

- CI run 52315536292, 2026-12-28: WidgetText::into_layout_job builds a plain text with TextFormat's default line height; looked for: style, plugin, font tweak. A row in limits.md, an ask upstream.
- backlog 3622: iced_aw's own code; ways round are in the showcase. Same as pending (584); the report waits for the maintainer.
- limits L119: winit gives light or dark only; the system draws the bar.
- exceptions 698: Each renderer smooths a 1 px ring its own way.
- backlog 5621: egui's atlas; ThemeAtlas::text_size_cap keeps a theme's size below it.
- pending (584) iced_aw's operate: The same as backlog 3622.
- pending (364) a dialog's parts fade one by one, iced: iced has no group opacity; a fraction of a second. No recording.
- pending (602) edge fade over a round corner, egui: egui's paint_fade_areas.

#### Become [wish] (not worth a change: below what can be seen, no reader, or the cost out of proportion)

- KDE K558: A popup's rounding to a device pixel: at most one device pixel; GN-70 gives GTK's (nothing snapped), which is what None does.
- KDE K412: A dialog's half pixel: GN-14, GN-83.13, W-16 and MAC-18.1/18.6 say centred, which the connectors do.
- KDE K252: GN-70: GTK covers areas and snaps nothing, as the connectors draw at None; no new variant needed.
- KDE K251: How a platform measures a text's width: below one pixel, and each toolkit draws with its own shaper.
- KDE K334: The date table's device pixels: at most one.
- KDE K269: The same table's names' cell: at most one device pixel.
- KDE K266: An odd pixel above or below a tool button.
- KDE K181: An odd pixel above or below a menu's label (MENUS-2.4, W-1 give the rows' heights).
- KDE K178: GN-41 reads no fade of the mark; WinUI's animated mark and AppKit's are not read. A few frames; the toolkits' own.
- KDE K823: No connector and no showcase reads key_repeat_delay_ms or key_repeat_interval_ms: the system sends the repeats.
- KDE K913: The offset is stated in logical pixels at every scale; a fault would be one device pixel at 1.25 and 1.5.
- kde-breeze, trace 699: No connector reads motion_tokens.theme_change; all three change the scheme at once.
- KDE K973: Read twice without a window manager (K973, K1059, K1060); no reason seen for KWin to change it, and nothing visible rests on it.
- KDE K984: 3 to 41 ms after a close: no connector uses the figure.
- limits, 2026-12-24: A selected row's edge is stated at twenty-two scales: One device row's tint at scales nobody listed; the fill is the specified default.
- limits, 2026-12-23: A press on a row scrolls the current item whole the double-click inter: Left: a second press moved on a slant.
- limits, 2026-12-23: At scale 1 and above a frame egui's own widget draws lies on egui's st: Half a device pixel and corner pixels of egui's own widgets; the crate's own lie right.
- limits, 2026-12-23: Below scale 1 a table's titles and columns stand off KDE's whole logic: Half a point below scale 1.
- limits, 2026-12-23: Below scale 1 the tab bar's last device row holds what iced's bar draw: One device row below scale 1; the same as pending (202, 221).
- limits, 2026-12-23: A fading part whose fill and line are not laid as one set of cells sho: A few frames of a fade.
- limits, 2026-12-23: A plain list's hovered line at its rounded corners: Single corner pixels, #e5e7e9 and #1d2124.
- limits, 2026-12-24: Under an empty icon theme two colour icons differ from `Theme=breeze`': Two icons' shade under an icon theme set to nothing.
- limits, 2026-12-23: A busy bar's short step durations at a real display's frame rate: A busy bar's stripes only at an animation speed almost nobody sets.
- KDE K674: Corners of a rule that answers None there; one device pixel.
- limits, 2026-12-23: A press on a row of a list, a table or a side bar scrolls nothing: Left: two taps of a finger.
- sweep O14: It reaches no bundled preset's plain combo box, by its own text.

#### Become [unknown]

- pending (310) Windows' status bar line: WinUI has no status bar; Win32's control is another family. The preset's silence is right.

#### Closed

- KDE K123: No such part: a badge holds text or an icon, never both (GN-60, W-20, W-64); AppKit has none.
- KDE K756: No such part: GTK, WinUI and AppKit have no removable tag of this form in the rows read.
- KDE K757: No such rule: AdwBanner has no icon, InfoBar's stands at a fixed place (16 at 17, 17: W-64), AppKit has none.
- KDE K811: Both read menu_bar.bar's padding, iced its fill, both status_bar.item_gap. gpui's part is the gpui list's. Part (4), the page tabs' line, not verified.
- KDE K815: TabLayout's scroll buttons, toolbar.handle and extension_button, menu_arrow_room, list.item_check and drop_indicator, menu.scroller, input.password_mask, rich_text's headings, rule, table, link and task_box all exist. Whether each connector draws each is not verified.
- KDE K969: The pending list says K969 was checked in the real session; the row of that check was not found, so the entry closes with that sentence as its source.
- KDE K970: As K969; the two open schemes are K1143 and K1144.
- kde-breeze, trace 699: Only icons.set Freedesktop is left; ICON_SET cites the breeze-icons README.
- limits, 2026-12-23: A press on a check box gives it no focus: ButtonInteraction::QAbstractButton states that a press gives a check box the focus; left is gpui's Checkbox.
- gpui sweep F9: kde.rs states window.title_bar's stroke, none, from K914; the other presets' in G2, W1, M1 with their title bars.
- KDE K862: item_label's doc now says the toolkit's own, not the list's.
- (no key) the iced Extra page's menu_title: menu_title reads menu_bar alone wherever the theme states a title's look; else a menu row's, documented. The values come with G2, W1, M1.
- limits, 2026-12-23: The drop-down's field shows text alone: combo_box.rs has the field's image and grows by height_for.
- limits, 2026-12-23: Under a preset other than kde-breeze a line thinner than a device pixe: output_hook and pixels.rs lay thin pens only where layout.raster_rule is QtRaster.
- limits L232: GN-83.26: Adwaita has 717 SVG, 51 PNG, no XPM. Other themes not counted.
- exceptions 221: The key is no longer in docs/showcase-exceptions.toml.
- exceptions 831: Left: gpui-component's own Select, a limits row: pending (370).
- exceptions 869: The key stays with the capture's reason, each toolkit's antialiasing.
- pending (523) 34 x 34 for small buttons: GN-61: the calendar's buttons are 34 x 34; GN-56, GN-83.13: the close button's box 34, its circle 24. The circle goes to G2.
- pending (590) from the window's icon to its title: K1051: Breeze centres the caption, so there is no fixed distance; only a title that fills the bar would show one.

Parts of kept entries that become [unknown]: backlog 5481 for WinUI and AppKit; of KDE K243 the claims no row holds; sweep O4 for macOS.

### 7. Against the specification and the prep papers

- Section 10 says every open row stands there once. 174 open 0.8.4 entries of docs/todo.md do not.
- The spec calls `checkbox.container` and `radio.container` new (section 2.1); the model has both.
- Section 3's reader reads font-antialiasing, hinting and rgba-order; GTK does not follow them (GN-6, GN-71).
- K5's test "none under reduced motion" is not so for GTK (GN-31, GN-72).
- Section 2.2 sends F1 to read GTK's and libadwaita's source, which the clean-room rule forbids; the GN rows are its answer.
- A WinUI dialog scales only in place; its popup dialogs come at full size (W-98). K5's scaling dialog must say which one it draws.
- Windows D31 gives a segment 30 high, W-53 draws 32.
- GNOME 1.18 stands in G1's row list, its text (sizes and lines) is G2's.
- The GNOME prep paper proposes a new raster rule for GTK. Not needed: GN-70 describes what the connectors do where none is stated.
- The macOS prep paper's one unit K7 for all behaviour is split here: K7 (values and small code) and K8 (keys). Its items K181, K251, K266, K269, K334, K412, K558 and K721's pixel rule are not worth a unit.

## Part 3: where it stands (2027-01-01)

At 0.8.4's close-out on 2027-01-01 the state of every entry and of every pending item is in [todo.md](todo.md): what is
closed stands in [todo_closed.md](archive/todo_closed.md) under "0.8.4's close-out", with its unit and its test or its reason.
The tables above are kept as they were sorted, since docs/unstated-properties.toml and docs/contrast.toml cite them; their
column of classes is no longer the state.

What came out otherwise than sorted here:

- Pending (82), no home for `sidebar.item_focus`: closed as not applicable. No element of the list draws it, and
  Widget Info names the property in all three showcases.
- Backlog 5631: `FontTweak::hinting` was tried and has no size to apply to, so the entry is `[toolkit]`.
- Limits L125: `[toolkit]` on iced's own widgets alone; the connector's widgets draw the line on the ground.
- Limits L66 and L130: `[wish]`, as the specification decides.
- Pending (549, 570), the empty Canvas sample: drawn through a cache now; open until a picture on wgpu is looked at.
- Pending (549, 558, 565), no chosen tab in `iced_aw`'s bar: not built; `widgets::TabBar` draws it.
- Pending (588) and (547), the chip and the tab strip under adwaita: open until the comparison run, beside GNOME's
  pictures.
- Arabic joins and combining marks under a mnemonic's line: `[wish]`; the split tab label and the group box of the
  same entry are built.
