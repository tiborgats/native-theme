# native-theme-egui-widgets

Theme-driven egui widgets for applications using
[`native-theme-egui`](../native-theme-egui/README.md).

[Overview](#overview) · [Quick start](#quick-start) · [What each widget reads](#what-each-widget-reads) · [Features](#features) · [Limits](#limits)

## Overview

`native-theme-egui` maps a `native-theme` theme onto egui's `Style` and role
scopes. Where egui lacks a widget, or draws a detail from a hardcoded value
that no `Style` reaches, this crate draws it:

| Widget | What it adds over plain egui |
|---|---|
| `button::Button` | Each state's own look of a push, default, primary, flat or tool button, on or off (egui paints a selected button in its selection colours in every state, and one look for a press and a focus), and a tool button out of the Tab order where the theme says, its press leaving the focus where it is or taking it |
| `switch::Switch` | Native toggle switch (egui has no switch widget) |
| `slider::Slider` | Independent knob colour and rest/hover/focus outlines (egui ties knob fill to the rail and stroke to value text), the rail's and the value's own lines (egui draws none), and the theme's tick marks (egui draws none) |
| `slider::RangeSlider` | The same two-knob slider, each knob in its own state and a focus stop of its own, with tick marks |
| `spinner::Spinner` | The theme's spinner: the icon theme's busy icon, turned in its room, where the theme's is one (KDE's cog), its arc that grows and shrinks over a ring, or its wheel of spokes where it is one of these, else the icon set's animated indicator, or an arc at the theme's stroke width; it fades in, and out when stopped, where the theme says |
| `segmented_control::SegmentedControl` | Joined segmented control (egui has none) |
| `links::link`, `links::hyperlink` | Theme hover, pressed, disabled, and visited link colours |
| `links::text_link` | A link inside a text in the theme's link colours that senses clicks alone, so it is no Tab stop and takes no key, as Kirigami's link in a `Text` (K990); in a Kirigami dialog the focus is then on the accept button |
| `combo_box::ComboBox` | Theme height, side padding, and the theme's arrow, else a stroked open chevron (egui uses a filled triangle in a square box) |
| `combo_box::ComboBox::show_index` | A drop-down that knows its rows; where the theme states `combo_box.interaction` `q_combo_box` (K185), with `QComboBox`'s keys: the arrows, Home, End and a letter choose without opening it, and move the highlight of the open list (else egui's own keys), the highlight staying with its item while the rows change (`Item::id` for a row whose text is a live value; else its text, the n-th of rows alike staying the n-th) |
| `combo_box::ComboBox::show_index_optional` | `show_index` where no row may be chosen: `None` shows the application's own text, the keys go on from no row, and WinUI's Ctrl with Enter or Space clears the choice (windows.md E59) |
| `combo_box::ComboBox::show_editable` | A drop-down whose text can be typed, which egui does not have |
| `combo_box::row` | Where the theme states `combo_box.interaction` `q_combo_box` (K132), the open list's one current row, the row the pointer was on last or the focus has come to, the chosen one until then; each row in `combo_box.item`'s look (egui, and the crate where no interaction is stated, highlights the hovered row and the chosen one apart); under every theme the list opens with its chosen row in view, from its first frame on |
| `combo_box::list_role` | The role a drop-down's open list is laid in, the one `ComboBox` takes by itself: `Role::ComboBoxList` where the theme states `combo_box.list` or `combo_box.item`, else `Role::ComboBox`, the drop-down's own, as before 0.8.3; for egui's own `ComboBox`'s `popup_style` |
| `combo_box::ComboBox::selected_color`, `combo_box::color_row`, `color_text_row` | A drop-down of colours, which egui does not have: the colour as a box in the field and in each row; `Item::color` gives the same to `show_index` |
| `dialog::Dialog`, `dialog::buttons` | A dialog with a title, a close button, a body that scrolls between two lines, or over the one above the buttons where the theme draws that alone, and a button row in the platform's order, which comes in and leaves as the theme says, where the theme states `dialog.interaction` `q_dialog` gives the focus to its first widget and has a default button Enter presses (`Dialog::default_button`), Ctrl+Enter too from a text field of one line or of many, adding no line (K585, K586), and Shift+Enter in a field of one line leaving it the focus (K586), under `kirigami_dialog` keeps the focus itself at the open and presses no button at Enter (K234, K377), under either gives the focus back once it is gone; as wide as its content where the theme says so, measured again while it is open when `Dialog::width_key` changes; mirrored from right to left, the body's widgets at the right (egui's `Modal` is one area without a title, gives nothing the focus, fades in and is gone at once; egui's field of one line gives its focus up at Shift+Enter) |
| `radio_button::RadioButton` | egui's own in the connector's `Role::Radio` scope; the dot grows and fades in where the theme states `radio.dot_reveal` `breeze_grow` (K179) (egui changes at once); the buttons of one `RadioButton::group` are walked and chosen by the arrows where it states `button.interaction` `gtk_button` (GN-89.26) or `win_ui_button`, where Right and Left go to the button that lies there, Ctrl with an arrow moves the focus alone and the group is one Tab stop, at the chosen button (windows.md E144) |
| `check_box::CheckBox` | The theme's check and half-checked marks, in their size and pen (egui draws its own from fixed points), and the theme's way from one to the next: the mark drawn along where `checkbox.check_reveal` states it, in its own time and at its whole opacity where `checkbox.check_reveal_transition` is stated, whole at once elsewhere, the fill and the hover line fading (egui changes at once) |
| `progress_bar::ProgressBar` | Theme corner radius, minimum width, and optional track outline and the fill's own line, each fill ending under its line where the line's alignment puts it, or a line on each side stated alone (egui draws no outline); filled from the right where the theme reads from right to left (egui fills from the left); its percentage or a text beside the groove, where the theme states the text's place (egui's lies over the bar); `ProgressBar::busy`, a bar whose end is unknown, in the theme's moving stripes, or its own fill moving as the theme states (egui pulses its fill and turns an arc) and reporting no value; disabled under a theme that dims by opacity, faded as one widget over the window's colour, or over the one `ProgressBar::backdrop` names for a bar on a card (egui fades the groove and the fill each by itself, so the groove shows through) |
| `popover::show` | An `egui::Popup` with the theme's arrow, from the panel to the middle of its anchor (egui's has none) |
| `expander::Expander` | Theme arrow side, arrow gap, body indent, outer frame, and the theme's arrow, else a stroked chevron (egui's `CollapsingHeader` shares one indent, frames only the header and draws a filled triangle) |
| `group_box::group_box`, `group_box::group_box_mnemonic` | A frame round related controls with its title inside or on top, where the theme lays it (egui's `Ui::group` is a frame with no title) |
| `sidebar::Sidebar` | A side bar's rows: each as wide as its panel, in the theme's margin, padding, corners and each state's look, the icon and text where the theme places them, section headings, and, where the theme states `sidebar.interaction` `k_page_view` (K278, K360), one Tab stop walked by Up, Down, Home, End, Page Up and Page Down, an item chosen at the press of the left, right or middle button and a press on an item shown in part shown whole after the double-click wait as KDE's page list; where it states none, an item chosen at a left press, no key bound and no focus taken (egui's `selectable_label` is a button as wide as its text, each a Tab stop of its own); the Menu key on the focused side bar answers `SidebarResponse::menu_key`, the current item's centre or the view's middle with none, as KDE's list (`views::menu_key_point`, K1218 to K1221); under `gtk_list_box` `SidebarResponse::menu_item` names the item whose menu the right button or the key asks for and its point, and `SidebarResponse::activated` the item a click, Space or Enter selected (GN-89.13, GN-89.14) |
| `list::CheckRow` | A list's row with a check box before its text: the box at `list.item_check`'s place, 7 from the row's leading edge and its text 9 after it in a row 26 high under kde-breeze (K822), in the check box's look of the row's check state, hovered with the pointer anywhere on the row but in a disabled row, unchanged in a selected row (K1007); a click on the box toggles it alone, not choosing the row; egui has no checkable row |
| `line_field::LineField` | A field of one line in the theme's field, all its text selected where Tab brings the focus in and the theme states it (K957) (egui's `TextEdit` puts its caret at the end) |
| `spin_box::SpinBox` | A number field with an arrow up and one down, or a minus and a plus beside each other where the theme says so, each in its own state, its keys, and a held arrow's repeat and the wheel where the theme says; where the theme states `input.interaction` `q_line_edit` its K243 keys (Page Up, Page Down, Ctrl's ten steps, Enter selecting the number) and typed text checked as KDE's Qt checks it (refused, unfinished or a number of the range), Escape passed on; where it states `gtk_entry` Page Up and Page Down ten steps, with Ctrl to the range's ends, no step with Alt, Shift or the Windows key, the middle button of an arrow ten steps and its right button the range's end, the caret before the number and nothing selected after a step, typed text read at Enter, at a step and as the focus leaves, as the number it begins with (GN-93.7) or else as 0, put into the range, an arrow giving the field the focus, Escape leaving it there and the steps of a held arrow or key growing to ten (GN-23, GN-84.11, GN-84.12, GN-89.27 to GN-89.30); where it states `win_ui_text_box` a page of `large_step`, text read at a step, Enter's release and as the focus leaves, Escape bringing the value back, the wheel with the focus alone, an arrow leaving the focus where it is, all the text selected as the focus comes (windows.md E62 to E66), and no value for an emptied text where it may have none (`SpinBox::optional`, E64); where it states `ns_text_field` Escape leaving the focus there (F2I-1.7); else Up and Down alone as egui's `DragValue` and text read by `f64::from_str`; the decimal and group separators the application's (`decimal_separator`, `group_separator`; `.` and `,` where unset; a digit, a sign, `e` or `E`, and white space as the decimal one, refused and reported by `SpinBox::fault`; white space such as U+00A0 taken as the group one) (egui's `DragValue` is a number dragged in a button, without arrows) |
| `tab::label_on_row`, `tab::least_width`, `tab::label` | A tab's label with its baseline on the pixel row the theme states, the font's ascent and descent centred in the tab (egui centres the text line); a text-only tab's least width, its label's natural width as Qt sizes it in the tab's padding, at least the tab's least width (egui's `Button` reads no least width from the style), and its label at that natural width (egui lays some texts a fraction of a pixel wider) |
| `tab::separators`, `tab::bar_line` | The lines on the boundaries of a row's tabs, none beside a tab the theme hides them at, and the line under the bar, open under the selected tab (egui has no row of tabs: the application lays buttons and calls the two with their places) |
| `date_picker::DatePickerButton` | A date on a button that opens the theme's calendar, with KDE's keys where the theme states `calendar.interaction` `KDatePicker`, a button to today, a field for a typed date and the year's weeks, and rows of dates counted from today under them where the theme says so, every name of it the application's to translate (egui has no date picker; egui_extras' writes its sizes, its names and the mark on today in itself) |
| `marks::shape` | The theme's marks and arrows as egui shapes, for egui's own `ComboBox` and `CollapsingHeader` through their `icon` |
| `menu::Item`, `menu::SubMenu`, `menu::BarTitle`, `menu::separator`, `menu::section` | A menu's rows in each state's look with the theme's two paddings, check column, icon swap, submenu arrow, delay and place, an open menu-bar title, a title with no entries that lights and holds the bar as a `QMenuBar`'s (`BarTitle::empty`), the separator's line and a heading; where the theme states `menu.interaction` `q_menu` (K555 to K578), the empty title's Left and Right opening the titles beside it where the pointer lit it from an open menu, and Left and Right from another title's open menu stopping on it (K575), a text field focused before a click on a title keeping its focus once the menu closes (K568, K572), the bar holding the focus after Escape from a menu a key reached from another title's, a further Escape stopping at it and the empty title a click lights then taking Left and Right (K634, K635, probe QW), one highlighted row, which the pointer and the keys share, Right and Left go from a menu of a bar to the next, and from right to left Left opens a submenu and Right closes it; Home, End, Page Up and Page Down go to the first and the last row, Return with no row in focus to the first, Return runs a row and closes every menu, Space runs nothing and opens nothing, Escape closes one menu at a time, an arrow onto a submenu's row leaves it closed, and on the bar's empty part a left press puts out a lit title and a right press leaves a menu open, as a `QMenu`'s and a `QMenuBar`'s (probe Q15, K570 to K578), egui's own keys where it states none (egui pads an entry alike on both sides, opens a submenu at once and closes it on the next row, draws a title from the pointer alone, highlights a row for the pointer and one for the focus, its keys leave no menu of a bar, it has no Home, End or page keys in a menu, runs a row on Space and on Return keeps the menu open, closes the whole chain on Escape, opens a submenu whose row an arrow focuses, and closes a menu at any button's click) |
| `menu::ContextMenu` | A context menu opened at the pointer by a secondary click: at the pointer's global logical position rounded, slid back at the window's end edge from left to right, flipped to the pointer's right at its start edge from right to left and above the pointer at the bottom, as a `QMenu`'s on X11 (K701 to K703), and closed by a press outside it that reaches no widget and opens no menu (K705, K706) (egui's own `Response::context_menu` opens at the pointer's place in the window and hands that press on) |
| `menu::scrolled` | A menu taller than the window: under `menu.interaction` `QMenu` cut to one point less than the window, its rows scrolled with no bar under its scrollers, a step every `menu.scroll_step_ms` on a scroller, a step a wheel notch, the keys' row brought to the scroller's line, Page Down and Page Up by the scrollers' rows (K1005, K1090 to K1092); else egui's `ScrollArea` with its bar |

Every widget reads the `ResolvedTheme` of the installed `ThemeAtlas` in the
colour scheme egui is drawing, and contains no colour, radius or metric of its
own. Without an atlas installed, each renders as egui's own counterpart.

## Compatibility

Built for egui 0.38.0, which it reaches through the connector (re-exported as
`native_theme_egui_widgets::connector::egui`), with `rust-version = "1.95"`, as
the connector. The connector's
[Compatibility](../native-theme-egui/README.md#compatibility) section lists the
floors and the versions verified.

## Quick start

```toml
[dependencies]
eframe = "0.38.0"
native-theme-egui = { version = "0.8", features = ["native"] }
native-theme-egui-widgets = "0.8"
```

Install the connector's atlas once (see
[`native-theme-egui` Quick start](../native-theme-egui/README.md#quick-start)),
then add widgets using `ui.add(..)` (or `ComboBox::show_ui` / `Expander::show`
for closure-based widgets). This crate re-exports the connector as `connector`:

```rust,no_run
use native_theme_egui_widgets::connector::egui;
use native_theme_egui_widgets::switch::Switch;

fn settings(ui: &mut egui::Ui, wifi_on: &mut bool) {
    ui.add(Switch::new(wifi_on).label("Wi-Fi"));
}
```

There is no extension trait on `egui::Ui`: an inherent `Ui` method of the same
name would silently win over the trait's at every call site.

## What each widget reads

Under an installed `ThemeAtlas` (`native_theme_egui::to_theme`), every widget
reads each value where the theme states it and keeps egui's own where it does
not (the switch's label colour excepted, below). A fill stated as `Paint::None`
is transparent; a stroke stated as `Stroke::None` is no outline.

| Widget | Theme tokens read | Fallback when unstated |
|---|---|---|
| `button::Button` | `button.body` fill, outline, corners and outer shadows, `button.label` colour and `button.icon` colour and opacity, its greys by `Button::image_disabled` (the `Primary` or `Flat` variant, `DEFAULT` for a dialog's default button), or `toolbar.button`, `.button_label` and `.button_icon` for a tool button (a picture in its own colours lightened by `Button::image_lightened` where the state's `IconRenderingMode::Lightened` is stated, K268), each at the state of the pass (rest, hovered, pressed, focused by a key or otherwise, disabled), with `CHECKED` while on; `button.body(NONE)`'s least width where it shows a text, and its margin round a push button's frame, inside the box it takes (K180, K262: Breeze's frame 1 inside a box 84 wide at least); `toolbar.button(NONE)`'s least size, each way stated, for a tool button (GN-51: adwaita's 34 x 34); `toolbar.image_button_width` for one that shows an image alone, the image in its middle, no padding beside it counted (MAC-60.59: 40 on macOS 15, 36 on 27); `button.even_label_box`, the box round all lines of a push button's text made even each way; `toolbar.button_focus`, a tool button's Tab stop and whether its press takes the keyboard focus; `toolbar.text_button_as_push_button`, a text-only tool button drawn as a push button at its own height (GN-51); `toolbar.text_button_stroke`, the line of a tool button that shows a text in each state `toolbar.button` states none for, the calendar's buttons, in no bar, without it (MAC-54.2); `toolbar.button_label_spaces` beside a text-only tool button's label at its natural width (`native_theme_egui::fonts::natural_width`, K257, where `typography.text_metrics` is stated), in advances of the space as Qt gives it (`native_theme_egui::fonts::space_advance`, K258; egui's own, rounded, where that rule does not reach the face); where `typography.text_metrics` is `qt_font_metrics`, a centred text's pen started where Qt starts it on the text's advance (`native_theme::fonts::qt_centred_pen_x`, K325), and a push button's icon and text, and a tool button's filled at rest, placed as Qt places them, the icon's run from the device pixel `floor(s × x + ½)`, left to right (K350); `toolbar.button(NONE).margin` round a tool button, and round an application's own egui button by `button::in_tool_margin`, the two each its own height, centred in the row, the odd point below where `toolbar.item_centring` states it (K266), and so where the theme states none; from right to left (`context.direction`) the first of its contents at the right; for a label written with `&` marks (`Button::mnemonic`), `typography.mnemonic_underline` | the `Role::Button` or `Role::Toolbar` cell's look for the state; no tool button least size: its content and padding; no `image_button_width`: an image alone in its padding; no `text_button_as_push_button`: the bar's own button; a `&`-label with its marks stripped, no line and no key |
| `switch::Switch` | `switch.track` & `switch.thumb` (fills, outlines, sizes, track corners, the thumb's shadows; at rest, checked, hovered, pressed, disabled, the outlines also with a focus a key gave), the thumb's way over `switch.thumb`'s transition and the track's colours over `switch.track`'s, each the one of the state the switch goes to, or, where `switch.slide_fill` states it, the checked fill following the thumb; `switch.label` colour (else `typography.body.color`) and size, `switch.label_gap`, `switch.label_side`, `switch.label_gap_stretches`, `switch.thumb_inset` (the thumb's edge from the track's ends, K830; unstated, half the track's height less the thumb's), `switch.on_mark` & `switch.off_mark` (size, fill, outline, corners, the distance from the track's end) where `switch.show_state_glyphs` is `true`, the focus ring of `switch.container` round the track and the label | `egui::Checkbox` where the track size, checked thumb size, track or checked thumb fill, or one-radius track corners are unstated, or the label size is not a positive finite number |
| `radio_button::RadioButton` | over the connector's `Role::Radio` cell (`radio.indicator`, `radio.dot`, `radio.label`, `radio.label_gap`, `radio.disabled_opacity`): `radio.checked_fill_alpha`, `radio.hover_line_over` and `radio.indicator(NONE)`'s transition and fades, the dot's growth under `radio.dot_reveal`, `radio.container`'s padding and least size round the two, and the focus line under the label along the two transitions it states, its coming and its going, else with the fades its part states, or its focus ring, which the connector draws round the whole widget beside the circle's own; from right to left (`context.direction`) mirrored, the circle at the right; for a label written with `&` marks (`RadioButton::mnemonic`), `typography.mnemonic_underline` | the `Role::Radio` cell's circle and dot, changing at once; a `&`-label with its marks stripped, no line and no key |
| `progress_bar::ProgressBar` | `progress_bar.track` minimum width, corners, and stroke, side by side where it is stated per side; `progress_bar.fill(NONE)`'s stroke; its text: `progress_bar.label` at `NONE` and `DISABLED`, `progress_bar.label_layout` (`q_progress_bar`: beside the groove; `gtk_progress_bar`: above it, from the bar's start), `progress_bar.label_gap`, `progress_bar.label_end_inset` (beside the groove alone); where `typography.text_metrics` is `qt_font_metrics`, a centred text's pen where Qt's starts (K325); `context.direction`; busy: `progress_bar.indeterminate_stripes` width and colour, disabled its `disabled_color`, `progress_bar.fill(INDETERMINATE)` fill, corners and stroke, `progress_bar.track(INDETERMINATE)`, `progress_bar.indeterminate_period_ms`, `progress_bar.indeterminate_ignores_motion` (true: the stripes move under reduced motion and under none too, as Breeze's, K56, K110; else they stand still there), `progress_bar.indeterminate_reversed` (true: they move against the reading direction, as a short Breeze step is seen, K532), `progress_bar.indeterminate_motion` (in place of the stripes, its cycle `progress_bar.indeterminate_period_ms`, its rest at each end `progress_bar.indeterminate_rest_ms`); `progress_bar.fill`'s least width, which no fill is shorter than | egui's minimum width, pill radius, no outline, its text over the bar; busy without stripes: egui's animated bar, filled whole |
| `spinner::Spinner` | `spinner.kind`, `room`, `icon_sizes`, `period_ms`, `arc_motion`, `ring_color`, `spokes`, `ignores_motion` (true: it turns under reduced motion and under none too), `fade`, `color`, in a disabled `Ui` `disabled_color`, `diameter`, `stroke_width`, and in a place the application gives by `Spinner::size` `min_diameter`, `max_diameter` and `stroke_scales`, plus, for a freedesktop icon, the theme's colours (`IconColors::from_theme`) and `colors.window.foreground` for its `currentColor` | an indicator or an arc, of egui's own sweep, with no ring, standing still under reduced motion; no more room than the drawing; one turn a second; there and gone at once; egui's stroke, 3, and its text colour; as large as its place, its stroke the same at every size |
| `slider::Slider`, `slider::RangeSlider` | `slider.track`, `active_track`, and `thumb` fills (the two tracks' also at `HOVER` and `PRESSED`), sizes, `track` and `active_track` strokes (at `NONE`, and at `DISABLED` where a rule states them), margin (the handle's space), thumb rest/hover/pressed/focus/disabled outlines, each in its width (a `RangeSlider`'s too, and its disabled label in `colors.disabled_text`) and the thumb's shadows; the focus ring of `slider.thumb` round the knob and `slider.container`'s round the whole slider, which is at least as thick across its rail as `slider.container` states, the rail and the knob in its middle; with `ticks`, `slider.tick_length`, `slider.tick_length_above_only` and `slider.tick`'s fill (passed: `CHECKED`; `DISABLED`), least width and margin (for a `vertical()` one, its `orientation=Vertical` margin); its label on `typography.body`'s baseline; from right to left (`context.direction`) the lowest value at the right, the label at the left, Right lowering the value; under `slider.interaction` `QSlider` (kde-breeze) Qt's keys, wheel and presses in the application's `single_step` and `page_step` (unset: Qt's documented 1 and 10), a held rail's page step repeated after 500 ms, then every 50 ms (K1014), a press anywhere in the square round the knob taking it (K1015), a touchpad's scroll not drawn (`Slider`; `RangeSlider` keeps egui's); under `WinUiSlider` WinUI's keys in the application's `single_step` (unset: its `SmallChange`, 1) and its press, which gives the focus (windows.md E145), its ring shown from the next key that moves it, under `NsSlider` from left to right Right up by 5 % of the range, with Option too, Page Up and Page Down to its ends (F2I-9.1, MAC-48.2), egui's in what was not measured, Left, other modifiers and every key from right to left among it; under `GtkScale` (adwaita) GTK's keys, wheel and presses in the application's steps (unset: GTK's 1 and 10), a press giving the focus, its ring only where a key was pressed last (GN-93.1 to GN-93.3) (`Slider`); `slider.thumb_dot` of the knob's state, its dot, fill, size and corners | egui's slider dimensions and colours, keys and pointer; a mark at the rail's edge where no margin is stated, and no mark where no least width or no fill is stated (egui's slider draws none); no dot where it states no fill or no size |
| `segmented_control::SegmentedControl` | `segmented_control.segment_gap` and, with it, `segment` fill, line, corners, padding, least width and height and shadows and `label` colour, each at the segment's state and place, `segment_at_least_square`, a label's pen where Qt's starts where `typography.text_metrics` is `qt_font_metrics` (K325), `track` fill and line, `segmented_control.wraps` (a stated `false` keeps one row whatever `wrap()` asks, K829); with it or without, `segment`'s margin, the distance of its drawn box from its place; without it `track` padding, `segment` hover fill, corners and whether its vertical padding is stated, `separator` fill, and for a disabled control the `track`, `separator`, `segment` and `label` colours a rule states (`colors.disabled_text` for a label neither a rule nor an opacity dims); `colors.window.background` as the ground a disabled control fades over; `segmented_control.separator`'s height and its fill at the states of the two segments beside it, `segmented_control.indicator` along the bottom of a segment, its fill, size and margin | one frame round the segments where `segment_gap`, or a side of a segment's padding, is unstated; no room for a segment's line, least width or least height where unstated; no track padding; each segment rounded only where it meets the outline; with no ground, egui's own fade of a disabled `Ui`; a separator as high as the segments; no indicator where it states no fill or no height |
| `links::link`, `links::hyperlink` | `link.label` colours (rest, hover, pressed, visited, disabled) & underline, `link.container` fill & hover fill; the row of `link.label`'s baseline | egui's link colour, no background |
| `links::text_link` | as `links::link`; where `dialog.interaction` is `kirigami_dialog`, a click in a `dialog::Dialog` gives the focus to the accept button of `dialog::buttons` (K990); where it is `q_dialog`, the focus stays where it was | egui's `Link` as it draws itself, sensing clicks alone; the focus left as egui leaves it |
| `check_box::CheckBox` | `marks.check` and `marks.mixed` in `checkbox.checkmark(NONE)`'s size and pen, in the colour egui strokes its own mark in, `checkbox.checked_fill_alpha`, `checkbox.hover_line_over` and `checkbox.indicator(NONE)`'s transition and fades, `checkbox.container`'s padding and least size round the two, and the focus line under the label along the two transitions it states, its coming and its going, else with the fades its part states, or its focus ring, which the connector draws round the whole widget beside the box's own; from right to left (`context.direction`) mirrored, the box at the right; over egui's `Checkbox` in its `Role::Checkbox` cell; for a label written with `&` marks (`CheckBox::mnemonic`), `typography.mnemonic_underline` | no mark stated: `egui::Checkbox`'s own; nothing stated for `INDETERMINATE`: the checked box with the mixed mark; no transition or fades stated: each state at once; a `&`-label with its marks stripped, no line and no key |
| `combo_box::ComboBox` | `combo_box.field` left/right padding, margin round its frame, stroke width & outer shadows, `combo_box.arrow_area_width`, `combo_box.text_end_room` for its width by its rows (each text as Qt's `QFontMetrics::boundingRect` measures it where `typography.text_metrics` is stated, `native_theme_egui::fonts::bounding_width`, from the face's own advances, kerning and glyph boxes in 1/64 px, the outlines loaded as FreeType loads them at the window's pixels per point; by its advance where no face heads the font's family, that face does not parse, has no `glyf` outlines, has variation axes epaint does not draw at their defaults or lacks a character, where the text holds a right-to-left character, a bidi control other than U+200E and U+200F, or a letter of a script other than Latin, Greek and Cyrillic (a variable face drawn at its default instance is measured there, and a text of more than one of those scripts, or with U+200E or U+200F, item by item as Qt lays it out, K323), where the size is not a positive number of pixels, where a glyph has no metrics, or at 1 pixel per point where a glyph is one FreeType's auto-hinter does not hint as Latin; without a row seven advances of an "x"), `marks.arrow` in `combo_box.chevron(NONE)`'s size and pen and the colour `combo_box.chevron` states for the state; its open list, the editable one's too, in `Role::ComboBoxList` where the theme states `combo_box.list` or `combo_box.item`, else in `Role::ComboBox` as before 0.8.3 (`combo_box::list_role`), `combo_box.list`'s margin its room round the field (K909), the editable one's round the field a plain drop-down would have in its place where the theme states `combo_box.edit_list_as_plain` (K981), `combo_box.max_rows` rows high and with its frame no higher than `combo_box.list`'s greatest height (the lower of the two), its first row with `combo_box.first_row_padding` above and below (K982), which `combo_box::row` gives it; a row's image at `combo_box.item_icon`'s opacity, `list.item_icon`'s where unstated (K993), the rows of `show_ui` counted with `combo_box.item_icon_room` where the drop-down shows an icon itself, so a list of rows with icons is as high as `max_rows` of them only beside a `selected_image` (else as high as that many without, and it scrolls); `combo_box.list_enter_reaches_parent`; an icon before the selected text (`ComboBox::selected_image`), at a disabled row's icon's opacity while disabled, the drop-down at least as tall as `combo_box.height_for` makes a field of the taller of the line and the icon (K314); below scale 1 where `layout.popup_placement` is `GlobalRounded`, the list's frame laid `r(s × L)` device pixels on each axis, `L` the drop-down's width or its rows' natural width with the frame's margin where that is wider, and its rows' height up to `max_rows` (K408, K410); `combo_box.arrow_button` behind the chevron, its fill, line, corners, size and margin, and `combo_box.chevron_shape`; in the list `combo_box.selection_indicator`, the bar at a selected row's start, its fill, size and margin | egui's padding, arrow layout, and scope stroke width; no margin: the frame is the box; no `text_end_room`: egui's width, the padding on both sides and the arrow's box; a chevron 0.7 × 0.45 of the arrow's box; egui's list height; the Enter that chose a row is used; no box, `marks.arrow`, no bar |
| `combo_box::ComboBox::show_editable` | `input.field`'s frame as `SpinBox`'s, its corners `combo_box.edit_field`'s, else `combo_box.field`'s, `combo_box.edit_chevron`'s size, pen, colour and fades at `HOVER` and `DISABLED`, `marks.arrow`, `combo_box.edit_arrow_inset` with `arrow_area_width`, its width by its rows with `input.field`'s leading line and padding, `combo_box.edit_height` its height, `combo_box.edit_focus` its focus ring (K948), `combo_box.edit_arrow_focus` its arrow's, each round its own part (GN-92.28), the same list, `combo_box.edit_arrow_button` behind its arrow, at `HOVER`, `PRESSED` and, while the list is open, `OPEN` (W-129, GN-92.28), else `combo_box.arrow_button` | no `edit_arrow_inset`: the drop-down's column, else its arrow's width at its padding, egui's spacing before it; no `edit_chevron` size or pen: `combo_box.chevron`'s; no `edit_chevron` colour: the text's; no `edit_height`: the text field's height; no `edit_focus`: `combo_box.field`'s ring; no `edit_arrow_focus`: one ring round the whole field; no box |
| `combo_box::row` | `combo_box.item` at `HOVER` (with `PRESSED`) for the current row, `NONE` and `DISABLED` for the others, with `SELECTED` for the chosen one where the list has no one current row, and `combo_box.item_label`'s colour, the item alone (no list view's row, highlight or label: the popup's rows are no list view's, K862); a row's image at `combo_box.item_icon`'s opacity, `list.item_icon`'s where unstated (K993, K304, K224), before a text in its stated size where the application gave it none, `combo_box.item_icon_text_gap` from the text, its row `combo_box.item_icon_room` higher than its line and icon (K1282); the chosen row's mark, `marks.check` at `combo_box.item_check_placement` in the middle of the row's height, in `combo_box.item_check`'s colour, where unstated the row's text's, its size and pen where unstated `checkbox.checkmark`'s, every row with its room (a `Leading` room narrower than egui's gap after it is that gap; a colour row without `combo_box.swatch` covers it with its box) | no `combo_box.item_check_placement`: no mark; neither `combo_box.list` nor `combo_box.item` stated: `Ui::selectable_label`'s button; a property the item leaves unstated: egui's own |
| `combo_box::ComboBox::selected_color`, `color_row`, `color_text_row` | `combo_box.swatch`: the box's edges in the field and in a row, its corners, the highlight's edges, the text's place and its black or white over a colour, the rows shown; `list.highlight` at `SELECTED`, `HOVER` and `PRESSED`; `list.item_label`'s colour | no `combo_box.swatch`: a square box in the label's room and in the content's room of `combo_box::row` |
| `dialog::Dialog` | `dialog.panel` (fill, outline, corners, shadows, padding, least and greatest size), `dialog.header_padding` and `dialog.footer_padding` (both stated; each from the panel's outer edge, its line inside it, as Kirigami lays them, where `dialog.header_footer_from_outer_edge` is `Some(true)`, else from the line's inner edge; the panel's padding is then the body's alone, its lower side above the footer's upper one, and without a title or a footer at least that area's outer side there), `dialog.area_line` (under the header and above the footer while the body scrolls; where `dialog.area_line_placement` is `footer_over_more` on the last row above the footer alone, while more of the body lies below; where it is `footer_always` above the footer alone, always, in a row of its own over the footer's fill) and `dialog.area_line_shade` over the footer's, `dialog.title`, `dialog.close_button` (a tool button in `toolbar.button(NONE).margin`, its icon `toolbar.button_icon(NONE)`'s size), `dialog.window_margin`, `dialog.placement` (centred over the window, the one place the model names), `dialog.width_from_content`, `dialog.entrance`, `.entrance_distance`, `.entrance_scale`, `.entrance_transition`, `.entrance_fade_transition` and `.exit_transition`, `colors.scrim` over `dialog.scrim_transition` where stated; where `layout.overlay_dialog_placement` is `RoundedHalfUp` the panel stands on whole points, the half an odd room leaves rounded up, in the window's logical size as the window holds it, drawn there at a fractional scale (K269, K412); where `dialog.title_placement` is `RoundedHalfUp` a title beside the close button stands on whole points, the odd point above, as Kirigami's (K269); `dialog.title_close_gap` between the title's end and the close button's box, the title cut there, and `dialog.button_row_stacks` `false` keeping the buttons in one row (K833); `dialog.button_row_shares` `equal_up_to_natural`: each standard button at most an equal share of the footer's room at every width of the dialog, its own width too, its label cut there, no least width (K1070); `dialog.button_row`'s fill, from the footer's top to the panel's edge, in its lower corners; `equal`: the row in as many equal shares as it has buttons, at least the stated ones, each button as wide as its share, one that needs more as wide as that and those after it in equal shares of the rest, fewer at the trailing end, and a row stacked without room for what they need as wide as the row; `dialog.button_row_max`: more buttons stand in a column, each as wide as the row, the accepting one on top, the rejecting one last; `dialog.button_stack_gap` between the buttons of a column, `dialog.button_stack_cancel_gap` before the rejecting one of three or more; `dialog.text_align`: the title (in the line before the close button) and the body's widgets, a text's every line, at the start or centred, or the title centred where the body holds nothing, or both at the start only where the body holds a control or as many lines of text as stated | `egui::Modal`'s frame, scrim, width and centring; one padding round the whole; the header's and footer's paddings from the line's inner edge where `dialog.header_footer_from_outer_edge` is unstated; no line, no close button; a title centred down its line by egui, egui's item spacing before the close button; buttons in a row each without room for them beside each other; no `button_row_shares`: no button narrowed; there and gone at once; no ground of its own behind the buttons |
| `popover::show` | `popover.arrow` (least size, fill, outline), its fill `popover.panel`'s where unstated; `popover.entrance_scale`, the size panel and arrow grow from about the arrow's tip and go back to; the panel is the `Frame` it is given | egui's popup with no arrow |
| `dialog::buttons` | `dialog.button`: its fill, outline, corners, shadows, margin, padding (the left and the top side for both, egui's one pair), least size and transition in place of `button.body`'s, in every state; `dialog.button_order`, `dialog.button_gap` between the buttons' boxes, each frame in `button.body(NONE).margin` (K261), `dialog.button_icons` with `button.icon`'s size and colour, the button's look with `DEFAULT` for the default one, `context.direction` | the accepting button left of the rejecting one, egui's gap, no icons |
| `menu::Item`, `menu::SubMenu` | `menu.item` fill, outline and corners at rest, hovered, pressed, disabled (`OPEN` with `HOVER` while a submenu shows), `menu.item(NONE)` padding and height, `menu.item_label`, `menu.shortcut` and `menu.icon` of the state (its size and opacity; its greys by `Item::icon_disabled`), `menu.icon_text_gap`, `menu.trailing_padding_without_shortcuts` for a menu none of whose items has a shortcut (K873) and, where `menu.width_columns` is stated, for an item without one in any menu (K897), `menu.width_columns`, `menu.label_inset` and `menu.shortcut_gap` for the menu's width (K897), `menu.check_style`, `menu.check_column`, `checkbox.indicator`, `checkbox.checkmark`, `radio.indicator`, `radio.dot` and `menu.check_shape`, `marks.check` where it is unstated, with the item's state and `CHECKED`, and `menu.check` for a mark alone (its colour, where unstated the item's text's; its size and pen, where unstated `checkbox.checkmark`'s); `menu.submenu_arrow` and `menu.submenu_arrow_shape`, `marks.arrow` where it is unstated, `menu.submenu_offset` (from right to left on the menu's left, K775), `timings.menu_hover_open_ms` and `menu_hover_close_ms`; `timings.menu_linger_ms`, by the connector's plugin, after a click on an item, as a drop-down's list after one on a row of `combo_box::row` (a button of egui's own tells it by `native_theme_egui::linger_popup`); for a label written with `&` marks (`Item::mnemonic`, `SubMenu::mnemonic`), `typography.mnemonic_underline` | egui's padding, height and text colour, the menu as wide as its widest row, a hovered button's corners in the menu's style, no fill, the indicator leading the row in a room as wide as the wider of a check box and a circle, egui's own check mark and dot as in its check box and radio button, egui's triangle, its 2-point gap on the right in either direction, no wait to open, closed as soon as the pointer does not move towards it; a `&`-label with its marks stripped, no line and no key |
| `menu::BarTitle` | `menu_bar.item(OPEN)` and `menu_bar.item_label(OPEN)` while its menu shows, or while a title with no entries is lit (`BarTitle::empty`), both at `DISABLED` in a disabled bar, with `HOVER` under the pointer where the theme states `menu.interaction` `QMenu`, the label in `colors.disabled_text` where neither a colour nor an opacity of its own dims it; `menu_bar.menu_offset` for its menu's place, mirrored from right to left (K810); for a label written with `&` marks (`BarTitle::mnemonic`), `typography.mnemonic_underline` | the scope's `widgets.open`; no `menu_offset`: egui's place, under the title from its left edge; a `&`-label with its marks stripped, no line and no key |
| `menu::separator`, `menu::section` | `menu.separator` fill, height and margin, at `DISABLED` in a disabled menu; `menu.section_label` colour and size | `Ui::separator`; `Ui::weak` text, egui's own `Spacing::menu_margin` from the panel's sides where the panel's padding is less |
| `menu::ContextMenu` | `layout.popup_placement` (`GlobalRounded`), `layout.context_menu_dismissal` (`OutsidePressConsumed`); its frame from the style it is given (`ContextMenu::style`, the connector's `Role::Menu` modifier) ; opened by a key at a point (`ContextMenu::by_key`, a table's `Look::menu_key_point` for the Menu key): its top left corner at the point, from right to left too unless the pointer was last seen from 3 before to 2 after it, where it stands at the pointer's left (`native_theme_egui::context_menu_place_by_key`, K1185, K1186) | egui's `Popup::context_menu`: the pointer's place, a press handed on; a key's point: the menu's top left corner there |
| `menu::scrolled` | `menu.interaction` (`QMenu`), `menu.scroller` height and fill (else `menu.panel`'s), `menu.scroller_arrow` size, pen and colour, `menu.scroll_step_ms`, `marks.arrow`; under `GtkPopoverMenu` `menu.page_scroll`, the part of the view a page key scrolls by | no `QMenu`, no scroller height or an open ground: egui's `ScrollArea`, as high as the window, its bar beside the rows in a room of its own; no step's time: a scroller under the pointer scrolls nothing, the wheel as ever; no page's part: the page keys scroll nothing; no arrow mark: the crate's chevron; no arrow size, pen or colour: egui's `icon_width`, the widgets' pen, the text colour |
| `expander::Expander` | `expander.arrow_side`, `arrow_gap`, `content_indent`, `frame_enabled`, header padding, `marks.arrow` in the arrow's size, pen and colour, container fill, stroke colour & shadows, the header's fill at rest and in each state, its outer shadows; above a text scale of 1, the title's line box; from right to left (`context.direction`) the header mirrored, as KCollapsibleGroupBox's, the body still indented from the left; the focus line `expander.header` states under its title, coming and going as a check box's; `expander.arrow_button`, the box round the arrow, its fill, line, corners, size and margin in the header's state; `expander.arrow_shape`, the expander's own arrow; `expander.content`'s fill from the header's foot to the frame's line, and its padding round the body in place of `content_indent` | none of the four layout fields nor `content` stated: `egui::CollapsingHeader` in `Role::Expander`, its icon the theme's arrow; no `marks.arrow`: a chevron; no box; `marks.arrow` |
| `group_box::group_box`, `group_box::group_box_mnemonic` | `Surface::GroupBox`'s frame (`group_box.container`, its colours at `DISABLED` too), `group_box.title` at rest and `DISABLED`, `group_box.title_align`, `group_box.title_padding`, `group_box.title_placement` (`above`: the title on top of the frame), `context.direction`; for a title written with `&` marks (`group_box_mnemonic`), `typography.mnemonic_underline` | nothing stated: `Ui::group` with the title as a label; no `title_align`: the leading side; no `title_padding`: the first line inside the container's padding, egui's item spacing under it; a `&`-title with its marks stripped, no line and no key |
| `sidebar::Sidebar` | `sidebar.item` fill, line and corners at rest, `HOVER`, `PRESSED`, `SELECTED`, `FOCUS_VISIBLE`, `UNFOCUSED_VIEW` and `DISABLED`, its margin, padding and least height at rest; `sidebar.item_label` of the state, `sidebar.item_icon`'s size and colour, `sidebar.icon_inset`, `icon_text_gap`, `icon_room`, `item_gap`, `sidebar.section_header` (else `item_label`); `sidebar.item_focus` of the item's state with `FOCUSED` (and `FOCUS_VISIBLE` where a key gave the focus) round the current item where the application left it unselected or Ctrl+Space or a Ctrl+click (at its release on the item) deselected it (the side bar's own state, the page kept, until the next key or press chooses; a double click's second press chooses nothing), while the side bar holds the focus (kde-breeze dark: a 1 px #23262a line from past the icon, K278); the focus ring of `sidebar.item` round the current item, after a key and not after a press, and `sidebar.container`'s round the side bar, each none where the part states none; `context.direction`. The side bar's own fill and line are its panel's: show it in a `Panel` framed by `Surface::Panel`, not resizable where the line is to keep its colour under the pointer; `sidebar.selection_indicator`, the bar at a selected row's start, its fill, size and margin | nothing stated, or a length stated as no finite length: egui's selectable `Button` per row; no margin, least height or icon room: none; no padding: egui's `button_padding`; no icon size, icon gap or row gap: egui's `icon_width`, `icon_spacing`, `item_spacing`; no icon colour: its own, or the row's text colour (`SidebarItem::image_tint_follows_icon_color`); no `icon_inset`: the padding; no bar |
| `list::CheckRow` | `list.item_check` size and margin, `list.row` least height and padding, `list.highlight` fill, line, corners and margin at the row's state, a disabled row's under the pointer where the theme states `list.interaction` `QtItemView`, `list.item_label` colour, `checkbox.indicator` and `checkbox.checkmark` at the box's state, `marks.check` | no size, no leading margin or no margin before the text (kde-breeze right to left): `check_box::CheckBox` labelled by the row's text, the selection not shown; no row height: the line and egui's `button_padding`; no highlight: egui's selection and hover fills; no label colour: egui's text colour |
| `line_field::LineField` | `input.field`'s frame as `connector::input_frame` draws it, with its fades and least height; `input.text`'s line and baseline, `input.text_box_height`; where `input.interaction` is `q_line_edit`, all its text selected when Tab brings the focus in (K957) and Escape passed on (K264), where it is `gtk_entry` (GN-23) or `ns_text_field` Escape alone (F2I-1.7), and under `ns_text_field` Home and End leave the caret (F2I-1.1); where `input.caret_typing` is `solid_until_release`, the caret shown while keys come and its blink started again, shown, at each key's press and release (K806, K954, K955), in a window with the system's focus alone | egui's `TextEdit::singleline`: its caret at the end, Escape lets the focus go |
| `spin_box::SpinBox` | `input.field`'s frame as `connector::input_frame` draws it, with its fades and least height; `input.text`'s line and baseline, `input.text_box_height`; `input.step_arrow`'s size, pen, colour and fades at `HOVER`, `PRESSED` and `DISABLED`, `marks.arrow`; `input.step_buttons`, the buttons' distance from the field's edge, their width and height: under `Column` the two arrows in one column, under `Row` a minus and a plus beside each other, each on `input.step_button`'s fill and line in the same states, inside the field's line and corners, with its fades or `transition`; `timings.spin_repeat_delay_ms` and `spin_repeat_interval_ms`, `input.wheel_steps`; `context.direction` | no `step_buttons`: a column at the field's own padding, as wide as `step_arrow`, else as `combo_box.chevron`, egui's spacing before it; no `step_arrow` colour: the text's; no `marks.arrow`: a chevron; no repeat times: one step a press; no `wheel_steps`: the wheel is the page's |
| `tab::label_on_row`, `tab::least_width`, `tab::label`, `tab::drawn_box` | `tab.tab`'s margin in the tab's state, the distance of its drawn box from its place, the selected tab's over its neighbours where below zero; `tab.label`'s size and `centre_baseline` in the tab's state (`SELECTED`, `DISABLED`); `tab.tab(NONE).min_size[0]` and the scope's padding, the label's natural width (`native_theme_egui::fonts::natural_width`, K257, where `typography.text_metrics` is stated); a centred label's pen where Qt's starts where it is `qt_font_metrics` (K325) | no margin: the box fills the place; no `centre_baseline`: egui's own place; no least width: the label and the padding; no natural width (a face or text the rule does not reach): egui's laid width |
| `tab::separators`, `tab::bar_line` | `tab.separator` at the states of the two tabs beside it, its fill, size and margin; `tab.bar`'s line round the bar, side by side, open under the selected tab | nothing drawn |
| `date_picker::DatePickerButton` | `menu.panel` through `Role::Menu`, and `calendar.popup`'s fill, line, corners and padding where it states them otherwise (its shadow and its way in and out stay the menu's); `calendar.popup_date_actions`: a menu's separator and rows of dates below (K859, K978), the rows scrolled where the window has no room for them under the calendar; `calendar.title`, `calendar.cell_min_height`, `calendar.cell_extra_width`, `calendar.highlight_margin`, `calendar.holiday`, `calendar.refused_day_fill` and `refused_day_hover_fill` under a day that cannot be chosen; `calendar.year_popup`'s fill, corners and padding, `calendar.year_bevel`, `calendar.year_field_chars` and `input.text_box_height` for the year's box; `list.item_label` at rest, `SELECTED` and `DISABLED`, `list.highlight` at `HOVER` and `SELECTED`; `link.label(VISITED)` for today; over all of these `calendar.day` (fill, corners, line, a line on one edge alone too, and least size, the box then in the middle of its cell, larger where its number needs it, the columns and rows no smaller than it) and `calendar.day_label` (colour, face, size, weight, line height) of a day of the month, today or another month's day, each with the day's `SELECTED`, `HOVER`, `PRESSED` and `DISABLED`, what they leave unstated as above; `calendar.weekday_label` for the weekdays' names where no `calendar.table_placement` is stated, what it leaves unstated the day's own text's; `calendar.refused_day_strike`'s line over a day that cannot be chosen (on today and in a disabled calendar in `calendar.day_label`'s colour of the day's state); `layout.widget_gap` between the controls and between them and the days where no `calendar.table_placement` is stated; under `calendar.table_placement` `colors.window` under the days' names, `colors.view` under the days (K133, K187); `calendar.interaction` `KDatePicker` for the days' keys, the focus at the open and after a step, and the month's menu over its button (K235, K330, K925, K927, K945); `calendar.table_placement`, where the names' ground and the line under them lie on device pixels (K334, K383), the rows at `calendar.cell_min_height` at every scale, as in a `KDateComboBox`'s popup (K778); below scale 1 where `layout.popup_placement` is `GlobalRounded`, the calendar's frame laid `r(s × L)` device pixels on each axis, `L` its natural size (K408, K410); `icons.sizes.small` for the arrows' icons (K272, K812); the arrows and the month's and year's names tool buttons, `toolbar.button` and `toolbar.button_icon`'s colour of each state, the icon lightened where the theme draws it so (K272); `context.direction` | no `icons.sizes.small`: egui's `icon_width` for the arrows' icons; an icon set without the arrows' icons: egui_extras' `<<<`, `<<`, `>>` and `>>>` for the year's and the month's steps, as large as the month's name where `calendar.title` states no size; no `widget_gap`: egui's own item spacing; egui's body text, selection and hover fills, hyperlink and weak text colours; no `highlight_margin`: `list.highlight`'s margin; no `cell_min_height`: the list row's height, its least height at least, or where `list.row` states neither that nor an upper and a lower padding, egui's own `interact_size`; a side `menu.panel` states no padding of and `popover.panel` none or 0: egui's own menu margin; no `refused_day_fill`: no fill, and the text of another month's day, `list.item_label(DISABLED)`'s, dimmed by `colors.disabled_opacity` where that is the resting label's; no `year_bevel`: the theme's field in `menu.panel`; no `table_placement`: egui_extras' colours, no ground under the names or the days, the names in the label's colour, the line to the table's right edge; no `popup_date_actions`: no rows of dates; no `interaction`: no key moves the day, no focus is moved, and the month's menu at egui's place, as egui_extras' picker |

### The theme's marks on egui's own widgets

`marks::shape` draws a mark of the theme (`marks.check`, `.mixed`, `.arrow`) in
a square, turned clockwise by an angle in radians, at a pen and colour. A stock
`egui::ComboBox` takes the theme's arrow through `ComboBox::icon`, and a stock
`egui::CollapsingHeader` through `CollapsingHeader::icon` (turned by its
openness) in the same way:

```rust,no_run
use native_theme_egui_widgets::connector::{egui, ThemeAtlas};
use native_theme_egui_widgets::marks;

fn fruit(ui: &mut egui::Ui, choice: &mut usize) {
    egui::ComboBox::from_id_salt("fruit")
        .selected_text(["Apple", "Banana"][*choice])
        .icon(|ui, rect, visuals, _open| {
            let ctx = ui.ctx();
            let atlas = ThemeAtlas::from_ctx(ctx);
            let arrow = atlas.as_ref().and_then(|a| a.resolved(ctx)?.marks.arrow.clone());
            let square = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(rect.height()));
            if let Some(shape) = arrow
                .and_then(|arrow| marks::shape(ctx, square, &arrow, 0.0, visuals.fg_stroke))
            {
                ui.painter().add(shape);
            }
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(choice, 0, "Apple");
            ui.selectable_value(choice, 1, "Banana");
        });
}
```

### Rendering notes

- **Gradients, sides and corners:** a part whose theme states a linear
  gradient, a side with a line of its own or a continuous corner is drawn so,
  in the state it is in; on the way from one state to another its box is filled
  in one colour, a gradient's the one halfway along it, and so is a dialog's
  button row, which `fills_unmapped` reports (`Note::Unmapped`). A popover's
  arrow without a fill of its own goes on in its panel's gradient. A radial
  gradient is not drawn: a fill composed of it alone falls back to egui's
  default and is reported there too.
- **A dialog that grows in:** `dialog.entrance = "scale_fade"` grows the panel
  from `dialog.entrance_scale` to its size about its middle, past it where the
  curve overshoots, and shrinks it back as it leaves; where the theme states no
  scale it fades alone. Its opacity, and the scrim's, comes along
  `dialog.entrance_fade_transition` where the theme states one (macOS's, ahead
  of the growth), else along the growth's own, held at 1. The pointer finds its widgets at their final places from
  the first frame on, and the scrim keeps its size.
- **A popover that grows out of its arrow:** `popover::show` with the
  `Popover` role draws panel, arrow and content from `popover.entrance_scale`
  of their size up to it, past it where the curve overshoots, and back as the
  popover leaves, the arrow's tip where it is (macOS's from nothing); its
  widgets take the pointer at their final places from the first frame on. A
  popover that stands with no arrow (over its anchor, or moved over it by the
  window's edge) fades alone.
- **The row a text stands on:** where its text style states
  `centre_baseline` (kde-breeze), a one-line text of these widgets is moved by
  whole pixels onto the row Qt lays it on; a field's, a spin box's and an
  editable drop-down's stands in `input.text_box_height` in the field's
  middle, its line `input.text`'s. Elsewhere, and in a text lettered in a size
  other than the style's (`ThemeAtlas::text_size_cap`), nothing moves. Texts
  that are egui's own `Label` or `Link` keep egui's row: a slider's label, what
  an application puts in a dialog (its message too), a link, the cells it fills
  in a table (see
  [`native-theme-egui` Limits](../native-theme-egui/README.md#limits)).
- **A view's edges:** a table, a list, a dialog's body, a side bar, a
  drop-down's list and a menu taller than the window fade what goes on past
  their edge only where the theme states `layout.scroll_edge_fade`; egui's own
  `ScrollArea` fades it unless the theme states it does not. A drop-down given
  a `popup_style` keeps that style's.
- **Switch label typography:** the label is lettered at `switch.label(NONE)`'s
  size in the family the atlas draws that text style in
  (`ThemeAtlas::font_family`): its own face where it states another family,
  weight or slant than the body's and the atlas's font plan has one, egui's
  `Proportional` otherwise.
- **Translucent outlines:** egui ends a fill at its stroke's inner edge, so a
  translucent stroke laid inside (or across) the edge of a drop-down, a segmented control's frame and dividers, or an
  expander's frame is drawn composited over that part's fill; one laid outside
  is drawn as stated (see
  [`native-theme-egui` Limits](../native-theme-egui/README.md#limits)).
- **Shadows:** the button's body, the drop-down's field, the check box's box,
  the radio button's circle, a segment, the slider's and the
  switch's handle and the expander's header and frame draw the layers their
  part states in the state they are drawn in
  (`native_theme_egui::shadow_shape`): the outer ones under the part, a
  handle's, a check box's, a radio button's and a framed expander's inner ones
  over its fill. They follow the corners the part is drawn with, a continuous
  one on its own curve. An inner layer of the button's body, the drop-down's
  field or the expander's header is not drawn, the label lying on the fill, and
  is reported as a `Note::Unmapped`.

## Features

Forwards all `native-theme-egui` features one to one, with the same defaults
(`material-icons`, `lucide-icons`, `system-icons`, `system-fonts` on;
`svg-rasterize`, `native`, `watch`, `serde`, `toml` off), and two of its own,
off by default: `tables`, which adds `table::Table` and re-exports
`egui_extras` 0.38.0 (without its default features) as `table::egui_extras`,
and `datepicker`, which adds `date_picker::DatePickerButton` and re-exports
`jiff` 1 (without its default features). With `tables`, `serde` also saves
the column widths a table keeps as egui's persisted data, and turns on
`egui_extras`' own `serde`.

## Tables

`table::Table` (feature `tables`) is a layer over `egui_extras::TableBuilder`:
widths, resizing, scrolling and virtual rows stay egui_extras', but from right
to left, where the table resizes its columns itself. `show` opens the
`Role::List` scope, draws `list.container`'s frame round table and scroll bar
(`FOCUSED` while a widget in it has egui's focus, or as `.focused(..)` says,
`HOVER` under the pointer), the bar as `scrollbar` states it, and hands the
closure the builder and a `Look`. A press on the header or the scroll bar gives
the view the focus, unless `.focused(..)` leaves that to the application:

- `Look::row_height()` and `Look::header_height()` are the inner heights
  `TableBody::row`/`rows` and `TableBuilder::header` take, from `list.row` and
  `list.header` of a table (kde-breeze: rows of 30 with their grid line).
- `Look::title(&mut row, text, sorted)` draws a title in its own cell: the
  label by `list.header`'s padding and `list.header_align`, a hovered, pressed
  or selected section's fill, the line between it and the title before in
  `list.header_separator` of that title's state, over that title's section,
  and with `Sort` the theme's arrow as `list.ascending_arrow_up` turns it;
  where the theme states no arrow the widget draws one of its own, the
  drop-down's chevron as large as the title's text, in its colour, up for an
  ascending sort, `layout.widget_gap` from it. While
  a row is selected (every column then holds a selected cell) the titles are in
  `list.header_label(SELECTED)`'s face (kde-breeze: bold, kde-more.md K248),
  and `Look::title_width` measures a title in that face whether a row is
  selected or not. It speaks to AccessKit as a column header with its sort.
- `Look::columns(builder, columns)` adds the columns, each a `table::Column`
  (egui_extras' `Column` with the same builder methods, which the table can read
  back), in the order the theme reads them: left to right each egui_extras' own;
  right to left a resizable column's handle stands at its left edge and resizes
  it with its right edge fixed, within its range, in egui_extras' cursor and
  line, a double-click sizing it by its contents with its right edge fixed
  (K246), the table keeping its width, which goes on where the reading
  direction turns (and with the `serde` feature is saved as egui_extras saves
  its own); the line at rest is the column line alone. A row's fill, its
  highlight and the grid end at the last column's far edge, and run across
  the view where the theme states `list.rows_end_at_last_column` false, with
  egui_extras' lines above and below each row of `Rows::row`, told by where
  they lie (a row laid without it and a plain table in a cell keep egui_extras'
  own lines between them); nothing is drawn below the
  last row either way; the grid has a line at that edge where it states
  `list.grid_line_after_last_column` true, as kde-breeze does after Breeze's
  grid (K256; unstated, egui_extras' own, none). In a view that shows
  alternate rows or a grid the highlight is its row's whole box with square
  corners where the theme states `list.striped_highlight_fills_row` true.
  Where the theme states
  `list.selected_edge_fills` (kde-breeze, probe Q32), a selected row holds the
  device rows whose centre lies in it, a tie going to the upper row, and each
  device row an edge cuts that it holds takes `list.selected_edge_fill`'s
  colour for the scale, the edge and the row's share of it, else the
  highlight's fill (K747 to K752). A column without `clip` is dragged
  no narrower than its cells used less egui_extras' 8 px a frame, and at rest
  is at least as wide as they, as egui_extras sizes one from left to right. A
  table wider than its view keeps its right edge at the view's and overflows
  it at the left, as it overflows at the right from left to right; in a
  `ScrollArea` that scrolls across, which egui gives a widget no way to ask,
  say so with `Table::in_horizontal_scroll_area(true)`: the table then
  overflows at the right, where scrolling reaches every column, and the area
  is kept as far from the table's right edge as it was, starting at it, as
  Qt's view scrolls from its right edge (K246), the edge held in every pass
  while a column is resized or the view changes, as far as the area can
  scroll: scrolled to its start, the table's right edge moves in its place and
  no room opens before the table; its titles are cut there by
  their cells and the area, not by the frame. The option is taken only inside
  a `ScrollArea`, and egui keeps one scroll a pass, which another area that
  scrolls across and ends first takes (the method's documentation says
  which). A column that takes the room
  the others leave (`Column::remainder`) gives up what another takes, as
  egui_extras'. `Look::width` is the view's room in both directions.
  And `Look::each_col(&mut row, count, |row, index| ..)` lays a
  header's or a body row's cells in that order, each with its index in the
  application's order: from right to left (`context.direction`) the first column
  stands at the right, a cell's contents at its right (`TableBuilder::cell_layout`
  mirrored; an application that sets its own cell layout gives it through
  `Look::cell_layout(layout)`, which mirrors it, as egui_extras keeps the
  layout given last), a title's arrow at its section's left and the line before a title
  at its right, and columns that leave room in the view stand at its right edge,
  the header's rest at their left (kde-more.md K246).
- `Look::body(&mut body)`, once before the first row, gives `Rows`;
  `Rows::row(row, selected, |row| ..)` lays the cells and draws the row's
  fills under them: the stripe (`Table::striped`, or the style's
  `visuals.table.striped`, which the connector writes from
  `list.alternate_rows`) on the body's second, fourth and following rows, as
  Qt's views alternate, then `list.row` and `list.highlight` of the row's
  state (pressed, selected, and `UNFOCUSED_VIEW` in a view without the
  focus; where the theme states no `list.interaction` a click gives none, so
  only while another widget has the focus, in an inactive window or in a
  disabled view, `Table::focused`), the hover and the press on the whole row,
  which a click selects, or, where the theme states `list.interaction`, on the
  cell under the pointer alone, as a table's in Breeze (K275), on a selected
  row too (K478: kde-breeze's #44bfff on that cell, the row's others #3daee9);
  over them, on the current cell of the focused view, `list.item_focus`'s line
  and fill in the cell less its margin (kde-breeze dark: a 1 px #23262a line on
  an unselected row, K267).
- `Rows::disabled_row(row, |row| ..)` is a row that cannot be chosen among rows
  that can: drawn in the theme's disabled look (`DISABLED`, `HOVER` too on the
  cell under the pointer where the theme states Qt's item view, never
  selected), its cells (`DisabledRow::col`) disabled, its response reporting no
  click. The keys pass over it, and a current row disabled later stays current,
  ringed by `list.item_focus` asked with `DISABLED` too (kde-breeze: #222528
  dark, #fafcfe light, K275).

The table keeps a current item, a cell, as a row-selecting `QTableWidget`
does (K271, K273 to K277): a press on a cell makes it current; the focus with
none current makes the first enabled row's first cell current, unselected; a
press on a disabled row, a header section or the handle between two, the room
under the rows or the scroll bar keeps the current item and the selection. A
right or a middle click reports a click on a row the application does not show
selected, which it then selects alone, and none on a selected row, one of
several too, the selection kept and the row current (K300, K380; the middle
button's press as the right's, K564, on a selected row not measured). A row's click comes at the release, as
egui reads a click and a double click from one flag it sets there; KDE's table
selects the row at the press itself (K300) and sends its context menu event at
a right press (K380): `Look::chosen_by_press` tells the row a press chose
in the pass it went down in, for an application that selects there (and passes
over the row's click only where it is the pointer's,
`response.clicked_by(egui::PointerButton::Primary)`, so that a key's and an
assistive technology's click still choose; a left press without Ctrl or
Shift on a selected row, one of several too, keeps the selection and
`Look::chosen_by_release` tells the row at its release, to be selected alone,
and the second press of a double click chooses nothing, K446, K447; one with Shift
chooses at the press, as KDE's view selects the range there, K473), and
`Look::pressed_row` the row and the button, for a context menu opened at the
press, where egui's `Response::context_menu` opens at the release. Escape
leaves the view the focus, the
current item and the selection (K381), where egui would take the focus; in a
`Dialog` the key still reaches the dialog, which closes (K445).
While the view holds the focus the table takes the keys: Down and Up to the
next enabled row, PageDown and PageUp a page, as many rows as the view's height
holds whole (floor(viewport / row), from a view scrolled part of a row too,
K472),
Ctrl+Home and Ctrl+End to the first and the last row, each stopping short of a
disabled row it would reach, Home, End, Left and Right along the row as the
screen shows it, Tab and Shift+Tab along the rows past a disabled row (the
focus goes on to the next widget where the wrap would reach a disabled row;
past two or more disabled rows side by side, and at a wrap onto a disabled
last or first row alike, K291), Space and Ctrl+Space. A
row a key chooses reports a click; the application selects it as it selects a
clicked row, and turns its selection over where `Rows::clicked_with_ctrl` says
Ctrl was held, as for a Ctrl+click: with Ctrl every key reaches the cell it
reaches without it and turns that cell's row over (K277; with Page Up and Page
Down K290); Shift with another key than Tab acts as the key alone (K282);
`Rows::clicked_by_key` tells a key's click from a press for an application
that selects several rows. Rows the application inserts or removes are told
with `Table::rows_inserted` and `Table::rows_removed` in the next pass: the
current item moves with its row, and where its row is removed the next
enabled row is current and chosen in the same pass, laid or not, in a
disabled view too (`Look::chosen_by_removal`, K288), where every row after
it is disabled the nearest enabled row before it, and where no enabled row is
left the disabled row just before it, current and chosen by none (K287). Where the current row is
removed, the row made current in its place is chosen, and the view scrolls the
least that shows wholly the place that row itself held before the removal (the
first row after the removed rows, or the row before them where none follows),
none where that place is wholly in view, then as far as the rows left allow,
as KDE's views do (K275 (7), K285, K297, K298, K354). The new current row then
stands as many rows above that place as were removed before it: it can lie out
of view above, by one row for one removed above the view, by n for n, and also
where the current row lay below the view and at least as many rows were removed
before it as the view shows whole. Several changes told in one pass are not
measured. Rows the application reorders, by a sort or a move, are told with
`Table::rows_reordered`: the current item moves with its row, nothing is
chosen, and nothing scrolls (K289). Rows replaced (`Table::rows_key`) leave
none current. A press on a
row scrolls nothing; the double-click interval (`timings.double_click_ms`)
and 100 ms after it the view scrolls the least that shows the item current
then whole (K303, K348, K503); any key the view receives, a scroll of the
view or a double click in between ends that wait with no scroll, the focus
leaving and rows inserted or removed do not (K362, K363, K465; the Limits
below). A double click's second press is one of the same button on the same
row less than the interval after the first and within the theme's double-click
distance of it on each axis (`timings.double_click_distance_px`, kde-breeze's 5
points; where the theme states none, or one that is negative or not finite, less than
egui's `InputOptions::max_click_dist` as a straight line, as egui pairs clicks), with no press of another button between and the first no double click's
second itself; a left one leaves the current item where it is, where a key
moved it since the first too, a right or a middle one the wait running, and
`Look::double_clicked` tells each (K500 to K505, K537, K541, K542; probe
Q11). An application's own view pairs its presses by the same rule with
`views::Presses`. The `table` module's documentation (`Rows::row`) states each
rule and what was not measured.

`Table::selection(Selection::..)` makes the table keep its selection itself, as
a `QTableWidget` of that selection behaviour and mode: one row or several, one
column or several, or nothing; `Look::selected_rows` and
`Look::selected_columns` read it, `Look::keeps_selection` tells whether it is
kept (only where the theme states `list.interaction`; elsewhere
the application's `selected` stands), and `Table::select` sets it. A plain
move, Tab (as Right), Shift+Tab (as Left) or a click selects its line alone;
a middle press acts as a left one (probe Q77, K1259, K1261). With several
rows, Shift with a move or a click selects the range from the anchor besides
what the last Ctrl+click left (the Ctrl+clicked row itself not kept), a Ctrl
move goes without selecting and moves the anchor, Ctrl+Tab, Ctrl+Shift+Tab,
Ctrl+Shift+Home and Ctrl+Shift+End too, Ctrl+click and Ctrl+Space turn their
row over, Space adds the current row, Ctrl+A selects every enabled row
(K1172, K1173, K1258 to K1269, K1273 to K1275); a right press keeps a
selection it lands in, its row then the anchor, and with Shift or Ctrl moves
the current item alone (K1263, K1267); removing the current row makes
the row above current, its own state kept (K1262, K1278). One row at a
time, Ctrl turns the row over, a Ctrl move to another row selecting that
alone, a Ctrl press on the selected row deselecting it at its release over the
row, not at the press, Space selects the current row, and Shift is not read (K274, K277,
K282, K447, K1273, K1274). A column-selecting table is a row-selecting one with
rows and columns traded, its selected columns' cells filled and their titles
selected, a press on a title makes the column's row 0 cell current and
chooses the column with its Shift or Ctrl (K1182, K1183, K1264, K1265),
a right press selects as K1276 measured, and one column at a time a click
with Shift or Ctrl selects its column alone (K1276's set-up), a
Ctrl+click on the selected column turning it off (not measured; off at the
press, where a row's waits for its release, K447); a table that selects nothing
rings its current cell whenever it has the focus, and a press on a title makes
that column's first cell current (K1184). A press on a column's resize handle
changes nothing and gives the focus (K276, K1277, K1279). What no
measurement states leaves the selection and the anchor as they were: a click
with Shift and Ctrl together, a middle press with either; in a
column-selecting table a cell's click with Shift, a middle press and
Ctrl+Shift+Home or End; one column at a time Shift with a key or a title, Ctrl
with a title, or Up, Down and the page keys. Not measured either, and done as
stated: one column at a time a Shift+click on the selected column keeps it
selected alone, and a Ctrl+click on it deselects it at the press (a row's
waits for its release, K447); a press left to its release (a left or a middle
press on a selected row among several, a Ctrl press on the one selected row) is done at
any release over the row, which egui's click does not take past its click
distance (the theme's drag distance) nor, where the theme does not make a long
press a click, past 0.8 s: held long as a short one (K474 measured the plain
press held 1 s), moved on the row, or dragged off it and back; a release off
the row changes nothing, and so do a touch held past egui's click duration, a
press during which the user scrolled the body (a wheel, a touch's drag; not a
scroll still moving at the press, nor the table's own to its current row, but
a pointer's move of any length with a button or a touch down in the pass that
shows that scroll, which the table cannot tell from the user's; K362 measured a scroll ending the other
wait, the one for that scroll, the rest not measured), a release
after another button's release, in an earlier pass or the same one, or after a
later press no row left to its release (on a title, under the rows, off the
table, a right press on the row), a release after the pointer left the window
or a touch was cancelled, and a release after the row was removed, the rows
replaced or a pass the table was not shown in (rows inserted or reordered move
the wait with its row). The table reads a pass's presses and releases one by
one in the order they came, where egui sums a pass up and tracks a press by the
row's number: a release and the next press in one slow frame are each done, the
release choosing as K446 has it and the press making its row current and
choosing it or leaving it to its release, a fast double click's second press
told as one; the pressed row alone is drawn pressed, at its new place where rows
were inserted or reordered during the hold, and a release over it is its click
(`Response::clicked` of the row's response from `Rows::row`, not of a cell's,
whose click egui tells by the row's old number); a release off the row is a
click only where the press left nothing to its release and the release is on no
other row; a key during a hold moves the current item on and the hold does not
put it back; a line two rows share is the lower row's (not measured); a press
lands on a row only where egui would give it to the row: rows that sense a
click (`TableBuilder::sense`; egui_extras' own sense, the hover, leaves every
press to egui as before, and no press, on a disabled row, the header, the
scroll bar or under the rows, gives the view the focus, in a pass that lays no
row too, as the rows laid last sense; a table that has laid no row yet is
taken as sensing a click, egui_extras keeping its sense to itself) and no
widget laid in
the row's cells that senses a click or a drag under it, a text edit or a
button in a cell keeping its press, click and focus, egui's own label too
where its text is selectable (`Style::interaction.selectable_labels`, egui's
default); a release is over the held row anywhere in its room, on a widget of
its cells too, as egui gives the release to the widget pressed; of several
clicks in one slow frame whose presses landed on the table's rows, as the
pass before laid them (egui's hit test reads the pass before), the row of the
last alone reports a click, as egui gives a pass's click to one widget, the
last released on, and reads its buttons from the whole pass
(`Response::clicked_by`), and a click pressed elsewhere (a widget beside the
table or in a cell, a disabled row, the scroll bar, under the rows) takes
nothing from the row's: a right click on a row not selected, the last on the
rows, keeps its menu, an earlier one's is lost, and a
right click on a selected row after a click that chose another row, or two
Ctrl clicks on two rows, leave the application and the table apart (not
measured), where a table that keeps its selection (`Table::selection`)
chooses every click in its order; a long touch on the held row is a right
click (`Response::long_touched`), where rows changed during the hold too, but
lost where no row holds the number the touch went down on any more; egui's
focus goes to the row of the pass's last step, across the tables of a
viewport too; the presses a double click pairs move with their rows
and are forgotten where the rows are replaced or the table was not shown; one
row at a time a right press with Shift or Ctrl
keeps the selection and moves the current item alone, as with several rows
(K1263 ran views selecting several); Ctrl+Shift with an arrow or a page key
acts as Ctrl with it (with several lines the selection kept, the anchor moved);
Shift+Space and Ctrl+Shift+Space act as Space and Ctrl+Space (K282 ran the
arrows); `Table::select` puts the anchor at the lowest line it selects, none
where it selects none (a clear from code), a range then running from the
current item, else from the item at the view's top left corner (K1266); with several columns a plain left press on a selected column
selects it alone at the press (K446's wait for the release ran rows); and
removing the current row of a table that selects columns or nothing makes the
next row current by K275's rule, the selection untouched. While a menu or another popup is open
over a table, a list or a side bar no key reaches the view: the menu has them
(K643), and once it is closed the view has the focus and its keys again, with no
click between; under a `QMenu` it is drawn with the focus all along (K1300). Ctrl+A is
the key in A's place on a Latin key map as egui reads it; on another script's
key map (K1271, not measured) egui's own reading stands. The table's
documentation (`Table::selection`) states each rule.

`list::List` (feature `tables`) is a list view: a `Table` of one column and no
titles, every part asked as a plain list's, not a table's (kde-breeze: rows of
24, no grid, an inset rounded highlight; K472, K75, K308), what a row holds
centred across it, and answered as a `QListWidget` answers it, with the same
selection modes (rows, one or several, or nothing). Tab and Shift+Tab pass the
focus on, as a `QListWidget` takes no Tab, and Ctrl+Tab and Ctrl+Shift+Tab do
nothing (K293) (under GTK's model Tab and Shift+Tab go through the rows, see
[Limits](#limits)); Home, End, PageDown and PageUp go to the first row, the last
and a page away (the rows in view less one), nothing where that row is disabled
(K271, K275, K277); the Menu key asks for the menu at the current row's centre
(K300, K1218).

In a disabled `Ui` every part is asked with `DISABLED`, the grid's lines drawn
in `list.grid_color_disabled`; a title no rule for `DISABLED` colours and no
opacity dims is lettered in `colors.disabled_text`
(`native_theme_egui::disabled_label`), as a side bar's texts and an expander's
title and a segmented control's labels are. A chosen part keeps its selected
label where the disabled text could hardly be read on its fill (as on the macOS
presets' accent fills). Beside a label in the disabled text an expander's and
a sort arrow that no rule for `DISABLED` colours have the label's colour. Where
the theme dims by an opacity (`colors.disabled_opacity` under 1: adwaita,
ios-13), a label, or an icon or an arrow in one colour, on an opaque fill that
is dimmed with it (a primary button, a selected row, a side bar's chosen item, a
tab laid through `tab::label_on_row`, a table's title) fades with that fill as
one over what lies under it, as GNOME fades the finished widget; on no fill or a
translucent one it takes egui's fade.

Where the columns end before the view (`TableBuilder::auto_shrink(false)`), the
header goes on to the view's edge in `list.header_rest`, after the last title's
own separator; in the header's own look where the theme states none. An
inner layer of `list.header` lies over the whole header, its rest too, inside
the line under it: macOS 27's second row above that line in the dark theme
under Increase Contrast.

A stock egui_extras table counts its header as row 0 and so stripes the first
body row; `TableRow::index` restarts with each `rows` call, so a body filled by
`rows` after single `row`s restarts the stripes. The resize lines take
`splitter.handle`'s colours. Where the theme states the line between two titles
(`list.header_separator`), the titles draw it, and neither the column lines nor
the resize lines enter the header; elsewhere egui_extras' lines cross it. `Look::header_overrun` says how much taller than stated a header is
drawn whose stated height is less than the cell margin above and below and its
line (egui_extras lays one margin round every cell). The frame's top right
corner is square while the vertical scroll bar stands beside the header. A
header cell an application fills without
`title` keeps those colours for a widget under the pointer. A row speaks to
AccessKit on its first cell's node, the only one egui_extras lets it reach.
The frame's four corners are filled outside their arcs with the backdrop
(`Table::backdrop`, else the calling `Ui`'s background), the outer shadow
layers `list.container` states are drawn again in each corner's square, and
the frame's line is drawn once over them, so a row fill scrolled to the edge
does not stick out. The row fills are laid once the table is drawn and cut to
the frame's inside, so a table built with `TableBuilder::edge_margin(false)`
keeps them inside the line too. A title's section fill lies over
egui_extras' `header_fill`; the title meeting the frame's top right corner is
the one whose cell reaches the header's right edge as the last pass laid it.
Where the theme states no arrow size, the arrow is egui's
`Spacing::icon_width` square. Without an atlas, `Table::striped` is passed to
egui_extras' own `TableBuilder::striped`.

## Limits

- **No tree:** neither this crate nor egui has a tree view, so `theme.tree`, the
  look of one's levels, arrows and lines, is drawn by none; an application that
  lays its own reads it from the resolved theme.
- Existing calls to built-in `egui` widgets are unchanged; opt in per call site
  with `ui.add(..)`.
- Qt's pixel rules apply only where the theme states them: the sharp corner of
  a mark whose lines are not `round` is cut at twice the pen
  (`layout.raster_rule` `qt_raster`, K36, K42), else mitred as epaint mitres
  it; a table header's lines are Qt's aliased,
  clipped lines only where `list.header_line_placement` is `aliased_clipped`
  (K721: at 1 and above on the device pixels whose middle lies in
  (s (c − 1/2), s (c + 1/2)]), else laid as egui lays a rectangle, and over a
  section showing a fill of its own Qt's 8-bit composite of the line on it
  only under `qt_raster` (K152); an over-long corner of a box the
  crate paints is cut per axis on Qt's `drawRoundedRect` path only under
  `qt_raster`, else to half the shorter side as epaint cuts it. kde-breeze
  alone states them.
- The following of Qt's interaction models apply only where the theme states
  them (the models of GTK, AppKit and WinUI have the entries after this one): the table's current item, its keys and Qt's pairing
  of presses (`list.interaction` `qt_item_view`, K267, K537), the side bar's
  page-list keys (`sidebar.interaction` `k_page_view`, K278, K360), `QMenu`'s
  keys, one highlighted row, letters in an open menu and the bar's Left and
  Right (`menu.interaction` `q_menu`, K555 to K578, K629 to K636, K642), and
  `QComboBox`'s keys and one current row (`combo_box.interaction`
  `q_combo_box`, K185, K132), the bar's focus given back after a menu
  (`menu.interaction`, K568), and the number field's keys and its check of
  typed text, Ctrl's ten steps, an arrow's focus and a step's selection
  (`input.interaction` `q_line_edit`, K243), and from right to left a table
  starting at its right edge (`list.interaction`, K246). Where a theme states
  none, the table and the side bar are press-only: a left press chooses a row, egui's own double click
  is reported, no key is bound and a press takes no focus; the menus and the
  drop-downs keep egui's own keys, and the editable drop-down opens by a press
  on its arrow. An application opts in under any preset by stating the datum in
  a theme file or a patch (`[widgets.list] interaction = "qt_item_view"`).
- The crate has no calendar that stands on a page, and neither has egui_extras:
  its picker opens in a popup, as this crate's does. `calendar.container`, such
  a calendar's box, is therefore drawn by none.
- `combo_box.item_check` is drawn by this crate's rows (`combo_box::row` and a
  drop-down that knows its rows), not in a list an application fills with
  `egui::Ui::selectable_label`, which draws no mark.
- `dialog.text_align` aligns all a dialog's body holds: egui lays the body by
  one layout and does not tell a text from another widget in it. An application
  that wants a field or a check box at the start lays it in a layout of its own.
  For the same reason `StartWithBody` takes whatever the body holds for a body
  text: a title over an application's own control alone stands at the start,
  where macOS centres it. `StartWithContent` reads what the body painted: what is
  neither a text nor a picture counts as a control, and the lines are those of
  every text in the body.
- egui lays the open list of a plain drop-down at least as wide as the
  drop-down: where `combo_box.list`'s side margins make it narrower, the list
  is as wide as the drop-down and begins at its side. The editable one's list
  takes them.
- A number field under `win_ui_text_box`: `SpinBox::optional`'s, whose value may be none, has
  none once its emptied text is read, and then no step steps it, as WinUI's (windows.md E64);
  `SpinBox::new`'s is always a number, so an emptied one goes back to it. A press on an arrow,
  with any button, leaves the focus where it is (E148). Not read: Shift
  with the keys steps as without, and a text that holds a group separator is no number, unless
  the application parses it (`SpinBox::parse`). Under `gtk_entry` a typed number ends at a group
  separator and at a blank, as GTK's own does, which knows no thousands: "1,234", "1,5" and
  "1 234" are 1; a comma that is the application's decimal separator counts as one, and a point
  always does (GN-93.7). Not measured there, and chosen here: the page keys do not grow while
  held, of a point and a comma in one text the longest beginning that is a number counts, and a
  step rounds the value to the decimals shown, where typing rounds its text alone. Under
  `ns_text_field` the keys, the arrows and the wheel are egui's.
- A list and a table under GTK's and AppKit's models (`list.interaction`
  `gtk_list_box`, GN-29, and `ns_table_view`, F2I-3)
  have one current row. GTK's: Down, Up, Home, End, Page Down and Page Up (the
  whole rows in view less one) select the row they go to, Ctrl moves the focus
  alone, Left and Right do nothing, the left button chooses at its release, the
  right and the middle one do nothing, and a row shown in part is then shown whole
  at once (GN-83.22). A `List` of one selectable row is a `GtkListBox`: Space and
  Enter select the focused row and activate it, as a click does, Ctrl+Space turns
  it over, Tab and Shift+Tab go through the rows, each selected, and leave off the
  last and the first, and the focus comes with the click's release (GN-89.1 to
  GN-89.9). A `List` of several and a `Table` are a `GtkListView` and a
  `GtkColumnView`: a click selects its row alone, Ctrl turns it over, Shift takes
  the range from the anchor, Ctrl+Shift adds it, the keys likewise, Space turns the
  focused row over where several may be selected, Ctrl+A selects all and
  Ctrl+Shift+A none, Enter activates and leaves the selection, Tab moves the focus
  alone, and the press gives the focus. `ListOutput::activated` and
  `Look::activated` name the row activated. Not as GTK's: a disabled row is passed
  over and never selected, where GTK selects it while the focus stays (GN-89.10); a
  press held longer than the double-click time selects at its release, where a
  `GtkListBox` forgets it (GN-89.9), since the theme model holds no such time; Down
  after Ctrl+Down goes on, where a `GtkListView` first selects the focused row
  (GN-89.2). There is no tree widget here. AppKit's: Down and Up select, End shows the last row and
  leaves the selection, typed letters select the first row that begins with them
  (`List::row_text`, `Table::row_text`), Command and Shift with a click add a row
  and the range where several may be selected, and a row shown in part is shown
  whole after the time the theme states (MAC-48.1). Not measured, and chosen here: both
  pass over a disabled row, stay at the ends, go to the first row from none and
  leave the view by Tab (F2F-1.1 for AppKit's); a word typed ends at a letter no row
  goes on with, which begins a new one, at any other key, at a press and as the focus
  leaves the view, and by no time: only letters 200 ms apart were measured
  (F2I-3.3). AppKit's chooses at the press, as macOS 15 and 26 do, unless
  `list.selects_at_press` (below) says otherwise. Every other key is egui's own. Columns are not selected under them.
- A list and a table under WinUI's model (`list.interaction` `win_ui_list_view`,
  windows.md E35 to E44): the same keys select and Ctrl moves the focus alone, a
  page ends at the last or the first row wholly shown, and a page on from there;
  at an end the key goes on. Enter and Space select the focused row, Ctrl+Space and
  a Ctrl+click turn it over, the click acts at the release, the right button gives
  its row the focus, and Shift+F10 and the Menu key's release ask for the row's menu
  (`ListOutput::menu_key_point`). Where several may be selected
  (`Selection::Rows`, WinUI's Extended): Shift the range from the anchor, the rest
  kept with Ctrl, and Ctrl+A every row or none; where one is selected at a time Shift
  changes nothing (E109). With no row selected Tab goes to the row that had the focus
  last, else to the first (E107). The row that takes the focus is scrolled into view
  (E35). Chosen here: a held Ctrl+Space turns the row over
  once. WinUI's Multiple is no mode of `Selection`.
- While a menu or a list is open over them, a list, a table and a side bar under the
  models of GTK, AppKit and WinUI take no key (GN-27, GN-84.8).
- A side bar under them (`sidebar.interaction` `gtk_list_box`, an `AdwSidebar`'s
  keys, GN-83.19, and `ns_outline_view`, F2I-3) is as the list but for these:
  under GTK's Space, Ctrl+Space and Enter select the focused item and activate it,
  as a click does, a moving key at an end gives the focus to the control after the
  side bar or before it, Tab leaves it, and the right button, and the Menu key and
  Shift+F10 for the selected item, ask for the item's menu (GN-89.13, GN-89.14);
  under AppKit's the press that chooses gives the side bar the focus, where no
  field states it (not measured), as a list's. Under WinUI's
  (`win_ui_navigation_view`, E45 to E49) Up, Down, Home and End move the focus
  alone and stay at the ends, Enter and Space show the focused item's page, not
  again while held, and the click acts at its release; with none selected Tab goes
  to the first item and Shift+Tab to the last (E108). Its items are one group
  without parents, so what WinUI does with a footer and with children has no case.
- A drop-down under them (`combo_box.interaction`): under `ns_pop_up_button` the
  press opens the list (MENUS-5.1), and Space, Down and Option+Down do on the
  closed one, an editable one's list Down alone (F2I-5); the open list has one
  current row, the chosen one as it opens, and a menu's keys (F2I-11): Down stops
  at the last row and a letter goes to the first that begins with it. Not
  measured, and chosen here: Up goes back and stops at the first row, Enter and
  Space choose the row, and in an editable one what is typed is the field's.
- Under `gtk_drop_down` (GN-28, GN-86) Space, Enter and the button's release open
  the closed drop-down, and Up and Down move the focus to the widget beside it. In
  the open list of `show_index` the focus starts on the first row, whichever is
  chosen, and the keys move a mark, drawn as the chosen row: an arrow marks the
  focused row before it moves, Up and Down then go on without wrap, Home, End, Page
  Up, Page Down and Space mark too, and so does the row the pointer comes to. Enter
  alone chooses the marked row; Tab walks the focus round the rows; a letter does
  nothing; Escape closes the list, which keeps its mark for the next time. Of an
  editable one (GN-92.22 to GN-92.35) the press takes the focus to the arrow and the
  release on it opens the list, as Space and Enter do there and Alt+Down there and in
  the text; the focus starts on the first enabled row, goes past disabled ones and
  stops at the ends, and the row with the focus alone is marked. A row is taken at the
  press; a press of the left button or of a finger beside the list closes it and
  reaches nothing else, another button's closes it and goes on; as the list closes the
  focus goes to the field, all of its text selected. Closed, Up and Down take the
  enabled word before and after and do nothing at the ends, Page Up and Page Down take
  the first and the last, as Home and End do on the arrow, and F4 does nothing. A text
  typed is no row's, one that equals a row's or an empty one neither: Down takes the
  first word, Up the last; a text the application sets is the row's it equals. Not
  measured: Page Up as Page Down mirrored, a list with a search field, and of an
  editable one another button's press beside the open list.
- Under `win_ui_combo_box` (windows.md E56 to E61, E103 to E106) Down, Up, Home,
  End, a typed word (letters within a second) and a notch of the wheel choose on the
  focused, closed drop-down at once; Enter, Space, F4, Alt+Down, Alt+Up and the
  button's release open the list. There the focus starts on the chosen row and Up,
  Down, Home, End and the page keys move it alone, Enter and Space choose, F4,
  Alt+Up, Alt+Down and Tab close and choose none, a letter chooses at once, and
  Escape brings back the row the list opened with. An editable one opens by Down, Up
  and F4 and by its arrow's release, which takes the focus to the field, all of
  its text selected (W-127), completes what is typed with the first row that begins so, and in its open
  list the keys write the row into the text, which F4, Tab and Enter keep; Escape
  brings back the field's value, not what was typed and not taken before the list
  opened, and an empty text is not taken, the value coming back (E121). Ctrl with Enter or Space on the chosen row clears the choice of a
  drop-down that may have none (`ComboBox::show_index_optional`, E59). An undo, a
  paste and a deletion complete nothing, a letter completes the text wherever the
  cursor is, with a disabled row's too (E123), and a text taken that is no row's
  leaves no row chosen. The case, the accents and the width of letters and katakana against
  hiragana are not counted, `ø` is `o`, `ł` is `l` and `ß` is `ss`, and a text with more letters than
  a row finds it not, as in WinUI (E57, E149). Not as there: where the user's language has such a
  letter as one of its own, as Hungarian `ö`, WinUI tells it from the plain one, and this does not.
  Chosen here: a page is the rows whole in view, and Home and End in an editable one's open list are
  the text's.
- An open list under these three has the keyboard alone, as a menu has (below), and
  the Escape that closes it closes nothing round it (GN-86.4); under WinUI's it does
  nothing more until it is released, its repeats included (E120). Where the rows are
  the application's (`show_ui`), the arrows, Enter and Space among them are egui's.
- A menu under them (`menu.interaction` `gtk_popover_menu`, GN-27, and `ns_menu`,
  F2I-11 and MENUS-4.7) has one highlighted row the pointer and the keys share,
  Right opens a submenu, where egui's focus alone does, and Left closes it. GTK's
  opens at its first row, and the pointer alone opens a submenu of it only where the
  theme states `timings.menu_hover_open_ms` (GN-84.7). Its Down, Up, Tab and
  Shift+Tab go round, Ctrl+Down and Ctrl+Up too, Shift+Down and Shift+Up do nothing,
  Enter and Space run a row or open its submenu at their press, once while held, Escape
  closes every level, and any of the three buttons runs the row it was pressed on at its release.
  Home, End and the page keys leave the current row, and scroll a menu whose rows are
  laid in `menu::scrolled`. The highlight goes as the pointer leaves the rows or comes
  to a disabled one, and the keys go on from the row it was on (GN-89.15 to GN-89.21).
  A press on the button of an open menu closes it; this crate sees that only of a
  popup that has egui's own id, the button's `id.with("popup")`. In its bar a title
  opens at the press and a second press closes it, F10 gives the first title the focus,
  on a focused title Down, Up, Enter and Space open its menu and Left and Right go
  round the titles, and in an open menu Left and Right on a plain row open the menu
  beside it (GN-89.22 to GN-89.24). Not as GTK's: Left in a submenu closes that one
  level, Tab on a focused title goes to the next title, a press on a title let go on a
  row does not run it, and a press outside closes the menu at its release. AppKit's opens at none, Down
  stays on the last row and a letter goes to the first row that begins with it.
  Under WinUI's
  (`win_ui_menu_flyout`, windows.md E50 to E55) the pointer's highlight and the
  keys' focus are apart: a menu, a submenu too, opens with the focus on its first
  row, Down and Up go round, Enter and Space run a row at their release, which
  another key pressed between calls off, and Escape closes one level; a bar's title
  opens at the press, Left and Right go round the focused titles and Down opens
  one, and in an open menu they open the next title's, but not on a submenu's row;
  a title without rows has the focus as any other and opens nothing (E116). A submenu
  the pointer opens has the focus too, and the row that opened it gets it back as it
  closes (E126).
- However such a menu closes, by a row, a press outside or Escape, the focus goes
  back to the widget that had it before the click or the key that opened it, and
  where none had it, to the title or the button that opened it, but for AppKit's,
  which takes no focus, and GTK's of a bar, whose title has it each time (GN-89.24); what a context menu is of does not get it. A widget the row or the press gave the focus to keeps it, but one laid after an
  `egui::Popup::menu` of the application's, from which egui takes it at the click. In
  a window without a `menu::BarTitle` or a `menu::ContextMenu` the first menu a click
  opens finds the focus taken by egui already, and gives it to its button, or to what
  egui's own `Response::context_menu` is of, which has the same popup id.
- An open menu under these three has the keyboard alone (GN-27, GN-84.8): a key
  its model does not read does nothing, and only Ctrl or Cmd with a letter goes on
  to the application; a text field in the menu has every key. A text field behind the
  menu keeps the focus it has, for the rows that act on it: Down then goes to the
  first row and Up to the last. Not measured, and chosen here: AppKit's Up stays on the first
  row; Enter and Space on a row run it and close every menu.
- While a menu of this crate's rows is open under `q_menu`, neither the application nor
  the widget behind it, a text field too, gets a key, the arrows, Return and Escape
  included (K1300), nor what an input method types. The widget has the focus again once
  the menu is closed; egui draws a text field without its caret and its selection while
  a row has it, and the field's `Response::lost_focus` is true at the first key that
  reaches a row: an edit ended there ends with the menu still open, and `SpinBox` takes
  or drops what is typed as at any other loss of the focus. A widget of the
  application's own in such a menu is clicked by Return, and only one that takes a
  drag, a field or a slider, reads the other keys. A menu the application holds open
  itself (`egui::Popup::open_bool`) keeps egui's keys.
- Under `q_menu` a menu of egui's own buttons (`egui::Popup::menu`,
  `Response::context_menu`) over a focused table, list or side bar has a `QMenu`'s
  arrows, Home, End, page keys, Return and Escape, in a `menu::BarTitle` Left and Right
  to the next title's menu too, and no key reaches the view behind it or the
  application (K1300). Its buttons mark no letter, so none does anything in it (K580);
  Return runs a button, and the menu closes only where the application closes it
  (`Ui::close`); an arrow that comes to a submenu's button opens the submenu, as
  egui's; Escape closes a submenu alone, but every menu where the pointer rests on the
  submenu's button, at which egui would open it again; a menu with a text field or a
  slider of egui's keeps egui's own keys.
  Letters need rows of `menu::Item` and `menu::SubMenu`. Over anything else that has the
  focus, a text field too, such a menu has egui's keys, and the application hears the
  others: egui tells a menu from no other popup, and one under a field may complete what
  is typed in it.
- For the same reason a bare `egui::Popup` with buttons, open over a focused table, list
  or side bar under `q_menu`, counts as such a menu, whatever it is. `popover::show`,
  the calendar and the lists of the drop-downs do not: their buttons have egui's keys,
  and the application hears its own.
- Tab does nothing in a menu open under `q_menu` (not measured, and chosen here).
- `list.takes_focus_at_press` says whether a press on a row gives the list or the
  table the focus, where the theme states no Qt view: `true`, it does; `false`,
  the widget that has the focus keeps it, which egui takes from it at the click
  for the one pass the table or the widget needs to give it back, so that its
  `Response::lost_focus` may tell of it; unstated, it does under GTK's and
  AppKit's models and not without one.
- `list.selects_at_press` and `sidebar.selects_at_press` say whether the left button
  chooses at its press under the models of GTK, AppKit and WinUI, before the model
  does: `false` (macOS 27, MAC-57.22) draws the held row as at rest and chooses it
  at the release over it. Under Qt's models they are not read, and no preset with one
  states them.
- Where the theme states `button.interaction` `gtk_button`, Space and Enter act at
  their press, once while held, on a button, a check box, a radio button, a switch and
  a segmented control, and the pointer at its release over the control it was pressed
  on, wherever it went between, its press giving the focus to all but the switch; in a
  list of several rows and a table the pressed row is selected at the release wherever
  that is (GN-89.9); a touch, and a press that moves a window, keep egui's own click.
  Right, Down, Left and Up on a radio button of a
  `RadioButton::group` go to the one beside it and choose it, and in a segmented
  control Left and Right move the focus alone (GN-89.25, GN-89.26). Not measured, and
  chosen here: at a group's ends the focus stays, and from right to left Right goes to
  the one before. A switch is not dragged here, where GTK's is: a press that went to
  its side changes nothing.
- Where it states `win_ui_button`, Space acts at its release, and Enter on a button, a
  segment and an expander's header, each drawn pressed while held but the switch; another
  key between drops it (windows.md E144). egui does not tell the keypad's minus from the
  other one (egui-winit 0.38.1, `key_from_key_code`), so either unchecks a focused check
  box; its plus it tells, and that one alone checks. Right and Left in a group of radio buttons
  go to the nearest button that lies there beside the focused one, in its height. Not read, and
  chosen here: that only one in its height counts, and that a group with none chosen has its Tab
  stop at the first. Radio buttons outside any
  `RadioButton::group` have egui's own arrows, which move the focus to the nearest widget that
  way, of whatever kind, and choose nothing: WinUI's go round among the buttons of one parent or
  `GroupName`, which egui does not know. The focus a press gives
  shows a ring where the theme states one for any focus, and none where it states one for
  the keyboard's, as windows-11 does.
- Where it states `ns_button`, which key works a focused control, and whether at its press or
  its release, was not measured: egui's keys act there. A press gives the control no focus
  (F2F-2.1), and as with egui's own widgets its click takes the focus from a field beside it.
- Where the theme states `button.takes_tab` `false` (macOS without its full keyboard access,
  F2F-1.1) Tab goes past this crate's buttons, check boxes, radio buttons, switches, segments,
  expander headers, sliders and drop-downs; with no focus they take no key, and one the
  application gives them they keep, until Tab takes it on. egui's own widgets, which the application adds, take it still, and so does an expander where the theme states
  none of `expander.arrow_side`, `arrow_gap`, `content_indent`, `frame_enabled` and a box
  round its arrow.
- A slider under `ns_slider` has egui's own Left, Up and Down, Home and End, press on its
  groove, Right with a modifier other than Option, the page keys with any, and every key from
  right to left and of an upright one, none of which was measured. One under `gtk_scale` lacks the slower drag of a
  knob held still for over a second, of which GN-93.3 measured no rule, and a touchpad's scrolling over it goes to
  the view round it; an upright one has its least value at the bottom, as every slider of this
  crate, where GTK's has it at the top.
- A button's Space and Escape (K177, K178) are Qt's only where the theme
  states `button.interaction` `q_abstract_button`; a dialog's Enter,
  Ctrl+Enter and Shift+Enter and its first stop only where it states
  `dialog.interaction` `q_dialog`, while under `kirigami_dialog` (kde-breeze)
  Enter presses no button and the dialog itself has the focus at the open
  (K234, K377), Tab goes to the footer, the close button and the body in turn
  and the arrows step the footer's current button (K943, K958, K964); a text
  field that keeps Tab for itself (`egui::TextEdit::lock_focus`) keeps it
  there, a field of many lines typing a tab, as Kirigami's `TextArea`, and
  Shift+Tab leaves it (K943), while a field of many lines without
  `lock_focus` gives Tab up to the dialog, as egui's own field does (egui
  tells no other widget whether a field has many lines, so give
  `lock_focus(true)` to a dialog's field of many lines); under `q_dialog`
  the arrows on a push button follow the Tab order, and in a text field
  they stay the field's (K959); push buttons are known only as
  this crate's `Button`s; the radio dot grows in only where `radio.dot_reveal` is
  `breeze_grow` (K179). Elsewhere each is egui's own.
- The date picker's keys and focus (K235, K330) and its month menu's place over
  the button (K927, K945) are KDE's only where the theme states
  `calendar.interaction` `KDatePicker`; the weight of its days' names (K242), its
  six week rows and its groups' gap only where the theme states
  `calendar.table_placement`. Elsewhere each is as egui_extras' picker has it.
- Third-party egui widget crates are unaffected.
- Every widget lays itself out in its role's scope, which egui does not wrap: in a
  wrapping row (`Ui::horizontal_wrapped`, or a right-to-left layout with
  `main_wrap`) a widget starts the next line by the width it took in the pass
  before, so in its very first pass it may run past the row's end. In a layout
  that wraps into columns (top-down or bottom-up with `main_wrap`) the widgets do
  not wrap: each stays in the column it is added to.
- Bare `links::link` has no visited colour (`egui::Link` carries no URL), and
  egui always underlines links on hover or focus. `links::link` and
  `links::hyperlink` are Tab stops, as K989's `UrlButton`; a link in running
  text, which a Kirigami dialog keeps out of the Tab order (K990), is
  `links::text_link`, laid as one widget among the text's labels (egui lays
  no link inside a label's own text).
- The caret of an `egui::TextEdit` the application adds itself outside the
  connector's scopes is egui's own under a held key: egui 0.38 restarts the
  blink at each press that edits or moves the cursor alone. In a
  `native_scope(Role::Input, ..)` it answers the keys as the theme states it
  (`input.caret_typing`; `text_area.caret_typing` for a field framed by
  `text_area_frame`; K806, K954, K955), as `line_field::LineField`'s and
  `spin_box::SpinBox`'s do.
- egui has one key, `Key::Enter`, for Return and the keypad's Enter, so in a
  dialog under `DialogInteraction::QDialog` the keypad's Enter goes by Return's
  rule: from a control that is no field Shift+ and Alt+keypad Enter press
  nothing, where KDE's dialog presses the default button (K1062).
- Mnemonics are opt-in and the application's: `menu::BarTitle::mnemonic`,
  `menu::Item::mnemonic`, `menu::SubMenu::mnemonic`, `button::Button::mnemonic`,
  `check_box::CheckBox::mnemonic`, `radio_button::RadioButton::mnemonic` and
  `group_box::group_box_mnemonic` read `&x` in a label
  as Qt does (`&&` a literal `&`), and no letter is chosen by itself, as
  KDE's application framework chooses them (`KAcceleratorManager`); a label
  given to `new` shows its `&` as written. Where the theme states a mode
  (`typography.mnemonic_underline`, kde-breeze), Alt and a title's letter opens
  its menu with its first entry active and, where the theme states `QMenu`'s
  model too (`menu.interaction` `q_menu`, kde-breeze), a letter in an open
  menu triggers, steps through or opens a submenu as `QMenuBar` and `QMenu` do (core's
  `native_theme::fonts` rules, K580, K590 to K646); the marked character is
  underlined as Breeze's Qt draws it while the mode shows the line, the label
  then shaped in pieces split at its mark (K637, K639), from
  `typography.mnemonic_delay_ms` after Alt goes down where the theme states it
  (the keys do not wait); under the mode `off` no label has a line or a key.
  Where the theme
  states `typography.mnemonic_line` `qt_band` (kde-breeze), the line's band is
  core's `fonts::qt_mnemonic_line` for the label's face and size (K667 to
  K673), antialiased under a title and solid under an entry; Qt's baseline
  is taken 0.0469 past the glyphs' row, Noto Sans 10's (K639), under every
  face, and no line is drawn where the core refuses the face (K674); where
  it states none, the line is egui's own underline of one point.
  Alt and a labelled control's letter clicks a push button, the focus where
  it was (K616), toggles and focuses a check box (K617), checks and focuses a
  radio button (K618), and a group box's title's letter gives the focus to the
  first visible widget inside that takes one, or to nothing where that one is
  disabled (K619, K657; a group box that can be checked is not built); controls and
  titles sharing a letter take it in turn, the controls first in the order they
  are laid, a button, a check box and a radio button only focused, a group box as
  alone (K621, K622, K650); a disabled control or one not laid takes no letter (K623, K624). One
  answer a pass for the whole window, by core's `fonts::mnemonic_in_window`,
  over the controls laid with mnemonics in the pass before, worked out before
  the pass begins: a key it takes reaches no widget, a focused text field
  included (K616), and a key it does not take is left in the input (K626).
  A push button's label is centred
  on the width its pieces are drawn in while the line shows (K707), its line
  cut 2 points inside the button's rect (K708); a check box's or a radio
  button's label keeps its start, its glyphs cut with its line where the mark
  kerns (K709). egui keeps
  no list of an application's shortcuts: a window's own Alt and letter
  shortcuts join the window's ties only where the application hands them in each
  pass (`menu::alt_shortcuts`) and reads what the window did with a press
  (`menu::alt_shortcut_press`: activated, or told the key is ambiguous on its
  turn, K691, K696 to K700); a press the window does not take is left in the input
  for the application's own test.
- The arrow `popover::show` draws casts no shadow, and the panel's shadow and
  line do not follow it: epaint's `Shadow` and a `Frame`'s line are a rounded
  rectangle's. A popup laid over its anchor or at a corner of it has no arrow.
- `table::Table` mirrors itself from right to left only where the application
  gives its columns through `Look::columns` and lays each row's cells by
  `Look::each_col` (`DisabledRow::each_col`), and gives a cell layout of its own
  through `Look::cell_layout`: egui_extras 0.38's `StripLayout` lays the cells
  from the left in the order they are added, and its builder cannot be asked the
  cell layout it was given. The builder cannot be asked whether it is resizable,
  whether its body scrolls, its salt, or reset either: `Table::resizable`,
  `Table::vscroll`, `Table::id_salt` and `Look::reset` take their place, and a
  table's resizable columns are resizable from right to left where either says
  so. Where the application gives `TableBuilder::vscroll` alone, the table tells
  from the first pass egui_extras shares the room left over in whether it sets
  the scroll bar's room aside, and keeps that until `Table::vscroll` says
  otherwise. The widths a table keeps are keyed
  as egui_extras keys its own, by the `Ui`'s scope and the salt, so two tables
  in one `Ui` need salts of their own. A table whose columns leave room in its view,
  or lack it, stands at the right again a pass after the view's width or an
  automatic column's width changes; what a column's cells use is measured where
  they are laid through `Look::each_col`.
- From right to left a table's resize line at rest is its column line, under
  every theme. From left to right, where the theme shows a grid
  (`list.grid_shown`) and states no width for it (`list.grid_width`), it is
  egui's own (`Visuals::table_resize_stroke`, the noninteractive line), which
  egui_extras sets aside after each resizable column: egui has no right-to-left
  table, the mirror is this crate's, so under such a theme a mirrored table
  sets aside less after each resizable column than the same table from left to
  right, by the two lines' difference (1 px, the column line being 0 px and
  egui's line 1 px), and its columns share that much more of the view. Where
  the theme states the width, hides the grid or states nothing of one, the two
  are alike.
- A disabled row of a table that senses clicks is still a stop of the Tab key:
  egui_extras gives the cells of all rows one `Sense`.
- Where the theme states Qt's view (`list.interaction` `qt_item_view`, or the
  side bar's `sidebar.interaction` `k_page_view`), a press on a row of a list,
  a table or a side bar scrolls nothing; the
  double-click interval (`timings.double_click_ms`) and 100 ms after the press
  (K503) the view scrolls the least that shows the current item whole, as
  KDE's views do (K348, K303): so a
  pressed part-shown row is shown whole then, and a sort, a move or an insert
  made before that moment is followed by the scroll to the item's new place,
  also one wholly out of view. Measured (K362, K363): the interval counts
  from the press; a press of any button on a row starts it, with Ctrl or Shift
  too, on the current row too, a second press anew; one on a disabled row,
  under the rows or on no row does not. Any key the view receives while it
  holds the focus ends it with no scroll at its end, one that changes nothing
  too (F5, a lone Shift, a letter), the table's Tab among them; so does any
  scroll of the view that moves it (a wheel, the scroll bar's handle dragged or
  its groove pressed, the application's, one put back). The focus leaving the
  view (the list's Tab out, the application, another window), a press on the
  handle that moves nothing and rows inserted or removed do not, nor a scroll
  still moving at the press (egui smooths a wheel's notch over a tenth of a
  second, and may animate a scroll) until the view stands still or the user
  scrolls it again by the wheel, a press or a drag; an application's scroll in
  that time is not told apart from it. A left double click ends it with no
  scroll, a right or a middle one leaves it running; its second press is one
  of the same button within the theme's double-click distance of the first on
  each axis (kde-breeze's 5 points, K505, K541, K542), with no press of another button between (K537). Not measured:
  other intervals than 200, 250, 400, 900 and 1000 ms (K503, K780: Qt's coarse timer, 5 %
  either way, which egui's exact end does not copy); a scroll put back within
  one egui pass is not seen. A key ends it as it goes
  down; its release ends nothing (K444: Ctrl, Shift or a letter let go 120 to
  305 ms after the press, the scroll still came), a modifier let go while
  another stays held neither. A theme that states no such view: no wait, and
  a press scrolls nothing.
- Under Qt's view (`list.interaction` `qt_item_view`; under none no key is
  bound), a list's Home, End, Page Up and Page Down where the row they would reach is
  disabled: KDE's list does nothing, even with enabled rows on the way
  (kde-more.md K275 (2), (3)), while KDE's table goes to the nearest enabled row
  short of it. The list's is taken for a KDE defect and not copied: both views
  go to the nearest enabled row short of the key's target.
- Under Qt's view (`list.interaction` `qt_item_view`), a table taking the
  focus while its first row is disabled: KDE's table makes
  no cell current, and Down, Up and Space then do nothing, so the keyboard
  reaches no row (kde-more.md K275 (2)); KDE's list makes its first enabled row
  current. The table's is taken for a KDE defect and not copied: the table
  makes the first enabled row's first cell current, unselected, and with none
  current a moving key makes it current and selected.
- `CheckBox` and a `menu` row's box draw corners of any stated radius
  (kde-breeze's 4.5), where egui's own `Checkbox` rounds it to a whole point;
  epaint covers a corner's pixels by the distance of their centre from the edge
  and not by area, up to 15 of 255 from Breeze's pixels.
- Kirigami's dialog is at every moment as wide as its widest area's implicit
  width. egui lays a body out in the room it is given and cannot be asked what
  it would like, so `Dialog` measures its width when it opens and when the
  window gives it more room or brings or removes the body's bar, the scale or the
  theme changes or `Dialog::width_key` changes; in between it grows for what stands out of it and
  does not get narrower, a text that got longer wraps, and what takes the room
  it finds (a `TextEdit`, wrapped rows) keeps the width it was measured in. Give
  a text that counts `Label::extend()`, or a key of its number of digits: each
  change of the key costs its frame a second pass, and from the third such frame
  in a row on a debug build paints egui's "PERF WARNING", so a key is to change
  rarely. What fills its room in a sizing
  pass too (`TextEdit::desired_width(f32::INFINITY)`, a `ProgressBar` without
  `desired_width`, a layout from the far end) makes the dialog as wide as the
  window lets it be: give it a width. A text longer than the window allows makes
  the dialog as wide as its longest broken line, KDE's as wide as the limit.
  While the window is being enlarged the dialog is measured once its size stands.
  With `Options::max_passes` 1 an open dialog is not measured again and grows a
  frame late.
- `DatePickerButton` knows no locale: its week starts on Monday, Saturday and
  Sunday are free, its names are English and its dates ISO 8601 unless the
  application says otherwise.
- `SegmentedControl` dividers use `segmented_control.separator(NONE).fill`,
  else the control's border colour. Where the theme states
  `segmented_control.segment_gap`, the segments are boxes of their own that
  far apart, a divider in the middle of the space where
  `segmented_control.separator_width` is above 0, and wrapped into rows egui's `Spacing::item_spacing` apart. Below 0 two
  neighbours overlap, and the pointer there is on the later one. A segment holds
  a text, no icon, so a theme's icon size and its gap to the label have no place
  in it.
- egui's own `Checkbox` and `RadioButton` in the connector's scope keep their
  indicator at the left from right to left too and have no room round them: they
  are as high as their label's line or their indicator (18 at the default font
  under kde-breeze, where this crate's `CheckBox` and `RadioButton` are 22, and
  mirrored).
- A frame egui's own widget draws in the connector's scope (`egui::Button`,
  `TextEdit`, `ComboBox`, `Frame`) lies at scale 1 and above where egui lays it,
  its line inside the box by egui's stroke kind with egui's whole-point corners,
  not on the part's stated stroke inset with its corners cut per axis (K215).
  Below scale 1, where the theme states `layout.raster_rule` `qt_raster`, the
  connector lays its thin line on the part's stated path, except a frame whose
  colour changed after the theme wrote it (an opacity, a fade while it runs),
  which keeps egui's place, at most 0.0015 off.
- An `egui::Button` in the connector's `Role::Tab` scope has its label in the
  middle of the tab only where the `Ui` centres it: a row as `Ui::horizontal`'s
  and a top-down layout do; a row aligned to its top or bottom
  (`Layout::left_to_right(Align::Min)` or `Align::Max`) lays it at the tab's top
  or bottom, the 1 to 2 pt egui's whole-point padding leaves all on one side,
  which no `Style` field reaches (egui's `AtomLayoutStyle::align2` is of its
  experimental feature). Add the tab through `tab::label_on_row`, which puts the
  label on the theme's row in every layout.
- A text field's text stands at the left of its field from right to left too,
  right of the arrows: KDE puts it by the text's own direction, which egui's
  `TextEdit` does not tell, so a Hebrew or Arabic text has the wrong side.
- The busy `ProgressBar`'s bands are a texture repeated by egui's `TextureOptions::NEAREST_REPEAT`,
  two bands wide; WebGL 1 repeats only a texture whose sides are powers of two, which this one
  need not be (not checked on a device).
- A menu of `menu` rows is as wide as `menu.width_columns`' rule makes it
  (kde-breeze) where its labels and shortcuts can be measured as Qt measures
  them, a heading (`menu::section`) not counted in it: a longer one widens the
  menu as egui does.
- The `menu` rows are `menu.item(NONE).margin`'s top and bottom apart where the
  theme states both, the menu `Ui`'s `Spacing::item_spacing.y` apart otherwise:
  egui's own, unless the application sets it in the menu, to 0 for rows that
  touch. An item's
  and a heading's (`menu::section`) text are drawn in the family the atlas
  draws `menu.item_label` and `menu.section_label` in
  (`ThemeAtlas::font_family`), so a heading's weight is drawn where the font
  plan has a face of it. For a pressed item's icon in the
  theme's selected colours, give `Item::icon_selected` the icon loaded a second
  time in those colours, and for a disabled one's, where the theme draws it in
  greys, `Item::icon_disabled` (a button's: `Button::image_disabled`) the
  connector's `icons::custom_icon_to_gray_image`, and for a hovered or pressed
  tool button's, where the theme draws it lightened, `Button::image_lightened`
  the connector's `icons::custom_icon_to_lightened_image`: egui's tint
  multiplies, so it cannot lighten an icon and makes no greys.

## Links

- [API reference on docs.rs](https://docs.rs/native-theme-egui-widgets)
- [`native-theme-egui` connector](../native-theme-egui/README.md)
- [CHANGELOG](../../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.
