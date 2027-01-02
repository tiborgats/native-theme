# 0.8.3 facts: gnome (preset `adwaita`)

Written 2026-12-13. Builder read: `native-theme/src/presets/adwaita.rs`; reader: `native-theme/src/gnome/mod.rs`.

Sources, all opened at these tags: **libadwaita 1.10.0** (files named `_x.scss` are `src/stylesheet/_x.scss` or
`src/stylesheet/widgets/_x.scss`; `adw-*` are `src/`), **GTK 4.24.1** (`gtk/`), **gsettings-desktop-schemas 51.0**
(`schemas/`), adwaita-fonts 51.0, xdg-desktop-portal-gnome 51.0, mutter 51.0, the GNOME HIG at 97028eac. There is
no GNOME measurement in `docs/evidence/`.

**Colours and alpha.** The model keeps a source colour's alpha (text and fills: `windows.rs` states its text as
#000000e4 "as the resource gives it"; `adwaita.rs` states `row_foreground` #000006cc), except `defaults.border.color`,
which `docs/platform-facts.md` defines as the final line colour over the window. So light text is **#000006cc**, not
the flat #323237. A connector then blends it with what lies behind: #323237 on the window, #333338 on white, #2f2f34
on the sidebar; where a toolkit takes only an opaque colour (a recoloured icon) it must composite first.
`color-mix(currentColor p%, transparent)` is the text with alpha x p. All mixes, OKLab and HSL values were computed by
a script from the formulas in adw-color-utils.c, gdkhsla.c and gtkcsscolor.c, and rounded to 8 bits half up; the
standalone accents of all nine colours match doc/css-variables.md. "Drawn" colours are over the window unless named.

L = light, D = dark. "Reader: no" means the live GNOME desktop shows the preset's value.

The shadows' layers, the marks' points and the dialog's curve, each beside its error, are in [fits.md](fits.md): S1 to S4, M1 to M4,
T1 and T2.

## 1. Disputed values

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source (file, line, quote) | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| 1.1 | L: `defaults.text_color` (`colors.window.foreground`), `button.label` NONE/HOVER/PRESSED/CHECKED, `input.text`, `list.item_label(HOVER)`, `menu.item_label(HOVER)`, `popover.text`, `sidebar.item_label`, `tab.tab_label(HOVER,SELECTED)`, `window.title`. The caret and the disabled text follow. | `LIGHT.window_foreground` | #2e3436 | **#000006cc**, alpha kept | _colors.scss:33 `@define-color window_fg_color RGB(0 0 6 / 80%);`; the same for view :37, headerbar :41, sidebar :49, card :62, popover :71. A hover or pressed rule sets no text colour: _buttons.scss:35-55, _lists.scss:75-78, _menus.scss:141-148, _notebook.scss:127-129 | WRONG | no | all light text a shade neutral-darker: drawn #323237 on the window, #333338 on white, #2f2f34 on the sidebar, instead of #2e3436 everywhere. It becomes equal to `row_foreground`, so the second field can go. |
| 1.2 | L, D: `defaults.muted_color` (`colors.window.foreground_muted`) | `window_foreground_muted` | #929292 / #929292 | **#00000670 / #ffffff8c** (text at 55 %: 0.8 x 0.55 = 0.44) | _labels.scss:13-15 `.dimmed { opacity: var(--dim-opacity); }`; _colors.scss:319 `--dim-opacity: 55%` | WRONG | no | secondary text: L #8c8c8f, D #9c9c9d on the window. Slider and progress tracks and the scroll bar handle read this role too and must get their own values first (rows below). |
| 1.3 | L, D: `defaults.link_color` (`colors.link`), `link.label(PRESSED)` | `link` | #1b6acb / #5b9bf8 | **#0461be / #81d0ff**; `:active` is the rest colour | _colors.scss:265 `$link_color: var(--accent-color);`, :146, :151, :168-170; _links.scss:3, :15-17. Computed and equal to doc/css-variables.md:137-140 | WRONG | no. The reader sends the accent, but `lay_accent_over` leaves `link`; libadwaita derives it: set `c.link` to the standalone colour there, as for the ring | links deeper blue in light, pale sky blue in dark; with another accent the links follow it (they stay blue today). |
| 1.4 | L, D: `link.hover_text_color` | `roles.link` in `link` | = rest | **#006adb** / **#ccedff** (dark: see note) | _links.scss:11-13 `color: HSL(from $link_color h calc(s * 1.1) calc(l * 1.1));`. GTK converts without clamping (gtkcsscolor.c:465-600, gdkhsla.c). Dark starts from an out-of-gamut colour: unclamped #ccedff, clipped first it would be #a3e0ff | WRONG | no | a hovered link lightens. Dark value is computed from the code, not seen on a render: a GTK 4.24 render of a hovered link settles it. |
| 1.5 | L, D: `link.disabled_text_color` | `roles.link` in `link` | = rest, opaque | **#0461be80 / #81d0ff80** | _links.scss:19 `&:disabled { color: color-mix(in srgb, currentColor var(--disabled-opacity), transparent); }` | WRONG | no | a disabled link fades to half. `LinkWidget` has no `disabled_opacity`, so nothing states the fade today. (Inside a disabled GtkLabel `label:disabled`, _labels.scss:8-10, fades it once more.) |
| 1.6 | L, D: `defaults.selection_background`, `defaults.selection_text_color` (`colors.selection`, used by `list.highlight(SELECTED)`, `sidebar.item(SELECTED)`) | `accent`, `accent_foreground` through `roles()` | #3584e4 solid, white text | (a) widgets: **#3584e440**, text unchanged **#000006cc / #ffffff**; (b) `theme_selected_bg_color` #3584e4 with white | (a) _views.scss:11-13, _lists.scss:92-94 `background-color: $view_selected_color;`, _colors.scss:276 `... var(--accent-bg-color) 25%, transparent`; no `color` is set. (b) _compat-colors.scss:9-10, "Public colors from Default"; no libadwaita widget reads it | CHOICE | yes: `lay_accent_over` puts the solid accent here; the 25 % must be applied after it | **(a) is better**: it is what every list and view draws. Selected rows turn from solid blue with white text to a pale blue tint (L #cde0f8 on white, D #233751) with normal text. The sidebar needs its own value (part 3). |
| 1.7 | L, D: `defaults.text_selection_background` / `selection_inactive_background` for text (`colors.text_selection`) | `roles()` | #3584e4 solid, white; unfocused unstated | focused **#3584e44d** (30 %); unfocused **#00000614 / #ffffff1a** (view text at 10 %); text colour unchanged | _common.scss:64-71 `selection { background-color: ... var(--view-fg-color) 10% ...; color: transparent; &:focus-within { ... var(--accent-bg-color) 30% ... } }`; gtktextlayout.c:4078 `draw_selection_text = !gdk_color_is_clear (&text_color);` so transparent means "keep the text colour" | WRONG | yes, as the selection | selected text keeps its colour on a pale blue; grey in an unfocused field. Gap map GNOME (10) is right for text; a view row has no unfocused rule, so `selection.unfocused_*` equal to the focused pair stays right. |
| 1.8 | D: `defaults.info_color`, `info_text_color` | `accent`, `accent_foreground` | #3584e4, #ffffff | (a) the accent, from the deprecated info bar; (b) nothing: no info colour exists | (a) _deprecated.scss:174 `(info, var(--accent-bg-color))`, no dark variant, adw-style-manager.c:161; (b) _colors.scss:1-329 | CHOICE | yes (accent) | **(a) is better**: the only place libadwaita draws "info", the light scheme cites it already, and `StatusColors::fill` is required. No visible change. |
| 1.9 | L, D: `defaults.shadow_color` | `shadow` | #00000018 / #00000040 | no single shadow colour. `shade_color` (RGB(0 0 6 / 7%), 25 %) fills shades, not shadows | _colors.scss:79, :141; the shadows are per part: _window.scss:3-5, _popovers.scss:19-21, _misc.scss:206-208, _scale.scss:51, _switch.scss:29 | NO SOURCE | no | `ColorRoles::shadow` is not optional. Right fix: state each part's `shadows` (geometry known, part 3), then this is only a fallback; no measurement needed. |
| 1.10 | L, D: `defaults.warning_text_color` | `warning_foreground` | #2e3436 / #ffffff | **#000000cc** in both | _colors.scss:20 `@define-color warning_fg_color RGB(0 0 0 / 80%);`; the dark block :82-143 does not redefine it | WRONG | no | dark: text on the amber warning fill turns from white to near-black (#291d02 drawn); light: #2e2102 drawn. |
| 1.11 | `defaults.line_height` (`line_height_multiplier`, `body.line_height`) | `LINE_HEIGHT` | 1.21 | (a) **1.21**: the font's own box, (1984 + 494 + 0) / 2048 = 1.20996; (b) 1.4, `.body` only | (a) AdwaitaSans-Regular.ttf at adwaita-fonts 51.0, read with fontTools, USE_TYPO_METRICS set; GTK sets no line height without CSS (gtkcssstyle.c:763-773). (b) _labels.scss:59-62 `line-height: 140%`, of the font size (gtkcsslineheightvalue.c:50-58) | CHOICE | no (the size is) | **(a) is better**: the multiplier makes every widget label's line box, and no widget label has the `.body` class. 1.4 belongs to paragraphs: it could go on the `body` and `caption` slots alone (part 3). |
| 1.12 | `text_scale.caption.size`, `text_scale.dialog_title.size`, `dialog.title_font.size`, `text_scale.display.size` | `CAPTION_SIZE_PT`, `TITLE1_SIZE_PT`, `DIALOG_TITLE_SIZE_PT`, `DISPLAY_SIZE_PT` | 9, 15, 15, 20 pt | **9.02, 14.96, 14.96, 19.91 pt** | _labels.scss:71 `font-size: 82%`, :42 `136%`, :37 `181%`; adw-alert-dialog.ui:46; x 11 pt | WRONG | yes: with a UI font given the builder already computes these, so preset and live differ today | not visible (at most 0.12 px); the preset then equals the live desktop. State them as the factor times `FONT_SIZE_PT`. |
| 1.13 | `defaults.icon_sizes.dialog`, `.panel` | `ICON_DIALOG`, `ICON_PANEL` | 22, 20 | none | gtkenums.h:216-238: INHERIT, NORMAL, LARGE only; _common.scss:34-41 gives 16 and 32 | NO SOURCE | no | both are `Option`: leave unstated. An AdwAlertDialog has no icon, GNOME's panel is not an application widget. |
| 1.14 | `button.min_width` | `BUTTON_MIN_WIDTH` | 64 | **50** (16 + 17 + 17), the whole box; an icon button 34 | _buttons.scss:21 `min-width: 16px`, :72-75; GTK adds padding to the CSS minimum, gtksizerequest.c:297-298 | WRONG | no | short-label buttons ("OK") up to 14 px narrower. |
| 1.15 | `button.icon_text_gap` | `BUTTON_ICON_TEXT_GAP` | 8 | **6** | _buttons.scss:626-628 `buttoncontent > box { border-spacing: 6px; }`; the other form is 4 + the label's 2 = 6 (:83-89) | WRONG | no | icon and label 2 px closer. |
| 1.16 | L, D: `checkbox.unchecked_background` (`checkbox.indicator`, `radio.indicator`, also HOVER and DISABLED) | `checkbox_background` | #ffffff / #303034 | **no fill** (`Paint::None`) | _checks.scss:20-40 sets only `box-shadow`; `background-color` appears under :active (:43) and :checked (:54) | WRONG | no | the empty box shows what lies behind it: no white square on the light window, no lighter square in dark. |
| 1.17 | L, D: `checkbox.unchecked_border_color` | `frame` | #d5d5d5 / #4a4a4e | **#0000061f / #ffffff26** | _checks.scss:27 `box-shadow: inset 0 0 0 2px $trough_color;`, _colors.scss:280 (15 %) | WRONG | no | drawn L #dcdcde, D #434347: lighter, but twice as wide (next row). |
| 1.18 | `checkbox.border.line_width` at rest and hovered, box and radio | `layout.border_width` in `indicator()` | 1 | **2** | _checks.scss:27, :35 `inset 0 0 0 2px` | WRONG | no | the unchecked ring is 2 px, the most visible change of a check box. The builder's own comment quotes the 2px and draws 1. |
| 1.19 | L, D: `scrollbar.thumb_color` | `roles.window.foreground_muted` in `scrollbar()` | #929292 | **#00000629 / #ffffff33** | _scrolling.scss:19 `background-color: color-mix(in srgb, currentColor 20%, transparent);` | WRONG | no | a much fainter handle: L #d2d2d4, D #4e4e51 on the window. |
| 1.20 | L, D: `scrollbar.thumb_active_color` | `scrollbar_thumb_pressed` | #4e4e4e / #c0c0c0 | **#0000067a / #ffffff99** | _scrolling.scss:23 (60 %) | WRONG | no | dragged handle drawn L #828285, D #a7a7a8. |
| 1.21 | L, D: `expander.hover_background` (`expander.header(HOVER)`) | `row_hover` | #ebebed / #303034 opaque | **#00000606 / #ffffff08** | _lists.scss:352-355 `currentColor 3%`, for the header by :524-526 | WRONG | no | hovered header drawn L #f9f9f9, D #3a3a3d on the card; today's dark fill is darker than the card (#343437), so hover dims the row instead of lighting it. |
| 1.22 | L, D: `expander.arrow_color` | `c.window_foreground` in `expander()` | #2e3436 / #ffffff | **#00000670 / #ffffff8c**; expanded: `--accent-color` #0461be / #81d0ff at full opacity | _lists.scss:389-390 `image.expander-row-arrow { @extend .dimmed; }`, :408-415 `&:checked ... opacity: 1; ... color: var(--accent-color);` | WRONG | no (the expanded one follows the accent) | collapsed arrow grey; expanded arrow blue, for which the arrow needs a rule on the expanded state. |
| 1.23 | L, D: `separator.line_color` | `frame` | #d5d5d5 / #4a4a4e | **#0000061f / #ffffff26**, the builder's `splitter_line` | _misc.scss:21-22 `separator { background: $border_color;`; _colors.scss:263 | WRONG | no | lines a little fainter (L #dcdcde, D #434347 on the window) and right on every surface. |
| 1.24 | `list.border` (line, radius, shadow) | `list()` | 1 px #dcdcde / #434347, radius 9, shadow unstated | **no line, radius 0, no shadow** | _lists.scss:5-38: `border-color` alone, no width, style or radius; the boxed list (_lists.scss:520-521) is the card's look | WRONG | no | a plain list or table loses its frame. |
| 1.25 | `tooltip.border.shadow_enabled` (`tooltip.panel.shadows`) | unstated in `tooltip()` | unstated, so gpui draws its own shadow | **none** (`SHADOWS` stated, `None`) | _tooltip.scss:15 `box-shadow: none;` | WRONG | no | the tooltip loses its shadow. |
| 1.26 | `menu.border.corner_radius` (`menu.item.corners`) | unstated in `menu()` | unstated | **9** | _menus.scss:138 `border-radius: $menu_radius;`, _common.scss:10 `$menu_radius: 9px;` | WRONG | no | the highlighted menu item is a rounded box, with the 6 px panel padding of part 3. |
| 1.27 | L, D: `list.alternate_row_background` | `list_alternate_row` | #f5f5f5 / #2a2a2e | none | no `even`, `odd` or `nth-child` rule for rows in _lists.scss or _column-view.scss; GTK has no such setting | NO SOURCE | no | leave unstated: GNOME tables have no stripes. Check that the connectors then draw none of their own. |
| 1.28 | `checkbox.label_gap` (box and radio) | `CHECKBOX_LABEL_GAP` | 8 | **4** | _checks.scss:4 `border-spacing: 4px;`; GtkCheckButton lays out with GtkBoxLayout (gtkcheckbutton.c:772) and neither child has a margin | WRONG | no | label 4 px closer to its box. |
| 1.29 | `tab.item_gap` | `TAB_ITEM_GAP` | 0 | **8** (4 + 4) | _notebook.scss:181-184 `> tab { margin-left: 4px; margin-right: 4px; }`; the allocation placed end to end (gtknotebook.c:5094, :5236) includes the CSS margin (gtksizerequest.c:194, :297) | WRONG | no | tabs stand 8 px apart instead of touching (and 4 px padding + 4 px margin in from the strip's end, :170, :182). |
| 1.30 | `slider.tick_mark_length` | `SLIDER_TICK_LENGTH` | 4 | **6** | _scale.scss:21 `$_marks_length: 6px;`, :119-121; marks 6 px from the trough (:22), colour the text at 55 % (:115) | WRONG | no | ticks 2 px longer, where an application shows ticks. |
| 1.31 | `progress_bar.border.corner_radius` | `layout.corner_radius` in `progress_bar()` | 9 | **99** (pill), track and fill | _scale.scss:3, :14; _progress-bar.scss:33-35 | WRONG | no | none on an 8 px bar (9 is already over half its height); the fill part states no corners today. |
| 1.32 | `progress_bar.min_width` | `PROGRESS_BAR_MIN_WIDTH` | 80 | **150** | _progress-bar.scss:3-5 `&.horizontal { > trough { min-width: 150px;`; 80 is the vertical bar's `min-height` (:10-12) | WRONG | no | a bar in a narrow place keeps 150 px. |
| 1.33 | `progress_bar.border.shadow_enabled` | unstated | unstated | **none** (stated) | _scale.scss:1-17: `box-shadow` only under `prefers-contrast: more` | WRONG | no | no shadow under the bar where a toolkit draws one. |
| 1.34 | `spinner.min_diameter`, `spinner.stroke_width` | `SPINNER_MIN_DIAMETER`, `SPINNER_STROKE_WIDTH` | 16, 2 | 16 and 2 at 16 px (diameter / 8) | adw-spinner.c:14 `#define MIN_SIZE 16`, :79; adw-spinner-paintable.c:318 `double stroke = radius / 8.0; /* 2px for 16px */`, called with the diameter (:344 `calculate_line_width (radius * 2, weight)`) | RIGHT | no | none. The backlog's "no source" looked at GtkSpinner, which plays an SVG (gtkspinner.c:158-161); AdwSpinner is an arc. A spinner of another size has a stroke of diameter / 8, up to 64 px. |
| 1.35 | L, D: `input.placeholder_color` | `placeholder` | #929595 / #8b8b8b | **#00000670 / #ffffff8c** | _entries.scss:20-22 `> placeholder { @extend .dimmed; }` | WRONG | no | drawn on the field L #818184 (darker), D #a5a5a7 (lighter): easier to read in both. |
| 1.36 | L, D: `toolbar.button(CHECKED+HOVER)`, `(CHECKED+PRESSED)` | `toolbar()` | the checked fill stays, text at 10 % | **#0000061b / #ffffff21** (13 %), **#00000627 / #ffffff30** (19 %) | _buttons.scss:262-269, _colors.scss:271-272; the builder has both for the flat button (`FLAT_CHECKED_*_ALPHA`) | WRONG | no | a checked toolbar button reacts to the pointer. |
| 1.37 | `Contrast::High`: every value but the focus ring and the disabled opacity | `roles()`, `CONTRAST_LEVELS` | `Normal`'s | border 50 %, dim 90 %; inset 1 px $border_color on button, entry, drop-down, toggle group, scale trough; check ring 2 px at 50 %, hovered 60 %, pressed 60 %; trough 30/40/50 %; scroll handle 40/60/100 %; popover and card outline $border_color; window and dialog outline black 80 % with white 30 %; slider edge RGB(0 0 6 / 35%); column title 60 % | _colors.scss:284-286, :304, :310, :323-328; _buttons.scss:31-33; _entries.scss:13-15; _checks.scss:29-48; _scrolling.scss:25-31; _scale.scss:6-9, :33-35; _popovers.scss:23-27; _misc.scss:210-214; _window.scss:12-17; _toggle-group.scss:20-21; _column-view.scss:32-34 | WRONG | the reader sets `High`; the values come from the preset | a user with high contrast on gets visible control outlines, as in GNOME. |
| 1.38 | L, D: `button.active_background` | `BUTTON_PRESSED_ALPHA` | text at 30 % | the same | _buttons.scss:3, :39-42 | FIXED ALREADY | no | none |
| 1.39 | L, D: `button.background_color` | `BUTTON_ALPHA` | text at 10 % | the same | _buttons.scss:1, :28-29 | FIXED ALREADY | no | none |
| 1.40 | L, D: `button.hover_background` | `BUTTON_HOVER_ALPHA` | text at 15 % | the same | _buttons.scss:2, :35-37 | FIXED ALREADY | no | none |
| 1.41 | L, D: `combo_box.hover_background` | `BUTTON_HOVER_ALPHA` | text at 15 % | the same | _buttons.scss:2, :35-37 | FIXED ALREADY | no | none |
| 1.42 | L, D: `segmented_control.hover_background` | `TOOLBAR_BUTTON_HOVER_ALPHA` | text at 7 % | the same | _toggle-group.scss:65-67 | FIXED ALREADY | no | none |
| 1.43 | L, D: `checkbox.hover_background`, unchecked and checked | `trough_hover`, `checked_layers` | ring at 20 %; 10 % layer over the accent | the same | _checks.scss:33-36, :58 | FIXED ALREADY | no | none |
| 1.44 | L, D: `checkbox.hover_border_color` of a checked box (*hover outlines not stated yet*) | `CHECKED` rule, `Stroke::None` | none | the same | _checks.scss:52-59: `box-shadow: none`, :hover adds only an image | FIXED ALREADY | no | none |
| 1.45 | L, D: `slider.thumb_hover_color` | `slider_thumb_hover` | #ffffff | the same | _scale.scss:74-76, _colors.scss:289 | FIXED ALREADY | no | none |
| 1.46 | L, D: `tab.hover_background` | `hover_layer` | #0000060e / #ffffff12 | the same | _notebook.scss:127-129 | FIXED ALREADY | no | none |
| 1.47 | L, D: `splitter.hover_color` | `splitter_line` | #0000061f / #ffffff26 | the same | _paned.scss:1-36 | FIXED ALREADY | no | none |
| 1.48 | L, D: `switch.hover_checked_background`, `hover_unchecked_background` | `checked_layers`, `TROUGH_HOVER_ALPHA` | 10 % layer; text at 20 % | the same | _switch.scss:8, :45 | FIXED ALREADY | no | none |
| 1.49 | L, D: `input.hover_border_color`, `focus_border_color` | `input()` | no line; the ring colour | the same | _entries.scss:9-17 | FIXED ALREADY | no | none |
| 1.50 | rest borders of button, entry, drop-down, toggle group | `*_BORDER_WIDTH`, `Stroke::None` | none | the same | _buttons.scss:28-33, _entries.scss:9-15, _toggle-group.scss:9-27 | FIXED ALREADY | no | none |
| 1.51 | L, D: `defaults.focus_ring_color` | `focus_ring` | #0461be80 / #81d0ff80 | the same | _colors.scss:307 | FIXED ALREADY | yes (accent) | none |
| 1.52 | L, D: `defaults.border.color` | `window_border` | #dcdcde / #434347 | the same | _colors.scss:263; final line colour over the window by the model's rule | FIXED ALREADY | no | none |
| 1.53 | `toolbar.border`, `progress_bar` padding, `sidebar` padding | `TOOLBAR_BORDER_WIDTH`, `PROGRESS_BAR_PADDING_*`, `SIDEBAR_PADDING_*` | 0; 0; 6 / 6 / 4 | the same | _toolbars.scss:99-110; _progress-bar.scss:27-31; _sidebars.scss:149-150, :193 | FIXED ALREADY | no | none |
| 1.54 | `checkbox.border.corner_radius`, `segmented_control.separator_width` | `CHECKBOX_CORNER_RADIUS`, `SEGMENT_SEPARATOR_WIDTH` | 6; 1 | the same | _checks.scss:1, :67-68; _misc.scss:21-24 | FIXED ALREADY | no | none |
| 1.55 | `expander.border` (radius, line, shadow) | `EXPANDER_CORNER_RADIUS`, `EXPANDER_BORDER`, `EXPANDER_SHADOWS` | 12; 1 px #00000608; the card's two shadows | the same | _misc.scss:201-208, _lists.scss:520-553 | FIXED ALREADY | no | none |

## 2. Remaining `(uncited)` values

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source (file, line, quote) | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| 2.1 | D: `input.font.color`, `list.hover_text_color`, `menu.hover_text_color`, `tab.active_text_color`, `tab.hover_text_color` | `DARK.window_foreground` | #ffffff | #ffffff | _colors.scss:96, :100, :133 `white`; no rule sets another: _entries.scss:1-60, _lists.scss:75-76, _menus.scss:141-148, _notebook.scss:127-129 | RIGHT | no | none |
| 2.2 | L, D: `tab.active_background` (`tab.tab(SELECTED).fill`) | `window_background` | #fafafb / #222226 | **no fill** (`Paint::None`); hovered or pressed, the 7 % layer | _notebook.scss:19 a checked tab sets only `box-shadow: inset 0 -4px var(--accent-bg-color)`; :127 `&:hover, &:active` applies to it too | WRONG | no | none at rest on the window; under the pointer the selected tab now gets the hover layer, which today's later SELECTED fill covers. |
| 2.3 | L, D: `list.hover_background` | `row_hover` | #ebebed / #303034 | **#00000608 / #ffffff0a** (4 %) | _lists.scss:75-76 `&.activatable { &:hover { background-color: $view_hover_color; }`, _colors.scss:274 | WRONG | no | fainter: L #f7f7f7 on white, D #262629 on #1d1d20. |
| 2.4 | L, D: `menu.hover_background` | `menu_hover` | #e8e8e8 / #3a3a3e | **#00000614 / #ffffff1a** (10 %) | _menus.scss:141-144 `&:hover, &:selected { background-color: $selected_color; }`; a drop-down's row the same, :199-203; _colors.scss:270 | WRONG | no | L #ebebeb on the white popover; D #4a4a4e on #36363a. Being a layer, it is right on the popover's fill too (backlog *iced: a drop-down on the popover's fill*, whose missing value this is). |
| 2.5 | L, D: `scrollbar.thumb_hover_color` | `scrollbar_thumb_hover` | #6e6e6e / #a0a0a0 | **#00000652 / #ffffff66** (40 %) | _scrolling.scss:21 | WRONG | no | L #aaaaad, D #7a7a7d on the window. |
| 2.6 | L, D: `segmented_control.active_text_color` | `segment_selected_foreground` | #333338 / #ffffff | rgb(0 0 6 / 80%) / #ffffff | _toggle-group.scss:81, _colors.scss:239, :248. #333338 is #000006cc over the #ffffff toggle (computed): another convention, not an error | RIGHT | no | none. State it as #000006cc with the other texts, for one convention. |
| 2.7 | L, D: `sidebar.hover_background` | `sidebar_hover` | #e0e0e2 / #36363a | **#0000060e / #ffffff12** (7 %) | _sidebars.scss:126-127 `&:hover { background-color: $hover_color; }` | WRONG | no | L #dedee0, D #3d3d40 on the sidebar. |
| 2.8 | L, D: `switch.thumb_background` (on) | `switch_thumb` | #ffffff | #ffffff | _switch.scss:48-50 `background-color: $slider_hover_color;`, _colors.scss:289 | RIGHT | no | none |
| 2.9 | L, D: `tooltip.background_color` | `tooltip_background` | #2e3436 / #3a3a3e | **#000006cc** in both | _tooltip.scss:5 `background-color: RGB(0 0 6 / 80%);` | WRONG | no | a near-black translucent bubble: L #323237, D #07070c over the window. In dark the change from grey to almost black is plain. A toolkit whose tooltip window cannot be translucent needs the composite. |
| 2.10 | L, D: `tooltip.font.color` | `tooltip_foreground` | #ffffff | #ffffff | _tooltip.scss:10 `color: white;` | RIGHT | no | none |
| 2.11 | `link.background_color` | `LINK_BACKGROUND` | transparent | none | _links.scss:1-32 sets none; a link button `transparent` (:38-44) | RIGHT | no | none |
| 2.12 | `defaults.border.corner_radius`, `corner_radius_lg`, `line_width` | `CORNER_RADIUS`, `CORNER_RADIUS_LG`, `BORDER_WIDTH` | 9, 15, 1 | 9, 15, 1 | _common.scss:8, :13 (`$menu_radius + 6`), :17 (`--window-radius`); _misc.scss:6 `border: 1px solid $border_color;` | RIGHT | no | none |
| 2.13 | `defaults.border.shadow_enabled` | `SHADOW_ENABLED` | true | yes, on windows, popovers, dialogs and cards | _window.scss:3-5, _popovers.scss:19-21, _dialogs.scss:78-80, _misc.scss:206-208 | RIGHT | no | none |
| 2.14 | `layout.widget_gap` | `WIDGET_GAP` | 6 | (a) **6**; (b) none | (a) _preferences.scss:7-9 `preferencesgroup > box { border-spacing: 6px; }`, _toolbars.scss:101, _dialogs.scss:3; (b) no spacing scale in libadwaita, no spacing number in the HIG (searched at 97028eac) | CHOICE | no | (a): 6 is the commonest `border-spacing` of the stylesheet (30 uses). No change. |
| 2.15 | `layout.container_margin`, `layout.window_margin` | `CONTAINER_MARGIN`, `WINDOW_MARGIN` | 12, 12 | (a) **12**; (b) none | (a) _preferences.scss:1-3 `margin: 24px 12px;`, 12 at the sides and 24 above and below; _misc.scss:91 `margin: 12px`; (b) as above | CHOICE | no | (a): 12 is the side margin of a preferences page. No change. |
| 2.16 | `layout.section_gap` | `SECTION_GAP` | 18 | (a) **24**; (b) 18 | (a) _preferences.scss:1-3 `border-spacing: 24px;` between AdwPreferencesGroups; (b) _misc.scss:110-112, the about window's subpages | CHOICE | no | **(a) is better**: the preset's section heading is already the preferences group's title (`HEADLINE_WEIGHT`), so the gap should be that page's. Sections 6 px further apart. |
| 2.17 | `checkbox.border.padding.top`, `.bottom` | `CHECKBOX_PADDING_VERTICAL` | 3 | 3 | _checks.scss:26 `padding: 3px;` | RIGHT | no | none |
| 2.18 | `list.border.padding.top`, `.bottom` | `LIST_ROW_PADDING_VERTICAL` | 2 | 2 (a plain list; `.rich-list` 8, a table cell 8) | _lists.scss:16-17 `> row { padding: 2px;`; :105; _column-view.scss:86 | RIGHT | no | none |
| 2.19 | `scrollbar.groove_width` | `SCROLLBAR_GROOVE_WIDTH` | 12 | **24** (handle 8 + margins 8 + 8), hovered or not overlaid; a resting overlay bar 11 (3 + 4 + 4) | _scrolling.scss:12-15, :42-45, :66-68, :108-111; gtkrange.c `gtk_range_measure`, `gtk_range_measure_trough`. PF defines the field as "track area + margins" | WRONG | no | a bar that takes layout space is 24 px wide. The visible trough is 8 px. A connector that fills the whole groove must first stop filling it (part 3, track fill). |
| 2.20 | `scrollbar.thumb_width`, `min_thumb_length` | `SCROLLBAR_THUMB_WIDTH`, `SCROLLBAR_MIN_THUMB_LENGTH` | 8, 40 | 8, 40 (3 wide while a resting overlay) | _scrolling.scss:2-3, :12-13, :115-116 | RIGHT | no | none |
| 2.21 | `tooltip.border.padding.top`, `.bottom` | `TOOLTIP_PADDING_VERTICAL` | 6 | 6 | _tooltip.scss:13 `padding: 6px 10px;` | RIGHT | no | none |
| 2.22 | `tooltip.max_width` | `TOOLTIP_MAX_WIDTH` | 360 | 50 characters, no pixel width | ui/gtktooltipwindow.ui:17-18 `max-width-chars` 50; gtklabel.c:1107-1120, :1155: 50 x the larger of the average character and digit width | NO SOURCE | no | From the font's widest digit (0.646 em x 14.667 px x 50) about 474 px of text, about 496 with padding and border: computed without Pango's rounding. A GTK 4.24 probe measuring a long tooltip settles it; until then 360 is unsupported and looks too small. |
| 2.23 | `input.min_height`, `input.border.padding.top`, `.bottom` | `INPUT_MIN_HEIGHT`, `INPUT_PADDING_VERTICAL` | 34, 0 | 34, 0 | _entries.scss:4-6 `min-height: 34px;`, side paddings only | RIGHT | no | none |
| 2.24 | `text_area.border.padding.top`, `.bottom` | `TEXT_AREA_PADDING_VERTICAL` | 0 | 0 | _views.scss:20-45 sets none; gtktextview.c:1083-1100 `top-margin`, `bottom-margin` default 0 | RIGHT | no | none |
| 2.25 | `link.underline_enabled` | `LINK_DECORATION` | underline | underline | _links.scss:4 `text-decoration: underline;` | RIGHT | no | none |
| 2.26 | `slider.track_height`, `thumb_diameter` | `SLIDER_TRACK_HEIGHT`, `SLIDER_THUMB_DIAMETER` | 10, 20 | 10, 20 | _scale.scss:25-26, :56-57 | RIGHT | no | none |
| 2.27 | `progress_bar.track_height`, padding top, bottom | `PROGRESS_BAR_TRACK_HEIGHT`, `PROGRESS_BAR_PADDING_VERTICAL` | 8, 0 | 8, 0 | _progress-bar.scss:6 `&, > progress { min-height: 8px; }`, :27-31 | RIGHT | no | none |
| 2.28 | `splitter.divider_width` | `SPLITTER_DIVIDER_WIDTH` | 1 | 1 (`wide-handle` 5, off by default) | _paned.scss:3-11 | RIGHT | no | none |
| 2.29 | `spinner.diameter` | `SPINNER_DIAMETER` | 16 | 16 | adw-spinner.c:14, :81; gtkspinner.c:122 | RIGHT | no | none |
| 2.30 | `menu.row_height` | `MENU_ROW_HEIGHT` | 32 | 32 | _menus.scss:135 `min-height: 32px;` (a minimum; the preset states it exact) | RIGHT | no | none. A larger UI font should grow the row: GTK's value is only a floor. |
| 2.31 | `menu.icon_text_gap` | `MENU_ICON_TEXT_GAP` | 8 | (a) **6**; (b) none | (a) _menus.scss:225-227 `> box { border-spacing: 6px; }`, the check and radio mark :123-131 `margin-right: 6px`; (b) GtkModelButton hides the icon of an item that has text, gtkmodelbutton.c:663 | CHOICE | no | **(a) is better**: the field is needed by toolkits that do show icons, and 6 is the menu's one gap. 2 px closer. |
| 2.32 | `menu.border.padding.top`, `.bottom` | `MENU_ITEM_PADDING_VERTICAL` | 0 | 0 | _menus.scss:137 `padding: 0 $menu_padding;` | RIGHT | no | none |
| 2.33 | `tab.min_width` | `TAB_MIN_WIDTH` | 64 | **54** (30 + 12 + 12) | _notebook.scss:122-123 | WRONG | no | short tabs up to 10 px narrower. |
| 2.34 | `tab.min_height` | `TAB_MIN_HEIGHT` | 30 | **37** (30 + 3 + 4), the whole box | _notebook.scss:121, :123, :209; min sizes measure the whole box (spec §2), as the button's 24 + 10 = 34 does | WRONG | no | the tab strip 7 px taller. |
| 2.35 | `tab.border.padding.top` | `TAB_PADDING_VERTICAL` | 3 | 3 | _notebook.scss:123 | RIGHT | no | none |
| 2.36 | `tab.border.padding.bottom` | `TAB_PADDING_VERTICAL` | 3 | **4** | _notebook.scss:209 `&.top > tabs > tab { padding-bottom: 4px; }` | WRONG | no | 1 px, inside the new height. |
| 2.37 | `tab.active_indicator_width`, `active_indicator_side` | `TAB_INDICATOR_WIDTH`, `TAB_INDICATOR_SIDE` | 4, bottom | 4, bottom | _notebook.scss:19 | RIGHT | no | none |
| 2.38 | `toolbar.border.padding.top`, `.bottom`, `toolbar.border.shadow_enabled` | `TOOLBAR_PADDING_VERTICAL`, `toolbar()` | 6, none | 6, none | _toolbars.scss:99-103 | RIGHT | no | none |
| 2.39 | `status_bar.border.padding.top`, `.bottom` | `STATUS_BAR_PADDING_VERTICAL` | 6 | 6 | _deprecated.scss:197-199 | RIGHT | no | none |
| 2.40 | `sidebar.border.padding.bottom` | `SIDEBAR_PADDING_BOTTOM` | 4 | 4 | _sidebars.scss:150 | RIGHT | no | none |
| 2.41 | `popover.border.padding.top`, `.bottom` | `POPOVER_PADDING_VERTICAL` | 8 | 8 | _popovers.scss:14 | RIGHT | no | none |
| 2.42 | `switch.track_width`, `track_height`, `track_radius`, `thumb_diameter` | `SWITCH_TRACK_*`, `SWITCH_THUMB_DIAMETER` | 46, 26, 14, 20 | 46 (2 x 20 + 2 x 3), 26 (20 + 2 x 3), 14, 20 | _switch.scss:3-4, :25-26; gtkswitch.c:350 `*minimum = 2 * MAX (slider_minimum, text_width);` | RIGHT | no | none |
| 2.43 | `dialog.min_width`, `max_width` | `DIALOG_MIN_WIDTH`, `DIALOG_MAX_WIDTH` | 300, 372 | 300 px; 372 sp, 600 sp in the wide layout | adw-alert-dialog.c:175-178, :704, :731 | RIGHT | no | none at text scale 1. `sp` grows with the text scale; the constant does not. |
| 2.44 | `dialog.min_height`, `max_height` | `DIALOG_MIN_HEIGHT`, `DIALOG_MAX_HEIGHT` | 140, 600 | none: sized to its content, at most the window less 20 to 120 px above and below | adw-alert-dialog.c:763-765 `max_size = G_MAXINT;`; adw-floating-sheet.c:29-32, :201-216 | NO SOURCE | no | leave both unstated. A one-line dialog becomes as low as its content. |
| 2.45 | `dialog.button_gap` | `DIALOG_BUTTON_GAP` | 12 | 12 | _message-dialog.scss:117 `border-spacing: 12px;` | RIGHT | no | none |
| 2.46 | `dialog.icon_size` | `DIALOG_ICON_SIZE` | 32 | none | adw-alert-dialog.ui:13-99 has no image | NO SOURCE | no | leave unstated. |
| 2.47 | `dialog.button_order` | `DIALOG_BUTTON_ORDER` | primary right | primary right | GNOME HIG source/patterns/feedback/dialogs.rst:63 "Always ensure that the cancel button appears first, before the affirmative button." | RIGHT | no | none |
| 2.48 | `dialog.border.padding.top`, `.bottom`, `dialog.border.corner_radius` | `DIALOG_PADDING_TOP`, `DIALOG_PADDING_BOTTOM`, `DIALOG_CORNER_RADIUS` | 32, 24, 18 | 32, 24, 18 | _message-dialog.scss:96, :115, :1, :61 (`.short`: 24, 18) | RIGHT | no | none |
| 2.49 | `window.title_bar_font.weight` | `WINDOW_TITLE_WEIGHT` | 700 | 700 | _header-bar.scss:213-218 `font-weight: bold;` | RIGHT | yes (`titlebar-font`; see *Reader values*) | none |
| 2.50 | `combo_box.min_width` | `COMBO_BOX_MIN_WIDTH` | 120 | **36** (16 + 10 + 10), the button's | _buttons.scss:21-22; _dropdowns.scss:1-18 adds none. 120 is the popup's `min-width`, _menus.scss:1-4 | WRONG | no | a drop-down with short items shrinks to its text. |
| 2.51 | `combo_box.min_height`, `arrow_icon_size`, padding top, bottom | `COMBO_BOX_MIN_HEIGHT`, `COMBO_BOX_ARROW_SIZE`, `COMBO_BOX_PADDING_VERTICAL` | 34, 16, 5 | 34 (24 + 10), 16, 5 | _buttons.scss:20, :22; _dropdowns.scss:14-18 | RIGHT | no | none |
| 2.52 | `segmented_control.border.padding.top`, `.bottom` | `SEGMENT_PADDING_VERTICAL` | 0 | 0 | _toggle-group.scss:28-61 pads only the sides | RIGHT | no | none |
| 2.53 | `card.border.corner_radius` | `CARD_CORNER_RADIUS` | 12 | 12 | _common.scss:9, _misc.scss:205 | RIGHT | no | none |
| 2.54 | `expander.header_height` | `EXPANDER_HEADER_HEIGHT` | 50 | **54** (50 + the row's 2 + 2), the whole box | _lists.scss:133 `min-height: 50px;` on the box inside the row, :16-17 `> row { padding: 2px;`. The preset's paddings (14, 8) are already counted from the row's edge | WRONG | no | rows 4 px taller (plus a 1 px line between rows, :346). |
| 2.55 | `expander.arrow_icon_size`, `arrow_gap`, `content_indent`, `frame_enabled`, `border.line_width`, padding top, bottom | `EXPANDER_*` | 16, 9, 0, true, 1, 8 | 16, 9 (6 + 3), 0, yes, 1, 8 (2 + 6) | gtkcssstylepropertyimpl.c:1285-1290; _lists.scss:132, :393; adw-expander-row.ui:74-88; _lists.scss:520-521; _misc.scss:206; _lists.scss:17, :140-141 | RIGHT | no | none |

## 3. Wrong values neither list names

Found on the way: most are values the builder inherits without a comment saying so. Same columns. All verdicts WRONG.

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source (file, line, quote) | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| 3.1 | `button.label` weight; `segmented_control.label` weight (the drop-down's text inherits the button's) | `label()` | 400 | **700** | _buttons.scss:24 and _toggle-group.scss:30 `font-weight: bold;` | WRONG | no | **every button, drop-down and segment label is bold** on GNOME. Check buttons, menus and toolbar icons are not. |
| 3.2 | D: `dialog.panel.fill` | `dialog()`, the window's | #222226 | **#36363a** (L #fafafb is right) | _message-dialog.scss:53-58 `background-color: var(--dialog-bg-color);`, _colors.scss:128 | WRONG | no | dark dialogs stand out from the window. |
| 3.3 | L, D: `menu.panel.fill` | `menu()`, the window's | #fafafb / #222226 | **#ffffff / #36363a** | a menu is a popover: _popovers.scss:16, _colors.scss:70, :132 | WRONG | no | dark menus much lighter; light menus white. |
| 3.4 | `menu.panel.padding`; L, D: `menu.item(PRESSED)`, `menu.separator` | `menu()` | unstated; unstated; #dcdcde / #434347 | **6** on each side; **#00000627 / #ffffff30**; **#0000061f / #ffffff26**, margin 6 above and below | _menus.scss:61-65, :146-148, :68-70 | WRONG | no | items inset and rounded; a separator right on the popover (D #545458). |
| 3.5 | L, D: `list.container.fill` | `list()`, the window's | #fafafb / #222226 | **#ffffff / #1d1d20** | _lists.scss:5-8 `background-color: var(--view-bg-color);` | WRONG | no | lists and tables on the view's own background, as their header already is. |
| 3.6 | L, D: `sidebar.item(SELECTED)`, `SELECTED+HOVER`, `SELECTED+PRESSED`; its text | `roles.selection` | #3584e4 solid, white | **#00000614 / #ffffff1a**, 13 % **#0000061b / #ffffff21**, 19 % **#00000627 / #ffffff30**; text unchanged; radius 9, height at least 36 | _sidebars.scss:134-147, :189-193; no accent in any sidebar rule | WRONG | yes today (accent); it must stop | **the selected sidebar row turns from blue to grey.** |
| 3.7 | L, D: `list.highlight(SELECTED+HOVER)`, `(SELECTED+PRESSED)` | `list()` | the selection | **#3584e452** (32 %), **#3584e463** (39 %) | _lists.scss:83-86, _colors.scss:277-278 | WRONG | yes (accent) | a selected row reacts to the pointer. |
| 3.8 | L, D: `slider.track`, `progress_bar.track` | `foreground_muted` | #929292 | **#0000061f / #ffffff26**; hovered slider 20 % **#00000629 / #ffffff33** | _scale.scss:4, :62-64, _progress-bar.scss:27-28 | WRONG | no | the empty part of both is pale grey instead of mid grey; radius 99. |
| 3.9 | L, D: `slider.thumb` edge and shadow | `slider()` | unstated | 1 px **#0000061a** outside, shadow 0 2px 4px **#00000633** | _scale.scss:31, :51 | WRONG | no | without it the white light-mode thumb has no edge on a white view. |
| 3.10 | L, D: `spinner.fill_color` | `roles.accent.fill` | #3584e4 | **#000006cc / #ffffff**, over a full ring at 15 % of it | adw-spinner-paintable.c:22, :367, :405-407, :432 `gtk_widget_get_color (self->widget, &color);` | WRONG | yes today (accent); it must stop | a text-coloured spinner instead of a blue one. |
| 3.11 | L, D: `scrollbar.track.fill` | `scrollbar()`, the window's | #fafafb / #222226 | **none** at rest; pointer on the bar, the 8 px trough at 10 % **#00000614 / #ffffff1a**; overlay handle edge 1 px white 60 % / RGB(0 0 12 / 95%) x 60 % | _scrolling.scss:47-63, :76-77, _colors.scss:80, :142 | WRONG | no | no opaque strip over the content beside an overlay bar. |
| 3.12 | L, D: `tooltip.border.color` | `border()` | #dcdcde / #434347 | **#ffffff1a** in both | _tooltip.scss:7, _colors.scss:299 `RGB(255 255 255 / 10%)` | WRONG | no | no light frame round the dark bubble in light mode. |
| 3.13 | L, D: `window.frame` and `dialog.panel` outline and shadow | `border()` | 1 px #dcdcde / #434347 | 1 px **#0000000d** outside and 1 px **#ffffff12** inside; window shadows 0 0 14px 5px #00000026, 0 0 5px 2px #0000001a; dialog 0 0 14px 2px #00000608, 0 0 5px 2px #0000061a | _window.scss:3-10, _colors.scss:303, _dialogs.scss:78-82 | WRONG | no | a hairline instead of a grey frame. |
| 3.14 | L, D: inactive `window.title` colour | `window()` | the active colour | **#00000666 / #ffffff80** (text at 50 %) | _header-bar.scss:41-47 `&:backdrop { > windowhandle { filter: opacity(0.5);` | WRONG | no | the title of an unfocused window fades. |
| 3.15 | L, D: `list.header_label` colour; its size and weight | `list()` | body | text at 40 % **#00000652 / #ffffff66** (hovered 70 %, pressed 100 %); 82 % of the size, 700 | _column-view.scss:27-48, _labels.scss:64-67 | WRONG | no | small, bold, grey column titles. |
| 3.16 | L, D: `radio.indicator(PRESSED)` unchecked | missing in `radio()` | rest look | **#00000633 / #ffffff40**, no ring, as the check box | _checks.scss:20-21, :42-44, one rule for both | WRONG | no | a pressed radio button fills. |
| 3.17 | L, D: `text_area.field.fill` | `input()` | text at 10 %, radius 9, focus ring | **#ffffff / #1d1d20**, no radius, no ring of its own | gtktextview.c:1999 `add_css_class (widget, "view")`; _views.scss:1-4, :20-45 | WRONG | no | a text area looks like a document, not like a large entry. (A model rule ties `text_area` to `input`: spec §5.) |
| 3.18 | L, D: `colors.link_visited` | `roles()` | none, so the link colour | **#03519ff5 / #9adaff** | _colors.scss:266 `color-mix(in srgb, var(--accent-color) 80%, var(--view-fg-color))`, computed premultiplied as gtkcsscolor.c:957-969 | WRONG | no (must follow the accent) | visited links differ slightly. |
| 3.19 | D: `switch.thumb(HOVER)` off | `switch()` | #d2d2d2 | **#ffffff**; both thumbs cast 0 2px 4px #00000633 | _switch.scss:29, :36-39 | WRONG | no | the off thumb brightens under the pointer. |
| 3.20 | `monospace.line_height`; `caption.line_height` | `typography()` | 1.21 x size | **1.25** for Adwaita Mono, (965 + 285) / 1000; **1.4** for `.caption` | AdwaitaMono-Regular.ttf at adwaita-fonts 51.0; _labels.scss:69-73 | WRONG | no | code lines half a pixel taller. |
| 3.21 | `card` shadows and outline; `popover.panel.shadows` | `card()`, `popover()` | unstated | card: `EXPANDER_SHADOWS` with the 1 px #00000608 outline; popover: 0 1px 5px 1px **#00000017**, 0 2px 14px 3px **#0000000d** | _misc.scss:206-208; _popovers.scss:19-21 | WRONG | no | the platform's soft shadows instead of each toolkit's. |
| 3.22 | L, D: `sidebar.border`; `status_bar.border` | `sidebar()`, `status_bar()` | 1 px all round | sidebar: only its inner edge, **#00000612 / #0000065c**; status bar: none | _sidebars.scss:21-39, _colors.scss:52, :114; _deprecated.scss:197-199 | WRONG | no | no box round the side pane or the status bar. |
| 3.23 | `button(Flat)`, `toolbar.button`: disabled opacity | `roles.disabled_opacity` | 0.5 | **0.3** unless checked | _buttons.scss:272-274, _colors.scss:311 `$strong_disabled_opacity: 30%` | WRONG | no | disabled toolbar buttons fainter. The model has one disabled opacity per button widget, so this may need a field. |

## 4. Reader values

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source (file, line, quote) | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| 4.1 | `window.title` font: family, size, weight, style (gap map GNOME (11)) | `gnome::gnome_data` (`titlebar_font`), `reader::portal` `title_bar_font`, laid over by `window()` | `org.gnome.desktop.wm.preferences titlebar-font` | **the UI font (`font-name`) in weight 700**; `titlebar-font` only where `titlebar-uses-system-font` is false | _header-bar.scss:213-218 sets only `font-weight: bold`; org.gnome.desktop.wm.preferences.gschema.xml.in:179-186 `titlebar-uses-system-font`, default true, "If true, ignore the titlebar-font option"; neither libadwaita, the GTK files read nor mutter 51.0 src/core/prefs.c reads `titlebar-font`; mutter's own frames are a GtkHeaderBar (src/frames/meta-frame-header.c:117-118) | WRONG | it is the reader | none at the default fonts (both are Adwaita Sans Bold 11). A user who changes only the interface font sees the title keep the old one today. |
| 4.2 | `colors.accent.fill` (gap map GNOME (12)) | `GnomePortalData::accent` | the portal's colour as given | (a) the nearest of nine named accents by OKLCh hue, with white text; (b) as given | (a) adw-settings-impl-portal.c:124-141, adw-accent-color.c:159-199, adw-style-manager.c:160-161; (b) GNOME's portal sends exactly those nine: xdg-desktop-portal-gnome 51.0 src/settings.c:206 `adw_accent_color_to_rgba (color, &color_rgba);` | CHOICE | it is the reader | **(a) is better, and changes nothing on GNOME** (checked: each of the nine snaps to itself). It matters only where another portal backend answers, e.g. Breeze's #3daee9 would become blue #3584e4; white text on a free accent has no guaranteed contrast. Low priority. |
| 4.3 | the accent where the portal gives none | `GnomePortalData::accent` | the preset's blue | gsettings `org.gnome.desktop.interface accent-color`, an enum of the nine | adw-settings-impl-gsettings.c:53-59, :151-154; schema :314-315 | WRONG | it is the reader | a GNOME user whose portal does not answer keeps blue controls. Not in the backlog. |
| 4.4 | dark mode and `GTK_THEME` | `color_scheme_is_dark` | portal, then gsettings | the same: libadwaita takes the portal's, then the setting's | adw-settings-impl-portal.c:110-122, adw-settings-impl-gsettings.c:39 | RIGHT | it is the reader | none: the reader agrees with libadwaita. That `detect` reads `GTK_THEME` first is the odd one out. Whether libadwaita honours `GTK_THEME` at all was not read. |

## Counts

Rows, and in brackets the single values they cover (one key in one scheme).

| part | WRONG | RIGHT | NO SOURCE | CHOICE | FIXED ALREADY | all |
|---|---|---|---|---|---|---|
| (1) disputed | 30 (66) | 1 (2) | 3 (6) | 3 (7) | 18 (42) | 55 (123) |
| (2) uncited | 12 (18) | 36 (77) | 3 (4) | 4 (5) | 0 (0) | 55 (104) |
| (3) found on the way | 23 (58) | 0 (0) | 0 (0) | 0 (0) | 0 (0) | 23 (58) |
| (4) reader | 2 (2) | 1 (1) | 0 (0) | 1 (1) | 0 (0) | 4 (4) |

Every `(uncited)` key is in part 1 or part 2. Keys that are both disputed and uncited are in part 1 only. The five
comments that repeat a key inside a function (`button`, `list`, `link`, `menu`, `tab`) are covered by the key's row.
`splitter.hover_color` (two comments at `frame`) and `slider.thumb_hover_color` are still called uncited in comments,
but the value comes from a cited field: only the comment is stale.

## Backlog questions this answers

- *The focus ring's keyboard rule on GNOME*: a text field shows its ring after a click too: `focus-ring($focus-state:
  ':focus-within')` (_entries.scss:17) does not ask for `:focus-visible`, which is the mixin's default (_drawing.scss:12).
- *Dialog: vertical placement*: centred both ways, `sheet_y = round ((height - sheet_height) * 0.5)`
  (adw-floating-sheet.c, `adw_floating_sheet_size_allocate`).
- *The check box's and the radio button's ring*: round the box of indicator and label, radius 9, as the backlog says
  (_checks.scss:3-13); a model question, no value of the preset is wrong. The same holds for the palette entries of
  *0.8.0's platform units* (pre-mixed fills, status text contrast): they have no libadwaita value to check.
- *A submenu arrow's size*: 16 px at 30 % opacity (_menus.scss:158-162).
- *The mixed check box's mark*: a 12 x 4 bar with round ends in the 14 px canvas (assets/dash.svg), in the checked
  box's fill and colour (_checks.scss:52-60, :79-81).
- *A drop-down's highlighted row*: the menu's 10 % layer (_menus.scss:199-203).
- *The gap map's two GNOME bullets*: (1) 1.25, (2) 1.26, (3) 1.27, (4) fixed, (5) 1.28, (6) 1.29, (7) 1.30, (8) 1.31
  and 1.32, (9) 1.34, (10) 1.7, (11) and (12) part 4; second bullet: spinner 1.34, separator width and segment radius
  fixed, `:1061`'s reason below.

## Wrong `docs/platform-facts.md` cells (GNOME column)

| § | row | the cell says | the source says |
|---|---|---|---|
| 2.1.3 | `background_color` to `selection_text_color`, `shadow_color`, `link_color`, `muted_color` | "(Adwaita CSS)", no value | the values of part 1; `shadow_color`: none |
| 2.1.3 | `selection_inactive_background`, `_text_color` | none, ":backdrop CSS state handles this" | no `:backdrop` rule touches a selection; a view's stays, a text selection turns to the text at 10 % (_common.scss:64-71) |
| 2.1.3 | `text_selection_background`, `_color` | <- `selection_background`, `selection_text_color` | accent at 30 %, text colour kept |
| 2.1.4 | all but `info_*` | no value | part 1 and the builder's cited values |
| 2.2 | `inactive_title_bar_text_color` | none | the title at 50 % (_header-bar.scss:41-47) |
| 2.2 | `title_bar_font.*` | `titlebar-font` gsetting | `font-name` at weight 700 |
| 2.2 | `border.color` | "window border" | black 5 % outside, white 7 % inside |
| 2.3, 2.24, 2.25 | `font` | <- `defaults.font` | weight 700 |
| 2.3 | `min_width` | none | 50 (text), 34 (icon) |
| 2.3 | `icon_text_gap` | 8 | 6 |
| 2.5 | `label_gap` | 8 | 4 |
| 2.5 | `border.line_width` | <- default (1) | 2 |
| 2.6 | `background_color`, `hover_background`, `separator_color` | no value | popover fill; text at 10 %; at 15 % |
| 2.6 | `border.corner_radius` | "items are rectangular" | 9 |
| 2.6 | `icon_text_gap` | 8 | 6; GTK shows no icon beside an item's text |
| 2.7 | `background_color`, `font.color`, `border.color` | no value | #000006cc, white, white 10 % |
| 2.7 | `border.shadow_enabled` | box-shadow | none |
| 2.7 | `max_width` | none, preset 360 | 50 characters |
| 2.8 | `groove_width` | "8 + margins" | 24 |
| 2.8 | `track_color`, `thumb_color`, `thumb_hover_color` | no value | none; 20 %; 40 % |
| 2.9, 2.10 | `track_color` | <- `muted_color` | text at 15 % |
| 2.9 | `tick_mark_length` | none, no ticks | 6 |
| 2.10 | `min_width` | 80 | 150 (80 is the vertical bar's height) |
| 2.10 | `border.corner_radius` | <- default | 99 |
| 2.11 | `item_gap` | 0, "sets no margin" | 8; the margin is at _notebook.scss:181-184 |
| 2.11 | `min_width`, `min_height` | none; 30 | 54; 37 |
| 2.11 | `border.padding_vertical` | 3 | 3 above, 4 below |
| 2.12 | `selection_background`, `_text_color` | <- the selection | text at 10 %; text colour |
| 2.12 | `hover_background`, `border.*` | no value; default border | 7 %; the inner edge only |
| 2.14 | `border.color`, `line_width` | <- default | none |
| 2.15 | `alternate_row_background` | "even row" | none |
| 2.15 | `hover_background`, `header_font` | no value; default | 4 %; 82 %, 700, text at 40 % |
| 2.15 | `header_hover_background`, `header_active_background` | not read | none: only the title's colour changes (_column-view.scss:37-48) |
| 2.18 | `line_color` | no value | text at 15 % |
| 2.20 | all four | 6, 12, 12, 18 "(measured)" | no measurement is on file; stylesheet values in part 2 |
| 2.22 | `background_color`, `border.color` | no value | #fafafb / #36363a; as the window's |
| 2.23 | `min_diameter`, `stroke_width` | none, icon-based | 16; diameter / 8 (AdwSpinner) |
| 2.25 | `separator_width`, `disabled_opacity` | none | 1; the group's fill at 50 %, its labels at 30 % |
| 2.27 | `header_height` | 50 | 54 with the row's padding |
| 2.29 | `border.*` | <- `input.border` | none: a text view is a `.view` |
| 1.4.5 | spacing | "no abstract spacing scale" | right |

## Other things found

- `lay_accent_over` must also set the link (standalone colour), the visited link, and the selection at 25 % and 30 %,
  or the fixed values revert or freeze on a live desktop.
- `row_foreground`'s doc comment splits the window text in two only because of #2e3436; after row 1.1 one field is enough.
- The "Checked" rule order of `tab` lets the selected fill cover the hover layer (row 2.2).
- `progress_bar.progress` and `slider.active_track` state no corners; libadwaita's are 99.
- `SWITCH_TRACK_RADIUS` 14 is more than half the 26 px track; both draw the same pill.

## Not verified

- Dark hovered link #ccedff (1.4): computed through GTK's unclamped conversion; needs a render.
- `tooltip.max_width` (2.22): about 496 px from the font file; needs a GTK probe.
- How each connector draws an unstated property (alternate rows, dialog height, icon sizes): not run; "visible effect"
  is derived from the values, not from screenshots.
- Whether GNOME apps in other toolkits honour `titlebar-font`; whether libadwaita reads `GTK_THEME`.
- GNOME's marks for a search match and a misspelled word: not looked up.
- mutter was read in three files only (`prefs.c`, `frames/main.c`, `frames/meta-frame-header.c`).

## Measured in December 2026

Errors of the 0.8.3 preset that no row above holds. The column *source* names the row of [measured/gnome-rows.md](measured/gnome-rows.md).
What the same measurements correct in the rows above stands in [measured/gnome.md](measured/gnome.md), its rows R, which beat them.

| # | home | today | measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E1 | `slider.track` | 10 high, no corners | 4 high, radius 2 | GN-43 | WRONG | G2 |
| E2 | `button.body` Primary, HOVER / PRESSED | the accent, unchanged: the Primary rule comes after both states and wins | accent + #ffffff1a hovered, accent + #00000633 pressed | GN-38; sheet `button_suggested__{hover,pressed}` | WRONG | G1 |
| E3 | `window.frame_maximized` | the normal frame: corners 15, 1 px line | square, no line, no shadow (full screen the same) | GN-67 | WRONG | G2 |
| E4 | `window.frame` when inactive | the active look | rgba(0,0,0,0.08) blur 10 spread 5; rgba(0,0,0,0.05) spread 1. gnome.md 3.13 has only the active layers | GN-64 | WRONG | G2, K4 |
| E5 | `menu.panel` corners, shadows | unstated | radius 15; #0000000d spread 1, #00000017 blur 5 down 1 spread 1, #0000000d blur 14 down 2 spread 3. gnome.md 3.21 names only the popover | GN-47 | WRONG | G2, K4 |
| E6 | `segmented_control.segment(SELECTED)` shadows | unstated | #00000612 blur 3 down 1 spread 1, #00000608 blur 6 down 2 spread 2 | GN-83.7 | WRONG | G2, K4 |
| E7 | `segmented_control.separator` | 1 px, always, no length | 1 x 22, in the 3 px gap; none beside a selected, hovered or pressed segment | GN-83.7 | WRONG | G2, K1 |
| E8 | `segmented_control.disabled_opacity` | 0.5 for all | labels 0.3; track and selected fill at half; no shadow | sheet `toggle_group__disabled` | WRONG | G1 |
| E9 | `window.title_bar.fill` | #ffffff / #2e2e32 | a header bar in an `AdwToolbarView` has no fill: the window's #fafafb / #222226 shows. A header bar outside that view was not compared here | GN-20; sheet `header_window__rest` L, D | WRONG | G1, a decision |
| E11 | `button.body`, `label` for `ButtonVariant::Destructive` | unstated | fill #c3000026 / hover #c3000033 / pressed #c3000059 L; #ff938c26 D at rest; text #c30000 L, #ff938c D | GN-38; sheet | UNSTATED | G1 |
| E12 | `colors.scrim` (`None`) | unstated | #00000624 L, #00000680 D | GN-14; dialog: `alert` D | UNSTATED | G2 |
| E13 | `card.container` HOVER, PRESSED, ring | unstated | #00000608 / #ffffff0a, #00000610 / #ffffff14; ring 1 px outside, radius 13 | GN-53, GN-83.14, GN-15 | UNSTATED | G1 |
| E14 | `menu_bar.item` hovered or open | unstated | fg 10 % | GN-83.14 | UNSTATED | G1 |
| E15 | `window.caption_button`, `caption_icon` | unstated | a 24 px circle in a 34 box, fg 10 / 15 / 30 %; icon 8 x 8 at 0.8 | GN-19, GN-65, GN-84.9 | UNSTATED | G2 |
| E16 | `window.tiled`, `fullscreen_title_bar` | unstated | tiled: square, one 1 px #0000061f line, no shadow; full screen: the header bar stays | GN-67 | UNSTATED | G2 |
| E17 | dialog's response buttons | unstated | 120 x 44, radius 12 (the preset's button: 34, radius 9), sharing the row evenly | GN-56 | UNSTATED | G2, K6 |
| E18 | `toolbar.separator` | unstated | 1 x 34, fg 15 % | GN-51 | UNSTATED | G2 |
| E19 | `tab.close_button` | unstated | 24 px, fills fg 7 % / 16 %, icon 8 x 8 at 0.8 (AdwTabBar) | GN-46, GN-83.14 | UNSTATED | G2 |
| E20 | `sidebar` item gap, icon, header | unstated | rows 2 apart; icon 16 at 14, label 12 after it; section header Bold 11 | GN-50, GN-83.11 | UNSTATED | G2, K6 |
| E21 | `list` icon size, inset, gap; sort arrow | unstated | 16, 14, 12; arrow 10.2 x 6.2 at opacity 0.128 L / 0.16 D | GN-83.11, GN-49 | UNSTATED | G2, K6 |
| E22 | the spin field's buttons, `wheel_steps` | unstated | two 33 x 34 buttons, minus then plus, 1 px fg 10 % lines; a wheel notch steps by 1 | GN-39, GN-23, GN-83.21 | UNSTATED | G2, K6 |
| E23 | `timings.spin_repeat_*`, `key_repeat_*` | unstated | 500 / 50 ms; 500 / 30 ms. The parked facts' 250 ms is wrong | GN-84.11, GN-84.12 | UNSTATED | G2 |
| E24 | `timings.scrollbar_auto_hide_ms` | unstated | about 2000 ms, then a fade of about 870 ms | GN-84.19 (GN-26 gave about 2.5 s under load) | UNSTATED | G2 |
| E25 | `timings.double_click_ms`, `drag_threshold_px`, `long_press_clicks` | unstated | 400, 8, true | GN-1, GN-24 | UNSTATED | G3 |
| E26 | `typography.mnemonic_underline`, `mnemonic_line` (open entry "limits, 2026-12-23", no unit) | unstated | on Alt after 300 ms, gone at the release; Bold 11: 1.36 px at baseline + 1.5; regular 11: 1 px at + 1 | GN-35, GN-84.14, GN-11 | UNSTATED | G2, K7 |
| E27 | `typography.font_whole_pixels` | unstated | false | GN-7 | UNSTATED | G2 |
| E28 | the focus ring's transition | unstated | 200 ms, moving in from 3.4 px outside | GN-84.13 | UNSTATED | G2, K5 |
| E29 | `Contrast::High` beyond gnome.md 1.37 | unstated | a 1 px fg 50 % inset line also on spin button, progress trough, hovered or pressed flat button, highlighted menu item, selected side bar row, toolbar buttons with a fill; spin button's inner lines at 50 %; a destructive button's line #c3000080; a suggested button has none; a line in a title bar button; a sort arrow 36 %, a submenu's arrow 80 % of the text | GN-4, GN-88; sheet `_hc_` (open entries "GNOME GN-46", no unit) | UNSTATED | G3 |
| E30 | `switch.show_state_glyphs`, from `org.gnome.desktop.a11y.interface show-status-shapes` | unstated | off by default; on: a 2 x 12 bar and a 10 x 10 ring, stroke 2 | GN-83.24, GN-84.22 | UNSTATED | G3, a new reader line |
| E31 | `calendar` | unstated | 285 x 229, 1 px fg 15 % frame, other month fg 30 %, selected day accent 37 x 24 radius 9 | GN-61, GN-83.15 | UNSTATED | G2 |
| E32 | `rich_text` | unstated | no lists, no quotes, block spacing 0; `<tt>` draws fontconfig's monospace, not Adwaita Mono | GN-62, GN-83.16 (backlog 5481) | UNSTATED | G2 |
| E33 | `tab.scroll_arrow` icon | unstated | `pan-start-symbolic` / `pan-end-symbolic` | GN-77 (open entry, no unit) | UNSTATED | G2 |
| E34 | `layout.context_menu_dismissal`, `popup_placement`, `raster_rule`, `overlay_dialog_placement`; `motion_tokens.theme_change` | unstated | measured in those rows; the change of scheme is instant. `popup_placement`, `raster_rule` and `overlay_dialog_placement` are not taken: at most one device pixel | GN-84.8, GN-70, GN-14, GN-84.10 | UNSTATED | G2, K6 |
| E35 | `interaction` of menu, drop-down, list, side bar; the splitter's grab area | unstated | measured in those rows; the grab area is 7 / 13 px | GN-27, GN-28, GN-29, GN-83.6, GN-83.19, GN-83.23, GN-89 | UNSTATED | G2, K8 |
| E36 | spinner arc width at other sizes (1.34) | the 16 px width at every size in gpui | an eighth of the diameter: 2, 4, 8 at 16, 32, 64 | GN-57 | WRONG | G2, K2 |
| E37 | table cell padding (2.18) | the list's 2 | 8 above and below, rows 34 | GN-49 | WRONG | G2 |
| E38 | overlay scroll bar at rest (2.20) | 8 wide | handle 3 wide at rest, 8 under the pointer; bar 11 and 24 | GN-26, GN-84.19 | WRONG | G2 |
| E39 | `menu.item` height (2.30) | exactly 32 | at least 32: 32, 32, 36 at text scale 1, 1.5, 2 | GN-83.1 | WRONG | G2 |
| E40 | `dialog` greatest width (2.43) | 372 at every text scale | 372, growing with the text scale | row 2.43 | WRONG | G2 |

### Read on 1 January 2027: the settings of Cinnamon, MATE, Xfce and LXQt (G4)

One verdict per desktop and setting: `stated` with the key and its source, or `unstated` with the reason. Sources are the
desktops' published schemas and default files alone, at these commits: linuxmint/cinnamon-desktop e86a7cbd,
linuxmint/cinnamon 37aa93dd, linuxmint/cinnamon-settings-daemon 27c16fca, mate-desktop/mate-desktop cf8cb446,
mate-desktop/mate-settings-daemon 8e9a034c, xfce-mirror/xfce4-settings 6dd41305, lxqt/lxqt-session 021807d5. No
program's code was read. None of the keys is of `org.gnome.desktop` or of the portal's `org.freedesktop.appearance`, so
whether a portal sends their changes on is not stated by a schema; the desktop's own monitor command does. What the
settings daemons of Cinnamon, MATE and Xfce write was then measured (GN-87, E110 to E115 below), and what LXQt's session does on 2 January (GN-96, E149 to E152 below).

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E41 | Cinnamon: text scale | the default | `org.cinnamon.desktop.interface text-scaling-factor`, a double from 0.5 to 3.0, default 1.0: "Factor used to enlarge or reduce text display, without changing font size." Needs a monitor command: `gsettings monitor org.cinnamon.desktop.interface text-scaling-factor` (its lines: E114) | cinnamon-desktop, `org.cinnamon.desktop.interface.gschema.xml.in` | stated | G4 |
| E42 | Cinnamon: high contrast | the default | no usable key. `org.cinnamon.desktop.interface high-contrast` is there and its summary is "not currently used". High contrast is a change of `gtk-theme` and `icon-theme`, whose old values go to `gtk-theme-backup`, `icon-theme-backup` ("used to store the current theme when enabling high contrast"). The theme's name is not in the schema, so it gives no test | the same file | unstated | - |
| E43 | Cinnamon: does X11's font size hold the text scale | not marked | **yes**: the daemon writes `Xft.dpi` and the X setting `Xft/DPI` as 96 x the factor: 96 at 1.0, 120 at 1.25, 144 at 1.5, 48 at 0.5, 288 at 3.0, at once at each change and at its start. A scale taken from the key is to be marked `x11_font_text_scale` | GN-87.1 (cinnamon-settings-daemon 6.8.5). No schema says it: `org.cinnamon.settings-daemon.plugins.xsettings.gschema.xml.in.in` has no font resolution key | stated | G4 |
| E44 | MATE: text scale | the default | no text scale of its own. What makes text larger is the font resolution: `org.mate.font-rendering dpi`, a double, default 0.0: "The resolution used for converting font sizes to pixel sizes, in dots per inch." As a scale: dpi / 96; 0.0 is the default and states no resolution, so it gives no scale; X11's fonts then have the X server's own resolution (E111). Needs a monitor command: `gsettings monitor org.mate.font-rendering dpi` (its lines: E114). `org.mate.interface window-scaling-factor` is the window's scale, not the text's | mate-settings-daemon, `org.mate.font-rendering.gschema.xml.in`; mate-desktop, `org.mate.interface.gschema.xml` | stated | G4 |
| E45 | MATE: high contrast | the default | no key for it in any schema of the two packages (searched: contrast). A high contrast theme is a name in `org.mate.interface gtk-theme`; the schema names none | the same files | unstated | - |
| E46 | MATE: does X11's font size hold the text scale | not marked | yes, measured: `Xft.dpi` is 144 at 144.0, 120 at 120.0 (times the window's scale, E111). By what the key is, too: it is the resolution X11's fonts are turned into pixels with, there is no second factor beside it. A scale taken from it is to be marked `x11_font_text_scale` | `org.mate.font-rendering.gschema.xml.in`, the description of `dpi`; GN-87.3 | stated | G4 |
| E47 | Xfce: text scale | the default | channel `xsettings`, property `/Xft/DPI`, an integer, default 96, which the query prints in a fresh profile too; as a scale DPI / 96. -1 is a value it can hold and no resolution (E112). Needs a monitor command: `xfconf-query -c xsettings -p /Xft/DPI -m` (its lines name no value: E115). `/Gdk/WindowScalingFactor`, default 1, is the window's scale | xfce4-settings, `xfsettingsd/xsettings.xml`; GN-87.4 | stated | G4 |
| E48 | Xfce: high contrast | the default | no property for it in the channel's file. A theme is a name in `/Net/ThemeName` (default Adwaita) | the same file | unstated | - |
| E49 | Xfce: does X11's font size hold the text scale | not marked | yes, measured: `Xft.dpi` is 120 at 120, 144 at 144, and the window's scale is not in it (E113). The property is X11's font resolution itself ("Default values for the X settings registry"). A scale taken from it is to be marked `x11_font_text_scale` | the same file, its head; GN-87.4, GN-87.5 | stated | G4 |
| E50 | LXQt: text scale | `[Font] dpi` of `session.conf`, over 96 | **no setting that enlarges its programs' text.** `session.conf` has `dpi` in the section `[Font]`, default 96, and nothing was seen to follow it: at 96, 120 and 144 the session writes the same, its programs get the same environment, and the text of a Qt, a GTK 3 and a GTK 4 program is the same size. LXQt's own dialog does not show that key and does not write it; its "Resolution (DPI)" goes to fontconfig (E150), which those programs' text does not follow either. "The global scaling under X11" the README speaks of is the windows' scale (E151). Where the file lies and how it is read: E149 | GN-96.2, GN-96.3, GN-96.6; lxqt-session, `config/session.conf`, `README.md` | unstated | G4 |
| E51 | LXQt: high contrast | the default | no key for it in `lxqt.conf` and `session.conf` | lxqt-session, `config/` | unstated | - |
| E52 | LXQt: does X11's font size hold the text scale | marked | **no**: the session writes no `Xft.dpi` and no X settings, with any `dpi` in any of its files. A scale taken from `[Font] dpi` and marked `x11_font_text_scale` would be a scale that is in no X11 font size. What else puts an `Xft.dpi` there: E152 | GN-96.2 | stated | G4 |
| E53 | other things these schemas state | - | Xfce: `/Net/DoubleClickTime` 400, `/Net/DoubleClickDistance` 5, `/Net/DndDragThreshold` 8, `/Net/CursorBlinkTime` 1200, `/Gtk/FontName` "Sans 10", `/Gtk/DecorationLayout` "menu:minimize,maximize,close". LXQt: `doubleClickInterval` 400, `wheelScrollLines` 3, font "Sans,11". Cinnamon and MATE: `enable-animations`, default true, in their `interface` schemas; Cinnamon's font default "Sans 9" | the same files | stated | - |

### Measured on 1 January 2027: GNOME's open fields (GN-85), and the verdicts of the named entries

GN-85 is a black-box run on this machine: GTK 4.24.2, libadwaita 1.10.0, PyGObject, a private Xvfb with no window manager,
GNOME's settings set by hand as in `gnome-black-box.md`'s runs. Widgets are shown through the public API; sizes, render nodes,
pixels and real pointer input (XTEST) are read back. Light was run twice, with equal logs and equal render nodes; dark and
text scale 1.5 once each. No source or style sheet was opened. Rows that name only a GN number are verdicts on the December rows.

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E54 | `popover.arrow` | unstated; GN-55 "a cairo node" | a right-angled triangle **24 wide at the panel, 12 high**, its sides at 45 degrees, its tip a point that touches the anchor's edge; in the panel's own fill (#ffffff, #36363a), with no line and no shadow of its own: the panel's 1 px shadow line stops at its foot. So the panel stands 12 from the anchor. Above, below and beside the anchor the same, turned; it is there by default (`has-arrow` true) | GN-85, tests `popover` L (2), D; the node drawn at 8 times its size, its width read row by row: 1 px narrower at each side per px, 24 at the panel | stated | G2, K4 |
| E55 | a tooltip's greatest width | unstated | text wraps at **50 times the width of a digit** in the tooltip's font, plus 10 on each side: windows 464 to 471 wide at Adwaita Sans 11 (a digit 9.0: 50 x 9 + 20 = 470), 719 to 721 at text scale 1.5 (a digit 14.0: 720). So about **470 at text scale 1**, growing with the text. A single word with no break is not wrapped: 300 letters n gave a window of 2622. That it is 50 digits is read off these two sizes, not stated by GTK | GN-85, test `tooltip` at text scale 1 (2) and 1.5: five texts each. GN-22's 468 agrees | stated | G2 |
| E56 | a toast's shadow (O5 of `measured/gnome.md`) | the popover's, named as unread | **two layers**, not the popover's: #00000612 blur 3 down 1 spread 1, and #00000608 blur 6 down 2 spread 2; the same in the dark. With it: fill #505053 in both schemes, 46 high, corners 23 (fully round), white Bold 11 text, a button 34 high in white 10 % with corners 9 | GN-85, test `toast` L (2), D. The layers are those of E6's selected segment | stated | G2, K4 |
| E57 | `timings.drag_rule`, `drag_threshold_px` (E25; limits L181) | the distance 8 (E25), no rule | **per axis**: a drag starts once the pointer is **more than 8** from the press along x or along y. (8, 0), (0, 8), (7, 7) and (8, 8) start nothing, (9, 0), (0, 9), (9, 9), (-9, 0) do. The sum of both axes plays no part: (8, 8) is 16 | GN-85, test `dragapi`: `gtk_drag_check_threshold` over 0 to 14 on both axes at thresholds 5, 8, 12; test `dragreal`: 14 real drags of a `GtkDragSource` | stated | A1, G3 |
| E58 | a table's rows: `list.rows_end_at_last_column` (limits, design run 15) | unstated | **at the last column's far edge**, left to right and right to left: two columns of 120 in a view of 600 give rows, selection and header 0 to 240, and right to left 360 to 600. So as KDE: no platform row asks for rows that run on. A column set to expand fills the view | GN-85, test `columnview`: a `GtkColumnView` with fixed column widths; the expanding columns: GN-49's sheet `columnview` | stated | G2 |
| E59 | `menu.section`, `menu.section_label` (sweep O4) | unstated | label Bold 11 at opacity 0.55, the box **26 high**: 4 above and below the 18 px line, text **32** from the item's edge; the item's own label stands at 12. Under a heading the first item follows with no gap; above it, from the second section on, the 1 px separator with 6 above and below | GN-85, test `menu`; GN-47 | stated | G2 |
| E60 | `calendar.popup` (KDE K241) | unstated | GTK and libadwaita have no date field, so no popup of their own. A `GtkCalendar` put in a `GtkPopover` stands on the popover's panel: #ffffff, #36363a, corners 15, its three shadows, 8 of padding round a calendar of 283 x 227 that there draws no frame and no fill of its own | GN-85, test `calendar` L, D; the widget classes of both libraries, 167, hold `GtkCalendar` as the only date widget | stated | G2 |
| E61 | `spinner.arc_motion`, `period_ms` (sweep O11, backlog 385) | unstated | the arc's length from **2.4 to 103.5 degrees**; grows in about 400 ms, shrinks in about 550, rests about 600, cycle about 1.6 s; one turn of the trailing end 1170 ms (306.8 degrees a second: 360 / 306.8 = 1.173 s) | GN-84.15 | stated | K2, G2 |
| E62 | `progress_bar.indeterminate_motion`, `indeterminate_period_ms` | unstated | slides to and fro, the block 20 % of the trough, at about 130 px a second: about 3.1 s there and back at a width of 240. It is a speed, not a time | GN-84.17 | stated | K2, G2 |
| E63 | a checked box hovered (backlog 55) | stated | a 10 % layer over the accent fill; an unchecked box's ring at 20 % | row 1.43 | stated | - |
| E64 | `colors.spelling_error` (backlog 2502) | unstated | #e01b24, a **straight** line 1 px thick, 2.5 below the baseline; the same colour in the dark. It is libspelling's in `GtkSourceView`; GTK's own text widgets check nothing | GN-83.25 | stated | G2 |
| E65 | `tooltip.glides`, the next tooltip's delay (backlog 2540, limits L175) | unstated | false: one goes, the next appears in its own place, 61 ms after the pointer's last move onto the neighbour (browse mode; GN-92.12 refines GN-84.3's 75). A tooltip has no time-out | GN-92.12, GN-84.3, GN-21 | stated | G2 |
| E66 | `layout.overscroll` (backlog 2589, limits L43) | unstated | false: the value stops at the end and no content is pulled. What shows is a glow at the edge, up to 50 px, gone about 600 ms after the last event; the model has no field for it (a limit, spec 2.1). Kinetic scrolling runs out to the end | GN-84.18 | stated | G2 |
| E67 | message, tag, badge, breadcrumb, key cap (backlog 4148) | unstated | message: `AdwBanner`, 46 high, #d4d4d7 / #3d3d42. Badge: only the view switcher's, 14 x 13, accent, Bold 6.6 white. Key cap: `GtkShortcutLabel`, radius 6, fg 10 %, 2 px line #00000612 at the foot. Tag and breadcrumb: unstated, neither library has such a widget | GN-60; GN-85, the class list | stated | G2 |
| E68 | `layout.scroll_chaining` (backlog 4741) | unstated | true, and at once: the first notch past the inner end moves the outer view | GN-25 | stated | G2 |
| E69 | `layout.scroll_edge_fade` (limits L96) | unstated | false: no fade by default. An application can ask for one by a style class (a 1 px line and 4 px of gradient) | GN-83.9 | stated | G2 |
| E70 | `typography.composition_underline` (limits L97) | unstated | **none** through the session's input method (IBus, Hangul): the text is drawn plain in the text colour. GTK's own simple method (Ctrl+Shift+U) draws 1 px in the text colour. Taken for the field: no line, since the session's method is what GNOME's users have | GN-75 | stated | G2 |
| E71 | `switch.show_state_glyphs` (limits L105) | unstated | off by default, on by `org.gnome.desktop.a11y.interface show-status-shapes`, which the portal sends on; the two marks as E30 gives them | GN-83.24, GN-84.22 | stated | G3 |
| E72 | maximized, tiled, full screen (limits L214) | stated wrong | maximized and full screen square, no line, no shadow; tiled square with one 1 px #0000061f line; the header bar stays in full screen | GN-67 (E3, E16) | stated | G2 |
| E73 | control sizes (limits L215) | unstated | no size classes. What libadwaita's documentation lists for a button changes its shape: `.pill` 44 high, corners 22, 32 of room at each side against the normal 34, 9 and 17; `.circular` 34 x 34, round, for an icon. Both keep the text at Bold 11 | GN-85, test `sizes`; libadwaita's documentation, *Style Classes* | stated | A1, G2 |
| E74 | reduced motion (limits L218) | the crate stops every motion | GTK's short fades go on (switch 257 to 294 ms, check mark 227 to 242, hover), the spinner turns on, the busy bar moves. So `ignores_motion` for the spinner and the busy bar | GN-31, GN-84.15, GN-84.17 (the last two with `enable-animations` false) | stated | G2 |
| E75 | `input.field` focus: how long an entry's ring stays after its last key | unstated | [unknown]: a clicked entry's ring is there at 0.6 s and after 4 s with no key pressed, `focus-visible` False, and typing ten letters raised no `focus-visible` change; the caret tests kept the caret's nodes alone, so the ring after the last key is in no capture. Stated: shown after a click too, and no time of its own | GN-32, GN-34, GN-74 | unstated | G2 |

### Measured on 1 January 2027: what the settings daemons of Cinnamon, MATE and Xfce write (GN-87)

The daemons of Arch's packages, run on a private Xvfb with a session bus and a home of their own; `Xft.dpi` is what `xrdb
-query` prints, the X settings what `dump_xsettings` prints (`Xft/DPI` there is 1024 times the resolution). Raw readings:
[measured/gnome-rows.md](measured/gnome-rows.md), GN-87. No program's code was read. LXQt's session: GN-96, below.

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E110 | Cinnamon: the window's scale in X11's font size | not read | in both as a second factor: at window scale 2 `Xft.dpi` is 192, 240, 288 at text scales 1.0, 1.25, 1.5, and `Gdk/UnscaledDPI` keeps the text's part alone (96, 120, 144 times 1024). The daemon takes the window's scale from the compositor's `legacy-ui-scaling-factor`, not from the key `org.cinnamon.desktop.interface scaling-factor`, which alone changes nothing. So a text scale read back from `Xft.dpi` would hold the window's scale | GN-87.2; the compositor was a stand-in that answers its D-Bus call, not Muffin | stated | G4 |
| E111 | MATE: `dpi` 0.0, and the window's scale | 0.0 as "no resolution" | at 0.0 the daemon writes the X server's own resolution: `Xft.dpi` 96 on a server of 96, 120 on one of 120. `org.mate.interface window-scaling-factor` 2 doubles it: 192 at 0.0 (server 96) and at 96.0, 240 at 120.0, 288 at 144.0; `Gdk/UnscaledDPI` keeps the undoubled value | GN-87.3 | stated | G4 |
| E112 | Xfce: `/Xft/DPI` with no number of the user's | the property's default 96 | never set, or reset: the query prints `96`, exit status 0, and `Xft.dpi` is 96. Set to -1: the query prints `-1`, exit status 0; the daemon writes **no** `Xft.dpi`, and the X setting is 97280 (95 x 1024), on servers of 75, 96, 120 and 192 alike. So -1 is no fault and states no scale. Which of the two Xfce's own dialog writes with "custom DPI" off was not seen: the dialog was not run | GN-87.4 | stated | G4 |
| E113 | Xfce: the window's scale in X11's font size | not read | no: with `/Gdk/WindowScalingFactor` 2, `Xft.dpi` stays 96 at 96 and 144 at 144 | GN-87.5 | stated | G4 |
| E114 | the lines of `gsettings monitor` (Cinnamon, MATE) | not read | one line per change, `<key>: <value>`: `text-scaling-factor: 1.25`, `dpi: 144.0`; with and without the key's name in the command. Nothing is printed at the start. A first write of the default's own value prints a line too | GN-87.6 | stated | G4 |
| E115 | the lines of `xfconf-query -m` (Xfce) | not read | at the start `Start monitoring channel "xsettings":` and an empty line; then one line per change, `set: /Xft/DPI`, **without the value**; with `-v` `set: /Xft/DPI (144)`. A reset to the default prints `set:` too. Writing 96 over the default 96 prints nothing. An unknown property in a query: `Property "/No/Such" does not exist on channel "xsettings".`, exit status 1 | GN-87.4, GN-87.6 | stated | G4 |

### Read on 1 January 2027: what the preset left unstated (A4)

Measured, from the dumps of December: [measured/gnome-rows.md](measured/gnome-rows.md), GN-91; E120
to E133 say part by part what those rows and the older ones give the preset. E116 to E119 come from two other places
that were not read for this file yet: the vectors `native-theme/tests/vectors/adw_standalone.tsv`, made with
libadwaita 1.10.0 and GTK 4.24.1, and the gap map, `docs/todo_v0.7.1_model-completeness-gap-map-gnome.md` on `v0.8.0-rc1`
at `78ee0efd`, which cites libadwaita 1.10.0 and GTK 4.24.1 for each of its rows.

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E116 | `colors.{error,warning,success,info}.standalone` | unstated | libadwaita has one beside each status's background: that colour through its standalone rule, for text and icons on a window's or a view's background. The preset's port of the rule gives the vectors' results, of the status backgrounds too (group 3: #e01b24, #e5a50a, #2ec27e light, #c01c28, #cd9309, #26a269 dark); the error's is E11's measured #c30000 / #ff938c. Libadwaita has no information colour: the preset's is the accent, and its standalone colour the accent's (1.3) | `adw_standalone.tsv`; gap map GN-1.269; GN-38 | UNSTATED | A4 |
| E117 | `colors.find_highlight` | unstated | none: GTK's text widgets mark no found text of their own; an editor's comes from GtkSourceView's own scheme files | gap map C17, GN-SF08 | no such part | A4 |
| E118 | `transition` of the radio button, the toggle group, the slider; `motion_tokens` | the radio's "not read" (measured/gnome.md R2) | check boxes and radio buttons are one rule: fill and line over 200 ms, on E142's curve, as the check box. A toggle group's toggle: the same time and curve. A slider's groove and filled part: the same. libadwaita has no named speeds: each part states its own time | gap map GN-1.64, GN-1.106, GN-1.249, GN-3.18 | UNSTATED | A4 |
| E119 | `menu.icon` | size 16 alone | a menu's item that has a text shows no icon | gap map GN-1.285; 2.31 | stated | A4 |
| E120 | the texts' `centre_baseline` | unstated | the line in whole pixels in the middle of its part, its box on a whole pixel, the baseline the face's ascent below its top: 5.208 below the centre at 11 pt, 6.823 in an alert's title; no value under another font than the preset's | GN-91.1 | UNSTATED | A4 |
| E121 | the texts' `line_gap` | unstated | 0: the next line follows with nothing between | GN-91.2 | UNSTATED | A4 |
| E122 | `list`: column title, row, row fill, list | a column title's line and padding, the row fill's line, margin and corners, the list's padding and ring unstated | a column title's line as high as the body's size, its padding 3 and 6, its baseline 3.708 below the centre, no line; between two titles nothing drawn; the row fill square, with no line and no room; the list with no padding and no ring of its own, a row's ring 2 inside it | GN-91.3, GN-91.7 | UNSTATED | A4 |
| E123 | `toolbar.bar`, `toolbar.button`, `toolbar.separator`, `menu_bar.item`, `menu.item` | corners, lines and margins unstated | a bar square, its buttons and a menu bar's titles round at 9; no line round a button, a title or a menu's item; no room round a menu's item and a bar's separator | GN-47, GN-91.4, GN-91.6 | UNSTATED | A4 |
| E124 | `tab.tab`, `tab.indicator`, `tab.close_button` | corners, shadow and margins unstated | a tab and the line under it square, no shadow, no room round a tab and its close button | GN-91.9 | UNSTATED | A4 |
| E125 | `combo_box.field`, `.list`, `.item` | margins, a row's line and shadow, the field's ring unstated | no room round the three, no line and no shadow on a row; the field's ring 2 inside its edge | GN-91.11 | UNSTATED | A4 |
| E126 | `segmented_control.segment`, `.separator` | unstated at rest | a toggle that is off has no fill, no line, no shadow and no room; nothing drawn round the divider | GN-83.7, GN-91.17 | UNSTATED | A4 |
| E127 | `calendar.container`, `calendar.day`, `expander.header` | unstated at rest | the calendar square; a day and an expander's title row with no fill, a day with no line | GN-91.5, GN-91.17 | UNSTATED | A4 |
| E128 | `slider`, `progress_bar`, `scrollbar` | lines, margins, `label_gap`, `tick_length_above_only` unstated | no line round a groove, its filled part, a scroll bar and its handle; no room round the knob and a mark; the marks above the groove 6 long as below it; a progress bar's text stands on its groove | GN-83.12, GN-91.10 | UNSTATED | A4 |
| E129 | `button.body`, `button.icon`, `toolbar.button` | shadow, margin, icon size and the tool button's fill at rest unstated | a button with no shadow and no room of its own, its icon 16; a tool button with no fill at rest | GN-38, GN-91.13, GN-91.17 | UNSTATED | A4 |
| E130 | `sidebar.item`, `sidebar.container` | line, margin, padding above and below, the two rings unstated | a row with no line, no room round it and none above or below its text; the ring on the row, 2 inside it, none round the side bar | GN-15, GN-91.8, GN-91.19 | UNSTATED | A4 |
| E131 | `card`, `message`, `badge`, `group_box` | paddings, the badge's line, the frame's shadow unstated | a card with no padding, a banner 6 on every side, a badge with no line, a frame with no shadow and 4 at its foot | GN-91.14, GN-91.18 | UNSTATED | A4 |
| E132 | `transition` of the row fill, the side bar's row, a menu, a popover, a tooltip, a drop-down's list, a switch's knob, a drop-down; `dialog.entrance_distance` | unstated | 0 ms: the row fills, the panels and the knob's look change at once; a drop-down's look over 200 ms, on E142's curve; an alert comes in its place, 0 | GN-30, GN-73, GN-84.1, GN-84.2, GN-84.4 | UNSTATED | A4 |
| E133 | `separator.{inset,margin}`, `{checkbox,radio}.indicator.focus`, `caret.shape`, `dialog.close_button` | unstated | a separator its full length with no room of its own; the ring of a check box and a radio button goes round the box and its label, none round the box; the caret a plain bar; no close button in an alert, whose only buttons are its answers in every dump of one (both runs, light and dark, text scales 1 to 2); the one GN-56 and GN-83.13 give is an AdwDialog's | GN-15, GN-34, GN-56, GN-58; `dialog/run*/*/alert*`, `gn83/run*/*/dialogs__alert*` | UNSTATED | A4 |
| E134 | `transition` of `menu.item`, `menu_bar.item`, `tab.tab`, `tab.indicator`, `slider.thumb`, `progress_bar.fill`, `radio.dot` | unstated | 0 ms: a menu's row and a menu bar's title are filled in one frame, a GtkNotebook's tab and its line change in one, the slider's knob, the progress's length and the radio button's dot too; an AdwTabBar's tab fades over 150 ms, cubic-bezier(0.42, 0, 0.58, 1), and the preset's tab is the notebook's | GN-92.1, .2, .3, .4, .6, .7, .8 | UNSTATED | N1 |
| E135 | `list.header`: fill hovered and pressed, `transition` | the view's fill in every state | a column's title is filled over its whole box: the text at 15 % hovered (#0000061f / #ffffff26), 30 % pressed (#0000063d / #ffffff4d), over 200 ms, cubic-bezier(0.25, 0.46, 0.45, 0.94), both ways; its text changes in one frame | GN-92.5 | UNSTATED | N1 |
| E136 | `tab.tab` focus; `sidebar.item` focus corners | the tab's ring unstated; the side bar's as a plain list's row | the ring 2 wide, its outer edge on the part's box: corners 0 on a GtkNotebook's tab (9 on an AdwTabBar's), 9 on a side bar's row, each the part's own | GN-92.10, .15 | UNSTATED | N1 |
| E137 | `dialog.area_line`, `dialog.area_line_placement` | unstated | 1 px, #0000060d / #00000630, above the buttons alone and only while more text lies below; none under the title. High contrast not read | GN-92.11 | UNSTATED | N1 |
| E138 | `timings.tooltip_reshow_ms`, `timings.tooltip_reshow_from` | unstated | the next tooltip comes sooner for 500 ms, counted from the last one's closing, however long that had been shown | GN-92.12 | UNSTATED | N1 |
| E139 | `group_box.container` padding above | unstated | 4 inside the line for a text, as on the other sides; another child than a text has none | GN-92.13 | UNSTATED | N1 |
| E140 | `combo_box.placeholder` | unstated | GTK has no placeholder: a GtkDropDown with nothing chosen and an empty list shows "(None)" in its own text colour, #000006cc / #ffffff, not paler; a list that has items always has one chosen | GN-92.14 | UNSTATED | N1 |
| E141 | `checkbox.check_reveal`, `radio.dot_reveal` | unstated | nothing is revealed: the mark and the dot are whole in their first frame and gone in the first frame after, while the box or the disc behind them fades over 200 ms | GN-92.8, .9 | no such part | N1 |
| E142 | `transition` of `button.body`, `{checkbox,radio}.indicator`, `switch.track`, `slider.{track,active_track}`, `combo_box.field`, `segmented_control.segment`, `toolbar.button`, the caption buttons; `focus_ring.transition` | 200 ms, an ease-out quadratic | 200 ms on cubic-bezier(0.25, 0.46, 0.45, 0.94), both ways; not recorded frame by frame, so by the same stylesheet: a drop-down, a toggle, a tool bar's button, the caption buttons but the close button | GN-73, GN-84.9, GN-84.13, GN-92.6, .8, .9, .10, .16 | DISPUTED | N3 |
| E143 | `transition` of `scrollbar.{track,thumb}` | as a button's | 200 ms, linear, both ways | GN-84.19, GN-92.16 | DISPUTED | N3 |
| E144 | `tab.close_button`: stroke, shadows, focus | unstated | no line and no shadow in any state; under high contrast a line of 1 px inside the edge, the text at 50 %, hovered and pressed alone; no ring: the keys pass over the button, and the ring is on the tab | GN-83.14, GN-92.10, .17 | UNSTATED | N3 |
| E145 | `timings.tooltip_linger_ms` | unstated | 0: the tooltip is gone in the frame after the pointer leaves its control | GN-84.2, GN-84.3 | UNSTATED | N3 |
| E146 | `dialog.{header_padding,panel.padding,footer_padding,header_footer_from_outer_edge}` | one padding round the whole, 32, 24, 24, 24 | the heading 32, 24, 10, 24; the body 0, 24, 9, 24; the buttons 12, 24, 24, 24; the heading and the buttons counted from the panel's own edge. So 21 stand between the text and the buttons, and 32 and 24 above and below an alert without a heading or without buttons as before | GN-92.18 | DISPUTED | N3 |

### Measured on 1 January 2027: what closes a tooltip (GN-92.19 to .21)

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E147 | `tooltip.dismissal` | unstated; `TooltipDismissal` has `QToolTip` alone | a press of either button, any key and the wheel close the tooltip at once; the window's loss of the focus does not. None of them ends the time in which the next one comes sooner (500 ms from the closing), and the control's own comes back at the pointer's next move on it | GN-92.19, GN-92.20, GN-92.21 | UNSTATED | N4 |

### The editable combo box (written 2027-01-01 by `date`)

`GtkDropDown` has no entry; the facts are the deprecated `GtkComboBox`'s.

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E148 | `combo_box.{edit_focus,edit_arrow_focus,edit_arrow_button}`, `combo_box.interaction` of an editable box | one ring round the whole box; a list opened at the arrow's press or by a `GtkDropDown`'s keys | a ring 2 wide inside the entry's own edge whenever it has the focus, and one inside the arrow's where the keyboard shows it, none while the list is open; the arrow filled as a button of its own, hovered #dddddd L / #434346 D, pressed and with the list open #bebec0 L / #646467 D; the arrow takes the focus at the press and opens at the release on it; Alt+Down opens, Down and Up take the next and the previous word; Page Up and Page Down the first and the last; a typed text is no row's, from which Down takes the first and Up the last; a row is taken at the press, and a press outside closes the list and reaches nothing else | GN-92.22 to GN-92.29, GN-92.31 to GN-92.35 | UNSTATED | N5, N6 |

### Measured on 2 January 2027: what LXQt's session does with its settings (GN-96)

LXQt's session of Arch's packages (lxqt-session 2.5.0), run on a private Xvfb with a home of its own; each reading twice. Raw
readings: [measured/gnome-rows.md](measured/gnome-rows.md), GN-96. No program's code was read. Its Wayland session was not run.

| # | home | today | read or measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E149 | LXQt: where `session.conf` lies, and which is read | the user's, a missing one a fault | the user's is `$XDG_CONFIG_HOME/lxqt/session.conf`. A fresh account has none until the session's first start, which writes it, with `__userfile__=true` and `window_manager` in `[General]` and nothing of the system-wide one. **Both are read, key by key**: a key the user's file lacks comes from the system-wide copies, which are looked for in `lxqt/` in each folder of `XDG_CONFIG_DIRS`, the earlier folder first (`/etc/xdg` before `/usr/share`). `startlxqt` sets that list to `/etc:/etc/xdg:/usr/share` where it is empty; with `/etc/xdg` alone in it Arch's copy, which lies in `/usr/share/lxqt`, is not read. A change of the file is followed by nothing until the next start of the session, and the session does not write over it | GN-96.1, GN-96.4, GN-96.5 | stated | G4 |
| E150 | LXQt: "Resolution (DPI)" of the Appearance dialog, page Font | not read | Apply writes it into `$XDG_CONFIG_HOME/fontconfig/fonts.conf`, as `<match target="pattern"><edit name="dpi" mode="assign"><double>144</double>`, in a file that says it is the dialog's; `session.conf` and `Xft.dpi` stay as they are. fontconfig then turns 11 pt into 22 px, where 96 gives 14.67. Openbox's title bar follows it; the text of Qt, GTK 3 and GTK 4 programs does not. So it is no text scale of LXQt's programs | GN-96.6, GN-96.7 | stated | G4 |
| E151 | LXQt: "Global Screen Scaling" of the Session Settings dialog, page X11 Settings | not read | written as `QT_SCALE_FACTOR` and `GDK_SCALE` into `[Environment]` of the user's `session.conf`; from the next start on the session gives both to the programs it starts. At 1.5 a Qt program's windows have the factor 1.5, GTK 3's and 4's 1. It is the windows' scale, not the text's, and is not in `Xft.dpi` | GN-96.8 | stated | - |
| E152 | LXQt: an `Xft.dpi` that is there | not read | none is there by the session's doing. One that was there before the session starts (133) stays, whatever `[Font] dpi` says. Programs follow it: at 144 a Qt program has the factor 1.5, and GTK's text is 1.5 times as large | GN-96.2, GN-96.9 | stated | G4 |
