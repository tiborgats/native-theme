# 0.8.3 facts: ios-13 (2026-12-13)

Builder: `native-theme/src/presets/ios.rs` at main 41ce9e823 (constants `LIGHT`, `DARK` and the plain ones). No reader: no value is
ever replaced on a live system ("reader?" is "no" in every row). L / D = light / dark.

**Evidence short names** (all iOS 18.6 simulator, iPhone 16 Pro, 3 px = 1 pt; captures on `origin/m2-fs4d` or the named commit):
- **LS** = ios-host run 45230061151, `ios-host-macos-15/run1/index.toml` (UIKit's own frames, fonts, colours), `solved/run1/{light,dark}/<specimen>/
  default/<state>.png` (RGBA layers solved from black and white backdrops), `measure_lists.toml`, `changed_parts.toml`.
- **ME** = run 42269041636, `ios-host-macos-15/measure1/index.toml` (`[[scene_read]]` by scene, `[[list_background]]`, `[[list_content]]`) and
  `measure1/screen/<a>/<scene>/…/{black,white}/*.png`, in commit b38c1795; layers solved here as alpha = 1 - (white - black) / 255.
- **BT** = run 41020880059, `ios-host-macos-15/analysis.toml` (UIButton cells), `run1/index.toml` (UIColors), in commit 4ee2b529.
- **FO** = run 42275053139, `press_focus.toml` (iPad, Full Keyboard Access), commit 736eadb07. **FN** = run 42275185017 (fonts), b38c1795.
- **HV** = run 45635339524, `hover-table.txt` (iPad pointer), on main.
- **html.css**, **RTI** = WebKit 31adf9d1 `css/html.css`, `rendering/ios/RenderThemeIOS.mm`. **EXP** = WebKit de320ba3 ios-18
  `system-color-for-css-value-expected.txt`.

## Which source: WebKit or UIKit, per widget

Rule proposed: iOS's own control decides; WebKit only where UIKit has no such control. WebKit draws "to match UIKit" (RTI:829-830 "This value matches
the opacity applied to UIKit controls"), so most numbers agree once composited; they part in the radius, the height, the border and the
disabled look, and that is where today's builder mixes them.

| widget | source to take | where today's builder mixes |
|---|---|---|
| button | **UIKit** (`UIButton.Configuration.gray()`, medium) | fill WebKit `opaqueSecondaryFill` #e9e9ea / #262629, which IS UIKit's #78788029 / #78788052 over white / black (EXP, BT); border WebKit's 1 px `systemBackground` (UIKit: none; invisible on the window); pressed fill nobody's; pressed label WebKit's css blue without its x 0.75; checked fills UIKit's translucent tint; disabled fill nobody's; radius 10 nobody's (UIKit 6, WebKit a capsule); height 44 the HIG's touch target (UIKit 34.33, WebKit 20/11 em) |
| check box, radio | **WebKit** (iOS has no check box) | size 22, radius 10, label gap 8 and the disabled label are 0.7.2's; every other value is WebKit's 16 px box |
| combo box | **UIKit** (gray button with the pop-up indicator) | as the button; min width 120 nobody's |
| text field, text area | **UIKit** (`.roundedRect`) | border WebKit's 1 px `secondaryLabel` (UIKit: 1/3 pt #cccccc / #333333); radius 10 nobody's (both sources: 5); height 44 the touch target (UIKit 34) |
| slider | UIKit (track 4 and its colour equal in both) | thumb 28 nobody's (UIKit 27 drawn; WebKit 16) |
| switch | UIKit (geometry and enabled colours equal in both) | disabled look WebKit's x 0.4 with an opaque thumb, then faded again by 0.3 (UIKit: the whole switch at 0.5) |
| progress bar | WebKit until a `UIProgressView` is measured | radius 10 and the outline are the defaults' |
| segmented control, tab bar, toolbar, list, sidebar, dialog, popover, expander, card | **UIKit** (measured) | segmented control and selection colours are an accent fill with white text, iOS 12's look and older, not iOS 13's |
| focus ring | UIKit (`UIFocusHaloEffect`) | colour WebKit's |
| tooltip, splitter, menu bar, status bar, title bar | none: not drawn by iOS | synthesized |

## Set 1: disputed values

| # | home | builder constant | today | source gives | source | verdict | reader? | visible effect |
|---|---|---|---|---|---|---|---|---|
| 1 | disabled opacity of button and combo box | `DISABLED_OPACITY` 0.3 over `disabled_text`, `disabled_fill` | 0.3 x tertiaryLabel (0.298) = 0.09 | **1.0**: dimmed by colour only | UIKit: BT `cells.<a>.gray.medium.disabled.opacity` 1.0, label #3c3c434c / #ebebf54c, fill #7878801f / #7878803d. WebKit the same idea: html.css:996-1003 `color: -apple-system-tertiary-label; opacity: initial` | WRONG | no | **disabled button and drop-down labels become readable (3 times as strong)** |
| 2 | disabled opacity of slider, switch, segmented control | the same, over their own disabled colours | 0.3 | **0.5**, over the ENABLED colours | ME scene `disabled`: UISegmentedControl `alpha` 0.5, UISwitch's and UISlider's element 0.5; LS `switch_row/disabled*.png`: thumb #ffffff80, on track #34c75a80 / #30d15880, off track #79797915 / #75758229 = half of the enabled 0x29 / 0x51; solved slider thumb #ffffff80 | WRONG: state 0.5 with the enabled colours, or 1.0 with these halved colours, not both | no | **disabled switches, sliders and segments much less faint** |
| 3 | disabled opacity of text field and text area | the same | 0.3 | **1.0** | ME `disabled`: UITextField `alpha` 1.0, its fill and edge change instead (row 4). WebKit: html.css:962-963 `input:disabled, textarea:disabled { opacity: 0.4 }` | CHOICE: UIKit 1.0 or WebKit 0.4; better UIKit's, with row 4 | no | disabled field text readable |
| 4 | input.field(DISABLED).fill, L / D | `input_disabled` | #f2f2f7 / #2c2c2e | **#fafafa / #050505**, edge #cfcfcf / #303030 | ME `text_field_disabled.png` solved over black and white, both appearances: 266 of 268 inner columns | WRONG | no | dark: a disabled field no longer stands out grey on black |
| 5 | defaults.disabled_opacity itself | `DISABLED_OPACITY` | 0.3 | no global value | rows 1-3: 1.0 for what is recoloured, 0.5 for what is faded | CHOICE: 1.0 with per-widget 0.5 (better: an application's own widget is recoloured by `disabled_text`), or 0.5 | no | - |
| 6 | defaults.link_color, D | `link` | #0a84ff | **#0984ff** | BT `[[color]] linkColor` dark base normal #0984ffff; L #007affff | WRONG by one level | no | none visible |
| 7 | roles.selection.background (list, sidebar, menu), L / D | `selection_background` | #007aff / #0a84ff | list cell **#d1d1d6 / #3a3a3c** | ME `[[list_background]]` `list_cell` selected, LS pressed row the same; EXP `-apple-system-selected-content-background` rgb(209, 209, 214) / rgb(58, 58, 60) | WRONG | no | **selected rows turn from blue to grey** |
| 8 | roles.selection.foreground, L (D cited) | `selection_foreground` | #ffffff / #ffffff | **#000000** / #ffffff | ME `[[list_content]]` `cell` selected `text_color` | WRONG (L), RIGHT (D) | no | black text on the grey row |
| 9 | roles.text_selection, L / D | takes `selection_*` | #007aff with white text | **#0055a533 / #0053a659**, text unchanged (#000000 / #ffffff) | ME scene `text_selection` focused, solved: 5900 px #0055a533 light, 6145 px #0053a659 dark | WRONG | no | **selected text: pale blue wash under normal text instead of solid blue** |
| 10 | defaults.border.color, separator, checkbox outline, L / D | `separator` | #c6c6c8 / #38383a | `separatorColor` #3c3c434a / #54545899; `opaqueSeparatorColor` #c6c6c8 / #38383a | BT colours; LS `table_row` solved over the system background: the line reads #c6c6c8 in L, **#323235** in D (separatorColor over black) | CHOICE: the translucent one is what UITableView draws (same pixel in L, 6 levels darker in D) and stays right on other surfaces; the opaque one is a published colour too. Better `separatorColor`. The check box's outline is not read from it any more (FIXED: WebKit's secondaryLabel) | no | dark hairlines a little darker |
| 11 | text_scale.section_heading.weight | `HEADLINE_WEIGHT` | 600 | Semibold; the face's `wght` is 590 | HIG *Typography*, iOS: Headline Semibold 17 / 22; FN variation `wght` 590 of .SFUI-Semibold | CHOICE: 600, the CSS name of Semibold, or 590, the axis value. Better 600: font matching works by the named weight | no | none |
| 12 | focus_ring width | `FOCUS_RING_WIDTH` | 2 | **3** | FO `token.light.width`, `token.dark.width` 3.0 | WRONG | no | thicker ring |
| 13 | focus_ring offset | `FOCUS_RING_OFFSET` | 1 | **-1.5** on every side | FO `offset_*` -1.5 (from 1.5 pt inside the control to 1.5 pt outside) | WRONG | no | ring straddles the edge, as iPadOS draws it |
| 14 | focus_ring colour, D | `system_blue` (WebKit) | #0a84ff | **#007aff** | FO `token.dark.color` "#007aff" (9 of 9 specimens) | WRONG (found here) | no | slightly deeper blue |
| 15 | icon_sizes.toolbar | `ICON_TOOLBAR` | 24 | the symbol is set in 17 pt, scale large; `star` is then a 22 x 20 pt image in a 28 x 26.7 view | ME scene `symbol_contexts`, UIToolbar `UIImageView` `image_size_pt` [22, 20], `square.and.arrow.up` [19, 22], `plus` [18, 16]; rc1's 17 is the POINT SIZE of the symbol's font, not an icon's box | CHOICE: 22, the drawn extent of the widest and the tallest symbol; 24 differs by convention only; 17 would draw a third too small. Better **22** | no | 2 pt smaller |
| 16 | tooltip fill, text, max width ("things iOS does not draw") | `tooltip_background` #2c2c2e, `white`, `TOOLTIP_MAX_WIDTH` 300 | as shown | none | UIToolTipInteraction: "Tooltips appear when your app runs in macOS or visionOS." | NO SOURCE: unstate; the toolkit draws its own, in the theme's window and text colours | no | light mode: no longer a dark bubble |
| 17 | hover fills: button, combo box, segment | `control_hover` #d1d1d6 / #3a3a3c | as shown | no change of colour | HV: iOS 18.6, segmented control, bar item: `ink` and `background` at rest = over; only a platter that lifts the part; a push button itself was not read (rc1 U114) | WRONG: state the rest fill (as the macOS presets do), not "unstated", or a connector derives one | no | nothing darkens under an iPad's pointer |
| 18 | hover fills: list row, sidebar row, tab, expander header (the "expander hover fills with no source" item too) | `row_hover` #e5e5ea / #2c2c2e | as shown | no change seen | HV: outline header 0 pixels up to 0.105 s; sidebar row read only for 0.001 s; a list row, a tab not read | WRONG for the header; NO SOURCE for the rest: state "as at rest" for all | no | as 17 |
| 19 | input hover outline; splitter hover; link hover layer; slider thumb hover; switch hover tracks; scroll bar hover | `accent`, `link_hover_layer`, `slider_thumb_hover`, `switch_hover_off/on`, `scrollbar_hover` | as shown | none | html.css has no `:hover` rule for a control, RTI reads no hover; no UIKit API names a hover colour (`UIPointerEffect` lifts or highlights) | NO SOURCE: state the rest values | no | as 17 |
| 20 | hover label colours (list, tab, link) | `label`, `link` | the rest colour | the rest colour | HV: "In every read with the pointer over the target, the label's ink is its rest ink" | RIGHT | no | - |
| 21 | tab.tab(SELECTED).fill, L / D | `background` | #ffffff / #000000 over the same bar | none: colour and symbol mark the selected item | LS `tab_bar/normal.png`: the selected item has only its blue star and label, the bar's material behind all three | RIGHT in effect (same colour as the bar); state "no fill" | no | - |
| 22 | dialog.icon size | `DIALOG_ICON_SIZE` | 32 | none | ME scene `alert`: the view tree holds two labels and the actions, no image view | NO SOURCE: unstate | no | - |
| 23 | scrollbar.groove width | `SCROLLBAR_GROOVE_WIDTH` | 6 | no groove | LS: `_UIScrollViewScrollIndicator` 3 pt wide, 3 pt from the edge (x 340 of 346), no track view | NO SOURCE: 6 is the indicator plus its distance from the edge, harmless; its track fill (window background) should be none | no | - |
| 24 | list.alternate row fill | `surface` | #f2f2f7 / #1c1c1e | none | ME `[[list_background]]`: every plain cell normal #ffffff / #000000; UIKit has no alternation | NO SOURCE: unstate | no | no stripes |
| 25 | window title bar, inactive | `surface`, `label` | equal to the active | none on iOS 13-18 | gap map W-9 | NO SOURCE: equal to the active one draws nothing new; leave | no | - |
| 26 | slider.track(DISABLED).fill, L / D ("stands out more than the enabled track") | `slider_disabled_track` | #c7c7cc / #38383a | **#7878801a / #7878802e** = the enabled #78788033 / #7878805c at 0.5 | row 2; BT systemFillColor #78788033 / #7878805c; LS enabled track solved #78788233 / #7777805c | WRONG | no | **the disabled track is now fainter, not bolder, than the enabled one** |
| 27 | checkbox corners ("the check box's own corner radius") | `corners(layout.corner_radius)` | 10 on a 22 box | **5 on a 16 box** (6.875 if the box stayed 22) | RTI:1469-1472 `checkboxHeight = 16.0f; checkboxCornerRadius = 5.0f`, scaled by `rect.height() / checkboxHeight`; html.css:1009-1011 `border-radius: 5px; width: 16px; height: 16px` | WRONG | no | **a rounded square instead of nearly a circle** |
| 28 | input.placeholder, caret blink, pressed rows, checked button, card | measured | measured | same | builder's citations; FO, LS | FIXED ALREADY | no | - |
| 29 | checkbox unchecked fill, edge, hover, pressed, disabled indicator | WebKit's | WebKit's | same | RTI:1357-1395 (read here) | FIXED ALREADY; the constants that still carry the keys (`separator`, `disabled_fill` for the check box) are unused by it | no | - |
| 30 | button checked colours under another accent | default tint's | fixed blue | measured under one tint | BT | CHOICE: keep, or derive tint x alpha (0x2e, 0x1e, 0x40, 0x2d): all four are the tint at an alpha except the dark pressed label. Better derive for an explicit accent | no | - |
| 31 | slider tick length | `SLIDER_TICK_LENGTH` | 4 | none on 13-18 | LS UISlider tree: no tick view; RTI:796-800 "Correct values for slider tick" FIXME, 1 x 3 | NO SOURCE: unstate | no | - |
| 32 | slider thumb diameter ("no UIKit source") | `SLIDER_THUMB_DIAMETER` | 28 | **27** | LS `slider/normal.png`: white at x 516-596, 81 px, and y 130-210, 81 px = 27 pt; `slider_thumb_rect_pt` 31 is the image's box with its shadow | WRONG | no | 1 pt |

## Set 2: the `(uncited)` values (116 comments: 31 in `LIGHT`, 31 in `DARK`, 54 in the plain constants and functions)

A row marked "set 1, n" is judged there and not counted again.

| # | home | builder constant | today | source gives | source | verdict | reader? | visible effect |
|---|---|---|---|---|---|---|---|---|
| 33 | tab.active_background, L+D | `background` | - | - | set 1, 21 | RIGHT (counted in set 1) | no | - |
| 34 | list.alternate_row_background; window.inactive_title_bar_background, L+D | `surface` | - | - | set 1, 24 and 25 | NO SOURCE (counted in set 1) | no | - |
| 35 | sidebar.background_color, L / D | `sidebar` | #f2f2f7 / #1c1c1e | #f2f2f7 / #000000 | `.sidebar` lists sit on systemGroupedBackground (BT: #f2f2f7 / #000000; EXP `-apple-system-grouped-background` rgb(242, 242, 247) / rgb(0, 0, 0), elevated dark rgb(28, 28, 30)); the host's list in LS was drawn over the system background with a clear cell, so its own background was not read | CHOICE: dark #000000 (base level) or #1c1c1e (elevated, which a split view's sidebar column may be). Better #1c1c1e as today for a column beside the content, cited as the elevated value; settle by a `UISplitViewController` in the host | no | - |
| 36 | popover.background_color, L / D | `elevated` | #ffffff / #1c1c1e | a material: **#f1f4f1 at 0xd0 / #262726 at 0xd0** over what lies behind | ME scene `popover`, solved over black and white, the commonest colour of `popover.png` | CHOICE: today's opaque colours (elevated systemBackground, EXP rgb(28, 28, 30)) or the material, stated with its alpha. Better the opaque ones: an application's own content view paints systemBackground; cite EXP | no | - |
| 37 | list / tab hover_text_color, window.inactive_title_bar_text_color, link.hover_text_color, L+D, and the three rules in `fn list`, `fn link`, `fn tab` (7 comments) | `label`, `link` | - | - | set 1, 20 and 25 | RIGHT (counted in set 1) | no | - |
| 38 | checkbox.unchecked_border_color L+D; separator.line_color D | `separator` | - | - | set 1, 10 and 29 | CHOICE (counted in set 1) | no | - |
| 39 | input.focus_border_color, L+D | `accent` | the accent, 0.5 wide | no change when editing | UITextField `.roundedRect` has no editing border API; not captured first responder with its edge; html.css has no `:focus` border for iOS inputs | NO SOURCE: unstate (the edge as at rest) until the host captures a focused field | no | the focused field loses a blue hairline |
| 40 | input.hover_border_color; splitter.hover_color, L+D | `accent` | - | - | set 1, 19 | NO SOURCE (counted in set 1) | no | - |
| 41 | segmented_control.active_background, L / D | `accent` | #007aff / #0a84ff | **#ffffff / #ebebf54e** (the dark one over the track) | LS `segmented_control/normal.png`: thumb #ffffff in L; D #c1c1cc78 with the track, the track #7575823d taken out = (234.6, 234.6, 244.5) at 77.6/255 (script: a_t = (a_c - a_b) / (1 - a_b)) | WRONG | no | **the blue segment becomes iOS 13's white (grey in dark) pill** |
| 42 | segmented_control.active_text_color, L / D | `on_accent` | #ffffff | **#000000 / #ffffff** (label), Medium, 13 pt | LS `UISegmentLabel` `text_color` #000000ff; font .SFUI-MediumG3 13.0 selected, .SFUI-RegularG3 13.0 others | WRONG (L), RIGHT (D) | no | black text on the white pill |
| 43 | tab.active_text_color, L+D | `accent` | tint | tint #007aff | LS `UITabBarButtonLabel` selected #007affff, Medium 10 pt | RIGHT | no | - |
| 44 | defaults.accent_text_color, L+D | `on_accent` | #ffffff | #ffffff | BT `cells.<a>.filled.medium.normal.label_fill` #ffffffff (pressed #ffffffbf) | RIGHT: cite it | no | - |
| 45 | defaults.selection_background / _text_color, L (and D) | - | - | - | set 1, 7-9 | WRONG (counted in set 1) | no | - |
| 46 | menu.hover_background, menu.hover_text_color, L+D | `selection_*` | accent, white | not measured | no run opens a `UIMenu` (gap map MN-8) | NO SOURCE: take the list's highlight, #d1d1d6 / #3a3a3c with label text, the nearest measured UIKit row; settle by a menu in the host | no | **menu highlight grey, not blue** |
| 47 | button / combo_box / segmented hover_background, L+D | `control_hover` | - | - | set 1, 17 | WRONG (counted in set 1) | no | - |
| 48 | button.active_background, L / D | `button_pressed` | #c7c7cc / #48484a | **#7878801f / #8a8a935a** | BT `cells.<a>.gray.medium.highlighted.fill` (#efeff0 / #313134 composited over white / black) | WRONG | no | **a pressed button gets lighter (L) instead of much darker** |
| 49 | button.active_text_color (WebKit's css, cited) beside it | `system_blue` | #007aff / #0a84ff | **#007affbf / #2390ff** | BT `…highlighted.label_fill`; RTI:862-866 multiplies WebKit's by 0.75 too, which the cited html.css:901-906 hides | WRONG (found here) | no | pressed label fades |
| 50 | button.disabled_background, combo_box.disabled_background, L / D | `disabled_fill` | #e5e5ea80 / #2c2c2e80 | **#7878801f / #7878803d** | BT `…gray.medium.disabled.fill`, filled the same; WebKit's `opaque-secondary-fill-disabled` = secondarySystemFill at 0.75 (RTI:1045) | WRONG | no | with row 1: a visible grey disabled button |
| 51 | checkbox.disabled_background, L+D | `disabled_fill` | - | - | set 1, 29: unused | FIXED ALREADY (counted in set 1) | no | - |
| 52 | disabled text of list and check box label, L / D | `disabled_label` | #c7c7cc / #3a3a3c | **#3c3c434c / #ebebf54c** (tertiaryLabel) | ME `[[list_content]]` `cell` disabled `text_color`; UILabel `isEnabled = false` solved #3c3c434c / #ebebf54c (`label_disabled.png`) | WRONG (same pixel over white: #c5c5c7 against #c7c7cc; over black #464649 against #3a3a3c) | no | dark: a little lighter |
| 53 | input.disabled_text_color, L / D | `disabled_label` | #c7c7cc / #3a3a3c | **unchanged: #000000 / #ffffff** | ME `text_field_disabled.png`: 740 pixels #000000ff / #ffffffff, as many as enabled | WRONG | no | a disabled field's text stays at full strength |
| 54 | link, menu disabled_text_color, L+D | `disabled_label` | #c7c7cc / #3a3a3c | not read for these two; every disabled UIKit label read is tertiaryLabel | row 52 | CHOICE: tertiaryLabel (better, one rule for every label) or unstated | no | - |
| 55 | expander, list, sidebar, tab hover_background, L+D | `row_hover` | - | - | set 1, 18 | WRONG (counted in set 1) | no | - |
| 56 | slider.disabled_thumb_color, L / D | `row_hover` | #e5e5ea / #2c2c2e | **#ffffff80** in both | ME `slider_disabled.png`: 4997 px #ffffff80 | WRONG | no | dark: a light, half-faded knob, not a near-black one |
| 57 | input.disabled_background, L+D | - | - | - | set 1, 4 | WRONG (counted in set 1) | no | - |
| 58 | expander.arrow_color, L+D | `gray` #8e8e93 | #8e8e93 | **the tint, #007aff / #0a84ff** | LS `outline_header/normal.png`, the disclosure accessory's core colour #007affff / #0a84ffff | WRONG | no | **blue disclosure chevron** |
| 59 | scrollbar.thumb_active_color, thumb_hover_color, L+D | `gray`, `scrollbar_hover` | #8e8e93; #a0a0a5 / #636366 | no state colours known | the indicator's `style` default is black (L) / white (D) at an alpha nobody read; it widens when dragged (gap map SB-4) | NO SOURCE: unstate; settle by a scrolling capture in the host | no | - |
| 60 | link.active_text_color, L / D | `link_pressed` | #0056b3 / #409cff | not read | no run touches a link, and no UIColor has this value (BT colour list) | NO SOURCE: unstate | no | - |
| 61 | link.hover_background, L+D | - | - | - | set 1, 19 | NO SOURCE (counted in set 1) | no | - |
| 62 | slider.disabled_fill_color, L / D | `slider_disabled_fill` | #007aff80 / #0a84ff80 | **#007aff80 / #0a84ff80** | ME `slider_disabled.png`: dark 716 px #0a83ff80 where enabled 716 px #0a84ff; the element's alpha 0.5 | RIGHT as a colour; with the widget's 0.3 laid over it, it is dimmed twice (set 1, 2) | no | - |
| 63 | slider.disabled_track_color, thumb_hover_color | - | - | - | set 1, 26 and 19 | WRONG (counted in set 1) | no | - |
| 64 | switch hover tracks, L+D | - | - | - | set 1, 19 | NO SOURCE (counted in set 1) | no | - |
| 65 | switch.disabled_unchecked_background, L / D (with the cited on track and thumb) | `switch_disabled_off` | #78788010 / #78788021 (on: x 0.4 = 0x66; thumb opaque white) | UIKit: **#78788015 / #78788029**, on **0x80**, thumb **#ffffff80** | LS `switch_row/disabled.png` #79797915 / #75758229, `disabled_selected.png` #34c75a80 / #30d15880, thumb #ffffff80 | WRONG by UIKit (WebKit's 0.4 with a white thumb is the web control: RenderThemeCocoa.mm:816-817); with `disabled_opacity` 1.0 state these, or 0.5 and no colours (set 1, 2) | no | stronger disabled switch, translucent knob |
| 66 | danger, info, success text colours, L+D | `white` | #ffffff | no status fill in UIKit to letter; its one saturated fill, the filled button, is lettered white | BT `filled.medium.normal.label_fill` #ffffffff (with the destructive role the fill stays the tint, not red) | CHOICE: white, as the filled button (better), or unstated | no | - |
| 67 | warning_text_color, L+D | `warning_foreground` | #000000 | none | as 66; UIKit has no warning role | CHOICE: black, for contrast on orange, or white as 66. Keep; it is the crate's decision, not a platform fact | no | - |
| 68 | tooltip.background_color, tooltip.font.color, tooltip.max_width, L+D | - | - | - | set 1, 16 | NO SOURCE (counted in set 1) | no | - |
| 69 | defaults.shadow_color, L / D | `shadow` | #00000018 / #00000040 | no one colour | read per part: slider knob's shadow up to #00000027 (both schemes, ME), alert: none, a scrim #00000033 / #0000007a instead | NO SOURCE: keep one value or unstate; the geometry is per element | no | - |
| 70 | mono font family, size, weight (3 comments) | `MONO_*` | "SF Mono", 17, 400 | `.AppleSystemUIFontMonospaced` (.SFUIMono-Regular), 17, wght 400 | FN `[[font_role]]` `monospaced_system_17_regular`, `body_design_monospaced` (the Body style's size 17) | RIGHT: "SF Mono" is the face's product name; cite FN | no | - |
| 71 | text_scale.section_heading.weight | - | - | - | set 1, 11 | CHOICE (counted in set 1) | no | - |
| 72 | defaults.border.corner_radius | `CORNER_RADIUS` | 10 | per control: button and combo box **6** (continuous), text field **5**, segmented control **8**, tab, toolbar, list: 0; card and sheet 10; check box set 1, 27 | BT `corner` 6.0 "continuous"; ME `_UITextFieldRoundedRectBackgroundViewNeue` `corner_radius_pt` 5.0; html.css:465 `border-radius: 5px`; LS UISegmentedControl 8.0; LS `list_cell` 0 | WRONG for every control that inherits it; 10 is the inset-grouped card's. Better: default 6 (the button's) and each part its own | no | **buttons, drop-downs and fields much less round** |
| 73 | defaults.border.corner_radius_lg | `CORNER_RADIUS_LG` | 13 | 13 | ME `alert`, `action_sheet`, `popover`: 13.0 continuous | RIGHT (cited in `fn dialog`, `fn popover` already) | no | - |
| 74 | defaults.border.line_width | `BORDER_WIDTH` | 0.5 | **1/3 pt** at 3x (one device pixel) | LS `_UITableViewCellSeparatorView` height 0.333, tab bar shadow 0.333; ME alert separators 0.333, text field edge one device pixel | WRONG as a constant; a hairline is one device pixel: 0.333 on the measured phones, 0.5 on a 2x iPad. Better 0.333 with that citation, or 0.5 as the 2x value: nothing in points fits both | no | thinner lines on a 3x display only |
| 75 | defaults.border.shadow_enabled | `SHADOW_ENABLED` | true | false for controls, bars, cells, cards; true for popovers | BT `shadow` absent on every button; LS card `edges`; ME popover `_UIRoundedRectShadowView` | WRONG as a default (the list, the toolbar, the button inherit it): state true on the popover alone | no | no toolkit shadow under lists and bars |
| 76 | defaults.disabled_opacity | - | - | - | set 1, 5 | CHOICE (counted in set 1) | no | - |
| 77 | focus_ring_width, focus_ring_offset | - | - | - | set 1, 12 and 13 | WRONG (counted in set 1) | no | - |
| 78 | icon_theme | `ICON_THEME` | "sf-symbols" | none | as macos row 6: the crate's convention | CHOICE, keep | no | - |
| 79 | icon_sizes.toolbar | - | - | - | set 1, 15 | CHOICE (counted in set 1) | no | - |
| 80 | icon_sizes small, large, dialog, panel | `ICON_SMALL` 16, `ICON_LARGE` 32, `ICON_DIALOG` 22, `ICON_PANEL` 20 | as shown | none | rc1 pending U127; UIKit sizes a symbol by its text style | NO SOURCE: unstate | no | - |
| 81 | layout.widget_gap | `WIDGET_GAP` | 8 | 8 | Auto Layout Guide, *Simple Constraints* (iOS recipes): "Interface Builder's standard spacing is 20.0 points between a view and the edge of its superview, and 8.0 points between sibling views" (UIStackView.spacing's default is 0.0) | RIGHT | no | - |
| 82 | layout.window_margin | `WINDOW_MARGIN` | 20 | 20 (16 on narrower phones) | the same sentence; the guide: root view margins "can be either 16 or 20 points"; LS the cell's label and the inset-grouped card start at 20.0 on the 402 pt phone | RIGHT | no | - |
| 83 | layout.section_gap | `SECTION_GAP` | 20 | not read | LS: the first inset-grouped section starts 35 below the list's top; two sections were not drawn | NO SOURCE: unstate, or measure two sections | no | - |
| 84 | button.min_width | `BUTTON_MIN_WIDTH` | 64 | none | BT `min_width` "auto"; "Button" is 75 = 51 + 12 + 12 | WRONG: unstate; state the padding 7 / 12 instead (row 102) | no | narrower short buttons |
| 85 | button.icon_text_gap | `BUTTON_ICON_TEXT_GAP` | 6 | **0** between the image view and the title | BT `icon_text_gap` 0.0; ME `configuration_default` `image_padding_pt` 0.0; the star's view ends at x 40 where the label starts | WRONG by the API; a symbol's view carries its own side bearing (the 22 pt star in a 28 pt view: 3 each side), so a connector drawing the bare glyph shows UIKit's picture with 3. Better 3, citing both, or 0 if icons keep their box | no | icon nearer its title |
| 86 | checkbox.indicator_width | `CHECKBOX_INDICATOR_SIZE` | 22 | **16** | html.css:1010-1011, :1020-1021 `width: 16px; height: 16px`; RTI:1469; the outline's 1.5 and the mark are stated for 16 | WRONG (or scale outline, radius and mark by 22/16) | no | **smaller check boxes and radios** |
| 87 | checkbox.label_gap | `CHECKBOX_LABEL_GAP` | 8 | none | html.css gives an input's margin, no gap to a label's text | NO SOURCE: 8, the guide's sibling spacing (row 81), is defensible; cite it so | no | - |
| 88 | combo_box.min_width | `COMBO_BOX_MIN_WIDTH` | 120 | none | BT `gray+menu_primary_action+indicator_popup`: "Button" 91.33 pt wide | WRONG: unstate | no | narrower drop-downs |
| 89 | combo_box.arrow_icon_size | `COMBO_BOX_ARROW_SIZE` | 12 | the pop-up indicator's image view 12.33 x 14.67 (`chevron.up.chevron.down`), 4 after the title; WebKit's 0.65 em = 11.05 at 17 pt | BT view [67.0, 9.667, 12.333, 14.667]; RTI:531 `0.65f * emPixels` | RIGHT within a third of a point by width (two sources); by height 14.67 | no | - |
| 90 | dialog.min_width | `DIALOG_MIN_WIDTH` | 270 | **270** | ME `alert` `presented_frame_pt` [66, 344.667, 270, 213] | RIGHT | no | - |
| 91 | dialog.max_width | `DIALOG_MAX_WIDTH` | 560 | **270** | the same: an alert has one width | WRONG for an alert (a wider app dialog is a form sheet, not measured) | no | alerts stop growing wide |
| 92 | dialog.min_height, max_height | 140, 600 | as shown | none | the alert is its header (80 for two short lines) + 44 a button | NO SOURCE: unstate | no | - |
| 93 | dialog.button_gap | `DIALOG_BUTTON_GAP` | 8 | **0**: 44 pt rows parted by a 0.333 hairline | ME `alert`: action views at y 425, 469.333, 513.667, separators 0.333 | WRONG for iOS's stacked rows; the model's alert has side-by-side buttons, so the number means little. Better 0.333 | no | - |
| 94 | dialog.icon_size | - | - | - | set 1, 22 | NO SOURCE (counted in set 1) | no | - |
| 95 | expander.header_height | `EXPANDER_HEADER_HEIGHT` | 44 | 44 | LS `outline_header` cell [20, 0, 306, 44] | RIGHT | no | - |
| 96 | expander.arrow_icon_size | `EXPANDER_ARROW_SIZE` | 12 | chevron 14 x 10.33 (ink 12.3 x 7.3), trailing | LS `_UICollectionViewListAccessoryDisclosure` image view [304.167, 16.833, 14.0, 10.333]; ink box 37 x 22 px | CHOICE: 14, the glyph view's greater side, or 12, its ink. Better 14; and `arrow_side` trailing is unstated (row 106) | no | - |
| 97 | link.underline_enabled | `LINK_DECORATION` None | none | **single underline** | UITextView.linkTextAttributes: "The default attributes specify blue text with a single underline and the pointing hand cursor." | WRONG by Apple's page (what a UITextView draws on iOS 18.6 was not captured: a one-line host read settles it) | no | links underlined |
| 98 | menu.icon_text_gap | `MENU_ICON_TEXT_GAP` | 8 | not read | gap map MN-17 | NO SOURCE: a menu in the host | no | - |
| 99 | progress_bar.min_width | `PROGRESS_BAR_MIN_WIDTH` | 100 | none | gap map PB-1: not read | NO SOURCE: unstate | no | - |
| 100 | scrollbar.thumb_width (groove_width: set 1, 23) | `SCROLLBAR_THUMB_WIDTH` | 3 | 3, radius 1.5 | LS and ME: every vertical `_UIScrollViewScrollIndicator` is 3 pt wide, its view's `corner_radius_pt` 1.5 | RIGHT | no | - |
| 116 | scrollbar.min_thumb_length | `SCROLLBAR_MIN_THUMB_LENGTH` | 30 | not read as a minimum | the same views are 7 and 36 pt long; neither is stated as a least length | NO SOURCE: a long list in the host | no | - |
| 101 | segmented segment_height, separator_width; tab.min_height; switch.track_height, track_radius | 32, 1; 49; 31, 15.5 | as shown | 32, 1 (18 pt tall, #78788033 / #7878805c, hidden beside the selected one); 49; 31, 15.5 | LS `UISegmentedControl` [.., 167, 32] (intrinsic 31), separator views 1.0 wide, column 639 rows 146-199; `UITabBar` 49.0; `UISwitch` 51 x 31, layer radius 15.5 | RIGHT (5 comments) | no | - |
| 102 | spinner.diameter, min_diameter | 24, 16 | as shown | **20** (the medium style, the default); no smaller style | BT/ME `UIActivityIndicatorView` [20.333, 20.333] in a button; UIActivityIndicatorView.Style.medium: "The default activity indicator style." | WRONG: 20; min 20 or unstated; `large` was not measured | no | smaller spinner |
| 103 | spinner.stroke_width | `SPINNER_STROKE_WIDTH` | 2 | spokes, not a ring | gap map SP-1a | NO SOURCE: unstate; the captures `*+activity_indicator_shown` would give the spokes | no | - |
| 104 | splitter.divider_width | `SPLITTER_DIVIDER_WIDTH` | 1 | not read | no split view in any run | NO SOURCE: a `UISplitViewController` in the host; a hairline by row 74 is likely but not verified | no | - |
| 105 | tab.min_width | `TAB_MIN_WIDTH` | 64 | none: items share the bar (111-112 pt of 346 for three) | LS `UITabBarButton` frames | WRONG: unstate | no | - |
| 117 | link.background_color (the 117th key, in `TRANSPARENT`'s doc comment), L+D; defaults.link_color, D: set 1, 6 | `TRANSPARENT` | no colour | none | a link is a run of text; UIKit gives it no fill | NO SOURCE: transparent and unstated draw the same | no | - |

## Set 3: found here, neither disputed nor `(uncited)`

| # | home | builder constant | today | source gives | source | verdict | reader? | visible effect |
|---|---|---|---|---|---|---|---|---|
| 106 | button, combo box: border, padding, least height | `BUTTON_BORDER_WIDTH`, none, `MIN_HIT_TARGET` 44 | 1 px systemBackground; unstated; 44 | none; **7 above and below, 12 across**; 34.33 (no minimum: 20.33 text + 14) | BT `stroke` absent, `padding_*`, `content_height` 34.333, `min_height` auto; the HIG's 44 is a target to touch, "used as the drawn min_height" says the comment | CHOICE: 34.33 drawn by padding (the look) or 44 (the touch rule for an app that is really on a touch screen). Better the look, with 44 left to the application; text field: 34 (ME 34.0) | no | **controls 10 pt lower** |
| 107 | input border, L / D | `c.muted` 1 px (WebKit) | #3c3c4399 / #ebebf599, 1 | UIKit **#cccccc / #333333**, 1/3 pt; text 7 in | ME `text_field_normal.png`, `_UITextLayoutCanvasView` x 37 - 30 | CHOICE: UIKit's native field or WebKit's `<input>`; better UIKit's | no | **fields lose a dark 1 pt frame** |
| 108 | segmented_control track, outline, radius | `background`, separator line, 10 | window colour | **#7676801f / #7676803d** (tertiarySystemFill), no outline, radius 8; thumb inset 2 | LS solved #73737b1f / #7575823d; the fit of the track's corner 8.3 (continuous), layer 8.0 | WRONG | no | grey track under the pill |
| 109 | tab bar and unselected labels | `background`, `label` | window colour, black / white | a material (#f4f5f4 at 0xba / #191a1a at 0xbb) with a 1/3 pt top line #0000004d / #ffffff26; unselected **#929292** in both, Medium 10 pt | LS `tab_bar` | WRONG (the labels) | no | **unselected tabs grey, not black** |
| 110 | list row: height, padding, separator inset | unstated | - | 44.33; 12 above and below, 20 across; the line starts at 20 | LS `table_row` | WRONG (unstated where the platform has a value) | no | rows as tall as iOS's |
| 111 | expander: outline, radius, arrow side, header text | separator line, 10, unstated, label | as shown | no frame; chevron **trailing**; header text Medium 17 in secondaryLabel #3c3c4399 / #ebebf599 | LS `outline_header` | WRONG | no | chevron moves to the right end |
| 112 | dialog: fill, fonts, padding | window colour, Body both, unstated | as shown | #edeeed at 0xd4 / #242424 at 0xdd, no outline; title 17 Semibold, message 13 regular; 16 at the sides, 19.67 above the title; scrim #00000033 / #0000007a | ME `alert` views and solve | WRONG (fonts); the fill as row 36 | no | bold alert title, small message |
| 113 | sidebar selected item, L / D | selection | accent, white | fill **#ffffff / #78788052**, radius 10, text the **tint** (L) / #ffffff (D) | ME `[[list_background]]` `list_sidebar_cell` selected, `[[list_content]]` `sidebar_cell` selected | WRONG | no | iPad's sidebar look |
| 114 | typography.body line height | `LINE_HEIGHT` 1.19 | 20.2 | **22 / 17 = 1.2941** | HIG *Typography*, iOS Large (default): Body 17, "Leading (points)" 22; BT `text_styles.body` line height; UIFont lineHeight 20.287 + leading 1.713 = 22.0; the builder's caption, headline, title and display already state the leading | WRONG (body alone left out) | no | text lines 2 pt taller |
| 115 | progress_bar corners, outline | 10 (clamped to 2), separator line | - | 2.5 x 1.5 elliptic (WebKit), outline `control-background` | RTI:720-745 | WRONG: no separator outline | no | - |

## Counts (rows; a row that points at another is not counted twice)

| verdict | set 1, disputed (32 rows) | set 2, `(uncited)` (56 rows; 19 more point at set 1) | set 3, found here (10) |
|---|---|---|---|
| WRONG | 15 | 22 | 8 |
| RIGHT | 2 | 12 | 0 |
| NO SOURCE | 7 | 15 | 0 |
| CHOICE | 6 | 7 | 2 |
| FIXED ALREADY | 2 | 0 | 0 |

## `docs/platform-facts.md`

It has no iOS column, so no cell is wrong; two sentences the iOS builder borrows from its macOS column are: 2.1.1 `line_height` 1.19 (row 114), and
the role of `.headline`, right as used. The measured values above (LS, ME, BT, FO) are the material for such a column.

## Anything else wrong

- The module documentation says the text selection takes the selection's colours and that "WebKit draws the focus ring, a button's and a select's text
  in `systemBlue`" and not in the tint: the first is refuted by row 9; the second holds only while the accent is automatic (RTI:853-858:
  `if (!style.hasAutoAccentColor())` a button's text takes `usedAccentColor`), and UIKit's gray button is lettered in the tint (BT).
- `fn combo_box` states WebKit's x 0.75 pressed fill and label, `fn button` beside it does not (rows 48, 49): the two parts of one source disagree.
- `CHECK_DISABLED_OPACITY` (1.0) is the one widget that already does what row 1 asks of the others.
- The `(uncited)` key comments of `checkbox.unchecked_border_color` and `checkbox.disabled_background` name fields the check box no longer reads.
- Dark `slider_disabled.png` reads the track #78787e2f, one level from the computed 0x2e (row 26).

## Not verified, and what settles it (each one more specimen in `tools/ios-host`, iOS 18)

- `UIMenu` open and touched (rows 46, 98); a first-responder `UITextField` (row 39); `UIProgressView` (99, 115); `UISplitViewController` (35, 104); a
  `UITextView` link, at rest and touched (60, 97); the activity indicator `large` and its spokes (102, 103); two grouped sections (83); the scroll
  indicator while scrolling: colour, least length (59, 116); a list row and a tab under the iPad's pointer (set 1, 18); a push button under it (17).
- Earlier systems: every number is iOS 18.6; the preset covers 13 to 18 (the gap map, X-VR-1, lists what changed between them; buttons with a
  configuration begin with iOS 15).
