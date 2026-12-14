# Triage: docs/showcase-exceptions.toml

Read 2026-12-13 at c8af26f91, read-only, and sorted again the same day under the stricter rule of the release (every
known error is fixed in 0.8.3). No showcase was run, so whether a key still meets a difference is not known; "not tried"
marks a way round nobody built.

E also holds a part of a toolkit no sample shows (supported means themed and shown) and a place where the check is blind
or an exception's reason is untrue. U means the cause lies below the widget (a text engine's or a renderer's rounding or
antialiasing). F means nothing is wrong or unseen: a wrapper that draws nothing, or a part drawn inside a widget the
showcase shows. Where a reason was only read and its upstream lines were not opened again, the last column says so.

## The 79 parity groups

The line is the group's `[[parity.group]]` line. "As N" points to the group with the same cause, whose work is counted there; the size is then what is left to do here.

| line | keys (first, count) | class | what is wrong, in one sentence | size | checked how | release |
|---|---|---|---|---|---|---|
| 148 | `material-3:chrome.menu_bar.h` and 13 more | E | material-3 leaves a menu title's and row's padding above and below out, so three toolkits show three heights; Material has no menu bar, so the preset must compose one. The five kde-breeze keys have a reason that speaks of material-3 only, so it explains nothing for them | M | reason and keys compared; snapshots | 0.8.3?+0.8.5 |
| 167 | `chrome.menu_bar.theme.w` and 1 more | E | as 148: widths and places after the menu titles, unscoped, so it also hides such differences under every other preset | S | keys read | 0.8.3?+0.8.4+0.8.5 |
| 174 | `hover@chrome.menu_bar.help.text` and 2 more | E | gpui draws text with colour-fringe (LCD) antialiasing whatever the desktop asks for: nobody reads the user's setting, and `App::set_text_rendering_mode` would let the connector obey it. iced and egui cannot draw LCD text at all (U for them) | M | gpui-pre 0.3.16 app.rs:2106; no `text_rendering` read in the connectors; todo.md *Font rendering preferences* | 0.8.3+0.8.4 |
| 182 | `adwaita:chrome.menu.theme.x` and 1 more | E | iced's menu panel starts left of its title by the popup's padding. Upstream, workaround possible: give the menu no side padding and inset each row inside its own element, which iced_aw takes as any element (not tried) | M | iced_aw 0.14.1 menu_tree.rs: setters `max_width, width, spacing, offset, padding`; `Item::new(impl Into<Element>)` | 0.8.3+0.8.4 |
| 189 | `material-3:chrome.menu.theme.y` and 1 more | E | the room round a menu separator is unstated in all seven presets, and material-3's row padding above and below. Covered for adwaita only (gnome.md 3.4: separator margin 6, panel padding 6) | M | snapshots: `separator.margin` and `inset` null everywhere | 0.8.3+0.8.4+0.8.5 |
| 196 | `chrome.menu.theme.w` and 1 more | E | as 189 (menu width: row and panel padding left out) | S | keys read | 0.8.3+0.8.4+0.8.5 |
| 203 | `chrome.menu.theme.h` | E | as 189 (the menu's height sums it) | S | keys read | 0.8.3+0.8.4+0.8.5 |
| 209 | `chrome.menu.theme.reload.w` and 6 more | E | as 189 (the rows' widths) | S | keys read | 0.8.3+0.8.4+0.8.5 |
| 221 | `kde-breeze:chrome.menu.theme.reload.fill` | E | as 189 (a sample point on the row's text) | S | keys read | 0.8.3 |
| 227 | `chrome.menu.theme.separator_1.y` and 3 more | E | as 189: iced draws the separator with no room round it, gpui and egui with their own | S | snapshots, as 189 | 0.8.3+0.8.4+0.8.5 |
| 236 | `chrome.menu.theme.system.y` and 1 more | E | as 189 | S | snapshots, as 189 | 0.8.3+0.8.4+0.8.5 |
| 243 | `material-3:chrome.toolbar.y` | E | material-3 leaves the tool bar's padding out; its place also follows the menu bar (148) | S | material.md has no row for it (41 and C8 are the buttons') | 0.8.5 |
| 249 | `menu@adwaita:chrome.toolbar.preferences.fill` and 1 more | E | no defect of its own: goes when the menu stands and measures alike (182, 189) | S | reason read | 0.8.4+0.8.5 |
| 256 | `material-3:chrome.side_panel.y` and 5 more | E | no defect of its own: goes when the menu bar's height agrees (148) | S | reason read | 0.8.5 |
| 267 | `adwaita:chrome.side_panel.settings.h` and 127 more | U | a line of text with a fractional height: iced keeps the fraction, gpui and egui round it, so boxes differ by one pixel; a text engine's own rounding | - | gpui-pre 0.3.16 style.rs:554-556; epaint 0.38.0 text_layout.rs:686; iced's side not re-read | 0.8.3+0.8.4+0.8.5 |
| 400 | `kde-breeze:basic.page.h` and 3 more | E | iced's Basic tabs are taller than the platform's (about 37 px where Breeze states 30), since iced_aw's TabBar adds 5 px and a line height of its own. Upstream, workaround possible: the showcase's page tabs are a row of its own already; use it here (as 993) | M | showcase-iced.rs `aw_tab_height`, `tab_row`; the figures are the reason's | 0.8.3+0.8.4 |
| 409 | `menu@kde-breeze:chrome.side_panel.settings.mode.border` and 6 more | E | no defect of its own: goes when the menus agree (182, 189) and the shadows are stated (gnome.md 3.21, kde.md B20, material.md C10). Two keys (`chrome.page_tabs.basic.fill`) carry a note "undecided" since 2026-10-22 and were never decided | S | comment in the file, lines 414 to 416 | 0.8.3+0.8.4+0.8.5 |
| 424 | `rest@kde-breeze/light:chrome.side_panel.settings.palette.text` and 44 more | E | as 174 | S | as 174 | 0.8.3+0.8.4+0.8.5 |
| 474 | `menu@adwaita:chrome.side_panel.settings.mode.fill` and 2 more | E | no defect of its own: goes when the menus agree (182, 189) | S | reason read | 0.8.3+0.8.4+0.8.5 |
| 482 | `adwaita:chrome.side_panel.inspector_tabs.theme.w` and 5 more | U | gpui lays text and boxes on whole pixels, one pixel apart from iced. The reason's two last parts speak of material-3, but every key is adwaita's: to be cut | - | gpui-pre 0.3.16 style.rs:554-556; keys read | 0.8.4 |
| 493 | `chrome.info.copy.x` and 11 more | U | gpui lays text and boxes on whole pixels: labels and what follows them lie up to one pixel off | - | gpui-pre 0.3.16 style.rs:554-556, taffy.rs | 0.8.3+0.8.5 |
| 510 | `material-3:basic.buttons.primary.w` and 1 more | E | the reason gives no cause: it says what padding the theme states, which explains no difference. Either rounding (then as 493) or a real difference nobody looked at | S | reason and keys read; git: from the first list of 2026-09-30 | 0.8.5 |
| 517 | `adwaita:chrome.status_bar.toggle.w` and 1 more | E | as 510: no cause given | S | as 510 | 0.8.4 |
| 524 | `material-3:chrome.status_bar.toggle.fill` | E | material-3 states no look for a flat button that is on, so each toolkit draws its own selected fill. Not sure: Material 3's baseline text button has none (material.md C5, 51); an icon button's selected look would be the nearest (41) | S | reason; material.md | 0.8.5 |
| 530 | `rest@kde-breeze/light:basic.table.row_2.text` and 1 more | V | kde.md D38: a selected row's outline in its fill's own colour, unstated today | - | facts row D38 (WRONG) | - |
| 537 | `material-3:basic.column_1.w` and 5 more | U | column edges on half pixels, rounded apart | - | gpui-pre 0.3.16 taffy.rs rounds each edge to device pixels | 0.8.5 |
| 548 | `adwaita:basic.column_2.w` and 6 more | U | as 537: a column's width is the difference of two rounded edges | - | as 537 | 0.8.3+0.8.4+0.8.5 |
| 560 | `adwaita:basic.column_2.h` and 3 more | E | gpui's text area pads its text 10 and 8 px where Breeze states 5 and Adwaita 0, and the column follows. Upstream, workaround possible: `Size::XSmall` pads 4 and 0, the rest from the root (not tried). The reason's part on the switch label gap is out of date (711) | M | gpui-component 0.13.0 sizing.rs `input_px`, `input_py`; textarea.rs `Sizable` | 0.8.3+0.8.4 |
| 569 | `adwaita:basic.column_4.h` and 2 more | E | no defect of its own: goes when 560, the list rows (material.md C9) and the expander (937) agree; its reason speaks of material-3 only, while two of the three keys are adwaita's and kde-breeze's | S | keys read | 0.8.3+0.8.4+0.8.5 |
| 577 | `adwaita:basic.column_5.h` | E | no defect of its own: goes when the tabs (993) agree; the reason speaks of material-3, the key is adwaita's | S | keys read | 0.8.4 |
| 583 | `adwaita:basic.buttons.heading.w` and 11 more | E | bold text in Adwaita Sans, one variable font file, is drawn at normal weight by gpui on Linux. The cause is gpui's text system, which asks for every face at the normal weight. It will also hide gnome.md 3.1 (bold button labels) in gpui | L | gpui-pre-wgpu 0.3.16 cosmic_text_system.rs:411, :578, `glyph_metrics(&[])` :242, :449; the same in gpui-fast-wgpu 0.1.22. Not tried: giving gpui's text system a bold copy of the face made from the variable file; if that draws, this is an error of size L. Untried, so an error until a trial shows otherwise (rationale C13) (class corrected 2026-12-14) | 0.8.4 |
| 600 | `adwaita:basic.buttons.default.w` and 3 more | U | as 493 | - | as 493 | 0.8.4+0.8.5 |
| 609 | `hover@basic.buttons.default.border` | E | the reason is out of date: all seven presets state the hovered button's line, so our own variant always draws the Basic button and the limit is not reached; the key hides a difference that should fail the check | S | snapshots button.body HOVER; mapping/builders.rs `hover_border`; demo.rs `bordered`; no run made | 0.8.4 |
| 615 | `adwaita:basic.buttons.default.label.y` and 23 more | U | as 267: labels centred on a fractional line | - | as 267 | 0.8.3+0.8.4+0.8.5 |
| 644 | `kde-breeze:basic.buttons.disabled.label.x` and 1 more | E | the reason gives no cause and names adwaita and material-3, while one of the two keys is kde-breeze's | S | keys read | 0.8.3?+0.8.5 |
| 651 | `material-3:basic.buttons.tooltip.x` and 5 more | U | each toolkit's text shaper gives a word a slightly different width | - | reason read, not looked up upstream | 0.8.5 |
| 662 | `kde-breeze:basic.checkboxes.unchecked.w` and 2 more | U | as 493 and 651 | - | as 493 | 0.8.3+0.8.4 |
| 670 | `kde-breeze:basic.checkboxes.checked.mark.x` and 15 more | E | no preset states a check mark's size, and each toolkit draws its own (iced draws egui's tick); platform-facts §2.5 says the mark fills the box on three platforms. The values are to be collected; no fact row names them | M | snapshots checkbox.checkmark: colour and stroke only; platform-facts.md §2.5 | 0.8.3+0.8.5 |
| 691 | `adwaita/dark:basic.checkboxes.disabled.mark.mark` and 1 more | E | the reason is untrue: it says the widget does not know the page's colour, while our gpui check box fades fill, mark and border as one over it; the keys hide a difference that should fail the check | S | gpui widgets/checkbox.rs `faded_over`, since b37ddfa62 (2026-09-30); no run made | 0.8.4 |
| 698 | `basic.radios.option_a.indicator.border` and 1 more | U | antialiasing of a 1 px ring, each renderer its own | - | reason read, not looked up upstream | 0.8.3 |
| 705 | `material-3:basic.radios.option_a.indicator.fill` | U | as 698, on the radio's inner edge | - | as 698 | 0.8.5 |
| 711 | `kde-breeze:basic.switches.off.w` | E | the reason is untrue: it says the model has no switch label gap; it has `switch.label_gap`, kde-breeze states 4, and all three showcases draw it. What is left is rounding (as 723), or a difference nobody looked at | S | snapshots switch.label_gap; gpui switch.rs, iced `switch_row`, egui-widgets switch.rs | 0.8.3? |
| 717 | `kde-breeze:basic.switches.on.w` | E | as 711 | S | as 711 | 0.8.3? |
| 723 | `adwaita:basic.switches.off.label.y` and 9 more | U | as 267: edges rounded apart by a pixel | - | as 267 | 0.8.3+0.8.4 |
| 738 | `kde-breeze:basic.switches.disabled.w` | E | as 711 | S | as 711 | 0.8.3? |
| 744 | `adwaita:basic.text_inputs.heading.w` and 3 more | E | as 583 and 651: the width of bold headings | S | as 583; the half on iced's widths not looked up. Untried, so an error until a trial shows otherwise (rationale C13) (class corrected 2026-12-14) | 0.8.4 |
| 753 | `basic.text_inputs.placeholder.text.present` | E | the check is blind here: gpui draws the placeholder but reports no place for it, so its colour, wrong wherever the platform's placeholder is not its secondary text (docs/todo.md, line 3089), is compared with nothing | M | reason read, not re-read at 0.13.0. Way round: the text field of our own that line 3089 needs, or a place read from the painted frame | 0.8.4 |
| 759 | `adwaita:basic.text_inputs.placeholder.text.y` and 4 more | E | as 753; the places left over are rounding (267) | S | as 753 | 0.8.4 |
| 769 | `basic.text_inputs.disabled.text.text` | E | gpui draws a disabled field's text at half the stated strength, so paler than the platform's, under every preset. Upstream, workaround possible: hand it a colour that gives the stated one once halved over the field (possible wherever that colour is in range; not tried) | M | gpui-base 0.13.0 input/base/element.rs:3930: `color.opacity(0.5)` | 0.8.3 |
| 775 | `rest@adwaita:basic.text_inputs.focused.border` and 1 more | E | gpui draws its own border and 3 px ring round a focused field, not the theme's inset ring. Upstream, workaround possible: `Input::focus_bordered(false)` and our own ring, as our other widgets draw it (not tried) | M | gpui-component 0.13.0 input/input.rs:458 `pub fn focus_bordered` | 0.8.3 |
| 782 | `adwaita:basic.text_inputs.focused.text.text` and 2 more | E | the check is blind here: since a blinking caret may be caught on or off, the focused field's text colour is compared under no preset. A caret held still for a capture would end it | S | reason and keys read | 0.8.4 |
| 790 | `menu@basic.text_inputs.focused.border` and 1 more | E | two things under one reason: in gpui a field looks unfocused while a menu is open (the showcase's own menu bar takes the focus; keys could be routed without it, not tried); and the key `rest@material-3` is no menu capture, so its reason is wrong. Its cause may be material.md C1, the 2 px line of a focused field | M | keys read; demo.rs `MenuBar` tracks its own focus; material.md C1 | 0.8.4+0.8.5 |
| 797 | `adwaita:basic.text_area.field.h` and 1 more | E | as 560: the text area's height | S | as 560 | 0.8.3+0.8.4 |
| 804 | `adwaita:basic.text_area.field.text.x` and 3 more | E | as 560: the text's place in it | S | as 560 | 0.8.3+0.8.4 |
| 813 | `basic.drop_down.trigger.text.present` | E | as 753: gpui's Select draws its value but reports no place for it, so the check cannot compare it | S | reason read, not re-read at 0.13.0. Goes with the trigger of our own (docs/todo.md, lines 3055 and 3564) | 0.8.4 |
| 819 | `basic.drop_down.trigger.arrow.present` | E | as 813, the arrow | S | as 813 | 0.8.4 |
| 825 | `material-3:basic.drop_down.trigger.arrow.x` | E | material-3 leaves the arrow's column out, so each toolkit places the arrow its own way | S | reason; material.md 87 gives the padding behind it only | 0.8.5 |
| 831 | `kde-breeze:basic.drop_down.trigger.arrow.mark` | E | as 813, the arrow's colour, which is the muted one whatever the theme states | S | as 813; docs/todo.md, line 3055 | 0.8.3 |
| 837 | `material-3:basic.number_input.field.text.h` | F | egui's number field has its own line height; the text stays centred, so nothing visible differs | - | reason read; egui 0.38.0 not re-read | - |
| 843 | `basic.segmented.control.w` and 13 more | E | kde-breeze states no padding of a segment and material-3 none above and below, so the control is of three widths. KDE's control becomes kirigami-addons' `SegmentedButton` whole, with its padding of 6 | M | reason; kde.md U84; the rationale's C12 | 0.8.3+0.8.5 |
| 862 | `kde-breeze:basic.segmented.day.x` and 1 more | E | gpui insets the segments by 4 px in a track where KDE and Material state none: the showcase's constant, or a 0 the presets should state | S | demo.rs `SEGMENTED_TRACK_PADDING`; snapshots segmented_control.track | 0.8.3+0.8.5 |
| 869 | `kde-breeze:basic.typography.caption.text` | E | as 174 | S | as 174 | 0.8.3 |
| 876 | `basic.list.frame.h` and 2 more | V | material.md C9: a list row is 56 high, unstated today | - | facts row C9; adwaita's key is rounding (as 267) | - |
| 884 | `basic.list.row_1.h` and 6 more | V | as 876 | - | as 876 | - |
| 896 | `basic.list.scrollbar.present` | E | as 753: gpui's List draws its scroll bar but reports no place for it | S | reason read, not re-read at 0.13.0. Way round, not tried: the place computed from the list's scroll state, or a bar of our own | 0.8.4 |
| 902 | `material-3:basic.list.row_1.w` and 3 more | V | material.md 14 and 17: the bar is 4 px wide and lies over the content, so the rows no longer make room for it | - | facts rows 14, 17 (WRONG) | - |
| 911 | `material-3:basic.list.scrollbar.y` | V | as 902; that gpui's bar reaches past the rounded corners is docs/todo.md, line 5640 (E) | - | as 902 | - |
| 917 | `kde-breeze:basic.list.scrollbar.h` and 1 more | E | the kde-breeze key is the missing place of gpui's bar (896); the material-3 key goes when material.md 14, 17 and C9 are built | S | as 902 and 896 | 0.8.4+0.8.5 |
| 924 | `basic.list.scrollbar.thumb.present` | E | as 896, the bar's handle | S | as 896 | 0.8.4 |
| 930 | `adwaita:basic.list.scrollbar.thumb.h` and 1 more | E | as 917 | S | as 917 | 0.8.4+0.8.5 |
| 937 | `material-3:basic.expander.details.h` and 8 more | E | material-3 leaves out whether an expander has a frame, its arrow's side, gap and indent: gpui draws a frame, iced and egui none. Partly covered (material.md 29, 30, 89, 90, C7); side, gap and indent in no row | S | snapshots expander; material.md | 0.8.5 |
| 951 | `kde-breeze:basic.expander.details.arrow.x` and 8 more | E | as 937; for kde-breeze the header's padding is kde.md D24 | S | as 937 | 0.8.3+0.8.5 |
| 965 | `kde-breeze:basic.expander.details.arrow.mark` and 1 more | E | iced and egui draw the expander's arrow as a filled triangle where Breeze, libadwaita and WinUI draw a chevron (macOS's is a triangle by platform-facts §2.27, a chevron by macos.md 98) | M | egui-widgets expander.rs `triangle`; showcase-iced.rs "a filled triangle"; platform-facts.md §2.27 | 0.8.3+0.8.4 |
| 972 | `kde-breeze:basic.expander.more.title.y` | E | the reason speaks of material-3, the key is kde-breeze's; kde.md D24 changes the header there | S | keys read | 0.8.3 |
| 978 | `material-3:basic.table.heading.y` | E | no defect of its own: goes when the expander above it agrees (937) | S | reason read | 0.8.5 |
| 984 | `material-3:basic.table.frame.h` and 3 more | V | material.md C9: a table row is 52 high, unstated today | - | facts row C9 | - |
| 993 | `adwaita:basic.tabs.bar.h` and 5 more | E | as 400: iced's Basic tabs are taller than stated | S | as 400 | 0.8.3+0.8.4 |
| 1004 | `material-3:chrome.side_panel.inspector_tabs.theme.x` and 3 more | E | material-3 states no space between tabs, and egui then leaves 6 px where the two others leave none; the preset should state it | S | snapshots tab.item_gap null; material.md has no row | 0.8.5 |
| 1013 | `adwaita:basic.tabs.bar.w` and 3 more | E | as 400: iced's tabs are 66 px wide where Adwaita states 64 (gnome.md 2.33 makes it 54) | S | as 400; the figures are the reason's | 0.8.4 |

## [gpui] (40 entries)

| line | widget | class | what is wrong, in one sentence | size | checked how | release |
|---|---|---|---|---|---|---|
| 30 | AttachmentActions | E | no sample shows it: the action buttons of an `Attachment`. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Attachment::actions`), gpui-component 0.13.0 | 0.8.4 |
| 31 | AttachmentGroup | E | no sample shows it: the scrollable row attachments stand in. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`AttachmentGroup::new`), gpui-component 0.13.0 | 0.8.4 |
| 32 | BubbleContent | F | built inside every Bubble, which the showcase shows | - | gpui-component 0.13.0 bubble.rs:61 | - |
| 33 | BubbleGroup | E | no sample shows it: the group of one sender's bubbles. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`BubbleGroup::new`), gpui-component 0.13.0 | 0.8.4 |
| 34 | BubbleReactions | E | no sample shows it: the reactions on a bubble's edge. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Bubble::reactions`), gpui-component 0.13.0 | 0.8.4 |
| 35 | ButtonIcon | F | a hidden wrapper inside every Button; nothing is drawn wrong | - | gpui-component 0.13.0 button/button_icon.rs: `#[doc(hidden)]` | - |
| 36 | CrossLine | F | built by upstream's own widgets, which the showcase shows; nothing is drawn wrong | - | reason read, not looked up upstream | - |
| 37 | DialogAction | F | draws nothing of its own: a bare box round the dialog's button that passes the click on | - | reason read (dialog/footer.rs), not looked up upstream | - |
| 38 | DialogContent | F | built inside every Dialog, which the showcase shows | - | gpui-component 0.13.0 dialog/dialog.rs:878 | - |
| 39 | DialogHeader | F | built inside every AlertDialog, which the showcase shows | - | gpui-component 0.13.0 dialog/alert_dialog.rs:341 | - |
| 40 | Dot | F | built by upstream's own widgets, which the showcase shows; nothing is drawn wrong | - | reason read, not looked up upstream | - |
| 41 | DropdownMenuPopover | F | built by upstream's own widgets, which the showcase shows; nothing is drawn wrong | - | reason read, not looked up upstream | - |
| 42 | ListSeparatorItem | E | no sample shows it: the separator row of a List. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`ListSeparatorItem`), gpui-component 0.13.0 | 0.8.4 |
| 43 | Loading | E | no sample shows it: the skeleton rows of a List or Table that loads, in the toolkit's own colours and sizes | S | gpui-component 0.13.0 list/delegate.rs, table/delegate.rs: drawn while the delegate reports loading; no sample's delegate does | 0.8.4 |
| 44 | MessageAvatar | F | built inside every Message with an avatar, which the showcase shows | - | gpui-component 0.13.0 message.rs:138; demo.rs `.avatar(..)` | - |
| 45 | MessageFooter | E | no sample shows it: the line under a Message. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Message::footer`), gpui-component 0.13.0 | 0.8.4 |
| 46 | MessageGroup | E | no sample shows it: the group of one sender's messages. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`MessageGroup::new`), gpui-component 0.13.0 | 0.8.4 |
| 47 | MessageHeader | E | no sample shows it: the line over a Message. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Message::header`), gpui-component 0.13.0 | 0.8.4 |
| 48 | QuestionnaireChoiceDescription | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 49 | SearchableListItemElement | F | the rows of every Select and Combobox, which the showcase shows | - | gpui-component 0.13.0 searchable_list/adapter.rs:129 | - |
| 50 | SidebarFooter | E | no sample shows it: the footer of a Sidebar. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Sidebar::footer`), gpui-component 0.13.0 | 0.8.4 |
| 51 | SidebarHeader | E | no sample shows it: the header of a Sidebar, where the showcase passes a plain box. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`Sidebar::header`), gpui-component 0.13.0 | 0.8.4 |
| 52 | SidebarToggleButton | E | left out since under SF Symbols and Segoe Fluent it would draw Lucide: our `WidgetIcons` serves neither set, so on macOS and Windows every icon gpui-component draws itself is Lucide beside the native ones. The same error as docs/todo.md, line 5270; size L, once for both | L | docs/todo.md *gpui: the widgets' own icons under SF Symbols and Segoe Fluent*; code not re-read | 0.8.4 |
| 53 | SpeechButton | E | left out since under SF Symbols and Segoe Fluent it would draw Lucide: our `WidgetIcons` serves neither set, so on macOS and Windows every icon gpui-component draws itself is Lucide beside the native ones. The same error as docs/todo.md, line 5270; size L, once for both | L | docs/todo.md *gpui: the widgets' own icons under SF Symbols and Segoe Fluent*; code not re-read | 0.8.4 |
| 54 | TableCaption | E | no sample shows it: the caption under a Table. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`TableCaption`), gpui-component 0.13.0 | 0.8.4 |
| 55 | TableFooter | E | no sample shows it: the footer section of a Table. Supported means themed and shown | S | not named in the gpui showcase; built by the application (`TableFooter`), gpui-component 0.13.0 | 0.8.4 |
| 56 | WindowBorder | F | drawn by upstream's root plugin round the showcase's window, so it is on screen; only the check does not count it. Its shadow is wrong: docs/todo.md, line 3077 | - | reason read | - |
| 60 | Questionnaire | E | no sample, so nobody has seen it under a native theme: its state is built through a `Result`, and gpui's entity closure may not fail | M | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result`. The same entry as docs/todo.md, line 5587 | 0.8.4 |
| 61 | QuestionnaireActions | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 62 | QuestionnaireChoice | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 63 | QuestionnaireChoices | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 64 | QuestionnaireError | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 65 | QuestionnaireInput | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 66 | QuestionnaireItem | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 67 | QuestionnaireProgress | E | no sample, so its look under a native theme was never seen; one piece of work with `Questionnaire`, docs/todo.md, line 5587 | S | gpui-base 0.13.0 questionnaire/state.rs:48-51: `new` is the only constructor, still a `Result` | 0.8.4 |
| 74 | PlotAppearScope | F | a wrapper that paints nothing | - | reason read, not looked up upstream | - |
| 75 | PlotElement | F | built by upstream's own widgets, which the showcase shows; nothing is drawn wrong | - | reason read, not looked up upstream | - |
| 76 | ResizeHandle | F | built by upstream's own widgets, which the showcase shows; nothing is drawn wrong | - | reason read, not looked up upstream | - |
| 77 | ScrollableMask | F | a wrapper that paints nothing | - | reason read, not looked up upstream | - |
| 78 | VirtualList | F | a wrapper that paints nothing | - | reason read, not looked up upstream | - |

## [iced_widget] (7 entries)

| line | widget | class | what is wrong, in one sentence | size | checked how | release |
|---|---|---|---|---|---|---|
| 84 | float | F | paints nothing of its own | - | reason read, not looked up upstream | - |
| 85 | keyed | F | paints nothing of its own | - | reason read, not looked up upstream | - |
| 86 | lazy | F | paints nothing of its own | - | reason read, not looked up upstream | - |
| 87 | pin | F | paints nothing of its own | - | reason read, not looked up upstream | - |
| 88 | sensor | F | paints nothing of its own | - | reason read, not looked up upstream | - |
| 89 | shader | F | needs a drawing pipeline of the application's | - | reason read, not looked up upstream | - |
| 90 | themer | F | paints nothing of its own | - | reason read, not looked up upstream | - |

## [iced_aw] (11 entries)

| line | widget | class | what is wrong, in one sentence | size | checked how | release |
|---|---|---|---|---|---|---|
| 101 | badge | E | iced_aw offers a badge; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 102 | custom_layout | F | a wrapper or a bare primitive; no platform control stands behind it | - | reason read | - |
| 103 | color_picker | E | iced_aw offers a colour picker; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 104 | date_picker | E | iced_aw offers a date picker; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 105 | drop_down | F | a positioner: it lays the application's own element over the page and draws nothing | - | iced_aw 0.14.1 widget/drop_down.rs: no `fill_quad`, no `Catalog` | - |
| 106 | labeled_frame | E | iced_aw offers a frame with a title; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 107 | quad | F | a wrapper or a bare primitive; no platform control stands behind it | - | reason read | - |
| 108 | slide_bar | E | iced_aw offers a slide bar; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 109 | time_picker | E | iced_aw offers a time picker; the connector gives it no style and no sample shows it, so an application gets iced_aw's own look beside ours | M | reason read; iced README: `styles::aw` has card, menu, tab_bar, sidebar, selection_list, spinner; what each platform's control looks like has to be read first | 0.8.3+0.8.4+0.8.5 |
| 110 | typed_input | F | a wrapper or a bare primitive; no platform control stands behind it | - | reason read | - |
| 111 | wrap | F | a wrapper or a bare primitive; no platform control stands behind it | - | reason read | - |

## [egui] (1 entries)

| line | widget | class | what is wrong, in one sentence | size | checked how | release |
|---|---|---|---|---|---|---|
| 119 | Aligned | F | a layout wrapper that draws nothing | - | reason read, not looked up upstream | - |

`[egui_ui]` and `[egui_extras]` are empty.

## Counts

Before the second sorting in brackets.

| list | E | V | U | D | F | M | all |
|---|---|---|---|---|---|---|---|
| parity groups | 60 (47) | 6 (8) | 12 (22) | 0 (2) | 1 (0) | 0 | 79 |
| [gpui] | 24 (2) | 0 | 0 (9) | 0 | 16 (29) | 0 | 40 |
| [iced_widget] | 0 | 0 | 0 | 0 | 7 | 0 | 7 |
| [iced_aw] | 6 (0) | 0 | 0 | 0 | 5 (11) | 0 | 11 |
| [egui] | 0 | 0 | 0 | 0 | 1 | 0 | 1 |
| all | 90 (49) | 6 (8) | 12 (31) | 0 (2) | 30 (48) | 0 | 138 |

The errors by size: S 67, M 20, L 3; of them in the parity groups S 46, M 13, L 1 (before: S 35, M 12).

Of the 47 E groups of the first sorting, 23 name a cause of their own and the others follow from one of them. Of the 11
added, four name a cause of their own (609, 691, 753 and 813, the last two one cause with the text field and the
drop-down trigger in backlog.md) and one more is the list's bar (896); the other six follow from these.

Reasons in the file that are untrue or explain nothing, to be rewritten whatever the values become: 148 (kde-breeze keys), 482, 510, 517, 560, 569, 577, 609, 644, 691, 711, 717, 738, 790, 972.
